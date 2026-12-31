use crate::reg::{
    Hive, decode_cmd_output, hidden_cmd, read_dword, read_string, write_dword,
};
use anyhow::{Result, anyhow};

// ============================================================================
// 45–47. Privacy & Security: Defender Exclusions, Core Isolation (HVCI),
//        UAC Slider, BitLocker Status & Recovery Key, Find My Device
// ============================================================================

#[derive(Debug, Clone)]
pub struct BitLockerVolumeInfo {
    pub drive: String,
    pub protection_on: bool,
    pub percentage: String,
    pub status_text: String,
}

#[derive(Debug, Clone)]
pub struct SecurityExtrasState {
    pub defender_exclusion_paths: Vec<String>,
    pub defender_exclusion_procs: Vec<String>,
    pub hvci_enabled: bool,
    /// 0 = Never notify, 1 = Notify (no dim), 2 = Default (dim), 3 = Always notify
    pub uac_level: u32,
    pub find_my_device: bool,
    pub bitlocker_volumes: Vec<BitLockerVolumeInfo>,
}

const HVCI_KEY: &str =
    r"SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity";
const UAC_KEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System";
const FMD_KEY: &str = r"SOFTWARE\Microsoft\Settings\FindMyDevice";

pub fn query_security_extras_fast() -> SecurityExtrasState {
    let hvci_enabled = read_dword(Hive::Hklm, HVCI_KEY, "Enabled").unwrap_or(0) != 0;
    let enable_lua = read_dword(Hive::Hklm, UAC_KEY, "EnableLUA").unwrap_or(1);
    let consent = read_dword(Hive::Hklm, UAC_KEY, "ConsentPromptBehaviorAdmin").unwrap_or(5);
    let secure_desk = read_dword(Hive::Hklm, UAC_KEY, "PromptOnSecureDesktop").unwrap_or(1);
    let uac_level = if enable_lua == 0 || consent == 0 {
        0
    } else if consent == 2 {
        3
    } else if secure_desk == 0 {
        1
    } else {
        2
    };
    let find_my_device = read_dword(Hive::Hklm, FMD_KEY, "LocationSyncEnabled").unwrap_or(0) != 0;

    SecurityExtrasState {
        defender_exclusion_paths: Vec::new(),
        defender_exclusion_procs: Vec::new(),
        hvci_enabled,
        uac_level,
        find_my_device,
        bitlocker_volumes: Vec::new(),
    }
}

pub fn query_defender_exclusions() -> (Vec<String>, Vec<String>) {
    let out = hidden_cmd("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; $p=Get-MpPreference -ErrorAction SilentlyContinue; if($p){ foreach($x in $p.ExclusionPath){ if($x){ 'PATH|' + $x } }; foreach($x in $p.ExclusionProcess){ if($x){ 'PROC|' + $x } } }",
        ])
        .output();
    let Ok(o) = out else {
        return (Vec::new(), Vec::new());
    };
    let text = decode_cmd_output(&o.stdout);
    let mut paths = Vec::new();
    let mut procs = Vec::new();
    for line in text.lines() {
        if let Some(v) = line.strip_prefix("PATH|") {
            let s = v.trim();
            if !s.is_empty() {
                paths.push(s.to_string());
            }
        } else if let Some(v) = line.strip_prefix("PROC|") {
            let s = v.trim();
            if !s.is_empty() {
                procs.push(s.to_string());
            }
        }
    }
    (paths, procs)
}

pub fn modify_defender_exclusion(is_process: bool, add: bool, value: &str) -> Result<()> {
    let v = value.trim();
    if v.is_empty() {
        return Err(anyhow!(
            "{}",
            rws_core::t_cur("排除项内容不能为空", "排除項目內容不能為空", "Exclusion value cannot be empty")
        ));
    }
    let cmd = if add { "Add-MpPreference" } else { "Remove-MpPreference" };
    let flag = if is_process { "-ExclusionProcess" } else { "-ExclusionPath" };
    let out = hidden_cmd("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &format!(
                "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; {} {} '{}'",
                cmd,
                flag,
                v.replace('\'', "''")
            ),
        ])
        .output()?;
    if out.status.success() {
        Ok(())
    } else {
        Err(anyhow!(
            "{}",
            rws_core::t_cur(
                "修改 Defender 排除项失败（需管理员权限且未受组策略锁定）",
                "修改 Defender 排除項目失敗（需系統管理員權限且未受原則鎖定）",
                "Failed to modify Defender exclusion (Administrator required)",
            )
        ))
    }
}

