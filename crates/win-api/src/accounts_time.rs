use crate::reg::{
    Hive, broadcast_setting_change, decode_cmd_output, delete_value, enum_string_values,
    enum_subkeys, hidden_cmd, read_binary, read_dword, read_string, resolve_mui_string,
    write_dword, write_string,
};
use anyhow::{Result, anyhow};
use windows::Win32::NetworkManagement::NetManagement::{
    FILTER_NORMAL_ACCOUNT, MAX_PREFERRED_LENGTH, NetApiBufferFree, NetUserEnum,
    UF_ACCOUNTDISABLE, USER_INFO_1, USER_PRIV_ADMIN, USER_PRIV_GUEST,
};
use windows::core::PCWSTR;

const TIMEZONE_KEY: &str = r"SYSTEM\CurrentControlSet\Control\TimeZoneInformation";
const TIMEZONES_DB: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Time Zones";
const KBD_LAYOUTS_DB: &str = r"SYSTEM\CurrentControlSet\Control\Keyboard Layouts";
const KBD_PRELOAD_KEY: &str = r"Keyboard Layout\Preload";
const SPELL_KEY: &str = r"Software\Microsoft\TabletTip\1.7";
const INPUT_KEY: &str = r"Software\Microsoft\Input\Settings";
const INTL_KEY: &str = r"Control Panel\International";
const MSA_ID_KEY: &str = r"Software\Microsoft\IdentityCRL\UserExtendedProperties";

#[derive(Debug, Clone)]
pub struct LocalUserInfo {
    pub name: String,
    pub role: &'static str,
    pub is_admin: bool,
    pub is_builtin_protected: bool,
    pub enabled: bool,
}

#[derive(Debug, Clone)]
pub struct MicrosoftAccountInfo {
    pub connected: bool,
    pub email: String,
}

#[derive(Debug, Clone)]
pub struct TimezoneOption {
    pub key_name: String,
    pub display_name: String,
    /// UTC offset in minutes (e.g. +480 for UTC+08:00, -480 for UTC-08:00)
    pub utc_offset_mins: i32,
}

#[derive(Debug, Clone)]
pub struct KeyboardLayoutOption {
    pub klid: String,
    pub display_name: String,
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

fn is_protected_system_account(name: &str) -> bool {
    matches!(
        name.to_lowercase().as_str(),
        "administrator" | "defaultaccount" | "guest" | "wdagutilityaccount" | "wsiaccount"
    )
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
                let is_admin = u.usri1_priv == USER_PRIV_ADMIN;
                let role = if is_admin {
                    "管理员"
                } else if u.usri1_priv == USER_PRIV_GUEST {
                    "来宾"
                } else {
                    "标准用户"
                };
                let enabled = (u.usri1_flags & UF_ACCOUNTDISABLE).0 == 0;
                if !name.is_empty() {
                    let is_builtin_protected = is_protected_system_account(&name);
                    users.push(LocalUserInfo {
                        name,
                        role,
                        is_admin,
                        is_builtin_protected,
                        enabled,
                    });
                }
            }
            let _ = NetApiBufferFree(Some(buf as *const _));
        }
    }
    users
}

pub fn query_microsoft_account() -> MicrosoftAccountInfo {
    let subs = enum_subkeys(Hive::Hkcu, MSA_ID_KEY);
    if let Some(email) = subs.into_iter().find(|s| s.contains('@')) {
        return MicrosoftAccountInfo {
            connected: true,
            email,
        };
    }
    if let Some(email) = read_string(
        Hive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\AccountPicture",
        "SourceId",
    ) {
        if email.contains('@') {
            return MicrosoftAccountInfo {
                connected: true,
                email,
            };
        }
    }
    MicrosoftAccountInfo {
        connected: false,
        email: String::new(),
    }
}

