use crate::reg::{Hive, decode_cmd_output, hidden_cmd, read_dword, write_dword};
use anyhow::{Result, anyhow};
use windows::Devices::Radios::{Radio, RadioKind, RadioState};
use windows::Networking::Connectivity::NetworkInformation;
use windows::Networking::NetworkOperators::{
    NetworkOperatorTetheringManager, TetheringOperationalState,
};
use windows::Win32::Devices::Bluetooth::{
    BLUETOOTH_DEVICE_INFO, BluetoothAuthenticateDeviceEx,
};
use windows::Win32::NetworkManagement::IpHelper::{
    FreeMibTable, GetIfTable2, MIB_IF_TABLE2,
};
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize};
use windows::core::HSTRING;

// ============================================================================
// 16–18. Bluetooth Radio Toggle, Bluetooth Pairing, USB/Cameras/Pen & Ink
// ============================================================================

#[derive(Debug, Clone)]
pub struct CameraScannerItem {
    pub name: String,
    pub class_name: String,
    pub status: String,
}

#[derive(Debug, Clone)]
pub struct DevicesExtrasState {
    pub bluetooth_radio_available: bool,
    pub bluetooth_radio_on: bool,
    pub usb_notify_errors: bool,
    pub pen_right_handed: bool,
    pub pen_show_visual_effects: bool,
    pub pen_show_cursor: bool,
    pub cameras_scanners: Vec<CameraScannerItem>,
}

pub fn query_bluetooth_radio() -> (bool, bool) {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let res = (|| -> Result<(bool, bool)> {
            unsafe {
                let _ = RoInitialize(RO_INIT_MULTITHREADED);
            }
            let radios = Radio::GetRadiosAsync()?.get()?;
            for i in 0..radios.Size()? {
                let r = radios.GetAt(i)?;
                if r.Kind()? == RadioKind::Bluetooth {
                    let on = r.State()? == RadioState::On;
                    return Ok((true, on));
                }
            }
            Ok((false, false))
        })()
        .unwrap_or((false, false));
        let _ = tx.send(res);
    });
    rx.recv_timeout(std::time::Duration::from_millis(1200))
        .unwrap_or((false, false))
}

pub fn set_bluetooth_radio_enabled(enable: bool) -> Result<()> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let res: Result<()> = (|| {
            unsafe {
                let _ = RoInitialize(RO_INIT_MULTITHREADED);
            }
            let radios = Radio::GetRadiosAsync()?.get()?;
            let target = if enable { RadioState::On } else { RadioState::Off };
            let mut found = false;
            for i in 0..radios.Size()? {
                let r = radios.GetAt(i)?;
                if r.Kind()? == RadioKind::Bluetooth {
                    found = true;
                    let _ = r.SetStateAsync(target)?.get()?;
                }
            }
            if !found {
                return Err(anyhow!(
                    "{}",
                    rws_core::t_cur("未检测到本机蓝牙无线电硬件", "未偵測到本機藍牙無線電硬體", "No Bluetooth radio detected on this PC")
                ));
            }
            Ok(())
        })();
        let _ = tx.send(res);
    });
    rx.recv_timeout(std::time::Duration::from_secs(5))
        .unwrap_or_else(|_| {
            Err(anyhow!(
                "{}",
                rws_core::t_cur("蓝牙开关响应超时", "藍牙開關回應逾時", "Bluetooth radio toggle timed out")
            ))
        })
}

pub fn pair_bluetooth_device(raw_address: u64) -> Result<()> {
    let mut info = BLUETOOTH_DEVICE_INFO {
        dwSize: std::mem::size_of::<BLUETOOTH_DEVICE_INFO>() as u32,
        ..Default::default()
    };
    info.Address.Anonymous.ullLong = raw_address;
    let hwnd = crate::reg::find_current_process_main_hwnd();
    let err = unsafe {
        BluetoothAuthenticateDeviceEx(
            Some(hwnd),
            None,
            &mut info,
            None,
            windows::Win32::Devices::Bluetooth::MITMProtectionNotRequired,
        )
    };
    if err == 0 {
        Ok(())
    } else {
        Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("发起蓝牙配对失败（错误码 {}），请确认设备处于可发现配对模式", err),
                format!("發起藍牙配對失敗（錯誤碼 {}），請確認裝置處於可被偵測配對模式", err),
                format!("Bluetooth pairing failed (code {}); ensure device is in pairing mode", err),
            )
        ))
    }
}

