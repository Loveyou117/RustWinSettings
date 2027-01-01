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

/// Thumbnail sizes Windows expects under
/// `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\AccountPicture\Users\<SID>`.
const AVATAR_IMAGE_SIZES: [u32; 11] = [32, 40, 48, 64, 96, 192, 208, 240, 424, 448, 1080];
const AVATAR_HKLM_USERS_KEY: &str =
    r"SOFTWARE\Microsoft\Windows\CurrentVersion\AccountPicture\Users";
const AVATAR_HKCU_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\AccountPicture";

fn ps_literal(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

/// Returns the path of the currently effective Windows account picture.
///
/// Explorer, the Start menu and the lock screen read the per-SID multi-size
/// thumbnails from HKLM; `HKCU\...\AccountPicture\SourceId` is only a legacy
/// fallback and does not change the displayed picture on its own.
pub fn query_account_avatar_path() -> String {
    let sid = query_current_user_sid();
    if !sid.is_empty() {
        let key = format!(r"{}\{}", AVATAR_HKLM_USERS_KEY, sid);
        for size in [448, 240, 192, 96] {
            if let Some(path) = read_string(Hive::Hklm, &key, &format!("Image{size}")) {
                if Path::new(&path).is_file() {
                    return path;
                }
            }
        }
    }
    read_string(Hive::Hkcu, AVATAR_HKCU_KEY, "SourceId")
        .filter(|p| Path::new(p).is_file())
        .unwrap_or_default()
}

/// Builds the PowerShell script that generates real resized thumbnails for every
/// Windows avatar size, registers them under the current user's SID in HKLM,
/// keeps HKCU SourceId in sync and refreshes the shell caches.
fn build_account_picture_script(source: &Path, sid: &str) -> String {
    const SCRIPT: &str = r#"
$ErrorActionPreference = 'Stop'
try {
    Add-Type -AssemblyName System.Drawing
    $src = __SRC__
    $sid = __SID__
    if (-not (Test-Path -LiteralPath $src -PathType Leaf)) { throw "Avatar source not found: $src" }
    if ($sid -notmatch '^S-1-\d+(-\d+)+$') { throw "Invalid user SID: $sid" }

    $public = $env:PUBLIC
    if ([string]::IsNullOrWhiteSpace($public)) { $public = 'C:\Users\Public' }
    $dir = Join-Path $public ('AccountPictures\' + $sid)
    New-Item -ItemType Directory -Path $dir -Force | Out-Null

    $ext = [System.IO.Path]::GetExtension($src).ToLowerInvariant()
    if ($ext -ne '.png' -and $ext -ne '.jpg' -and $ext -ne '.jpeg' -and $ext -ne '.bmp') { $ext = '.png' }
    if ($ext -eq '.png') { $fmt = [System.Drawing.Imaging.ImageFormat]::Png }
    elseif ($ext -eq '.bmp') { $fmt = [System.Drawing.Imaging.ImageFormat]::Bmp }
    else { $fmt = [System.Drawing.Imaging.ImageFormat]::Jpeg }

    # Windows pairs the per-size ImageNN values with a single CorrelationID (GUID).
    $guid = [guid]::NewGuid().ToString('B')
    $reg = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\AccountPicture\Users\' + $sid
    New-Item -Path $reg -Force | Out-Null
    New-ItemProperty -Path $reg -Name 'CorrelationID' -Value $guid -PropertyType String -Force | Out-Null

    $srcImg = [System.Drawing.Image]::FromFile($src)
    try {
        foreach ($s in @(__SIZES__)) {
            $outPath = Join-Path $dir ($guid + '-Image' + $s + $ext)
            $bmp = New-Object System.Drawing.Bitmap -ArgumentList $s, $s
            try {
                $g = [System.Drawing.Graphics]::FromImage($bmp)
                try {
                    $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
                    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
                    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
                    $g.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality
                    if ($fmt -eq [System.Drawing.Imaging.ImageFormat]::Jpeg) {
                        $g.Clear([System.Drawing.Color]::White)
                    }
                    # Center-crop to a square before scaling, matching Windows avatar framing.
                    $side = [Math]::Min($srcImg.Width, $srcImg.Height)
                    $sx = [int](($srcImg.Width - $side) / 2)
                    $sy = [int](($srcImg.Height - $side) / 2)
                    $srcRect = New-Object System.Drawing.Rectangle -ArgumentList $sx, $sy, $side, $side
                    $dstRect = New-Object System.Drawing.Rectangle -ArgumentList 0, 0, $s, $s
                    $g.DrawImage($srcImg, $dstRect, $srcRect, [System.Drawing.GraphicsUnit]::Pixel)
                } finally { $g.Dispose() }
                $bmp.Save($outPath, $fmt)
            } finally { $bmp.Dispose() }
            New-ItemProperty -Path $reg -Name ('Image' + $s) -Value $outPath -PropertyType String -Force | Out-Null
            if ($s -eq 448) { $primary = $outPath }
        }
    } finally { $srcImg.Dispose() }

    $cu = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\AccountPicture'
    New-Item -Path $cu -Force | Out-Null
    Set-ItemProperty -Path $cu -Name 'SourceId' -Value $primary

    # Force shell / winlogon to drop cached avatar bitmaps so the change is visible immediately.
    rundll32.exe user32.dll,UpdatePerUserSystemParameters 1, True | Out-Null
    $explorer = Get-Process -Name explorer -ErrorAction SilentlyContinue
    if ($explorer) { Stop-Process -Name explorer -Force -ErrorAction Stop }
    Start-Process -FilePath explorer.exe -ErrorAction Stop
} catch {
    [Console]::Error.WriteLine($_.Exception.Message)
    exit 1
}
"#;
    SCRIPT
        .replace("__SRC__", &ps_literal(&source.to_string_lossy()))
        .replace("__SID__", &ps_literal(sid))
        .replace(
            "__SIZES__",
            &AVATAR_IMAGE_SIZES
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(","),
        )
}

pub fn set_user_account_picture(image_path: &str) -> Result<()> {
    let p = Path::new(image_path.trim());
    if !p.is_file() {
        return Err(anyhow!(
            "{}",
            rws_core::t_cur("所选头像图片不存在", "所選頭像圖片不存在", "Selected avatar image does not exist")
        ));
    }
    let abs = std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let sid = query_current_user_sid();
    if sid.is_empty() {
        return Err(anyhow!(
            "{}",
            rws_core::t_cur(
                "无法读取当前用户 SID",
                "無法讀取目前使用者 SID",
                "Failed to query the current user SID"
            )
        ));
    }
    let script = build_account_picture_script(&abs, &sid);
    let out = hidden_cmd("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &script,
        ])
        .output()?;
    if !out.status.success() {
        let detail = decode_cmd_output(&out.stderr);
        return Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("设置账户头像失败（写入系统头像注册表需要管理员权限）：{}", detail.trim()),
                format!("設定帳戶頭像失敗（寫入系統頭像登錄檔需要系統管理員權限）：{}", detail.trim()),
                format!("Failed to set account picture (writing HKLM requires Administrator): {}", detail.trim()),
            )
        ));
    }
    broadcast_setting_change("AccountPicture");
    Ok(())
}

