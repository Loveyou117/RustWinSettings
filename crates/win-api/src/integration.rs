use crate::reg::{
    Hive, delete_tree, delete_value, hidden_cmd, read_dword, read_string, to_wide, write_string,
};
use anyhow::{Context, Result, anyhow};
use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM};
use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowTextW, IsIconic, IsWindowVisible, SPI_SETDESKWALLPAPER, SPIF_SENDCHANGE,
    SPIF_UPDATEINIFILE, SW_RESTORE, SW_SHOWNORMAL, SetForegroundWindow, ShowWindow,
    SystemParametersInfoW,
};
use windows::core::{BOOL, PCWSTR};

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const HOTKEY_RUN_NAME: &str = "RustWinSettingsHotkey";
const APP_RUN_NAME: &str = "RustWinSettings";
const MS_SETTINGS_CLASS: &str = r"Software\Classes\ms-settings";
const MS_SETTINGS_CMD: &str = r"Software\Classes\ms-settings\shell\open\command";
const DESKTOP_DISPLAY_ROOT: &str = r"Software\Classes\DesktopBackground\Shell\Display";
const DESKTOP_DISPLAY_CMD: &str = r"Software\Classes\DesktopBackground\Shell\Display\command";
const DESKTOP_PERS_ROOT: &str = r"Software\Classes\DesktopBackground\Shell\Personalize";
const DESKTOP_PERS_CMD: &str = r"Software\Classes\DesktopBackground\Shell\Personalize\command";
const DWM_KEY: &str = r"Software\Microsoft\Windows\DWM";
const DESKTOP_KEY: &str = r"Control Panel\Desktop";

#[derive(Debug, Clone)]
pub struct IntegrationState {
    pub is_elevated: bool,
    pub hotkey_daemon_running: bool,
    pub hotkey_autostart: bool,
    pub app_autostart: bool,
    pub ms_settings_intercepted: bool,
    pub desktop_context_intercepted: bool,
    pub daemon_exe_exists: bool,
    pub current_wallpaper: String,
    pub windows_accent_rgb: Option<(u8, u8, u8)>,
}

pub fn daemon_exe_path() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    Some(exe.parent()?.join("rws-hotkey.exe"))
}