pub fn query_cameras_and_scanners() -> Vec<CameraScannerItem> {
    let out = hidden_cmd("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; Get-PnpDevice -Class Camera,Image -ErrorAction SilentlyContinue | Select-Object -First 20 | ForEach-Object { ($_.FriendlyName) + '|' + ($_.Class) + '|' + ($_.Status) }",
        ])
        .output();
    let Ok(o) = out else {
        return Vec::new();
    };
    let text = decode_cmd_output(&o.stdout);
    let mut list = Vec::new();
    for line in text.lines() {
        let parts: Vec<&str> = line.split('|').collect();
        if parts.len() >= 3 && !parts[0].trim().is_empty() {
            list.push(CameraScannerItem {
                name: parts[0].trim().to_string(),
                class_name: parts[1].trim().to_string(),
                status: parts[2].trim().to_string(),
            });
        }
    }
    list
}

pub fn query_devices_extras() -> DevicesExtrasState {
    let (bluetooth_radio_available, bluetooth_radio_on) = query_bluetooth_radio();
    let usb_notify_errors =
        read_dword(Hive::Hkcu, r"Software\Microsoft\Shell\USB", "NotifyOnUsbErrors").unwrap_or(1)
            != 0;
    let pen_right_handed =
        read_dword(Hive::Hkcu, r"Software\Microsoft\Windows NT\CurrentVersion\Windows", "MenuDropAlignment")
            .unwrap_or(0)
            == 0;
    let pen_show_visual_effects = read_dword(
        Hive::Hkcu,
        r"Control Panel\Cursors",
        "ContactVisualization",
    )
    .unwrap_or(1)
        != 0;
    let pen_show_cursor = read_dword(
        Hive::Hkcu,
        r"Software\Microsoft\Wisp\Pen\SysEventParameters",
        "Cursor",
    )
    .unwrap_or(1)
        != 0;
    DevicesExtrasState {
        bluetooth_radio_available,
        bluetooth_radio_on,
        usb_notify_errors,
        pen_right_handed,
        pen_show_visual_effects,
        pen_show_cursor,
        cameras_scanners: Vec::new(),
    }
}

pub fn set_usb_notifications(enabled: bool) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        r"Software\Microsoft\Shell\USB",
        "NotifyOnUsbErrors",
        if enabled { 1 } else { 0 },
    )
}

pub fn set_pen_ink_setting(key: &str, enabled: bool) -> Result<()> {
    match key {
        "right_handed" => write_dword(
            Hive::Hkcu,
            r"Software\Microsoft\Windows NT\CurrentVersion\Windows",
            "MenuDropAlignment",
            if enabled { 0 } else { 1 },
        ),
        "visual_effects" => write_dword(
            Hive::Hkcu,
            r"Control Panel\Cursors",
            "ContactVisualization",
            if enabled { 1 } else { 0 },
        ),
        _ => write_dword(
            Hive::Hkcu,
            r"Software\Microsoft\Wisp\Pen\SysEventParameters",
            "Cursor",
            if enabled { 1 } else { 0 },
        ),
    }
}

// ============================================================================
// 19–22. Airplane Mode, Mobile Hotspot, Static IPv4, Metered, Data Usage, Reset
// ============================================================================

#[derive(Debug, Clone)]
pub struct NetworkExtrasState {
    pub airplane_mode: bool,
    pub hotspot_supported: bool,
    pub hotspot_enabled: bool,
    pub hotspot_ssid: String,
    pub hotspot_password: String,
    pub metered_enabled: bool,
    pub total_rx_bytes: u64,
    pub total_tx_bytes: u64,
}

const AIRPLANE_KEY: &str = r"SYSTEM\CurrentControlSet\Control\RadioManagement\SystemRadioState";
const MEDIA_COST_KEY: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\NetworkList\DefaultMediaCost";

pub fn query_hotspot_state() -> (bool, bool, String, String) {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let res = (|| -> Result<(bool, bool, String, String)> {
            unsafe {
                let _ = RoInitialize(RO_INIT_MULTITHREADED);
            }
            let profile = NetworkInformation::GetInternetConnectionProfile()?;
            let mgr = NetworkOperatorTetheringManager::CreateFromConnectionProfile(&profile)?;
            let on = mgr.TetheringOperationalState()? == TetheringOperationalState::On;
            let cfg = mgr.GetCurrentAccessPointConfiguration()?;
            let ssid = cfg.Ssid()?.to_string();
            let pwd = cfg.Passphrase()?.to_string();
            Ok((true, on, ssid, pwd))
        })()
        .unwrap_or((false, false, String::new(), String::new()));
        let _ = tx.send(res);
    });
    rx.recv_timeout(std::time::Duration::from_millis(1200))
        .unwrap_or((false, false, String::new(), String::new()))
}

