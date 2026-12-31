use crate::reg::{decode_cmd_output, hidden_cmd};
use anyhow::{Result, anyhow};
use windows::Win32::NetworkManagement::WiFi::{
    WLAN_AVAILABLE_NETWORK_CONNECTED, WLAN_AVAILABLE_NETWORK_LIST, WLAN_INTERFACE_INFO_LIST,
    WlanCloseHandle, WlanEnumInterfaces, WlanFreeMemory, WlanGetAvailableNetworkList,
    WlanOpenHandle,
};

#[derive(Debug, Clone)]
pub struct WifiNetworkInfo {
    pub ssid: String,
    pub signal_quality: u32,
    pub connected: bool,
    pub secured: bool,
    pub has_profile: bool,
}

pub fn query_wifi_networks() -> Vec<WifiNetworkInfo> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    unsafe {
        let mut negotiated = 0u32;
        let mut handle = windows::Win32::Foundation::HANDLE::default();
        if WlanOpenHandle(2, None, &mut negotiated, &mut handle) != 0 {
            return out;
        }
        let mut if_list: *mut WLAN_INTERFACE_INFO_LIST = std::ptr::null_mut();
        if WlanEnumInterfaces(handle, None, &mut if_list) == 0 && !if_list.is_null() {
            let count = (*if_list).dwNumberOfItems as usize;
            let ifaces =
                std::slice::from_raw_parts((*if_list).InterfaceInfo.as_ptr(), count);
            for iface in ifaces {
                let mut net_list: *mut WLAN_AVAILABLE_NETWORK_LIST = std::ptr::null_mut();
                if WlanGetAvailableNetworkList(
                    handle,
                    &iface.InterfaceGuid,
                    0,
                    None,
                    &mut net_list,
                ) == 0
                    && !net_list.is_null()
                {
                    let n_count = (*net_list).dwNumberOfItems as usize;
                    let nets = std::slice::from_raw_parts(
                        (*net_list).Network.as_ptr(),
                        n_count,
                    );
                    for net in nets {
                        let len = (net.dot11Ssid.uSSIDLength as usize).min(32);
                        let ssid = decode_cmd_output(&net.dot11Ssid.ucSSID[..len])
                            .trim()
                            .to_string();
                        if ssid.is_empty() || !seen.insert(ssid.clone()) {
                            continue;
                        }
                        let connected = (net.dwFlags & WLAN_AVAILABLE_NETWORK_CONNECTED) != 0;
                        // WLAN_AVAILABLE_NETWORK_HAS_PROFILE = 0x0000_0002
                        let has_profile = (net.dwFlags & 0x2) != 0;
                        out.push(WifiNetworkInfo {
                            ssid,
                            signal_quality: net.wlanSignalQuality,
                            connected,
                            secured: net.bSecurityEnabled.as_bool(),
                            has_profile,
                        });
                    }
                    WlanFreeMemory(net_list as *const _);
                }
            }
            WlanFreeMemory(if_list as *const _);
        }
        let _ = WlanCloseHandle(handle, None);
    }
    out.sort_by(|a, b| {
        b.connected
            .cmp(&a.connected)
            .then_with(|| b.signal_quality.cmp(&a.signal_quality))
    });
    out
}

pub fn flush_dns_cache() -> Result<String> {
    let out = hidden_cmd("ipconfig").arg("/flushdns").output()?;
    if out.status.success() {
        Ok(rws_core::t_cur("已成功刷新系统 DNS 解析缓存", "已成功清除系統 DNS 解析快取", "Flushed DNS resolver cache").into())
    } else {
        Err(anyhow!(
            "{}",
            rws_core::t_cur("刷新 DNS 缓存失败", "清除 DNS 快取失敗", "Failed to flush DNS cache")
        ))
    }
}
