use crate::reg::{
    Hive, broadcast_setting_change, decode_cmd_output, delete_value, enum_string_values,
    enum_subkeys, hidden_cmd, read_dword, read_string, to_wide, write_dword, write_string,
};
use anyhow::{Result, anyhow};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::System::Shutdown::{EWX_LOGOFF, ExitWindowsEx, LockWorkStation};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FileOpenDialog, IFileOpenDialog, SIGDN_FILESYSPATH,
};
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_GETFILTERKEYS, SPI_GETSTICKYKEYS, SPI_SETFILTERKEYS, SPI_SETSTICKYKEYS, SPIF_SENDCHANGE,
    SPIF_UPDATEINIFILE, SystemParametersInfoW,
};
use windows::core::PCWSTR;

const LOCKSCREEN_CSP: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\PersonalizationCSP";
const FONTS_KEY: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Fonts";
const GPU_PREF_KEY: &str = r"Software\Microsoft\DirectX\UserGpuPreferences";
const GAMEDVR_CAPTURE_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\GameDVR";
const COLOR_FILTER_KEY: &str = r"Software\Microsoft\ColorFiltering";
const HIGH_CONTRAST_KEY: &str = r"Control Panel\Accessibility\HighContrast";
const KEYBOARD_PRELOAD: &str = r"Keyboard Layout\Preload";
const INTL_KEY: &str = r"Control Panel\International";
const SPEECH_KEY: &str = r"Software\Microsoft\Speech_OneCore\Settings\OnlineSpeechPrivacy";
const DYNAMIC_LOCK_KEY: &str = r"Software\Microsoft\Windows NT\CurrentVersion\Winlogon";
const WU_UX_KEY: &str = r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings";
const MSIX_REPO_KEY: &str =
    r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages";

/// Native Windows File Picker dialog (`IFileOpenDialog`) — returns selected absolute file path.
pub fn pick_file_dialog(title: &str, filter_name: &str, filter_spec: &str) -> Option<String> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let dlg: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let title_w = to_wide(title);
        let _ = dlg.SetTitle(PCWSTR(title_w.as_ptr()));
        let fname_w = to_wide(filter_name);
        let fspec_w = to_wide(filter_spec);
        let specs = [COMDLG_FILTERSPEC {
            pszName: PCWSTR(fname_w.as_ptr()),
            pszSpec: PCWSTR(fspec_w.as_ptr()),
        }];
        let _ = dlg.SetFileTypes(&specs);
        if let Ok(opts) = dlg.GetOptions() {
            let _ = dlg.SetOptions(opts | FOS_FILEMUSTEXIST | FOS_FORCEFILESYSTEM);
        }
        dlg.Show(None).ok()?;
        let item = dlg.GetResult().ok()?;
        let pw = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        pw.to_string().ok()
    }
}

pub fn read_lockscreen_image() -> String {
    read_string(Hive::Hklm, LOCKSCREEN_CSP, "LockScreenImagePath").unwrap_or_default()
}

pub fn set_lockscreen_image(path: &str) -> Result<()> {
    write_string(Hive::Hklm, LOCKSCREEN_CSP, "LockScreenImagePath", path)?;
    write_string(Hive::Hklm, LOCKSCREEN_CSP, "LockScreenImageUrl", path)?;
    write_dword(Hive::Hklm, LOCKSCREEN_CSP, "LockScreenImageStatus", 1)?;
    Ok(())
}

pub fn query_installed_fonts() -> Vec<(String, String)> {
    let mut fonts = enum_string_values(Hive::Hklm, FONTS_KEY);
    fonts.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    fonts
}

#[derive(Debug, Clone)]
pub struct MsixAppInfo {
    pub full_name: String,
    pub display_name: String,
}

pub fn query_msix_apps() -> Vec<MsixAppInfo> {
    let mut apps = Vec::new();
    for pkg in enum_subkeys(Hive::Hkcu, MSIX_REPO_KEY) {
        if pkg.starts_with("Microsoft.VCLibs")
            || pkg.starts_with("Microsoft.UI.Xaml")
            || pkg.starts_with("Microsoft.NET")
            || pkg.starts_with("Microsoft.WindowsAppRuntime")
        {
            continue;
        }
        let short = pkg.split('_').next().unwrap_or(&pkg).to_string();
        apps.push(MsixAppInfo {
            full_name: pkg,
            display_name: short,
        });
    }
    apps.sort_by(|a, b| a.display_name.to_lowercase().cmp(&b.display_name.to_lowercase()));
    apps
}

