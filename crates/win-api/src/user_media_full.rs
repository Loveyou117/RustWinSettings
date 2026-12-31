use crate::reg::{
    Hive, broadcast_setting_change, decode_cmd_output, hidden_cmd, read_dword, read_string,
    write_dword, write_string,
};
use anyhow::{Result, anyhow};
use std::path::Path;
use windows::Win32::Globalization::{GEOCLASS_NATION, GetUserGeoID, SetUserGeoID};
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_GETSOUNDSENTRY, SPI_SETCURSORS, SPI_SETSOUNDSENTRY, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE,
    SystemParametersInfoW,
};

// ============================================================================
// 34–36. Accounts: Change Password, Change Avatar, Windows Hello & Work/School
// ============================================================================

#[derive(Debug, Clone)]
pub struct SignInOptionsState {
    pub auto_logon_enabled: bool,
    pub hello_pin_configured: bool,
    pub passwordless_hello_only: bool,
    pub wakeup_require_signin: bool,
    pub work_school_joined: String,
    pub avatar_path: String,
}

pub fn change_local_user_password(username: &str, new_password: &str) -> Result<String> {
    let out = hidden_cmd("net")
        .args(["user", username.trim(), new_password])
        .output()?;
    if out.status.success() {
        Ok(rws_core::t_cur_owned(
            format!("已更新本地账户「{}」的登录密码", username),
            format!("已更新本機帳戶「{}」的登入密碼", username),
            format!("Updated password for local account \"{}\"", username),
        ))
    } else {
        let code = out.status.code().unwrap_or(5) as u32;
        Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("修改账户密码失败（错误代码：0x{:08X}），请以管理员身份运行", code),
                format!("修改帳戶密碼失敗（錯誤代碼：0x{:08X}），請以系統管理員身分執行", code),
                format!("Failed to change password (0x{:08X}). Please run as Administrator", code),
            )
        ))
    }
}

pub fn set_user_account_picture(image_path: &str) -> Result<()> {
    let p = Path::new(image_path.trim());
    if !p.exists() {
        return Err(anyhow!(
            "{}",
            rws_core::t_cur("所选头像图片不存在", "所選頭像圖片不存在", "Selected avatar image does not exist")
        ));
    }
    let appdata = std::env::var_os("APPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_default();
    let pic_dir = appdata.join(r"Microsoft\Windows\AccountPictures");
    std::fs::create_dir_all(&pic_dir)?;
    let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("png");
    let dst = pic_dir.join(format!("rws-avatar.{}", ext));
    std::fs::copy(p, &dst)?;
    let dst_s = dst.to_string_lossy().to_string();

    write_string(
        Hive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\AccountPicture",
        "SourceId",
        &dst_s,
    )?;
    // Also register in HKLM AccountPicture\Users\<SID> if elevated
    let out = hidden_cmd("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &format!(
                "$sid=[System.Security.Principal.WindowsIdentity]::GetCurrent().User.Value; $k=\"HKLM:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\AccountPicture\\Users\\$sid\"; New-Item -Path $k -Force -ErrorAction SilentlyContinue | Out-Null; foreach($s in 32,40,48,64,96,192,208,240,424,448,1080){{ Set-ItemProperty -Path $k -Name \"Image$s\" -Value '{}' -ErrorAction SilentlyContinue }}",
                dst_s.replace('\'', "''")
            ),
        ])
        .output();
    let _ = out;
    broadcast_setting_change("AccountPicture");
    Ok(())
}

