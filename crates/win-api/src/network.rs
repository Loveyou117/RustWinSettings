use crate::reg::{
    Hive, decode_cmd_output, hidden_cmd, read_dword, read_string, write_dword, write_string,
};
use anyhow::{Result, anyhow};
use std::net::{Ipv4Addr, Ipv6Addr};
use windows::Win32::NetworkManagement::IpHelper::{
    GAA_FLAG_INCLUDE_GATEWAYS, GAA_FLAG_INCLUDE_PREFIX, GetAdaptersAddresses,
    IP_ADAPTER_ADDRESSES_LH,
};
use windows::Win32::Networking::WinInet::{
    INTERNET_OPTION_REFRESH, INTERNET_OPTION_SETTINGS_CHANGED, InternetSetOptionW,
};
use windows::Win32::Networking::WinSock::{AF_INET, AF_INET6, AF_UNSPEC, SOCKADDR_IN, SOCKADDR_IN6};

const INET_SETTINGS_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Internet Settings";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DohMode {
    Off,
    ManualOnly,
    AutoTemplate,
}

impl DohMode {
    pub fn as_key(self) -> &'static str {
        match self {
            DohMode::Off => "off",
            DohMode::ManualOnly => "manual",
            DohMode::AutoTemplate => "auto",
        }
    }

    pub fn from_key(k: &str) -> Self {
        match k {
            "manual" => DohMode::ManualOnly,
            "auto" => DohMode::AutoTemplate,
            _ => DohMode::Off,
        }
    }
}