pub fn query_network_data_usage() -> (u64, u64) {
    let mut rx_total = 0u64;
    let mut tx_total = 0u64;
    unsafe {
        let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        if GetIfTable2(&mut table).is_ok() && !table.is_null() {
            let count = (*table).NumEntries as usize;
            let rows = std::slice::from_raw_parts((*table).Table.as_ptr(), count);
            for r in rows {
                // Physical Ethernet (6) or Wi-Fi (71)
                if (r.Type == 6 || r.Type == 71) && r.OperStatus.0 == 1 {
                    rx_total = rx_total.saturating_add(r.InOctets);
                    tx_total = tx_total.saturating_add(r.OutOctets);
                }
            }
            FreeMibTable(table as *const _);
        }
    }
    (rx_total, tx_total)
}

pub fn query_network_extras() -> NetworkExtrasState {
    let airplane_mode = read_dword(Hive::Hklm, AIRPLANE_KEY, "").unwrap_or(0) == 1;
    let (hotspot_supported, hotspot_enabled, hotspot_ssid, hotspot_password) = query_hotspot_state();
    let wifi_cost = read_dword(Hive::Hklm, MEDIA_COST_KEY, "WiFi").unwrap_or(1);
    let eth_cost = read_dword(Hive::Hklm, MEDIA_COST_KEY, "Ethernet").unwrap_or(1);
    let metered_enabled = wifi_cost == 2 || eth_cost == 2;
    let (total_rx_bytes, total_tx_bytes) = query_network_data_usage();

    NetworkExtrasState {
        airplane_mode,
        hotspot_supported,
        hotspot_enabled,
        hotspot_ssid,
        hotspot_password,
        metered_enabled,
        total_rx_bytes,
        total_tx_bytes,
    }
}

pub fn set_airplane_mode(enabled: bool) -> Result<()> {
    let _ = write_dword(Hive::Hklm, AIRPLANE_KEY, "", if enabled { 1 } else { 0 });
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let res: Result<()> = (|| {
            unsafe {
                let _ = RoInitialize(RO_INIT_MULTITHREADED);
            }
            let radios = Radio::GetRadiosAsync()?.get()?;
            let target = if enabled { RadioState::Off } else { RadioState::On };
            for i in 0..radios.Size()? {
                let r = radios.GetAt(i)?;
                let kind = r.Kind()?;
                if kind == RadioKind::WiFi || kind == RadioKind::Bluetooth || kind == RadioKind::MobileBroadband {
                    let _ = r.SetStateAsync(target)?.get();
                }
            }
            Ok(())
        })();
        let _ = tx.send(res);
    });
    rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap_or(Ok(()))
}

pub fn set_mobile_hotspot(enabled: bool, ssid: Option<&str>, password: Option<&str>) -> Result<()> {
    let ssid_o = ssid.map(|s| s.trim().to_string());
    let pwd_o = password.map(|s| s.to_string());
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let res: Result<()> = (|| {
            unsafe {
                let _ = RoInitialize(RO_INIT_MULTITHREADED);
            }
            let profile = NetworkInformation::GetInternetConnectionProfile().map_err(|_| {
                anyhow!(
                    "{}",
                    rws_core::t_cur("当前无可用互联网连接，无法开启移动热点", "目前無可用網際網路連線，無法開啟行動熱點", "No internet connection available to share as hotspot")
                )
            })?;
            let mgr = NetworkOperatorTetheringManager::CreateFromConnectionProfile(&profile)?;
            if let (Some(s), Some(p)) = (ssid_o, pwd_o) {
                if !s.is_empty() && p.len() >= 8 {
                    let cfg = mgr.GetCurrentAccessPointConfiguration()?;
                    cfg.SetSsid(&HSTRING::from(s))?;
                    cfg.SetPassphrase(&HSTRING::from(p))?;
                    let _ = mgr.ConfigureAccessPointAsync(&cfg)?.get()?;
                }
            }
            if enabled {
                let r = mgr.StartTetheringAsync()?.get()?;
                if r.Status()?.0 != 0 {
                    return Err(anyhow!(
                        "{}",
                        rws_core::t_cur("启动移动热点失败（请确认设备配备无线网卡）", "啟動行動熱點失敗（請確認裝置配備無線網卡）", "Failed to start Mobile Hotspot (Wi-Fi adapter required)")
                    ));
                }
            } else {
                let _ = mgr.StopTetheringAsync()?.get()?;
            }
            Ok(())
        })();
        let _ = tx.send(res);
    });
    rx.recv_timeout(std::time::Duration::from_secs(10))
        .unwrap_or_else(|_| {
            Err(anyhow!(
                "{}",
                rws_core::t_cur("移动热点操作超时", "行動熱點操作逾時", "Mobile Hotspot operation timed out")
            ))
        })
}

