use crate::reg::{Hive, from_wide_slice, read_string, to_wide};
use anyhow::{Result, anyhow};
use std::path::PathBuf;
use windows::Win32::Graphics::Gdi::{
    DEVMODEW, DISPLAY_DEVICEW, ENUM_CURRENT_SETTINGS, EnumDisplayDevicesW,
    EnumDisplaySettingsExW,
};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    DEVICE_STATE_ACTIVE, IMMDeviceEnumerator, MMDeviceEnumerator, eConsole, eRender,
};
use windows::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetLogicalDrives};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::System::Power::{
    GetSystemPowerStatus, PowerEnumerate, PowerGetActiveScheme, PowerReadFriendlyName,
    PowerSetActiveScheme, SYSTEM_POWER_STATUS,
};
use windows::Win32::System::SystemInformation::{
    GetTickCount64, GlobalMemoryStatusEx, MEMORYSTATUSEX,
};
use windows::core::{GUID, PCWSTR};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsCapabilities {
    pub build_number: u32,
    pub is_win11: bool,
    pub is_win10: bool,
    pub supports_mica: bool,
    pub supports_mica_alt: bool,
    pub supports_dwm_corners: bool,
    pub supports_modern_ctx_menu: bool,
    pub supports_taskbar_align: bool,
    pub supports_widgets: bool,
    pub supports_taskbar_edge: bool,
    pub supports_small_taskbar: bool,
    pub supports_tablet_mode: bool,
    pub supports_taskbar_seconds: bool,
    pub supports_dynamic_lighting: bool,
    pub supports_desktop_spotlight: bool,
    pub supports_win11_gaming: bool,
    pub supports_win11_a11y: bool,
    pub supports_start_fullscreen: bool,
    pub supports_xbox_network: bool,
}

impl WindowsCapabilities {
    pub fn from_build(build_number: u32) -> Self {
        let is_win11 = build_number >= 22000;
        let is_win10 = !is_win11;
        Self {
            build_number,
            is_win11,
            is_win10,
            supports_mica: build_number >= 22000,
            supports_mica_alt: build_number >= 22621,
            supports_dwm_corners: build_number >= 22000,
            supports_modern_ctx_menu: is_win11,
            supports_taskbar_align: is_win11,
            supports_widgets: is_win11,
            supports_taskbar_edge: is_win10,
            supports_small_taskbar: is_win10,
            supports_tablet_mode: is_win10,
            supports_taskbar_seconds: build_number >= 22621,
            supports_dynamic_lighting: build_number >= 22631,
            supports_desktop_spotlight: is_win11,
            supports_win11_gaming: is_win11,
            supports_win11_a11y: build_number >= 22621,
            supports_start_fullscreen: is_win10,
            supports_xbox_network: is_win10,
        }
    }
}

pub fn query_windows_capabilities() -> WindowsCapabilities {
    let cv_key = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let build: u32 = read_string(Hive::Hklm, cv_key, "CurrentBuildNumber")
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(22621);
    WindowsCapabilities::from_build(build)
}

#[derive(Debug, Clone)]
pub struct SystemInfo {
    pub computer_name: String,
    pub user_name: String,
    pub os_name: String,
    pub os_build: String,
    pub build_number: u32,
    pub cpu_name: String,
    pub total_ram_gb: f64,
    pub used_ram_gb: f64,
    pub ram_load_percent: u32,
    pub uptime_hours: u64,
    pub uptime_minutes: u64,
}

#[derive(Debug, Clone)]
pub struct DisplayInfo {
    pub display_index: usize,
    pub device_name: String,
    pub adapter_name: String,
    pub pos_x: i32,
    pub pos_y: i32,
    pub width: u32,
    pub height: u32,
    pub refresh_hz: u32,
    pub orientation: u32,
    pub is_primary: bool,
}

#[derive(Debug, Clone)]
pub struct AudioState {
    pub volume_percent: u32,
    pub muted: bool,
    pub default_device: String,
    pub active_device_count: usize,
}

#[derive(Debug, Clone)]
pub struct PowerPlan {
    pub guid: GUID,
    pub guid_str: String,
    pub name: String,
    pub active: bool,
}

#[derive(Debug, Clone)]
pub struct PowerState {
    pub plans: Vec<PowerPlan>,
    pub on_ac_power: bool,
    pub has_battery: bool,
    pub battery_percent: Option<u8>,
}

