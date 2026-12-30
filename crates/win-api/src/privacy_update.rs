use crate::reg::{
    Hive, decode_cmd_output, delete_value, hidden_cmd, read_dword, read_string, write_dword,
    write_string,
};
use anyhow::{Result, anyhow};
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
const DEFENDER_FEATURES: &str = r"SOFTWARE\Microsoft\Windows Defender\Features";
const DEFENDER_POLICY: &str = r"SOFTWARE\Policies\Microsoft\Windows Defender";
const DEFENDER_POLICY_RT: &str =
    r"SOFTWARE\Policies\Microsoft\Windows Defender\Real-Time Protection";
const WU_UX_KEY: &str = r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings";
const WU_POLICY_KEY: &str = r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate";
const WU_POLICY_AU_KEY: &str = r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU";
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
    pub defender_tamper_protection: bool,
    pub defender_permanently_disabled: bool,
    pub permissions: Vec<ConsentPermission>,
}

#[derive(Debug, Clone)]
pub struct WindowsUpdateState {
    pub paused_until: Option<String>,
    pub delivery_p2p_enabled: bool,
    pub permanently_disabled: bool,
}

pub fn query_privacy_security() -> PrivacySecurityState {
    let firewall_domain = read_dword(Hive::Hklm, FW_DOMAIN, "EnableFirewall").unwrap_or(1) != 0;
    let firewall_private = read_dword(Hive::Hklm, FW_STANDARD, "EnableFirewall").unwrap_or(1) != 0;
    let firewall_public = read_dword(Hive::Hklm, FW_PUBLIC, "EnableFirewall").unwrap_or(1) != 0;

    let rt_disabled = read_dword(Hive::Hklm, DEFENDER_RT, "DisableRealtimeMonitoring").unwrap_or(0)
        != 0
        || read_dword(Hive::Hklm, DEFENDER_POLICY_RT, "DisableRealtimeMonitoring").unwrap_or(0)
            != 0;
    let tamper_val = read_dword(Hive::Hklm, DEFENDER_FEATURES, "TamperProtection").unwrap_or(5);
    // 5 = enabled (default on Win11), 0 or 4 = disabled
    let defender_tamper_protection = tamper_val != 0 && tamper_val != 4;
    let defender_permanently_disabled =
        read_dword(Hive::Hklm, DEFENDER_POLICY, "DisableAntiSpyware").unwrap_or(0) == 1
            || read_dword(Hive::Hklm, DEFENDER_POLICY, "DisableAntiVirus").unwrap_or(0) == 1;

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
        defender_realtime: !rt_disabled && !defender_permanently_disabled,
        defender_tamper_protection,
        defender_permanently_disabled,
        permissions,
    }
}

pub fn set_defender_realtime(enabled: bool) -> Result<String> {
    let val = if enabled { "$false" } else { "$true" };
    let out = hidden_cmd("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &format!(
                "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; Set-MpPreference -DisableRealtimeMonitoring {}",
                val
            ),
        ])
        .output()?;
    if out.status.success() {
        let _ = if enabled {
            let _ = delete_value(Hive::Hklm, DEFENDER_POLICY_RT, "DisableRealtimeMonitoring");
            Ok(())
        } else {
            write_dword(Hive::Hklm, DEFENDER_POLICY_RT, "DisableRealtimeMonitoring", 1)
        };
        Ok(if enabled {
            rws_core::t_cur(
                "已重新开启 Windows Defender 实时病毒防护",
                "已重新開啟 Windows Defender 即時病毒防護",
                "Windows Defender real-time protection re-enabled",
            )
            .into()
        } else {
            rws_core::t_cur(
                "已暂停 Windows Defender 实时病毒防护",
                "已暫停 Windows Defender 即時病毒防護",
                "Windows Defender real-time protection paused",
            )
            .into()
        })
    } else {
        let err = decode_cmd_output(&out.stderr);
        if err.to_lowercase().contains("tamper") || err.contains("篡改") || err.contains("0x80070005") {
            Err(anyhow!(
                "{}",
                rws_core::t_cur(
                    "修改实时防护被阻止：请先关闭 Windows 安全中心的「篡改保护」并以管理员身份运行（错误代码：0x80070005）",
                    "修改即時防護遭封鎖：請先關閉 Windows 安全性的「竄改保護」並以系統管理員身分執行（錯誤代碼：0x80070005）",
                    "Blocked: turn off Tamper Protection in Windows Security and run as Administrator (0x80070005)",
                )
            ))
        } else {
            let code = out.status.code().unwrap_or(5) as u32;
            Err(anyhow!(
                "{}",
                rws_core::t_cur_owned(
                    format!("修改 Windows Defender 实时防护失败（错误代码：0x{:08X}），请先关闭「篡改保护」或联系管理员处理", code),
                    format!("修改 Windows Defender 即時防護失敗（錯誤代碼：0x{:08X}），請先關閉「竄改保護」或聯絡管理員處理", code),
                    format!("Failed to update Windows Defender real-time protection (0x{:08X}); disable Tamper Protection first", code),
                )
            ))
        }
    }
}

