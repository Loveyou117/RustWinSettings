use crate::reg::{Hive, from_wide_slice, read_dword, write_dword};
use anyhow::{Result, anyhow};
use std::collections::HashMap;
use windows::Win32::Devices::Bluetooth::{
    BLUETOOTH_ADDRESS, BLUETOOTH_DEVICE_INFO, BLUETOOTH_DEVICE_SEARCH_PARAMS,
    BluetoothFindDeviceClose, BluetoothFindFirstDevice, BluetoothFindNextDevice,
    BluetoothRemoveDevice,
};
use windows::Win32::Devices::DeviceAndDriverInstallation::{
    DIGCF_ALLCLASSES, DIGCF_PRESENT, HDEVINFO, SP_DEVINFO_DATA, SetupDiDestroyDeviceInfoList,
    SetupDiEnumDeviceInfo, SetupDiGetClassDevsW, SetupDiGetDeviceInstanceIdW,
    SetupDiGetDevicePropertyW,
};
use windows::Win32::Devices::Properties::{
    DEVPROP_TYPE_BYTE, DEVPROP_TYPE_UINT16, DEVPROP_TYPE_UINT32, DEVPROPTYPE,
};
use windows::Win32::Foundation::DEVPROPKEY;
use windows::core::{GUID, PCWSTR};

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
    /// Battery percentage (0..=100) published by the Windows Bluetooth stack
    /// via the PnP device property `{104EA319-6EE2-4701-BD47-8DDBF425BBE5}, 2`.
    /// `None` when the device does not report a battery level.
    pub battery_percent: Option<u8>,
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
    let battery_map = query_bluetooth_battery_levels();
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
                        battery_percent: battery_map.get(&raw_address).copied(),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mac_from_parent_devnode() {
        assert_eq!(
            extract_bluetooth_mac_from_instance_id(r"BTHENUM\DEV_B4EE25E54627\7&1D3D8B&0"),
            Some(0xB4EE25E54627)
        );
        assert_eq!(
            extract_bluetooth_mac_from_instance_id(r"BTHLE\DEV_0CAEBDC6CDA7\7&1D3D8B&0"),
            Some(0x0CAEBDC6CDA7)
        );
    }

    #[test]
    fn mac_from_service_child_node() {
        assert_eq!(
            extract_bluetooth_mac_from_instance_id(
                r"BTHENUM\{0000111e-0000-1000-8000-00805f9b34fb}_LOCALMFG&005D\7&1D3D8B&0&0CAEBDC6CDA7_C00000000"
            ),
            Some(0x0CAEBDC6CDA7)
        );
    }

    #[test]
    fn mac_skips_bluetooth_base_uuid_suffix() {
        // `00805f9b34fb` is exactly 12 hex digits inside the GUID; the real MAC
        // appears later in the string and must win.
        assert_eq!(
            extract_bluetooth_mac_from_instance_id(
                r"BTHLE\{0000180f-0000-1000-8000-00805f9b34fb}_VID&00010001_PID&0123\7&2ED6BC1&0&B4EE25E54627_C00000000"
            ),
            Some(0xB4EE25E54627)
        );
    }

    #[test]
    fn mac_none_for_non_bluetooth_nodes() {
        assert_eq!(
            extract_bluetooth_mac_from_instance_id(r"USB\VID_046D&PID_C52B\6&1ED4D0C4&0&2"),
            None
        );
        assert_eq!(
            extract_bluetooth_mac_from_instance_id("ACPI\\PNP0501\\4&2ED6BC1&0"),
            None
        );
    }

    #[test]
    fn mac_handles_lowercase_and_bare_address() {
        assert_eq!(
            extract_bluetooth_mac_from_instance_id(
                &"bthle\\dev_aa:bb:cc:dd:ee:ff".replace(':', "")
            ),
            Some(0xAABBCCDDEEFF)
        );
    }

    #[test]
    fn battery_value_normalization() {
        assert_eq!(
            normalize_bluetooth_battery_value(DEVPROP_TYPE_BYTE, 0x55),
            Some(85)
        );
        assert_eq!(
            normalize_bluetooth_battery_value(DEVPROP_TYPE_UINT16, 100),
            Some(100)
        );
        assert_eq!(
            normalize_bluetooth_battery_value(DEVPROP_TYPE_UINT32, 100),
            Some(100)
        );
        // Values > 100 and unknown property types are treated as "no data".
        assert_eq!(
            normalize_bluetooth_battery_value(DEVPROP_TYPE_UINT32, 300),
            None
        );
        assert_eq!(
            normalize_bluetooth_battery_value(DEVPROPTYPE(0x0011), 5),
            None
        );
        // 0 is a valid (if rare) reading and must not be discarded.
        assert_eq!(
            normalize_bluetooth_battery_value(DEVPROP_TYPE_BYTE, 0),
            Some(0)
        );
    }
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

/// Undocumented PnP device property published by the Windows Bluetooth stack
/// after it reads the GATT Battery Service (BLE) or the HFP battery indicator
/// (classic). Windows 10/11 Settings reads the same property to display the
/// battery percentage next to each connected Bluetooth device.
const DEVPROPKEY_BT_BATTERY: DEVPROPKEY = DEVPROPKEY {
    fmtid: GUID::from_u128(0x104ea319_6ee2_4701_bd47_8ddbf425bbe5),
    pid: 2,
};

/// PnP enumerators that can host Bluetooth battery property nodes.
const BT_BATTERY_ENUMERATORS: [&str; 3] = ["BTHENUM", "BTHLE", "BTHHFENUM"];