#[derive(Debug, Clone)]
pub struct DriveInfo {
    pub letter: String,
    pub total_gb: f64,
    pub free_gb: f64,
    pub used_percent: f64,
}

pub fn query_system_info() -> SystemInfo {
    let computer_name = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "Windows PC".into());
    let user_name = std::env::var("USERNAME").unwrap_or_else(|_| "User".into());

    let cv_key = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let product = read_string(Hive::Hklm, cv_key, "ProductName")
        .unwrap_or_else(|| "Windows 11".into());
    let display_ver = read_string(Hive::Hklm, cv_key, "DisplayVersion").unwrap_or_default();
    let current_build = read_string(Hive::Hklm, cv_key, "CurrentBuildNumber").unwrap_or_default();
    let ubr = crate::reg::read_dword(Hive::Hklm, cv_key, "UBR").unwrap_or(0);

    // Windows 11 reports build >= 22000 while ProductName may still say Windows 10
    let build_num: u32 = current_build.parse().unwrap_or(0);
    let os_name = if build_num >= 22000 && product.contains("Windows 10") {
        product.replace("Windows 10", "Windows 11")
    } else {
        product
    };
    let os_build = if display_ver.is_empty() {
        format!("{}.{}", current_build, ubr)
    } else {
        format!("{} (Build {}.{})", display_ver, current_build, ubr)
    };

    let cpu_name = read_string(
        Hive::Hklm,
        r"HARDWARE\DESCRIPTION\System\CentralProcessor\0",
        "ProcessorNameString",
    )
    .map(|s| s.trim().to_string())
    .unwrap_or_else(|| "Unknown CPU".into());

    let mut mem = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    let (total_ram_gb, used_ram_gb, ram_load_percent) = unsafe {
        if GlobalMemoryStatusEx(&mut mem).is_ok() {
            let total = mem.ullTotalPhys as f64 / (1024.0 * 1024.0 * 1024.0);
            let avail = mem.ullAvailPhys as f64 / (1024.0 * 1024.0 * 1024.0);
            (total, (total - avail).max(0.0), mem.dwMemoryLoad)
        } else {
            (0.0, 0.0, 0)
        }
    };

    let uptime_ms = unsafe { GetTickCount64() };
    let total_mins = uptime_ms / 60_000;
    let uptime_hours = total_mins / 60;
    let uptime_minutes = total_mins % 60;

    SystemInfo {
        computer_name,
        user_name,
        os_name,
        os_build,
        build_number: build_num,
        cpu_name,
        total_ram_gb,
        used_ram_gb,
        ram_load_percent,
        uptime_hours,
        uptime_minutes,
    }
}

pub fn query_displays() -> Vec<DisplayInfo> {
    let mut displays = Vec::new();
    let mut idx = 0u32;
    loop {
        let mut dev = DISPLAY_DEVICEW {
            cb: std::mem::size_of::<DISPLAY_DEVICEW>() as u32,
            ..Default::default()
        };
        let ok = unsafe { EnumDisplayDevicesW(PCWSTR::null(), idx, &mut dev, 0).as_bool() };
        if !ok {
            break;
        }
        idx += 1;

        // DISPLAY_DEVICE_ATTACHED_TO_DESKTOP = 0x1, PRIMARY = 0x4
        if (dev.StateFlags.0 & 0x1) == 0 {
            continue;
        }
        let device_name = from_wide_slice(&dev.DeviceName);
        let adapter_name = from_wide_slice(&dev.DeviceString);
        let is_primary = (dev.StateFlags.0 & 0x4) != 0;

        let mut mode = DEVMODEW {
            dmSize: std::mem::size_of::<DEVMODEW>() as u16,
            ..Default::default()
        };
        let dev_w = to_wide(&device_name);
        let has_mode = unsafe {
            EnumDisplaySettingsExW(
                PCWSTR(dev_w.as_ptr()),
                ENUM_CURRENT_SETTINGS,
                &mut mode,
                Default::default(),
            )
            .as_bool()
        };
        if has_mode {
            let (pos_x, pos_y, orientation) = unsafe {
                (
                    mode.Anonymous1.Anonymous2.dmPosition.x,
                    mode.Anonymous1.Anonymous2.dmPosition.y,
                    mode.Anonymous1.Anonymous2.dmDisplayOrientation.0,
                )
            };
            displays.push(DisplayInfo {
                display_index: displays.len() + 1,
                device_name,
                adapter_name,
                pos_x,
                pos_y,
                width: mode.dmPelsWidth,
                height: mode.dmPelsHeight,
                refresh_hz: mode.dmDisplayFrequency,
                orientation,
                is_primary,
            });
        }
    }
    displays
}