pub fn query_signin_options() -> SignInOptionsState {
    let auto_logon_enabled = read_string(
        Hive::Hklm,
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon",
        "AutoAdminLogon",
    )
    .map(|v| v == "1")
    .unwrap_or(false);

    let hello_pin_configured = read_dword(
        Hive::Hklm,
        r"SOFTWARE\Policies\Microsoft\PassportForWork",
        "Enabled",
    )
    .unwrap_or(1)
        != 0
        && Path::new(r"C:\Windows\ServiceProfiles\LocalService\AppData\Local\Microsoft\Ngc").exists();

    let work_school_joined = read_string(
        Hive::Hklm,
        r"SYSTEM\CurrentControlSet\Control\CloudDomainJoin\JoinInfo",
        "UserEmail",
    )
    .unwrap_or_default();

    let avatar_path = read_string(
        Hive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\AccountPicture",
        "SourceId",
    )
    .unwrap_or_default();

    let passwordless_hello_only = read_dword(
        Hive::Hklm,
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\PasswordLess\Device",
        "DevicePasswordLessBuildVersion",
    )
    .unwrap_or(0)
        >= 2;

    let wakeup_require_signin = read_string(
        Hive::Hkcu,
        r"Control Panel\Desktop",
        "DelayLockInterval",
    )
    .is_some()
        || read_string(Hive::Hkcu, r"Control Panel\Desktop", "ScreenSaverIsSecure")
            .map(|v| v == "1")
            .unwrap_or(true);

    SignInOptionsState {
        auto_logon_enabled,
        hello_pin_configured,
        passwordless_hello_only,
        wakeup_require_signin,
        work_school_joined,
        avatar_path,
    }
}

pub fn set_passwordless_hello_only(enabled: bool) -> Result<()> {
    write_dword(
        Hive::Hklm,
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\PasswordLess\Device",
        "DevicePasswordLessBuildVersion",
        if enabled { 2 } else { 0 },
    )
}

pub fn set_wakeup_signin_required(required: bool) -> Result<()> {
    let val = if required { "1" } else { "0" };
    write_string(Hive::Hkcu, r"Control Panel\Desktop", "ScreenSaverIsSecure", val)?;
    // Also update power scheme CONSOLELOCK (SUB_NONE / 0e796bdb-100d-47d6-a2d5-f7d2daa51f51)
    let v_str = if required { "1" } else { "0" };
    let _ = hidden_cmd("powercfg")
        .args(["/SETACVALUEINDEX", "SCHEME_CURRENT", "SUB_NONE", "CONSOLELOCK", v_str])
        .output();
    let _ = hidden_cmd("powercfg")
        .args(["/SETDCVALUEINDEX", "SCHEME_CURRENT", "SUB_NONE", "CONSOLELOCK", v_str])
        .output();
    let _ = hidden_cmd("powercfg").args(["/SETACTIVE", "SCHEME_CURRENT"]).output();
    Ok(())
}

pub fn launch_netplwiz() -> Result<()> {
    if crate::reg::is_current_process_elevated() {
        crate::reg::shell_execute_open("netplwiz.exe", None)
    } else {
        crate::reg::shell_execute_runas("netplwiz.exe", None)
    }
}

/// Opens Windows's native Sign-in Options / Windows Hello PIN setup directly via
/// `IApplicationActivationManager` (bypassing any `ms-settings:` protocol override!).
pub fn launch_windows_hello_pin_setup() -> Result<()> {
    crate::pers_apps_full::open_native_settings_page("page=SettingsPageSignInOptions")
}

// ============================================================================
// 37–39. Time & Language: Auto Timezone, Auto DST, Custom NTP, Region/Country
// ============================================================================

#[derive(Debug, Clone)]
pub struct TimeLangExtrasState {
    pub auto_timezone: bool,
    pub auto_dst: bool,
    pub ntp_server: String,
    pub country_geo_id: i32,
    pub installed_ui_langs: Vec<String>,
}

const TZ_KEY: &str = r"SYSTEM\CurrentControlSet\Control\TimeZoneInformation";
const NTP_KEY: &str = r"SYSTEM\CurrentControlSet\Services\W32Time\Parameters";

