use crate::reg::{
    Hive, broadcast_setting_change, decode_cmd_output, delete_value, enum_string_values,
    format_windows_err, hidden_cmd, read_binary, read_dword, read_string, to_wide, write_binary,
    write_dword, write_string,
};
use anyhow::{Result, anyhow};
use std::path::Path;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::Graphics::Gdi::AddFontResourceW;
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::UI::Shell::{
    ABM_GETSTATE, ABM_SETSTATE, ABS_ALWAYSONTOP, ABS_AUTOHIDE, APPBARDATA, DesktopWallpaper,
    IDesktopWallpaper, IShellItemArray, OPENASINFO, SHAppBarMessage, SHCNE_ASSOCCHANGED,
    SHCNF_IDLIST, SHChangeNotify, SHCreateShellItemArrayFromIDLists, SHOpenWithDialog,
    SHParseDisplayName, DESKTOP_SLIDESHOW_OPTIONS, DSO_SHUFFLEIMAGES,
};
use windows::Win32::UI::WindowsAndMessaging::{
    HWND_BROADCAST, SMTO_ABORTIFHUNG, SPI_SETSCREENSAVEACTIVE, SPI_SETSCREENSAVETIMEOUT,
    SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SendMessageTimeoutW, SystemParametersInfoW, WM_FONTCHANGE,
};
use windows::core::PCWSTR;

// ============================================================================
// 23–30. Personalization: Slideshow, Spotlight, Screensaver, Taskbar Extras,
//        Desktop Icons, Install Font, Dynamic Lighting
// ============================================================================

#[derive(Debug, Clone)]
pub struct PersonalizationExtrasState {
    pub slideshow_folder: String,
    pub slideshow_interval_mins: u32,
    pub slideshow_shuffle: bool,
    pub desktop_spotlight: bool,
    pub lockscreen_spotlight: bool,
    pub screensaver_exe: String,
    pub screensaver_timeout_mins: u32,
    pub screensaver_secure: bool,
    pub taskbar_auto_hide: bool,
    pub taskbar_multi_monitor: bool,
    pub taskbar_show_seconds: bool,
    pub start_fullscreen: bool,
    pub icon_this_pc: bool,
    pub icon_recycle_bin: bool,
    pub icon_control_panel: bool,
    pub icon_network: bool,
    pub icon_user_files: bool,
    pub dynamic_lighting_enabled: bool,
    pub dynamic_lighting_ambient: bool,
    pub dynamic_lighting_brightness: u32,
}

const SLIDESHOW_KEY: &str = r"Control Panel\Personalization\Desktop Slideshow";
const DESKTOP_KEY: &str = r"Control Panel\Desktop";
const ADV_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const HIDE_ICONS_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\HideDesktopIcons\NewStartPanel";
const CDM_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";
const SPOTLIGHT_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\DesktopSpotlight\Settings";
const LIGHTING_KEY: &str = r"Software\Microsoft\Lighting";

pub const GUID_THIS_PC: &str = "{20D04FE0-3AEA-1069-A2D8-08002B30309D}";
pub const GUID_RECYCLE_BIN: &str = "{645FF040-5081-101B-9F08-00AA002F954E}";
pub const GUID_CONTROL_PANEL: &str = "{5399E694-6CE5-4D6C-8FCE-1D8870FDCBA0}";
pub const GUID_NETWORK: &str = "{F02C1A0D-BE21-4350-88B0-7367FC96EF3C}";
pub const GUID_USER_FILES: &str = "{59031a47-3f72-44a7-89c5-5595fe6b30ee}";