fn with_audio_endpoint<F, T>(f: F) -> Result<T>
where
    F: FnOnce(&IMMDeviceEnumerator, &IAudioEndpointVolume) -> Result<T>,
{
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole)?;
        let endpoint: IAudioEndpointVolume = device.Activate(CLSCTX_ALL, None)?;
        f(&enumerator, &endpoint)
    }
}

pub fn query_audio_state() -> AudioState {
    let res = with_audio_endpoint(|enumerator, endpoint| unsafe {
        let scalar = endpoint.GetMasterVolumeLevelScalar()?;
        let muted = endpoint.GetMute()?.as_bool();
        let count = enumerator
            .EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)
            .and_then(|c| c.GetCount())
            .unwrap_or(1) as usize;
        Ok(AudioState {
            volume_percent: (scalar * 100.0).round().clamp(0.0, 100.0) as u32,
            muted,
            default_device: "默认音频输出设备".to_string(),
            active_device_count: count,
        })
    });

    res.unwrap_or(AudioState {
        volume_percent: 50,
        muted: false,
        default_device: "未检测到音频设备".to_string(),
        active_device_count: 0,
    })
}

pub fn set_master_volume(percent: u32) -> Result<()> {
    let scalar = (percent.min(100) as f32) / 100.0;
    with_audio_endpoint(|_, endpoint| unsafe {
        endpoint.SetMasterVolumeLevelScalar(scalar, std::ptr::null())?;
        Ok(())
    })
}

pub fn set_master_mute(muted: bool) -> Result<()> {
    with_audio_endpoint(|_, endpoint| unsafe {
        endpoint.SetMute(muted, std::ptr::null())?;
        Ok(())
    })
}

fn guid_to_string(g: &GUID) -> String {
    format!(
        "{:08x}-{:04x}-{:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        g.data1,
        g.data2,
        g.data3,
        g.data4[0],
        g.data4[1],
        g.data4[2],
        g.data4[3],
        g.data4[4],
        g.data4[5],
        g.data4[6],
        g.data4[7],
    )
}

pub fn query_power_state() -> PowerState {
    let mut sps = SYSTEM_POWER_STATUS::default();
    let (on_ac_power, has_battery, battery_percent) = unsafe {
        if GetSystemPowerStatus(&mut sps).is_ok() {
            let ac = sps.ACLineStatus == 1;
            let has_bat = (sps.BatteryFlag & 128) == 0 && sps.BatteryLifePercent <= 100;
            let pct = if has_bat {
                Some(sps.BatteryLifePercent)
            } else {
                None
            };
            (ac, has_bat, pct)
        } else {
            (true, false, None)
        }
    };

    let active_guid: Option<GUID> = unsafe {
        let mut ptr: *mut GUID = std::ptr::null_mut();
        if PowerGetActiveScheme(None, &mut ptr).is_ok() && !ptr.is_null() {
            let g = *ptr;
            windows::Win32::Foundation::LocalFree(Some(
                windows::Win32::Foundation::HLOCAL(ptr as *mut _),
            ));
            Some(g)
        } else {
            None
        }
    };

    let mut plans = Vec::new();
    let mut index = 0u32;
    loop {
        let mut guid = GUID::default();
        let mut size = std::mem::size_of::<GUID>() as u32;
        let err = unsafe {
            PowerEnumerate(
                None,
                None,
                None,
                windows::Win32::System::Power::ACCESS_SCHEME,
                index,
                Some(&mut guid as *mut GUID as *mut u8),
                &mut size,
            )
        };
        if err.is_err() {
            break;
        }
        index += 1;

        let mut name_size = 0u32;
        let _ = unsafe {
            PowerReadFriendlyName(None, Some(&guid), None, None, None, &mut name_size)
        };
        let name = if name_size > 0 {
            let mut buf = vec![0u8; name_size as usize];
            if unsafe {
                PowerReadFriendlyName(
                    None,
                    Some(&guid),
                    None,
                    None,
                    Some(buf.as_mut_ptr()),
                    &mut name_size,
                )
            }
            .is_ok()
            {
                let u16s: Vec<u16> = buf
                    .chunks_exact(2)
                    .map(|c| u16::from_le_bytes([c[0], c[1]]))
                    .collect();
                from_wide_slice(&u16s)
            } else {
                guid_to_string(&guid)
            }
        } else {
            guid_to_string(&guid)
        };

        plans.push(PowerPlan {
            active: active_guid.map(|a| a == guid).unwrap_or(false),
            guid_str: guid_to_string(&guid),
            guid,
            name,
        });
    }

    PowerState {
        plans,
        on_ac_power,
        has_battery,
        battery_percent,
    }
}