fn resolve_administrators_group_name() -> String {
    let out = hidden_cmd("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; (New-Object System.Security.Principal.SecurityIdentifier('S-1-5-32-544')).Translate([System.Security.Principal.NTAccount]).Value.Split('\\')[-1]",
        ])
        .output();
    if let Ok(o) = out {
        if o.status.success() {
            let s = decode_cmd_output(&o.stdout).trim().to_string();
            if !s.is_empty() {
                return s;
            }
        }
    }
    "Administrators".to_string()
}

pub fn create_local_user_with_role(username: &str, password: &str, is_admin: bool) -> Result<String> {
    let u = username.trim();
    if u.is_empty() {
        return Err(anyhow!(
            "{}",
            rws_core::t_cur("用户名不能为空", "使用者名稱不可為空", "Username cannot be empty")
        ));
    }
    let out = hidden_cmd("net")
        .args(["user", u, password, "/add"])
        .output()?;
    if !out.status.success() {
        let code = out.status.code().unwrap_or(5) as u32;
        let err_msg = decode_cmd_output(&out.stderr);
        let detail = err_msg.trim();
        if detail.is_empty() {
            return Err(anyhow!(
                "{}",
                rws_core::t_cur_owned(
                    format!("创建用户失败（错误代码：0x{:08X}），请以管理员身份运行或联系管理员处理", code),
                    format!("建立使用者失敗（錯誤代碼：0x{:08X}），請以系統管理員身分執行或聯絡管理員處理", code),
                    format!("Failed to create user (0x{:08X}). Please run as Administrator", code),
                )
            ));
        }
        return Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("创建用户失败：{}", detail),
                format!("建立使用者失敗：{}", detail),
                format!("Failed to create user: {}", detail),
            )
        ));
    }

    if is_admin {
        let grp = resolve_administrators_group_name();
        let g_out = hidden_cmd("net")
            .args(["localgroup", &grp, u, "/add"])
            .output()?;
        if !g_out.status.success() {
            return Ok(rws_core::t_cur_owned(
                format!("已创建本地账户「{}」，但授予管理员权限失败（请以管理员身份运行）", u),
                format!("已建立本機帳戶「{}」，但授予系統管理員權限失敗（請以系統管理員身分執行）", u),
                format!("Created local account \"{}\", but failed to grant Administrator rights (run as Administrator)", u),
            ));
        }
        return Ok(rws_core::t_cur_owned(
            format!("已创建管理员本地账户「{}」", u),
            format!("已建立系統管理員本機帳戶「{}」", u),
            format!("Created administrator local account \"{}\"", u),
        ));
    }

    Ok(rws_core::t_cur_owned(
        format!("已创建标准本地账户「{}」", u),
        format!("已建立標準本機帳戶「{}」", u),
        format!("Created standard local account \"{}\"", u),
    ))
}

pub fn set_local_user_enabled(username: &str, enabled: bool) -> Result<String> {
    let flag = if enabled { "/active:yes" } else { "/active:no" };
    let out = hidden_cmd("net").args(["user", username, flag]).output()?;
    if out.status.success() {
        Ok(rws_core::t_cur_owned(
            format!("账户「{}」已{}", username, if enabled { "启用" } else { "停用" }),
            format!("帳戶「{}」已{}", username, if enabled { "啟用" } else { "停用" }),
            format!("Account \"{}\" {}", username, if enabled { "enabled" } else { "disabled" }),
        ))
    } else {
        let code = out.status.code().unwrap_or(5) as u32;
        Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("修改账户状态失败（错误代码：0x{:08X}），请以管理员身份运行或联系管理员处理", code),
                format!("修改帳戶狀態失敗（錯誤代碼：0x{:08X}），請以系統管理員身分執行或聯絡管理員處理", code),
                format!("Failed to update account status (0x{:08X}). Please run as Administrator", code),
            )
        ))
    }
}

