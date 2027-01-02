#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::ffi::OsStr;
use std::io::Write;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, ERROR_PIPE_BUSY, GENERIC_WRITE, GetLastError, HANDLE,
    HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM,
};
use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_NONE, FlushFileBuffers, OPEN_EXISTING,
    WriteFile,
};
use windows::Win32::System::Pipes::WaitNamedPipeW;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{
    CreateMutexW, CreateProcessW, GetCurrentProcess, OpenProcess, OpenProcessToken,
    PROCESS_CREATION_FLAGS, PROCESS_INFORMATION, PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW, STARTUPINFOW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
    VIRTUAL_KEY, VK_I, VK_LWIN, VK_RWIN,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    ASFW_ANY, AllowSetForegroundWindow, CallNextHookEx, DispatchMessageW, EnumWindows,
    GetMessageW, GetWindowRect, GetWindowThreadProcessId, HC_ACTION, HHOOK, IsIconic,
    IsWindowVisible, KBDLLHOOKSTRUCT, MSG, SW_RESTORE, SW_SHOW, SW_SHOWNORMAL, SetForegroundWindow,
    SetTimer, SetWindowsHookExW, ShowWindow, TranslateMessage, UnhookWindowsHookEx, WH_KEYBOARD_LL,
    WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP, WM_TIMER,
};
use windows::core::{BOOL, PCWSTR, PWSTR};

const IPC_PIPE_NAME: &str = r"\\.\pipe\RustWinSettings.ipc";

static LWIN_DOWN: AtomicBool = AtomicBool::new(false);
static RWIN_DOWN: AtomicBool = AtomicBool::new(false);
static SWALLOW_I_UP: AtomicBool = AtomicBool::new(false);
static TRIGGER_TX: OnceLock<mpsc::SyncSender<()>> = OnceLock::new();

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

fn log_path() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("RustWinSettings").join("hotkey.log")
}

fn log_line(msg: &str) {
    let p = log_path();
    if let Some(par) = p.parent() {
        let _ = std::fs::create_dir_all(par);
    }
    if let Ok(meta) = std::fs::metadata(&p) {
        if meta.len() > 64 * 1024 {
            let _ = std::fs::write(&p, "");
        }
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&p) {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let _ = writeln!(f, "[{}] {}", ts, msg);
    }
}

fn is_self_elevated() -> bool {
    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return false;
        }
        let mut elev = TOKEN_ELEVATION::default();
        let mut ret_len = 0u32;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            Some(&mut elev as *mut _ as *mut _),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut ret_len,
        )
        .is_ok();
        let _ = CloseHandle(token);
        ok && elev.TokenIsElevated != 0
    }
}

fn suppress_start_menu_on_win_release() {
    let inputs = [
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0xFF),
                    ..Default::default()
                },
            },
        },
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0xFF),
                    dwFlags: KEYEVENTF_KEYUP,
                    ..Default::default()
                },
            },
        },
    ];
    unsafe {
        let _ = SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

/// Zero-latency Win32 Named Pipe wake (<0.3ms when running; fails in ~0.05ms when not running).
fn try_wake_via_pipe(uri: &str) -> bool {
    let pipe_w = to_wide(IPC_PIPE_NAME);
    unsafe {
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

fn is_pid_rws_exe(pid: u32) -> bool {
    unsafe {
        let Ok(hp) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return false;
        };
        let mut buf = [0u16; 512];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            hp,
            Default::default(),
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .is_ok();
        let _ = CloseHandle(hp);
        if !ok || len == 0 {
            return false;
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]).to_lowercase();
        path.ends_with("\\rustwinsettings.exe")
    }
}

unsafe extern "system" fn enum_find_rws(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let mut pid = 0u32;
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
    }
    if pid == 0 || !is_pid_rws_exe(pid) {
        return BOOL(1);
    }
    let mut r = RECT::default();
    if unsafe { GetWindowRect(hwnd, &mut r).is_ok() } {
        if (r.right - r.left) > 300 && (r.bottom - r.top) > 300 {
            let visible = unsafe { IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() };
            if visible {
                let out = unsafe { &mut *(lparam.0 as *mut HWND) };
                *out = hwnd;
                return BOOL(0);
            }
        }
    }
    BOOL(1)
}

