#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::ffi::OsStr;
use std::io::Write;
use std::net::{SocketAddr, TcpStream};
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HINSTANCE, HWND, LPARAM, LRESULT,
    WPARAM,
};
use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{
    CreateMutexW, GetCurrentProcess, OpenProcessToken,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
    VIRTUAL_KEY, VK_I, VK_LWIN, VK_RWIN,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, EnumWindows, GetMessageW, GetWindowTextW, HC_ACTION, HHOOK,
    IsIconic, IsWindowVisible, KBDLLHOOKSTRUCT, MSG, SW_RESTORE, SW_SHOWNORMAL,
    SetForegroundWindow, SetTimer, SetWindowsHookExW, ShowWindow, TranslateMessage,
    UnhookWindowsHookEx, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
    WM_TIMER,
};
use windows::core::{BOOL, PCWSTR};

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
    // Inject a harmless unassigned virtual key (0xFF) OFF the hook thread so Windows
    // sees Win+<key> was consumed and does not pop the Start menu on Win key release.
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

fn try_wake_via_ipc() -> bool {
    let port_file = std::env::temp_dir().join("RustWinSettings.ipc.port");
    let Ok(port_str) = std::fs::read_to_string(port_file) else {
        return false;
    };
    let Ok(port) = port_str.trim().parse::<u16>() else {
        return false;
    };
    let addr: SocketAddr = ([127, 0, 0, 1], port).into();
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(160)) else {
        return false;
    };
    let _ = stream.set_write_timeout(Some(Duration::from_millis(160)));
    writeln!(stream, "ms-settings:home").is_ok() && stream.flush().is_ok()
}

unsafe extern "system" fn enum_find_rws(hwnd: HWND, lparam: LPARAM) -> BOOL {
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

fn focus_existing_window() -> bool {
    let mut found = HWND::default();
    unsafe {
        let _ = EnumWindows(Some(enum_find_rws), LPARAM(&mut found as *mut HWND as isize));
        if !found.0.is_null() {
            if IsIconic(found).as_bool() {
                let _ = ShowWindow(found, SW_RESTORE);
            } else {
                let _ = ShowWindow(found, SW_SHOWNORMAL);
            }
            let _ = SetForegroundWindow(found);
            return true;
        }
    }
    false
}

fn launch_main_app_via_shell() {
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
    let verb = to_wide("open");
    let file = to_wide(&main_exe.to_string_lossy());
    let dir = main_exe
        .parent()
        .map(|p| to_wide(&p.to_string_lossy()))
        .unwrap_or_else(|| to_wide(""));
    let h = unsafe {
        ShellExecuteW(
            None,
            PCWSTR(verb.as_ptr()),
            PCWSTR(file.as_ptr()),
            PCWSTR::null(),
            PCWSTR(dir.as_ptr()),
            SW_SHOWNORMAL,
        )
    };
    if (h.0 as isize) <= 32 {
        log_line(&format!(
            "ERROR: ShellExecuteW failed code={} path={}",
            h.0 as isize,
            main_exe.display()
        ));
    } else {
        log_line(&format!("Launched {} via ShellExecuteW", main_exe.display()));
    }
}

fn start_worker_thread() {
    let (tx, rx) = mpsc::sync_channel::<()>(2);
    let _ = TRIGGER_TX.set(tx);
    std::thread::spawn(move || {
        let mut last_trigger = Instant::now() - Duration::from_secs(5);
        while rx.recv().is_ok() {
            // Coalesce rapid auto-repeat keydown events
            while rx.try_recv().is_ok() {}
            if last_trigger.elapsed() < Duration::from_millis(280) {
                continue;
            }
            last_trigger = Instant::now();
            suppress_start_menu_on_win_release();
            if try_wake_via_ipc() {
                let _ = focus_existing_window();
                log_line("Win+I -> woke existing instance via IPC");
                continue;
            }
            if focus_existing_window() {
                log_line("Win+I -> focused existing window");
                continue;
            }
            launch_main_app_via_shell();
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
                    // Swallow Win+I immediately so Explorer never opens stock SystemSettings.exe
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

        // Self-healing watchdog every 30s: seamlessly refreshes WH_KEYBOARD_LL (install new before
        // unhooking old = zero gap) in case Windows silently dropped the hook after UAC/Sleep/lag!
        let _timer = SetTimer(None, 0, 30_000, None);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            if msg.message == WM_TIMER {
                // Reset tracked modifier flags in case a key-up was missed across secure desktop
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