pub fn remove_msix_app(full_name: &str) -> Result<()> {
    let out = hidden_cmd("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &format!(
                "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; Remove-AppxPackage -Package '{}'",
                full_name.replace('\'', "''")
            ),
        ])
        .output()?;
    if out.status.success() {
        Ok(())
    } else {
        Err(anyhow!(
            "{}",
            rws_core::t_cur(
                "卸载商店应用失败（部分系统核心组件受保护）",
                "解除安裝市集應用程式失敗（部分系統核心元件受保護）",
                "Failed to uninstall Store app (some built-in system packages are protected)",
            )
        ))
    }
}

pub fn query_default_associations() -> Vec<(&'static str, String)> {
    let targets: &[(&'static str, &str)] = &[
        ("默认网页浏览器 (HTTP)", r"Software\Microsoft\Windows\Shell\Associations\UrlAssociations\http\UserChoice"),
        ("HTTPS 协议", r"Software\Microsoft\Windows\Shell\Associations\UrlAssociations\https\UserChoice"),
        ("PDF 文档 (.pdf)", r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.pdf\UserChoice"),
        ("纯文本 (.txt)", r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.txt\UserChoice"),
        ("图片 (.png)", r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.png\UserChoice"),
        ("视频 (.mp4)", r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.mp4\UserChoice"),
    ];
    targets
        .iter()
        .map(|&(label, key)| {
            let prog = read_string(Hive::Hkcu, key, "ProgId").unwrap_or_else(|| "系统默认".into());
            let friendly = crate::pers_apps_full::resolve_friendly_prog_id(&prog);
            (label, friendly)
        })
        .collect()
}

pub fn query_dynamic_lock() -> bool {
    read_dword(Hive::Hkcu, DYNAMIC_LOCK_KEY, "EnableGoodbye").unwrap_or(0) != 0
}

pub fn set_dynamic_lock(enabled: bool) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        DYNAMIC_LOCK_KEY,
        "EnableGoodbye",
        if enabled { 1 } else { 0 },
    )
}

pub fn lock_workstation() -> Result<()> {
    unsafe {
        LockWorkStation().map_err(|e| {
            anyhow!(
                "{}",
                crate::reg::format_windows_err(rws_core::t_cur("锁屏", "鎖定電腦", "Lock PC"), &e)
            )
        })
    }
}

pub fn sign_out_user() -> Result<()> {
    unsafe {
        ExitWindowsEx(EWX_LOGOFF, Default::default()).map_err(|e| {
            anyhow!(
                "{}",
                crate::reg::format_windows_err(rws_core::t_cur("注销", "登出", "Sign out"), &e)
            )
        })
    }
}

pub fn create_local_user(username: &str, password: &str) -> Result<String> {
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
    if out.status.success() {
        Ok(rws_core::t_cur_owned(
            format!("已成功创建本地用户「{}」", u),
            format!("已成功建立本機使用者「{}」", u),
            format!("Created local user \"{}\"", u),
        ))
    } else {
        let err_msg = decode_cmd_output(&out.stderr);
        let err_out = decode_cmd_output(&out.stdout);
        let detail = if !err_msg.trim().is_empty() {
            err_msg.trim().to_string()
        } else {
            err_out.trim().to_string()
        };
        Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("创建用户失败：{}", detail),
                format!("建立使用者失敗：{}", detail),
                format!("Failed to create user: {}", detail),
            )
        ))
    }
}

pub fn query_keyboard_layouts() -> Vec<(String, String)> {
    enum_string_values(Hive::Hkcu, KEYBOARD_PRELOAD)
        .into_iter()
        .map(|(order, klid)| {
            let name = match klid.to_lowercase().as_str() {
                "00000804" => "中文（简体，中国）".into(),
                "00000409" => "英语（美国）US Keyboard".into(),
                "00000404" => "中文（繁体，台湾）".into(),
                "00000411" => "日语 (Japanese)".into(),
                "00000412" => "韩语 (Korean)".into(),
                _ => format!("键盘布局 {}", klid),
            };
            (order, name)
        })
        .collect()
}

