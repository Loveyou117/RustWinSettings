use crate::reg::{
    Hive, broadcast_setting_change, delete_value, enum_string_values, enum_subkeys,
    format_windows_err, hidden_cmd, read_dword, read_string, to_wide, write_dword, write_string,
};
use anyhow::{Result, anyhow};
use std::path::{Path, PathBuf};
use windows::Win32::Devices::Display::{
    DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO, DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
    DISPLAYCONFIG_DEVICE_INFO_HEADER, DISPLAYCONFIG_DEVICE_INFO_SET_ADVANCED_COLOR_STATE,
    DISPLAYCONFIG_DEVICE_INFO_TYPE, DISPLAYCONFIG_MODE_INFO, DISPLAYCONFIG_PATH_INFO,
    DISPLAYCONFIG_SOURCE_DEVICE_NAME, DISPLAYCONFIG_TOPOLOGY_CLONE, DISPLAYCONFIG_TOPOLOGY_EXTEND,
    DISPLAYCONFIG_TOPOLOGY_EXTERNAL, DISPLAYCONFIG_TOPOLOGY_ID, DISPLAYCONFIG_TOPOLOGY_INTERNAL,
    DisplayConfigGetDeviceInfo, DisplayConfigSetDeviceInfo, GetDisplayConfigBufferSizes,
    QDC_DATABASE_CURRENT, QDC_ONLY_ACTIVE_PATHS, QueryDisplayConfig, SDC_ALLOW_CHANGES, SDC_APPLY,
    SDC_SAVE_TO_DATABASE, SDC_TOPOLOGY_CLONE, SDC_TOPOLOGY_EXTEND, SDC_TOPOLOGY_EXTERNAL,
    SDC_TOPOLOGY_INTERNAL, SDC_USE_SUPPLIED_DISPLAY_CONFIG, SetDisplayConfig,
};
use windows::Win32::Graphics::Gdi::{
    CDS_NORESET, CDS_SET_PRIMARY, CDS_UPDATEREGISTRY, ChangeDisplaySettingsExW,
    DISP_CHANGE_SUCCESSFUL, DEVMODEW, DM_BITSPERPEL, DM_DISPLAYFREQUENCY, DM_DISPLAYORIENTATION,
    DM_PELSHEIGHT, DM_PELSWIDTH, DM_POSITION, EDS_ROTATEDMODE, ENUM_CURRENT_SETTINGS,
    EnumDisplaySettingsExW, GetDC, GetDeviceCaps, LOGPIXELSX, ReleaseDC,
};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    IMMDeviceEnumerator, MMDeviceEnumerator, eCapture, eConsole,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::System::Power::{
    GetSystemPowerStatus, PowerGetActiveScheme, PowerReadACValueIndex, PowerReadDCValueIndex,
    PowerSetActiveScheme, PowerWriteACValueIndex, PowerWriteDCValueIndex, SYSTEM_POWER_STATUS,
};
use windows::Win32::System::SystemInformation::{
    ComputerNamePhysicalDnsHostname, SetComputerNameExW,
};
use windows::Win32::UI::Shell::{SHQUERYRBINFO, SHQueryRecycleBinW};
use windows::core::{GUID, PCSTR, PCWSTR};

// ============================================================================
// 1–4. Display: DPI Scaling, Orientation, Multi-Display Topology, Primary, HDR
// ============================================================================

const DPI_STEPS: &[u32] = &[100, 125, 150, 175, 200, 225, 250, 300, 350, 400, 450, 500];
const DISPLAYCONFIG_DEVICE_INFO_GET_DPI_SCALE: i32 = -3;
const DISPLAYCONFIG_DEVICE_INFO_SET_DPI_SCALE: i32 = -4;

#[repr(C)]
struct DisplayConfigSourceDpiScaleGet {
    header: DISPLAYCONFIG_DEVICE_INFO_HEADER,
    min_scale_rel: i32,
    cur_scale_rel: i32,
    max_scale_rel: i32,
}

#[repr(C)]
struct DisplayConfigSourceDpiScaleSet {
    header: DISPLAYCONFIG_DEVICE_INFO_HEADER,
    scale_rel: i32,
}

#[repr(C)]
struct DisplayConfigGetAdvancedColorInfo {
    header: DISPLAYCONFIG_DEVICE_INFO_HEADER,
    value: u32,
    color_encoding: u32,
    bits_per_color_channel: u32,
}

#[repr(C)]
struct DisplayConfigSetAdvancedColorState {
    header: DISPLAYCONFIG_DEVICE_INFO_HEADER,
    value: u32,
}

#[derive(Debug, Clone)]
pub struct DisplayAdvancedState {
    pub dpi_percent: u32,
    pub is_custom_dpi: bool,
    pub available_dpi: Vec<u32>,
    /// 0 = 0° (Landscape), 1 = 90° (Portrait), 2 = 180°, 3 = 270°
    pub orientation: u32,
    pub hdr_supported: bool,
    pub hdr_enabled: bool,
}

fn active_display_paths() -> Vec<DISPLAYCONFIG_PATH_INFO> {
    unsafe {
        let mut path_count = 0u32;
        let mut mode_count = 0u32;
        if GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut path_count, &mut mode_count).0
            != 0
        {
            return Vec::new();
        }
        let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); path_count as usize];
        let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); mode_count as usize];
        if QueryDisplayConfig(
            QDC_ONLY_ACTIVE_PATHS,
            &mut path_count,
            paths.as_mut_ptr(),
            &mut mode_count,
            modes.as_mut_ptr(),
            None,
        )
        .0 != 0
        {
            return Vec::new();
        }
        paths.truncate(path_count as usize);
        paths
    }
}

fn path_for_device(device_name: &str) -> Option<DISPLAYCONFIG_PATH_INFO> {
    let paths = active_display_paths();
    if device_name.is_empty() {
        return paths.into_iter().next();
    }
    for p in &paths {
        unsafe {
            let mut src_name = DISPLAYCONFIG_SOURCE_DEVICE_NAME {
                header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                    r#type: DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
                    size: std::mem::size_of::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>() as u32,
                    adapterId: p.sourceInfo.adapterId,
                    id: p.sourceInfo.id,
                },
                viewGdiDeviceName: [0u16; 32],
            };
            if DisplayConfigGetDeviceInfo(&mut src_name.header as *mut _) == 0 {
                let gdi = crate::reg::from_wide_slice(&src_name.viewGdiDeviceName);
                if gdi.eq_ignore_ascii_case(device_name) {
                    return Some(*p);
                }
            }
        }
    }
    paths.into_iter().next()
}

