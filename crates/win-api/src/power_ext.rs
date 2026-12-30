use crate::reg::{Hive, read_dword, read_string, write_dword};
use anyhow::{Result, anyhow};
use std::process::Command;
use windows::Win32::System::Power::{
    PowerGetActiveScheme, PowerReadACValueIndex, PowerReadDCValueIndex, PowerSetActiveScheme,
    PowerWriteACValueIndex, PowerWriteDCValueIndex,
};
use windows::core::GUID;

const SUB_VIDEO: GUID = GUID::from_u128(0x7516b95f_f776_4464_8c53_06167f40cc99);
const VIDEO_IDLE: GUID = GUID::from_u128(0x3c0bc021_c8a8_4e07_a973_6b14cbcb2b7e);
const SUB_SLEEP: GUID = GUID::from_u128(0x238c9fa8_0aad_41ed_83f4_97be242c8f20);
const STANDBY_IDLE: GUID = GUID::from_u128(0x29f6c1db_86da_48c5_9fdb_f2b67b1f44da);

const FAST_STARTUP_KEY: &str =
    r"SYSTEM\CurrentControlSet\Control\Session Manager\Power";
const HIBERNATE_KEY: &str = r"SYSTEM\CurrentControlSet\Control\Power";

#[derive(Debug, Clone)]
pub struct PowerTimeouts {
    pub ac_display_mins: u32,
    pub dc_display_mins: u32,
    pub ac_sleep_mins: u32,
    pub dc_sleep_mins: u32,
    pub fast_startup: bool,
    pub hibernate_enabled: bool,
}

#[derive(Debug, Clone)]
pub struct ActivationSummary {
    pub edition: String,
    pub channel: String,
    pub partial_key: String,
}

fn active_scheme_guid() -> Option<GUID> {
    unsafe {
        let mut ptr: *mut GUID = std::ptr::null_mut();
        if PowerGetActiveScheme(None, &mut ptr).is_ok() && !ptr.is_null() {
            let g = *ptr;
            windows::Win32::Foundation::LocalFree(Some(
                windows::Win32::Foundation::HLOCAL(ptr as *mut _),
            ));
            Some(g)
        } else {
            None
        }
    }
}

pub fn query_power_timeouts() -> PowerTimeouts {
    let mut ac_disp = 0u32;
    let mut dc_disp = 0u32;
    let mut ac_slp = 0u32;
    let mut dc_slp = 0u32;

    if let Some(scheme) = active_scheme_guid() {
        unsafe {
            let _ = PowerReadACValueIndex(None, Some(&scheme), Some(&SUB_VIDEO), Some(&VIDEO_IDLE), &mut ac_disp);
            let _ = PowerReadDCValueIndex(None, Some(&scheme), Some(&SUB_VIDEO), Some(&VIDEO_IDLE), &mut dc_disp);
            let _ = PowerReadACValueIndex(None, Some(&scheme), Some(&SUB_SLEEP), Some(&STANDBY_IDLE), &mut ac_slp);
            let _ = PowerReadDCValueIndex(None, Some(&scheme), Some(&SUB_SLEEP), Some(&STANDBY_IDLE), &mut dc_slp);
        }
    }

    let fast_startup = read_dword(Hive::Hklm, FAST_STARTUP_KEY, "HiberbootEnabled").unwrap_or(1) != 0;
    let hibernate_enabled = read_dword(Hive::Hklm, HIBERNATE_KEY, "HibernateEnabled").unwrap_or(1) != 0;

    PowerTimeouts {
        ac_display_mins: ac_disp / 60,
        dc_display_mins: dc_disp / 60,
        ac_sleep_mins: ac_slp / 60,
        dc_sleep_mins: dc_slp / 60,
        fast_startup,
        hibernate_enabled,
    }
}

pub fn set_display_timeout_mins(ac_mins: u32, dc_mins: u32) -> Result<()> {
    let scheme = active_scheme_guid().ok_or_else(|| anyhow!("无法读取当前激活电源计划"))?;
    unsafe {
        let _ = PowerWriteACValueIndex(None, &scheme, Some(&SUB_VIDEO), Some(&VIDEO_IDLE), ac_mins * 60);
        let _ = PowerWriteDCValueIndex(None, &scheme, Some(&SUB_VIDEO), Some(&VIDEO_IDLE), dc_mins * 60);
        let _ = PowerSetActiveScheme(None, Some(&scheme));
    }
    Ok(())
}

pub fn set_sleep_timeout_mins(ac_mins: u32, dc_mins: u32) -> Result<()> {
    let scheme = active_scheme_guid().ok_or_else(|| anyhow!("无法读取当前激活电源计划"))?;
    unsafe {
        let _ = PowerWriteACValueIndex(None, &scheme, Some(&SUB_SLEEP), Some(&STANDBY_IDLE), ac_mins * 60);
        let _ = PowerWriteDCValueIndex(None, &scheme, Some(&SUB_SLEEP), Some(&STANDBY_IDLE), dc_mins * 60);
        let _ = PowerSetActiveScheme(None, Some(&scheme));
    }
    Ok(())
}

pub fn set_fast_startup(enabled: bool) -> Result<()> {
    write_dword(
        Hive::Hklm,
        FAST_STARTUP_KEY,
        "HiberbootEnabled",
        if enabled { 1 } else { 0 },
    )
}

pub fn set_hibernate_enabled(enabled: bool) -> Result<()> {
    let out = Command::new("powercfg")
        .args(["/hibernate", if enabled { "on" } else { "off" }])
        .output()?;
    if out.status.success() {
        Ok(())
    } else {
        Err(anyhow!("设置休眠模式失败（需管理员权限）"))
    }
}

pub fn query_activation_summary() -> ActivationSummary {
    let edition = read_string(
        Hive::Hklm,
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "EditionID",
    )
    .unwrap_or_else(|| "Professional".into());
    let channel = read_string(
        Hive::Hklm,
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\SoftwareProtectionPlatform",
        "BackupProductKeyDefault",
    )
    .map(|k| {
        if k.len() >= 5 {
            format!("数字许可证 / 尾号 {}", &k[k.len() - 5..])
        } else {
            "数字许可证".into()
        }
    })
    .unwrap_or_else(|| "已由 Windows 许可服务管理".into());
    let partial_key = read_string(
        Hive::Hklm,
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\SoftwareProtectionPlatform",
        "ActionState",
    )
    .unwrap_or_else(|| "正常激活".into());

    ActivationSummary {
        edition,
        channel,
        partial_key,
    }
}

pub fn reboot_to_advanced_recovery() -> Result<()> {
    let out = Command::new("shutdown")
        .args(["/r", "/o", "/t", "5"])
        .output()?;
    if out.status.success() {
        Ok(())
    } else {
        Err(anyhow!("触发高级启动恢复失败"))
    }
}