fn focus_existing_window() -> bool {
    let mut found = HWND::default();
    unsafe {
        let _ = EnumWindows(Some(enum_find_rws), LPARAM(&mut found as *mut HWND as isize));
        if !found.0.is_null() {
            if IsIconic(found).as_bool() {
                let _ = ShowWindow(found, SW_RESTORE);
            } else {
                let _ = ShowWindow(found, SW_SHOW);
            }
            let _ = SetForegroundWindow(found);
            return true;
        }
    }
    false
}

/// Launches `RustWinSettings.exe` using direct `CreateProcessW` first (fastest, skips ShellExecute
/// association overhead when elevated), falling back to `ShellExecuteW` if elevation is required (740).
fn launch_main_app(uri_arg: Option<&str>) {
    let Ok(curr) = std::env::current_exe() else {
        log_line("ERROR: current_exe() failed");
        return;
    };
    let main_exe: PathBuf = curr
        .parent()
        .map(|p| p.join("RustWinSettings.exe"))
        .unwrap_or_else(|| PathBuf::from("RustWinSettings.exe"));
    if !main_exe.exists() {
        log_line(&format!("ERROR: main exe not found at {}", main_exe.display()));
        return;
    }

    // Fast path: direct CreateProcessW (succeeds immediately when rws-hotkey is elevated!)
    let cmd_str = match uri_arg {
        Some(u) if !u.is_empty() => format!("\"{}\" \"{}\"", main_exe.display(), u),
        _ => format!("\"{}\"", main_exe.display()),
    };
    let mut cmd_w = to_wide(&cmd_str);
    let app_w = to_wide(&main_exe.to_string_lossy());
    let dir_w = main_exe
        .parent()
        .map(|p| to_wide(&p.to_string_lossy()))
        .unwrap_or_else(|| to_wide(""));

    let mut si = STARTUPINFOW {
        cb: std::mem::size_of::<STARTUPINFOW>() as u32,
        ..Default::default()
    };
    let mut pi = PROCESS_INFORMATION::default();
    let created = unsafe {
        CreateProcessW(
            PCWSTR(app_w.as_ptr()),
            Some(PWSTR(cmd_w.as_mut_ptr())),
            None,
            None,
            false,
            PROCESS_CREATION_FLAGS(0),
            None,
            PCWSTR(dir_w.as_ptr()),
            &mut si,
            &mut pi,
        )
        .is_ok()
    };
    if created {
        unsafe {
            let _ = CloseHandle(pi.hThread);
            let _ = CloseHandle(pi.hProcess);
        }
        return;
    }

    // Fallback: ShellExecuteW (handles UAC elevation when invoked from non-elevated --open relay)
    let verb = to_wide("open");
    let params_w = uri_arg.map(|u| to_wide(&format!("\"{}\"", u)));
    let h = unsafe {
        ShellExecuteW(
            None,
            PCWSTR(verb.as_ptr()),
            PCWSTR(app_w.as_ptr()),
            params_w
                .as_ref()
                .map(|p| PCWSTR(p.as_ptr()))
                .unwrap_or(PCWSTR::null()),
            PCWSTR(dir_w.as_ptr()),
            SW_SHOWNORMAL,
        )
    };
    if (h.0 as isize) <= 32 {
        log_line(&format!(
            "ERROR: ShellExecuteW failed code={} path={}",
            h.0 as isize,
            main_exe.display()
        ));
    }
}

fn start_worker_thread() {
    let (tx, rx) = mpsc::sync_channel::<()>(2);
    let _ = TRIGGER_TX.set(tx);
    std::thread::spawn(move || {
        let mut last_trigger = Instant::now() - Duration::from_secs(5);
        while rx.recv().is_ok() {
            while rx.try_recv().is_ok() {}
            if last_trigger.elapsed() < Duration::from_millis(240) {
                continue;
            }
            last_trigger = Instant::now();
            suppress_start_menu_on_win_release();
            if try_wake_via_pipe("ms-settings:home") {
                continue;
            }
            if focus_existing_window() {
                continue;
            }
            launch_main_app(None);
        }
    });
}