pub fn query_display_advanced(device_name: &str) -> DisplayAdvancedState {
    let mut dpi_percent = 100u32;
    let mut available_dpi = vec![100, 125, 150, 175, 200, 225, 250];
    let mut hdr_supported = false;
    let mut hdr_enabled = false;

    if let Some(p) = path_for_device(device_name) {
        unsafe {
            let mut get_dpi = DisplayConfigSourceDpiScaleGet {
                header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                    r#type: DISPLAYCONFIG_DEVICE_INFO_TYPE(DISPLAYCONFIG_DEVICE_INFO_GET_DPI_SCALE),
                    size: std::mem::size_of::<DisplayConfigSourceDpiScaleGet>() as u32,
                    adapterId: p.sourceInfo.adapterId,
                    id: p.sourceInfo.id,
                },
                min_scale_rel: 0,
                cur_scale_rel: 0,
                max_scale_rel: 0,
            };
            if DisplayConfigGetDeviceInfo(&mut get_dpi.header as *mut _) == 0 {
                let rec_idx = (-get_dpi.min_scale_rel).max(0) as usize;
                let max_idx = (rec_idx as i32 + get_dpi.max_scale_rel)
                    .clamp(0, (DPI_STEPS.len() - 1) as i32) as usize;
                available_dpi = DPI_STEPS[..=max_idx.min(6)].to_vec();
                if get_dpi.cur_scale_rel >= get_dpi.min_scale_rel
                    && get_dpi.cur_scale_rel <= get_dpi.max_scale_rel
                {
                    let cur_idx = (rec_idx as i32 + get_dpi.cur_scale_rel)
                        .clamp(0, (DPI_STEPS.len() - 1) as i32) as usize;
                    dpi_percent = DPI_STEPS[cur_idx];
                } else {
                    // Custom DPI scale active (Windows returns sentinel 123456)
                    let hdc = GetDC(None);
                    if !hdc.is_invalid() {
                        let sys_dpi = GetDeviceCaps(Some(hdc), LOGPIXELSX);
                        let _ = ReleaseDC(None, hdc);
                        if sys_dpi >= 96 {
                            dpi_percent = ((sys_dpi as u32) * 100 + 48) / 96;
                        }
                    }
                }
            } else {
                let hdc = GetDC(None);
                if !hdc.is_invalid() {
                    let sys_dpi = GetDeviceCaps(Some(hdc), LOGPIXELSX);
                    let _ = ReleaseDC(None, hdc);
                    if sys_dpi >= 96 {
                        dpi_percent = ((sys_dpi as u32) * 100 + 48) / 96;
                    }
                }
            }

            let mut hdr_info = DisplayConfigGetAdvancedColorInfo {
                header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                    r#type: DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO,
                    size: std::mem::size_of::<DisplayConfigGetAdvancedColorInfo>() as u32,
                    adapterId: p.targetInfo.adapterId,
                    id: p.targetInfo.id,
                },
                value: 0,
                color_encoding: 0,
                bits_per_color_channel: 0,
            };
            if DisplayConfigGetDeviceInfo(&mut hdr_info.header as *mut _) == 0 {
                hdr_supported = (hdr_info.value & 0x1) != 0;
                hdr_enabled = (hdr_info.value & 0x2) != 0;
            }
        }
    }

    let custom_dpi_flag = read_dword(Hive::Hkcu, r"Control Panel\Desktop", "Win8DpiScaling")
        .unwrap_or(0)
        != 0;
    let custom_log_pixels = read_dword(Hive::Hkcu, r"Control Panel\Desktop", "LogPixels");
    let is_custom_dpi = custom_dpi_flag && custom_log_pixels.map(|v| v >= 96).unwrap_or(false);
    if is_custom_dpi {
        if let Some(lp) = custom_log_pixels {
            dpi_percent = (lp * 100 + 48) / 96;
        }
    }

    let orientation = query_display_orientation(device_name);
    DisplayAdvancedState {
        dpi_percent,
        is_custom_dpi,
        available_dpi,
        orientation,
        hdr_supported,
        hdr_enabled,
    }
}

/// Sets a Windows custom global DPI scaling factor (100%–500%, e.g. 115%, 135%).
pub fn set_custom_dpi_scale_percent(percent: u32) -> Result<()> {
    if !(100..=500).contains(&percent) {
        return Err(anyhow!(
            "{}",
            rws_core::t_cur(
                "自定义缩放比例必须在 100% 至 500% 之间",
                "自訂縮放比例必須介於 100% 至 500% 之間",
                "Custom DPI scaling must be between 100% and 500%",
            )
        ));
    }
    let log_pixels = (96 * percent + 50) / 100;
    write_dword(Hive::Hkcu, r"Control Panel\Desktop", "Win8DpiScaling", 1)?;
    write_dword(Hive::Hkcu, r"Control Panel\Desktop", "LogPixels", log_pixels)?;
    write_dword(Hive::Hkcu, r"Control Panel\Desktop", "DpiScalingVer", 0x0000_1018)?;
    broadcast_setting_change("Desktop");
    Ok(())
}

/// Clears custom global DPI scaling so per-monitor preset scaling takes effect immediately.
pub fn clear_custom_dpi_scale() -> Result<()> {
    write_dword(Hive::Hkcu, r"Control Panel\Desktop", "Win8DpiScaling", 0)?;
    let _ = delete_value(Hive::Hkcu, r"Control Panel\Desktop", "LogPixels");
    broadcast_setting_change("Desktop");
    Ok(())
}

pub fn set_dpi_scale_percent(target_percent: u32) -> Result<()> {
    set_dpi_scale_percent_for("", target_percent)
}

pub fn set_dpi_scale_percent_for(device_name: &str, target_percent: u32) -> Result<()> {
    let target_idx = DPI_STEPS
        .iter()
        .position(|&v| v == target_percent)
        .ok_or_else(|| anyhow!("{}", rws_core::t_cur("不支持该缩放比例", "不支援此縮放比例", "Unsupported DPI scale")))?;
    let p = path_for_device(device_name).ok_or_else(|| {
        anyhow!("{}", rws_core::t_cur("未找到活动显示器", "找不到使用中的顯示器", "No active display found"))
    })?;
    unsafe {
        let mut get_dpi = DisplayConfigSourceDpiScaleGet {
            header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                r#type: DISPLAYCONFIG_DEVICE_INFO_TYPE(DISPLAYCONFIG_DEVICE_INFO_GET_DPI_SCALE),
                size: std::mem::size_of::<DisplayConfigSourceDpiScaleGet>() as u32,
                adapterId: p.sourceInfo.adapterId,
                id: p.sourceInfo.id,
            },
            min_scale_rel: 0,
            cur_scale_rel: 0,
            max_scale_rel: 0,
        };
        if DisplayConfigGetDeviceInfo(&mut get_dpi.header as *mut _) != 0 {
            return Err(anyhow!(
                "{}",
                rws_core::t_cur("读取显示器 DPI 配置失败", "讀取顯示器 DPI 設定失敗", "Failed to read display DPI config")
            ));
        }
        let rec_idx = (-get_dpi.min_scale_rel).max(0);
        let rel = (target_idx as i32 - rec_idx).clamp(get_dpi.min_scale_rel, get_dpi.max_scale_rel);
        let mut set_dpi = DisplayConfigSourceDpiScaleSet {
            header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                r#type: DISPLAYCONFIG_DEVICE_INFO_TYPE(DISPLAYCONFIG_DEVICE_INFO_SET_DPI_SCALE),
                size: std::mem::size_of::<DisplayConfigSourceDpiScaleSet>() as u32,
                adapterId: p.sourceInfo.adapterId,
                id: p.sourceInfo.id,
            },
            scale_rel: rel,
        };
        let ret = DisplayConfigSetDeviceInfo(&mut set_dpi.header as *mut _);
        if ret == 0 {
            if read_dword(Hive::Hkcu, r"Control Panel\Desktop", "Win8DpiScaling").unwrap_or(0) != 0
            {
                let _ = clear_custom_dpi_scale();
            }
            Ok(())
        } else {
            Err(anyhow!(
                "{}",
                rws_core::t_cur_owned(
                    format!("设置缩放比例失败（错误代码：0x{:08X}）", ret as u32),
                    format!("設定縮放比例失敗（錯誤代碼：0x{:08X}）", ret as u32),
                    format!("Failed to set DPI scale (0x{:08X})", ret as u32),
                )
            ))
        }
    }
}