pub fn set_hvci_enabled(enabled: bool) -> Result<()> {
    write_dword(Hive::Hklm, HVCI_KEY, "Enabled", if enabled { 1 } else { 0 })
}

pub fn set_uac_level(level: u32) -> Result<()> {
    let (consent, secure_desk) = match level.min(3) {
        0 => (0, 0), // Never notify
        1 => (5, 0), // Notify without dimming
        2 => (5, 1), // Default
        _ => (2, 1), // Always notify
    };
    write_dword(Hive::Hklm, UAC_KEY, "ConsentPromptBehaviorAdmin", consent)?;
    write_dword(Hive::Hklm, UAC_KEY, "PromptOnSecureDesktop", secure_desk)?;
    Ok(())
}

pub fn set_find_my_device(enabled: bool) -> Result<()> {
    write_dword(Hive::Hklm, FMD_KEY, "LocationSyncEnabled", if enabled { 1 } else { 0 })
}

pub fn query_bitlocker_volumes() -> Vec<BitLockerVolumeInfo> {
    let out = hidden_cmd("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; Get-BitLockerVolume -ErrorAction SilentlyContinue | ForEach-Object { $_.MountPoint + '|' + $_.ProtectionStatus + '|' + $_.EncryptionPercentage + '|' + $_.VolumeStatus }",
        ])
        .output();
    let Ok(o) = out else {
        return Vec::new();
    };
    let text = decode_cmd_output(&o.stdout);
    let mut list = Vec::new();
    for line in text.lines() {
        let p: Vec<&str> = line.split('|').collect();
        if p.len() >= 4 && !p[0].trim().is_empty() {
            list.push(BitLockerVolumeInfo {
                drive: p[0].trim().to_string(),
                protection_on: p[1].trim().eq_ignore_ascii_case("On") || p[1].trim() == "1",
                percentage: format!("{}%", p[2].trim()),
                status_text: p[3].trim().to_string(),
            });
        }
    }
    list
}

pub fn query_bitlocker_recovery_key(drive: &str) -> Result<String> {
    let out = hidden_cmd("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &format!(
                "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; $v=Get-BitLockerVolume -MountPoint '{}' -ErrorAction Stop; ($v.KeyProtector | Where-Object {{ $_.RecoveryPassword }} | Select-Object -First 1).RecoveryPassword",
                drive.replace('\'', "''")
            ),
        ])
        .output()?;
    let key = decode_cmd_output(&out.stdout).trim().to_string();
    if out.status.success() && !key.is_empty() {
        Ok(key)
    } else {
        Err(anyhow!(
            "{}",
            rws_core::t_cur(
                "未找到该分区的 BitLocker 恢复密钥（或未开启加密 / 需管理员权限）",
                "找不到該磁碟區的 BitLocker 復原金鑰（或未啟用加密 / 需管理員權限）",
                "No BitLocker recovery key found for this drive (encryption off or Administrator required)",
            )
        ))
    }
}