pub fn query_time_lang_extras() -> TimeLangExtrasState {
    let auto_timezone =
        read_dword(Hive::Hklm, r"SYSTEM\CurrentControlSet\Services\tzautoupdate", "Start")
            .unwrap_or(4)
            != 4;
    let auto_dst = read_dword(Hive::Hklm, TZ_KEY, "DynamicDaylightTimeDisabled").unwrap_or(0) == 0;
    let ntp_server = read_string(Hive::Hklm, NTP_KEY, "NtpServer")
        .map(|s| s.split(',').next().unwrap_or(&s).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "time.windows.com".into());
    let country_geo_id = unsafe { GetUserGeoID(GEOCLASS_NATION) };
    let installed_ui_langs = read_string(
        Hive::Hkcu,
        r"Control Panel\Desktop\MuiCached",
        "MachinePreferredUILanguages",
    )
    .map(|s| vec![s])
    .unwrap_or_else(|| {
        vec![
            read_string(Hive::Hkcu, r"Control Panel\International", "LocaleName")
                .unwrap_or_else(|| "zh-CN".into()),
        ]
    });

    TimeLangExtrasState {
        auto_timezone,
        auto_dst,
        ntp_server,
        country_geo_id,
        installed_ui_langs,
    }
}

pub fn set_auto_timezone(enabled: bool) -> Result<()> {
    write_dword(
        Hive::Hklm,
        r"SYSTEM\CurrentControlSet\Services\tzautoupdate",
        "Start",
        if enabled { 3 } else { 4 },
    )
}

pub fn set_auto_dst(enabled: bool) -> Result<()> {
    write_dword(
        Hive::Hklm,
        TZ_KEY,
        "DynamicDaylightTimeDisabled",
        if enabled { 0 } else { 1 },
    )?;
    broadcast_setting_change("TimeZone");
    Ok(())
}

pub fn set_ntp_server(server: &str) -> Result<()> {
    let s = server.trim();
    write_string(Hive::Hklm, NTP_KEY, "NtpServer", &format!("{},0x9", s))?;
    let out = hidden_cmd("w32tm")
        .args([
            "/config",
            &format!("/manualpeerlist:{},0x9", s),
            "/syncfromflags:manual",
            "/update",
        ])
        .output()?;
    if out.status.success() {
        let _ = hidden_cmd("w32tm").args(["/resync", "/nowait"]).output();
        Ok(())
    } else {
        Err(anyhow!(
            "{}",
            rws_core::t_cur(
                "已保存 NTP 服务器配置，请确保 Windows Time 服务已启动",
                "已儲存 NTP 伺服器設定，請確認 Windows Time 服務已啟動",
                "NTP server saved; ensure Windows Time service is running",
            )
        ))
    }
}

pub fn set_country_geo_id(geo_id: i32) -> Result<()> {
    let ok = unsafe { SetUserGeoID(geo_id).is_ok() };
    if ok {
        broadcast_setting_change("intl");
        Ok(())
    } else {
        Err(anyhow!(
            "{}",
            rws_core::t_cur("设置国家或地区失败", "設定國家或地區失敗", "Failed to set country or region")
        ))
    }
}

pub fn set_regional_format(locale: &str) -> Result<()> {
    write_string(Hive::Hkcu, r"Control Panel\International", "LocaleName", locale.trim())?;
    broadcast_setting_change("intl");
    Ok(())
}

pub fn install_windows_language_pack(tag: &str) -> Result<String> {
    let out = hidden_cmd("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &format!(
                "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; $l=Get-WinUserLanguageList; if(-not ($l | Where-Object {{ $_.LanguageTag -eq '{}' }})){{ $l.Add('{}'); Set-WinUserLanguageList $l -Force }}",
                tag.replace('\'', "''"),
                tag.replace('\'', "''")
            ),
        ])
        .output()?;
    if out.status.success() {
        Ok(rws_core::t_cur_owned(
            format!("已添加系统语言「{}」至首选语言列表", tag),
            format!("已新增系統語言「{}」至慣用語言清單", tag),
            format!("Added \"{}\" to Windows preferred language list", tag),
        ))
    } else {
        Err(anyhow!(
            "{}",
            rws_core::t_cur("添加 Windows 语言失败", "新增 Windows 語言失敗", "Failed to add Windows language")
        ))
    }
}

// ============================================================================
// 40–41. Gaming Extras: Windowed Game Opt, Auto HDR, Capture Folder/Duration/Bitrate, Xbox Net
// ============================================================================

#[derive(Debug, Clone)]
pub struct GamingExtrasState {
    pub windowed_game_opt: bool,
    pub auto_hdr: bool,
    pub capture_folder: String,
    pub max_record_mins: u32,
    pub audio_bitrate_kbps: u32,
}