pub fn set_adapter_static_ipv4(adapter: &str, ip: &str, mask: &str, gateway: &str) -> Result<()> {
    let mut args = vec![
        "interface".to_string(),
        "ip".to_string(),
        "set".to_string(),
        "address".to_string(),
        format!("name={}", adapter),
        "source=static".to_string(),
        format!("addr={}", ip.trim()),
        format!("mask={}", mask.trim()),
    ];
    if !gateway.trim().is_empty() {
        args.push(format!("gateway={}", gateway.trim()));
    }
    let out = hidden_cmd("netsh").args(&args).output()?;
    if out.status.success() {
        Ok(())
    } else {
        let d = decode_cmd_output(&out.stderr);
        Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("设置静态 IP 失败（需管理员权限）：{}", d.trim()),
                format!("設定靜態 IP 失敗（需系統管理員權限）：{}", d.trim()),
                format!("Failed to set static IP (Administrator required): {}", d.trim()),
            )
        ))
    }
}

pub fn set_adapter_dhcp_ipv4(adapter: &str) -> Result<()> {
    let out = hidden_cmd("netsh")
        .args([
            "interface",
            "ip",
            "set",
            "address",
            &format!("name={}", adapter),
            "source=dhcp",
        ])
        .output()?;
    if out.status.success() {
        Ok(())
    } else {
        Err(anyhow!(
            "{}",
            rws_core::t_cur("切换为自动获取 IP (DHCP) 失败", "切換為自動取得 IP (DHCP) 失敗", "Failed to switch IPv4 to DHCP")
        ))
    }
}

#[derive(Debug, Clone)]
pub struct AdapterIpEditConfig {
    pub manual: bool,
    pub ipv4_enabled: bool,
    pub ipv4_addr: String,
    pub ipv4_mask: String,
    pub ipv4_gateway: String,
    pub ipv4_dns_primary: String,
    pub ipv4_dns_secondary: String,
    pub ipv4_doh_primary: crate::network::DohMode,
    pub ipv4_doh_secondary: crate::network::DohMode,
    pub ipv6_enabled: bool,
    pub ipv6_addr: String,
    pub ipv6_prefix_len: String,
    pub ipv6_gateway: String,
    pub ipv6_dns_primary: String,
    pub ipv6_dns_secondary: String,
    pub ipv6_doh_primary: crate::network::DohMode,
    pub ipv6_doh_secondary: crate::network::DohMode,
}

#[derive(Debug, Clone)]
pub struct AdapterDnsEditConfig {
    pub manual: bool,
    pub ipv4_enabled: bool,
    pub ipv4_dns_primary: String,
    pub ipv4_dns_secondary: String,
    pub ipv4_doh_primary: crate::network::DohMode,
    pub ipv4_doh_secondary: crate::network::DohMode,
    pub ipv6_enabled: bool,
    pub ipv6_dns_primary: String,
    pub ipv6_dns_secondary: String,
    pub ipv6_doh_primary: crate::network::DohMode,
    pub ipv6_doh_secondary: crate::network::DohMode,
}

fn apply_doh_rule(server_ip: &str, mode: crate::network::DohMode) {
    let ip = server_ip.trim();
    if ip.is_empty() {
        return;
    }
    match mode {
        crate::network::DohMode::Off => {
            let _ = hidden_cmd("netsh")
                .args(["dns", "delete", "encryption", &format!("server={}", ip)])
                .output();
        }
        crate::network::DohMode::ManualOnly | crate::network::DohMode::AutoTemplate => {
            let allow_fb = if mode == crate::network::DohMode::AutoTemplate {
                "yes"
            } else {
                "no"
            };
            let _ = hidden_cmd("netsh")
                .args([
                    "dns",
                    "add",
                    "encryption",
                    &format!("server={}", ip),
                    "autoupgrade=yes",
                    &format!("udpfallback={}", allow_fb),
                ])
                .output();
        }
    }
}