pub fn query_personalization_extras() -> PersonalizationExtrasState {
    let slideshow_folder = read_string(Hive::Hkcu, SLIDESHOW_KEY, "SlideshowFolder").unwrap_or_default();
    let interval_ms = read_dword(Hive::Hkcu, SLIDESHOW_KEY, "Interval").unwrap_or(1_800_000);
    let slideshow_interval_mins = (interval_ms / 60_000).max(1);
    let slideshow_shuffle = read_dword(Hive::Hkcu, SLIDESHOW_KEY, "Shuffle").unwrap_or(0) != 0;

    let desktop_spotlight = read_dword(Hive::Hkcu, SPOTLIGHT_KEY, "EnabledState").unwrap_or(0) != 0;
    let lockscreen_spotlight =
        read_dword(Hive::Hkcu, CDM_KEY, "RotatingLockScreenEnabled").unwrap_or(0) != 0;

    let screensaver_exe = read_string(Hive::Hkcu, DESKTOP_KEY, "SCRNSAVE.EXE").unwrap_or_default();
    let timeout_secs: u32 = read_string(Hive::Hkcu, DESKTOP_KEY, "ScreenSaveTimeOut")
        .and_then(|s| s.parse().ok())
        .unwrap_or(600);
    let screensaver_timeout_mins = (timeout_secs / 60).max(1);
    let screensaver_secure = read_string(Hive::Hkcu, DESKTOP_KEY, "ScreenSaverIsSecure")
        .map(|s| s == "1")
        .unwrap_or(false);

    let taskbar_auto_hide = unsafe {
        let mut abd = APPBARDATA {
            cbSize: std::mem::size_of::<APPBARDATA>() as u32,
            ..Default::default()
        };
        (SHAppBarMessage(ABM_GETSTATE, &mut abd) as u32 & ABS_AUTOHIDE) != 0
    };
    let taskbar_multi_monitor = read_dword(Hive::Hkcu, ADV_KEY, "MMTaskbarEnabled").unwrap_or(1) != 0;
    let taskbar_show_seconds =
        read_dword(Hive::Hkcu, ADV_KEY, "ShowSecondsInSystemClock").unwrap_or(0) != 0;
    let start_fullscreen = read_dword(Hive::Hkcu, ADV_KEY, "Start_Mode").unwrap_or(0) == 1
        || read_dword(
            Hive::Hkcu,
            r"Software\Microsoft\Windows\CurrentVersion\ImmersiveShell",
            "StartFullScreen",
        )
        .unwrap_or(0)
            != 0;

    // 0 = visible, 1 = hidden (Recycle Bin defaults to visible=0; others default hidden=1)
    let icon_this_pc = read_dword(Hive::Hkcu, HIDE_ICONS_KEY, GUID_THIS_PC).unwrap_or(1) == 0;
    let icon_recycle_bin = read_dword(Hive::Hkcu, HIDE_ICONS_KEY, GUID_RECYCLE_BIN).unwrap_or(0) == 0;
    let icon_control_panel =
        read_dword(Hive::Hkcu, HIDE_ICONS_KEY, GUID_CONTROL_PANEL).unwrap_or(1) == 0;
    let icon_network = read_dword(Hive::Hkcu, HIDE_ICONS_KEY, GUID_NETWORK).unwrap_or(1) == 0;
    let icon_user_files = read_dword(Hive::Hkcu, HIDE_ICONS_KEY, GUID_USER_FILES).unwrap_or(1) == 0;

    let dynamic_lighting_enabled =
        read_dword(Hive::Hkcu, LIGHTING_KEY, "AmbientLightingEnabled").unwrap_or(1) != 0;
    let dynamic_lighting_ambient =
        read_dword(Hive::Hkcu, LIGHTING_KEY, "ControlledByForegroundApp").unwrap_or(1) != 0;
    let dynamic_lighting_brightness =
        read_dword(Hive::Hkcu, LIGHTING_KEY, "Brightness").unwrap_or(80).min(100);

    PersonalizationExtrasState {
        slideshow_folder,
        slideshow_interval_mins,
        slideshow_shuffle,
        desktop_spotlight,
        lockscreen_spotlight,
        screensaver_exe,
        screensaver_timeout_mins,
        screensaver_secure,
        taskbar_auto_hide,
        taskbar_multi_monitor,
        taskbar_show_seconds,
        start_fullscreen,
        icon_this_pc,
        icon_recycle_bin,
        icon_control_panel,
        icon_network,
        icon_user_files,
        dynamic_lighting_enabled,
        dynamic_lighting_ambient,
        dynamic_lighting_brightness,
    }
}

