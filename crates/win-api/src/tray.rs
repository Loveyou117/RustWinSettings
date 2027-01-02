use crate::reg::to_wide;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Mutex, OnceLock, mpsc};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    DispatchMessageW, GetCursorPos, GetMessageW, HICON, IDI_APPLICATION, LoadIconW, MF_SEPARATOR,
    MF_STRING, MSG, PostMessageW, PostQuitMessage, RegisterClassW, RegisterWindowMessageW,
    SetForegroundWindow, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RIGHTBUTTON, TrackPopupMenu,
    TranslateMessage, WINDOW_EX_STYLE, WINDOW_STYLE, WM_APP, WM_COMMAND, WM_DESTROY,
    WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_NULL, WM_RBUTTONUP, WNDCLASSW,
};
use windows::core::PCWSTR;

const WM_TRAY_CALLBACK: u32 = WM_APP + 1;
const WM_TRAY_STOP: u32 = WM_APP + 2;
const TRAY_ICON_ID: u32 = 1001;

/// Double-click on the tray icon arrives as `WM_LBUTTONUP` + `WM_LBUTTONDBLCLK`;
/// ignore the second show request within this window so one double-click only
/// wakes the window once.
const TRAY_SHOW_DEBOUNCE: Duration = Duration::from_millis(400);

const MENU_OPEN_HOME: usize = 2001;
const MENU_OPEN_APP_SETTINGS: usize = 2002;
const MENU_QUIT: usize = 2003;

static TRAY_HWND: AtomicIsize = AtomicIsize::new(0);
static TASKBAR_CREATED_MSG: AtomicIsize = AtomicIsize::new(0);
static TRAY_STOP_REQUESTED: AtomicBool = AtomicBool::new(false);
static TRAY_TX: OnceLock<Mutex<Option<mpsc::Sender<String>>>> = OnceLock::new();
static TRAY_THREAD: OnceLock<Mutex<Option<JoinHandle<()>>>> = OnceLock::new();

fn tray_tx_slot() -> &'static Mutex<Option<mpsc::Sender<String>>> {
    TRAY_TX.get_or_init(|| Mutex::new(None))
}

fn tray_thread_slot() -> &'static Mutex<Option<JoinHandle<()>>> {
    TRAY_THREAD.get_or_init(|| Mutex::new(None))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TrayMouseAction {
    Show,
    ContextMenu,
    None,
}

/// Maps the `lparam` of a tray callback message to the action to perform.
fn tray_mouse_action(event: u32) -> TrayMouseAction {
    if event == WM_LBUTTONUP || event == WM_LBUTTONDBLCLK {
        TrayMouseAction::Show
    } else if event == WM_RBUTTONUP {
        TrayMouseAction::ContextMenu
    } else {
        TrayMouseAction::None
    }
}

/// Returns whether a show request should be handled, debouncing rapid repeats
/// such as the `WM_LBUTTONUP` + `WM_LBUTTONDBLCLK` pair of a single double-click.
fn should_emit_show(now: Instant, last: Option<Instant>) -> bool {
    match last {
        Some(prev) => now.saturating_duration_since(prev) >= TRAY_SHOW_DEBOUNCE,
        None => true,
    }
}


fn send_tray_cmd(cmd: &str) {
    if let Ok(guard) = tray_tx_slot().lock() {
        if let Some(tx) = guard.as_ref() {
            let _ = tx.send(cmd.to_string());
        }
    }
}

fn load_app_icon(hinst: HINSTANCE) -> HICON {
    unsafe {
        if let Ok(icon) = LoadIconW(Some(hinst), PCWSTR(1usize as *const u16)) {
            if !icon.is_invalid() {
                return icon;
            }
        }
        LoadIconW(None, IDI_APPLICATION).unwrap_or_default()
    }
}

fn build_nid(hwnd: HWND, hicon: HICON) -> NOTIFYICONDATAW {
    let mut nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ICON_ID,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: WM_TRAY_CALLBACK,
        hIcon: hicon,
        ..Default::default()
    };
    let tip = rws_core::t_cur(
        "RustWinSettings — 点击立即打开设置 (Win + I)",
        "RustWinSettings — 點擊立即開啟設定 (Win + I)",
        "RustWinSettings — Click to open Settings (Win + I)",
    );
    let wide: Vec<u16> = tip.encode_utf16().take(nid.szTip.len() - 1).collect();
    nid.szTip[..wide.len()].copy_from_slice(&wide);
    nid
}