pub fn apply_adapter_dns_config(adapter: &str, cfg: &AdapterDnsEditConfig) -> Result<()> {
    if !cfg.manual {
        let r4 = hidden_cmd("netsh")
            .args([
                "interface",
                "ip",
                "set",
                "dns",
                &format!("name={}", adapter),
                "source=dhcp",
            ])
            .output()?;
        let _ = hidden_cmd("netsh")
            .args([
                "interface",
                "ipv6",
                "set",
                "dnsservers",
                &format!("name={}", adapter),
                "source=dhcp",
            ])
            .output();
        if !r4.status.success() {
            let d = decode_cmd_output(&r4.stderr);
            return Err(anyhow!(
                "{}",
                rws_core::t_cur_owned(
                    format!("恢复自动 DNS 失败：{}", d.trim()),
                    format!("還原自動 DNS 失敗：{}", d.trim()),
                    format!("Failed to restore automatic DNS: {}", d.trim()),
                )
            ));
        }
        return Ok(());
    }

    if cfg.ipv4_enabled {
        let p4 = cfg.ipv4_dns_primary.trim();
        let s4 = cfg.ipv4_dns_secondary.trim();
        if p4.is_empty() {
            let _ = hidden_cmd("netsh")
                .args([
                    "interface",
                    "ip",
                    "set",
                    "dns",
                    &format!("name={}", adapter),
                    "source=dhcp",
                ])
                .output();
        } else {
            let r1 = hidden_cmd("netsh")
                .args([
                    "interface",
                    "ip",
                    "set",
                    "dns",
                    &format!("name={}", adapter),
                    "static",
                    p4,
                    "validate=no",
                ])
                .output()?;
            if !r1.status.success() {
                let d = decode_cmd_output(&r1.stderr);
                return Err(anyhow!(
                    "{}",
                    rws_core::t_cur_owned(
                        format!("设置 IPv4 首选 DNS 失败：{}", d.trim()),
                        format!("設定 IPv4 慣用 DNS 失敗：{}", d.trim()),
                        format!("Failed to set IPv4 primary DNS: {}", d.trim()),
                    )
                ));
            }
            apply_doh_rule(p4, cfg.ipv4_doh_primary);
            if !s4.is_empty() {
                let _ = hidden_cmd("netsh")
                    .args([
                        "interface",
                        "ip",
                        "add",
                        "dns",
                        &format!("name={}", adapter),
                        s4,
                        "index=2",
                        "validate=no",
                    ])
                    .output();
                apply_doh_rule(s4, cfg.ipv4_doh_secondary);
            }
        }
    }

    if cfg.ipv6_enabled {
        let p6 = cfg.ipv6_dns_primary.trim();
        let s6 = cfg.ipv6_dns_secondary.trim();
        if p6.is_empty() {
            let _ = hidden_cmd("netsh")
                .args([
                    "interface",
                    "ipv6",
                    "set",
                    "dnsservers",
                    &format!("name={}", adapter),
                    "source=dhcp",
                ])
                .output();
        } else {
            let r1 = hidden_cmd("netsh")
                .args([
                    "interface",
                    "ipv6",
                    "set",
                    "dnsservers",
                    &format!("name={}", adapter),
                    "static",
                    p6,
                    "primary",
                    "validate=no",
                ])
                .output()?;
            if !r1.status.success() {
                let d = decode_cmd_output(&r1.stderr);
                return Err(anyhow!(
                    "{}",
                    rws_core::t_cur_owned(
                        format!("设置 IPv6 首选 DNS 失败：{}", d.trim()),
                        format!("設定 IPv6 慣用 DNS 失敗：{}", d.trim()),
                        format!("Failed to set IPv6 primary DNS: {}", d.trim()),
                    )
                ));
            }
            apply_doh_rule(p6, cfg.ipv6_doh_primary);
            if !s6.is_empty() {
                let _ = hidden_cmd("netsh")
                    .args([
                        "interface",
                        "ipv6",
                        "add",
                        "dnsservers",
                        &format!("name={}", adapter),
                        s6,
                        "index=2",
                        "validate=no",
                    ])
                    .output();
                apply_doh_rule(s6, cfg.ipv6_doh_secondary);
            }
        }
    }
    Ok(())
}