/// Reversible policy-based permanent disable / re-enable of Windows Defender.
/// Uses sanctioned Windows Group Policy keys & `Set-MpPreference` (never deletes protected system binaries).
pub fn set_defender_permanent_disabled(disable: bool) -> Result<String> {
    if disable {
        write_dword(Hive::Hklm, DEFENDER_POLICY, "DisableAntiSpyware", 1).map_err(|_| {
            anyhow!(
                "{}",
                rws_core::t_cur(
                    "写入安全策略失败（错误代码：0x80070005），请以管理员身份运行或联系管理员处理",
                    "寫入安全性原則失敗（錯誤代碼：0x80070005），請以系統管理員身分執行或聯絡管理員處理",
                    "Failed to write security policy (0x80070005). Please run as Administrator",
                )
            )
        })?;
        let _ = write_dword(Hive::Hklm, DEFENDER_POLICY, "DisableAntiVirus", 1);
        let _ = write_dword(Hive::Hklm, DEFENDER_POLICY_RT, "DisableRealtimeMonitoring", 1);
        let _ = write_dword(Hive::Hklm, DEFENDER_POLICY_RT, "DisableBehaviorMonitoring", 1);
        let _ = write_dword(Hive::Hklm, DEFENDER_POLICY_RT, "DisableOnAccessProtection", 1);
        let _ = write_dword(Hive::Hklm, DEFENDER_POLICY_RT, "DisableScanOnRealtimeEnable", 1);

        let _ = hidden_cmd("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-Command",
                "Set-MpPreference -DisableRealtimeMonitoring $true -DisableBehaviorMonitoring $true -DisableIOAVProtection $true -ErrorAction SilentlyContinue",
            ])
            .output();

        let tamper = read_dword(Hive::Hklm, DEFENDER_FEATURES, "TamperProtection").unwrap_or(5);
        if tamper != 0 && tamper != 4 {
            Ok(rws_core::t_cur(
                "已写入 Windows Defender 永久禁用策略；检测到系统「篡改保护」仍处于开启状态，请点击「打开安全中心」关闭篡改保护并重启后完全生效",
                "已寫入 Windows Defender 永久停用原則；偵測到系統「竄改保護」仍開啟，請點擊「開啟安全性」關閉竄改保護並重新啟動後生效",
                "Defender disable policy written. Tamper Protection is still ON — disable it in Windows Security and restart to take full effect",
            )
            .into())
        } else {
            Ok(rws_core::t_cur(
                "已永久禁用 Windows Defender 策略，重启电脑后完全生效（随时可在此一键重新启用）",
                "已永久停用 Windows Defender 原則，重新啟動電腦後完全生效（隨時可在此一鍵重新啟用）",
                "Windows Defender permanently disabled via policy; restart PC to take full effect (re-enable anytime here)",
            )
            .into())
        }
    } else {
        for name in ["DisableAntiSpyware", "DisableAntiVirus"] {
            let _ = delete_value(Hive::Hklm, DEFENDER_POLICY, name);
        }
        for name in [
            "DisableRealtimeMonitoring",
            "DisableBehaviorMonitoring",
            "DisableOnAccessProtection",
            "DisableScanOnRealtimeEnable",
        ] {
            let _ = delete_value(Hive::Hklm, DEFENDER_POLICY_RT, name);
        }
        let _ = hidden_cmd("sc").args(["config", "WinDefend", "start=", "auto"]).output();
        let _ = hidden_cmd("sc").args(["start", "WinDefend"]).output();
        let _ = hidden_cmd("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-Command",
                "Set-MpPreference -DisableRealtimeMonitoring $false -DisableBehaviorMonitoring $false -DisableIOAVProtection $false -ErrorAction SilentlyContinue",
            ])
            .output();
        Ok(rws_core::t_cur(
            "已重新启用 Windows Defender 防护策略并启动防护服务",
            "已重新啟用 Windows Defender 防護原則並啟動防護服務",
            "Windows Defender policy and protection service re-enabled",
        )
        .into())
    }
}