unsafe fn show_context_menu(hwnd: HWND) {
    unsafe {
        let Ok(menu) = CreatePopupMenu() else {
            return;
        };
        let open_txt = to_wide(rws_core::t_cur(
            "打开设置 (Win + I)",
            "開啟設定 (Win + I)",
            "Open Settings (Win + I)",
        ));
        let app_set_txt = to_wide(rws_core::t_cur("软件设置", "軟體設定", "App Settings"));
        let quit_txt = to_wide(rws_core::t_cur(
            "彻底退出 RustWinSettings",
            "徹底結束 RustWinSettings",
            "Quit RustWinSettings",
        ));

        let _ = AppendMenuW(menu, MF_STRING, MENU_OPEN_HOME, PCWSTR(open_txt.as_ptr()));
        let _ = AppendMenuW(
            menu,
            MF_STRING,
            MENU_OPEN_APP_SETTINGS,
            PCWSTR(app_set_txt.as_ptr()),
        );
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(menu, MF_STRING, MENU_QUIT, PCWSTR(quit_txt.as_ptr()));

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let _ = TrackPopupMenu(
            menu,
            TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RIGHTBUTTON,
            pt.x,
            pt.y,
            None,
            hwnd,
            None,
        );
        // TrackPopupMenu must be followed by a posted WM_NULL, otherwise the
        // menu loop can keep foreground focus and the next click gets eaten
        // or the menu refuses to open again (KB135788).
        let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
    }
}

