use crate::reg::{
    Hive, broadcast_setting_change, delete_value, enum_string_values, enum_subkeys, read_dword,
    read_string, to_wide, write_dword, write_string,
};
use anyhow::{Result, anyhow};
use std::process::Command;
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
    let out = Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &format!("Remove-AppxPackage -Package '{}'", full_name.replace('\'', "''")),
        ])
        .output()?;
    if out.status.success() {
        Ok(())
    } else {
        Err(anyhow!("卸载商店应用失败（部分系统核心包受保护）"))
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
            (label, prog)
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
    unsafe { LockWorkStation().map_err(|e| anyhow!("锁屏失败: {}", e)) }
}

pub fn sign_out_user() -> Result<()> {
    unsafe { ExitWindowsEx(EWX_LOGOFF, Default::default()).map_err(|e| anyhow!("注销失败: {}", e)) }
}

pub fn create_local_user(username: &str, password: &str) -> Result<String> {
    let u = username.trim();
    if u.is_empty() {
        return Err(anyhow!("用户名不能为空"));
    }
    let out = Command::new("net")
        .args(["user", u, password, "/add"])
        .output()?;
    if out.status.success() {
        Ok(format!("已创建本地用户「{}」", u))
    } else {
        Err(anyhow!(
            "创建用户失败: {}",
            String::from_utf8_lossy(&out.stderr)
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

pub fn set_color_filter(enabled: bool, filter_type: u32) -> Result<()> {
    write_dword(Hive::Hkcu, COLOR_FILTER_KEY, "Active", if enabled { 1 } else { 0 })?;
    write_dword(Hive::Hkcu, COLOR_FILTER_KEY, "FilterType", filter_type.min(5))?;
    broadcast_setting_change("ColorFiltering");
    Ok(())
}

pub fn set_sticky_keys(enabled: bool) -> Result<()> {
    let mut sk = StickyKeysRaw {
        cb_size: std::mem::size_of::<StickyKeysRaw>() as u32,
        dw_flags: if enabled { 0x1 | 0x2 } else { 0x2 },
    };
    unsafe {
        SystemParametersInfoW(
            SPI_SETSTICKYKEYS,
            sk.cb_size,
            Some(&mut sk as *mut _ as *mut _),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
        .map_err(|e| anyhow!("设置粘滞键失败: {}", e))
    }
}

pub fn set_filter_keys(enabled: bool) -> Result<()> {
    let mut fk = FilterKeysRaw {
        cb_size: std::mem::size_of::<FilterKeysRaw>() as u32,
        dw_flags: if enabled { 0x1 | 0x2 } else { 0x2 },
        i_wait_msec: 1000,
        i_delay_msec: 1000,
        i_repeat_msec: 500,
        i_bounce_msec: 0,
    };
    unsafe {
        SystemParametersInfoW(
            SPI_SETFILTERKEYS,
            fk.cb_size,
            Some(&mut fk as *mut _ as *mut _),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
        .map_err(|e| anyhow!("设置筛选键失败: {}", e))
    }
}

pub fn set_firewall_profile(profile: &str, enabled: bool) -> Result<()> {
    let out = Command::new("netsh")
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
        Err(anyhow!("修改防火墙状态失败（需管理员权限）"))
    }
}

pub fn run_defender_quick_scan() -> Result<String> {
    let mp = r"C:\Program Files\Windows Defender\MpCmdRun.exe";
    Command::new(mp)
        .args(["-Scan", "-ScanType", "1"])
        .spawn()
        .map_err(|e| anyhow!("启动 Defender 快速扫描失败: {}", e))?;
    Ok("已在后台启动 Windows Defender 快速病毒扫描".into())
}

#[derive(Debug, Clone)]
pub struct UpdateHistoryItem {
    pub title: String,
    pub date: String,
}

pub fn query_update_history() -> Vec<UpdateHistoryItem> {
    let out = Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            "$s=(New-Object -ComObject Microsoft.Update.Session).CreateUpdateSearcher(); $c=[Math]::Min(15,$s.GetTotalHistoryCount()); if($c -gt 0){ $s.QueryHistory(0,$c) | ForEach-Object { ($_.Date.ToString('yyyy-MM-dd')) + '|' + $_.Title } }",
        ])
        .output();
    let Ok(o) = out else {
        return Vec::new();
    };
    let text = String::from_utf8_lossy(&o.stdout);
    text.lines()
        .filter_map(|line| {
            let (date, title) = line.split_once('|')?;
            if title.trim().is_empty() {
                None
            } else {
                Some(UpdateHistoryItem {
                    date: date.trim().to_string(),
                    title: title.trim().to_string(),
                })
            }
        })
        .collect()
}

pub fn trigger_native_update_scan() -> Result<String> {
    let _ = Command::new("UsoClient").arg("StartInteractiveScan").spawn();
    Ok("已向 Windows Update 引擎发送后台检查更新指令".into())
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
