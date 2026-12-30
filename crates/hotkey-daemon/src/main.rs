#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HINSTANCE, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
    VIRTUAL_KEY, VK_I, VK_LWIN, VK_RWIN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, FindWindowW, GetMessageW, HC_ACTION, HHOOK,
    KBDLLHOOKSTRUCT, MSG, SW_RESTORE, SetForegroundWindow, SetWindowsHookExW, ShowWindow,
    TranslateMessage, UnhookWindowsHookEx, WH_KEYBOARD_LL, WM_KEYDOWN, WM_SYSKEYDOWN,
};
use windows::core::PCWSTR;

static TRIGGERING: AtomicBool = AtomicBool::new(false);

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

fn suppress_start_menu_on_win_release() {
    // Inject a harmless unassigned virtual key (0xFF) so Windows sees Win+<key>
    // was consumed and does not pop the Start menu when the user releases Win.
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

fn activate_or_launch_settings() {
    if TRIGGERING.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| {
        let title_w = to_wide("RustWinSettings");
        let existing = unsafe { FindWindowW(PCWSTR::null(), PCWSTR(title_w.as_ptr())) };
        if let Ok(hwnd) = existing {
            if !hwnd.0.is_null() {
                unsafe {
                    let _ = ShowWindow(hwnd, SW_RESTORE);
                    let _ = SetForegroundWindow(hwnd);
                }
                std::thread::sleep(std::time::Duration::from_millis(200));
                TRIGGERING.store(false, Ordering::SeqCst);
                return;
            }
        }

        if let Ok(curr) = std::env::current_exe() {
            let main_exe: PathBuf = curr
                .parent()
                .map(|p| p.join("RustWinSettings.exe"))
                .unwrap_or_else(|| PathBuf::from("RustWinSettings.exe"));
            if main_exe.exists() {
                let _ = Command::new(main_exe).spawn();
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(300));
        TRIGGERING.store(false, Ordering::SeqCst);
    });
}

unsafe extern "system" fn low_level_keyboard_proc(
    n_code: i32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    if n_code == HC_ACTION as i32 {
        let msg = w_param.0 as u32;
        if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
            let kb = unsafe { &*(l_param.0 as *const KBDLLHOOKSTRUCT) };
            if kb.vkCode == VK_I.0 as u32 {
                let lwin = unsafe { (GetAsyncKeyState(VK_LWIN.0 as i32) as u16 & 0x8000) != 0 };
                let rwin = unsafe { (GetAsyncKeyState(VK_RWIN.0 as i32) as u16 & 0x8000) != 0 };
                if lwin || rwin {
                    suppress_start_menu_on_win_release();
                    activate_or_launch_settings();
                    // Swallow Win+I so Explorer never opens stock SystemSettings.exe
                    return LRESULT(1);
                }
            }
        }
    }
    unsafe { CallNextHookEx(Some(HHOOK::default()), n_code, w_param, l_param) }
}

fn main() {
    // Ensure single daemon instance
    let mutex_name = to_wide("Local\\RustWinSettingsHotkeyDaemon");
    unsafe {
        let _mutex = CreateMutexW(None, true, PCWSTR(mutex_name.as_ptr()));
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return;
        }
        let hmod = GetModuleHandleW(PCWSTR::null()).unwrap_or_default();
        let Ok(hook) = SetWindowsHookExW(
            WH_KEYBOARD_LL,
            Some(low_level_keyboard_proc),
            Some(HINSTANCE(hmod.0)),
            0,
        ) else {
            return;
        };

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let _ = UnhookWindowsHookEx(hook);
    }
}
