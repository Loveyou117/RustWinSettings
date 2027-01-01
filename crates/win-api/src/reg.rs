use anyhow::{Context, Result, anyhow};
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use windows::Win32::Foundation::{CloseHandle, ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, HANDLE, LPARAM, WPARAM};
use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CLASSES_ROOT, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_ENUMERATE_SUB_KEYS,
    KEY_QUERY_VALUE, KEY_READ, KEY_SET_VALUE, KEY_WRITE, REG_BINARY, REG_DWORD,
    REG_OPTION_NON_VOLATILE, REG_SZ, REG_VALUE_TYPE, RegCloseKey, RegCreateKeyExW, RegDeleteTreeW,
    RegDeleteValueW, RegEnumKeyExW, RegEnumValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    HWND_BROADCAST, SMTO_ABORTIFHUNG, SW_SHOWNORMAL, SendMessageTimeoutW, WM_SETTINGCHANGE,
};
use windows::core::{PCWSTR, PWSTR};

pub fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

pub fn from_wide_slice(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

#[derive(Clone, Copy)]
pub enum Hive {
    Hkcu,
    Hklm,
    Hkcr,
}

impl Hive {
    fn raw(self) -> HKEY {
        match self {
            Hive::Hkcu => HKEY_CURRENT_USER,
            Hive::Hklm => HKEY_LOCAL_MACHINE,
            Hive::Hkcr => HKEY_CLASSES_ROOT,
        }
    }
}

struct OwnedHKey(HKEY);

impl Drop for OwnedHKey {
    fn drop(&mut self) {
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

fn open_key_read(hive: Hive, subkey: &str) -> Result<Option<OwnedHKey>> {
    let wide = to_wide(subkey);
    let mut hkey = HKEY::default();
    let status = unsafe {
        RegOpenKeyExW(
            hive.raw(),
            PCWSTR(wide.as_ptr()),
            Some(0),
            KEY_READ | KEY_QUERY_VALUE | KEY_ENUMERATE_SUB_KEYS,
            &mut hkey,
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if status != ERROR_SUCCESS {
        return Err(anyhow!(
            "{}",
            format_win_error(
                rws_core::t_cur("读取系统设置", "讀取系統設定", "Read system setting"),
                status.0,
            )
        ));
    }
    Ok(Some(OwnedHKey(hkey)))
}

fn create_key_write(hive: Hive, subkey: &str) -> Result<OwnedHKey> {
    let wide = to_wide(subkey);
    let mut hkey = HKEY::default();
    let status = unsafe {
        RegCreateKeyExW(
            hive.raw(),
            PCWSTR(wide.as_ptr()),
            Some(0),
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE | KEY_SET_VALUE,
            None,
            &mut hkey,
            None,
        )
    };
    if status != ERROR_SUCCESS {
        return Err(anyhow!(
            "{}",
            format_win_error(
                rws_core::t_cur("修改系统设置", "修改系統設定", "Modify system setting"),
                status.0,
            )
        ));
    }
    Ok(OwnedHKey(hkey))
}

pub fn key_exists(hive: Hive, subkey: &str) -> bool {
    matches!(open_key_read(hive, subkey), Ok(Some(_)))
}

pub fn read_dword(hive: Hive, subkey: &str, name: &str) -> Option<u32> {
    let key = open_key_read(hive, subkey).ok()??;
    let name_w = to_wide(name);
    let mut val: u32 = 0;
    let mut size: u32 = std::mem::size_of::<u32>() as u32;
    let mut kind = REG_VALUE_TYPE::default();
    let status = unsafe {
        RegQueryValueExW(
            key.0,
            PCWSTR(name_w.as_ptr()),
            None,
            Some(&mut kind),
            Some(&mut val as *mut u32 as *mut u8),
            Some(&mut size),
        )
    };
    if status == ERROR_SUCCESS && kind == REG_DWORD {
        Some(val)
    } else {
        None
    }
}

pub fn write_dword(hive: Hive, subkey: &str, name: &str, value: u32) -> Result<()> {
    let key = create_key_write(hive, subkey)?;
    let name_w = to_wide(name);
    let bytes = value.to_le_bytes();
    let status = unsafe {
        RegSetValueExW(
            key.0,
            PCWSTR(name_w.as_ptr()),
            Some(0),
            REG_DWORD,
            Some(&bytes),
        )
    };
    if status != ERROR_SUCCESS {
        return Err(anyhow!("RegSetValueExW DWORD failed: {:?}", status));
    }
    Ok(())
}

pub fn read_string(hive: Hive, subkey: &str, name: &str) -> Option<String> {
    let key = open_key_read(hive, subkey).ok()??;
    let name_w = to_wide(name);
    let mut size: u32 = 0;
    let mut kind = REG_VALUE_TYPE::default();
    let status = unsafe {
        RegQueryValueExW(
            key.0,
            PCWSTR(name_w.as_ptr()),
            None,
            Some(&mut kind),
            None,
            Some(&mut size),
        )
    };
    if status != ERROR_SUCCESS || size == 0 {
        return None;
    }
    let mut buf = vec![0u8; size as usize];
    let status = unsafe {
        RegQueryValueExW(
            key.0,
            PCWSTR(name_w.as_ptr()),
            None,
            Some(&mut kind),
            Some(buf.as_mut_ptr()),
            Some(&mut size),
        )
    };
    if status != ERROR_SUCCESS {
        return None;
    }
    let u16s: Vec<u16> = buf
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    Some(from_wide_slice(&u16s))
}

pub fn write_string(hive: Hive, subkey: &str, name: &str, value: &str) -> Result<()> {
    let key = create_key_write(hive, subkey)?;
    let name_w = to_wide(name);
    let val_w = to_wide(value);
    let bytes: Vec<u8> = val_w.iter().flat_map(|u| u.to_le_bytes()).collect();
    let status = unsafe {
        RegSetValueExW(
            key.0,
            PCWSTR(name_w.as_ptr()),
            Some(0),
            REG_SZ,
            Some(&bytes),
        )
    };
    if status != ERROR_SUCCESS {
        return Err(anyhow!("RegSetValueExW SZ failed: {:?}", status));
    }
    Ok(())
}

pub fn read_binary(hive: Hive, subkey: &str, name: &str) -> Option<Vec<u8>> {
    let key = open_key_read(hive, subkey).ok()??;
    let name_w = to_wide(name);
    let mut size: u32 = 0;
    let mut kind = REG_VALUE_TYPE::default();
    let status = unsafe {
        RegQueryValueExW(
            key.0,
            PCWSTR(name_w.as_ptr()),
            None,
            Some(&mut kind),
            None,
            Some(&mut size),
        )
    };
    if status != ERROR_SUCCESS || size == 0 {
        return None;
    }
    let mut buf = vec![0u8; size as usize];
    let status = unsafe {
        RegQueryValueExW(
            key.0,
            PCWSTR(name_w.as_ptr()),
            None,
            Some(&mut kind),
            Some(buf.as_mut_ptr()),
            Some(&mut size),
        )
    };
    if status == ERROR_SUCCESS {
        Some(buf)
    } else {
        None
    }
}

pub fn write_binary(hive: Hive, subkey: &str, name: &str, data: &[u8]) -> Result<()> {
    let key = create_key_write(hive, subkey)?;
    let name_w = to_wide(name);
    let status = unsafe {
        RegSetValueExW(
            key.0,
            PCWSTR(name_w.as_ptr()),
            Some(0),
            REG_BINARY,
            Some(data),
        )
    };
    if status != ERROR_SUCCESS {
        return Err(anyhow!("RegSetValueExW BINARY failed: {:?}", status));
    }
    Ok(())
}

pub fn delete_value(hive: Hive, subkey: &str, name: &str) -> Result<()> {
    let wide = to_wide(subkey);
    let mut hkey = HKEY::default();
    let status = unsafe {
        RegOpenKeyExW(
            hive.raw(),
            PCWSTR(wide.as_ptr()),
            Some(0),
            KEY_SET_VALUE,
            &mut hkey,
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    if status != ERROR_SUCCESS {
        return Err(anyhow!("RegOpenKeyExW failed for delete_value: {:?}", status));
    }
    let _owned = OwnedHKey(hkey);
    let name_w = to_wide(name);
    let del = unsafe { RegDeleteValueW(hkey, PCWSTR(name_w.as_ptr())) };
    if del == ERROR_SUCCESS || del == ERROR_FILE_NOT_FOUND {
        Ok(())
    } else {
        Err(anyhow!("RegDeleteValueW failed: {:?}", del))
    }
}

pub fn delete_tree(hive: Hive, subkey: &str) -> Result<()> {
    let wide = to_wide(subkey);
    let status = unsafe { RegDeleteTreeW(hive.raw(), PCWSTR(wide.as_ptr())) };
    if status == ERROR_SUCCESS || status == ERROR_FILE_NOT_FOUND {
        Ok(())
    } else {
        Err(anyhow!("RegDeleteTreeW failed for {}: {:?}", subkey, status))
    }
}

pub fn enum_subkeys(hive: Hive, subkey: &str) -> Vec<String> {
    let Ok(Some(key)) = open_key_read(hive, subkey) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut idx = 0u32;
    loop {
        let mut buf = [0u16; 260];
        let mut len = buf.len() as u32;
        let status = unsafe {
            RegEnumKeyExW(
                key.0,
                idx,
                Some(PWSTR(buf.as_mut_ptr())),
                &mut len,
                None,
                None,
                None,
                None,
            )
        };
        if status != ERROR_SUCCESS {
            break;
        }
        out.push(String::from_utf16_lossy(&buf[..len as usize]));
        idx += 1;
    }
    out
}

pub fn enum_string_values(hive: Hive, subkey: &str) -> Vec<(String, String)> {
    let Ok(Some(key)) = open_key_read(hive, subkey) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut idx = 0u32;
    loop {
        let mut name_buf = [0u16; 260];
        let mut name_len = name_buf.len() as u32;
        let mut data_buf = [0u8; 2048];
        let mut data_len = data_buf.len() as u32;
        let mut kind = 0u32;
        let status = unsafe {
            RegEnumValueW(
                key.0,
                idx,
                Some(PWSTR(name_buf.as_mut_ptr())),
                &mut name_len,
                None,
                Some(&mut kind),
                Some(data_buf.as_mut_ptr()),
                Some(&mut data_len),
            )
        };
        if status != ERROR_SUCCESS {
            break;
        }
        let name = String::from_utf16_lossy(&name_buf[..name_len as usize]);
        if kind == REG_SZ.0 || kind == 2 {
            let u16s: Vec<u16> = data_buf[..data_len as usize]
                .chunks_exact(2)
                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                .collect();
            out.push((name, from_wide_slice(&u16s)));
        }
        idx += 1;
    }
    out
}

pub fn broadcast_setting_change(area: &str) {
    // Always broadcast on a detached thread so SendMessageTimeoutW(HWND_BROADCAST)
    // NEVER blocks or hitches the GPUI main render loop!
    let area_owned = area.to_string();
    std::thread::spawn(move || {
        let wide = to_wide(&area_owned);
        unsafe {
            let mut _res = 0usize;
            let _ = SendMessageTimeoutW(
                HWND_BROADCAST,
                WM_SETTINGCHANGE,
                WPARAM(0),
                LPARAM(wide.as_ptr() as isize),
                SMTO_ABORTIFHUNG,
                400,
                Some(&mut _res),
            );
        }
    });
}

pub fn require_ok<T>(r: Result<T>, ctx: &str) -> Result<T> {
    r.with_context(|| ctx.to_string())
}

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Creates a `std::process::Command` configured to run silently with `CREATE_NO_WINDOW`
/// so background system tools (`net`, `netsh`, `powershell`, `tzutil`, etc.) never flash a console window.
pub fn hidden_cmd(program: &str) -> std::process::Command {
    use std::os::windows::process::CommandExt;
    let mut cmd = std::process::Command::new(program);
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn MultiByteToWideChar(
        code_page: u32,
        flags: u32,
        multi_byte_str: *const u8,
        cb_multi_byte: i32,
        wide_char_str: *mut u16,
        cch_wide_char: i32,
    ) -> i32;
    fn GetACP() -> u32;
}

/// Decodes Windows subprocess stdout/stderr cleanly:
/// Uses UTF-8 if valid; otherwise converts from the system ANSI/GBK code page (`CP_ACP = 0`) via Win32 `MultiByteToWideChar`.
pub fn decode_cmd_output(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return String::new();
    }
    if let Ok(s) = std::str::from_utf8(bytes) {
        return s.trim_start_matches('\u{feff}').to_string();
    }
    unsafe {
        // CP_ACP = 0 (matches GBK/CP936 on Simplified Chinese Windows, Big5 on Traditional Chinese, etc.)
        let len = MultiByteToWideChar(0, 0, bytes.as_ptr(), bytes.len() as i32, std::ptr::null_mut(), 0);
        if len > 0 {
            let mut wide = vec![0u16; len as usize];
            let written = MultiByteToWideChar(
                0,
                0,
                bytes.as_ptr(),
                bytes.len() as i32,
                wide.as_mut_ptr(),
                len,
            );
            if written > 0 {
                return String::from_utf16_lossy(&wide[..written as usize])
                    .trim_start_matches('\u{feff}')
                    .to_string();
            }
        }
    }
    String::from_utf8_lossy(bytes)
        .trim_start_matches('\u{feff}')
        .to_string()
}

#[link(name = "shlwapi")]
unsafe extern "system" {
    fn SHLoadIndirectString(
        psz_source: *const u16,
        psz_out_buf: *mut u16,
        cch_out_buf: u32,
        ppv_reserved: *mut core::ffi::c_void,
    ) -> i32;
}

/// Resolves Windows MUI indirect resource strings (e.g. `@tzres.dll,-572` or `@%SystemRoot%\system32\input.dll,-5000`)
/// into clean localized display text via Win32 `SHLoadIndirectString`.
pub fn resolve_mui_string(raw: &str) -> String {
    let trimmed = raw.trim();
    if !trimmed.starts_with('@') {
        return trimmed.to_string();
    }
    let src = to_wide(trimmed);
    let mut out = vec![0u16; 512];
    let hr = unsafe {
        SHLoadIndirectString(
            src.as_ptr(),
            out.as_mut_ptr(),
            out.len() as u32,
            std::ptr::null_mut(),
        )
    };
    if hr == 0 {
        let resolved = from_wide_slice(&out);
        if !resolved.trim().is_empty() {
            return resolved;
        }
    }
    trimmed.to_string()
}

/// Formats Win32 / HRESULT errors cleanly without scary localized phrases like "灾难性故障".
pub fn format_win_error(action: &str, code: u32) -> String {
    let reason = match code {
        0x8007_0005 | 5 => rws_core::t_cur(
            "权限不足，请以管理员身份运行或联系管理员处理",
            "權限不足，請以系統管理員身分執行或聯絡管理員處理",
            "Access denied. Please run as Administrator or contact your administrator",
        ),
        0x8007_0002 | 2 => rws_core::t_cur(
            "未找到目标文件或组件，请检查路径或联系管理员",
            "找不到目標檔案或元件，請檢查路徑或聯絡管理員",
            "Target file or component not found. Check the path or contact your administrator",
        ),
        0x8007_0020 | 32 => rws_core::t_cur(
            "目标资源正在被其他程序占用，请稍后重试",
            "目標資源正被其他程式佔用，請稍後重試",
            "The resource is in use by another process. Please try again later",
        ),
        0x8007_04C7 | 1223 => rws_core::t_cur("操作已取消", "操作已取消", "Operation canceled"),
        _ => rws_core::t_cur(
            "操作未能完成，请重试或联系管理员处理",
            "操作未能完成，請重試或聯絡管理員處理",
            "Operation could not be completed. Please retry or contact your administrator",
        ),
    };
    rws_core::t_cur_owned(
        format!("{}失败：{}（错误代码：0x{:08X}）", action, reason, code),
        format!("{}失敗：{}（錯誤代碼：0x{:08X}）", action, reason, code),
        format!("{} failed: {} (Error code: 0x{:08X})", action, reason, code),
    )
}

pub fn format_windows_err(action: &str, err: &windows::core::Error) -> String {
    format_win_error(action, err.code().0 as u32)
}

/// Returns true if the current process holds an elevated Administrator token.
pub fn is_current_process_elevated() -> bool {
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

/// Launches an executable/URI via `ShellExecuteW("open", ...)`.
/// Unlike `Command::new` (`CreateProcessW`), this properly launches UIAccess executables
/// such as `Magnify.exe`, `Narrator.exe`, `VoiceAccess.exe`, and `LiveCaptions.exe` without `os error 740`.
pub fn shell_execute_open(target: &str, args: Option<&str>) -> Result<()> {
    shell_execute_verb("open", target, args)
}

/// Launches an executable elevated via `ShellExecuteW("runas", ...)`.
pub fn shell_execute_runas(target: &str, args: Option<&str>) -> Result<()> {
    shell_execute_verb("runas", target, args)
}

fn shell_execute_verb(verb: &str, target: &str, args: Option<&str>) -> Result<()> {
    let verb_w = to_wide(verb);
    let target_w = to_wide(target);
    let args_w = args.map(to_wide);
    let hwnd = find_current_process_main_hwnd();
    let res = unsafe {
        ShellExecuteW(
            Some(hwnd),
            PCWSTR(verb_w.as_ptr()),
            PCWSTR(target_w.as_ptr()),
            args_w
                .as_ref()
                .map(|w| PCWSTR(w.as_ptr()))
                .unwrap_or(PCWSTR::null()),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    let code = res.0 as isize;
    if code <= 32 {
        return Err(anyhow!(
            "{}",
            format_win_error(
                &rws_core::t_cur_owned(
                    format!("启动 {}", target),
                    format!("啟動 {}", target),
                    format!("Launch {}", target),
                ),
                code.max(0) as u32,
            )
        ));
    }
    Ok(())
}

/// Ultra-fast (< 1 ms) native Win32 process check via `CreateToolhelp32Snapshot`,
/// avoiding spawning external `tasklist.exe` subprocesses.
pub fn is_process_image_running(image_name: &str) -> bool {
    let target = image_name.to_lowercase();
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
                if name == target {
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

#[link(name = "dwmapi")]
unsafe extern "system" {
    fn DwmSetWindowAttribute(
        hwnd: *mut core::ffi::c_void,
        dw_attribute: u32,
        pv_attribute: *const core::ffi::c_void,
        cb_attribute: u32,
    ) -> i32;
}

static LAST_DWM_CORNER_PREF: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Synchronizes Windows 11 DWM outer window corner preference (`DWMWA_WINDOW_CORNER_PREFERENCE`)
/// for all top-level windows owned by the current process to match `corner_radius_px`:
/// - `< 1.0` px  -> `DWMWCP_DONOTROUND` (1)
/// - `1.0..=6.0` -> `DWMWCP_ROUNDSMALL` (3)
/// - `> 6.0` px  -> `DWMWCP_ROUND` (2)
pub fn apply_process_window_corners(corner_radius_px: f32, force: bool) {
    if !crate::system::query_windows_capabilities().supports_dwm_corners {
        return;
    }
    use std::sync::atomic::Ordering;
    use windows::Win32::Foundation::{HWND, LPARAM};
    use windows::Win32::System::Threading::GetCurrentProcessId;
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowThreadProcessId, IsWindowVisible,
    };
    use windows::core::BOOL;

    let pref: u32 = if corner_radius_px < 1.0 {
        1 // DWMWCP_DONOTROUND
    } else if corner_radius_px <= 6.0 {
        3 // DWMWCP_ROUNDSMALL
    } else {
        2 // DWMWCP_ROUND
    };

    if !force && LAST_DWM_CORNER_PREF.load(Ordering::Relaxed) == pref {
        return;
    }

    struct Ctx {
        pid: u32,
        pref: u32,
        applied: bool,
    }

    unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        unsafe {
            let ctx = &mut *(lparam.0 as *mut Ctx);
            let mut win_pid = 0u32;
            GetWindowThreadProcessId(hwnd, Some(&mut win_pid));
            if win_pid == ctx.pid && IsWindowVisible(hwnd).as_bool() {
                const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
                let _ = DwmSetWindowAttribute(
                    hwnd.0,
                    DWMWA_WINDOW_CORNER_PREFERENCE,
                    &ctx.pref as *const u32 as *const core::ffi::c_void,
                    std::mem::size_of::<u32>() as u32,
                );
                ctx.applied = true;
            }
            BOOL(1)
        }
    }

    let mut ctx = Ctx {
        pid: unsafe { GetCurrentProcessId() },
        pref,
        applied: false,
    };
    unsafe {
        let _ = EnumWindows(Some(enum_cb), LPARAM(&mut ctx as *mut Ctx as isize));
    }
    if ctx.applied {
        LAST_DWM_CORNER_PREF.store(pref, Ordering::Relaxed);
    }
}

/// Finds the primary visible top-level window owned by the current process.
pub fn find_current_process_main_hwnd() -> windows::Win32::Foundation::HWND {
    use windows::Win32::Foundation::{HWND, LPARAM};
    use windows::Win32::System::Threading::GetCurrentProcessId;
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetForegroundWindow, GetWindowThreadProcessId, IsWindowVisible,
    };
    use windows::core::BOOL;

    struct Ctx {
        pid: u32,
        found: HWND,
    }

    unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        unsafe {
            let ctx = &mut *(lparam.0 as *mut Ctx);
            let mut win_pid = 0u32;
            GetWindowThreadProcessId(hwnd, Some(&mut win_pid));
            if win_pid == ctx.pid && IsWindowVisible(hwnd).as_bool() {
                ctx.found = hwnd;
                return BOOL(0);
            }
            BOOL(1)
        }
    }

    let mut ctx = Ctx {
        pid: unsafe { GetCurrentProcessId() },
        found: HWND::default(),
    };
    unsafe {
        let _ = EnumWindows(Some(enum_cb), LPARAM(&mut ctx as *mut Ctx as isize));
        if !ctx.found.0.is_null() {
            ctx.found
        } else {
            GetForegroundWindow()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_utf8_with_bom() {
        let bytes = "\u{feff}2026-09 累积更新 Windows 11".as_bytes();
        assert_eq!(decode_cmd_output(bytes), "2026-09 累积更新 Windows 11");
    }

    #[test]
    fn decode_gbk_bytes_without_mojibake() {
        // GBK/CP936 bytes for "累积更新" (C0 DB BB FD B8 FC D0 C2)
        let gbk = [0xC0u8, 0xDB, 0xBB, 0xFD, 0xB8, 0xFC, 0xD0, 0xC2];
        let decoded = decode_cmd_output(&gbk);
        assert!(
            !decoded.contains('\u{FFFD}'),
            "should never contain replacement char: {}",
            decoded
        );
        // On Simplified Chinese Windows (CP936), this decodes directly to "累积更新".
        // On other system code pages (e.g. English CI runners using CP1252), decode_cmd_output
        // follows CP_ACP by design, so only assert the exact text when the host ACP is 936.
        if unsafe { GetACP() } == 936 {
            assert_eq!(decoded, "累积更新");
        }
    }
}