/// Ultra-fast (<1 us) low-level keyboard hook: NEVER calls SendInput, IPC, or spawns processes inline
/// so Windows `LowLevelHooksTimeout` will never silently evict our hook.
unsafe extern "system" fn low_level_keyboard_proc(
    n_code: i32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    if n_code == HC_ACTION as i32 {
        let msg = w_param.0 as u32;
        let kb = unsafe { &*(l_param.0 as *const KBDLLHOOKSTRUCT) };
        let vk = kb.vkCode;

        if vk == VK_LWIN.0 as u32 {
            let down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
            LWIN_DOWN.store(down, Ordering::Relaxed);
        } else if vk == VK_RWIN.0 as u32 {
            let down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
            RWIN_DOWN.store(down, Ordering::Relaxed);
        } else if vk == VK_I.0 as u32 {
            if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
                let lwin = LWIN_DOWN.load(Ordering::Relaxed)
                    || unsafe { (GetAsyncKeyState(VK_LWIN.0 as i32) as u16 & 0x8000) != 0 };
                let rwin = RWIN_DOWN.load(Ordering::Relaxed)
                    || unsafe { (GetAsyncKeyState(VK_RWIN.0 as i32) as u16 & 0x8000) != 0 };
                if lwin || rwin {
                    SWALLOW_I_UP.store(true, Ordering::Relaxed);
                    if let Some(tx) = TRIGGER_TX.get() {
                        let _ = tx.try_send(());
                    }
                    return LRESULT(1);
                }
            } else if (msg == WM_KEYUP || msg == WM_SYSKEYUP)
                && SWALLOW_I_UP.swap(false, Ordering::Relaxed)
            {
                return LRESULT(1);
            }
        }
    }
    unsafe { CallNextHookEx(Some(HHOOK::default()), n_code, w_param, l_param) }
}

fn install_hook(hmod: HINSTANCE) -> Option<HHOOK> {
    unsafe {
        SetWindowsHookExW(WH_KEYBOARD_LL, Some(low_level_keyboard_proc), Some(hmod), 0).ok()
    }
}

fn main() {
    // Fast non-elevated URI relay mode: `rws-hotkey.exe --open "ms-settings:display"`
    // Used by Smooth, Explorer, and Desktop Right-Click to wake resident RustWinSettings in <15ms
    // WITHOUT hitting Windows AppInfo/UAC elevation broker!
    let args: Vec<String> = std::env::args().collect();
    if let Some(pos) = args.iter().position(|a| a.eq_ignore_ascii_case("--open")) {
        let uri = args
            .get(pos + 1)
            .map(|s| s.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("ms-settings:home");
        if try_wake_via_pipe(uri) || uri == "__QUIT__" || uri == "__HIDE__" || uri == "__PING__" {
            return;
        }
        launch_main_app(Some(uri));
        return;
    }

    // Ensure single daemon instance
    let mutex_name = to_wide("Local\\RustWinSettingsHotkeyDaemon");
    unsafe {
        let _mutex = CreateMutexW(None, true, PCWSTR(mutex_name.as_ptr()));
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return;
        }
        start_worker_thread();

        let hmod = HINSTANCE(GetModuleHandleW(PCWSTR::null()).unwrap_or_default().0);
        let Some(mut hook) = install_hook(hmod) else {
            log_line("ERROR: initial SetWindowsHookExW failed");
            return;
        };
        log_line(&format!(
            "Started rws-hotkey pid={} elevated={} exe={}",
            std::process::id(),
            is_self_elevated(),
            std::env::current_exe()
                .map(|p| p.display().to_string())
                .unwrap_or_default()
        ));

        let _timer = SetTimer(None, 0, 30_000, None);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            if msg.message == WM_TIMER {
                let l_real = (GetAsyncKeyState(VK_LWIN.0 as i32) as u16 & 0x8000) != 0;
                let r_real = (GetAsyncKeyState(VK_RWIN.0 as i32) as u16 & 0x8000) != 0;
                LWIN_DOWN.store(l_real, Ordering::Relaxed);
                RWIN_DOWN.store(r_real, Ordering::Relaxed);
                if let Some(new_hook) = install_hook(hmod) {
                    let _ = UnhookWindowsHookEx(hook);
                    hook = new_hook;
                }
                continue;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let _ = UnhookWindowsHookEx(hook);
        log_line("rws-hotkey exiting cleanly");
    }
}
