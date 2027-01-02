use crate::reg::{
    Hive, delete_tree, delete_value, hidden_cmd, read_dword, read_string, to_wide, write_string,
};
use anyhow::{Context, Result, anyhow};
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;
use windows::Win32::Foundation::{
    CloseHandle, ERROR_PIPE_BUSY, ERROR_PIPE_CONNECTED, GENERIC_WRITE, GetLastError, HANDLE,
    HLOCAL, HWND, LPARAM, LocalFree, RECT,
};
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows::Win32::Security::{
    GetTokenInformation, PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES, TOKEN_ELEVATION, TOKEN_QUERY,
    TokenElevation,
};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_NONE, FlushFileBuffers, OPEN_EXISTING,
    PIPE_ACCESS_INBOUND, ReadFile, WriteFile,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_READMODE_BYTE, PIPE_TYPE_BYTE,
    PIPE_UNLIMITED_INSTANCES, PIPE_WAIT, WaitNamedPipeW,
};
use windows::Win32::System::ProcessStatus::K32EmptyWorkingSet;
use windows::Win32::System::Threading::{
    AttachThreadInput, GetCurrentProcess, GetCurrentProcessId, GetCurrentThreadId, OpenProcess,
    OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::WindowsAndMessaging::{
    ASFW_ANY, AllowSetForegroundWindow, BringWindowToTop, EnumWindows, GetForegroundWindow,
    GetWindowRect, GetWindowThreadProcessId, IsIconic, SPI_SETDESKWALLPAPER, SPIF_SENDCHANGE,
    SPIF_UPDATEINIFILE, SW_HIDE, SW_RESTORE, SW_SHOW, SetForegroundWindow, ShowWindow,
    SystemParametersInfoW,
};
use windows::core::{BOOL, PCWSTR};

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const HOTKEY_RUN_NAME: &str = "RustWinSettingsHotkey";
const APP_RUN_NAME: &str = "RustWinSettings";
const HOTKEY_TASK_NAME: &str = "RustWinSettingsHotkey";
const APP_TASK_NAME: &str = "RustWinSettingsAutoStart";
const MS_SETTINGS_CLASS: &str = r"Software\Classes\ms-settings";
const MS_SETTINGS_CMD: &str = r"Software\Classes\ms-settings\shell\open\command";
const DESKTOP_DISPLAY_ROOT: &str = r"Software\Classes\DesktopBackground\Shell\Display";
const DESKTOP_DISPLAY_CMD: &str = r"Software\Classes\DesktopBackground\Shell\Display\command";
const DESKTOP_PERS_ROOT: &str = r"Software\Classes\DesktopBackground\Shell\Personalize";
const DESKTOP_PERS_CMD: &str = r"Software\Classes\DesktopBackground\Shell\Personalize\command";
const DWM_KEY: &str = r"Software\Microsoft\Windows\DWM";
const DESKTOP_KEY: &str = r"Control Panel\Desktop";

pub const IPC_PIPE_NAME: &str = r"\\.\pipe\RustWinSettings.ipc";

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

fn has_scheduled_task(name: &str) -> bool {
    hidden_cmd("schtasks")
        .args(["/Query", "/TN", name])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn has_elevated_hotkey_task() -> bool {
    has_scheduled_task(HOTKEY_TASK_NAME)
}

fn has_elevated_app_task() -> bool {
    has_scheduled_task(APP_TASK_NAME)
}

/// Auto-heals the Win+I hotkey daemon and fast non-elevated URI relay on app startup (runs on background thread):
/// 1. Cleans up any legacy `%TEMP%\RustWinSettings.ipc.port` file from v0.1.5 or earlier.
/// 2. If `intercept_win_i` is enabled and `rws-hotkey.exe` isn't running, starts it (elevated if we are).
/// 3. If `autostart_hotkey` is enabled and we're elevated, upgrades legacy HKCU\Run to elevated Scheduled Task.
/// 4. If `ms-settings:` or Desktop context menu still points directly to `RustWinSettings.exe` instead of
///    fast `rws-hotkey.exe --open`, upgrades them silently so Smooth & Explorer get <20ms instant wake!
pub fn ensure_hotkey_daemon_healthy(intercept_win_i: bool, autostart_hotkey: bool) {
    let legacy_port = std::env::temp_dir().join("RustWinSettings.ipc.port");
    let _ = std::fs::remove_file(legacy_port);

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

    // Upgrade legacy direct-EXE ms-settings:/desktop hooks to fast `rws-hotkey.exe --open` relay
    if let Some(daemon) = daemon_exe_path().filter(|p| p.exists()) {
        let _ = daemon;
        if let Some(cur) = read_string(Hive::Hkcu, MS_SETTINGS_CMD, "") {
            let low = cur.to_lowercase();
            if low.contains("rustwinsettings.exe") && !low.contains("rws-hotkey.exe") {
                let _ = set_ms_settings_intercepted(true);
            }
        }
        if let Some(cur) = read_string(Hive::Hkcu, DESKTOP_PERS_CMD, "") {
            let low = cur.to_lowercase();
            if low.contains("rustwinsettings.exe") && !low.contains("rws-hotkey.exe") {
                let _ = set_desktop_context_intercepted(true);
            }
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
            rws_core::t_cur(
                "无法定位快捷键守护进程路径",
                "無法定位快速鍵背景程式路徑",
                "Failed to locate hotkey daemon path"
            )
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

pub fn set_hotkey_autostart(enabled: bool) -> Result<()> {
    if enabled {
        let path = daemon_exe_path().ok_or_else(|| {
            anyhow!(
                "{}",
                rws_core::t_cur(
                    "无法定位快捷键守护进程",
                    "無法定位快速鍵背景程式",
                    "Failed to locate hotkey daemon"
                )
            )
        })?;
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
            rws_core::t_cur(
                "获取程序路径失败",
                "取得程式路徑失敗",
                "Failed to locate executable path",
            )
        })?;
        // Launch silently into background tray (`--background`) on Windows logon so Win+I & Smooth
        // wake instantaneously without popping a window on startup (just like Arke!).
        let cmd = format!("\"{}\" --background", exe.display());
        if crate::reg::is_current_process_elevated() {
            let out = hidden_cmd("schtasks")
                .args([
                    "/Create",
                    "/TN",
                    APP_TASK_NAME,
                    "/SC",
                    "ONLOGON",
                    "/RL",
                    "HIGHEST",
                    "/TR",
                    &cmd,
                    "/F",
                ])
                .output();
            if let Ok(o) = out {
                if o.status.success() {
                    let _ = delete_value(Hive::Hkcu, RUN_KEY, APP_RUN_NAME);
                    return Ok(());
                }
            }
        }
        write_string(Hive::Hkcu, RUN_KEY, APP_RUN_NAME, &cmd)
    } else {
        let _ = hidden_cmd("schtasks")
            .args(["/Delete", "/TN", APP_TASK_NAME, "/F"])
            .output();
        delete_value(Hive::Hkcu, RUN_KEY, APP_RUN_NAME)
    }
}

fn fast_open_command(arg: &str) -> Result<String> {
    if let Some(daemon) = daemon_exe_path().filter(|p| p.exists()) {
        // Non-elevated `asInvoker` relay: opens Named Pipe in <1ms without triggering Windows AppInfo/UAC broker!
        Ok(format!("\"{}\" --open \"{}\"", daemon.display(), arg))
    } else {
        let exe = std::env::current_exe().with_context(|| {
            rws_core::t_cur(
                "获取当前可执行文件路径失败",
                "取得目前執行檔路徑失敗",
                "Failed to locate executable path",
            )
        })?;
        Ok(format!("\"{}\" \"{}\"", exe.display(), arg))
    }
}

/// Intercepts `ms-settings:` URI protocol in HKCU, routing via fast non-elevated `rws-hotkey.exe --open`
/// relay and explicitly clearing `DelegateExecute` so Windows does not inherit HKLM's COM handler.
pub fn set_ms_settings_intercepted(enabled: bool) -> Result<()> {
    if enabled {
        let cmd = fast_open_command("%1")?;
        write_string(Hive::Hkcu, MS_SETTINGS_CLASS, "", "URL:Settings Protocol")?;
        write_string(Hive::Hkcu, MS_SETTINGS_CLASS, "URL Protocol", "")?;
        write_string(Hive::Hkcu, MS_SETTINGS_CMD, "", &cmd)?;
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
        let disp_cmd = fast_open_command("ms-settings:display")?;
        let pers_cmd = fast_open_command("ms-settings:personalization")?;

        write_string(Hive::Hkcu, DESKTOP_DISPLAY_CMD, "", &disp_cmd)?;
        write_string(Hive::Hkcu, DESKTOP_DISPLAY_CMD, "DelegateExecute", "")?;

        write_string(Hive::Hkcu, DESKTOP_PERS_CMD, "", &pers_cmd)?;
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
    let _ = try_forward_uri_to_running_instance("__QUIT__");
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

fn is_our_handler_cmd(s: &str) -> bool {
    let low = s.to_lowercase();
    low.contains("rustwinsettings") || low.contains("rws-hotkey")
}

/// Ultra-fast (<0.2ms) startup-safe integration query: pure registry reads, ZERO subprocesses (`schtasks`)
/// and ZERO process-snapshot enumeration. Full status is hydrated asynchronously immediately after first paint.
pub fn query_integration_state_fast() -> IntegrationState {
    let hotkey_autostart = read_string(Hive::Hkcu, RUN_KEY, HOTKEY_RUN_NAME).is_some();
    let app_autostart = read_string(Hive::Hkcu, RUN_KEY, APP_RUN_NAME).is_some();
    let ms_settings_intercepted = read_string(Hive::Hkcu, MS_SETTINGS_CMD, "")
        .map(|s| is_our_handler_cmd(&s))
        .unwrap_or(false);
    let desktop_context_intercepted = read_string(Hive::Hkcu, DESKTOP_PERS_CMD, "")
        .map(|s| is_our_handler_cmd(&s))
        .unwrap_or(false);
    let daemon_exe_exists = daemon_exe_path().map(|p| p.exists()).unwrap_or(false);

    IntegrationState {
        is_elevated: crate::reg::is_current_process_elevated(),
        hotkey_daemon_running: false,
        hotkey_autostart,
        app_autostart,
        ms_settings_intercepted,
        desktop_context_intercepted,
        daemon_exe_exists,
        current_wallpaper: read_current_wallpaper(),
        windows_accent_rgb: read_windows_accent_rgb(),
    }
}

/// Full integration query (includes Scheduled Tasks & running daemon check). Call on background threads only!
pub fn query_integration_state() -> IntegrationState {
    let hotkey_autostart =
        read_string(Hive::Hkcu, RUN_KEY, HOTKEY_RUN_NAME).is_some() || has_elevated_hotkey_task();
    let app_autostart =
        read_string(Hive::Hkcu, RUN_KEY, APP_RUN_NAME).is_some() || has_elevated_app_task();
    let ms_settings_intercepted = read_string(Hive::Hkcu, MS_SETTINGS_CMD, "")
        .map(|s| is_our_handler_cmd(&s))
        .unwrap_or(false);
    let desktop_context_intercepted = read_string(Hive::Hkcu, DESKTOP_PERS_CMD, "")
        .map(|s| is_our_handler_cmd(&s))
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
// Own-process window visibility & memory trimming (Resident Instant-Wake Mode)
// Matches strictly by current PID (never by window title substring!) so browser
// tabs or folders containing "RustWinSettings" are never falsely focused.
// ---------------------------------------------------------------------------

struct FindOwnCtx {
    pid: u32,
    hwnd: HWND,
}

unsafe extern "system" fn enum_find_own_main_window(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = unsafe { &mut *(lparam.0 as *mut FindOwnCtx) };
    let mut pid = 0u32;
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
    }
    if pid != ctx.pid {
        return BOOL(1);
    }
    let mut r = RECT::default();
    if unsafe { GetWindowRect(hwnd, &mut r).is_ok() } {
        let w = r.right - r.left;
        let h = r.bottom - r.top;
        if w > 300 && h > 300 {
            ctx.hwnd = hwnd;
            return BOOL(0);
        }
    }
    BOOL(1)
}

pub fn find_own_main_window() -> Option<HWND> {
    let mut ctx = FindOwnCtx {
        pid: unsafe { GetCurrentProcessId() },
        hwnd: HWND::default(),
    };
    unsafe {
        let _ = EnumWindows(
            Some(enum_find_own_main_window),
            LPARAM(&mut ctx as *mut FindOwnCtx as isize),
        );
    }
    if ctx.hwnd.0.is_null() {
        None
    } else {
        Some(ctx.hwnd)
    }
}

/// Immediately shows (if hidden or minimized) and reliably brings this process's main window to foreground.
pub fn show_and_focus_own_window() {
    let Some(hwnd) = find_own_main_window() else {
        return;
    };
    unsafe {
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        } else {
            let _ = ShowWindow(hwnd, SW_SHOW);
        }

        let fg = GetForegroundWindow();
        let my_tid = GetCurrentThreadId();
        let fg_tid = if !fg.0.is_null() {
            GetWindowThreadProcessId(fg, None)
        } else {
            0
        };
        let attached = fg_tid != 0 && fg_tid != my_tid && AttachThreadInput(fg_tid, my_tid, true).as_bool();
        let _ = BringWindowToTop(hwnd);
        let _ = SetForegroundWindow(hwnd);
        if attached {
            let _ = AttachThreadInput(fg_tid, my_tid, false);
        }
    }
}

/// Hides this process's main window cleanly into background/tray and trims unused working-set RAM.
pub fn hide_own_window_and_trim_memory() {
    if let Some(hwnd) = find_own_main_window() {
        unsafe {
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
    }
    unsafe {
        let _ = K32EmptyWorkingSet(GetCurrentProcess());
    }
}

// ---------------------------------------------------------------------------
// Single-instance zero-latency Named Pipe IPC (`\\.\pipe\RustWinSettings.ipc`)
// - Fails in ~0.05 ms (ZERO TCP timeout!) when no instance is running.
// - Permissive DACL + Low-IL Mandatory Label (`D:(A;;GRGW;;;AU)S:(ML;;NW;;;LW)`)
//   allows non-elevated Smooth / Explorer / `rws-hotkey --open` to wake an
//   elevated resident `RustWinSettings.exe` in <1 ms!
// ---------------------------------------------------------------------------

/// Attempts to forward a route URI (or `__QUIT__`) to an already-running instance via Win32 Named Pipe.
/// Returns `true` if delivered successfully (caller should exit immediately).
pub fn try_forward_uri_to_running_instance(uri: &str) -> bool {
    let pipe_w = to_wide(IPC_PIPE_NAME);
    unsafe {
        // Authorize the running instance to take foreground focus immediately.
        let _ = AllowSetForegroundWindow(ASFW_ANY);

        let mut handle = HANDLE::default();
        for attempt in 0..2 {
            match CreateFileW(
                PCWSTR(pipe_w.as_ptr()),
                GENERIC_WRITE.0,
                FILE_SHARE_NONE,
                None,
                OPEN_EXISTING,
                FILE_FLAGS_AND_ATTRIBUTES(0),
                None,
            ) {
                Ok(h) => {
                    handle = h;
                    break;
                }
                Err(_) => {
                    if attempt == 0 && GetLastError() == ERROR_PIPE_BUSY {
                        let _ = WaitNamedPipeW(PCWSTR(pipe_w.as_ptr()), 80);
                        continue;
                    }
                    return false;
                }
            }
        }
        if handle.is_invalid() || handle.0.is_null() {
            return false;
        }

        let payload = format!("{}\n", uri);
        let mut written = 0u32;
        let ok = WriteFile(handle, Some(payload.as_bytes()), Some(&mut written), None).is_ok()
            && written > 0;
        let _ = FlushFileBuffers(handle);
        let _ = CloseHandle(handle);
        ok
    }
}

/// Starts a background Win32 Named Pipe listener and sends incoming route URIs into `tx`.
/// Always pre-creates the next pipe instance BEFORE closing the current one so there is
/// zero gap where a rapid back-to-back client could see `ERROR_FILE_NOT_FOUND`.
pub fn start_single_instance_ipc(tx: std::sync::mpsc::Sender<String>) {
    std::thread::spawn(move || {
        let pipe_w = to_wide(IPC_PIPE_NAME);
        // Authenticated Users RW + Low Integrity Mandatory Label so non-elevated callers can connect
        // seamlessly to an elevated RustWinSettings.exe instance!
        let sddl_w = to_wide("D:(A;;GRGW;;;AU)S:(ML;;NW;;;LW)");

        let mut sd = PSECURITY_DESCRIPTOR::default();
        let has_sd = unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                PCWSTR(sddl_w.as_ptr()),
                SDDL_REVISION_1,
                &mut sd,
                None,
            )
            .is_ok()
        };

        let make_pipe = || -> HANDLE {
            let sa = SECURITY_ATTRIBUTES {
                nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: if has_sd { sd.0 } else { std::ptr::null_mut() },
                bInheritHandle: BOOL(0),
            };
            let sa_ptr = if has_sd {
                Some(&sa as *const SECURITY_ATTRIBUTES)
            } else {
                None
            };
            unsafe {
                CreateNamedPipeW(
                    PCWSTR(pipe_w.as_ptr()),
                    PIPE_ACCESS_INBOUND,
                    PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
                    PIPE_UNLIMITED_INSTANCES,
                    4096,
                    4096,
                    0,
                    sa_ptr,
                )
            }
        };

        let mut current_pipe = make_pipe();
        loop {
            if current_pipe.is_invalid() {
                std::thread::sleep(Duration::from_millis(100));
                current_pipe = make_pipe();
                continue;
            }

            let connected = unsafe {
                match ConnectNamedPipe(current_pipe, None) {
                    Ok(()) => true,
                    Err(e) => e.code() == ERROR_PIPE_CONNECTED.to_hresult(),
                }
            };

            // Create the next listening instance immediately so back-to-back callers never hit a gap!
            let next_pipe = make_pipe();

            if connected {
                let mut buf = [0u8; 2048];
                let mut read = 0u32;
                let ok =
                    unsafe { ReadFile(current_pipe, Some(&mut buf), Some(&mut read), None).is_ok() };
                unsafe {
                    let _ = DisconnectNamedPipe(current_pipe);
                    let _ = CloseHandle(current_pipe);
                }
                if ok && read > 0 {
                    let msg = String::from_utf8_lossy(&buf[..read as usize])
                        .lines()
                        .next()
                        .unwrap_or("")
                        .trim()
                        .to_string();
                    if !msg.is_empty() {
                        if msg == "__HIDE__" {
                            hide_own_window_and_trim_memory();
                        } else if msg != "__QUIT__" && msg != "__PING__" {
                            show_and_focus_own_window();
                        }
                        let _ = tx.send(msg);
                    }
                }
            } else {
                unsafe {
                    let _ = CloseHandle(current_pipe);
                }
            }

            current_pipe = next_pipe;
        }

        #[allow(unreachable_code)]
        if has_sd && !sd.0.is_null() {
            unsafe {
                let _ = LocalFree(Some(HLOCAL(sd.0)));
            }
        }
    });
}