/// Enables BitLocker encryption on `drive` (e.g. `"D:"`) using RecoveryPassword protector (safe on all editions/PCs).
pub fn enable_bitlocker_drive(drive: &str) -> Result<String> {
    let mp = drive.trim().replace('\'', "''");
    let out = hidden_cmd("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &format!(
                "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; $v=Enable-BitLocker -MountPoint '{}' -EncryptionMethod XtsAes128 -UsedSpaceOnly -RecoveryPasswordProtector -SkipHardwareTest -ErrorAction Stop; ($v.KeyProtector | Where-Object {{ $_.RecoveryPassword }} | Select-Object -First 1).RecoveryPassword",
                mp
            ),
        ])
        .output()?;
    let txt = decode_cmd_output(&out.stdout).trim().to_string();
    if out.status.success() {
        Ok(if txt.is_empty() {
            rws_core::t_cur_owned(
                format!("已开始对驱动器 {} 开启 BitLocker 加密", drive),
                format!("已開始對磁碟機 {} 開啟 BitLocker 加密", drive),
                format!("Started enabling BitLocker encryption on {}", drive),
            )
        } else {
            rws_core::t_cur_owned(
                format!("已开启 {} 的 BitLocker 加密！请妥善保存恢复密钥：{}", drive, txt),
                format!("已開啟 {} 的 BitLocker 加密！請妥善保存復原金鑰：{}", drive, txt),
                format!("BitLocker enabled on {}! Save recovery key: {}", drive, txt),
            )
        })
    } else {
        let err = decode_cmd_output(&out.stderr).trim().to_string();
        Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("开启 {} BitLocker 失败：{}", drive, err),
                format!("開啟 {} BitLocker 失敗：{}", drive, err),
                format!("Failed to enable BitLocker on {}: {}", drive, err),
            )
        ))
    }
}

/// Disables BitLocker encryption on `drive` (e.g. `"D:"`) and begins decryption.
pub fn disable_bitlocker_drive(drive: &str) -> Result<String> {
    let mp = drive.trim().replace('\'', "''");
    let out = hidden_cmd("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &format!(
                "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; Disable-BitLocker -MountPoint '{}' -ErrorAction Stop | Out-Null",
                mp
            ),
        ])
        .output()?;
    if out.status.success() {
        Ok(rws_core::t_cur_owned(
            format!("已开始关闭并解密驱动器 {} 的 BitLocker", drive),
            format!("已開始關閉並解密磁碟機 {} 的 BitLocker", drive),
            format!("Started disabling and decrypting BitLocker on {}", drive),
        ))
    } else {
        let err = decode_cmd_output(&out.stderr).trim().to_string();
        Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("关闭 {} BitLocker 失败：{}", drive, err),
                format!("關閉 {} BitLocker 失敗：{}", drive, err),
                format!("Failed to disable BitLocker on {}: {}", drive, err),
            )
        ))
    }
}

// ============================================================================
// 48–50. Windows Update Extras: Installed KB Uninstall, Metered Updates,
//        Other MS Products, Delivery Optimization Bandwidth, Insider Channel
// ============================================================================

#[derive(Debug, Clone)]
pub struct InstalledKbItem {
    pub kb_id: String,
    pub description: String,
    pub installed_on: String,
}

#[derive(Debug, Clone)]
pub struct UpdateExtrasState {
    pub metered_download: bool,
    pub other_ms_products: bool,
    /// MB/s limit (0 = unlimited)
    pub do_bg_limit_mbps: u32,
    pub do_fg_limit_mbps: u32,
    pub insider_branch: String,
    pub installed_kbs: Vec<InstalledKbItem>,
}

const WU_UX_KEY: &str = r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings";
const DO_POLICY_KEY: &str = r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization";
const INSIDER_KEY: &str = r"SOFTWARE\Microsoft\WindowsSelfHost\Applicability";

pub fn query_update_extras_fast() -> UpdateExtrasState {
    let metered_download =
        read_dword(Hive::Hklm, WU_UX_KEY, "AllowAutoWindowsUpdateDownloadOverMeteredNetwork")
            .unwrap_or(0)
            != 0;
    let other_ms_products =
        read_dword(Hive::Hklm, WU_UX_KEY, "AllowMUUpdateService").unwrap_or(0) != 0;
    // Registry stores KB/s -> convert to MB/s (approx / 1024)
    let do_bg_limit_mbps =
        read_dword(Hive::Hklm, DO_POLICY_KEY, "DOMaxBackgroundDownloadBandwidth").unwrap_or(0) / 1024;
    let do_fg_limit_mbps =
        read_dword(Hive::Hklm, DO_POLICY_KEY, "DOMaxForegroundDownloadBandwidth").unwrap_or(0) / 1024;
    let insider_branch = read_string(Hive::Hklm, INSIDER_KEY, "BranchName")
        .filter(|s| !s.is_empty())
        .unwrap_or_default();

    UpdateExtrasState {
        metered_download,
        other_ms_products,
        do_bg_limit_mbps,
        do_fg_limit_mbps,
        insider_branch,
        installed_kbs: Vec::new(),
    }
}

