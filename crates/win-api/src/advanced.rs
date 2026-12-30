use crate::reg::{Hive, decode_cmd_output, hidden_cmd, read_dword, read_string, to_wide, write_dword};
use anyhow::{Result, anyhow};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::PCWSTR;

const GAME_BAR_KEY: &str = r"Software\Microsoft\GameBar";
const GRAPHICS_DRIVERS_KEY: &str = r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers";
const CLIPBOARD_KEY: &str = r"Software\Microsoft\Clipboard";
const AD_INFO_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo";
const PRIVACY_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Privacy";
const DEV_MODE_KEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\AppModelUnlock";
const WU_UX_KEY: &str = r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings";
const TIMEZONE_KEY: &str = r"SYSTEM\CurrentControlSet\Control\TimeZoneInformation";

#[derive(Debug, Clone)]
pub struct AdvancedState {
    pub game_mode: bool,
    pub hags_enabled: bool,
    pub clipboard_history: bool,
    pub advertising_id_off: bool,
    pub tailored_exp_off: bool,
    pub developer_mode: bool,
    pub timezone_name: String,
    pub wu_paused_until: Option<String>,
}

pub fn query_advanced_state() -> AdvancedState {
    let game_mode = read_dword(Hive::Hkcu, GAME_BAR_KEY, "AutoGameModeEnabled").unwrap_or(1) != 0;
    let hags = read_dword(Hive::Hklm, GRAPHICS_DRIVERS_KEY, "HwSchMode").unwrap_or(1);
    let clipboard = read_dword(Hive::Hkcu, CLIPBOARD_KEY, "EnableClipboardHistory").unwrap_or(0);
    let ad_id = read_dword(Hive::Hkcu, AD_INFO_KEY, "Enabled").unwrap_or(1);
    let tailored = read_dword(Hive::Hkcu, PRIVACY_KEY, "TailoredExperiencesWithDiagnosticDataEnabled")
        .unwrap_or(1);
    let dev_mode =
        read_dword(Hive::Hklm, DEV_MODE_KEY, "AllowDevelopmentWithoutDevLicense").unwrap_or(0);
    let timezone_name = read_string(Hive::Hklm, TIMEZONE_KEY, "TimeZoneKeyName")
        .unwrap_or_else(|| "China Standard Time".into());
    let wu_paused_until = read_string(Hive::Hklm, WU_UX_KEY, "PauseUpdatesExpiryTime")
        .filter(|s| !s.trim().is_empty());

    AdvancedState {
        game_mode,
        hags_enabled: hags == 2,
        clipboard_history: clipboard != 0,
        advertising_id_off: ad_id == 0,
        tailored_exp_off: tailored == 0,
        developer_mode: dev_mode != 0,
        timezone_name,
        wu_paused_until,
    }
}

pub fn set_game_mode(enabled: bool) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        GAME_BAR_KEY,
        "AutoGameModeEnabled",
        if enabled { 1 } else { 0 },
    )
}

pub fn set_hags(enabled: bool) -> Result<()> {
    write_dword(
        Hive::Hklm,
        GRAPHICS_DRIVERS_KEY,
        "HwSchMode",
        if enabled { 2 } else { 1 },
    )
}

pub fn set_clipboard_history(enabled: bool) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        CLIPBOARD_KEY,
        "EnableClipboardHistory",
        if enabled { 1 } else { 0 },
    )
}

pub fn set_advertising_id_off(off: bool) -> Result<()> {
    write_dword(Hive::Hkcu, AD_INFO_KEY, "Enabled", if off { 0 } else { 1 })
}

pub fn set_tailored_exp_off(off: bool) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        PRIVACY_KEY,
        "TailoredExperiencesWithDiagnosticDataEnabled",
        if off { 0 } else { 1 },
    )
}

pub fn set_developer_mode(enabled: bool) -> Result<()> {
    write_dword(
        Hive::Hklm,
        DEV_MODE_KEY,
        "AllowDevelopmentWithoutDevLicense",
        if enabled { 1 } else { 0 },
    )
}

pub fn sync_ntp_time() -> Result<String> {
    let out = hidden_cmd("w32tm").args(["/resync", "/force"]).output()?;
    if out.status.success() {
        Ok(rws_core::t_cur("系统时间同步成功", "系統時間同步成功", "System time synced successfully").into())
    } else {
        let d = decode_cmd_output(&out.stderr);
        Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("同步失败（请确认 Windows Time 服务已启动）：{}", d.trim()),
                format!("同步失敗（請確認 Windows Time 服務已啟動）：{}", d.trim()),
                format!("Time sync failed (ensure Windows Time service is running): {}", d.trim()),
            )
        ))
    }
}

pub fn run_shell_open(target: &str) -> Result<()> {
    let op = to_wide("open");
    let file = to_wide(target);
    let ret = unsafe {
        ShellExecuteW(
            None,
            PCWSTR(op.as_ptr()),
            PCWSTR(file.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    if (ret.0 as isize) > 32 {
        Ok(())
    } else {
        Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("打开 {} 失败", target),
                format!("開啟 {} 失敗", target),
                format!("Failed to open {}", target),
            )
        ))
    }
}

pub fn launch_ms_settings(uri: &str) -> Result<()> {
    run_shell_open(uri)
}

pub fn open_native_settings() -> Result<()> {
    run_shell_open("ms-settings:")
}

pub fn open_folder(path: &str) -> Result<()> {
    run_shell_open(path)
}