/// Extract a Bluetooth MAC address (48-bit, as returned by
/// `BLUETOOTH_DEVICE_INFO.Address`) from a PnP instance ID.
///
/// Recognised shapes:
/// - `BTHENUM\DEV_<MAC>\...` / `BTHLE\DEV_<MAC>\...` (parent devnode)
/// - `...\7&<hex>&<idx>&<MAC>_C...` (service child, MAC preceded by `&`)
///
/// The Bluetooth base-UUID suffix (`00805f9b34fb`, exactly 12 hex digits)
/// appears inside `{GUID}`-style instance IDs; it is skipped because it is
/// always followed by the real MAC later in the string.
pub(crate) fn extract_bluetooth_mac_from_instance_id(instance_id: &str) -> Option<u64> {
    let upper = instance_id.to_ascii_uppercase();
    if !upper.starts_with("BTH") {
        return None;
    }
    // Parent devnode: <ENUMERATOR>\DEV_<MAC>\...
    if let Some(idx) = upper.find("DEV_") {
        let tail = &upper[idx + 4..];
        if tail.len() >= 12 {
            let candidate = &tail[..12];
            if candidate.chars().all(|c| c.is_ascii_hexdigit())
                && (tail.len() == 12 || !tail[12..].starts_with(|c: char| c.is_ascii_hexdigit()))
            {
                return u64::from_str_radix(candidate, 16).ok();
            }
        }
    }
    // Service child: last path segment contains `&<MAC>_C...`.
    let last = upper.rsplit('\\').next()?;
    let bytes = last.as_bytes();
    let mut best: Option<u64> = None;
    for i in 0..bytes.len() {
        if i + 12 > bytes.len() {
            break;
        }
        // A candidate MAC run starts at a segment boundary: after `&`, `\`,
        // `_`, or at the very start of the segment.
        if i == 0 || bytes[i - 1] == b'&' || bytes[i - 1] == b'\\' || bytes[i - 1] == b'_' {
            let run = &last[i..i + 12];
            if run.chars().all(|c| c.is_ascii_hexdigit())
                && (i + 12 == bytes.len() || !bytes[i + 12].is_ascii_hexdigit())
            {
                best = u64::from_str_radix(run, 16).ok();
            }
        }
    }
    best
}

/// Normalize a raw `SetupDiGetDevicePropertyW` result to 0..=100.
/// The property type is `DEVPROP_TYPE_BYTE` on current Windows builds;
/// `UINT16` / `UINT32` variants are accepted defensively, anything else
/// (or values > 100) is treated as "no battery data".
pub(crate) fn normalize_bluetooth_battery_value(prop_type: DEVPROPTYPE, raw: u32) -> Option<u8> {
    let v = if prop_type == DEVPROP_TYPE_BYTE {
        raw & 0xFF
    } else if prop_type == DEVPROP_TYPE_UINT16 {
        raw & 0xFFFF
    } else if prop_type == DEVPROP_TYPE_UINT32 {
        raw
    } else {
        return None;
    };
    if v <= 100 { Some(v as u8) } else { None }
}

fn to_pcstr(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Query the Windows Bluetooth stack's cached battery levels.
///
/// Returns a `MAC -> battery percent` map built from a **single** PnP
/// enumeration over `BTHENUM` / `BTHLE` / `BTHHFENUM` device nodes, so the
/// result can be batch-backfilled into a whole device list without repeated
/// registry walks. Registry-level only: no RF traffic, safe to call on a
/// background thread.
pub fn query_bluetooth_battery_levels() -> HashMap<u64, u8> {
    let mut out = HashMap::new();
    for enumerator in BT_BATTERY_ENUMERATORS {
        let enc = to_pcstr(enumerator);
        let h = unsafe {
            SetupDiGetClassDevsW(
                None,
                PCWSTR(enc.as_ptr()),
                None,
                DIGCF_PRESENT | DIGCF_ALLCLASSES,
            )
        };
        let h: HDEVINFO = match h {
            Ok(v) if !v.is_invalid() => v,
            _ => continue,
        };
        unsafe {
            let mut index = 0u32;
            loop {
                let mut data = SP_DEVINFO_DATA {
                    cbSize: std::mem::size_of::<SP_DEVINFO_DATA>() as u32,
                    ..Default::default()
                };
                if SetupDiEnumDeviceInfo(h, index, &mut data).is_err() {
                    break;
                }
                index += 1;
                let mut id_buf = [0u16; 300];
                if SetupDiGetDeviceInstanceIdW(h, &data, Some(&mut id_buf[..]), None).is_err() {
                    continue;
                }
                let instance_id = from_wide_slice(&id_buf);
                if let Some(mac) = extract_bluetooth_mac_from_instance_id(&instance_id) {
                    let mut prop_type = DEVPROPTYPE(0);
                    let mut raw = 0u32;
                    if SetupDiGetDevicePropertyW(
                        h,
                        &data,
                        &DEVPROPKEY_BT_BATTERY,
                        &mut prop_type,
                        Some(std::slice::from_raw_parts_mut(
                            std::ptr::addr_of_mut!(raw).cast::<u8>(),
                            4,
                        )),
                        None,
                        0,
                    )
                    .is_ok()
                        && let Some(pct) = normalize_bluetooth_battery_value(prop_type, raw)
                    {
                        // Prefer the first (usually HFP/BTHENUM) node found per device.
                        out.entry(mac).or_insert(pct);
                    }
                }
            }
            let _ = SetupDiDestroyDeviceInfoList(h);
        }
    }
    out
}