pub fn query_display_orientation(device_name: &str) -> u32 {
    if device_name.is_empty() {
        return 0;
    }
    let dev_w = to_wide(device_name);
    let mut dm = DEVMODEW {
        dmSize: std::mem::size_of::<DEVMODEW>() as u16,
        ..Default::default()
    };
    unsafe {
        if EnumDisplaySettingsExW(PCWSTR(dev_w.as_ptr()), ENUM_CURRENT_SETTINGS, &mut dm, Default::default())
            .as_bool()
        {
            dm.Anonymous1.Anonymous2.dmDisplayOrientation.0
        } else {
            0
        }
    }
}

pub fn set_display_orientation(device_name: &str, orientation: u32) -> Result<()> {
    let dev_w = to_wide(device_name);
    let mut dm = DEVMODEW {
        dmSize: std::mem::size_of::<DEVMODEW>() as u16,
        ..Default::default()
    };
    unsafe {
        if !EnumDisplaySettingsExW(
            PCWSTR(dev_w.as_ptr()),
            ENUM_CURRENT_SETTINGS,
            &mut dm,
            EDS_ROTATEDMODE,
        )
        .as_bool()
        {
            return Err(anyhow!(
                "{}",
                rws_core::t_cur("无法读取当前显示器方向", "無法讀取目前顯示器方向", "Failed to read current display orientation")
            ));
        }
        let old_o = dm.Anonymous1.Anonymous2.dmDisplayOrientation.0;
        let new_o = orientation.min(3);
        if (old_o % 2) != (new_o % 2) {
            std::mem::swap(&mut dm.dmPelsWidth, &mut dm.dmPelsHeight);
        }
        dm.Anonymous1.Anonymous2.dmDisplayOrientation.0 = new_o;
        if dm.dmBitsPerPel == 0 {
            dm.dmBitsPerPel = 32;
        }
        dm.dmFields = DM_DISPLAYORIENTATION | DM_PELSWIDTH | DM_PELSHEIGHT;
        let mut res = ChangeDisplaySettingsExW(
            PCWSTR(dev_w.as_ptr()),
            Some(&mut dm),
            None,
            CDS_UPDATEREGISTRY | CDS_NORESET,
            None,
        );
        if res == DISP_CHANGE_SUCCESSFUL {
            res = ChangeDisplaySettingsExW(None, None, None, Default::default(), None);
        }
        if res != DISP_CHANGE_SUCCESSFUL {
            dm.dmFields = DM_DISPLAYORIENTATION
                | DM_PELSWIDTH
                | DM_PELSHEIGHT
                | DM_DISPLAYFREQUENCY
                | DM_BITSPERPEL;
            res = ChangeDisplaySettingsExW(
                PCWSTR(dev_w.as_ptr()),
                Some(&mut dm),
                None,
                CDS_UPDATEREGISTRY,
                None,
            );
        }
        if res == DISP_CHANGE_SUCCESSFUL {
            Ok(())
        } else {
            Err(anyhow!(
                "{}",
                rws_core::t_cur_owned(
                    format!("修改屏幕方向失败（错误码 {:?}）", res),
                    format!("變更螢幕方向失敗（錯誤碼 {:?}）", res),
                    format!("Failed to change screen orientation ({:?})", res),
                )
            ))
        }
    }
}

/// Queries the real active Windows multi-display projection topology (`internal` / `clone` / `extend` / `external`).
pub fn query_multi_display_topology() -> String {
    let active = active_display_paths();
    if active.len() > 1 {
        let mut unique_sources = std::collections::HashSet::new();
        for p in &active {
            unique_sources.insert((
                p.sourceInfo.adapterId.HighPart,
                p.sourceInfo.adapterId.LowPart,
                p.sourceInfo.id,
            ));
        }
        return if unique_sources.len() == 1 {
            "clone".to_string()
        } else {
            "extend".to_string()
        };
    }

    unsafe {
        let mut path_count = 0u32;
        let mut mode_count = 0u32;
        if GetDisplayConfigBufferSizes(QDC_DATABASE_CURRENT, &mut path_count, &mut mode_count).0 == 0
        {
            let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); path_count as usize];
            let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); mode_count as usize];
            let mut topo = DISPLAYCONFIG_TOPOLOGY_ID::default();
            if QueryDisplayConfig(
                QDC_DATABASE_CURRENT,
                &mut path_count,
                paths.as_mut_ptr(),
                &mut mode_count,
                modes.as_mut_ptr(),
                Some(&mut topo),
            )
            .0 == 0
            {
                if topo == DISPLAYCONFIG_TOPOLOGY_INTERNAL {
                    return "internal".to_string();
                } else if topo == DISPLAYCONFIG_TOPOLOGY_CLONE {
                    return "clone".to_string();
                } else if topo == DISPLAYCONFIG_TOPOLOGY_EXTERNAL {
                    return "external".to_string();
                } else if topo == DISPLAYCONFIG_TOPOLOGY_EXTEND {
                    return "extend".to_string();
                }
            }
        }
    }
    "internal".to_string()
}

pub fn set_multi_display_topology(mode: &str) -> Result<()> {
    let topo = match mode {
        "internal" => SDC_TOPOLOGY_INTERNAL,
        "clone" => SDC_TOPOLOGY_CLONE,
        "external" => SDC_TOPOLOGY_EXTERNAL,
        _ => SDC_TOPOLOGY_EXTEND,
    };
    let ret = unsafe { SetDisplayConfig(None, None, SDC_APPLY | topo) };
    if ret == 0 {
        Ok(())
    } else {
        Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("切换多显示器模式失败（错误代码：0x{:08X}）", ret as u32),
                format!("切換多顯示器模式失敗（錯誤代碼：0x{:08X}）", ret as u32),
                format!("Failed to switch display topology (0x{:08X})", ret as u32),
            )
        ))
    }
}

pub fn set_primary_display(target_device: &str, all_devices: &[String]) -> Result<()> {
    let target_w = to_wide(target_device);
    let mut target_dm = DEVMODEW {
        dmSize: std::mem::size_of::<DEVMODEW>() as u16,
        ..Default::default()
    };
    unsafe {
        if !EnumDisplaySettingsExW(
            PCWSTR(target_w.as_ptr()),
            ENUM_CURRENT_SETTINGS,
            &mut target_dm,
            Default::default(),
        )
        .as_bool()
        {
            return Err(anyhow!(
                "{}",
                rws_core::t_cur("无法读取目标显示器配置", "無法讀取目標顯示器設定", "Unable to read target display settings")
            ));
        }
        let ox = target_dm.Anonymous1.Anonymous2.dmPosition.x;
        let oy = target_dm.Anonymous1.Anonymous2.dmPosition.y;
        for dev in all_devices {
            let dw = to_wide(dev);
            let mut dm = DEVMODEW {
                dmSize: std::mem::size_of::<DEVMODEW>() as u16,
                ..Default::default()
            };
            if EnumDisplaySettingsExW(PCWSTR(dw.as_ptr()), ENUM_CURRENT_SETTINGS, &mut dm, Default::default())
                .as_bool()
            {
                dm.Anonymous1.Anonymous2.dmPosition.x -= ox;
                dm.Anonymous1.Anonymous2.dmPosition.y -= oy;
                dm.dmFields |= DM_POSITION;
                let mut flags = CDS_UPDATEREGISTRY | CDS_NORESET;
                if dev.eq_ignore_ascii_case(target_device) {
                    flags |= CDS_SET_PRIMARY;
                }
                let _ = ChangeDisplaySettingsExW(PCWSTR(dw.as_ptr()), Some(&mut dm), None, flags, None);
            }
        }
        let res = ChangeDisplaySettingsExW(None, None, None, Default::default(), None);
        if res == DISP_CHANGE_SUCCESSFUL {
            Ok(())
        } else {
            Err(anyhow!(
                "{}",
                rws_core::t_cur("切换主显示器失败", "切換主顯示器失敗", "Failed to set primary display")
            ))
        }
    }
}

