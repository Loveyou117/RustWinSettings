use crate::reg::{Hive, read_dword, read_string, write_dword};
use anyhow::{Result, anyhow};
use std::process::Command;
use windows::Win32::NetworkManagement::NetManagement::{
    FILTER_NORMAL_ACCOUNT, MAX_PREFERRED_LENGTH, NetApiBufferFree, NetUserEnum,
    UF_ACCOUNTDISABLE, USER_INFO_1, USER_PRIV_ADMIN, USER_PRIV_GUEST,
};
use windows::core::PCWSTR;

const TIMEZONE_KEY: &str = r"SYSTEM\CurrentControlSet\Control\TimeZoneInformation";
const SPELL_KEY: &str = r"Software\Microsoft\TabletTip\1.7";
const INPUT_KEY: &str = r"Software\Microsoft\Input\Settings";
const INTL_KEY: &str = r"Control Panel\International";

#[derive(Debug, Clone)]
pub struct LocalUserInfo {
    pub name: String,
    pub role: &'static str,
    pub enabled: bool,
}

#[derive(Debug, Clone)]
pub struct TimeLanguageState {
    pub timezone_key: String,
    pub timezone_display: String,
    pub locale_name: String,
    pub short_time_format: String,
    pub auto_spellcheck: bool,
    pub text_suggestions: bool,
}

pub fn query_local_users() -> Vec<LocalUserInfo> {
    let mut users = Vec::new();
    unsafe {
        let mut buf: *mut u8 = std::ptr::null_mut();
        let mut entries_read = 0u32;
        let mut total_entries = 0u32;
        let status = NetUserEnum(
            PCWSTR::null(),
            1,
            FILTER_NORMAL_ACCOUNT,
            &mut buf,
            MAX_PREFERRED_LENGTH,
            &mut entries_read,
            &mut total_entries,
            None,
        );
        if status == 0 && !buf.is_null() {
            let slice =
                std::slice::from_raw_parts(buf as *const USER_INFO_1, entries_read as usize);
            for u in slice {
                let name = u.usri1_name.to_string().unwrap_or_default();
                let role = if u.usri1_priv == USER_PRIV_ADMIN {
                    "管理员"
                } else if u.usri1_priv == USER_PRIV_GUEST {
                    "来宾"
                } else {
                    "标准用户"
                };
                let enabled = (u.usri1_flags & UF_ACCOUNTDISABLE).0 == 0;
                if !name.is_empty() {
                    users.push(LocalUserInfo {
                        name,
                        role,
                        enabled,
                    });
                }
            }
            let _ = NetApiBufferFree(Some(buf as *const _));
        }
    }
    users
}

pub fn query_time_language() -> TimeLanguageState {
    let timezone_key = read_string(Hive::Hklm, TIMEZONE_KEY, "TimeZoneKeyName")
        .unwrap_or_else(|| "China Standard Time".into());
    let timezone_display = read_string(Hive::Hklm, TIMEZONE_KEY, "StandardName")
        .unwrap_or_else(|| timezone_key.clone());
    let locale_name = read_string(Hive::Hkcu, INTL_KEY, "LocaleName")
        .unwrap_or_else(|| "zh-CN".into());
    let short_time_format = read_string(Hive::Hkcu, INTL_KEY, "sShortTime")
        .unwrap_or_else(|| "HH:mm".into());
    let auto_spellcheck =
        read_dword(Hive::Hkcu, SPELL_KEY, "EnableSpellchecking").unwrap_or(1) != 0;
    let text_suggestions =
        read_dword(Hive::Hkcu, INPUT_KEY, "EnableHwkbTextPrediction").unwrap_or(0) != 0;

    TimeLanguageState {
        timezone_key,
        timezone_display,
        locale_name,
        short_time_format,
        auto_spellcheck,
        text_suggestions,
    }
}

pub fn set_timezone(tz_key: &str) -> Result<()> {
    let out = Command::new("tzutil").args(["/s", tz_key]).output()?;
    if out.status.success() {
        Ok(())
    } else {
        Err(anyhow!(
            "切换时区失败: {}",
            String::from_utf8_lossy(&out.stderr)
        ))
    }
}

pub fn set_typing_spellcheck(enabled: bool) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        SPELL_KEY,
        "EnableSpellchecking",
        if enabled { 1 } else { 0 },
    )
}

pub fn set_typing_suggestions(enabled: bool) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        INPUT_KEY,
        "EnableHwkbTextPrediction",
        if enabled { 1 } else { 0 },
    )
}