pub fn set_local_user_admin(username: &str, make_admin: bool) -> Result<String> {
    let grp = resolve_administrators_group_name();
    let op = if make_admin { "/add" } else { "/delete" };
    let out = hidden_cmd("net")
        .args(["localgroup", &grp, username, op])
        .output()?;
    if out.status.success() {
        Ok(rws_core::t_cur_owned(
            format!("已将账户「{}」设为{}", username, if make_admin { "管理员" } else { "标准用户" }),
            format!("已將帳戶「{}」設為{}", username, if make_admin { "系統管理員" } else { "標準使用者" }),
            format!("Set account \"{}\" as {}", username, if make_admin { "Administrator" } else { "Standard User" }),
        ))
    } else {
        let code = out.status.code().unwrap_or(5) as u32;
        Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("更改账户类型失败（错误代码：0x{:08X}），请以管理员身份运行或联系管理员处理", code),
                format!("變更帳戶類型失敗（錯誤代碼：0x{:08X}），請以系統管理員身分執行或聯絡管理員處理", code),
                format!("Failed to change account type (0x{:08X}). Please run as Administrator", code),
            )
        ))
    }
}

pub fn delete_local_user(username: &str) -> Result<String> {
    if is_protected_system_account(username) {
        return Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("系统内置账户「{}」受保护，不允许删除", username),
                format!("系統內建帳戶「{}」受保護，不允許刪除", username),
                format!("Built-in account \"{}\" is protected and cannot be deleted", username),
            )
        ));
    }
    let out = hidden_cmd("net")
        .args(["user", username, "/delete"])
        .output()?;
    if out.status.success() {
        Ok(rws_core::t_cur_owned(
            format!("已删除本地账户「{}」", username),
            format!("已刪除本機帳戶「{}」", username),
            format!("Deleted local account \"{}\"", username),
        ))
    } else {
        let code = out.status.code().unwrap_or(5) as u32;
        Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("删除账户失败（错误代码：0x{:08X}），请以管理员身份运行或联系管理员处理", code),
                format!("刪除帳戶失敗（錯誤代碼：0x{:08X}），請以系統管理員身分執行或聯絡管理員處理", code),
                format!("Failed to delete account (0x{:08X}). Please run as Administrator", code),
            )
        ))
    }
}

pub fn query_all_timezones() -> Vec<TimezoneOption> {
    let mut list = Vec::new();
    for key_name in enum_subkeys(Hive::Hklm, TIMEZONES_DB) {
        let full = format!("{}\\{}", TIMEZONES_DB, key_name);
        let raw_disp = read_string(Hive::Hklm, &full, "MUI_Display")
            .or_else(|| read_string(Hive::Hklm, &full, "Display"))
            .unwrap_or_else(|| key_name.clone());
        let display_name = resolve_mui_string(&raw_disp);
        let bias = read_binary(Hive::Hklm, &full, "TZI")
            .and_then(|b| {
                if b.len() >= 4 {
                    Some(i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                } else {
                    None
                }
            })
            .unwrap_or(0);
        // Windows TZI.Bias is UTC - local (so UTC+8 has Bias = -480)
        list.push(TimezoneOption {
            key_name,
            display_name,
            utc_offset_mins: -bias,
        });
    }
    list.sort_by(|a, b| {
        a.utc_offset_mins
            .cmp(&b.utc_offset_mins)
            .then_with(|| a.display_name.cmp(&b.display_name))
    });
    list
}

pub fn query_time_language() -> TimeLanguageState {
    let timezone_key = read_string(Hive::Hklm, TIMEZONE_KEY, "TimeZoneKeyName")
        .unwrap_or_else(|| "China Standard Time".into());

    // Prefer full localized Display name from Time Zones DB (e.g. "(UTC+08:00) 北京，重庆...")
    let tz_sub = format!("{}\\{}", TIMEZONES_DB, timezone_key);
    let raw_disp = read_string(Hive::Hklm, &tz_sub, "MUI_Display")
        .or_else(|| read_string(Hive::Hklm, &tz_sub, "Display"))
        .or_else(|| read_string(Hive::Hklm, TIMEZONE_KEY, "StandardName"))
        .unwrap_or_else(|| timezone_key.clone());
    let timezone_display = resolve_mui_string(&raw_disp);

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
    let out = hidden_cmd("tzutil").args(["/s", tz_key]).output()?;
    if out.status.success() {
        Ok(())
    } else {
        let code = out.status.code().unwrap_or(1) as u32;
        Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("切换时区失败（错误代码：0x{:08X}），请以管理员身份运行或联系管理员处理", code),
                format!("切換時區失敗（錯誤代碼：0x{:08X}），請以系統管理員身分執行或聯絡管理員處理", code),
                format!("Failed to change time zone (0x{:08X}). Please run as Administrator", code),
            )
        ))
    }
}