pub fn set_24h_time_format(h24: bool) -> Result<()> {
    write_string(
        Hive::Hkcu,
        INTL_KEY,
        "sShortTime",
        if h24 { "HH:mm" } else { "h:mm tt" },
    )?;
    write_string(
        Hive::Hkcu,
        INTL_KEY,
        "sTimeFormat",
        if h24 { "HH:mm:ss" } else { "h:mm:ss tt" },
    )?;
    broadcast_setting_change("intl");
    Ok(())
}

pub fn query_online_speech() -> bool {
    read_dword(Hive::Hkcu, SPEECH_KEY, "HasAccepted").unwrap_or(0) != 0
}

pub fn set_online_speech(enabled: bool) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        SPEECH_KEY,
        "HasAccepted",
        if enabled { 1 } else { 0 },
    )
}

#[derive(Debug, Clone)]
pub struct GpuAppPref {
    pub exe_path: String,
    pub mode: u32, // 0 = Auto, 1 = Power Saving, 2 = High Performance
}

pub fn query_gpu_app_prefs() -> Vec<GpuAppPref> {
    enum_string_values(Hive::Hkcu, GPU_PREF_KEY)
        .into_iter()
        .filter(|(k, _)| k.to_lowercase().ends_with(".exe"))
        .map(|(exe_path, val)| {
            let mode = if val.contains("GpuPreference=2") {
                2
            } else if val.contains("GpuPreference=1") {
                1
            } else {
                0
            };
            GpuAppPref { exe_path, mode }
        })
        .collect()
}

pub fn set_gpu_app_pref(exe_path: &str, mode: u32) -> Result<()> {
    write_string(
        Hive::Hkcu,
        GPU_PREF_KEY,
        exe_path,
        &format!("GpuPreference={};", mode.min(2)),
    )
}

pub fn remove_gpu_app_pref(exe_path: &str) -> Result<()> {
    delete_value(Hive::Hkcu, GPU_PREF_KEY, exe_path)
}

pub fn query_gamedvr_fps_60() -> bool {
    read_dword(Hive::Hkcu, GAMEDVR_CAPTURE_KEY, "VideoEncodingFrameRateMode").unwrap_or(0) == 1
}

pub fn set_gamedvr_fps_60(fps60: bool) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        GAMEDVR_CAPTURE_KEY,
        "VideoEncodingFrameRateMode",
        if fps60 { 1 } else { 0 },
    )
}

#[derive(Debug, Clone)]
pub struct ColorFilterState {
    pub enabled: bool,
    pub filter_type: u32, // 0=Grayscale,1=Invert,2=GrayscaleInvert,3=Deuteranopia,4=Protanopia,5=Tritanopia
    pub sticky_keys: bool,
    pub filter_keys: bool,
    pub high_contrast: bool,
}

#[repr(C)]
struct StickyKeysRaw {
    cb_size: u32,
    dw_flags: u32,
}

#[repr(C)]
struct FilterKeysRaw {
    cb_size: u32,
    dw_flags: u32,
    i_wait_msec: u32,
    i_delay_msec: u32,
    i_repeat_msec: u32,
    i_bounce_msec: u32,
}