#[cfg(test)]
mod avatar_tests {
    use super::*;

    #[test]
    fn ps_literal_escapes_single_quotes() {
        assert_eq!(ps_literal(r"C:\a'b.png"), r"'C:\a''b.png'");
    }

    #[test]
    fn account_picture_script_targets_sid_and_all_sizes() {
        let script = build_account_picture_script(
            Path::new(r"C:\Users\Public\test 'pic'.png"),
            "S-1-5-21-1-2-3-1001",
        );
        assert!(script.contains(r"'C:\Users\Public\test ''pic''.png'"));
        assert!(script.contains("'S-1-5-21-1-2-3-1001'"));
        assert!(script.contains("32,40,48,64,96,192,208,240,424,448,1080"));
        assert!(script.contains("CorrelationID"));
        assert!(script.contains("UpdatePerUserSystemParameters"));
    }
}

pub fn query_signin_options() -> SignInOptionsState {
    let auto_logon_enabled = read_string(
        Hive::Hklm,
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon",
        "AutoAdminLogon",
    )
    .map(|v| v == "1")
    .unwrap_or(false);

    let hello_pin_configured = !is_builtin_admin_sid(&query_current_user_sid())
        && query_key_credential_supported();

    let work_school_joined = read_string(
        Hive::Hklm,
        r"SYSTEM\CurrentControlSet\Control\CloudDomainJoin\JoinInfo",
        "UserEmail",
    )
    .unwrap_or_default();

    let avatar_path = query_account_avatar_path();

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

/// Legacy fallback only (no longer invoked by default from Accounts UI).
pub fn launch_windows_hello_pin_setup() -> Result<()> {
    crate::pers_apps_full::open_native_settings_page("page=SettingsPageSignInOptions")
}

// ============================================================================
// 36b. Windows Hello Native Detection, WinBio (Fingerprint/Face) & WebAuthn (FIDO2)
// ============================================================================

pub const WINBIO_TYPE_FACIAL_FEATURES: u32 = 0x0000_0002;
pub const WINBIO_TYPE_FINGERPRINT: u32 = 0x0000_0008;
const WINBIO_POOL_SYSTEM: u32 = 1;
const WINBIO_FLAG_DEFAULT: u32 = 0x0000_0000;
const WINBIO_DB_DEFAULT: usize = 1;
const WINBIO_I_MORE_DATA: i32 = 0x0009_0001;
const WINBIO_ID_TYPE_SID: u32 = 3;
const WINBIO_SUBTYPE_ANY: u8 = 0xFF;
const WINBIO_ANSI_381_POS_RH_INDEX_FINGER: u8 = 0x02;

#[repr(C)]
#[derive(Clone, Copy)]
struct WinBioVersion {
    major: u32,
    minor: u32,
}

#[repr(C)]
struct WinBioUnitSchema {
    unit_id: u32,
    pool_type: u32,
    biometric_factor: u32,
    sensor_sub_type: u32,
    capabilities: u32,
    device_instance_id: [u16; 256],
    description: [u16; 256],
    manufacturer: [u16; 256],
    model: [u16; 256],
    serial_number: [u16; 256],
    firmware_version: WinBioVersion,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct WinBioAccountSid {
    size: u32,
    data: [u8; 68],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct WinBioIdentity {
    id_type: u32,
    account_sid: WinBioAccountSid,
}

#[derive(Debug, Clone, Default)]
pub struct WindowsHelloDetailState {
    pub current_sid: String,
    pub is_builtin_admin: bool,
    pub has_local_password: bool,
    pub tpm_present: bool,
    pub tpm_ready: bool,
    pub wbiosrvc_running: bool,
    pub ngcsvc_running: bool,
    pub biometrics_policy_enabled: bool,
    pub pin_policy_enabled: bool,
    // 1. Face
    pub face_available: bool,
    pub face_enrolled: bool,
    pub face_sensor_name: String,
    pub face_unit_id: u32,
    pub face_reason: String,
    // 2. Fingerprint
    pub fingerprint_available: bool,
    pub fingerprint_enrolled_count: u32,
    pub fingerprint_sensor_name: String,
    pub fingerprint_unit_id: u32,
    pub fingerprint_reason: String,
    // 3. PIN
    pub pin_available: bool,
    pub pin_configured: bool,
    pub pin_reason: String,
    // 4. Security Key (FIDO2 / WebAuthn)
    pub webauthn_api_version: u32,
    pub platform_auth_available: bool,
    pub fido_devices: Vec<String>,
}

/// Returns true if the SID string is the Windows built-in Administrator RID-500 account.
pub fn is_builtin_admin_sid(sid: &str) -> bool {
    let s = sid.trim();
    s.starts_with("S-1-5-21-") && s.ends_with("-500")
}

#[link(name = "advapi32")]
unsafe extern "system" {
    fn ConvertSidToStringSidW(sid: *const std::ffi::c_void, string_sid: *mut *mut u16) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LocalFree(hmem: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
}

fn current_user_sid_bytes() -> Option<Vec<u8>> {
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Security::{GetTokenInformation, TOKEN_QUERY, TOKEN_USER, TokenUser};
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
    unsafe {
        let mut tok = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut tok).is_err() {
            return None;
        }
        let mut needed = 0u32;
        let _ = GetTokenInformation(tok, TokenUser, None, 0, &mut needed);
        if needed == 0 {
            let _ = CloseHandle(tok);
            return None;
        }
        let mut buf = vec![0u8; needed as usize];
        let ok = GetTokenInformation(
            tok,
            TokenUser,
            Some(buf.as_mut_ptr() as *mut _),
            needed,
            &mut needed,
        )
        .is_ok();
        let _ = CloseHandle(tok);
        if !ok {
            return None;
        }
        let tu = &*(buf.as_ptr() as *const TOKEN_USER);
        let sid_ptr = tu.User.Sid.0 as *const u8;
        if sid_ptr.is_null() {
            return None;
        }
        // SID length = 8 + 4 * SubAuthorityCount (byte 1)
        let sub_cnt = *sid_ptr.add(1) as usize;
        let sid_len = 8 + 4 * sub_cnt;
        if sid_len > 68 {
            return None;
        }
        Some(std::slice::from_raw_parts(sid_ptr, sid_len).to_vec())
    }
}

pub fn query_current_user_sid() -> String {
    if let Some(bytes) = current_user_sid_bytes() {
        unsafe {
            let mut wstr: *mut u16 = std::ptr::null_mut();
            if ConvertSidToStringSidW(bytes.as_ptr() as *const _, &mut wstr) != 0 && !wstr.is_null()
            {
                let mut len = 0usize;
                while *wstr.add(len) != 0 {
                    len += 1;
                }
                let s = String::from_utf16_lossy(std::slice::from_raw_parts(wstr, len));
                LocalFree(wstr as *mut _);
                return s;
            }
        }
    }
    String::new()
}

fn query_key_credential_supported() -> bool {
    windows::Security::Credentials::KeyCredentialManager::IsSupportedAsync()
        .ok()
        .and_then(|op| op.get().ok())
        .unwrap_or(false)
}

fn load_system_dll(name: &str) -> Option<windows::Win32::Foundation::HMODULE> {
    use windows::Win32::System::LibraryLoader::LoadLibraryW;
    use windows::core::PCWSTR;
    let w = crate::reg::to_wide(name);
    unsafe { LoadLibraryW(PCWSTR(w.as_ptr())).ok() }
}

fn winbio_enum_units(factor: u32) -> Vec<(u32, String)> {
    use windows::Win32::Foundation::FreeLibrary;
    use windows::Win32::System::LibraryLoader::GetProcAddress;
    use windows::core::PCSTR;

    let Some(hmod) = load_system_dll("winbio.dll") else {
        return Vec::new();
    };
    type EnumFn = unsafe extern "system" fn(u32, *mut *mut WinBioUnitSchema, *mut usize) -> i32;
    type FreeFn = unsafe extern "system" fn(*mut std::ffi::c_void) -> i32;

    let mut out = Vec::new();
    unsafe {
        if let (Some(p_enum), Some(p_free)) = (
            GetProcAddress(hmod, PCSTR(b"WinBioEnumBiometricUnits\0".as_ptr())),
            GetProcAddress(hmod, PCSTR(b"WinBioFree\0".as_ptr())),
        ) {
            let f_enum: EnumFn = std::mem::transmute(p_enum);
            let f_free: FreeFn = std::mem::transmute(p_free);
            let mut ptr: *mut WinBioUnitSchema = std::ptr::null_mut();
            let mut count: usize = 0;
            if f_enum(factor, &mut ptr, &mut count) >= 0 && !ptr.is_null() {
                for i in 0..count {
                    let s = &*ptr.add(i);
                    let desc = crate::reg::from_wide_slice(&s.description);
                    let model = crate::reg::from_wide_slice(&s.model);
                    let label = if !desc.trim().is_empty() {
                        desc.trim().to_string()
                    } else if !model.trim().is_empty() {
                        model.trim().to_string()
                    } else {
                        format!("Biometric Unit #{}", s.unit_id)
                    };
                    out.push((s.unit_id, label));
                }
                let _ = f_free(ptr as *mut _);
            }
        }
        let _ = FreeLibrary(hmod);
    }
    out
}

fn winbio_enrollment_count(factor: u32, unit_id: u32) -> u32 {
    use windows::Win32::Foundation::FreeLibrary;
    use windows::Win32::System::LibraryLoader::GetProcAddress;
    use windows::core::PCSTR;

    let Some(sid_bytes) = current_user_sid_bytes() else {
        return 0;
    };
    let Some(hmod) = load_system_dll("winbio.dll") else {
        return 0;
    };
    type OpenFn = unsafe extern "system" fn(u32, u32, u32, *const u32, usize, usize, *mut u32) -> i32;
    type EnumEnrollFn = unsafe extern "system" fn(
        u32,
        u32,
        *const WinBioIdentity,
        *mut *mut u8,
        *mut usize,
    ) -> i32;
    type CloseFn = unsafe extern "system" fn(u32) -> i32;
    type FreeFn = unsafe extern "system" fn(*mut std::ffi::c_void) -> i32;

    let mut count = 0u32;
    unsafe {
        if let (Some(p_open), Some(p_enum), Some(p_close), Some(p_free)) = (
            GetProcAddress(hmod, PCSTR(b"WinBioOpenSession\0".as_ptr())),
            GetProcAddress(hmod, PCSTR(b"WinBioEnumEnrollments\0".as_ptr())),
            GetProcAddress(hmod, PCSTR(b"WinBioCloseSession\0".as_ptr())),
            GetProcAddress(hmod, PCSTR(b"WinBioFree\0".as_ptr())),
        ) {
            let f_open: OpenFn = std::mem::transmute(p_open);
            let f_enum: EnumEnrollFn = std::mem::transmute(p_enum);
            let f_close: CloseFn = std::mem::transmute(p_close);
            let f_free: FreeFn = std::mem::transmute(p_free);

            let mut session = 0u32;
            if f_open(
                factor,
                WINBIO_POOL_SYSTEM,
                WINBIO_FLAG_DEFAULT,
                std::ptr::null(),
                0,
                WINBIO_DB_DEFAULT,
                &mut session,
            ) >= 0
            {
                let mut id = WinBioIdentity {
                    id_type: WINBIO_ID_TYPE_SID,
                    account_sid: WinBioAccountSid {
                        size: sid_bytes.len() as u32,
                        data: [0u8; 68],
                    },
                };
                id.account_sid.data[..sid_bytes.len()].copy_from_slice(&sid_bytes);
                let mut sub_ptr: *mut u8 = std::ptr::null_mut();
                let mut sub_cnt: usize = 0;
                if f_enum(session, unit_id, &id, &mut sub_ptr, &mut sub_cnt) >= 0 {
                    count = sub_cnt as u32;
                    if !sub_ptr.is_null() {
                        let _ = f_free(sub_ptr as *mut _);
                    }
                }
                let _ = f_close(session);
            }
        }
        let _ = FreeLibrary(hmod);
    }
    count
}

/// Interactive in-app fingerprint enrollment using official Windows Biometric Framework (`winbio.dll`).
pub fn enroll_winbio_fingerprint<F>(unit_id: u32, mut on_progress: F) -> Result<()>
where
    F: FnMut(u32, String),
{
    use windows::Win32::Foundation::FreeLibrary;
    use windows::Win32::System::LibraryLoader::GetProcAddress;
    use windows::core::PCSTR;

    let hmod = load_system_dll("winbio.dll").ok_or_else(|| {
        anyhow!(
            "{}",
            rws_core::t_cur("系统未安装 Windows 生物识别框架 (winbio.dll)", "系統未安裝 Windows 生物辨識架構 (winbio.dll)", "Windows Biometric Framework (winbio.dll) is unavailable")
        )
    })?;

    type OpenFn = unsafe extern "system" fn(u32, u32, u32, *const u32, usize, usize, *mut u32) -> i32;
    type BeginFn = unsafe extern "system" fn(u32, u8, u32) -> i32;
    type CaptureFn = unsafe extern "system" fn(u32, *mut u32) -> i32;
    type CommitFn = unsafe extern "system" fn(u32, *mut WinBioIdentity, *mut u8) -> i32;
    type DiscardFn = unsafe extern "system" fn(u32) -> i32;
    type CloseFn = unsafe extern "system" fn(u32) -> i32;

    let result = unsafe {
        let (Some(p_open), Some(p_begin), Some(p_cap), Some(p_commit), Some(p_disc), Some(p_close)) = (
            GetProcAddress(hmod, PCSTR(b"WinBioOpenSession\0".as_ptr())),
            GetProcAddress(hmod, PCSTR(b"WinBioEnrollBegin\0".as_ptr())),
            GetProcAddress(hmod, PCSTR(b"WinBioEnrollCapture\0".as_ptr())),
            GetProcAddress(hmod, PCSTR(b"WinBioEnrollCommit\0".as_ptr())),
            GetProcAddress(hmod, PCSTR(b"WinBioEnrollDiscard\0".as_ptr())),
            GetProcAddress(hmod, PCSTR(b"WinBioCloseSession\0".as_ptr())),
        ) else {
            let _ = FreeLibrary(hmod);
            return Err(anyhow!("WinBio exports missing"));
        };

        let f_open: OpenFn = std::mem::transmute(p_open);
        let f_begin: BeginFn = std::mem::transmute(p_begin);
        let f_cap: CaptureFn = std::mem::transmute(p_cap);
        let f_commit: CommitFn = std::mem::transmute(p_commit);
        let f_disc: DiscardFn = std::mem::transmute(p_disc);
        let f_close: CloseFn = std::mem::transmute(p_close);

        let mut session = 0u32;
        let hr_open = f_open(
            WINBIO_TYPE_FINGERPRINT,
            WINBIO_POOL_SYSTEM,
            WINBIO_FLAG_DEFAULT,
            std::ptr::null(),
            0,
            WINBIO_DB_DEFAULT,
            &mut session,
        );
        if hr_open < 0 {
            let _ = FreeLibrary(hmod);
            return Err(anyhow!(
                "{}",
                rws_core::t_cur_owned(
                    format!("打开指纹会话失败（错误码 0x{:08X}；若设备启用了增强登录安全性 ESS，仅允许系统隔离环境采集）", hr_open as u32),
                    format!("開啟指紋工作階段失敗（錯誤碼 0x{:08X}；若裝置啟用增強登入安全性 ESS，僅允許系統隔離環境擷取）", hr_open as u32),
                    format!("Failed to open WinBio session (0x{:08X}; ESS-isolated sensors restrict third-party capture)", hr_open as u32),
                )
            ));
        }

        let hr_begin = f_begin(session, WINBIO_ANSI_381_POS_RH_INDEX_FINGER, unit_id);
        if hr_begin < 0 {
            let _ = f_close(session);
            let _ = FreeLibrary(hmod);
            return Err(anyhow!(
                "{}",
                rws_core::t_cur_owned(
                    format!("初始化指纹录入失败（错误码 0x{:08X}）", hr_begin as u32),
                    format!("初始化指紋登錄失敗（錯誤碼 0x{:08X}）", hr_begin as u32),
                    format!("Failed to begin fingerprint enrollment (0x{:08X})", hr_begin as u32),
                )
            ));
        }

        let mut steps = 0u32;
        on_progress(
            0,
            rws_core::t_cur(
                "请将手指反复轻触指纹识别器...",
                "請將手指反覆輕觸指紋辨識器...",
                "Repeatedly touch your fingerprint sensor...",
            )
            .to_string(),
        );
        loop {
            let mut reject = 0u32;
            let hr = f_cap(session, &mut reject);
            if hr == WINBIO_I_MORE_DATA {
                steps += 1;
                on_progress(
                    steps,
                    rws_core::t_cur_owned(
                        format!("已采集第 {} 次样本，请抬起并再次轻触传感器...", steps),
                        format!("已擷取第 {} 次樣本，請抬起並再次輕觸感應器...", steps),
                        format!("Captured sample {}; lift and touch sensor again...", steps),
                    ),
                );
                if steps >= 20 {
                    let _ = f_disc(session);
                    let _ = f_close(session);
                    let _ = FreeLibrary(hmod);
                    return Err(anyhow!(
                        "{}",
                        rws_core::t_cur("指纹采集超时，请重试", "指紋擷取逾時，請重試", "Fingerprint capture timed out")
                    ));
                }
                continue;
            }
            if hr >= 0 {
                let mut out_id = WinBioIdentity {
                    id_type: 0,
                    account_sid: WinBioAccountSid {
                        size: 0,
                        data: [0u8; 68],
                    },
                };
                let mut is_new = 0u8;
                let hr_c = f_commit(session, &mut out_id, &mut is_new);
                let _ = f_close(session);
                if hr_c >= 0 {
                    break Ok(());
                } else {
                    break Err(anyhow!(
                        "{}",
                        rws_core::t_cur_owned(
                            format!("保存指纹模板失败（错误码 0x{:08X}）", hr_c as u32),
                            format!("儲存指紋範本失敗（錯誤碼 0x{:08X}）", hr_c as u32),
                            format!("Failed to commit fingerprint template (0x{:08X})", hr_c as u32),
                        )
                    ));
                }
            } else {
                let _ = f_disc(session);
                let _ = f_close(session);
                break Err(anyhow!(
                    "{}",
                    rws_core::t_cur_owned(
                        format!("采集指纹样本失败（错误码 0x{:08X}）", hr as u32),
                        format!("擷取指紋樣本失敗（錯誤碼 0x{:08X}）", hr as u32),
                        format!("Fingerprint capture failed (0x{:08X})", hr as u32),
                    )
                ));
            }
        }
    };
    unsafe {
        let _ = FreeLibrary(hmod);
    }
    result
}

/// Removes all enrolled WinBio templates for the current user on the specified biometric unit.
pub fn delete_winbio_enrollments(factor: u32, unit_id: u32) -> Result<()> {
    use windows::Win32::Foundation::FreeLibrary;
    use windows::Win32::System::LibraryLoader::GetProcAddress;
    use windows::core::PCSTR;

    let sid_bytes = current_user_sid_bytes().ok_or_else(|| anyhow!("Unable to query user SID"))?;
    let hmod = load_system_dll("winbio.dll").ok_or_else(|| anyhow!("winbio.dll unavailable"))?;

    type OpenFn = unsafe extern "system" fn(u32, u32, u32, *const u32, usize, usize, *mut u32) -> i32;
    type DeleteFn = unsafe extern "system" fn(u32, u32, *const WinBioIdentity, u8) -> i32;
    type CloseFn = unsafe extern "system" fn(u32) -> i32;

    let res = unsafe {
        let (Some(p_open), Some(p_del), Some(p_close)) = (
            GetProcAddress(hmod, PCSTR(b"WinBioOpenSession\0".as_ptr())),
            GetProcAddress(hmod, PCSTR(b"WinBioDeleteTemplate\0".as_ptr())),
            GetProcAddress(hmod, PCSTR(b"WinBioCloseSession\0".as_ptr())),
        ) else {
            let _ = FreeLibrary(hmod);
            return Err(anyhow!("WinBio delete exports missing"));
        };
        let f_open: OpenFn = std::mem::transmute(p_open);
        let f_del: DeleteFn = std::mem::transmute(p_del);
        let f_close: CloseFn = std::mem::transmute(p_close);

        let mut session = 0u32;
        let hr = f_open(
            factor,
            WINBIO_POOL_SYSTEM,
            WINBIO_FLAG_DEFAULT,
            std::ptr::null(),
            0,
            WINBIO_DB_DEFAULT,
            &mut session,
        );
        if hr < 0 {
            Err(anyhow!("WinBioOpenSession failed (0x{:08X})", hr as u32))
        } else {
            let mut id = WinBioIdentity {
                id_type: WINBIO_ID_TYPE_SID,
                account_sid: WinBioAccountSid {
                    size: sid_bytes.len() as u32,
                    data: [0u8; 68],
                },
            };
            id.account_sid.data[..sid_bytes.len()].copy_from_slice(&sid_bytes);
            let hr_d = f_del(session, unit_id, &id, WINBIO_SUBTYPE_ANY);
            let _ = f_close(session);
            if hr_d >= 0 {
                Ok(())
            } else {
                Err(anyhow!("WinBioDeleteTemplate failed (0x{:08X})", hr_d as u32))
            }
        }
    };
    unsafe {
        let _ = FreeLibrary(hmod);
    }
    res
}

fn query_webauthn_info() -> (u32, bool) {
    use windows::Win32::Foundation::FreeLibrary;
    use windows::Win32::System::LibraryLoader::GetProcAddress;
    use windows::core::PCSTR;

    let Some(hmod) = load_system_dll("webauthn.dll") else {
        return (0, false);
    };
    type VerFn = unsafe extern "system" fn() -> u32;
    type AvailFn = unsafe extern "system" fn(*mut i32) -> i32;
    let mut ver = 0u32;
    let mut plat = false;
    unsafe {
        if let Some(p_ver) = GetProcAddress(hmod, PCSTR(b"WebAuthNGetApiVersionNumber\0".as_ptr())) {
            let f: VerFn = std::mem::transmute(p_ver);
            ver = f();
        }
        if let Some(p_av) = GetProcAddress(
            hmod,
            PCSTR(b"WebAuthNIsUserVerifyingPlatformAuthenticatorAvailable\0".as_ptr()),
        ) {
            let f: AvailFn = std::mem::transmute(p_av);
            let mut b = 0i32;
            if f(&mut b) >= 0 {
                plat = b != 0;
            }
        }
        let _ = FreeLibrary(hmod);
    }
    (ver, plat)
}

#[repr(C)]
struct WebAuthnRpEntityInfo {
    dw_version: u32,
    pwsz_id: *const u16,
    pwsz_name: *const u16,
    pwsz_icon: *const u16,
}

#[repr(C)]
struct WebAuthnUserEntityInfo {
    dw_version: u32,
    cb_id: u32,
    pb_id: *mut u8,
    pwsz_name: *const u16,
    pwsz_icon: *const u16,
    pwsz_display_name: *const u16,
}

#[repr(C)]
struct WebAuthnCoseParam {
    dw_version: u32,
    pwsz_credential_type: *const u16,
    l_alg: i32,
}

#[repr(C)]
struct WebAuthnCoseParams {
    c_credential_parameters: u32,
    p_credential_parameters: *mut WebAuthnCoseParam,
}

#[repr(C)]
struct WebAuthnClientData {
    dw_version: u32,
    cb_client_data_json: u32,
    pb_client_data_json: *mut u8,
    pwsz_hash_alg_id: *const u16,
}

#[repr(C)]
struct WebAuthnCredentials {
    c_credentials: u32,
    p_credentials: *mut std::ffi::c_void,
}

#[repr(C)]
struct WebAuthnExtensions {
    c_extensions: u32,
    p_extensions: *mut std::ffi::c_void,
}

#[repr(C)]
struct WebAuthnMakeCredOptionsV1 {
    dw_version: u32,
    dw_timeout_ms: u32,
    credential_list: WebAuthnCredentials,
    extensions: WebAuthnExtensions,
    dw_authenticator_attachment: u32,
    b_require_resident_key: i32,
    dw_user_verification_requirement: u32,
    dw_attestation_conveyance_preference: u32,
    dw_flags: u32,
}

/// Launches the standalone Windows Security FIDO2 Security Key modal (`webauthn.dll`) —
/// does NOT open Windows Settings! Allows inserting/touching a USB/NFC FIDO2 key and verifying its PIN.
pub fn verify_fido2_security_key() -> Result<String> {
    use windows::Win32::Foundation::{FreeLibrary, HWND};
    use windows::Win32::System::LibraryLoader::GetProcAddress;
    use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
    use windows::core::PCSTR;

    let hmod = load_system_dll("webauthn.dll").ok_or_else(|| {
        anyhow!(
            "{}",
            rws_core::t_cur("当前系统不支持 WebAuthn / FIDO2 安全密钥接口", "目前系統不支援 WebAuthn / FIDO2 安全性金鑰介面", "WebAuthn / FIDO2 API is unavailable on this Windows build")
        )
    })?;

    type MakeCredFn = unsafe extern "system" fn(
        HWND,
        *const WebAuthnRpEntityInfo,
        *const WebAuthnUserEntityInfo,
        *const WebAuthnCoseParams,
        *const WebAuthnClientData,
        *const WebAuthnMakeCredOptionsV1,
        *mut *mut std::ffi::c_void,
    ) -> i32;
    type FreeAttestFn = unsafe extern "system" fn(*mut std::ffi::c_void);

    let res = unsafe {
        let (Some(p_mk), Some(p_free)) = (
            GetProcAddress(hmod, PCSTR(b"WebAuthNAuthenticatorMakeCredential\0".as_ptr())),
            GetProcAddress(hmod, PCSTR(b"WebAuthNFreeCredentialAttestation\0".as_ptr())),
        ) else {
            let _ = FreeLibrary(hmod);
            return Err(anyhow!("WebAuthN exports missing"));
        };
        let f_mk: MakeCredFn = std::mem::transmute(p_mk);
        let f_free: FreeAttestFn = std::mem::transmute(p_free);

        let rp_id = crate::reg::to_wide("rustwinsettings.local");
        let rp_name = crate::reg::to_wide("RustWinSettings Security Key");
        let user_str = std::env::var("USERNAME").unwrap_or_else(|_| "User".to_string());
        let user_name = crate::reg::to_wide(&user_str);
        let mut user_id = user_str.as_bytes().to_vec();
        let cred_type = crate::reg::to_wide("public-key");
        let hash_alg = crate::reg::to_wide("SHA-256");
        let mut client_json =
            br#"{"type":"webauthn.create","challenge":"cnVzdHdpbnNldHRpbmdzLWZpZG8y","origin":"https://rustwinsettings.local"}"#
                .to_vec();

        let rp = WebAuthnRpEntityInfo {
            dw_version: 1,
            pwsz_id: rp_id.as_ptr(),
            pwsz_name: rp_name.as_ptr(),
            pwsz_icon: std::ptr::null(),
        };
        let user = WebAuthnUserEntityInfo {
            dw_version: 1,
            cb_id: user_id.len() as u32,
            pb_id: user_id.as_mut_ptr(),
            pwsz_name: user_name.as_ptr(),
            pwsz_icon: std::ptr::null(),
            pwsz_display_name: user_name.as_ptr(),
        };
        let mut cose_arr = [
            WebAuthnCoseParam {
                dw_version: 1,
                pwsz_credential_type: cred_type.as_ptr(),
                l_alg: -7, // ES256
            },
            WebAuthnCoseParam {
                dw_version: 1,
                pwsz_credential_type: cred_type.as_ptr(),
                l_alg: -257, // RS256
            },
        ];
        let cose_params = WebAuthnCoseParams {
            c_credential_parameters: cose_arr.len() as u32,
            p_credential_parameters: cose_arr.as_mut_ptr(),
        };
        let client_data = WebAuthnClientData {
            dw_version: 1,
            cb_client_data_json: client_json.len() as u32,
            pb_client_data_json: client_json.as_mut_ptr(),
            pwsz_hash_alg_id: hash_alg.as_ptr(),
        };
        let opts = WebAuthnMakeCredOptionsV1 {
            dw_version: 1,
            dw_timeout_ms: 60_000,
            credential_list: WebAuthnCredentials {
                c_credentials: 0,
                p_credentials: std::ptr::null_mut(),
            },
            extensions: WebAuthnExtensions {
                c_extensions: 0,
                p_extensions: std::ptr::null_mut(),
            },
            dw_authenticator_attachment: 2, // CROSS_PLATFORM (external USB/NFC FIDO2 security key)
            b_require_resident_key: 0,
            dw_user_verification_requirement: 2, // PREFERRED (prompts for FIDO2 PIN if set)
            dw_attestation_conveyance_preference: 1, // NONE
            dw_flags: 0,
        };

        let hwnd = GetForegroundWindow();
        let mut out_att: *mut std::ffi::c_void = std::ptr::null_mut();
        let hr = f_mk(hwnd, &rp, &user, &cose_params, &client_data, &opts, &mut out_att);
        if !out_att.is_null() {
            f_free(out_att);
        }
        if hr >= 0 {
            Ok(rws_core::t_cur(
                "物理安全密钥 (FIDO2) 验证成功",
                "實體安全性金鑰 (FIDO2) 驗證成功",
                "Physical FIDO2 security key verified successfully",
            )
            .to_string())
        } else if hr as u32 == 0x8007_04C7 {
            // ERROR_CANCELLED
            Ok(rws_core::t_cur(
                "已取消安全密钥操作",
                "已取消安全性金鑰操作",
                "Security key prompt cancelled",
            )
            .to_string())
        } else {
            Err(anyhow!(
                "{}",
                rws_core::t_cur_owned(
                    format!("安全密钥验证未完成（错误码 0x{:08X}）", hr as u32),
                    format!("安全性金鑰驗證未完成（錯誤碼 0x{:08X}）", hr as u32),
                    format!("Security key operation failed (0x{:08X})", hr as u32),
                )
            ))
        }
    };
    unsafe {
        let _ = FreeLibrary(hmod);
    }
    res
}

/// Triggers the standalone Windows Security Hello credential prompt via official WinRT `KeyCredentialManager`.
pub fn verify_windows_hello_pin_via_key_cred() -> Result<String> {
    use windows::Security::Credentials::{
        KeyCredentialCreationOption, KeyCredentialManager, KeyCredentialStatus,
    };
    use windows::core::HSTRING;

    let supported = KeyCredentialManager::IsSupportedAsync()
        .map_err(|e| anyhow!("{}", e))?
        .get()
        .map_err(|e| anyhow!("{}", e))?;
    if !supported {
        return Err(anyhow!(
            "{}",
            rws_core::t_cur(
                "当前账户尚未配置或不支持 Windows Hello PIN（内置 Administrator 账户无法使用 PIN）",
                "目前帳戶尚未設定或不支援 Windows Hello PIN（內建 Administrator 帳戶無法使用 PIN）",
                "Windows Hello PIN is not configured or not supported for this account",
            )
        ));
    }
    let name = HSTRING::from("RustWinSettingsHelloCheck");
    let res = KeyCredentialManager::RequestCreateAsync(
        &name,
        KeyCredentialCreationOption::ReplaceExisting,
    )
    .map_err(|e| anyhow!("{}", e))?
    .get()
    .map_err(|e| anyhow!("{}", e))?;
    let status = res.Status().map_err(|e| anyhow!("{}", e))?;
    if status == KeyCredentialStatus::Success {
        let _ = KeyCredentialManager::DeleteAsync(&name).and_then(|op| op.get());
        Ok(rws_core::t_cur(
            "Windows Hello PIN 凭据验证通过，TPM 容器状态正常",
            "Windows Hello PIN 認證驗證通過，TPM 容器狀態正常",
            "Windows Hello PIN verified successfully; TPM container is healthy",
        )
        .to_string())
    } else if status == KeyCredentialStatus::UserCanceled {
        Ok(rws_core::t_cur("已取消 Windows Hello 验证", "已取消 Windows Hello 驗證", "Windows Hello prompt cancelled").to_string())
    } else {
        Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("Windows Hello 凭据状态：{:?}", status),
                format!("Windows Hello 認證狀態：{:?}", status),
                format!("Windows Hello credential status: {:?}", status),
            )
        ))
    }
}