pub fn set_wallpaper_slideshow(folder: &str, interval_mins: u32, shuffle: bool) -> Result<()> {
    let dir = folder.trim();
    if dir.is_empty() || !Path::new(dir).is_dir() {
        return Err(anyhow!(
            "{}",
            rws_core::t_cur("请先输入或选择有效的图片文件夹路径", "請先輸入或選擇有效的圖片資料夾路徑", "Enter or select a valid image folder path")
        ));
    }
    let ms = interval_mins.clamp(1, 1440) * 60_000;
    write_string(Hive::Hkcu, SLIDESHOW_KEY, "SlideshowFolder", dir)?;
    write_dword(Hive::Hkcu, SLIDESHOW_KEY, "Interval", ms)?;
    write_dword(Hive::Hkcu, SLIDESHOW_KEY, "Shuffle", if shuffle { 1 } else { 0 })?;

    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let dw: IDesktopWallpaper = CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL)
            .map_err(|e| anyhow!("{}", format_windows_err(rws_core::t_cur("启用幻灯片放映", "啟用投影片放映", "Enable slideshow"), &e)))?;
        let dir_w = to_wide(dir);
        let mut pidl = std::ptr::null_mut();
        SHParseDisplayName(PCWSTR(dir_w.as_ptr()), None, &mut pidl, 0, None)
            .map_err(|e| anyhow!("{}", format_windows_err(rws_core::t_cur("解析壁纸文件夹", "解析桌布資料夾", "Parse wallpaper folder"), &e)))?;
        let list = [pidl as *const _];
        let arr: IShellItemArray = SHCreateShellItemArrayFromIDLists(&list)
            .map_err(|e| anyhow!("{}", format_windows_err(rws_core::t_cur("创建幻灯片列表", "建立投影片清單", "Create slideshow items"), &e)))?;
        let _ = dw.Enable(true);
        dw.SetSlideshow(&arr)
            .map_err(|e| anyhow!("{}", format_windows_err(rws_core::t_cur("应用壁纸幻灯片", "套用桌布投影片", "Apply wallpaper slideshow"), &e)))?;
        let opt = if shuffle { DSO_SHUFFLEIMAGES } else { DESKTOP_SLIDESHOW_OPTIONS(0) };
        let _ = dw.SetSlideshowOptions(opt, ms);
    }
    Ok(())
}

pub fn set_desktop_spotlight(enabled: bool) -> Result<()> {
    write_dword(Hive::Hkcu, SPOTLIGHT_KEY, "EnabledState", if enabled { 1 } else { 0 })?;
    broadcast_setting_change("DesktopSpotlight");
    Ok(())
}

pub fn set_lockscreen_spotlight(enabled: bool) -> Result<()> {
    write_dword(Hive::Hkcu, CDM_KEY, "RotatingLockScreenEnabled", if enabled { 1 } else { 0 })?;
    write_dword(Hive::Hkcu, CDM_KEY, "RotatingLockScreenOverlayEnabled", if enabled { 1 } else { 0 })?;
    Ok(())
}

pub fn set_screensaver(scr_path: &str, timeout_mins: u32, secure: bool) -> Result<()> {
    let trimmed = scr_path.trim();
    let secs = timeout_mins.clamp(1, 240) * 60;
    if trimmed.is_empty() {
        let _ = delete_value(Hive::Hkcu, DESKTOP_KEY, "SCRNSAVE.EXE");
        unsafe {
            let _ = SystemParametersInfoW(
                SPI_SETSCREENSAVEACTIVE,
                0,
                None,
                SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
            );
        }
    } else {
        write_string(Hive::Hkcu, DESKTOP_KEY, "SCRNSAVE.EXE", trimmed)?;
        write_string(Hive::Hkcu, DESKTOP_KEY, "ScreenSaveTimeOut", &secs.to_string())?;
        write_string(
            Hive::Hkcu,
            DESKTOP_KEY,
            "ScreenSaverIsSecure",
            if secure { "1" } else { "0" },
        )?;
        unsafe {
            let _ = SystemParametersInfoW(
                SPI_SETSCREENSAVETIMEOUT,
                secs,
                None,
                SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
            );
            let _ = SystemParametersInfoW(
                SPI_SETSCREENSAVEACTIVE,
                1,
                None,
                SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
            );
        }
    }
    Ok(())
}

pub fn set_taskbar_auto_hide(enabled: bool) -> Result<()> {
    unsafe {
        let mut abd = APPBARDATA {
            cbSize: std::mem::size_of::<APPBARDATA>() as u32,
            lParam: LPARAM(if enabled {
                (ABS_AUTOHIDE | ABS_ALWAYSONTOP) as isize
            } else {
                ABS_ALWAYSONTOP as isize
            }),
            ..Default::default()
        };
        SHAppBarMessage(ABM_SETSTATE, &mut abd);
    }
    // Also mirror into StuckRects3 for persistence
    let key = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StuckRects3";
    if let Some(mut bytes) = read_binary(Hive::Hkcu, key, "Settings") {
        if bytes.len() > 8 {
            if enabled {
                bytes[8] |= 0x01;
            } else {
                bytes[8] &= !0x01;
            }
            let _ = write_binary(Hive::Hkcu, key, "Settings", &bytes);
        }
    }
    Ok(())
}

pub fn set_taskbar_multi_monitor(enabled: bool) -> Result<()> {
    write_dword(Hive::Hkcu, ADV_KEY, "MMTaskbarEnabled", if enabled { 1 } else { 0 })?;
    broadcast_setting_change("TraySettings");
    Ok(())
}