fn find_hotkey_daemon_pid() -> Option<u32> {
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return None;
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut found = None;
        if Process32FirstW(snap, &mut entry).is_ok() {
            loop {
                let end = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let name = String::from_utf16_lossy(&entry.szExeFile[..end]).to_lowercase();
                if name == "rws-hotkey.exe" {
                    found = Some(entry.th32ProcessID);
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

pub fn is_hotkey_daemon_running() -> bool {
    find_hotkey_daemon_pid().is_some()
}

pub fn is_hotkey_daemon_elevated() -> bool {
    let Some(pid) = find_hotkey_daemon_pid() else {
        return false;
    };
    unsafe {
        let Ok(proc_h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return false;
        };
        let mut token = HANDLE::default();
        let mut elevated = false;
        if OpenProcessToken(proc_h, TOKEN_QUERY, &mut token).is_ok() {
            let mut elev = TOKEN_ELEVATION::default();
            let mut ret_len = 0u32;
            if GetTokenInformation(
                token,
                TokenElevation,
                Some(&mut elev as *mut _ as *mut _),
                std::mem::size_of::<TOKEN_ELEVATION>() as u32,
                &mut ret_len,
            )
            .is_ok()
            {
                elevated = elev.TokenIsElevated != 0;
            }
            let _ = CloseHandle(token);
        }
        let _ = CloseHandle(proc_h);
        elevated
    }
}

/// Auto-heals the Win+I hotkey daemon on app startup:
/// 1. If `intercept_win_i` is enabled and `rws-hotkey.exe` isn't running, starts it.
/// 2. If `RustWinSettings.exe` is elevated and `rws-hotkey.exe` is running non-elevated,
///    restarts it elevated so Windows UIPI never blocks Win+I on elevated windows (e.g. Argus/TaskMgr)!
/// 3. If `autostart_hotkey` is enabled and we're elevated, upgrades legacy HKCU\Run to the elevated
///    Scheduled Task (`RunLevel=HIGHEST`).
pub fn ensure_hotkey_daemon_healthy(intercept_win_i: bool, autostart_hotkey: bool) {
    let we_are_admin = crate::reg::is_current_process_elevated();
    if autostart_hotkey && we_are_admin && !has_elevated_hotkey_task() {
        let _ = set_hotkey_autostart(true);
    }
    if intercept_win_i {
        if !is_hotkey_daemon_running() {
            let _ = start_hotkey_daemon();
        } else if we_are_admin && !is_hotkey_daemon_elevated() {
            let _ = stop_hotkey_daemon();
            std::thread::sleep(Duration::from_millis(120));
            let _ = start_hotkey_daemon();
        }
    }
}

pub fn start_hotkey_daemon() -> Result<()> {
    use std::os::windows::process::CommandExt;
    use std::process::Stdio;
    if is_hotkey_daemon_running() {
        return Ok(());
    }
    let path = daemon_exe_path().ok_or_else(|| {
        anyhow!(
            "{}",
            rws_core::t_cur("无法定位快捷键守护进程路径", "無法定位快速鍵背景程式路徑", "Failed to locate hotkey daemon path")
        )
    })?;
    if !path.exists() {
        return Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("未找到快捷键守护程序：{}", path.display()),
                format!("找不到快速鍵背景程式：{}", path.display()),
                format!("Hotkey daemon executable not found: {}", path.display()),
            )
        ));
    }
    // DETACHED_PROCESS (0x00000008) | CREATE_NEW_PROCESS_GROUP (0x00000200) | CREATE_NO_WINDOW (0x08000000)
    // + null stdio so parent installers (Inno Setup / silent scripts) never block waiting on inherited handles.
    const DETACHED_FLAGS: u32 = 0x0800_0208;
    Command::new(&path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(DETACHED_FLAGS)
        .spawn()
        .with_context(|| {
            rws_core::t_cur_owned(
                format!("启动 {} 失败", path.display()),
                format!("啟動 {} 失敗", path.display()),
                format!("Failed to start {}", path.display()),
            )
        })?;
    Ok(())
}

pub fn stop_hotkey_daemon() -> Result<()> {
    let _ = hidden_cmd("taskkill")
        .args(["/F", "/IM", "rws-hotkey.exe"])
        .output();
    Ok(())
}

const HOTKEY_TASK_NAME: &str = "RustWinSettingsHotkey";

fn has_elevated_hotkey_task() -> bool {
    hidden_cmd("schtasks")
        .args(["/Query", "/TN", HOTKEY_TASK_NAME])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn set_hotkey_autostart(enabled: bool) -> Result<()> {
    if enabled {
        let path = daemon_exe_path().ok_or_else(|| {
            anyhow!(
                "{}",
                rws_core::t_cur("无法定位快捷键守护进程", "無法定位快速鍵背景程式", "Failed to locate hotkey daemon")
            )
        })?;
        // Prefer an elevated logon Scheduled Task (RunLevel=Highest) when running as Admin
        // so `rws-hotkey.exe` starts silently elevated and Win+I launches RustWinSettings without UAC spam.
        if crate::reg::is_current_process_elevated() {
            let tr_cmd = format!("\"{}\"", path.display());
            let out = hidden_cmd("schtasks")
                .args([
                    "/Create",
                    "/TN",
                    HOTKEY_TASK_NAME,
                    "/SC",
                    "ONLOGON",
                    "/RL",
                    "HIGHEST",
                    "/TR",
                    &tr_cmd,
                    "/F",
                ])
                .output();
            if let Ok(o) = out {
                if o.status.success() {
                    let _ = delete_value(Hive::Hkcu, RUN_KEY, HOTKEY_RUN_NAME);
                    return Ok(());
                }
            }
        }
        write_string(
            Hive::Hkcu,
            RUN_KEY,
            HOTKEY_RUN_NAME,
            &format!("\"{}\"", path.display()),
        )
    } else {
        let _ = hidden_cmd("schtasks")
            .args(["/Delete", "/TN", HOTKEY_TASK_NAME, "/F"])
            .output();
        delete_value(Hive::Hkcu, RUN_KEY, HOTKEY_RUN_NAME)
    }
}

pub fn set_app_autostart(enabled: bool) -> Result<()> {
    if enabled {
        let exe = std::env::current_exe().with_context(|| {
            rws_core::t_cur("获取程序路径失败", "取得程式路徑失敗", "Failed to locate executable path")
        })?;
        write_string(
            Hive::Hkcu,
            RUN_KEY,
            APP_RUN_NAME,
            &format!("\"{}\"", exe.display()),
        )
    } else {
        delete_value(Hive::Hkcu, RUN_KEY, APP_RUN_NAME)
    }
}

/// Intercepts `ms-settings:` URI protocol in HKCU, explicitly clearing `DelegateExecute`
/// so Windows does not inherit HKLM's `{4ed3a719-cea8-4bd9-910d-e252f997afc2}` COM handler.
pub fn set_ms_settings_intercepted(enabled: bool) -> Result<()> {
    if enabled {
        let exe = std::env::current_exe().with_context(|| {
            rws_core::t_cur("获取当前可执行文件路径失败", "取得目前執行檔路徑失敗", "Failed to locate executable path")
        })?;
        write_string(Hive::Hkcu, MS_SETTINGS_CLASS, "", "URL:Settings Protocol")?;
        write_string(Hive::Hkcu, MS_SETTINGS_CLASS, "URL Protocol", "")?;
        write_string(
            Hive::Hkcu,
            MS_SETTINGS_CMD,
            "",
            &format!("\"{}\" \"%1\"", exe.display()),
        )?;
        // Critical: override inherited HKLM DelegateExecute so Explorer invokes our command!
        write_string(Hive::Hkcu, MS_SETTINGS_CMD, "DelegateExecute", "")?;
        Ok(())
    } else {
        delete_tree(Hive::Hkcu, MS_SETTINGS_CLASS)
    }
}

/// Intercepts Desktop right-click menu entries "显示设置" (`Display`) and "个性化" (`Personalize`)
/// strictly via user-level HKCU overrides (`DelegateExecute = ""`), 100% cleanly reversible.
pub fn set_desktop_context_intercepted(enabled: bool) -> Result<()> {
    if enabled {
        let exe = std::env::current_exe().with_context(|| {
            rws_core::t_cur("获取当前可执行文件路径失败", "取得目前執行檔路徑失敗", "Failed to locate executable path")
        })?;
        write_string(
            Hive::Hkcu,
            DESKTOP_DISPLAY_CMD,
            "",
            &format!("\"{}\" \"ms-settings:display\"", exe.display()),
        )?;
        write_string(Hive::Hkcu, DESKTOP_DISPLAY_CMD, "DelegateExecute", "")?;

        write_string(
            Hive::Hkcu,
            DESKTOP_PERS_CMD,
            "",
            &format!("\"{}\" \"ms-settings:personalization\"", exe.display()),
        )?;
        write_string(Hive::Hkcu, DESKTOP_PERS_CMD, "DelegateExecute", "")?;
        Ok(())
    } else {
        let _ = delete_tree(Hive::Hkcu, DESKTOP_DISPLAY_ROOT);
        let _ = delete_tree(Hive::Hkcu, DESKTOP_PERS_ROOT);
        Ok(())
    }
}

pub fn set_full_system_takeover(enabled: bool) -> Result<()> {
    if enabled {
        set_hotkey_autostart(true)?;
        let _ = start_hotkey_daemon();
        set_ms_settings_intercepted(true)?;
        set_desktop_context_intercepted(true)?;
    } else {
        let _ = set_desktop_context_intercepted(false);
        let _ = set_ms_settings_intercepted(false);
    }
    Ok(())
}

pub fn restore_all_native_settings() -> Result<()> {
    let _ = stop_hotkey_daemon();
    let _ = set_hotkey_autostart(false);
    let _ = set_app_autostart(false);
    let _ = set_ms_settings_intercepted(false);
    let _ = set_desktop_context_intercepted(false);
    Ok(())
}

/// Launches Microsoft's stock Settings app bypassing any `ms-settings:` HKCU override.
pub fn open_true_native_settings() -> Result<()> {
    Command::new("explorer.exe")
        .arg("shell:AppsFolder\\windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel")
        .spawn()
        .map_err(|e| {
            anyhow!(
                "{}",
                rws_core::t_cur_owned(
                    format!("打开 Windows 原版设置失败：{}", e),
                    format!("開啟 Windows 原版設定失敗：{}", e),
                    format!("Failed to open stock Windows Settings: {}", e),
                )
            )
        })?;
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
    use windows::Win32::System::Com::{
        CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    };
    use windows::Win32::UI::Shell::{DesktopWallpaper, IDesktopWallpaper};

    let wide = to_wide(path);
    // Primary path: IDesktopWallpaper cleanly re-enables wallpaper mode after solid-color mode!
    if !path.is_empty() {
        let com_ok = unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            if let Ok(wp) =
                CoCreateInstance::<_, IDesktopWallpaper>(&DesktopWallpaper, None, CLSCTX_ALL)
            {
                let _ = wp.Enable(true);
                wp.SetWallpaper(PCWSTR::null(), PCWSTR(wide.as_ptr())).is_ok()
            } else {
                false
            }
        };
        if com_ok {
            let _ = write_string(Hive::Hkcu, DESKTOP_KEY, "WallPaper", path);
            return Ok(());
        }
    }

    unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            Some(wide.as_ptr() as *mut _),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
        .map_err(|e| anyhow!("{}", crate::reg::format_windows_err("应用壁纸", &e)))
    }
}

pub fn query_integration_state() -> IntegrationState {
    let hotkey_autostart =
        read_string(Hive::Hkcu, RUN_KEY, HOTKEY_RUN_NAME).is_some() || has_elevated_hotkey_task();
    let app_autostart = read_string(Hive::Hkcu, RUN_KEY, APP_RUN_NAME).is_some();
    let ms_settings_intercepted = read_string(Hive::Hkcu, MS_SETTINGS_CMD, "")
        .map(|s| s.to_lowercase().contains("rustwinsettings"))
        .unwrap_or(false);
    let desktop_context_intercepted = read_string(Hive::Hkcu, DESKTOP_PERS_CMD, "")
        .map(|s| s.to_lowercase().contains("rustwinsettings"))
        .unwrap_or(false);
    let daemon_exe_exists = daemon_exe_path().map(|p| p.exists()).unwrap_or(false);

    IntegrationState {
        is_elevated: crate::reg::is_current_process_elevated(),
        hotkey_daemon_running: is_hotkey_daemon_running(),
        hotkey_autostart,
        app_autostart,
        ms_settings_intercepted,
        desktop_context_intercepted,
        daemon_exe_exists,
        current_wallpaper: read_current_wallpaper(),
        windows_accent_rgb: read_windows_accent_rgb(),
    }
}

// ---------------------------------------------------------------------------
// Single-instance local IPC (127.0.0.1 ephemeral port recorded in %TEMP%)
// Enables clicking Desktop Right-Click "显示设置"/"个性化" or `ms-settings:`
// to focus an already-open RustWinSettings window and jump to the exact tab!
// ---------------------------------------------------------------------------

fn ipc_port_file() -> PathBuf {
    std::env::temp_dir().join("RustWinSettings.ipc.port")
}

unsafe extern "system" fn enum_find_rws_window(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let visible = unsafe { IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() };
    if !visible {
        return BOOL(1);
    }
    let mut buf = [0u16; 256];
    let len = unsafe { GetWindowTextW(hwnd, &mut buf) };
    if len > 0 {
        let title = String::from_utf16_lossy(&buf[..len as usize]);
        if title.contains("RustWinSettings") {
            let out = unsafe { &mut *(lparam.0 as *mut HWND) };
            *out = hwnd;
            return BOOL(0);
        }
    }
    BOOL(1)
}

pub fn bring_existing_window_to_front() {
    let mut found = HWND::default();
    unsafe {
        let _ = EnumWindows(
            Some(enum_find_rws_window),
            LPARAM(&mut found as *mut HWND as isize),
        );
        if !found.0.is_null() {
            if IsIconic(found).as_bool() {
                let _ = ShowWindow(found, SW_RESTORE);
            } else {
                let _ = ShowWindow(found, SW_SHOWNORMAL);
            }
            let _ = SetForegroundWindow(found);
        }
    }
}

/// Attempts to forward a route URI (e.g. `ms-settings:display`) to an already-running
/// instance of RustWinSettings. Returns `true` if delivered successfully (caller should exit).
pub fn try_forward_uri_to_running_instance(uri: &str) -> bool {
    let Ok(port_str) = std::fs::read_to_string(ipc_port_file()) else {
        return false;
    };
    let Ok(port) = port_str.trim().parse::<u16>() else {
        return false;
    };
    let addr: SocketAddr = ([127, 0, 0, 1], port).into();
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(180)) else {
        return false;
    };
    let _ = stream.set_write_timeout(Some(Duration::from_millis(200)));
    if writeln!(stream, "{}", uri).is_ok() {
        let _ = stream.flush();
        bring_existing_window_to_front();
        return true;
    }
    false
}

/// Starts a background localhost IPC listener and sends incoming route URIs into `tx`.
pub fn start_single_instance_ipc(tx: std::sync::mpsc::Sender<String>) {
    std::thread::spawn(move || {
        let Ok(listener) = TcpListener::bind(("127.0.0.1", 0)) else {
            return;
        };
        if let Ok(addr) = listener.local_addr() {
            let _ = std::fs::write(ipc_port_file(), addr.port().to_string());
        }
        for conn in listener.incoming().flatten() {
            let _ = conn.set_read_timeout(Some(Duration::from_millis(300)));
            let mut reader = BufReader::new(conn);
            let mut line = String::new();
            if reader.read_line(&mut line).is_ok() {
                let uri = line.trim().to_string();
                let _ = tx.send(uri);
                bring_existing_window_to_front();
            }
        }
    });
}