pub fn set_hdr_enabled(enabled: bool) -> Result<()> {
    set_hdr_enabled_for("", enabled)
}

pub fn set_hdr_enabled_for(device_name: &str, enabled: bool) -> Result<()> {
    let p = path_for_device(device_name).ok_or_else(|| {
        anyhow!("{}", rws_core::t_cur("未找到活动显示器", "找不到使用中的顯示器", "No active display found"))
    })?;
    unsafe {
        let mut req = DisplayConfigSetAdvancedColorState {
            header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                r#type: DISPLAYCONFIG_DEVICE_INFO_SET_ADVANCED_COLOR_STATE,
                size: std::mem::size_of::<DisplayConfigSetAdvancedColorState>() as u32,
                adapterId: p.targetInfo.adapterId,
                id: p.targetInfo.id,
            },
            value: if enabled { 1 } else { 0 },
        };
        let ret = DisplayConfigSetDeviceInfo(&mut req.header as *mut _);
        if ret == 0 {
            Ok(())
        } else {
            Err(anyhow!(
                "{}",
                rws_core::t_cur(
                    "当前显示器或连接线不支持 HDR 开关",
                    "目前顯示器或連接線不支援 HDR 開關",
                    "Current display or cable does not support HDR",
                )
            ))
        }
    }
}

/// Applies custom multi-monitor `(device_name, pos_x, pos_y)` positions atomically.
pub fn apply_display_layout(positions: &[(String, i32, i32)]) -> Result<()> {
    if positions.is_empty() {
        return Ok(());
    }
    unsafe {
        for (dev, x, y) in positions {
            let dw = to_wide(dev);
            let mut dm = DEVMODEW {
                dmSize: std::mem::size_of::<DEVMODEW>() as u16,
                ..Default::default()
            };
            if EnumDisplaySettingsExW(
                PCWSTR(dw.as_ptr()),
                ENUM_CURRENT_SETTINGS,
                &mut dm,
                Default::default(),
            )
            .as_bool()
            {
                dm.Anonymous1.Anonymous2.dmPosition.x = *x;
                dm.Anonymous1.Anonymous2.dmPosition.y = *y;
                dm.dmFields |= DM_POSITION;
                let _ = ChangeDisplaySettingsExW(
                    PCWSTR(dw.as_ptr()),
                    Some(&mut dm),
                    None,
                    CDS_UPDATEREGISTRY | CDS_NORESET,
                    None,
                );
            }
        }
        let res = ChangeDisplaySettingsExW(None, None, None, Default::default(), None);
        if res == DISP_CHANGE_SUCCESSFUL {
            Ok(())
        } else {
            Err(anyhow!(
                "{}",
                rws_core::t_cur_owned(
                    format!("应用多显示器排列失败（错误码 {:?}）", res),
                    format!("套用多顯示器排列失敗（錯誤碼 {:?}）", res),
                    format!("Failed to apply display arrangement ({:?})", res),
                )
            ))
        }
    }
}

/// Detaches a secondary display cleanly via Windows 10/11 CCD `SetDisplayConfig`.
pub fn disconnect_display(device_name: &str) -> Result<()> {
    unsafe {
        let mut path_count = 0u32;
        let mut mode_count = 0u32;
        if GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut path_count, &mut mode_count).0 != 0
        {
            return Err(anyhow!(
                "{}",
                rws_core::t_cur("无法读取当前显示器路径", "無法讀取目前顯示器路徑", "Failed to query active display paths")
            ));
        }
        let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); path_count as usize];
        let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); mode_count as usize];
        if QueryDisplayConfig(
            QDC_ONLY_ACTIVE_PATHS,
            &mut path_count,
            paths.as_mut_ptr(),
            &mut mode_count,
            modes.as_mut_ptr(),
            None,
        )
        .0 != 0
        {
            return Err(anyhow!(
                "{}",
                rws_core::t_cur("读取显示器配置失败", "讀取顯示器設定失敗", "Failed to query display configuration")
            ));
        }
        paths.truncate(path_count as usize);
        modes.truncate(mode_count as usize);

        if paths.len() <= 1 {
            return Err(anyhow!(
                "{}",
                rws_core::t_cur("无法断开唯一的活动显示器", "無法中斷唯一的作用中顯示器", "Cannot disconnect the only active display")
            ));
        }

        let mut remaining = Vec::with_capacity(paths.len());
        let mut removed_any = false;
        for p in paths {
            let mut src_name = DISPLAYCONFIG_SOURCE_DEVICE_NAME {
                header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                    r#type: DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
                    size: std::mem::size_of::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>() as u32,
                    adapterId: p.sourceInfo.adapterId,
                    id: p.sourceInfo.id,
                },
                viewGdiDeviceName: [0u16; 32],
            };
            let is_target = if DisplayConfigGetDeviceInfo(&mut src_name.header as *mut _) == 0 {
                crate::reg::from_wide_slice(&src_name.viewGdiDeviceName)
                    .eq_ignore_ascii_case(device_name)
            } else {
                false
            };
            if is_target {
                removed_any = true;
            } else {
                remaining.push(p);
            }
        }
        if !removed_any || remaining.is_empty() {
            return Err(anyhow!(
                "{}",
                rws_core::t_cur(
                    "未找到可断开的目标副显示器",
                    "找不到可中斷的目標副顯示器",
                    "Target secondary display not found or cannot be disconnected",
                )
            ));
        }

        let mut ret = SetDisplayConfig(
            Some(&remaining),
            Some(&modes),
            SDC_APPLY | SDC_USE_SUPPLIED_DISPLAY_CONFIG | SDC_SAVE_TO_DATABASE | SDC_ALLOW_CHANGES,
        );
        if ret != 0 {
            // Fallback: let Windows CCD recompute modes for remaining paths cleanly
            for p in &mut remaining {
                p.sourceInfo.Anonymous.modeInfoIdx = 0xFFFF_FFFF;
                p.targetInfo.Anonymous.modeInfoIdx = 0xFFFF_FFFF;
            }
            ret = SetDisplayConfig(
                Some(&remaining),
                None,
                SDC_APPLY | SDC_USE_SUPPLIED_DISPLAY_CONFIG | SDC_SAVE_TO_DATABASE | SDC_ALLOW_CHANGES,
            );
        }
        if ret == 0 {
            Ok(())
        } else {
            Err(anyhow!(
                "{}",
                rws_core::t_cur_owned(
                    format!("断开该显示器失败（错误代码：0x{:08X}）", ret as u32),
                    format!("中斷此顯示器失敗（錯誤代碼：0x{:08X}）", ret as u32),
                    format!("Failed to disconnect display (0x{:08X})", ret as u32),
                )
            ))
        }
    }
}