pub fn query_color_filter_and_kbd() -> ColorFilterState {
    let enabled = read_dword(Hive::Hkcu, COLOR_FILTER_KEY, "Active").unwrap_or(0) != 0;
    let filter_type = read_dword(Hive::Hkcu, COLOR_FILTER_KEY, "FilterType").unwrap_or(0);
    let high_contrast = read_string(Hive::Hkcu, HIGH_CONTRAST_KEY, "Flags")
        .and_then(|s| s.parse::<u32>().ok())
        .map(|f| (f & 1) != 0)
        .unwrap_or(false);

    let mut sk = StickyKeysRaw {
        cb_size: std::mem::size_of::<StickyKeysRaw>() as u32,
        dw_flags: 0,
    };
    let mut fk = FilterKeysRaw {
        cb_size: std::mem::size_of::<FilterKeysRaw>() as u32,
        dw_flags: 0,
        i_wait_msec: 0,
        i_delay_msec: 0,
        i_repeat_msec: 0,
        i_bounce_msec: 0,
    };
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETSTICKYKEYS,
            sk.cb_size,
            Some(&mut sk as *mut _ as *mut _),
            Default::default(),
        );
        let _ = SystemParametersInfoW(
            SPI_GETFILTERKEYS,
            fk.cb_size,
            Some(&mut fk as *mut _ as *mut _),
            Default::default(),
        );
    }
    ColorFilterState {
        enabled,
        filter_type,
        sticky_keys: (sk.dw_flags & 1) != 0,
        filter_keys: (fk.dw_flags & 1) != 0,
        high_contrast,
    }
}

const AT_CONFIG_CF_KEY: &str =
    r"Software\Microsoft\Windows NT\CurrentVersion\Accessibility\ATConfig\colorfiltering";
const AT_ROOT_KEY: &str = r"Software\Microsoft\Windows NT\CurrentVersion\Accessibility";
const WNF_EOA_COLORFILTER_CHANGED: u64 = 0x4187_0128_A3BC_2035;

/// 5x5 DWM color transformation matrix (`MAGCOLOREFFECT`) used by `user32!SetDesktopColorTransform`.
#[repr(C)]
struct DesktopColorEffect {
    transform: [f32; 25],
}

fn color_filter_matrix(enabled: bool, filter_type: u32) -> DesktopColorEffect {
    let m: [f32; 25] = if !enabled {
        [
            1.0, 0.0, 0.0, 0.0, 0.0,
            0.0, 1.0, 0.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 0.0, 1.0, 0.0,
            0.0, 0.0, 0.0, 0.0, 1.0,
        ]
    } else {
        match filter_type {
            // 0: Grayscale (Rec.601 luminance)
            0 => [
                0.299, 0.299, 0.299, 0.0, 0.0,
                0.587, 0.587, 0.587, 0.0, 0.0,
                0.114, 0.114, 0.114, 0.0, 0.0,
                0.0,   0.0,   0.0,   1.0, 0.0,
                0.0,   0.0,   0.0,   0.0, 1.0,
            ],
            // 1: Inverted
            1 => [
                -1.0,  0.0,  0.0, 0.0, 0.0,
                 0.0, -1.0,  0.0, 0.0, 0.0,
                 0.0,  0.0, -1.0, 0.0, 0.0,
                 0.0,  0.0,  0.0, 1.0, 0.0,
                 1.0,  1.0,  1.0, 0.0, 1.0,
            ],
            // 2: Grayscale Inverted
            2 => [
                -0.299, -0.299, -0.299, 0.0, 0.0,
                -0.587, -0.587, -0.587, 0.0, 0.0,
                -0.114, -0.114, -0.114, 0.0, 0.0,
                 0.0,    0.0,    0.0,   1.0, 0.0,
                 1.0,    1.0,    1.0,   0.0, 1.0,
            ],
            // 3: Deuteranopia (red-green, green weak)
            3 => [
                1.0,   0.0,   0.0,  0.0, 0.0,
                0.494, 0.506, 0.0,  0.0, 0.0,
                0.0,   0.45,  0.55, 0.0, 0.0,
                0.0,   0.0,   0.0,  1.0, 0.0,
                0.0,   0.0,   0.0,  0.0, 1.0,
            ],
            // 4: Protanopia (red-green, red weak)
            4 => [
                0.567, 0.433, 0.0,   0.0, 0.0,
                0.558, 0.442, 0.0,   0.0, 0.0,
                0.0,   0.242, 0.758, 0.0, 0.0,
                0.0,   0.0,   0.0,   1.0, 0.0,
                0.0,   0.0,   0.0,   0.0, 1.0,
            ],
            // 5: Tritanopia (blue-yellow)
            _ => [
                0.95, 0.05,  0.0,   0.0, 0.0,
                0.0,  0.433, 0.567, 0.0, 0.0,
                0.0,  0.475, 0.525, 0.0, 0.0,
                0.0,  0.0,   0.0,   1.0, 0.0,
                0.0,  0.0,   0.0,   0.0, 1.0,
            ],
        }
    };
    DesktopColorEffect { transform: m }
}

