use crate::reg::{Hive, enum_string_values, from_wide_slice, read_dword, write_dword};
use anyhow::{Result, anyhow};
use windows::Win32::Devices::Bluetooth::{
    BLUETOOTH_DEVICE_INFO, BLUETOOTH_DEVICE_SEARCH_PARAMS, BluetoothFindDeviceClose,
    BluetoothFindFirstDevice, BluetoothFindNextDevice,
};
use windows::Win32::UI::Input::KeyboardAndMouse::SwapMouseButton;
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_GETMOUSESPEED, SPI_GETWHEELSCROLLLINES, SPI_SETMOUSESPEED, SPI_SETWHEELSCROLLLINES,
    SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SystemParametersInfoW,
};

const AUTOPLAY_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Policies\Explorer";
const MOUSE_KEY: &str = r"Control Panel\Mouse";

#[derive(Debug, Clone)]
pub struct BluetoothDeviceInfo {
    pub name: String,
    pub address: String,
    pub connected: bool,
    pub remembered: bool,
}

#[derive(Debug, Clone)]
pub struct MouseSettings {
    pub speed: u32,        // 1..=20
    pub wheel_lines: u32,  // 1..=10
    pub swap_buttons: bool,
}

#[derive(Debug, Clone)]
pub struct DevicesState {
    pub bluetooth_devices: Vec<BluetoothDeviceInfo>,
    pub mouse: MouseSettings,
    pub printers: Vec<String>,
    pub autoplay_enabled: bool,
}

pub fn query_bluetooth_devices() -> Vec<BluetoothDeviceInfo> {
    let mut out = Vec::new();
    unsafe {
        let params = BLUETOOTH_DEVICE_SEARCH_PARAMS {
            dwSize: std::mem::size_of::<BLUETOOTH_DEVICE_SEARCH_PARAMS>() as u32,
            fReturnAuthenticated: true.into(),
            fReturnRemembered: true.into(),
            fReturnUnknown: false.into(),
            fReturnConnected: true.into(),
            fIssueInquiry: false.into(),
            cTimeoutMultiplier: 0,
            hRadio: Default::default(),
        };
        let mut info = BLUETOOTH_DEVICE_INFO {
            dwSize: std::mem::size_of::<BLUETOOTH_DEVICE_INFO>() as u32,
            ..Default::default()
        };
        if let Ok(find) = BluetoothFindFirstDevice(&params, &mut info) {
            loop {
                let name = from_wide_slice(&info.szName);
                let b = info.Address.Anonymous.rgBytes;
                let address = format!(
                    "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
                    b[5], b[4], b[3], b[2], b[1], b[0]
                );
                if !name.trim().is_empty() {
                    out.push(BluetoothDeviceInfo {
                        name,
                        address,
                        connected: info.fConnected.as_bool(),
                        remembered: info.fRemembered.as_bool(),
                    });
                }
                if BluetoothFindNextDevice(find, &mut info).is_err() {
                    break;
                }
            }
            let _ = BluetoothFindDeviceClose(find);
        }
    }
    out.sort_by_key(|d| !d.connected);
    out
}

pub fn query_mouse_settings() -> MouseSettings {
    let mut speed: u32 = 10;
    let mut wheel_lines: u32 = 3;
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETMOUSESPEED,
            0,
            Some(&mut speed as *mut u32 as *mut _),
            Default::default(),
        );
        let _ = SystemParametersInfoW(
            SPI_GETWHEELSCROLLLINES,
            0,
            Some(&mut wheel_lines as *mut u32 as *mut _),
            Default::default(),
        );
    }
    let swap_buttons = crate::reg::read_string(Hive::Hkcu, MOUSE_KEY, "SwapMouseButtons")
        .map(|s| s.trim() == "1")
        .unwrap_or(false);
    MouseSettings {
        speed: speed.clamp(1, 20),
        wheel_lines: wheel_lines.clamp(1, 10),
        swap_buttons,
    }
}

pub fn set_mouse_speed(speed: u32) -> Result<()> {
    let clamped = speed.clamp(1, 20);
    unsafe {
        SystemParametersInfoW(
            SPI_SETMOUSESPEED,
            0,
            Some(clamped as usize as *mut _),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
        .map_err(|e| {
            anyhow!(
                "{}",
                crate::reg::format_windows_err(rws_core::t_cur("设置鼠标指针速度", "設定滑鼠指標速度", "Set mouse speed"), &e)
            )
        })
    }
}

pub fn set_wheel_scroll_lines(lines: u32) -> Result<()> {
    let clamped = lines.clamp(1, 10);
    unsafe {
        SystemParametersInfoW(
            SPI_SETWHEELSCROLLLINES,
            clamped,
            None,
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
        .map_err(|e| {
            anyhow!(
                "{}",
                crate::reg::format_windows_err(rws_core::t_cur("设置滚轮行数", "設定滾輪行數", "Set wheel scroll lines"), &e)
            )
        })
    }
}

pub fn set_swap_mouse_buttons(swap: bool) -> Result<()> {
    unsafe {
        let _ = SwapMouseButton(swap);
    }
    crate::reg::write_string(
        Hive::Hkcu,
        MOUSE_KEY,
        "SwapMouseButtons",
        if swap { "1" } else { "0" },
    )
}

pub fn query_printers() -> Vec<String> {
    enum_string_values(
        Hive::Hkcu,
        r"Software\Microsoft\Windows NT\CurrentVersion\Devices",
    )
    .into_iter()
    .map(|(name, _)| name)
    .collect()
}

pub fn query_devices_state() -> DevicesState {
    let no_autorun = read_dword(Hive::Hkcu, AUTOPLAY_KEY, "NoDriveTypeAutoRun").unwrap_or(0x91);
    DevicesState {
        bluetooth_devices: query_bluetooth_devices(),
        mouse: query_mouse_settings(),
        printers: query_printers(),
        autoplay_enabled: no_autorun != 0xFF,
    }
}

pub fn set_autoplay_enabled(enabled: bool) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        AUTOPLAY_KEY,
        "NoDriveTypeAutoRun",
        if enabled { 0x91 } else { 0xFF },
    )
}