/// Enables Windows Biometric Service (`WbioSrvc`) and sets biometrics policy to Enabled.
pub fn enable_biometrics_service_and_policy() -> Result<()> {
    write_dword(Hive::Hklm, r"SOFTWARE\Policies\Microsoft\Biometrics", "Enabled", 1)?;
    let _ = hidden_cmd("sc").args(["config", "WbioSrvc", "start=", "auto"]).output();
    let _ = hidden_cmd("sc").args(["start", "WbioSrvc"]).output();
    Ok(())
}

/// Enables Windows Convenience PIN logon policy (`AllowDomainPINLogon = 1`) and starts `NgcSvc`.
pub fn enable_convenience_pin_policy() -> Result<()> {
    write_dword(
        Hive::Hklm,
        r"SOFTWARE\Policies\Microsoft\Windows\System",
        "AllowDomainPINLogon",
        1,
    )?;
    let _ = hidden_cmd("sc").args(["start", "NgcSvc"]).output();
    let _ = hidden_cmd("sc").args(["start", "NgcCtnrSvc"]).output();
    Ok(())
}

/// Queries full, real Windows Hello hardware, TPM, SID, WinBio, and WebAuthn/FIDO2 state.
pub fn query_windows_hello_detail() -> WindowsHelloDetailState {
    let current_sid = query_current_user_sid();
    let is_builtin_admin = is_builtin_admin_sid(&current_sid);
    let biometrics_policy_enabled = read_dword(
        Hive::Hklm,
        r"SOFTWARE\Policies\Microsoft\Biometrics",
        "Enabled",
    )
    .unwrap_or(1)
        != 0;
    let pin_policy_enabled = read_dword(
        Hive::Hklm,
        r"SOFTWARE\Policies\Microsoft\PassportForWork",
        "Enabled",
    )
    .unwrap_or(1)
        != 0;

    // Single fast PowerShell query for TPM, services, camera/FIDO2 PnP, and local user password requirement
    let ps = r#"[Console]::OutputEncoding=[System.Text.Encoding]::UTF8
$tpm = Get-Tpm -ErrorAction SilentlyContinue
$tp = if($tpm -and $tpm.TpmPresent){'1'}else{'0'}
$tr = if($tpm -and $tpm.TpmReady){'1'}else{'0'}
$wb = if((Get-Service WbioSrvc -ErrorAction SilentlyContinue).Status -eq 'Running'){'1'}else{'0'}
$ng = if((Get-Service NgcSvc -ErrorAction SilentlyContinue).Status -eq 'Running'){'1'}else{'0'}
$u = Get-LocalUser -Name $env:USERNAME -ErrorAction SilentlyContinue
$hasPwd = if($u -and ($u.PasswordLastSet -ne $null -or $u.PrincipalSource -eq 'MicrosoftAccount')){'1'}else{'0'}
$cams = (Get-PnpDevice -Class Camera -Status OK -ErrorAction SilentlyContinue | Select-Object -ExpandProperty FriendlyName) -join ';'
$fido = (Get-PnpDevice -Class HIDClass,SecurityDevices,SmartCardReader -Status OK -ErrorAction SilentlyContinue | Where-Object { $_.FriendlyName -match 'FIDO|YubiKey|Security Key|Feitian|SoloKey|Nitrokey|U2F' } | Select-Object -ExpandProperty FriendlyName) -join ';'
Write-Output "$tp|$tr|$wb|$ng|$hasPwd|$cams|$fido""#;

    let mut tpm_present = false;
    let mut tpm_ready = false;
    let mut wbiosrvc_running = false;
    let mut ngcsvc_running = false;
    let mut has_local_password = false;
    let mut cameras_joined = String::new();
    let mut fido_devices = Vec::new();

    if let Ok(out) = hidden_cmd("powershell")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", ps])
        .output()
    {
        let text = decode_cmd_output(&out.stdout);
        if let Some(line) = text.lines().last() {
            let parts: Vec<&str> = line.split('|').collect();
            if parts.len() >= 7 {
                tpm_present = parts[0].trim() == "1";
                tpm_ready = parts[1].trim() == "1";
                wbiosrvc_running = parts[2].trim() == "1";
                ngcsvc_running = parts[3].trim() == "1";
                has_local_password = parts[4].trim() == "1";
                cameras_joined = parts[5].trim().to_string();
                fido_devices = parts[6]
                    .split(';')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
            }
        }
    }

    let face_units = winbio_enum_units(WINBIO_TYPE_FACIAL_FEATURES);
    let fp_units = winbio_enum_units(WINBIO_TYPE_FINGERPRINT);
    let key_cred_ok = query_key_credential_supported();
    let (webauthn_api_version, platform_auth_available) = query_webauthn_info();

    // 1. Face Recognition
    let (face_unit_id, face_sensor_name) = face_units
        .first()
        .cloned()
        .unwrap_or_else(|| (0, String::new()));
    let face_enrolled = if face_unit_id != 0 {
        winbio_enrollment_count(WINBIO_TYPE_FACIAL_FEATURES, face_unit_id) > 0
    } else {
        false
    };
    let face_available = !is_builtin_admin && biometrics_policy_enabled && !face_units.is_empty();
    let face_reason = if is_builtin_admin {
        rws_core::t_cur(
            "内置 Administrator 账户默认不支持 Windows Hello 面部识别；请创建或切换到常规账户后使用。",
            "內建 Administrator 帳戶預設不支援 Windows Hello 臉部辨識；請建立或切換至一般帳戶後使用。",
            "Windows Hello Face is unavailable on the built-in Administrator account. Switch to a regular account.",
        )
        .to_string()
    } else if !biometrics_policy_enabled {
        rws_core::t_cur(
            "系统策略已禁用生物识别登录，点击下方按钮可立即启用。",
            "系統原則已停用生物辨識登入，點擊下方按鈕可立即啟用。",
            "Biometric sign-in is disabled by system policy.",
        )
        .to_string()
    } else if face_units.is_empty() {
        if cameras_joined.is_empty() {
            rws_core::t_cur(
                "我们找不到兼容 Windows Hello 面部识别的红外摄像头。",
                "找不到相容於 Windows Hello 臉部辨識的紅外線攝影機。",
                "We couldn't find a camera compatible with Windows Hello Face.",
            )
            .to_string()
        } else {
            rws_core::t_cur_owned(
                format!("我们找不到兼容 Windows Hello 面部识别的红外摄像头（当前仅检测到普通摄像头：{}）。", cameras_joined),
                format!("找不到相容於 Windows Hello 臉部辨識的紅外線攝影機（目前僅偵測到一般攝影機：{}）。", cameras_joined),
                format!("No Windows Hello IR camera found (detected standard camera only: {}).", cameras_joined),
            )
        }
    } else {
        rws_core::t_cur_owned(
            format!("检测到红外人脸识别设备：{}", face_sensor_name),
            format!("偵測到紅外線臉部辨識裝置：{}", face_sensor_name),
            format!("Detected Windows Hello IR sensor: {}", face_sensor_name),
        )
    };

    // 2. Fingerprint Recognition
    let (fingerprint_unit_id, fingerprint_sensor_name) = fp_units
        .first()
        .cloned()
        .unwrap_or_else(|| (0, String::new()));
    let fingerprint_enrolled_count = if fingerprint_unit_id != 0 {
        winbio_enrollment_count(WINBIO_TYPE_FINGERPRINT, fingerprint_unit_id)
    } else {
        0
    };
    let fingerprint_available =
        !is_builtin_admin && biometrics_policy_enabled && !fp_units.is_empty();
    let fingerprint_reason = if is_builtin_admin {
        rws_core::t_cur(
            "内置 Administrator 账户默认不支持 Windows Hello 指纹识别；请创建或切换到常规账户后使用。",
            "內建 Administrator 帳戶預設不支援 Windows Hello 指紋辨識；請建立或切換至一般帳戶後使用。",
            "Windows Hello Fingerprint is unavailable on the built-in Administrator account.",
        )
        .to_string()
    } else if !biometrics_policy_enabled {
        rws_core::t_cur(
            "系统策略已禁用生物识别登录，点击下方按钮可立即启用。",
            "系統原則已停用生物辨識登入，點擊下方按鈕可立即啟用。",
            "Biometric sign-in is disabled by system policy.",
        )
        .to_string()
    } else if fp_units.is_empty() {
        rws_core::t_cur(
            "我们找不到兼容 Windows Hello 指纹的指纹识别器。",
            "找不到相容於 Windows Hello 指紋的指紋辨識器。",
            "We couldn't find a fingerprint scanner compatible with Windows Hello Fingerprint.",
        )
        .to_string()
    } else {
        rws_core::t_cur_owned(
            format!(
                "指纹传感器：{} · 已录入 {} 枚指纹",
                fingerprint_sensor_name, fingerprint_enrolled_count
            ),
            format!(
                "指紋感應器：{} · 已登錄 {} 枚指紋",
                fingerprint_sensor_name, fingerprint_enrolled_count
            ),
            format!(
                "Fingerprint sensor: {} · {} finger(s) enrolled",
                fingerprint_sensor_name, fingerprint_enrolled_count
            ),
        )
    };

    // 3. PIN (Windows Hello)
    let pin_configured = !is_builtin_admin && key_cred_ok;
    let pin_available = !is_builtin_admin && pin_policy_enabled && has_local_password;
    let pin_reason = if is_builtin_admin {
        rws_core::t_cur(
            "Windows 安全机制禁止内置 Administrator 账户使用 Windows Hello PIN；请创建并登录常规管理员或标准账户后再配置 PIN。",
            "Windows 安全性機制禁止內建 Administrator 帳戶使用 Windows Hello PIN；請建立並登入一般管理員或標準帳戶後再設定 PIN。",
            "Windows disables Windows Hello PIN on the built-in Administrator account. Create or sign in with a regular account to use PIN.",
        )
        .to_string()
    } else if !pin_policy_enabled {
        rws_core::t_cur(
            "系统策略已禁用便捷 PIN 登录，点击下方按钮可立即启用。",
            "系統原則已停用便捷 PIN 登入，點擊下方按鈕可立即啟用。",
            "Convenience PIN sign-in is disabled by policy.",
        )
        .to_string()
    } else if !has_local_password {
        rws_core::t_cur(
            "必须先为当前账户添加登录密码，然后才能使用 Windows Hello PIN 登录。",
            "必須先為目前帳戶新增登入密碼，然後才能使用 Windows Hello PIN 登入。",
            "You must add a password before you can use Windows Hello PIN.",
        )
        .to_string()
    } else if pin_configured {
        rws_core::t_cur(
            "当前账户已配置 Windows Hello PIN（由 TPM 硬件安全芯片保护）。",
            "目前帳戶已設定 Windows Hello PIN（由 TPM 硬體安全晶片保護）。",
            "Windows Hello PIN is configured and protected by TPM.",
        )
        .to_string()
    } else {
        rws_core::t_cur(
            "已满足 TPM 与账户密码前置条件，可以启用或验证 Windows Hello PIN。",
            "已滿足 TPM 與帳戶密碼前置條件，可以啟用或驗證 Windows Hello PIN。",
            "TPM and account prerequisites are satisfied for Windows Hello PIN.",
        )
        .to_string()
    };

    WindowsHelloDetailState {
        current_sid,
        is_builtin_admin,
        has_local_password,
        tpm_present,
        tpm_ready,
        wbiosrvc_running,
        ngcsvc_running,
        biometrics_policy_enabled,
        pin_policy_enabled,
        face_available,
        face_enrolled,
        face_sensor_name,
        face_unit_id,
        face_reason,
        fingerprint_available,
        fingerprint_enrolled_count,
        fingerprint_sensor_name,
        fingerprint_unit_id,
        fingerprint_reason,
        pin_available,
        pin_configured,
        pin_reason,
        webauthn_api_version,
        platform_auth_available,
        fido_devices,
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_builtin_admin_sid_accurately() {
        assert!(is_builtin_admin_sid("S-1-5-21-3623811015-3361044348-30300820-500"));
        assert!(!is_builtin_admin_sid("S-1-5-21-3623811015-3361044348-30300820-1001"));
        assert!(!is_builtin_admin_sid("S-1-5-18"));
        assert!(!is_builtin_admin_sid(""));
    }

    #[test]
    fn queries_windows_hello_detail_safely() {
        let detail = query_windows_hello_detail();
        assert!(!detail.current_sid.is_empty(), "current user SID should resolve");
        assert!(
            detail.webauthn_api_version >= 1,
            "Windows 10/11 should report WebAuthn API version >= 1"
        );
        assert!(!detail.face_reason.is_empty());
        assert!(!detail.fingerprint_reason.is_empty());
        assert!(!detail.pin_reason.is_empty());
    }
}
