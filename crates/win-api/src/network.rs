use crate::reg::{Hive, decode_cmd_output, hidden_cmd, read_dword, read_string, write_dword, write_string};
use anyhow::{Result, anyhow};
use std::net::Ipv4Addr;
use windows::Win32::NetworkManagement::IpHelper::{
    GAA_FLAG_INCLUDE_PREFIX, GetAdaptersAddresses, IP_ADAPTER_ADDRESSES_LH,
};
use windows::Win32::Networking::WinInet::{
    INTERNET_OPTION_REFRESH, INTERNET_OPTION_SETTINGS_CHANGED, InternetSetOptionW,
};
use windows::Win32::Networking::WinSock::{AF_INET, AF_UNSPEC, SOCKADDR_IN};

const INET_SETTINGS_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Internet Settings";

#[derive(Debug, Clone)]
pub struct AdapterInfo {
    pub name: String,
    pub description: String,
    pub ipv4: String,
    pub mac: String,
    pub connected: bool,
    pub is_wifi: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DnsPreset {
    Dhcp,
    Cloudflare,
    Google,
    AliDns,
}

impl DnsPreset {
    pub fn label(self) -> &'static str {
        match self {
            DnsPreset::Dhcp => rws_core::t_cur("自动获取 (DHCP)", "自動取得 (DHCP)", "Automatic (DHCP)"),
            DnsPreset::Cloudflare => "Cloudflare (1.1.1.1)",
            DnsPreset::Google => "Google (8.8.8.8)",
            DnsPreset::AliDns => rws_core::t_cur("阿里 DNS (223.5.5.5)", "阿里 DNS (223.5.5.5)", "AliDNS (223.5.5.5)"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct NetworkState {
    pub proxy_enabled: bool,
    pub proxy_server: String,
    pub adapters: Vec<AdapterInfo>,
}

pub fn query_network_state() -> NetworkState {
    let proxy_enabled = read_dword(Hive::Hkcu, INET_SETTINGS_KEY, "ProxyEnable").unwrap_or(0) != 0;
    let proxy_server = read_string(Hive::Hkcu, INET_SETTINGS_KEY, "ProxyServer").unwrap_or_default();
    let adapters = query_adapters();
    NetworkState {
        proxy_enabled,
        proxy_server,
        adapters,
    }
}

pub fn set_system_proxy(enabled: bool, server: Option<&str>) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        INET_SETTINGS_KEY,
        "ProxyEnable",
        if enabled { 1 } else { 0 },
    )?;
    if let Some(srv) = server {
        if !srv.trim().is_empty() {
            write_string(Hive::Hkcu, INET_SETTINGS_KEY, "ProxyServer", srv.trim())?;
        }
    }
    unsafe {
        let _ = InternetSetOptionW(None, INTERNET_OPTION_SETTINGS_CHANGED, None, 0);
        let _ = InternetSetOptionW(None, INTERNET_OPTION_REFRESH, None, 0);
    }
    Ok(())
}

pub fn apply_dns_preset(adapter_name: &str, preset: DnsPreset) -> Result<()> {
    let out = match preset {
        DnsPreset::Dhcp => hidden_cmd("netsh")
            .args([
                "interface",
                "ip",
                "set",
                "dns",
                &format!("name={}", adapter_name),
                "source=dhcp",
            ])
            .output()?,
        DnsPreset::Cloudflare | DnsPreset::Google | DnsPreset::AliDns => {
            let (primary, secondary) = match preset {
                DnsPreset::Cloudflare => ("1.1.1.1", "1.0.0.1"),
                DnsPreset::Google => ("8.8.8.8", "8.8.4.4"),
                DnsPreset::AliDns => ("223.5.5.5", "223.6.6.6"),
                DnsPreset::Dhcp => unreachable!(),
            };
            let r1 = hidden_cmd("netsh")
                .args([
                    "interface",
                    "ip",
                    "set",
                    "dns",
                    &format!("name={}", adapter_name),
                    "static",
                    primary,
                ])
                .output()?;
            if !r1.status.success() {
                let d = decode_cmd_output(&r1.stderr);
                return Err(anyhow!(
                    "{}",
                    rws_core::t_cur_owned(
                        format!("设置主 DNS 失败（需要管理员权限）：{}", d.trim()),
                        format!("設定主 DNS 失敗（需要系統管理員權限）：{}", d.trim()),
                        format!("Failed to set primary DNS (Administrator required): {}", d.trim()),
                    )
                ));
            }
            hidden_cmd("netsh")
                .args([
                    "interface",
                    "ip",
                    "add",
                    "dns",
                    &format!("name={}", adapter_name),
                    secondary,
                    "index=2",
                ])
                .output()?
        }
    };
    if out.status.success() {
        Ok(())
    } else {
        let d = decode_cmd_output(&out.stderr);
        Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("修改 DNS 失败：{}", d.trim()),
                format!("修改 DNS 失敗：{}", d.trim()),
                format!("Failed to change DNS: {}", d.trim()),
            )
        ))
    }
}

pub fn query_adapters() -> Vec<AdapterInfo> {
    let mut size: u32 = 32 * 1024;
    let mut buf = vec![0u8; size as usize];
    let ret = unsafe {
        GetAdaptersAddresses(
            AF_UNSPEC.0 as u32,
            GAA_FLAG_INCLUDE_PREFIX,
            None,
            Some(buf.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH),
            &mut size,
        )
    };
    if ret != 0 {
        return Vec::new();
    }

    let mut adapters = Vec::new();
    let mut curr = buf.as_ptr() as *const IP_ADAPTER_ADDRESSES_LH;
    unsafe {
        while !curr.is_null() {
            let a = &*curr;
            // Skip loopback (24) & tunnel (131)
            if a.IfType != 24 && a.IfType != 131 {
                let name = a.FriendlyName.to_string().unwrap_or_default();
                let description = a.Description.to_string().unwrap_or_default();
                let connected = a.OperStatus.0 == 1; // IfOperStatusUp
                let is_wifi = a.IfType == 71;

                let mac = if a.PhysicalAddressLength == 6 {
                    a.PhysicalAddress[..6]
                        .iter()
                        .map(|b| format!("{:02X}", b))
                        .collect::<Vec<_>>()
                        .join(":")
                } else {
                    String::new()
                };

                let mut ipv4 = String::new();
                let mut u = a.FirstUnicastAddress;
                while !u.is_null() {
                    let ua = &*u;
                    let sa = ua.Address.lpSockaddr;
                    if !sa.is_null() && (*sa).sa_family == AF_INET {
                        let sin = &*(sa as *const SOCKADDR_IN);
                        let octets = sin.sin_addr.S_un.S_addr.to_ne_bytes();
                        ipv4 = Ipv4Addr::from(octets).to_string();
                        break;
                    }
                    u = ua.Next;
                }

                if connected || !ipv4.is_empty() {
                    adapters.push(AdapterInfo {
                        name,
                        description,
                        ipv4: if ipv4.is_empty() {
                            "未分配 IPv4".into()
                        } else {
                            ipv4
                        },
                        mac,
                        connected,
                        is_wifi,
                    });
                }
            }
            curr = a.Next;
        }
    }
    adapters.sort_by_key(|a| !a.connected);
    adapters
}