unsafe extern "system" fn tray_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        let tb_msg = TASKBAR_CREATED_MSG.load(Ordering::Relaxed) as u32;
        if tb_msg != 0 && msg == tb_msg {
            let hinst = HINSTANCE(GetModuleHandleW(PCWSTR::null()).unwrap_or_default().0);
            let nid = build_nid(hwnd, load_app_icon(hinst));
            let _ = Shell_NotifyIconW(NIM_ADD, &nid);
            return LRESULT(0);
        }

        match msg {
            WM_TRAY_CALLBACK => {
                let ev = (lparam.0 & 0xFFFF) as u32;
                match tray_mouse_action(ev) {
                    TrayMouseAction::Show => {
                        static LAST_SHOW: Mutex<Option<Instant>> = Mutex::new(None);
                        if let Ok(mut last) = LAST_SHOW.lock() {
                            let now = Instant::now();
                            if should_emit_show(now, *last) {
                                *last = Some(now);
                                crate::integration::show_and_focus_own_window();
                                send_tray_cmd("__SHOW__");
                            }
                        }
                    }
                    TrayMouseAction::ContextMenu => show_context_menu(hwnd),
                    TrayMouseAction::None => {}
                }
                LRESULT(0)
            }
            WM_COMMAND => {
                let cmd_id = wparam.0 & 0xFFFF;
                match cmd_id {
                    MENU_OPEN_HOME => {
                        crate::integration::show_and_focus_own_window();
                        send_tray_cmd("__SHOW__");
                    }
                    MENU_OPEN_APP_SETTINGS => {
                        crate::integration::show_and_focus_own_window();
                        send_tray_cmd("__APP_SETTINGS__");
                    }
                    MENU_QUIT => {
                        let nid = NOTIFYICONDATAW {
                            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                            hWnd: hwnd,
                            uID: TRAY_ICON_ID,
                            ..Default::default()
                        };
                        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
                        send_tray_cmd("__QUIT__");
                        let _ = DestroyWindow(hwnd);
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            WM_TRAY_STOP => {
                let nid = NOTIFYICONDATAW {
                    cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                    hWnd: hwnd,
                    uID: TRAY_ICON_ID,
                    ..Default::default()
                };
                let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_DESTROY => {
                TRAY_HWND.store(0, Ordering::SeqCst);
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

/// Starts the native Win32 system tray icon on a dedicated lightweight message-loop thread.
/// Safe to call repeatedly (no-op if already active).
pub fn start_tray_icon(tx: mpsc::Sender<String>) {
    if let Ok(mut guard) = tray_tx_slot().lock() {
        *guard = Some(tx);
    }

    // Hold the thread slot lock across the check + spawn + store so an overlapping
    // `stop_tray_icon` call can never miss the newly spawned handle.
    let Ok(mut slot) = tray_thread_slot().lock() else {
        return;
    };
    if let Some(handle) = slot.as_ref()
        && !handle.is_finished()
    {
        return;
    }
    *slot = None;
    TRAY_STOP_REQUESTED.store(false, Ordering::SeqCst);

    let handle = std::thread::spawn(|| unsafe {
        let hinst = HINSTANCE(GetModuleHandleW(PCWSTR::null()).unwrap_or_default().0);
        let class_name = to_wide("RustWinSettingsTrayWindowClass");
        let tb_name = to_wide("TaskbarCreated");
        let tb_msg = RegisterWindowMessageW(PCWSTR(tb_name.as_ptr()));
        TASKBAR_CREATED_MSG.store(tb_msg as isize, Ordering::Relaxed);

        let wc = WNDCLASSW {
            lpfnWndProc: Some(tray_wnd_proc),
            hInstance: hinst,
            lpszClassName: PCWSTR(class_name.as_ptr()),
            ..Default::default()
        };
        let _ = RegisterClassW(&wc);

        let Ok(hwnd) = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            PCWSTR(class_name.as_ptr()),
            PCWSTR(class_name.as_ptr()),
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            None,
            None,
            Some(hinst),
            None,
        ) else {
            return;
        };

        TRAY_HWND.store(hwnd.0 as isize, Ordering::SeqCst);
        let nid = build_nid(hwnd, load_app_icon(hinst));
        let _ = Shell_NotifyIconW(NIM_ADD, &nid);

        // `stop_tray_icon` may have been called while this thread was still
        // starting up (before the window existed). Honour that request right
        // away so stop never has to wait on a message loop that will not exit.
        if TRAY_STOP_REQUESTED.load(Ordering::SeqCst) {
            let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
            let _ = DestroyWindow(hwnd);
            TRAY_HWND.store(0, Ordering::SeqCst);
            return;
        }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        TRAY_HWND.store(0, Ordering::SeqCst);
    });

    *slot = Some(handle);
}

/// Removes the system tray icon cleanly so no ghost icon lingers in the notification area.
/// Blocks until the tray thread has exited, which guarantees an immediately following
/// `start_tray_icon` call can create a fresh icon instead of racing with teardown.
pub fn stop_tray_icon() {
    let handle = {
        let Ok(mut slot) = tray_thread_slot().lock() else {
            return;
        };
        TRAY_STOP_REQUESTED.store(true, Ordering::SeqCst);
        let raw = TRAY_HWND.load(Ordering::SeqCst);
        if raw != 0 {
            unsafe {
                let _ = PostMessageW(
                    Some(HWND(raw as *mut _)),
                    WM_TRAY_STOP,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        }
        slot.take()
    };
    if let Some(handle) = handle {
        if std::thread::current().id() != handle.thread().id() {
            let _ = handle.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tray_mouse_action_maps_click_events() {
        assert_eq!(tray_mouse_action(WM_LBUTTONUP), TrayMouseAction::Show);
        assert_eq!(tray_mouse_action(WM_LBUTTONDBLCLK), TrayMouseAction::Show);
        assert_eq!(tray_mouse_action(WM_RBUTTONUP), TrayMouseAction::ContextMenu);
        assert_eq!(tray_mouse_action(0), TrayMouseAction::None);
    }

    #[test]
    fn show_is_debounced_for_double_click_pairs() {
        let t0 = Instant::now();
        assert!(should_emit_show(t0, None));
        assert!(!should_emit_show(t0 + Duration::from_millis(120), Some(t0)));
        assert!(should_emit_show(t0 + TRAY_SHOW_DEBOUNCE, Some(t0)));
    }

    static TEST_TRAY_GUARD: Mutex<()> = Mutex::new(());

    #[test]
    fn stop_without_started_tray_is_a_noop() {
        let _g = TEST_TRAY_GUARD.lock().unwrap();
        stop_tray_icon();
        stop_tray_icon();
    }

    #[test]
    fn tray_can_be_restarted_immediately_after_stop() {
        let _g = TEST_TRAY_GUARD.lock().unwrap();
        fn wait_for_hwnd() -> bool {
            for _ in 0..100 {
                if TRAY_HWND.load(Ordering::SeqCst) != 0 {
                    return true;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            false
        }

        let (tx, _rx) = mpsc::channel();
        start_tray_icon(tx.clone());
        if !wait_for_hwnd() {
            // No interactive desktop in this environment; nothing to verify.
            stop_tray_icon();
            return;
        }
        stop_tray_icon();
        assert_eq!(TRAY_HWND.load(Ordering::SeqCst), 0);

        start_tray_icon(tx);
        assert!(
            wait_for_hwnd(),
            "tray window should be recreated after stop + immediate start"
        );
        stop_tray_icon();
        assert_eq!(TRAY_HWND.load(Ordering::SeqCst), 0);
    }
}