#[derive(Debug, Clone)]
pub struct SoundSchemeItem {
    pub key: String,
    pub display_name: String,
}

/// Enumerates Windows sound schemes from `HKCU\AppEvents\Schemes\Names`.
pub fn query_sound_schemes() -> Vec<SoundSchemeItem> {
    let mut out = Vec::new();
    for key in enum_subkeys(Hive::Hkcu, r"AppEvents\Schemes\Names") {
        let raw = read_string(Hive::Hkcu, &format!(r"AppEvents\Schemes\Names\{}", key), "")
            .unwrap_or_else(|| key.clone());
        let label = if key.eq_ignore_ascii_case(".Default") {
            rws_core::t_cur("Windows 默认", "Windows 預設", "Windows Default").to_string()
        } else if key.eq_ignore_ascii_case(".None") {
            rws_core::t_cur("无声", "無音效", "No Sounds").to_string()
        } else if raw.starts_with('@') {
            key.trim_start_matches('.').to_string()
        } else {
            raw
        };
        out.push(SoundSchemeItem {
            key,
            display_name: label,
        });
    }
    if out.is_empty() {
        out.push(SoundSchemeItem {
            key: ".Default".into(),
            display_name: rws_core::t_cur("Windows 默认", "Windows 預設", "Windows Default").into(),
        });
        out.push(SoundSchemeItem {
            key: ".None".into(),
            display_name: rws_core::t_cur("无声", "無音效", "No Sounds").into(),
        });
    }
    out
}

/// Applies a Windows sound scheme by copying its event sound paths to `.Current` across all app events.
pub fn apply_sound_scheme(scheme_key: &str) -> Result<()> {
    write_string(Hive::Hkcu, r"AppEvents\Schemes", "", scheme_key)?;
    let apps_root = r"AppEvents\Schemes\Apps";
    for app in enum_subkeys(Hive::Hkcu, apps_root) {
        let app_path = format!(r"{}\{}", apps_root, app);
        for ev in enum_subkeys(Hive::Hkcu, &app_path) {
            let ev_path = format!(r"{}\{}", app_path, ev);
            let target_val = if scheme_key.eq_ignore_ascii_case(".None") {
                String::new()
            } else {
                read_string(Hive::Hkcu, &format!(r"{}\{}", ev_path, scheme_key), "")
                    .unwrap_or_default()
            };
            let _ = write_string(Hive::Hkcu, &format!(r"{}\.Current", ev_path), "", &target_val);
        }
    }
    broadcast_setting_change("Sounds");
    Ok(())
}

/// Opens classic Windows Sounds event configurator (`mmsys.cpl,,2`).
pub fn open_sound_events_cpl() -> Result<()> {
    crate::reg::shell_execute_open("control.exe", Some("mmsys.cpl,,2"))
}

/// Briefly shows large Windows-style monitor number overlays (`1`, `2`, `3`) on each physical screen.
pub fn identify_displays(displays: &[crate::DisplayInfo]) {
    let items: Vec<(usize, i32, i32, u32, u32)> = displays
        .iter()
        .map(|d| (d.display_index, d.pos_x, d.pos_y, d.width, d.height))
        .collect();
    std::thread::spawn(move || {
        use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
        use windows::Win32::Graphics::Gdi::{
            BeginPaint, CreateFontW, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint,
            FillRect, FW_BOLD, PAINTSTRUCT, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
            DT_CENTER, DT_SINGLELINE, DT_VCENTER,
        };
        use windows::Win32::UI::WindowsAndMessaging::{
            CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, PeekMessageW,
            RegisterClassW, ShowWindow, TranslateMessage, UnregisterClassW, MSG, PM_REMOVE,
            SW_SHOWNOACTIVATE, WM_PAINT, WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
            WS_EX_TOPMOST, WS_POPUP,
        };

        unsafe extern "system" fn wnd_proc(
            hwnd: HWND,
            msg: u32,
            wparam: WPARAM,
            lparam: LPARAM,
        ) -> LRESULT {
            unsafe {
                if msg == WM_PAINT {
                    let mut ps = PAINTSTRUCT::default();
                    let hdc = BeginPaint(hwnd, &mut ps);
                    let mut rc = RECT::default();
                    let _ = windows::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut rc);
                    let bg = CreateSolidBrush(COLORREF(0x0026201C));
                    let _ = FillRect(hdc, &rc, bg);
                    let _ = DeleteObject(bg.into());

                    let mut title = [0u16; 16];
                    let len = windows::Win32::UI::WindowsAndMessaging::GetWindowTextW(
                        hwnd,
                        &mut title,
                    );
                    let face = to_wide("Segoe UI");
                    let font = CreateFontW(
                        96,
                        0,
                        0,
                        0,
                        FW_BOLD.0 as i32,
                        0,
                        0,
                        0,
                        windows::Win32::Graphics::Gdi::FONT_CHARSET(0),
                        windows::Win32::Graphics::Gdi::FONT_OUTPUT_PRECISION(0),
                        windows::Win32::Graphics::Gdi::FONT_CLIP_PRECISION(0),
                        windows::Win32::Graphics::Gdi::FONT_QUALITY(0),
                        0,
                        PCWSTR(face.as_ptr()),
                    );
                    let old = SelectObject(hdc, font.into());
                    SetBkMode(hdc, TRANSPARENT);
                    SetTextColor(hdc, COLORREF(0x00FFFFFF));
                    let _ = DrawTextW(
                        hdc,
                        &mut title[..len as usize],
                        &mut rc,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                    );
                    SelectObject(hdc, old);
                    let _ = DeleteObject(font.into());
                    let _ = EndPaint(hwnd, &ps);
                    return LRESULT(0);
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
        }

        let cls_name = to_wide("RwsIdentifyDisplayOverlay");
        unsafe {
            let hinst = GetModuleHandleW(None).unwrap_or_default();
            let wc = WNDCLASSW {
                lpfnWndProc: Some(wnd_proc),
                hInstance: hinst.into(),
                lpszClassName: PCWSTR(cls_name.as_ptr()),
                ..Default::default()
            };
            let _ = RegisterClassW(&wc);

            let mut hwnds = Vec::new();
            for (idx, x, y, _w, h) in items {
                let txt = to_wide(&idx.to_string());
                let box_w = 180;
                let box_h = 140;
                let ox = x + 48;
                let oy = y + (h as i32).saturating_sub(box_h + 72);
                if let Ok(hwnd) = CreateWindowExW(
                    WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                    PCWSTR(cls_name.as_ptr()),
                    PCWSTR(txt.as_ptr()),
                    WS_POPUP,
                    ox,
                    oy,
                    box_w,
                    box_h,
                    None,
                    None,
                    Some(hinst.into()),
                    None,
                ) {
                    let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                    hwnds.push(hwnd);
                }
            }

            let start = std::time::Instant::now();
            let mut msg = MSG::default();
            while start.elapsed() < std::time::Duration::from_millis(2400) {
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                std::thread::sleep(std::time::Duration::from_millis(25));
            }

            for hwnd in hwnds {
                let _ = DestroyWindow(hwnd);
            }
            let _ = UnregisterClassW(PCWSTR(cls_name.as_ptr()), Some(hinst.into()));
        }
    });
}

// ============================================================================
// 5–6. Sound: Microphone Volume/Mute, Sound Scheme, Spatial Audio, Enhancements
// ============================================================================

#[derive(Debug, Clone)]
pub struct SoundExtrasState {
    pub input_volume_percent: u32,
    pub input_muted: bool,
    pub sound_scheme: String, // ".Default" or ".None"
    pub spatial_sonic_enabled: bool,
    pub audio_enhancements_enabled: bool,
}

fn with_capture_endpoint<T, F>(f: F) -> Result<T>
where
    F: FnOnce(&IAudioEndpointVolume) -> Result<T>,
{
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let device = enumerator.GetDefaultAudioEndpoint(eCapture, eConsole)?;
        let endpoint: IAudioEndpointVolume = device.Activate(CLSCTX_ALL, None)?;
        f(&endpoint)
    }
}