pub fn resolve_klid_name(klid: &str) -> String {
    let norm = klid.trim();
    let sub = format!("{}\\{}", KBD_LAYOUTS_DB, norm);
    if let Some(raw) = read_string(Hive::Hklm, &sub, "Layout Display Name") {
        let resolved = resolve_mui_string(&raw);
        if !resolved.starts_with('@') && !resolved.is_empty() {
            return resolved;
        }
    }
    if let Some(txt) = read_string(Hive::Hklm, &sub, "Layout Text") {
        if !txt.trim().is_empty() {
            return txt;
        }
    }
    match norm.to_lowercase().as_str() {
        "00000804" => "中文（简体，中国）".into(),
        "00000409" => "英语（美国）".into(),
        "00000404" => "中文（繁体，台湾）".into(),
        "00000411" => "日语".into(),
        "00000412" => "韩语".into(),
        _ => format!("键盘布局 {}", norm),
    }
}

pub fn query_all_keyboard_layouts() -> Vec<KeyboardLayoutOption> {
    let mut out = Vec::new();
    for klid in enum_subkeys(Hive::Hklm, KBD_LAYOUTS_DB) {
        let display_name = resolve_klid_name(&klid);
        out.push(KeyboardLayoutOption { klid, display_name });
    }
    out.sort_by(|a, b| a.display_name.to_lowercase().cmp(&b.display_name.to_lowercase()));
    out
}

pub fn query_active_keyboard_layouts() -> Vec<(String, String, String)> {
    let mut pairs = enum_string_values(Hive::Hkcu, KBD_PRELOAD_KEY);
    pairs.sort_by_key(|(ord, _)| ord.parse::<u32>().unwrap_or(999));
    pairs
        .into_iter()
        .map(|(ord, klid)| {
            let name = resolve_klid_name(&klid);
            (ord, klid, name)
        })
        .collect()
}

pub fn add_keyboard_layout(klid: &str) -> Result<()> {
    let existing = query_active_keyboard_layouts();
    if existing.iter().any(|(_, k, _)| k.eq_ignore_ascii_case(klid)) {
        return Ok(());
    }
    let next_idx = existing.len() + 1;
    write_string(Hive::Hkcu, KBD_PRELOAD_KEY, &next_idx.to_string(), klid)?;
    broadcast_setting_change("intl");
    Ok(())
}

pub fn set_primary_keyboard_layout(klid: &str) -> Result<()> {
    let existing = query_active_keyboard_layouts();
    let mut reordered: Vec<String> = vec![klid.to_string()];
    for (_, k, _) in &existing {
        if !k.eq_ignore_ascii_case(klid) {
            reordered.push(k.clone());
        }
    }
    for (ord, _, _) in &existing {
        let _ = delete_value(Hive::Hkcu, KBD_PRELOAD_KEY, ord);
    }
    for (i, k) in reordered.iter().enumerate() {
        write_string(Hive::Hkcu, KBD_PRELOAD_KEY, &(i + 1).to_string(), k)?;
    }
    broadcast_setting_change("intl");
    Ok(())
}