const DX_GLOBAL_KEY: &str = r"Software\Microsoft\DirectX\UserGpuPreferences";
const GAMEDVR_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\GameDVR";
const SHELL_FOLDERS_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders";
const CAPTURES_GUID: &str = "{EDC0FE71-98D8-4F4A-B920-C8DC133CB165}";

pub fn query_gaming_extras() -> GamingExtrasState {
    let dx = read_string(Hive::Hkcu, DX_GLOBAL_KEY, "DirectXUserGlobalSettings").unwrap_or_default();
    let windowed_game_opt = dx.contains("SwapEffectUpgradeEnable=1");
    let auto_hdr = dx.contains("AutoHDREnable=1");

    let capture_folder = read_string(Hive::Hkcu, SHELL_FOLDERS_KEY, CAPTURES_GUID)
        .unwrap_or_else(|| r"%USERPROFILE%\Videos\Captures".into());
    let max_secs = read_dword(Hive::Hkcu, GAMEDVR_KEY, "MaximumRecordLength").unwrap_or(7200);
    let max_record_mins = (max_secs / 60).max(30);
    let audio_bitrate_kbps = read_dword(Hive::Hkcu, GAMEDVR_KEY, "AudioEncodingBitrate")
        .unwrap_or(128_000)
        / 1000;

    GamingExtrasState {
        windowed_game_opt,
        auto_hdr,
        capture_folder,
        max_record_mins,
        audio_bitrate_kbps: audio_bitrate_kbps.clamp(96, 192),
    }
}

fn update_dx_global_token(token: &str, enabled: bool) -> Result<()> {
    let cur = read_string(Hive::Hkcu, DX_GLOBAL_KEY, "DirectXUserGlobalSettings").unwrap_or_default();
    let mut parts: Vec<String> = cur
        .split(';')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && !s.starts_with(&format!("{}=", token)))
        .collect();
    parts.push(format!("{}={}", token, if enabled { 1 } else { 0 }));
    let joined = format!("{};", parts.join(";"));
    write_string(Hive::Hkcu, DX_GLOBAL_KEY, "DirectXUserGlobalSettings", &joined)
}

pub fn set_windowed_game_opt(enabled: bool) -> Result<()> {
    update_dx_global_token("SwapEffectUpgradeEnable", enabled)
}

pub fn set_auto_hdr(enabled: bool) -> Result<()> {
    update_dx_global_token("AutoHDREnable", enabled)
}

pub fn set_gamedvr_capture_folder(folder: &str) -> Result<()> {
    let f = folder.trim();
    if f.is_empty() {
        return Err(anyhow!(
            "{}",
            rws_core::t_cur("录屏保存目录不能为空", "錄影儲存目錄不能為空", "Captures folder cannot be empty")
        ));
    }
    write_string(Hive::Hkcu, SHELL_FOLDERS_KEY, CAPTURES_GUID, f)
}

pub fn set_gamedvr_max_duration(mins: u32) -> Result<()> {
    write_dword(Hive::Hkcu, GAMEDVR_KEY, "MaximumRecordLength", mins.clamp(30, 240) * 60)
}

pub fn set_gamedvr_audio_bitrate(kbps: u32) -> Result<()> {
    write_dword(Hive::Hkcu, GAMEDVR_KEY, "AudioEncodingBitrate", kbps.clamp(96, 192) * 1000)
}

pub fn test_xbox_network() -> String {
    let teredo = hidden_cmd("netsh")
        .args(["interface", "teredo", "show", "state"])
        .output()
        .map(|o| decode_cmd_output(&o.stdout))
        .unwrap_or_default();
    let reachable = std::net::TcpStream::connect_timeout(
        &"20.112.250.133:443".parse().unwrap(),
        std::time::Duration::from_secs(3),
    )
    .is_ok();
    let teredo_ok = !teredo.to_lowercase().contains("offline");
    rws_core::t_cur_owned(
        format!(
            "Xbox Live 连通性：{} · Teredo NAT 状态：{}",
            if reachable { "正常" } else { "超时" },
            if teredo_ok { "已就绪" } else { "离线" }
        ),
        format!(
            "Xbox Live 連線狀態：{} · Teredo NAT：{}",
            if reachable { "正常" } else { "逾時" },
            if teredo_ok { "已就緒" } else { "離線" }
        ),
        format!(
            "Xbox Live: {} · Teredo NAT: {}",
            if reachable { "Connected" } else { "Timeout" },
            if teredo_ok { "Qualified" } else { "Offline" }
        ),
    )
}