pub fn query_sound_extras() -> SoundExtrasState {
    let (input_volume_percent, input_muted) = with_capture_endpoint(|ep| unsafe {
        let v = (ep.GetMasterVolumeLevelScalar()? * 100.0).round().clamp(0.0, 100.0) as u32;
        let m = ep.GetMute()?.as_bool();
        Ok((v, m))
    })
    .unwrap_or((80, false));

    let sound_scheme = read_string(Hive::Hkcu, r"AppEvents\Schemes", "")
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| ".Default".into());
    let spatial_sonic_enabled = read_dword(
        Hive::Hkcu,
        r"Software\Microsoft\Multimedia\Audio\SpatialAudio",
        "WindowsSonicEnabled",
    )
    .unwrap_or(0)
        != 0;
    let audio_enhancements_enabled = read_dword(
        Hive::Hkcu,
        r"Software\Microsoft\Multimedia\Audio",
        "EnableAudioEnhancements",
    )
    .unwrap_or(1)
        != 0;

    SoundExtrasState {
        input_volume_percent,
        input_muted,
        sound_scheme,
        spatial_sonic_enabled,
        audio_enhancements_enabled,
    }
}

pub fn set_input_master_volume(percent: u32) -> Result<()> {
    let scalar = (percent.min(100) as f32) / 100.0;
    with_capture_endpoint(|ep| unsafe {
        ep.SetMasterVolumeLevelScalar(scalar, std::ptr::null())?;
        Ok(())
    })
}

pub fn set_input_master_mute(muted: bool) -> Result<()> {
    with_capture_endpoint(|ep| unsafe {
        ep.SetMute(muted, std::ptr::null())?;
        Ok(())
    })
}

pub fn set_sound_scheme(no_sounds: bool) -> Result<()> {
    let scheme = if no_sounds { ".None" } else { ".Default" };
    write_string(Hive::Hkcu, r"AppEvents\Schemes", "", scheme)?;
    broadcast_setting_change("AppEvents");
    Ok(())
}

pub fn set_spatial_sonic(enabled: bool) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        r"Software\Microsoft\Multimedia\Audio\SpatialAudio",
        "WindowsSonicEnabled",
        if enabled { 1 } else { 0 },
    )?;
    broadcast_setting_change("Audio");
    Ok(())
}

pub fn set_audio_enhancements(enabled: bool) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        r"Software\Microsoft\Multimedia\Audio",
        "EnableAudioEnhancements",
        if enabled { 1 } else { 0 },
    )?;
    // Also update DisableSysFx on active render devices if writable (admin)
    let render_root = r"SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Render";
    for dev in enum_subkeys(Hive::Hklm, render_root) {
        let fx = format!(r"{}\{}\FxProperties", render_root, dev);
        let _ = write_dword(
            Hive::Hklm,
            &fx,
            "{1da5d803-d492-4edd-8c23-e0c0ffee7f0e},5",
            if enabled { 0 } else { 1 },
        );
    }
    Ok(())
}

// ============================================================================
// 7–9. Power Mode Overlay, Lid/Power Button Actions, Battery Saver Threshold
// ============================================================================

const OVERLAY_EFFICIENCY: GUID = GUID::from_u128(0x961cc777_2547_4f9d_8174_7d86181b8a7a);
const OVERLAY_BALANCED: GUID = GUID::from_u128(0x00000000_0000_0000_0000_000000000000);
const OVERLAY_PERFORMANCE: GUID = GUID::from_u128(0xded574b5_45a0_4f42_8737_46345c09c238);

const SUB_BUTTONS: GUID = GUID::from_u128(0x4f971e89_eebd_4455_a8de_9e59040e7347);
const LID_ACTION: GUID = GUID::from_u128(0x5ca83367_6e45_459f_a27b_476b1d01c936);
const PBUTTON_ACTION: GUID = GUID::from_u128(0x7648efa3_dd9c_4e3e_b566_50f929386280);

const SUB_ENERGY_SAVER: GUID = GUID::from_u128(0xde830923_a562_41af_a086_e3a2c6bad2da);
const ES_BATT_THRESHOLD: GUID = GUID::from_u128(0xe69653ca_cf7f_4f05_aa73_cb833fa90ad4);

#[derive(Debug, Clone)]
pub struct PowerExtrasState {
    /// "efficiency" | "balanced" | "performance"
    pub power_mode: String,
    /// 0=Nothing, 1=Sleep, 2=Hibernate, 3=Shutdown
    pub lid_action: u32,
    pub power_button_action: u32,
    /// 0..=100 (0 = never auto battery saver)
    pub battery_saver_threshold: u32,
    pub battery_remaining_mins: Option<u32>,
    pub battery_saver_active: bool,
}

fn active_scheme() -> Option<GUID> {
    unsafe {
        let mut ptr: *mut GUID = std::ptr::null_mut();
        if PowerGetActiveScheme(None, &mut ptr).is_ok() && !ptr.is_null() {
            let g = *ptr;
            let _ = windows::Win32::Foundation::LocalFree(Some(windows::Win32::Foundation::HLOCAL(
                ptr as *mut _,
            )));
            Some(g)
        } else {
            None
        }
    }
}

pub fn query_power_extras() -> PowerExtrasState {
    let mut power_mode = "balanced".to_string();
    unsafe {
        let dll = to_wide("powrprof.dll");
        if let Ok(hmod) = GetModuleHandleW(PCWSTR(dll.as_ptr())) {
            if let Some(f) = GetProcAddress(hmod, PCSTR(b"PowerGetEffectiveOverlayScheme\0".as_ptr()))
            {
                let get_fn: unsafe extern "system" fn(*mut GUID) -> u32 = std::mem::transmute(f);
                let mut g = GUID::zeroed();
                if get_fn(&mut g) == 0 {
                    if g == OVERLAY_EFFICIENCY {
                        power_mode = "efficiency".into();
                    } else if g == OVERLAY_PERFORMANCE {
                        power_mode = "performance".into();
                    }
                }
            }
        }
    }

    let mut lid_action = 1u32;
    let mut power_button_action = 3u32;
    let mut battery_saver_threshold = 20u32;
    if let Some(scheme) = active_scheme() {
        unsafe {
            let _ = PowerReadACValueIndex(
                None,
                Some(&scheme),
                Some(&SUB_BUTTONS),
                Some(&LID_ACTION),
                &mut lid_action,
            );
            let _ = PowerReadACValueIndex(
                None,
                Some(&scheme),
                Some(&SUB_BUTTONS),
                Some(&PBUTTON_ACTION),
                &mut power_button_action,
            );
            let _ = PowerReadDCValueIndex(
                None,
                Some(&scheme),
                Some(&SUB_ENERGY_SAVER),
                Some(&ES_BATT_THRESHOLD),
                &mut battery_saver_threshold,
            );
        }
    }

    let mut sps = SYSTEM_POWER_STATUS::default();
    let mut battery_remaining_mins = None;
    let mut battery_saver_active = false;
    unsafe {
        if GetSystemPowerStatus(&mut sps).is_ok() {
            battery_saver_active = (sps.SystemStatusFlag & 1) != 0;
            if sps.BatteryLifeTime != u32::MAX && sps.BatteryLifeTime > 0 {
                battery_remaining_mins = Some(sps.BatteryLifeTime / 60);
            }
        }
    }

    PowerExtrasState {
        power_mode,
        lid_action: lid_action.min(3),
        power_button_action: power_button_action.min(3),
        battery_saver_threshold: battery_saver_threshold.min(100),
        battery_remaining_mins,
        battery_saver_active,
    }
}