pub fn remove_keyboard_layout(klid: &str) -> Result<()> {
    let existing = query_active_keyboard_layouts();
    if existing.len() <= 1 {
        return Err(anyhow!(
            "{}",
            rws_core::t_cur(
                "系统至少需要保留一个键盘布局",
                "系統至少需要保留一個鍵盤配置",
                "At least one keyboard layout must remain installed",
            )
        ));
    }
    let kept: Vec<String> = existing
        .iter()
        .filter(|(_, k, _)| !k.eq_ignore_ascii_case(klid))
        .map(|(_, k, _)| k.clone())
        .collect();
    for (ord, _, _) in &existing {
        let _ = delete_value(Hive::Hkcu, KBD_PRELOAD_KEY, ord);
    }
    for (i, k) in kept.iter().enumerate() {
        write_string(Hive::Hkcu, KBD_PRELOAD_KEY, &(i + 1).to_string(), k)?;
    }
    broadcast_setting_change("intl");
    Ok(())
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

/// Directly opens the Windows native Microsoft Account Sign-In / Account Picker popup dialog
/// anchored over our own window HWND via WinRT WAM (`IWebAuthenticationCoreManagerInterop`,
/// deadlock-free on MTA across both Windows 10 & Windows 11) WITHOUT ever jumping back to stock `SystemSettings.exe`.
pub fn launch_microsoft_account_dialog(already_connected: bool) -> Result<()> {
    use windows::Security::Authentication::Web::Core::{
        WebAuthenticationCoreManager, WebTokenRequest, WebTokenRequestPromptType,
        WebTokenRequestResult,
    };
    use windows::UI::ApplicationSettings::AccountsSettingsPane;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::WinRT::{
        IAccountsSettingsPaneInterop, IWebAuthenticationCoreManagerInterop,
        RO_INIT_MULTITHREADED, RoInitialize,
    };
    use windows::core::{HSTRING, IInspectable, Interface};
    use windows_future::{IAsyncAction, IAsyncOperation};

    let hwnd = crate::reg::find_current_process_main_hwnd();
    if hwnd.0.is_null() {
        return Err(anyhow!(
            "{}",
            rws_core::t_cur(
                "未找到当前主窗口句柄，无法弹出微软账户登录窗口",
                "找不到目前主視窗控制代碼，無法彈出 Microsoft 帳戶登入視窗",
                "Main window handle not found; cannot show Microsoft Account sign-in dialog",
            )
        ));
    }

    let hwnd_raw = hwnd.0 as isize;
    let (tx, rx) = std::sync::mpsc::channel::<Result<()>>();
    std::thread::spawn(move || {
        let res: Result<()> = (|| unsafe {
            let _ = RoInitialize(RO_INIT_MULTITHREADED);
            let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);

            // Primary path: Windows Web Account Manager (WAM) native Microsoft Account sign-in modal!
            // Always use ForceAuthentication + prompt=select_account so Windows visibly pops up the
            // interactive Microsoft Account sign-in / account chooser dialog right over our HWND.
            if let Ok(wam) = windows::core::factory::<
                WebAuthenticationCoreManager,
                IWebAuthenticationCoreManagerInterop,
            >() {
                let candidates: &[(&str, &str, &str)] = &[
                    (
                        "organizations",
                        "openid profile",
                        "04b07795-8ddb-461a-bbee-02f9e1bf7b46",
                    ),
                    (
                        "consumers",
                        "openid profile",
                        "04b07795-8ddb-461a-bbee-02f9e1bf7b46",
                    ),
                ];
                for &(authority, scope, client_id) in candidates {
                    if let Ok(op_prov) =
                        WebAuthenticationCoreManager::FindAccountProviderWithAuthorityAsync(
                            &HSTRING::from("https://login.microsoft.com"),
                            &HSTRING::from(authority),
                        )
                    {
                        if let Ok(provider) = op_prov.get() {
                            if let Ok(req) = WebTokenRequest::CreateWithPromptType(
                                &provider,
                                &HSTRING::from(scope),
                                &HSTRING::from(client_id),
                                WebTokenRequestPromptType::ForceAuthentication,
                            ) {
                                if let Ok(props) = req.Properties() {
                                    let _ = props.Insert(
                                        &HSTRING::from("prompt"),
                                        &HSTRING::from("select_account"),
                                    );
                                }
                                if let Ok(insp) = req.cast::<IInspectable>() {
                                    if let Ok(op_tok) = wam.RequestTokenForWindowAsync::<
                                        &IInspectable,
                                        IAsyncOperation<WebTokenRequestResult>,
                                    >(hwnd, &insp)
                                    {
                                        // Give WAM a moment to validate parameters; if it stays Started (0),
                                        // the native Windows sign-in modal is visibly open for the user!
                                        std::thread::sleep(std::time::Duration::from_millis(350));
                                        let st = op_tok.Status().ok();
                                        let still_open = st == Some(windows_future::AsyncStatus::Started);
                                        if still_open {
                                            let _ = tx.send(Ok(()));
                                            let _ = op_tok.get();
                                            return Ok(());
                                        }
                                        // If it completed immediately with Success (e.g. user clicked fast), also succeed
                                        if let Ok(tr) = op_tok.get() {
                                            if tr.ResponseStatus().ok().map(|s| s.0) == Some(0) {
                                                let _ = tx.send(Ok(()));
                                                return Ok(());
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Fallback path: AccountsSettingsPane anchored over our own Win32 HWND
            let interop: IAccountsSettingsPaneInterop =
                windows::core::factory::<AccountsSettingsPane, IAccountsSettingsPaneInterop>()
                    .map_err(|e| {
                        anyhow!(
                            "{}",
                            crate::reg::format_windows_err(
                                rws_core::t_cur("初始化微软账户窗口", "初始化 Microsoft 帳戶視窗", "Initialize Microsoft Account dialog"),
                                &e
                            )
                        )
                    })?;

            let action: IAsyncAction = if already_connected {
                interop.ShowManageAccountsForWindowAsync(hwnd)
            } else {
                interop.ShowAddAccountForWindowAsync(hwnd)
            }
            .map_err(|e| {
                anyhow!(
                    "{}",
                    crate::reg::format_windows_err(
                        rws_core::t_cur("弹出微软账户登录窗口", "彈出 Microsoft 帳戶登入視窗", "Open Microsoft Account sign-in dialog"),
                        &e
                    )
                )
            })?;

            let _ = tx.send(Ok(()));
            let _ = action.get();
            Ok(())
        })();
        let _ = tx.send(res);
    });

    match rx.recv_timeout(std::time::Duration::from_millis(2500)) {
        Ok(r) => r,
        Err(_) => Ok(()),
    }
}

pub fn query_auto_time_sync() -> bool {
    read_dword(Hive::Hklm, r"SYSTEM\CurrentControlSet\Services\W32Time", "Start").unwrap_or(3) != 4
}

pub fn set_auto_time_sync(enabled: bool) -> Result<()> {
    let start_mode = if enabled { "auto" } else { "disabled" };
    let out = hidden_cmd("sc")
        .args(["config", "w32time", "start=", start_mode])
        .output()?;
    if !out.status.success() {
        let code = out.status.code().unwrap_or(5) as u32;
        return Err(anyhow!(
            "{}",
            crate::reg::format_win_error(
                rws_core::t_cur("修改自动时间同步", "修改自動時間同步", "Update automatic time sync"),
                code
            )
        ));
    }
    if enabled {
        let _ = hidden_cmd("sc").args(["start", "w32time"]).output();
    } else {
        let _ = hidden_cmd("sc").args(["stop", "w32time"]).output();
    }
    Ok(())
}

/// Sets the system local date and time via Win32 `SetLocalTime` (requires Administrator privilege).
pub fn set_system_local_datetime(year: u16, month: u16, day: u16, hour: u16, minute: u16) -> Result<()> {
    use windows::Win32::Foundation::SYSTEMTIME;
    use windows::Win32::System::SystemInformation::SetLocalTime;

    let st = SYSTEMTIME {
        wYear: year,
        wMonth: month,
        wDay: day,
        wHour: hour.min(23),
        wMinute: minute.min(59),
        wSecond: 0,
        wMilliseconds: 0,
        wDayOfWeek: 0,
    };
    unsafe {
        SetLocalTime(&st).map_err(|e| {
            anyhow!(
                "{}",
                crate::reg::format_windows_err(
                    rws_core::t_cur("设置系统日期时间", "設定系統日期時間", "Set system date & time"),
                    &e
                )
            )
        })
    }
}
