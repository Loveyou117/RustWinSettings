use crate::reg::{Hive, from_wide_slice, read_dword, write_dword};
use anyhow::{Result, anyhow};
use windows::Win32::Devices::Bluetooth::{
    BLUETOOTH_ADDRESS, BLUETOOTH_DEVICE_INFO, BLUETOOTH_DEVICE_SEARCH_PARAMS,
    BluetoothFindDeviceClose, BluetoothFindFirstDevice, BluetoothFindNextDevice,
    BluetoothRemoveDevice,
};

const TOUCHPAD_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad";

#[derive(Debug, Clone)]
pub struct TouchpadSettings {
    pub tap_to_click: bool,
    pub two_finger_right_click: bool,
    pub natural_scroll: bool,
    pub pinch_zoom: bool,
    pub leave_on_with_mouse: bool,
}

#[derive(Debug, Clone)]
pub struct ScannedBluetoothDevice {
    pub name: String,
    pub address: String,
    pub raw_address: u64,
    pub connected: bool,
    pub remembered: bool,
}

pub fn query_touchpad_settings() -> TouchpadSettings {
    let get = |k: &str, def: u32| read_dword(Hive::Hkcu, TOUCHPAD_KEY, k).unwrap_or(def) != 0;
    TouchpadSettings {
        tap_to_click: get("TapsEnabled", 1),
        two_finger_right_click: get("TwoFingerTapEnabled", 1),
        natural_scroll: read_dword(Hive::Hkcu, TOUCHPAD_KEY, "ScrollDirection").unwrap_or(1) == 1,
        pinch_zoom: get("ZoomEnabled", 1),
        leave_on_with_mouse: get("LeaveOnWithMouse", 1),
    }
}

pub fn set_touchpad_bool(key: &str, enabled: bool) -> Result<()> {
    write_dword(Hive::Hkcu, TOUCHPAD_KEY, key, if enabled { 1 } else { 0 })
}

pub fn set_touchpad_scroll_direction(natural: bool) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        TOUCHPAD_KEY,
        "ScrollDirection",
        if natural { 1 } else { 0 },
    )
}

/// Active Bluetooth inquiry scan (runs off UI thread; discovers nearby & paired devices).
pub fn scan_bluetooth_devices(active_inquiry: bool) -> Vec<ScannedBluetoothDevice> {
    let mut out = Vec::new();
    unsafe {
        let params = BLUETOOTH_DEVICE_SEARCH_PARAMS {
            dwSize: std::mem::size_of::<BLUETOOTH_DEVICE_SEARCH_PARAMS>() as u32,
            fReturnAuthenticated: true.into(),
            fReturnRemembered: true.into(),
            fReturnUnknown: active_inquiry.into(),
            fReturnConnected: true.into(),
            fIssueInquiry: active_inquiry.into(),
            cTimeoutMultiplier: if active_inquiry { 3 } else { 0 },
            hRadio: Default::default(),
        };
        let mut info = BLUETOOTH_DEVICE_INFO {
            dwSize: std::mem::size_of::<BLUETOOTH_DEVICE_INFO>() as u32,
            ..Default::default()
        };
        if let Ok(find) = BluetoothFindFirstDevice(&params, &mut info) {
            loop {
                let name = from_wide_slice(&info.szName);
                let raw_address = info.Address.Anonymous.ullLong;
                let b = info.Address.Anonymous.rgBytes;
                let address = format!(
                    "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
                    b[5], b[4], b[3], b[2], b[1], b[0]
                );
                if !name.trim().is_empty() {
                    out.push(ScannedBluetoothDevice {
                        name,
                        address,
                        raw_address,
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

pub fn remove_bluetooth_device(raw_address: u64) -> Result<()> {
    let mut addr = BLUETOOTH_ADDRESS::default();
    addr.Anonymous.ullLong = raw_address;
    let err = unsafe { BluetoothRemoveDevice(&addr) };
    if err == 0 {
        Ok(())
    } else {
        Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("移除蓝牙设备失败（错误码 {}）", err),
                format!("移除藍牙裝置失敗（錯誤碼 {}）", err),
                format!("Failed to remove Bluetooth device (code {})", err),
            )
        ))
    }
}