pub fn set_power_mode(mode: &str) -> Result<()> {
    let guid = match mode {
        "efficiency" => OVERLAY_EFFICIENCY,
        "performance" => OVERLAY_PERFORMANCE,
        _ => OVERLAY_BALANCED,
    };
    unsafe {
        let dll = to_wide("powrprof.dll");
        let hmod = GetModuleHandleW(PCWSTR(dll.as_ptr())).map_err(|e| {
            anyhow!("{}", format_windows_err(rws_core::t_cur("加载电源接口", "載入電源介面", "Load power API"), &e))
        })?;
        let proc = GetProcAddress(hmod, PCSTR(b"PowerSetActiveOverlayScheme\0".as_ptr()))
            .ok_or_else(|| anyhow!("{}", rws_core::t_cur("当前系统不支持电源模式切换", "目前系統不支援電源模式切換", "Power mode overlay unsupported")))?;
        let set_fn: unsafe extern "system" fn(*const GUID) -> u32 = std::mem::transmute(proc);
        let ret = set_fn(&guid);
        if ret == 0 {
            Ok(())
        } else {
            Err(anyhow!(
                "{}",
                rws_core::t_cur_owned(
                    format!("切换电源模式失败（错误代码：0x{:08X}）", ret),
                    format!("切換電源模式失敗（錯誤代碼：0x{:08X}）", ret),
                    format!("Failed to switch power mode (0x{:08X})", ret),
                )
            ))
        }
    }
}

pub fn set_button_action(is_lid: bool, action: u32) -> Result<()> {
    let scheme = active_scheme().ok_or_else(|| {
        anyhow!("{}", rws_core::t_cur("无法读取当前电源计划", "無法讀取目前電源計畫", "Cannot read active power plan"))
    })?;
    let setting = if is_lid { &LID_ACTION } else { &PBUTTON_ACTION };
    let val = action.min(3);
    unsafe {
        let _ = PowerWriteACValueIndex(None, &scheme, Some(&SUB_BUTTONS), Some(setting), val);
        let _ = PowerWriteDCValueIndex(None, &scheme, Some(&SUB_BUTTONS), Some(setting), val);
        let _ = PowerSetActiveScheme(None, Some(&scheme));
    }
    Ok(())
}

pub fn set_battery_saver_threshold(percent: u32) -> Result<()> {
    let scheme = active_scheme().ok_or_else(|| {
        anyhow!("{}", rws_core::t_cur("无法读取当前电源计划", "無法讀取目前電源計畫", "Cannot read active power plan"))
    })?;
    let val = percent.min(100);
    unsafe {
        let _ = PowerWriteDCValueIndex(None, &scheme, Some(&SUB_ENERGY_SAVER), Some(&ES_BATT_THRESHOLD), val);
        let _ = PowerWriteACValueIndex(None, &scheme, Some(&SUB_ENERGY_SAVER), Some(&ES_BATT_THRESHOLD), val);
        let _ = PowerSetActiveScheme(None, Some(&scheme));
    }
    Ok(())
}

// ============================================================================
// 10–11. Storage Breakdown & Default Save Drives
// ============================================================================

#[derive(Debug, Clone)]
pub struct StorageCategoryItem {
    pub id: &'static str,
    pub path: String,
    pub bytes: u64,
    pub file_count: usize,
}

fn dir_stats_bounded(root: &Path, max_files: usize) -> (u64, usize) {
    let mut bytes = 0u64;
    let mut count = 0usize;
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for entry in rd.flatten() {
            if count >= max_files {
                return (bytes, count);
            }
            let Ok(meta) = entry.metadata() else { continue };
            if meta.is_dir() {
                stack.push(entry.path());
            } else {
                bytes = bytes.saturating_add(meta.len());
                count += 1;
            }
        }
    }
    (bytes, count)
}