pub fn set_taskbar_show_seconds(enabled: bool) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        ADV_KEY,
        "ShowSecondsInSystemClock",
        if enabled { 1 } else { 0 },
    )?;
    broadcast_setting_change("TraySettings");
    Ok(())
}

pub fn set_start_fullscreen(enabled: bool) -> Result<()> {
    write_dword(Hive::Hkcu, ADV_KEY, "Start_Mode", if enabled { 1 } else { 0 })?;
    let _ = write_dword(
        Hive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\ImmersiveShell",
        "StartFullScreen",
        if enabled { 1 } else { 0 },
    );
    broadcast_setting_change("Policy");
    Ok(())
}

pub fn set_desktop_icon_visible(guid: &str, visible: bool) -> Result<()> {
    write_dword(Hive::Hkcu, HIDE_ICONS_KEY, guid, if visible { 0 } else { 1 })?;
    unsafe {
        SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
    }
    Ok(())
}

pub fn install_font_file(src_path: &str) -> Result<String> {
    let p = Path::new(src_path.trim());
    if !p.exists() {
        return Err(anyhow!(
            "{}",
            rws_core::t_cur("所选字体文件不存在", "所選字型檔案不存在", "Selected font file does not exist")
        ));
    }
    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    if ext != "ttf" && ext != "otf" && ext != "ttc" {
        return Err(anyhow!(
            "{}",
            rws_core::t_cur("仅支持安装 .ttf / .otf / .ttc 字体文件", "僅支援安裝 .ttf / .otf / .ttc 字型檔案", "Only .ttf, .otf, and .ttc font files are supported")
        ));
    }
    let fname = p
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| anyhow!("Invalid font filename"))?
        .to_string();
    let stem = p.file_stem().and_then(|n| n.to_str()).unwrap_or(&fname);
    let local_app = std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(r"C:\Users\Default\AppData\Local"));
    let fonts_dir = local_app.join(r"Microsoft\Windows\Fonts");
    std::fs::create_dir_all(&fonts_dir)?;
    let dst = fonts_dir.join(&fname);
    std::fs::copy(p, &dst)?;

    let reg_label = format!("{} (TrueType)", stem);
    write_string(
        Hive::Hkcu,
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Fonts",
        &reg_label,
        &dst.to_string_lossy(),
    )?;
    let w = to_wide(&dst.to_string_lossy());
    unsafe {
        let _ = AddFontResourceW(PCWSTR(w.as_ptr()));
        let _ = SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_FONTCHANGE,
            WPARAM(0),
            LPARAM(0),
            SMTO_ABORTIFHUNG,
            150,
            None,
        );
    }
    Ok(stem.to_string())
}

pub fn set_dynamic_lighting(enabled: bool, ambient: bool, brightness: u32) -> Result<()> {
    write_dword(Hive::Hkcu, LIGHTING_KEY, "AmbientLightingEnabled", if enabled { 1 } else { 0 })?;
    write_dword(Hive::Hkcu, LIGHTING_KEY, "ControlledByForegroundApp", if ambient { 1 } else { 0 })?;
    write_dword(Hive::Hkcu, LIGHTING_KEY, "Brightness", brightness.min(100))?;
    Ok(())
}

// ============================================================================
// 31–33. Default App Chooser, Windows Optional Features (DISM), App Aliases
// ============================================================================

/// Opens Windows' native "Choose how to open this file/protocol" picker dialog (`SHOpenWithDialog`)
/// directly anchored over our own HWND so users can change default apps without jumping to stock Settings!
pub fn open_default_app_chooser(target_ext_or_uri: &str) -> Result<()> {
    let hwnd = crate::reg::find_current_process_main_hwnd();
    let sample_path = if target_ext_or_uri.starts_with('.') {
        let tmp = std::env::temp_dir().join(format!("rws_default_sample{}", target_ext_or_uri));
        let _ = std::fs::write(&tmp, "");
        tmp.to_string_lossy().to_string()
    } else {
        // For http/https protocols, open Windows default browser picker via OpenWith or sample .html
        let tmp = std::env::temp_dir().join("rws_default_browser.html");
        let _ = std::fs::write(&tmp, "<html></html>");
        tmp.to_string_lossy().to_string()
    };
    let w_file = to_wide(&sample_path);
    let info = OPENASINFO {
        pcszFile: PCWSTR(w_file.as_ptr()),
        pcszClass: PCWSTR::null(),
        oaifInFlags: windows::Win32::UI::Shell::OPEN_AS_INFO_FLAGS(0x0000_0001 | 0x0000_0002),
    };
    unsafe {
        SHOpenWithDialog(Some(hwnd), &info).map_err(|e| {
            anyhow!(
                "{}",
                format_windows_err(rws_core::t_cur("打开默认应用选择器", "開啟預設應用程式選擇器", "Open default app chooser"), &e)
            )
        })?;
    }
    Ok(())
}

