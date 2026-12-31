use crate::reg::{hidden_cmd, to_wide};
use anyhow::{Result, anyhow};
use windows::Win32::Graphics::Gdi::{
    CDS_NORESET, CDS_UPDATEREGISTRY, ChangeDisplaySettingsExW, CreateDCW, DEVMODEW,
    DISP_CHANGE_SUCCESSFUL, DM_BITSPERPEL, DM_DISPLAYFREQUENCY, DM_DISPLAYORIENTATION,
    DM_PELSHEIGHT, DM_PELSWIDTH, DM_POSITION, DeleteDC, EDS_RAWMODE, ENUM_CURRENT_SETTINGS,
    EnumDisplaySettingsExW, HDC,
};
use windows::core::PCWSTR;

#[link(name = "gdi32")]
unsafe extern "system" {
    fn SetDeviceGammaRamp(hdc: HDC, lpramp: *const std::ffi::c_void) -> i32;
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DisplayModeOption {
    pub width: u32,
    pub height: u32,
    pub refresh_hz: u32,
}

impl DisplayModeOption {
    pub fn label(&self) -> String {
        format!("{} × {} @ {} Hz", self.width, self.height, self.refresh_hz)
    }
}

/// Enumerates all deduplicated 32-bit display modes for `device_name` (sorted highest res & refresh first).
pub fn query_display_modes(device_name: &str) -> Vec<DisplayModeOption> {
    let dev_w = to_wide(device_name);
    let mut set = std::collections::HashSet::new();
    let mut idx = 0u32;
    loop {
        let mut mode = DEVMODEW {
            dmSize: std::mem::size_of::<DEVMODEW>() as u16,
            ..Default::default()
        };
        let ok = unsafe {
            EnumDisplaySettingsExW(
                PCWSTR(dev_w.as_ptr()),
                windows::Win32::Graphics::Gdi::ENUM_DISPLAY_SETTINGS_MODE(idx),
                &mut mode,
                Default::default(),
            )
            .as_bool()
        };
        if !ok {
            break;
        }
        idx += 1;
        if mode.dmBitsPerPel >= 32 && mode.dmPelsWidth >= 720 && mode.dmPelsHeight >= 720 {
            set.insert(DisplayModeOption {
                width: mode.dmPelsWidth,
                height: mode.dmPelsHeight,
                refresh_hz: mode.dmDisplayFrequency,
            });
        }
    }
    let mut modes: Vec<_> = set.into_iter().collect();
    modes.sort_by(|a, b| {
        (b.width as u64 * b.height as u64)
            .cmp(&(a.width as u64 * a.height as u64))
            .then_with(|| b.width.cmp(&a.width))
            .then_with(|| b.refresh_hz.cmp(&a.refresh_hz))
    });
    modes
}

/// Applies resolution and refresh rate safely by starting from `ENUM_CURRENT_SETTINGS` + exact
/// enumerated driver `DEVMODEW` (preserving `dmBitsPerPel`, `dmPosition`, `dmDisplayOrientation`),
/// then committing atomically via `CDS_UPDATEREGISTRY | CDS_NORESET` + desktop apply.
pub fn apply_display_mode(device_name: &str, width: u32, height: u32, refresh_hz: u32) -> Result<()> {
    let dev_w = to_wide(device_name);
    unsafe {
        let mut cur = DEVMODEW {
            dmSize: std::mem::size_of::<DEVMODEW>() as u16,
            ..Default::default()
        };
        if !EnumDisplaySettingsExW(
            PCWSTR(dev_w.as_ptr()),
            ENUM_CURRENT_SETTINGS,
            &mut cur,
            Default::default(),
        )
        .as_bool()
        {
            return Err(anyhow!(
                "{}",
                rws_core::t_cur("无法读取当前显示器模式", "無法讀取目前顯示器模式", "Failed to read current display mode")
            ));
        }

        // Find exact driver-advertised DEVMODEW matching (width, height, refresh_hz).
        // Prefer standard orientation-aware enumeration first, then fall back to EDS_RAWMODE.
        let mut matched: Option<DEVMODEW> = None;
        for enum_flags in [Default::default(), EDS_RAWMODE] {
            let mut idx = 0u32;
            loop {
                let mut cand = DEVMODEW {
                    dmSize: std::mem::size_of::<DEVMODEW>() as u16,
                    ..Default::default()
                };
                if !EnumDisplaySettingsExW(
                    PCWSTR(dev_w.as_ptr()),
                    windows::Win32::Graphics::Gdi::ENUM_DISPLAY_SETTINGS_MODE(idx),
                    &mut cand,
                    enum_flags,
                )
                .as_bool()
                {
                    break;
                }
                idx += 1;
                if cand.dmBitsPerPel >= 32
                    && cand.dmPelsWidth == width
                    && cand.dmPelsHeight == height
                    && cand.dmDisplayFrequency == refresh_hz
                {
                    matched = Some(cand);
                    break;
                }
            }
            if matched.is_some() {
                break;
            }
        }

        let mut target = cur;
        if let Some(m) = matched {
            target.dmPelsWidth = m.dmPelsWidth;
            target.dmPelsHeight = m.dmPelsHeight;
            target.dmDisplayFrequency = m.dmDisplayFrequency;
            target.dmBitsPerPel = m.dmBitsPerPel;
            target.Anonymous1.Anonymous2.dmDisplayFixedOutput =
                m.Anonymous1.Anonymous2.dmDisplayFixedOutput;
        } else {
            target.dmPelsWidth = width;
            target.dmPelsHeight = height;
            target.dmDisplayFrequency = refresh_hz;
            if target.dmBitsPerPel == 0 {
                target.dmBitsPerPel = 32;
            }
        }
        // Only mark the fields actually changing (avoid DM_POSITION on single-monitor mode change,
        // which causes some WDDM multi-monitor drivers to return DISP_CHANGE_FAILED (-1)).
        target.dmFields = DM_PELSWIDTH | DM_PELSHEIGHT | DM_DISPLAYFREQUENCY | DM_BITSPERPEL;

        let mut res = ChangeDisplaySettingsExW(
            PCWSTR(dev_w.as_ptr()),
            Some(&mut target),
            None,
            CDS_UPDATEREGISTRY | CDS_NORESET,
            None,
        );
        if res == DISP_CHANGE_SUCCESSFUL {
            res = ChangeDisplaySettingsExW(None, None, None, Default::default(), None);
        }
        if res != DISP_CHANGE_SUCCESSFUL {
            // Fallback 1: direct commit without NORESET
            res = ChangeDisplaySettingsExW(
                PCWSTR(dev_w.as_ptr()),
                Some(&mut target),
                None,
                CDS_UPDATEREGISTRY,
                None,
            );
        }
        if res != DISP_CHANGE_SUCCESSFUL {
            // Fallback 2: include orientation + position explicitly
            target.dmFields |= DM_DISPLAYORIENTATION | DM_POSITION;
            let r2 = ChangeDisplaySettingsExW(
                PCWSTR(dev_w.as_ptr()),
                Some(&mut target),
                None,
                CDS_UPDATEREGISTRY | CDS_NORESET,
                None,
            );
            res = if r2 == DISP_CHANGE_SUCCESSFUL {
                ChangeDisplaySettingsExW(None, None, None, Default::default(), None)
            } else {
                r2
            };
        }
        if res == DISP_CHANGE_SUCCESSFUL {
            Ok(())
        } else {
            Err(anyhow!(
                "{}",
                rws_core::t_cur_owned(
                    format!("切换显示模式失败（错误码 {:?}）", res),
                    format!("切換顯示模式失敗（錯誤碼 {:?}）", res),
                    format!("Failed to change display mode (code {:?})", res),
                )
            ))
        }
    }
}

/// Applies native hardware-level Night Light blue-light reduction via GDI Gamma Ramp.
/// `strength` in 0..=80 (percentage of blue channel attenuation). When `enabled == false`, restores crisp 1:1 linear gamma.
pub fn apply_night_light_gamma(enabled: bool, strength: u32) -> Result<()> {
    let driver = to_wide("DISPLAY");
    unsafe {
        let hdc = CreateDCW(PCWSTR(driver.as_ptr()), PCWSTR::null(), PCWSTR::null(), None);
        if hdc.is_invalid() {
            return Err(anyhow!(
                "{}",
                rws_core::t_cur("无法获取显示器 DC", "無法取得顯示器 DC", "Failed to acquire display DC")
            ));
        }
        let s = if enabled {
            (strength.clamp(10, 75) as f32) / 100.0
        } else {
            0.0
        };
        let r_scale = 1.0f32;
        let g_scale = 1.0f32 - s * 0.28;
        let b_scale = 1.0f32 - s * 0.72;

        let mut ramp = [[0u16; 256]; 3];
        for i in 0..256usize {
            let base = (i as f32) * 257.0;
            ramp[0][i] = (base * r_scale).clamp(0.0, 65535.0) as u16;
            ramp[1][i] = (base * g_scale).clamp(0.0, 65535.0) as u16;
            ramp[2][i] = (base * b_scale).clamp(0.0, 65535.0) as u16;
        }
        let ok = SetDeviceGammaRamp(hdc, ramp.as_ptr() as *const _) != 0;
        let _ = DeleteDC(hdc);
        if ok {
            Ok(())
        } else {
            Err(anyhow!(
                "{}",
                rws_core::t_cur(
                    "显卡驱动不支持 GDI Gamma 色温调节",
                    "顯示卡驅動不支援 GDI Gamma 色溫調整",
                    "Display driver does not support GDI Gamma color adjustment",
                )
            ))
        }
    }
}

/// Sets internal laptop display brightness via WMI (gracefully reports error on desktop DDC-less monitors).
pub fn set_laptop_brightness(percent: u32) -> Result<()> {
    let p = percent.min(100);
    let out = hidden_cmd("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &format!(
                "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; (Get-WmiObject -Namespace root/WMI -Class WmiMonitorBrightnessMethods).WmiSetBrightness(1,{})",
                p
            ),
        ])
        .output()?;
    if out.status.success() {
        Ok(())
    } else {
        Err(anyhow!(
            "{}",
            rws_core::t_cur(
                "当前外接显示器不支持 WMI 亮度接口（台式机请使用显示器 OSD 或夜间色温）",
                "目前外接顯示器不支援 WMI 亮度介面（桌機請使用顯示器 OSD 或夜間光線）",
                "External monitor does not support WMI brightness (use monitor OSD or Night light)",
            )
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queries_modes_topology_and_reapplies_current_mode_safely() {
        let displays = crate::system::query_displays();
        let topo = crate::system_full::query_multi_display_topology();
        assert!(
            matches!(topo.as_str(), "internal" | "clone" | "extend" | "external"),
            "unexpected topology: {topo}"
        );
        let schemes = crate::system_full::query_sound_schemes();
        assert!(!schemes.is_empty(), "expected at least one Windows sound scheme");

        for d in &displays {
            let modes = query_display_modes(&d.device_name);
            assert!(
                !modes.is_empty(),
                "expected display modes for {}",
                d.device_name
            );
            apply_display_mode(&d.device_name, d.width, d.height, d.refresh_hz)
                .unwrap_or_else(|e| panic!("apply_display_mode failed for {}: {e}", d.device_name));
            let cur_ori = crate::system_full::query_display_orientation(&d.device_name);
            crate::system_full::set_display_orientation(&d.device_name, cur_ori)
                .unwrap_or_else(|e| panic!("set_display_orientation failed for {}: {e}", d.device_name));
        }
    }
}