pub fn scan_storage_breakdown() -> Vec<StorageCategoryItem> {
    let profile = std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Users\Default"));
    let folders: &[(&'static str, PathBuf)] = &[
        ("desktop", profile.join("Desktop")),
        ("documents", profile.join("Documents")),
        ("downloads", profile.join("Downloads")),
        ("pictures", profile.join("Pictures")),
        ("videos", profile.join("Videos")),
        ("music", profile.join("Music")),
    ];
    let mut out = Vec::new();
    for (id, p) in folders {
        let (bytes, count) = dir_stats_bounded(p, 20_000);
        out.push(StorageCategoryItem {
            id,
            path: p.display().to_string(),
            bytes,
            file_count: count,
        });
    }
    // Recycle Bin via Win32 SHQueryRecycleBinW
    let mut rb_bytes = 0u64;
    let mut rb_count = 0usize;
    unsafe {
        let mut info = SHQUERYRBINFO {
            cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32,
            ..Default::default()
        };
        if SHQueryRecycleBinW(PCWSTR::null(), &mut info).is_ok() {
            rb_bytes = info.i64Size.max(0) as u64;
            rb_count = info.i64NumItems.max(0) as usize;
        }
    }
    out.push(StorageCategoryItem {
        id: "recycle_bin",
        path: String::new(),
        bytes: rb_bytes,
        file_count: rb_count,
    });
    out.sort_by(|a, b| b.bytes.cmp(&a.bytes));
    out
}

pub fn query_default_save_drive() -> String {
    read_string(
        Hive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy",
        "DefaultSaveDrive",
    )
    .filter(|s| !s.is_empty())
    .unwrap_or_else(|| "C:\\".into())
}

pub fn set_default_save_drive(drive_letter: &str) -> Result<()> {
    let dl = drive_letter.trim();
    write_string(
        Hive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy",
        "DefaultSaveDrive",
        dl,
    )?;
    // Update Storage Policy for documents/pictures/videos/music volume preference
    let _ = write_string(
        Hive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager\Storage",
        "DefaultVolume",
        dl,
    );
    Ok(())
}

// ============================================================================
// 12–13. Focus Assist / Per-App Notifications / Nearby Sharing / Projection
// ============================================================================

#[derive(Debug, Clone)]
pub struct AppNotifRule {
    pub app_id: String,
    pub display_name: String,
    pub enabled: bool,
}

#[derive(Debug, Clone)]
pub struct NotifAndShareState {
    /// 0 = Off, 1 = Priority only, 2 = Alarms only
    pub focus_assist_mode: u32,
    /// 0 = Off, 1 = My devices only, 2 = Everyone nearby
    pub nearby_sharing_mode: u32,
    /// 0 = Always off, 1 = Available everywhere on secure networks, 2 = Available everywhere
    pub projection_mode: u32,
    pub app_rules: Vec<AppNotifRule>,
}

const NOTIF_SETTINGS_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings";
const CDP_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\CDP";

pub fn query_notif_and_share() -> NotifAndShareState {
    let focus_assist_mode = read_dword(
        Hive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings",
        "NOC_GLOBAL_SETTING_TOASTS_ENABLED",
    )
    .map(|v| if v == 0 { 2 } else { 0 })
    .unwrap_or(0);
    let stored_fa = read_dword(
        Hive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\QuietHours",
        "FocusAssistProfile",
    )
    .unwrap_or(focus_assist_mode);

    let near = read_dword(Hive::Hkcu, CDP_KEY, "NearShareChannelUserAuthzPolicy").unwrap_or(0);
    let cdp = read_dword(Hive::Hkcu, CDP_KEY, "CdpSessionUserAuthzPolicy").unwrap_or(0);
    let nearby_sharing_mode = if near == 0 {
        0
    } else if cdp >= 2 {
        2
    } else {
        1
    };

    let projection_mode = read_dword(
        Hive::Hklm,
        r"SOFTWARE\Microsoft\MiracastReceiver",
        "NetworkAutoStart",
    )
    .unwrap_or(0)
    .min(2);

    let mut app_rules = Vec::new();
    for app_id in enum_subkeys(Hive::Hkcu, NOTIF_SETTINGS_KEY).into_iter().take(40) {
        let sub = format!(r"{}\{}", NOTIF_SETTINGS_KEY, app_id);
        let enabled = read_dword(Hive::Hkcu, &sub, "Enabled").unwrap_or(1) != 0;
        let pretty = app_id
            .rsplit('\\')
            .next()
            .unwrap_or(&app_id)
            .split('!')
            .next()
            .unwrap_or(&app_id)
            .to_string();
        app_rules.push(AppNotifRule {
            app_id,
            display_name: pretty,
            enabled,
        });
    }
    app_rules.sort_by(|a, b| a.display_name.to_lowercase().cmp(&b.display_name.to_lowercase()));

    NotifAndShareState {
        focus_assist_mode: stored_fa.min(2),
        nearby_sharing_mode,
        projection_mode,
        app_rules,
    }
}

pub fn set_focus_assist(mode: u32) -> Result<()> {
    let m = mode.min(2);
    write_dword(
        Hive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\QuietHours",
        "FocusAssistProfile",
        m,
    )?;
    // Publish WNF_SHEL_QUIETHOURS_ACTIVE_PROFILE_CHANGED so Windows 10/11 Shell updates immediately!
    const WNF_SHEL_QUIETHOURS_ACTIVE_PROFILE_CHANGED: u64 = 0x0D83_063E_A3BF_1C75;
    let payload = m.to_le_bytes();
    unsafe {
        let dll = to_wide("ntdll.dll");
        if let Ok(hmod) = GetModuleHandleW(PCWSTR(dll.as_ptr())) {
            if let Some(f) = GetProcAddress(hmod, PCSTR(b"RtlPublishWnfStateData\0".as_ptr())) {
                let pub_fn: unsafe extern "system" fn(
                    u64,
                    *const core::ffi::c_void,
                    *const core::ffi::c_void,
                    u32,
                    *const core::ffi::c_void,
                ) -> i32 = std::mem::transmute(f);
                let _ = pub_fn(
                    WNF_SHEL_QUIETHOURS_ACTIVE_PROFILE_CHANGED,
                    std::ptr::null(),
                    payload.as_ptr() as *const _,
                    payload.len() as u32,
                    std::ptr::null(),
                );
            }
        }
    }
    Ok(())
}

pub fn set_app_notification_enabled(app_id: &str, enabled: bool) -> Result<()> {
    let sub = format!(r"{}\{}", NOTIF_SETTINGS_KEY, app_id);
    write_dword(Hive::Hkcu, &sub, "Enabled", if enabled { 1 } else { 0 })
}

pub fn set_nearby_sharing(mode: u32) -> Result<()> {
    let m = mode.min(2);
    write_dword(Hive::Hkcu, CDP_KEY, "NearShareChannelUserAuthzPolicy", m)?;
    write_dword(
        Hive::Hkcu,
        CDP_KEY,
        "CdpSessionUserAuthzPolicy",
        if m == 0 { 1 } else { m },
    )?;
    write_dword(
        Hive::Hkcu,
        CDP_KEY,
        "RomeSdkChannelUserAuthzPolicy",
        if m == 0 { 0 } else { 1 },
    )?;
    Ok(())
}

pub fn set_projection_mode(mode: u32) -> Result<()> {
    let m = mode.min(2);
    write_dword(
        Hive::Hklm,
        r"SOFTWARE\Microsoft\MiracastReceiver",
        "NetworkAutoStart",
        m,
    )
}

// ============================================================================
// 14–15. Rename PC, Native Environment Variable Editor, Reset This PC
// ============================================================================

pub fn rename_computer(new_name: &str) -> Result<()> {
    let trimmed = new_name.trim();
    let w = to_wide(trimmed);
    unsafe {
        SetComputerNameExW(ComputerNamePhysicalDnsHostname, PCWSTR(w.as_ptr())).map_err(|e| {
            anyhow!(
                "{}",
                format_windows_err(rws_core::t_cur("重命名此电脑", "重新命名此電腦", "Rename PC"), &e)
            )
        })
    }
}

const USER_ENV_KEY: &str = "Environment";
const SYS_ENV_KEY: &str = r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment";

pub fn query_env_vars(system_scope: bool) -> Vec<(String, String)> {
    let (hive, key) = if system_scope {
        (Hive::Hklm, SYS_ENV_KEY)
    } else {
        (Hive::Hkcu, USER_ENV_KEY)
    };
    let mut vars = enum_string_values(hive, key);
    vars.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    vars
}

pub fn set_env_var(system_scope: bool, name: &str, value: &str) -> Result<()> {
    let (hive, key) = if system_scope {
        (Hive::Hklm, SYS_ENV_KEY)
    } else {
        (Hive::Hkcu, USER_ENV_KEY)
    };
    write_string(hive, key, name.trim(), value)?;
    broadcast_setting_change("Environment");
    Ok(())
}

pub fn delete_env_var(system_scope: bool, name: &str) -> Result<()> {
    let (hive, key) = if system_scope {
        (Hive::Hklm, SYS_ENV_KEY)
    } else {
        (Hive::Hkcu, USER_ENV_KEY)
    };
    delete_value(hive, key, name.trim())?;
    broadcast_setting_change("Environment");
    Ok(())
}

pub fn launch_reset_this_pc() -> Result<()> {
    hidden_cmd("systemreset.exe")
        .spawn()
        .map_err(|e| {
            anyhow!(
                "{}",
                rws_core::t_cur_owned(
                    format!("启动「重置此电脑」失败：{}", e),
                    format!("啟動「重設此電腦」失敗：{}", e),
                    format!("Failed to launch Reset this PC: {}", e),
                )
            )
        })?;
    Ok(())
}