pub fn apply_adapter_ip_config(adapter: &str, cfg: &AdapterIpEditConfig) -> Result<()> {
    if !cfg.manual {
        set_adapter_dhcp_ipv4(adapter)?;
        let _ = hidden_cmd("netsh")
            .args([
                "interface",
                "ip",
                "set",
                "dns",
                &format!("name={}", adapter),
                "source=dhcp",
            ])
            .output();
        let _ = hidden_cmd("netsh")
            .args([
                "interface",
                "ipv6",
                "set",
                "interface",
                &format!("interface={}", adapter),
                "routerdiscovery=enabled",
            ])
            .output();
        let _ = hidden_cmd("netsh")
            .args([
                "interface",
                "ipv6",
                "set",
                "dnsservers",
                &format!("name={}", adapter),
                "source=dhcp",
            ])
            .output();
        return Ok(());
    }

    if cfg.ipv4_enabled {
        let ip = cfg.ipv4_addr.trim();
        let mask = if cfg.ipv4_mask.trim().is_empty() {
            "255.255.255.0"
        } else {
            cfg.ipv4_mask.trim()
        };
        if !ip.is_empty() {
            set_adapter_static_ipv4(adapter, ip, mask, &cfg.ipv4_gateway)?;
        }
    }

    if cfg.ipv6_enabled {
        let ip6 = cfg.ipv6_addr.trim();
        if !ip6.is_empty() {
            let prefix: u8 = cfg.ipv6_prefix_len.trim().parse().unwrap_or(64).clamp(1, 128);
            let r6 = hidden_cmd("netsh")
                .args([
                    "interface",
                    "ipv6",
                    "set",
                    "address",
                    &format!("interface={}", adapter),
                    &format!("address={}/{}", ip6, prefix),
                ])
                .output()?;
            if !r6.status.success() {
                let d = decode_cmd_output(&r6.stderr);
                return Err(anyhow!(
                    "{}",
                    rws_core::t_cur_owned(
                        format!("设置静态 IPv6 失败：{}", d.trim()),
                        format!("設定靜態 IPv6 失敗：{}", d.trim()),
                        format!("Failed to set static IPv6: {}", d.trim()),
                    )
                ));
            }
            let gw6 = cfg.ipv6_gateway.trim();
            if !gw6.is_empty() {
                let _ = hidden_cmd("netsh")
                    .args([
                        "interface",
                        "ipv6",
                        "add",
                        "route",
                        "::/0",
                        &format!("interface={}", adapter),
                        &format!("nexthop={}", gw6),
                    ])
                    .output();
            }
        }
    }

    let dns_cfg = AdapterDnsEditConfig {
        manual: true,
        ipv4_enabled: cfg.ipv4_enabled && !cfg.ipv4_dns_primary.trim().is_empty(),
        ipv4_dns_primary: cfg.ipv4_dns_primary.clone(),
        ipv4_dns_secondary: cfg.ipv4_dns_secondary.clone(),
        ipv4_doh_primary: cfg.ipv4_doh_primary,
        ipv4_doh_secondary: cfg.ipv4_doh_secondary,
        ipv6_enabled: cfg.ipv6_enabled && !cfg.ipv6_dns_primary.trim().is_empty(),
        ipv6_dns_primary: cfg.ipv6_dns_primary.clone(),
        ipv6_dns_secondary: cfg.ipv6_dns_secondary.clone(),
        ipv6_doh_primary: cfg.ipv6_doh_primary,
        ipv6_doh_secondary: cfg.ipv6_doh_secondary,
    };
    if dns_cfg.ipv4_enabled || dns_cfg.ipv6_enabled {
        apply_adapter_dns_config(adapter, &dns_cfg)?;
    }
    Ok(())
}

pub fn set_metered_connection(enabled: bool) -> Result<()> {
    let val = if enabled { 2 } else { 1 };
    write_dword(Hive::Hklm, MEDIA_COST_KEY, "WiFi", val)?;
    let _ = write_dword(Hive::Hklm, MEDIA_COST_KEY, "Ethernet", val);
    Ok(())
}

pub fn reset_network_stack() -> Result<String> {
    let _ = hidden_cmd("netsh").args(["winsock", "reset"]).output();
    let _ = hidden_cmd("netsh").args(["int", "ip", "reset"]).output();
    let _ = hidden_cmd("ipconfig").arg("/flushdns").output();
    Ok(rws_core::t_cur(
        "已重置 Winsock 与 TCP/IP 协议栈，重启电脑后完全生效",
        "已重設 Winsock 與 TCP/IP 通訊協定堆疊，重新啟動電腦後完全生效",
        "Winsock & TCP/IP network stack reset; restart PC to complete",
    )
    .into())
}