pub fn query_installed_kbs() -> Vec<InstalledKbItem> {
    let out = hidden_cmd("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; Get-HotFix -ErrorAction SilentlyContinue | Sort-Object InstalledOn -Descending | Select-Object -First 25 | ForEach-Object { $_.HotFixID + '|' + $_.Description + '|' + $(if($_.InstalledOn){$_.InstalledOn.ToString('yyyy-MM-dd')}else{''}) }",
        ])
        .output();
    let Ok(o) = out else {
        return Vec::new();
    };
    let text = decode_cmd_output(&o.stdout);
    let mut list = Vec::new();
    for line in text.lines() {
        let p: Vec<&str> = line.split('|').collect();
        if p.len() >= 3 && !p[0].trim().is_empty() {
            list.push(InstalledKbItem {
                kb_id: p[0].trim().to_string(),
                description: p[1].trim().to_string(),
                installed_on: p[2].trim().to_string(),
            });
        }
    }
    list
}

pub fn uninstall_kb_update(kb_id: &str) -> Result<String> {
    let digits: String = kb_id.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return Err(anyhow!(
            "{}",
            rws_core::t_cur("无效的 KB 补丁编号", "無效的 KB 修補程式編號", "Invalid KB update ID")
        ));
    }
    let status = std::process::Command::new("wusa.exe")
        .args(["/uninstall", &format!("/kb:{}", digits)])
        .status()
        .map_err(|e| {
            anyhow!(
                "{}",
                rws_core::t_cur_owned(
                    format!("启动补丁卸载程序失败：{}", e),
                    format!("啟動修補程式解除安裝失敗：{}", e),
                    format!("Failed to launch wusa.exe: {}", e),
                )
            )
        })?;
    if status.success() || status.code() == Some(3010) {
        Ok(rws_core::t_cur_owned(
            format!("已请求卸载补丁 KB{}（如需重启请按提示完成）", digits),
            format!("已請求解除安裝 KB{}（如需重新啟動請依提示完成）", digits),
            format!("Uninstall completed/scheduled for KB{}", digits),
        ))
    } else {
        Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("卸载 KB{} 未完成或被用户取消（返回码 {:?}）", digits, status.code()),
                format!("解除安裝 KB{} 未完成或已取消（代碼 {:?}）", digits, status.code()),
                format!("Uninstall of KB{} canceled or incomplete (code {:?})", digits, status.code()),
            )
        ))
    }
}

pub fn set_metered_update_download(enabled: bool) -> Result<()> {
    write_dword(
        Hive::Hklm,
        WU_UX_KEY,
        "AllowAutoWindowsUpdateDownloadOverMeteredNetwork",
        if enabled { 1 } else { 0 },
    )
}

pub fn set_other_ms_products_update(enabled: bool) -> Result<()> {
    write_dword(Hive::Hklm, WU_UX_KEY, "AllowMUUpdateService", if enabled { 1 } else { 0 })?;
    let script = if enabled {
        "$m=New-Object -ComObject Microsoft.Update.ServiceManager; $m.AddService2('7971f918-a847-4430-9279-4a52d1efe18d',7,'') | Out-Null"
    } else {
        "$m=New-Object -ComObject Microsoft.Update.ServiceManager; $m.RemoveService('7971f918-a847-4430-9279-4a52d1efe18d') | Out-Null"
    };
    let _ = hidden_cmd("powershell")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", script])
        .output();
    Ok(())
}

pub fn set_delivery_opt_bandwidth(bg_mbps: u32, fg_mbps: u32) -> Result<()> {
    write_dword(
        Hive::Hklm,
        DO_POLICY_KEY,
        "DOMaxBackgroundDownloadBandwidth",
        bg_mbps.saturating_mul(1024),
    )?;
    write_dword(
        Hive::Hklm,
        DO_POLICY_KEY,
        "DOMaxForegroundDownloadBandwidth",
        fg_mbps.saturating_mul(1024),
    )?;
    Ok(())
}