fn apply_desktop_color_transform(effect: &DesktopColorEffect) -> bool {
    use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    use windows::core::PCSTR;
    type SetDesktopColorTransformFn = unsafe extern "system" fn(*const DesktopColorEffect) -> i32;
    unsafe {
        let u32_w = to_wide("user32.dll");
        if let Ok(hmod) = GetModuleHandleW(PCWSTR(u32_w.as_ptr())) {
            if let Some(proc_ptr) =
                GetProcAddress(hmod, PCSTR(b"SetDesktopColorTransform\0".as_ptr()))
            {
                let func: SetDesktopColorTransformFn = std::mem::transmute(proc_ptr);
                return func(effect as *const DesktopColorEffect) != 0;
            }
        }
    }
    false
}

fn update_at_configuration(enable_colorfilter: bool) {
    let cur = read_string(Hive::Hkcu, AT_ROOT_KEY, "Configuration").unwrap_or_default();
    let mut items: Vec<&str> = cur
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("colorfiltering"))
        .collect();
    if enable_colorfilter {
        items.push("colorfiltering");
    }
    let _ = write_string(Hive::Hkcu, AT_ROOT_KEY, "Configuration", &items.join(","));
}

pub fn set_color_filter(enabled: bool, filter_type: u32) -> Result<()> {
    let ft = filter_type.min(5);
    let active_v = if enabled { 1 } else { 0 };
    write_dword(Hive::Hkcu, COLOR_FILTER_KEY, "Active", active_v)?;
    write_dword(Hive::Hkcu, COLOR_FILTER_KEY, "FilterType", ft)?;
    let _ = write_dword(Hive::Hkcu, COLOR_FILTER_KEY, "HotkeyEnabled", 1);
    let _ = write_dword(Hive::Hkcu, AT_CONFIG_CF_KEY, "Active", active_v);
    let _ = write_dword(Hive::Hkcu, AT_CONFIG_CF_KEY, "FilterType", ft);
    update_at_configuration(enabled);

    // Directly apply live DWM color transform via user32!SetDesktopColorTransform
    // (same kernel/DWM API invoked by Windows AtBroker.exe — takes effect in <1ms!).
    let effect = color_filter_matrix(enabled, ft);
    let applied = apply_desktop_color_transform(&effect);
    crate::accessibility::publish_wnf_state(WNF_EOA_COLORFILTER_CHANGED);
    broadcast_setting_change("ColorFiltering");
    if !applied {
        return Err(anyhow!(
            "{}",
            rws_core::t_cur(
                "未能应用桌面颜色滤镜（当前显示驱动或系统版本不支持 DWM 色彩矩阵）",
                "無法套用桌面色彩濾鏡（目前顯示驅動或系統版本不支援 DWM 色彩矩陣）",
                "Failed to apply desktop color filter (DWM color transform unsupported)",
            )
        ));
    }
    Ok(())
}