pub fn open_windows_security_threat_settings() -> Result<()> {
    crate::advanced::run_shell_open("windowsdefender://threatsettings/")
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
    let no_auto = read_dword(Hive::Hklm, WU_POLICY_AU_KEY, "NoAutoUpdate").unwrap_or(0) == 1;
    let wuauserv_disabled = read_dword(
        Hive::Hklm,
        r"SYSTEM\CurrentControlSet\Services\wuauserv",
        "Start",
    )
    .unwrap_or(3)
        == 4;
    WindowsUpdateState {
        paused_until,
        delivery_p2p_enabled: do_mode != 0 && do_mode != 99,
        permanently_disabled: no_auto || wuauserv_disabled,
    }
}

pub fn set_windows_update_permanent_disabled(disable: bool) -> Result<String> {
    if disable {
        write_dword(Hive::Hklm, WU_POLICY_AU_KEY, "NoAutoUpdate", 1).map_err(|_| {
            anyhow!(
                "{}",
                rws_core::t_cur(
                    "写入更新禁用策略失败（错误代码：0x80070005），请以管理员身份运行或联系管理员处理",
                    "寫入更新停用原則失敗（錯誤代碼：0x80070005），請以系統管理員身分執行或聯絡管理員處理",
                    "Failed to write update disable policy (0x80070005). Please run as Administrator",
                )
            )
        })?;
        let _ = write_dword(Hive::Hklm, WU_POLICY_AU_KEY, "AUOptions", 1);
        let _ = write_dword(
            Hive::Hklm,
            WU_POLICY_KEY,
            "DoNotConnectToWindowsUpdateInternetLocations",
            1,
        );
        let _ = hidden_cmd("sc").args(["stop", "wuauserv"]).output();
        let _ = hidden_cmd("sc").args(["config", "wuauserv", "start=", "disabled"]).output();
        let _ = hidden_cmd("sc").args(["stop", "UsoSvc"]).output();
        let _ = hidden_cmd("sc").args(["config", "UsoSvc", "start=", "disabled"]).output();
        Ok(rws_core::t_cur(
            "已永久禁用 Windows 自动更新并停止更新服务（随时可在此一键恢复）",
            "已永久停用 Windows 自動更新並停止更新服務（隨時可在此一鍵還原）",
            "Windows Update permanently disabled and services stopped (restore anytime here)",
        )
        .into())
    } else {
        let _ = delete_value(Hive::Hklm, WU_POLICY_AU_KEY, "NoAutoUpdate");
        let _ = delete_value(Hive::Hklm, WU_POLICY_AU_KEY, "AUOptions");
        let _ = delete_value(
            Hive::Hklm,
            WU_POLICY_KEY,
            "DoNotConnectToWindowsUpdateInternetLocations",
        );
        let _ = hidden_cmd("sc").args(["config", "wuauserv", "start=", "demand"]).output();
        let _ = hidden_cmd("sc").args(["config", "UsoSvc", "start=", "demand"]).output();
        let _ = hidden_cmd("sc").args(["start", "wuauserv"]).output();
        Ok(rws_core::t_cur(
            "已恢复 Windows 自动更新策略与系统更新服务",
            "已還原 Windows 自動更新原則與系統更新服務",
            "Windows Update policy and update services restored",
        )
        .into())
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

pub fn pause_windows_update_until_date(year: i32, month: u32, day: u32) -> Result<String> {
    use chrono::NaiveDate;
    let target = NaiveDate::from_ymd_opt(year, month, day)
        .ok_or_else(|| anyhow!("{}", rws_core::t_cur("所选日期无效", "所選日期無效", "Selected date is invalid")))?;
    let today = chrono::Local::now().date_naive();
    let diff = (target - today).num_days();
    if diff < 1 || diff > 35 {
        return Err(anyhow!(
            "{}",
            rws_core::t_cur(
                "Windows 仅支持暂停更新至未来 1–35 天内的日期",
                "Windows 僅支援暫停更新至未來 1–35 天內的日期",
                "Windows only supports pausing updates for 1–35 days ahead",
            )
        ));
    }
    let start_s = Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let end_s = format!("{:04}-{:02}-{:02}T23:59:59Z", year, month, day);
    write_string(Hive::Hklm, WU_UX_KEY, "PauseUpdatesStartTime", &start_s)?;
    write_string(Hive::Hklm, WU_UX_KEY, "PauseUpdatesExpiryTime", &end_s)?;
    write_string(Hive::Hklm, WU_UX_KEY, "PauseFeatureUpdatesStartTime", &start_s)?;
    write_string(Hive::Hklm, WU_UX_KEY, "PauseFeatureUpdatesEndTime", &end_s)?;
    write_string(Hive::Hklm, WU_UX_KEY, "PauseQualityUpdatesStartTime", &start_s)?;
    write_string(Hive::Hklm, WU_UX_KEY, "PauseQualityUpdatesEndTime", &end_s)?;
    Ok(format!("{:04}-{:02}-{:02}", year, month, day))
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