pub fn set_active_power_plan(guid: GUID) -> Result<()> {
    let err = unsafe { PowerSetActiveScheme(None, Some(&guid)) };
    if err.is_ok() {
        Ok(())
    } else {
        Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("切换电源计划失败: {:?}", err),
                format!("切換電源計畫失敗: {:?}", err),
                format!("Failed to switch power plan: {:?}", err),
            )
        ))
    }
}

pub fn query_drives() -> Vec<DriveInfo> {
    let mask = unsafe { GetLogicalDrives() };
    let mut drives = Vec::new();
    for bit in 0..26u8 {
        if (mask & (1 << bit)) == 0 {
            continue;
        }
        let letter = format!("{}:\\", (b'A' + bit) as char);
        let wide = to_wide(&letter);
        let mut free_avail = 0u64;
        let mut total_bytes = 0u64;
        let mut total_free = 0u64;
        let ok = unsafe {
            GetDiskFreeSpaceExW(
                PCWSTR(wide.as_ptr()),
                Some(&mut free_avail),
                Some(&mut total_bytes),
                Some(&mut total_free),
            )
            .is_ok()
        };
        if ok && total_bytes > 0 {
            let total_gb = total_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
            let free_gb = total_free as f64 / (1024.0 * 1024.0 * 1024.0);
            let used_percent = ((total_bytes - total_free) as f64 / total_bytes as f64) * 100.0;
            drives.push(DriveInfo {
                letter,
                total_gb,
                free_gb,
                used_percent,
            });
        }
    }
    drives
}

pub fn temp_folder_stats() -> (PathBuf, u64, usize) {
    let dir = std::env::temp_dir();
    let mut bytes = 0u64;
    let mut files = 0usize;
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for e in entries.flatten() {
            if let Ok(meta) = e.metadata() {
                if meta.is_file() {
                    bytes += meta.len();
                    files += 1;
                }
            }
        }
    }
    (dir, bytes, files)
}

pub fn clean_user_temp() -> (usize, u64) {
    let dir = std::env::temp_dir();
    let mut removed = 0usize;
    let mut freed = 0u64;
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for e in entries.flatten() {
            let path = e.path();
            if let Ok(meta) = e.metadata() {
                if meta.is_file() {
                    let len = meta.len();
                    if std::fs::remove_file(&path).is_ok() {
                        removed += 1;
                        freed += len;
                    }
                } else if meta.is_dir() && std::fs::remove_dir_all(&path).is_ok() {
                    removed += 1;
                }
            }
        }
    }
    (removed, freed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_10_and_11_capability_matrix() {
        let w10 = WindowsCapabilities::from_build(19045);
        assert!(w10.is_win10);
        assert!(!w10.is_win11);
        assert!(!w10.supports_mica);
        assert!(!w10.supports_dwm_corners);
        assert!(!w10.supports_modern_ctx_menu);
        assert!(!w10.supports_taskbar_align);
        assert!(w10.supports_taskbar_edge);
        assert!(w10.supports_small_taskbar);
        assert!(w10.supports_tablet_mode);

        let w11 = WindowsCapabilities::from_build(22631);
        assert!(w11.is_win11);
        assert!(!w11.is_win10);
        assert!(w11.supports_mica);
        assert!(w11.supports_mica_alt);
        assert!(w11.supports_dwm_corners);
        assert!(w11.supports_modern_ctx_menu);
        assert!(w11.supports_taskbar_align);
        assert!(!w11.supports_taskbar_edge);
    }
}
