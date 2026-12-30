use crate::reg::{hidden_cmd, to_wide};
use anyhow::{Result, anyhow};
use windows::Win32::Graphics::Gdi::{
    CDS_UPDATEREGISTRY, ChangeDisplaySettingsExW, CreateDCW, DEVMODEW, DISP_CHANGE_SUCCESSFUL,
    DM_DISPLAYFREQUENCY, DM_PELSHEIGHT, DM_PELSWIDTH, DeleteDC, EnumDisplaySettingsExW, HDC,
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

/// Enumerates deduplicated high-resolution display modes (sorted highest res & refresh first).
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
        if mode.dmBitsPerPel >= 32 && mode.dmPelsWidth >= 1024 && mode.dmPelsHeight >= 720 {
            set.insert(DisplayModeOption {
                width: mode.dmPelsWidth,
                height: mode.dmPelsHeight,
                refresh_hz: mode.dmDisplayFrequency,
            });
        }
    }
    let mut modes: Vec<_> = set.into_iter().collect();
    modes.sort_by(|a, b| {
        b.width
            .cmp(&a.width)
            .then_with(|| b.height.cmp(&a.height))
            .then_with(|| b.refresh_hz.cmp(&a.refresh_hz))
    });
    modes.truncate(16);
    modes
}

pub fn apply_display_mode(device_name: &str, width: u32, height: u32, refresh_hz: u32) -> Result<()> {
    let dev_w = to_wide(device_name);
    let mut mode = DEVMODEW {
        dmSize: std::mem::size_of::<DEVMODEW>() as u16,
        dmFields: DM_PELSWIDTH | DM_PELSHEIGHT | DM_DISPLAYFREQUENCY,
        dmPelsWidth: width,
        dmPelsHeight: height,
        dmDisplayFrequency: refresh_hz,
        ..Default::default()
    };
    let res = unsafe {
        ChangeDisplaySettingsExW(
            PCWSTR(dev_w.as_ptr()),
            Some(&mut mode),
            None,
            CDS_UPDATEREGISTRY,
            None,
        )
    };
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