#[derive(Debug, Clone)]
pub struct AdapterInfo {
    pub name: String,
    pub adapter_guid: String,
    pub description: String,
    pub ipv4: String,
    pub subnet_mask_v4: String,
    pub gateway_v4: String,
    pub dhcp_v4_enabled: bool,
    pub is_apipa_v4: bool,
    pub ipv6: String,
    pub prefix_len_v6: u8,
    pub gateway_v6: String,
    pub dhcp_v6_enabled: bool,
    pub dns_v4_dhcp: bool,
    pub dns_v4_primary: String,
    pub dns_v4_secondary: String,
    pub dns_v6_dhcp: bool,
    pub dns_v6_primary: String,
    pub dns_v6_secondary: String,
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

pub fn prefix_len_to_ipv4_mask(prefix_len: u8) -> String {
    let bits: u32 = if prefix_len == 0 {
        0
    } else if prefix_len >= 32 {
        u32::MAX
    } else {
        u32::MAX << (32 - prefix_len)
    };
    Ipv4Addr::from(bits).to_string()
}

pub fn is_apipa_ipv4(ip: &str) -> bool {
    ip.trim().starts_with("169.254.")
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
    let mut size: u32 = 64 * 1024;
    let mut buf = vec![0u8; size as usize];
    let flags = GAA_FLAG_INCLUDE_PREFIX | GAA_FLAG_INCLUDE_GATEWAYS;
    let mut ret = unsafe {
        GetAdaptersAddresses(
            AF_UNSPEC.0 as u32,
            flags,
            None,
            Some(buf.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH),
            &mut size,
        )
    };
    if ret == 111 {
        // ERROR_BUFFER_OVERFLOW
        buf.resize(size as usize, 0);
        ret = unsafe {
            GetAdaptersAddresses(
                AF_UNSPEC.0 as u32,
                flags,
                None,
                Some(buf.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH),
                &mut size,
            )
        };
    }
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
                let adapter_guid = a.AdapterName.to_string().unwrap_or_default();
                let description = a.Description.to_string().unwrap_or_default();
                let connected = a.OperStatus.0 == 1; // IfOperStatusUp
                let is_wifi = a.IfType == 71;

                // IP_ADAPTER_DHCP_ENABLED = 0x0000_0004, IP_ADAPTER_DHCPV6_ENABLED = 0x0000_0100 (or fallback)
                let raw_flags = a.Anonymous2.Flags;
                let mut dhcp_v4_enabled = (raw_flags & 0x0000_0004) != 0;

                // Double-check EnableDHCP in Tcpip registry for exact authoritative state
                let reg_if_v4 = format!(
                    r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\{}",
                    adapter_guid
                );
                if let Some(d) = read_dword(Hive::Hklm, &reg_if_v4, "EnableDHCP") {
                    dhcp_v4_enabled = d != 0;
                }
                let reg_static_dns_v4 =
                    read_string(Hive::Hklm, &reg_if_v4, "NameServer").unwrap_or_default();
                let mut dns_v4_list: Vec<String> = reg_static_dns_v4
                    .split([',', ';', ' '])
                    .map(|s| s.trim())
                    .filter(|s| s.parse::<Ipv4Addr>().is_ok())
                    .map(|s| s.to_string())
                    .collect();
                let dns_v4_dhcp = dns_v4_list.is_empty();

                let reg_if_v6 = format!(
                    r"SYSTEM\CurrentControlSet\Services\Tcpip6\Parameters\Interfaces\{}",
                    adapter_guid
                );
                let reg_static_dns_v6 =
                    read_string(Hive::Hklm, &reg_if_v6, "NameServer").unwrap_or_default();
                let mut dns_v6_list: Vec<String> = reg_static_dns_v6
                    .split([',', ';', ' '])
                    .map(|s| s.trim())
                    .filter(|s| s.parse::<Ipv6Addr>().is_ok())
                    .map(|s| s.to_string())
                    .collect();
                let dns_v6_dhcp = dns_v6_list.is_empty();
                let dhcp_v6_enabled = read_dword(Hive::Hklm, &reg_if_v6, "EnableDHCP")
                    .map(|d| d != 0)
                    .unwrap_or(true);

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
                let mut subnet_mask_v4 = String::new();
                let mut ipv6 = String::new();
                let mut prefix_len_v6 = 64u8;

                let mut u = a.FirstUnicastAddress;
                while !u.is_null() {
                    let ua = &*u;
                    let sa = ua.Address.lpSockaddr;
                    if !sa.is_null() {
                        if (*sa).sa_family == AF_INET && ipv4.is_empty() {
                            let sin = &*(sa as *const SOCKADDR_IN);
                            let octets = sin.sin_addr.S_un.S_addr.to_ne_bytes();
                            ipv4 = Ipv4Addr::from(octets).to_string();
                            subnet_mask_v4 = prefix_len_to_ipv4_mask(ua.OnLinkPrefixLength);
                        } else if (*sa).sa_family == AF_INET6 && ipv6.is_empty() {
                            let sin6 = &*(sa as *const SOCKADDR_IN6);
                            let addr6 = Ipv6Addr::from(sin6.sin6_addr.u.Byte);
                            // Prefer global/ULA over link-local fe80:: if possible
                            let s6 = addr6.to_string();
                            if !s6.starts_with("fe80:") {
                                ipv6 = s6;
                                prefix_len_v6 = ua.OnLinkPrefixLength;
                            }
                        }
                    }
                    u = ua.Next;
                }

                let mut gateway_v4 = String::new();
                let mut gateway_v6 = String::new();
                let mut gw = a.FirstGatewayAddress;
                while !gw.is_null() {
                    let ga = &*gw;
                    let sa = ga.Address.lpSockaddr;
                    if !sa.is_null() {
                        if (*sa).sa_family == AF_INET && gateway_v4.is_empty() {
                            let sin = &*(sa as *const SOCKADDR_IN);
                            let octets = sin.sin_addr.S_un.S_addr.to_ne_bytes();
                            gateway_v4 = Ipv4Addr::from(octets).to_string();
                        } else if (*sa).sa_family == AF_INET6 && gateway_v6.is_empty() {
                            let sin6 = &*(sa as *const SOCKADDR_IN6);
                            gateway_v6 = Ipv6Addr::from(sin6.sin6_addr.u.Byte).to_string();
                        }
                    }
                    gw = ga.Next;
                }

                if dns_v4_list.is_empty() || dns_v6_list.is_empty() {
                    let mut dn = a.FirstDnsServerAddress;
                    while !dn.is_null() {
                        let da = &*dn;
                        let sa = da.Address.lpSockaddr;
                        if !sa.is_null() {
                            if (*sa).sa_family == AF_INET && dns_v4_dhcp {
                                let sin = &*(sa as *const SOCKADDR_IN);
                                let octets = sin.sin_addr.S_un.S_addr.to_ne_bytes();
                                dns_v4_list.push(Ipv4Addr::from(octets).to_string());
                            } else if (*sa).sa_family == AF_INET6 && dns_v6_dhcp {
                                let sin6 = &*(sa as *const SOCKADDR_IN6);
                                let s6 = Ipv6Addr::from(sin6.sin6_addr.u.Byte).to_string();
                                if !s6.starts_with("fec0:") {
                                    dns_v6_list.push(s6);
                                }
                            }
                        }
                        dn = da.Next;
                    }
                }

                let is_apipa_v4 = is_apipa_ipv4(&ipv4);
                // APIPA (169.254.x.x) is Windows Auto-IP fallback when DHCP is active and no lease was obtained.
                // Never report an APIPA address as "Manual / Static IP"!
                if is_apipa_v4 {
                    dhcp_v4_enabled = true;
                }
                let dns_v4_primary = dns_v4_list.first().cloned().unwrap_or_default();
                let dns_v4_secondary = dns_v4_list.get(1).cloned().unwrap_or_default();
                let dns_v6_primary = dns_v6_list.first().cloned().unwrap_or_default();
                let dns_v6_secondary = dns_v6_list.get(1).cloned().unwrap_or_default();

                if connected || !ipv4.is_empty() {
                    adapters.push(AdapterInfo {
                        name,
                        adapter_guid,
                        description,
                        ipv4,
                        subnet_mask_v4,
                        gateway_v4,
                        dhcp_v4_enabled,
                        is_apipa_v4,
                        ipv6,
                        prefix_len_v6,
                        gateway_v6,
                        dhcp_v6_enabled,
                        dns_v4_dhcp,
                        dns_v4_primary,
                        dns_v4_secondary,
                        dns_v6_dhcp,
                        dns_v6_primary,
                        dns_v6_secondary,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_prefix_len_and_detects_apipa() {
        assert_eq!(prefix_len_to_ipv4_mask(24), "255.255.255.0");
        assert_eq!(prefix_len_to_ipv4_mask(16), "255.255.0.0");
        assert_eq!(prefix_len_to_ipv4_mask(8), "255.0.0.0");
        assert!(is_apipa_ipv4("169.254.89.146"));
        assert!(!is_apipa_ipv4("192.168.1.26"));
    }
}