// ============================================================================
// 42–44. Accessibility Extras: Magnifier, Narrator, Cursor Style/Color,
//        Sound Sentry Visual Flash, Live Captions, Voice Access
// ============================================================================

#[repr(C)]
struct SoundSentryRaw {
    cb_size: u32,
    dw_flags: u32,
    i_fs_text_effect: u32,
    i_fs_text_effect_msec: u32,
    i_fs_text_effect_color_bits: u32,
    i_fs_graf_effect: u32,
    i_fs_graf_effect_msec: u32,
    i_fs_graf_effect_color: u32,
    i_windows_effect: u32,
    i_windows_effect_msec: u32,
    lpsz_windows_effect_dll: *mut u16,
    i_windows_effect_ordinal: u32,
}

#[derive(Debug, Clone)]
pub struct A11yExtrasState {
    pub magnifier_running: bool,
    pub narrator_running: bool,
    /// 0=White, 1=Black, 2=Inverted, 3=Custom color
    pub cursor_style: u32,
    pub cursor_color_rgb: (u8, u8, u8),
    pub active_cursor_scheme: String,
    pub is_custom_cursor_scheme: bool,
    /// 0=None, 1=Title bar, 2=Active window, 3=Entire screen
    pub audio_flash_mode: u32,
    pub live_captions_running: bool,
    pub voice_access_running: bool,
}

fn is_proc_running(image: &str) -> bool {
    crate::reg::is_process_image_running(image)
}

/// Ultra-fast (< 1 ms) snapshot of `(magnifier, narrator, live_captions, voice_access)` running states.
pub fn query_a11y_running_flags() -> (bool, bool, bool, bool) {
    (
        is_proc_running("Magnify.exe"),
        is_proc_running("Narrator.exe"),
        is_proc_running("LiveCaptions.exe"),
        is_proc_running("VoiceAccess.exe"),
    )
}

pub fn query_a11y_extras() -> A11yExtrasState {
    let cursor_style =
        read_dword(Hive::Hkcu, r"Software\Microsoft\Accessibility", "CursorType")
            .unwrap_or(0)
            .min(3);
    let col_raw =
        read_dword(Hive::Hkcu, r"Software\Microsoft\Accessibility", "CursorColor").unwrap_or(0x0000D7FF);
    let r = (col_raw & 0xFF) as u8;
    let g = ((col_raw >> 8) & 0xFF) as u8;
    let b = ((col_raw >> 16) & 0xFF) as u8;

    let mut ss = SoundSentryRaw {
        cb_size: std::mem::size_of::<SoundSentryRaw>() as u32,
        dw_flags: 0,
        i_fs_text_effect: 0,
        i_fs_text_effect_msec: 0,
        i_fs_text_effect_color_bits: 0,
        i_fs_graf_effect: 0,
        i_fs_graf_effect_msec: 0,
        i_fs_graf_effect_color: 0,
        i_windows_effect: 0,
        i_windows_effect_msec: 0,
        lpsz_windows_effect_dll: std::ptr::null_mut(),
        i_windows_effect_ordinal: 0,
    };
    let audio_flash_mode = unsafe {
        if SystemParametersInfoW(
            SPI_GETSOUNDSENTRY,
            ss.cb_size,
            Some(&mut ss as *mut _ as *mut _),
            Default::default(),
        )
        .is_ok()
            && (ss.dw_flags & 1) != 0
        {
            ss.i_windows_effect.min(3)
        } else {
            0
        }
    };

    let active_cursor_scheme =
        read_string(Hive::Hkcu, r"Control Panel\Cursors", "").unwrap_or_default();
    let arrow_path =
        read_string(Hive::Hkcu, r"Control Panel\Cursors", "Arrow").unwrap_or_default();
    let is_custom_cursor_scheme =
        crate::pers_apps_full::is_custom_cursor_active(&active_cursor_scheme, &arrow_path);

    A11yExtrasState {
        magnifier_running: is_proc_running("Magnify.exe"),
        narrator_running: is_proc_running("Narrator.exe"),
        cursor_style,
        cursor_color_rgb: (r, g, b),
        active_cursor_scheme: if active_cursor_scheme.trim().is_empty() {
            "Windows 默认".into()
        } else {
            active_cursor_scheme
        },
        is_custom_cursor_scheme,
        audio_flash_mode,
        live_captions_running: is_proc_running("LiveCaptions.exe"),
        voice_access_running: is_proc_running("VoiceAccess.exe"),
    }
}

