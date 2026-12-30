use crate::reg::{
    Hive, delete_tree, delete_value, read_dword, read_string, to_wide, write_string,
};
use anyhow::{Context, Result, anyhow};
use std::path::PathBuf;
use std::process::Command;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_SETDESKWALLPAPER, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SystemParametersInfoW,
};

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const HOTKEY_RUN_NAME: &str = "RustWinSettingsHotkey";
const MS_SETTINGS_CLASS: &str = r"Software\Classes\ms-settings";
const MS_SETTINGS_CMD: &str = r"Software\Classes\ms-settings\shell\open\command";
const DWM_KEY: &str = r"Software\Microsoft\Windows\DWM";
const DESKTOP_KEY: &str = r"Control Panel\Desktop";

#[derive(Debug, Clone)]
pub struct IntegrationState {
    pub hotkey_daemon_running: bool,
    pub hotkey_autostart: bool,
    pub ms_settings_intercepted: bool,
    pub daemon_exe_exists: bool,
    pub current_wallpaper: String,
    pub windows_accent_rgb: Option<(u8, u8, u8)>,
}

pub fn daemon_exe_path() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    Some(exe.parent()?.join("rws-hotkey.exe"))
}

pub fn is_hotkey_daemon_running() -> bool {
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return false;
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut found = false;
        if Process32FirstW(snap, &mut entry).is_ok() {
            loop {
                let end = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let name = String::from_utf16_lossy(&entry.szExeFile[..end]).to_lowercase();
                if name == "rws-hotkey.exe" {
                    found = true;
                    break;
                }
                if Process32NextW(snap, &mut entry).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
        found
    }
}

pub fn start_hotkey_daemon() -> Result<()> {
    if is_hotkey_daemon_running() {
        return Ok(());
    }
    let path = daemon_exe_path().ok_or_else(|| anyhow!("无法定位 rws-hotkey.exe 路径"))?;
    if !path.exists() {
        return Err(anyhow!(
            "未找到 {}，请先运行 build.ps1 编译完整工作区",
            path.display()
        ));
    }
    Command::new(&path)
        .spawn()
        .with_context(|| format!("启动 {} 失败", path.display()))?;
    Ok(())
}

pub fn stop_hotkey_daemon() -> Result<()> {
    let _ = Command::new("taskkill")
        .args(["/F", "/IM", "rws-hotkey.exe"])
        .output();
    Ok(())
}

pub fn set_hotkey_autostart(enabled: bool) -> Result<()> {
    if enabled {
        let path = daemon_exe_path().ok_or_else(|| anyhow!("无法定位 rws-hotkey.exe"))?;
        write_string(
            Hive::Hkcu,
            RUN_KEY,
            HOTKEY_RUN_NAME,
            &format!("\"{}\"", path.display()),
        )
    } else {
        delete_value(Hive::Hkcu, RUN_KEY, HOTKEY_RUN_NAME)
    }
}

pub fn set_ms_settings_intercepted(enabled: bool) -> Result<()> {
    if enabled {
        let exe = std::env::current_exe().context("获取当前可执行文件路径失败")?;
        write_string(Hive::Hkcu, MS_SETTINGS_CLASS, "", "URL:Settings Protocol")?;
        write_string(Hive::Hkcu, MS_SETTINGS_CLASS, "URL Protocol", "")?;
        write_string(
            Hive::Hkcu,
            MS_SETTINGS_CMD,
            "",
            &format!("\"{}\" \"%1\"", exe.display()),
        )?;
        Ok(())
    } else {
        delete_tree(Hive::Hkcu, MS_SETTINGS_CLASS)
    }
}

pub fn restore_all_native_settings() -> Result<()> {
    let _ = stop_hotkey_daemon();
    let _ = set_hotkey_autostart(false);
    let _ = set_ms_settings_intercepted(false);
    Ok(())
}

/// Launches Microsoft's stock Settings app bypassing any `ms-settings:` HKCU override.
pub fn open_true_native_settings() -> Result<()> {
    Command::new("explorer.exe")
        .arg("shell:AppsFolder\\windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel")
        .spawn()
        .map_err(|e| anyhow!("打开 Windows 原版设置失败: {}", e))?;
    Ok(())
}

pub fn read_windows_accent_rgb() -> Option<(u8, u8, u8)> {
    // DWM AccentColor is stored as 0xAABBGGRR
    let abgr = read_dword(Hive::Hkcu, DWM_KEY, "AccentColor")?;
    let r = (abgr & 0xFF) as u8;
    let g = ((abgr >> 8) & 0xFF) as u8;
    let b = ((abgr >> 16) & 0xFF) as u8;
    Some((r, g, b))
}

pub fn read_current_wallpaper() -> String {
    read_string(Hive::Hkcu, DESKTOP_KEY, "WallPaper").unwrap_or_default()
}

pub fn set_wallpaper(path: &str) -> Result<()> {
    let wide = to_wide(path);
    unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            Some(wide.as_ptr() as *mut _),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
        .map_err(|e| anyhow!("应用壁纸失败: {}", e))
    }
}

pub fn query_integration_state() -> IntegrationState {
    let hotkey_autostart = read_string(Hive::Hkcu, RUN_KEY, HOTKEY_RUN_NAME).is_some();
    let ms_settings_intercepted = read_string(Hive::Hkcu, MS_SETTINGS_CMD, "")
        .map(|s| s.to_lowercase().contains("rustwinsettings"))
        .unwrap_or(false);
    let daemon_exe_exists = daemon_exe_path().map(|p| p.exists()).unwrap_or(false);

    IntegrationState {
        hotkey_daemon_running: is_hotkey_daemon_running(),
        hotkey_autostart,
        ms_settings_intercepted,
        daemon_exe_exists,
        current_wallpaper: read_current_wallpaper(),
        windows_accent_rgb: read_windows_accent_rgb(),
    }
}