#[derive(Debug, Clone)]
pub struct OptionalFeatureItem {
    pub name: String,
    pub display_name: String,
    pub installed: bool,
}

pub fn query_optional_features() -> Vec<OptionalFeatureItem> {
    let out = hidden_cmd("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; Get-WindowsCapability -Online -ErrorAction SilentlyContinue | Where-Object { $_.Name -match 'OpenSSH|WMIC|Rsat|Hello|Paint|WordPad|Notepad|StepsRecorder|VBSCRIPT|Snipping|NetFx|MathRecognizer|DirectX|Print' } | Select-Object -First 35 | ForEach-Object { $_.Name + '|' + $_.State }",
        ])
        .output();
    let Ok(o) = out else {
        return Vec::new();
    };
    let text = decode_cmd_output(&o.stdout);
    let mut items = Vec::new();
    for line in text.lines() {
        let Some((name, state)) = line.split_once('|') else { continue };
        let nm = name.trim();
        if nm.is_empty() {
            continue;
        }
        let pretty = nm.split("~~~~").next().unwrap_or(nm).replace('.', " · ");
        let installed = state.trim().eq_ignore_ascii_case("Installed");
        items.push(OptionalFeatureItem {
            name: nm.to_string(),
            display_name: pretty,
            installed,
        });
    }
    items.sort_by(|a, b| b.installed.cmp(&a.installed).then_with(|| a.display_name.cmp(&b.display_name)));
    items
}

pub fn set_optional_feature(feature_name: &str, install: bool) -> Result<()> {
    let verb = if install {
        "Add-WindowsCapability"
    } else {
        "Remove-WindowsCapability"
    };
    let out = hidden_cmd("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &format!(
                "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; {} -Online -Name '{}'",
                verb,
                feature_name.replace('\'', "''")
            ),
        ])
        .output()?;
    if out.status.success() {
        Ok(())
    } else {
        let d = decode_cmd_output(&out.stderr);
        Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("修改可选功能失败（需管理员权限）：{}", d.trim()),
                format!("修改選用功能失敗（需系統管理員權限）：{}", d.trim()),
                format!("Optional feature update failed (Administrator required): {}", d.trim()),
            )
        ))
    }
}

#[derive(Debug, Clone)]
pub struct AppAliasItem {
    pub exe_name: String,
    pub path: String,
    pub enabled: bool,
}

pub fn query_app_execution_aliases() -> Vec<AppAliasItem> {
    let local_app = std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_default();
    let dir = local_app.join(r"Microsoft\WindowsApps");
    let disabled_map = enum_string_values(
        Hive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\App Paths\RwsDisabledAliases",
    );
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for entry in rd.flatten() {
            let p = entry.path();
            if p.extension().and_then(|e| e.to_str()).map(|e| e.eq_ignore_ascii_case("exe")).unwrap_or(false) {
                let exe_name = p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
                if !exe_name.is_empty() {
                    out.push(AppAliasItem {
                        exe_name,
                        path: p.display().to_string(),
                        enabled: true,
                    });
                }
            }
        }
    }
    for (name, orig_path) in disabled_map {
        if !out.iter().any(|x| x.exe_name.eq_ignore_ascii_case(&name)) {
            out.push(AppAliasItem {
                exe_name: name,
                path: orig_path,
                enabled: false,
            });
        }
    }
    out.sort_by(|a, b| a.exe_name.to_lowercase().cmp(&b.exe_name.to_lowercase()));
    out.truncate(40);
    out
}

pub fn set_app_execution_alias(exe_name: &str, enabled: bool) -> Result<()> {
    let local_app = std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_default();
    let active_p = local_app.join(r"Microsoft\WindowsApps").join(exe_name);
    let disabled_p = local_app
        .join(r"Microsoft\WindowsApps")
        .join(format!("{}.rws_disabled", exe_name));
    let reg_key = r"Software\Microsoft\Windows\CurrentVersion\App Paths\RwsDisabledAliases";
    if enabled {
        if disabled_p.exists() {
            std::fs::rename(&disabled_p, &active_p)?;
        }
        let _ = delete_value(Hive::Hkcu, reg_key, exe_name);
    } else if active_p.exists() {
        std::fs::rename(&active_p, &disabled_p)?;
        let _ = write_string(Hive::Hkcu, reg_key, exe_name, &active_p.to_string_lossy());
    }
    Ok(())
}
