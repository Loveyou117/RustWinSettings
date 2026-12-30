use crate::reg::{Hive, delete_value, read_dword, read_string, write_dword, write_string};
use anyhow::Result;
use chrono::{Duration, Utc};

const CONSENT_ROOT: &str =
    r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore";
const FW_DOMAIN: &str =
    r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\DomainProfile";
const FW_STANDARD: &str =
    r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\StandardProfile";
const FW_PUBLIC: &str =
    r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\PublicProfile";
const DEFENDER_RT: &str = r"SOFTWARE\Microsoft\Windows Defender\Real-Time Protection";
const WU_UX_KEY: &str = r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings";
const DO_POLICY_KEY: &str = r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization";

#[derive(Debug, Clone)]
pub struct ConsentPermission {
    pub key: &'static str,
    pub label: &'static str,
    pub desc: &'static str,
    pub allowed: bool,
}

#[derive(Debug, Clone)]
pub struct PrivacySecurityState {
    pub firewall_domain: bool,
    pub firewall_private: bool,
    pub firewall_public: bool,
    pub defender_realtime: bool,
    pub permissions: Vec<ConsentPermission>,
}

#[derive(Debug, Clone)]
pub struct WindowsUpdateState {
    pub paused_until: Option<String>,
    pub delivery_p2p_enabled: bool,
}

pub fn query_privacy_security() -> PrivacySecurityState {
    let firewall_domain = read_dword(Hive::Hklm, FW_DOMAIN, "EnableFirewall").unwrap_or(1) != 0;
    let firewall_private = read_dword(Hive::Hklm, FW_STANDARD, "EnableFirewall").unwrap_or(1) != 0;
    let firewall_public = read_dword(Hive::Hklm, FW_PUBLIC, "EnableFirewall").unwrap_or(1) != 0;
    let defender_disabled =
        read_dword(Hive::Hklm, DEFENDER_RT, "DisableRealtimeMonitoring").unwrap_or(0) != 0;

    let caps: &[(&'static str, &'static str, &'static str)] = &[
        ("location", "位置权限", "允许应用访问设备地理位置"),
        ("webcam", "相机权限", "允许桌面与商店程序调用摄像头"),
        ("microphone", "麦克风权限", "允许应用访问系统音频输入与录音"),
        ("userNotificationListener", "通知访问权限", "允许应用读取和转发系统通知"),
        ("userAccountInformation", "账户信息权限", "允许应用访问你的用户名和头像"),
        ("contacts", "通讯录权限", "允许应用读取联系人列表"),
        ("appointments", "日历权限", "允许应用访问系统日程安排"),
        ("appDiagnostics", "应用诊断信息权限", "允许应用获取其他应用的诊断数据"),
    ];

    let permissions = caps
        .iter()
        .map(|&(key, label, desc)| {
            let sub = format!("{}\\{}", CONSENT_ROOT, key);
            let allowed = read_string(Hive::Hkcu, &sub, "Value")
                .map(|v| !v.eq_ignore_ascii_case("Deny"))
                .unwrap_or(true);
            ConsentPermission {
                key,
                label,
                desc,
                allowed,
            }
        })
        .collect();

    PrivacySecurityState {
        firewall_domain,
        firewall_private,
        firewall_public,
        defender_realtime: !defender_disabled,
        permissions,
    }
}

pub fn set_consent_permission(cap_key: &str, allow: bool) -> Result<()> {
    let sub = format!("{}\\{}", CONSENT_ROOT, cap_key);
    write_string(
        Hive::Hkcu,
        &sub,
        "Value",
        if allow { "Allow" } else { "Deny" },
    )
}

pub fn query_windows_update() -> WindowsUpdateState {
    let paused_until = read_string(Hive::Hklm, WU_UX_KEY, "PauseUpdatesExpiryTime")
        .filter(|s| !s.trim().is_empty());
    let do_mode = read_dword(Hive::Hklm, DO_POLICY_KEY, "DODownloadMode").unwrap_or(1);
    WindowsUpdateState {
        paused_until,
        delivery_p2p_enabled: do_mode != 0 && do_mode != 99,
    }
}

pub fn pause_windows_update_days(days: i64) -> Result<String> {
    let now = Utc::now();
    let end = now + Duration::days(days);
    let start_s = now.format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let end_s = end.format("%Y-%m-%dT%H:%M:%SZ").to_string();

    write_string(Hive::Hklm, WU_UX_KEY, "PauseUpdatesStartTime", &start_s)?;
    write_string(Hive::Hklm, WU_UX_KEY, "PauseUpdatesExpiryTime", &end_s)?;
    write_string(Hive::Hklm, WU_UX_KEY, "PauseFeatureUpdatesStartTime", &start_s)?;
    write_string(Hive::Hklm, WU_UX_KEY, "PauseFeatureUpdatesEndTime", &end_s)?;
    write_string(Hive::Hklm, WU_UX_KEY, "PauseQualityUpdatesStartTime", &start_s)?;
    write_string(Hive::Hklm, WU_UX_KEY, "PauseQualityUpdatesEndTime", &end_s)?;
    Ok(end_s)
}

pub fn resume_windows_update() -> Result<()> {
    for val in [
        "PauseUpdatesStartTime",
        "PauseUpdatesExpiryTime",
        "PauseFeatureUpdatesStartTime",
        "PauseFeatureUpdatesEndTime",
        "PauseQualityUpdatesStartTime",
        "PauseQualityUpdatesEndTime",
    ] {
        let _ = delete_value(Hive::Hklm, WU_UX_KEY, val);
    }
    Ok(())
}

pub fn set_delivery_optimization_p2p(enabled: bool) -> Result<()> {
    write_dword(
        Hive::Hklm,
        DO_POLICY_KEY,
        "DODownloadMode",
        if enabled { 1 } else { 0 },
    )
}