pub fn set_sticky_keys(enabled: bool) -> Result<()> {
    const SKF_STICKYKEYSON: u32 = 0x0000_0001;
    const SKF_AVAILABLE: u32 = 0x0000_0002;

    let mut sk = StickyKeysRaw {
        cb_size: std::mem::size_of::<StickyKeysRaw>() as u32,
        dw_flags: 0,
    };
    unsafe {
        // Read current flags first to preserve Hotkey / AudibleFeedback / Indicator settings!
        let _ = SystemParametersInfoW(
            SPI_GETSTICKYKEYS,
            sk.cb_size,
            Some(&mut sk as *mut _ as *mut _),
            Default::default(),
        );
    }
    sk.dw_flags |= SKF_AVAILABLE;
    if enabled {
        sk.dw_flags |= SKF_STICKYKEYSON;
    } else {
        sk.dw_flags &= !SKF_STICKYKEYSON;
    }
    unsafe {
        SystemParametersInfoW(
            SPI_SETSTICKYKEYS,
            sk.cb_size,
            Some(&mut sk as *mut _ as *mut _),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
        .map_err(|e| {
            anyhow!(
                "{}",
                crate::reg::format_windows_err(rws_core::t_cur("设置粘滞键", "設定相黏鍵", "Set Sticky Keys"), &e)
            )
        })
    }
}

pub fn set_filter_keys(enabled: bool) -> Result<()> {
    const FKF_FILTERKEYSON: u32 = 0x0000_0001;
    const FKF_AVAILABLE: u32 = 0x0000_0002;

    let mut fk = FilterKeysRaw {
        cb_size: std::mem::size_of::<FilterKeysRaw>() as u32,
        dw_flags: 0,
        i_wait_msec: 0,
        i_delay_msec: 0,
        i_repeat_msec: 0,
        i_bounce_msec: 0,
    };
    unsafe {
        // Read current flags & timings first so we never corrupt user timings or fail validation!
        let _ = SystemParametersInfoW(
            SPI_GETFILTERKEYS,
            fk.cb_size,
            Some(&mut fk as *mut _ as *mut _),
            Default::default(),
        );
    }
    fk.dw_flags |= FKF_AVAILABLE;
    if enabled {
        fk.dw_flags |= FKF_FILTERKEYSON;
    } else {
        fk.dw_flags &= !FKF_FILTERKEYSON;
    }
    // Windows requires either bounce mode OR slow/repeat mode (never both non-zero, never all zero).
    if fk.i_bounce_msec > 0 {
        fk.i_wait_msec = 0;
        fk.i_delay_msec = 0;
        fk.i_repeat_msec = 0;
    } else if fk.i_wait_msec == 0 && fk.i_delay_msec == 0 && fk.i_repeat_msec == 0 {
        fk.i_wait_msec = 1000;
        fk.i_delay_msec = 1000;
        fk.i_repeat_msec = 500;
    }
    unsafe {
        SystemParametersInfoW(
            SPI_SETFILTERKEYS,
            fk.cb_size,
            Some(&mut fk as *mut _ as *mut _),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
        .map_err(|e| {
            anyhow!(
                "{}",
                crate::reg::format_windows_err(rws_core::t_cur("设置筛选键", "設定篩選鍵", "Set Filter Keys"), &e)
            )
        })
    }
}

pub fn set_firewall_profile(profile: &str, enabled: bool) -> Result<()> {
    let out = hidden_cmd("netsh")
        .args([
            "advfirewall",
            "set",
            profile,
            "state",
            if enabled { "on" } else { "off" },
        ])
        .output()?;
    if out.status.success() {
        Ok(())
    } else {
        Err(anyhow!(
            "{}",
            rws_core::t_cur(
                "修改防火墙状态失败（需要管理员权限）",
                "修改防火牆狀態失敗（需要系統管理員權限）",
                "Failed to update Firewall state (Administrator privileges required)",
            )
        ))
    }
}

pub fn run_defender_quick_scan() -> Result<String> {
    let mp = r"C:\Program Files\Windows Defender\MpCmdRun.exe";
    hidden_cmd(mp)
        .args(["-Scan", "-ScanType", "1"])
        .spawn()
        .map_err(|e| {
            anyhow!(
                "{}",
                rws_core::t_cur_owned(
                    format!("启动安全扫描失败：{}", e),
                    format!("啟動安全掃描失敗：{}", e),
                    format!("Failed to start security scan: {}", e),
                )
            )
        })?;
    Ok(rws_core::t_cur(
        "已在后台启动 Windows 安全中心快速扫描",
        "已在背景啟動 Windows 安全性快速掃描",
        "Windows Security quick scan started in background",
    )
    .into())
}

#[derive(Debug, Clone)]
pub struct UpdateHistoryItem {
    pub title: String,
    pub date: String,
}

pub fn query_update_history() -> Vec<UpdateHistoryItem> {
    let out = hidden_cmd("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; $OutputEncoding=[System.Text.Encoding]::UTF8; $s=(New-Object -ComObject Microsoft.Update.Session).CreateUpdateSearcher(); $c=[Math]::Min(40,$s.GetTotalHistoryCount()); if($c -gt 0){ $s.QueryHistory(0,$c) | ForEach-Object { ($_.Date.ToString('yyyy-MM-dd')) + '|' + $_.Title } }",
        ])
        .output();
    let Ok(o) = out else {
        return Vec::new();
    };
    let text = decode_cmd_output(&o.stdout);
    let mut seen = std::collections::HashSet::new();
    let mut items = Vec::new();
    for line in text.lines() {
        let Some((date, title)) = line.split_once('|') else {
            continue;
        };
        let d = date.trim().to_string();
        let t = title.trim().to_string();
        if t.is_empty() {
            continue;
        }
        if seen.insert((d.clone(), t.clone())) {
            items.push(UpdateHistoryItem { date: d, title: t });
            if items.len() >= 25 {
                break;
            }
        }
    }
    items
}

#[derive(Debug, Clone)]
pub struct PendingWindowsUpdate {
    pub title: String,
    pub size_mb: f64,
}

#[derive(Debug, Clone)]
pub struct WuScanResult {
    pub checked_at: String,
    pub updates: Vec<PendingWindowsUpdate>,
    pub error: Option<String>,
}

/// Scans for available Windows updates via WUA COM (`Microsoft.Update.Session`) and triggers `UsoClient`.
pub fn scan_pending_windows_updates() -> WuScanResult {
    let _ = hidden_cmd("UsoClient").arg("StartInteractiveScan").spawn();
    let now = chrono::Local::now().format("%H:%M:%S").to_string();
    let out = hidden_cmd("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; $OutputEncoding=[System.Text.Encoding]::UTF8; try { $s=(New-Object -ComObject Microsoft.Update.Session).CreateUpdateSearcher(); $r=$s.Search('IsInstalled=0 and IsHidden=0'); foreach($u in $r.Updates){ $mb=[Math]::Round(($u.MaxDownloadSize/1MB),1); Write-Output ($u.Title + '|' + $mb) } } catch { Write-Error $_.Exception.Message; exit 1 }",
        ])
        .output();
    match out {
        Ok(o) if o.status.success() => {
            let text = decode_cmd_output(&o.stdout);
            let mut updates = Vec::new();
            for line in text.lines() {
                if let Some((title, mb_s)) = line.split_once('|') {
                    let t = title.trim();
                    if !t.is_empty() {
                        updates.push(PendingWindowsUpdate {
                            title: t.to_string(),
                            size_mb: mb_s.trim().parse().unwrap_or(0.0),
                        });
                    }
                }
            }
            WuScanResult {
                checked_at: now,
                updates,
                error: None,
            }
        }
        Ok(o) => {
            let err = decode_cmd_output(&o.stderr).trim().to_string();
            WuScanResult {
                checked_at: now,
                updates: Vec::new(),
                error: Some(if err.is_empty() {
                    rws_core::t_cur(
                        "检查更新超时或 Windows Update 服务暂不可用",
                        "檢查更新逾時或 Windows Update 服務暫不可用",
                        "Update check timed out or Windows Update service unavailable",
                    )
                    .into()
                } else {
                    err
                }),
            }
        }
        Err(e) => WuScanResult {
            checked_at: now,
            updates: Vec::new(),
            error: Some(e.to_string()),
        },
    }
}

pub fn trigger_native_update_scan() -> Result<String> {
    let _ = hidden_cmd("UsoClient").arg("StartInteractiveScan").spawn();
    Ok(rws_core::t_cur(
        "已开始在后台检查 Windows 更新",
        "已開始在背景檢查 Windows 更新",
        "Checking for Windows updates in background",
    )
    .into())
}

pub fn query_active_hours() -> (u32, u32) {
    let start = read_dword(Hive::Hklm, WU_UX_KEY, "ActiveHoursStart").unwrap_or(8);
    let end = read_dword(Hive::Hklm, WU_UX_KEY, "ActiveHoursEnd").unwrap_or(23);
    (start.min(23), end.min(23))
}

pub fn set_active_hours(start: u32, end: u32) -> Result<()> {
    write_dword(Hive::Hklm, WU_UX_KEY, "ActiveHoursStart", start.min(23))?;
    write_dword(Hive::Hklm, WU_UX_KEY, "ActiveHoursEnd", end.min(23))?;
    Ok(())
}