fn toggle_system_exe(exe: &str, enable: bool) -> Result<()> {
    if enable {
        // Use ShellExecuteW("open", ...) instead of CreateProcessW so UIAccess tools
        // (Magnify.exe, Narrator.exe, VoiceAccess.exe, LiveCaptions.exe) launch cleanly without os error 740!
        crate::reg::shell_execute_open(exe, None)
    } else {
        let _ = hidden_cmd("taskkill").args(["/IM", exe]).output();
        std::thread::sleep(std::time::Duration::from_millis(120));
        if is_proc_running(exe) {
            let _ = hidden_cmd("taskkill").args(["/F", "/IM", exe]).output();
        }
        Ok(())
    }
}

pub fn set_magnifier_running(enable: bool) -> Result<()> {
    toggle_system_exe("Magnify.exe", enable)
}

pub fn set_narrator_running(enable: bool) -> Result<()> {
    toggle_system_exe("Narrator.exe", enable)
}

pub fn set_live_captions_running(enable: bool) -> Result<()> {
    toggle_system_exe("LiveCaptions.exe", enable)
}

pub fn set_voice_access_running(enable: bool) -> Result<()> {
    toggle_system_exe("VoiceAccess.exe", enable)
}

pub fn set_cursor_style_and_color(style: u32, rgb: (u8, u8, u8)) -> Result<()> {
    let s = style.min(3);
    let col_u32 = (rgb.0 as u32) | ((rgb.1 as u32) << 8) | ((rgb.2 as u32) << 16);
    write_dword(Hive::Hkcu, r"Software\Microsoft\Accessibility", "CursorType", s)?;
    write_dword(Hive::Hkcu, r"Software\Microsoft\Accessibility", "CursorColor", col_u32)?;
    unsafe {
        let _ = SystemParametersInfoW(SPI_SETCURSORS, 0, None, SPIF_UPDATEINIFILE | SPIF_SENDCHANGE);
    }
    broadcast_setting_change("Accessibility");
    Ok(())
}

pub fn set_audio_flash_mode(mode: u32) -> Result<()> {
    let m = mode.min(3);
    let mut ss = SoundSentryRaw {
        cb_size: std::mem::size_of::<SoundSentryRaw>() as u32,
        dw_flags: if m > 0 { 0x3 } else { 0x2 }, // SSF_AVAILABLE | (SSF_SOUNDSENTRYON)
        i_fs_text_effect: 0,
        i_fs_text_effect_msec: 0,
        i_fs_text_effect_color_bits: 0,
        i_fs_graf_effect: 0,
        i_fs_graf_effect_msec: 0,
        i_fs_graf_effect_color: 0,
        i_windows_effect: m,
        i_windows_effect_msec: 500,
        lpsz_windows_effect_dll: std::ptr::null_mut(),
        i_windows_effect_ordinal: 0,
    };
    unsafe {
        SystemParametersInfoW(
            SPI_SETSOUNDSENTRY,
            ss.cb_size,
            Some(&mut ss as *mut _ as *mut _),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
        .map_err(|e| {
            anyhow!(
                "{}",
                crate::reg::format_windows_err(rws_core::t_cur("设置音频视觉闪烁", "設定音訊視覺閃爍", "Set visual audio flash"), &e)
            )
        })
    }
}
