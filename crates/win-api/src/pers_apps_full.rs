use crate::reg::{
    Hive, broadcast_setting_change, decode_cmd_output, delete_value, enum_string_values,
    enum_subkeys, format_windows_err, hidden_cmd, is_current_process_elevated, read_binary,
    read_dword, read_string, resolve_mui_string, shell_execute_open, shell_execute_runas, to_wide,
    write_binary, write_dword, write_string,
};
use anyhow::{Result, anyhow};
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::Graphics::Gdi::AddFontResourceW;
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::UI::Shell::{
    ABM_GETSTATE, ABM_SETSTATE, ABS_ALWAYSONTOP, ABS_AUTOHIDE, APPBARDATA, ASSOCF_NONE,
    ASSOCSTR_FRIENDLYAPPNAME, AssocQueryStringW, DESKTOP_SLIDESHOW_OPTIONS, DSO_SHUFFLEIMAGES,
    DesktopWallpaper, IDesktopWallpaper, IShellItemArray, SHAppBarMessage, SHCNE_ASSOCCHANGED,
    SHCNF_IDLIST, SHChangeNotify, SHCreateShellItemArrayFromIDLists, SHObjectProperties,
    SHOP_FILEPATH, SHParseDisplayName,
};
use windows::Win32::UI::WindowsAndMessaging::{
    HWND_BROADCAST, SMTO_ABORTIFHUNG, SPI_SETCURSORS, SPI_SETSCREENSAVEACTIVE,
    SPI_SETSCREENSAVETIMEOUT, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SendMessageTimeoutW,
    SystemParametersInfoW, WM_FONTCHANGE,
};
use windows::core::{PCWSTR, PWSTR};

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
// 30b. Windows Native Themes (.theme) & Mouse Cursor Schemes
// ============================================================================

#[derive(Debug, Clone)]
pub struct WindowsThemeItem {
    pub path: String,
    pub display_name: String,
    pub wallpaper_path: String,
    pub apps_dark: bool,
    pub system_dark: bool,
    pub accent_rgb: (u8, u8, u8),
    pub is_custom: bool,
}

#[derive(Debug, Clone)]
pub struct CursorSchemeItem {
    pub name: String,
    pub values: String,
    pub is_user: bool,
}

fn expand_win_env(raw: &str) -> String {
    let mut s = raw.trim().to_string();
    for (var, env_k) in [
        ("%SystemRoot%", "SystemRoot"),
        ("%SYSTEMROOT%", "SystemRoot"),
        ("%windir%", "SystemRoot"),
        ("%WINDIR%", "SystemRoot"),
        ("%LOCALAPPDATA%", "LOCALAPPDATA"),
        ("%APPDATA%", "APPDATA"),
        ("%USERPROFILE%", "USERPROFILE"),
        ("%ResourceDir%", "SystemRoot"),
    ] {
        if s.contains(var) {
            let val = if var == "%ResourceDir%" {
                format!(
                    r"{}\Resources",
                    std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into())
                )
            } else {
                std::env::var(env_k).unwrap_or_default()
            };
            s = s.replace(var, &val);
        }
    }
    s
}

pub fn parse_theme_file(path: &Path, is_custom: bool) -> Option<WindowsThemeItem> {
    let raw_bytes = std::fs::read(path).ok()?;
    let text = if raw_bytes.starts_with(&[0xFF, 0xFE]) {
        let u16s: Vec<u16> = raw_bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16_lossy(&u16s)
    } else {
        decode_cmd_output(&raw_bytes)
    };

    let mut section = String::new();
    let mut display_name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Theme")
        .to_string();
    let mut wallpaper_path = String::new();
    let mut apps_dark = false;
    let mut system_dark = false;
    let mut accent_rgb = (0u8, 120u8, 212u8);

    for line in text.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with(';') {
            continue;
        }
        if l.starts_with('[') && l.ends_with(']') {
            section = l[1..l.len() - 1].to_lowercase();
            continue;
        }
        let Some((k, v)) = l.split_once('=') else {
            continue;
        };
        let key = k.trim().to_lowercase();
        let val = v.trim();
        match (section.as_str(), key.as_str()) {
            ("theme", "displayname") => {
                let resolved = resolve_mui_string(val);
                if !resolved.is_empty() && !resolved.starts_with('@') {
                    display_name = resolved;
                }
            }
            ("control panel\\desktop", "wallpaper") => {
                let exp = expand_win_env(val);
                if !exp.is_empty() {
                    wallpaper_path = exp;
                }
            }
            ("visualstyles", "appmode") => {
                apps_dark = val.eq_ignore_ascii_case("dark");
            }
            ("visualstyles", "systemmode") => {
                system_dark = val.eq_ignore_ascii_case("dark");
            }
            ("visualstyles", "colorizationcolor") => {
                // Format: 0xAARRGGBB
                let hex = val.trim_start_matches("0x").trim_start_matches("0X");
                if let Ok(argb) = u32::from_str_radix(hex, 16) {
                    let r = ((argb >> 16) & 0xFF) as u8;
                    let g = ((argb >> 8) & 0xFF) as u8;
                    let b = (argb & 0xFF) as u8;
                    if r > 0 || g > 0 || b > 0 {
                        accent_rgb = (r, g, b);
                    }
                }
            }
            _ => {}
        }
    }

    // Fallback for dark.theme if VisualStyles omitted AppMode
    let stem_l = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();
    if stem_l == "dark" {
        apps_dark = true;
        system_dark = true;
    }

    Some(WindowsThemeItem {
        path: path.to_string_lossy().to_string(),
        display_name,
        wallpaper_path,
        apps_dark,
        system_dark,
        accent_rgb,
        is_custom,
    })
}

pub fn query_windows_themes() -> Vec<WindowsThemeItem> {
    let mut out = Vec::new();
    let sys_dir = PathBuf::from(r"C:\Windows\Resources\Themes");
    if let Ok(rd) = std::fs::read_dir(&sys_dir) {
        for entry in rd.flatten() {
            let p = entry.path();
            if p.extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case("theme"))
                .unwrap_or(false)
            {
                if let Some(item) = parse_theme_file(&p, false) {
                    out.push(item);
                }
            }
        }
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let user_dir = PathBuf::from(local).join(r"Microsoft\Windows\Themes");
        if let Ok(rd) = std::fs::read_dir(&user_dir) {
            for entry in rd.flatten() {
                let p = entry.path();
                if p.extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.eq_ignore_ascii_case("theme"))
                    .unwrap_or(false)
                {
                    if let Some(item) = parse_theme_file(&p, true) {
                        out.push(item);
                    }
                }
            }
        }
    }
    out.sort_by(|a, b| a.is_custom.cmp(&b.is_custom).then_with(|| a.display_name.cmp(&b.display_name)));
    out
}

pub fn apply_windows_theme(theme: &WindowsThemeItem) -> Result<()> {
    // Apply wallpaper, dark/light mode, and accent color directly via native Win32/COM
    // without popping up the legacy Personalization Control Panel window!
    let _ = crate::personalization::set_dark_mode(theme.apps_dark, theme.system_dark);
    let _ = crate::personalization::set_windows_accent_color(
        theme.accent_rgb.0,
        theme.accent_rgb.1,
        theme.accent_rgb.2,
    );
    if !theme.wallpaper_path.is_empty() && Path::new(&theme.wallpaper_path).exists() {
        let _ = crate::integration::set_wallpaper(&theme.wallpaper_path);
    }
    let _ = write_string(
        Hive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\Themes",
        "CurrentTheme",
        &theme.path,
    );
    broadcast_setting_change("ImmersiveColorSet");
    Ok(())
}

pub fn save_current_theme(name: &str) -> Result<String> {
    let clean = name.trim();
    if clean.is_empty() {
        return Err(anyhow!(
            "{}",
            rws_core::t_cur("请输入主题名称", "請輸入佈景主題名稱", "Enter a theme name")
        ));
    }
    let local = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_default();
    let dir = local.join(r"Microsoft\Windows\Themes");
    std::fs::create_dir_all(&dir)?;
    let safe: String = clean
        .chars()
        .map(|c| if "\\/:*?\"<>|".contains(c) { '_' } else { c })
        .collect();
    let dst = dir.join(format!("{}.theme", safe));
    let wp = crate::integration::read_current_wallpaper();
    let p = crate::personalization::query_personalization();
    let (r, g, b) = crate::integration::read_windows_accent_rgb().unwrap_or((0, 120, 212));
    let content = format!(
        "[Theme]\r\nDisplayName={}\r\n\r\n[Control Panel\\Desktop]\r\nWallpaper={}\r\nPicturePosition=4\r\n\r\n[VisualStyles]\r\nPath=%SystemRoot%\\resources\\themes\\Aero\\Aero.msstyles\r\nColorStyle=NormalColor\r\nSize=NormalSize\r\nColorizationColor=0xC4{:02X}{:02X}{:02X}\r\nSystemMode={}\r\nAppMode={}\r\n\r\n[MasterThemeSelector]\r\nMTSM=RJSPBS\r\n",
        clean,
        wp,
        r,
        g,
        b,
        if p.system_dark_mode { "Dark" } else { "Light" },
        if p.apps_dark_mode { "Dark" } else { "Light" },
    );
    std::fs::write(&dst, content)?;
    Ok(dst.to_string_lossy().to_string())
}

const CURSOR_ROLE_NAMES: &[&str] = &[
    "Arrow",
    "Help",
    "AppStarting",
    "Wait",
    "Crosshair",
    "IBeam",
    "NWPen",
    "No",
    "SizeNS",
    "SizeWE",
    "SizeNWSE",
    "SizeNESW",
    "SizeAll",
    "UpArrow",
    "Hand",
];

pub fn query_cursor_schemes() -> (String, bool, Vec<CursorSchemeItem>) {
    let active = read_string(Hive::Hkcu, r"Control Panel\Cursors", "").unwrap_or_default();
    let arrow = read_string(Hive::Hkcu, r"Control Panel\Cursors", "Arrow").unwrap_or_default();
    let is_custom = is_custom_cursor_active(&active, &arrow);

    let mut seen = std::collections::HashSet::new();
    let mut list = Vec::new();
    list.push(CursorSchemeItem {
        name: "Windows 默认".into(),
        values: String::new(),
        is_user: false,
    });
    seen.insert("windows 默认".to_string());

    for (name, val) in enum_string_values(Hive::Hkcu, r"Control Panel\Cursors\Schemes") {
        if !name.trim().is_empty() && seen.insert(name.to_lowercase()) {
            list.push(CursorSchemeItem {
                name,
                values: val,
                is_user: true,
            });
        }
    }
    for (name, val) in enum_string_values(
        Hive::Hklm,
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Control Panel\Cursors\Schemes",
    ) {
        if !name.trim().is_empty() && seen.insert(name.to_lowercase()) {
            list.push(CursorSchemeItem {
                name,
                values: val,
                is_user: false,
            });
        }
    }
    (
        if active.trim().is_empty() {
            "Windows 默认".into()
        } else {
            active
        },
        is_custom,
        list,
    )
}

pub fn is_custom_cursor_active(scheme_name: &str, arrow_path: &str) -> bool {
    let s = scheme_name.trim().to_lowercase();
    let a = arrow_path.trim().to_lowercase();
    let is_default_name = s.is_empty()
        || s == "windows default"
        || s == "windows aero"
        || s == "windows 默认"
        || s == "windows 预设"
        || s.starts_with("windows black")
        || s.starts_with("windows inverted")
        || s.starts_with("windows standard");
    if !is_default_name {
        return true;
    }
    if !a.is_empty()
        && !a.contains(r"\windows\cursors\aero_")
        && !a.contains(r"%systemroot%\cursors\aero_")
        && !a.contains(r"\windows\cursors\beam_")
    {
        return true;
    }
    false
}

pub fn apply_cursor_scheme(scheme_name: &str, scheme_values: &str) -> Result<()> {
    let key = r"Control Panel\Cursors";
    if scheme_values.trim().is_empty()
        || scheme_name == "Windows 默认"
        || scheme_name.eq_ignore_ascii_case("Windows Default")
    {
        write_string(Hive::Hkcu, key, "", "")?;
        write_dword(Hive::Hkcu, key, "Scheme Source", 0)?;
        for role in CURSOR_ROLE_NAMES {
            let _ = write_string(Hive::Hkcu, key, role, "");
        }
    } else {
        write_string(Hive::Hkcu, key, "", scheme_name)?;
        write_dword(Hive::Hkcu, key, "Scheme Source", 1)?;
        let parts: Vec<&str> = scheme_values.split(',').collect();
        for (idx, role) in CURSOR_ROLE_NAMES.iter().enumerate() {
            let p = parts.get(idx).copied().unwrap_or("").trim();
            let _ = write_string(Hive::Hkcu, key, role, p);
        }
    }
    unsafe {
        let _ = SystemParametersInfoW(SPI_SETCURSORS, 0, None, SPIF_UPDATEINIFILE | SPIF_SENDCHANGE);
    }
    broadcast_setting_change("Cursors");
    Ok(())
}

/// Imports a user-selected `.cur` or `.ani` cursor file into `%LOCALAPPDATA%\RustWinSettings\Cursors\`,
/// registers it as a selectable custom cursor scheme, and applies it live as the primary pointer!
pub fn install_custom_cursor_file(source_path: &str, scheme_name: &str) -> Result<String> {
    let src = Path::new(source_path.trim());
    if !src.exists() {
        return Err(anyhow!(
            "{}",
            rws_core::t_cur("所选鼠标光标文件不存在", "所選滑鼠游標檔案不存在", "Selected cursor file does not exist")
        ));
    }
    let ext = src
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    if ext != "cur" && ext != "ani" {
        return Err(anyhow!(
            "{}",
            rws_core::t_cur("仅支持 .cur 或 .ani 格式的鼠标光标文件", "僅支援 .cur 或 .ani 格式的滑鼠游標檔案", "Only .cur and .ani cursor files are supported")
        ));
    }
    let local_app = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let dst_dir = local_app.join("RustWinSettings").join("Cursors");
    std::fs::create_dir_all(&dst_dir)?;
    let fname = src
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("custom.cur");
    let dst = dst_dir.join(fname);
    std::fs::copy(src, &dst)?;

    let stem = src
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("自定义光标");
    let final_name = if scheme_name.trim().is_empty() {
        format!("自定义 · {}", stem)
    } else {
        scheme_name.trim().to_string()
    };
    let dst_str = dst.to_string_lossy().to_string();
    let cur_key = r"Control Panel\Cursors";
    let mut vals: Vec<String> = Vec::with_capacity(CURSOR_ROLE_NAMES.len());
    for (idx, role) in CURSOR_ROLE_NAMES.iter().enumerate() {
        if idx == 0 {
            vals.push(dst_str.clone());
        } else {
            vals.push(read_string(Hive::Hkcu, cur_key, role).unwrap_or_default());
        }
    }
    let scheme_val = vals.join(",");
    let _ = write_string(Hive::Hkcu, r"Control Panel\Cursors\Schemes", &final_name, &scheme_val);
    apply_cursor_scheme(&final_name, &scheme_val)?;
    Ok(final_name)
}

/// Opens classic Windows Mouse Properties -> Pointers tab (`main.cpl,,1`) for per-role cursor editing.
pub fn open_mouse_cursors_cpl() -> Result<()> {
    shell_execute_open("control.exe", Some("main.cpl,,1"))
}

/// Launches a specific native Windows 10/11 Settings subpage directly via COM `IApplicationActivationManager`
/// (bypassing our `ms-settings:` HKCU protocol override so it never loops back to RustWinSettings!).
pub fn open_native_settings_page(arguments: &str) -> Result<()> {
    use windows::Win32::System::Com::{
        CLSCTX_LOCAL_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    };
    use windows::Win32::UI::Shell::{AO_NONE, ApplicationActivationManager, IApplicationActivationManager};

    let aumid = to_wide("windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel");
    let args_w = to_wide(arguments);
    let ok = unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        if let Ok(mgr) = CoCreateInstance::<_, IApplicationActivationManager>(
            &ApplicationActivationManager,
            None,
            CLSCTX_LOCAL_SERVER,
        ) {
            mgr.ActivateApplication(PCWSTR(aumid.as_ptr()), PCWSTR(args_w.as_ptr()), AO_NONE)
                .is_ok()
        } else {
            false
        }
    };
    if ok {
        Ok(())
    } else {
        // Fallback: open stock Settings root via shell:AppsFolder
        crate::integration::open_true_native_settings()
    }
}

// ============================================================================
// 31–33. Default App Chooser (Native In-App + Modern OpenWith),
//        Windows Optional Features (DISM + Fast Registry Fallback), App Aliases
// ============================================================================

#[derive(Debug, Clone)]
pub struct DefaultAppCandidate {
    pub prog_id: String,
    pub display_name: String,
    pub command_hint: String,
}

/// Resolves a raw ProgID (e.g. `MSEdgeHTM`, `AppX4mntx...`) into a human-friendly app name.
pub fn resolve_friendly_prog_id(prog_id: &str) -> String {
    let p = prog_id.trim();
    if p.is_empty() || p == "系统默认" {
        return p.to_string();
    }
    let w = to_wide(p);
    let mut buf = [0u16; 260];
    let mut len = buf.len() as u32;
    let hr = unsafe {
        AssocQueryStringW(
            ASSOCF_NONE,
            ASSOCSTR_FRIENDLYAPPNAME,
            PCWSTR(w.as_ptr()),
            PCWSTR::null(),
            Some(PWSTR(buf.as_mut_ptr())),
            &mut len,
        )
    };
    if hr.is_ok() && len > 1 {
        let name = crate::reg::from_wide_slice(&buf[..(len as usize).min(buf.len())]);
        if !name.trim().is_empty() {
            return name.trim().to_string();
        }
    }
    // Fallback: HKCR\<ProgID>\Application\ApplicationName or default value
    if let Some(app_name) = read_string(Hive::Hkcr, &format!(r"{}\Application", p), "ApplicationName") {
        let r = resolve_mui_string(&app_name);
        if !r.is_empty() && !r.starts_with('@') {
            return r;
        }
    }
    if let Some(def) = read_string(Hive::Hkcr, p, "") {
        let r = resolve_mui_string(&def);
        if !r.is_empty() && !r.starts_with('@') && r.len() < 48 {
            return r;
        }
    }
    p.to_string()
}

/// Enumerates registered handler apps for a protocol (`http`/`https`) or file extension (`.pdf`, `.txt`, `.png`, `.mp4`).
pub fn query_candidate_apps_for_assoc(target: &str) -> Vec<DefaultAppCandidate> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    let mut push_prog = |prog_id: String, fallback_name: Option<String>| {
        let pid = prog_id.trim().to_string();
        if pid.is_empty() || !seen.insert(pid.to_lowercase()) {
            return;
        }
        let disp = fallback_name
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| resolve_friendly_prog_id(&pid));
        let cmd = read_string(Hive::Hkcr, &format!(r"{}\shell\open\command", pid), "")
            .unwrap_or_default();
        out.push(DefaultAppCandidate {
            prog_id: pid,
            display_name: disp,
            command_hint: cmd,
        });
    };

    if target.eq_ignore_ascii_case("http") || target.eq_ignore_ascii_case("https") {
        for client in enum_subkeys(Hive::Hklm, r"SOFTWARE\Clients\StartMenuInternet") {
            let base = format!(r"SOFTWARE\Clients\StartMenuInternet\{}", client);
            let disp = read_string(Hive::Hklm, &base, "").unwrap_or_else(|| client.clone());
            if let Some(pid) =
                read_string(Hive::Hklm, &format!(r"{}\Capabilities\URLAssociations", base), target)
            {
                push_prog(pid, Some(disp));
            }
        }
        for (app_name, cap_path) in
            enum_string_values(Hive::Hklm, r"SOFTWARE\RegisteredApplications")
        {
            if let Some(pid) =
                read_string(Hive::Hklm, &format!(r"{}\URLAssociations", cap_path), target)
            {
                push_prog(pid, Some(app_name));
            }
        }
    } else {
        let ext = if target.starts_with('.') {
            target.to_string()
        } else {
            format!(".{}", target)
        };
        for (pid, _) in enum_string_values(
            Hive::Hkcu,
            &format!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\{}\OpenWithProgids", ext),
        ) {
            push_prog(pid, None);
        }
        for (pid, _) in enum_string_values(Hive::Hkcr, &format!(r"{}\OpenWithProgids", ext)) {
            push_prog(pid, None);
        }
        for (app_name, cap_path) in
            enum_string_values(Hive::Hklm, r"SOFTWARE\RegisteredApplications")
        {
            if let Some(pid) =
                read_string(Hive::Hklm, &format!(r"{}\FileAssociations", cap_path), &ext)
            {
                push_prog(pid, Some(app_name));
            }
        }
    }
    out.sort_by(|a, b| a.display_name.to_lowercase().cmp(&b.display_name.to_lowercase()));
    out
}

const DEFAULT_ASSOC_POLICY_KEY: &str = r"SOFTWARE\Policies\Microsoft\Windows\System";
const DEFAULT_ASSOC_POLICY_VAL: &str = "DefaultAssociationsConfiguration";

fn default_assoc_xml_path() -> std::path::PathBuf {
    let prog_data = std::env::var_os("ProgramData")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(r"C:\ProgramData"));
    prog_data.join("RustWinSettings").join("DefaultAssociations.xml")
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn xml_unescape(s: &str) -> String {
    s.replace("&quot;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

fn extract_xml_attr(tag: &str, attr: &str) -> Option<String> {
    let needle = format!("{}=\"", attr);
    let start = tag.find(&needle)? + needle.len();
    let rest = &tag[start..];
    let end = rest.find('"')?;
    Some(xml_unescape(&rest[..end]))
}

/// Pure XML helper that preserves existing `<Association ... />` entries and updates or inserts
/// the target `(identifier, prog_id, app_name)` entry cleanly.
pub fn upsert_default_assoc_xml(
    existing_xml: &str,
    identifier: &str,
    prog_id: &str,
    app_name: &str,
) -> String {
    let mut entries: Vec<(String, String, String)> = Vec::new();
    for line in existing_xml.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("<Association ") {
            if let (Some(id), Some(pid)) = (
                extract_xml_attr(trimmed, "Identifier"),
                extract_xml_attr(trimmed, "ProgId"),
            ) {
                let app = extract_xml_attr(trimmed, "ApplicationName").unwrap_or_default();
                if !id.eq_ignore_ascii_case(identifier) {
                    entries.push((id, pid, app));
                }
            }
        }
    }
    entries.push((
        identifier.to_string(),
        prog_id.to_string(),
        app_name.to_string(),
    ));
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\r\n<DefaultAssociations>\r\n");
    for (id, pid, app) in entries {
        out.push_str(&format!(
            "  <Association Identifier=\"{}\" ProgId=\"{}\" ApplicationName=\"{}\" />\r\n",
            xml_escape(&id),
            xml_escape(&pid),
            xml_escape(&app),
        ));
    }
    out.push_str("</DefaultAssociations>\r\n");
    out
}

/// Checks whether a file extension or protocol currently has a Windows `UserChoice` / `UserChoiceLatest` lock.
pub fn has_user_choice_lock(target: &str) -> bool {
    let t = target.trim();
    if t.starts_with('.') {
        let k1 = format!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\{}\UserChoice", t);
        let k2 = format!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\{}\UserChoiceLatest", t);
        read_string(Hive::Hkcu, &k1, "ProgId").is_some()
            || read_string(Hive::Hkcu, &k2, "ProgId").is_some()
            || crate::reg::key_exists(Hive::Hkcu, &k1)
            || crate::reg::key_exists(Hive::Hkcu, &k2)
    } else {
        let k1 = format!(r"Software\Microsoft\Windows\Shell\Associations\UrlAssociations\{}\UserChoice", t);
        let k2 = format!(r"Software\Microsoft\Windows\Shell\Associations\UrlAssociations\{}\UserChoiceLatest", t);
        read_string(Hive::Hkcu, &k1, "ProgId").is_some()
            || read_string(Hive::Hkcu, &k2, "ProgId").is_some()
            || crate::reg::key_exists(Hive::Hkcu, &k1)
            || crate::reg::key_exists(Hive::Hkcu, &k2)
    }
}

/// Queries the current friendly handler name for any arbitrary file extension or URI scheme.
pub fn query_assoc_current_friendly(target: &str) -> String {
    let t = target.trim();
    let raw = if t.starts_with('.') {
        read_string(
            Hive::Hkcu,
            &format!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\{}\UserChoice", t),
            "ProgId",
        )
        .or_else(|| {
            read_string(
                Hive::Hkcu,
                &format!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\{}\UserChoiceLatest\ProgId", t),
                "ProgId",
            )
        })
        .or_else(|| read_string(Hive::Hkcu, &format!(r"Software\Classes\{}", t), ""))
        .or_else(|| read_string(Hive::Hkcr, t, ""))
    } else {
        read_string(
            Hive::Hkcu,
            &format!(r"Software\Microsoft\Windows\Shell\Associations\UrlAssociations\{}\UserChoice", t),
            "ProgId",
        )
        .or_else(|| {
            read_string(
                Hive::Hkcu,
                &format!(r"Software\Microsoft\Windows\Shell\Associations\UrlAssociations\{}\UserChoiceLatest\ProgId", t),
                "ProgId",
            )
        })
    };
    match raw {
        Some(p) if !p.trim().is_empty() => resolve_friendly_prog_id(&p),
        _ => rws_core::t_cur("系统默认", "系統預設", "System Default").to_string(),
    }
}

/// Returns true if the current Windows edition supports the official `DefaultAssociationsConfiguration` GPO.
pub fn supports_default_assoc_policy() -> bool {
    let ed = read_string(
        Hive::Hklm,
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "EditionID",
    )
    .unwrap_or_default()
    .to_lowercase();
    !ed.is_empty() && !ed.starts_with("core")
}

/// Lists associations currently stored in our official `DefaultAssociationsConfiguration` XML policy.
pub fn query_managed_default_assocs() -> Vec<(String, String)> {
    let Some(policy_path) =
        read_string(Hive::Hklm, DEFAULT_ASSOC_POLICY_KEY, DEFAULT_ASSOC_POLICY_VAL)
    else {
        return Vec::new();
    };
    let expected = default_assoc_xml_path();
    if !Path::new(&policy_path).exists()
        || !policy_path.eq_ignore_ascii_case(&expected.to_string_lossy())
    {
        return Vec::new();
    }
    let Ok(xml) = std::fs::read_to_string(&expected) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for line in xml.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("<Association ") {
            if let Some(id) = extract_xml_attr(trimmed, "Identifier") {
                let app = extract_xml_attr(trimmed, "ApplicationName")
                    .filter(|s| !s.is_empty())
                    .or_else(|| {
                        extract_xml_attr(trimmed, "ProgId")
                            .map(|p| resolve_friendly_prog_id(&p))
                    })
                    .unwrap_or_default();
                out.push((id, app));
            }
        }
    }
    out
}

/// Removes the RustWinSettings-managed `DefaultAssociationsConfiguration` policy cleanly.
pub fn clear_default_assoc_policy() -> Result<()> {
    let _ = delete_value(Hive::Hklm, DEFAULT_ASSOC_POLICY_KEY, DEFAULT_ASSOC_POLICY_VAL);
    let xml_p = default_assoc_xml_path();
    if xml_p.exists() {
        let _ = std::fs::remove_file(&xml_p);
    }
    Ok(())
}

/// Directly binds an unlocked file extension via `HKCU\Software\Classes\<ext>` + `SHChangeNotify`.
pub fn apply_direct_hkcu_class_assoc(ext: &str, prog_id: &str) -> Result<()> {
    let clean_ext = if ext.starts_with('.') {
        ext.to_string()
    } else {
        format!(".{}", ext)
    };
    write_string(Hive::Hkcu, &format!(r"Software\Classes\{}", clean_ext), "", prog_id)?;
    unsafe {
        SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
    }
    Ok(())
}

/// Opens the official Windows File Properties dialog (`SHObjectProperties`) for a sample file of
/// extension `ext`, letting the user click "Change... -> Set default" immediately without jumping
/// to the Windows Settings app.
pub fn open_file_properties_for_ext(ext: &str) -> Result<()> {
    let clean_ext = if ext.starts_with('.') {
        ext.to_string()
    } else {
        format!(".{}", ext)
    };
    let dir = std::env::temp_dir().join("RustWinSettings");
    std::fs::create_dir_all(&dir)?;
    let sample = dir.join(format!("default_assoc_sample{}", clean_ext));
    if !sample.exists() {
        std::fs::write(&sample, b"")?;
    }
    let w = to_wide(&sample.to_string_lossy());
    let ok = unsafe { SHObjectProperties(None, SHOP_FILEPATH, PCWSTR(w.as_ptr()), PCWSTR::null()) };
    if ok.as_bool() {
        Ok(())
    } else {
        Err(anyhow!(
            "{}",
            rws_core::t_cur(
                "打开系统文件属性窗口失败",
                "開啟系統檔案屬性視窗失敗",
                "Failed to open Windows file properties dialog",
            )
        ))
    }
}

/// Applies a chosen default handler in-app WITHOUT redirecting to Windows Settings:
/// - Unlocked file extensions -> immediate `HKCU\Software\Classes` binding + `SHChangeNotify`.
/// - Locked extensions/protocols on Pro/Enterprise -> official `DISM` + `DefaultAssociationsConfiguration` XML policy.
pub fn apply_default_app_choice(target_ext_or_uri: &str, prog_id: &str) -> Result<String> {
    let target = target_ext_or_uri.trim();
    let friendly = resolve_friendly_prog_id(prog_id);

    // Layer 1: Unlocked file extension -> immediate in-app binding, zero popups!
    if target.starts_with('.') && !has_user_choice_lock(target) {
        apply_direct_hkcu_class_assoc(target, prog_id)?;
        return Ok(rws_core::t_cur_owned(
            format!("已直接将 {} 的默认应用更改为「{}」并立即生效", target, friendly),
            format!("已直接將 {} 的預設應用程式變更為「{}」並立即生效", target, friendly),
            format!("Set default app for {} to \"{}\" immediately", target, friendly),
        ));
    }

    // Layer 2: Official Enterprise DefaultAssociationsConfiguration XML + DISM (Win Pro/Enterprise/Edu)
    if !supports_default_assoc_policy() {
        return Err(anyhow!(
            "{}",
            rws_core::t_cur(
                "当前为 Windows 家庭版，不支持企业策略 XML 写入；文件类型可点击「立即生效（文件属性）」修改，浏览器关联可使用底部「系统默认应用」",
                "目前為 Windows 家用版，不支援企業原則 XML 寫入；檔案類型可點擊「立即生效（檔案屬性）」修改，瀏覽器關聯可使用底部「系統預設應用程式」",
                "Windows Home does not enforce DefaultAssociationsConfiguration policy; use File Properties (for file types) or optional System Default Apps",
            )
        ));
    }

    let xml_path = default_assoc_xml_path();
    if let Some(parent) = xml_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    // Seed clean baseline from existing managed XML or DISM export
    let existing_xml = if xml_path.exists() {
        std::fs::read_to_string(&xml_path).unwrap_or_default()
    } else {
        let tmp_export = std::env::temp_dir().join("rws_dism_export_assoc.xml");
        let _ = std::fs::remove_file(&tmp_export);
        let _ = hidden_cmd("dism")
            .args([
                "/Online",
                &format!("/Export-DefaultAppAssociations:{}", tmp_export.display()),
            ])
            .output();
        let seeded = std::fs::read_to_string(&tmp_export).unwrap_or_default();
        let _ = std::fs::remove_file(&tmp_export);
        seeded
    };

    let updated_xml = upsert_default_assoc_xml(&existing_xml, target, prog_id, &friendly);
    std::fs::write(&xml_path, updated_xml.as_bytes())?;

    // Write official Group Policy key + import via DISM
    write_string(
        Hive::Hklm,
        DEFAULT_ASSOC_POLICY_KEY,
        DEFAULT_ASSOC_POLICY_VAL,
        &xml_path.to_string_lossy(),
    )?;
    let _ = hidden_cmd("dism")
        .args([
            "/Online",
            &format!("/Import-DefaultAppAssociations:{}", xml_path.display()),
        ])
        .output();

    Ok(rws_core::t_cur_owned(
        format!(
            "已通过官方默认关联策略将 {} 设为「{}」（下次登录 Windows 时生效，无需跳转系统设置）",
            target, friendly
        ),
        format!(
            "已透過官方預設關聯原則將 {} 設為「{}」（下次登入 Windows 時生效，無需跳轉系統設定）",
            target, friendly
        ),
        format!(
            "Saved official default association policy ({} → {}); applies at next Windows sign-in",
            target, friendly
        ),
    ))
}

/// Optional explicit fallback: launches Windows's official native Default Apps page ONLY when user asks.
pub fn open_default_app_chooser(_target_ext_or_uri: &str) -> Result<()> {
    open_native_settings_page("page=SettingsPageAppsDefaults")
}

#[derive(Debug, Clone)]
pub struct OptionalFeatureItem {
    pub name: String,
    pub display_name: String,
    pub installed: bool,
}

/// Instant (< 50 ms) registry read of Windows Capabilities via Component Based Servicing (works even non-elevated!).
pub fn query_optional_features_fast_registry() -> Vec<OptionalFeatureItem> {
    let cap_root = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Component Based Servicing\CapabilityIndex";
    let pkg_root = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Component Based Servicing\Packages";
    let caps = enum_subkeys(Hive::Hklm, cap_root);
    let mut items = Vec::new();
    for cap_family in caps {
        // Filter noisy language/font/OCR packs so the user sees actionable optional features first
        let low = cap_family.to_lowercase();
        if low.starts_with("language.") || low.starts_with("analog.") || low.starts_with("onecore.") {
            continue;
        }
        let sub_key = format!(r"{}\{}", cap_root, cap_family);
        let entries = enum_string_values(Hive::Hklm, &sub_key);
        let mut installed = false;
        let mut full_cap_name = format!("{}~~~~0.0.1.0", cap_family);
        for (pkg_name, _) in &entries {
            if !pkg_name.is_empty() {
                if let Some(st) = read_dword(Hive::Hklm, &format!(r"{}\{}", pkg_root, pkg_name), "CurrentState") {
                    // 112 (0x70) = Installed, 80 (0x50) = Superseded/Installed
                    if st == 112 || st == 0x70 {
                        installed = true;
                    }
                }
            }
        }
        if let Some((first_v, _)) = entries.first() {
            if first_v.contains("~~~~") {
                full_cap_name = first_v.clone();
            }
        }
        let pretty = cap_family.replace('.', " · ");
        items.push(OptionalFeatureItem {
            name: full_cap_name,
            display_name: pretty,
            installed,
        });
    }
    items.sort_by(|a, b| b.installed.cmp(&a.installed).then_with(|| a.display_name.cmp(&b.display_name)));
    items
}

pub fn query_optional_features() -> Vec<OptionalFeatureItem> {
    if is_current_process_elevated() {
        let out = hidden_cmd("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-Command",
                "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; Get-WindowsCapability -Online -ErrorAction SilentlyContinue | Where-Object { $_.Name -notmatch '^(Language\\.|Analog\\.|OneCore\\.)' } | Select-Object -First 80 | ForEach-Object { $_.Name + '|' + $_.State }",
            ])
            .output();
        if let Ok(o) = out {
            let text = decode_cmd_output(&o.stdout);
            let mut items = Vec::new();
            for line in text.lines() {
                let Some((name, state)) = line.split_once('|') else {
                    continue;
                };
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
            if !items.is_empty() {
                items.sort_by(|a, b| {
                    b.installed
                        .cmp(&a.installed)
                        .then_with(|| a.display_name.cmp(&b.display_name))
                });
                return items;
            }
        }
    }
    // Instant registry fallback (always succeeds even if non-elevated or DISM busy)
    query_optional_features_fast_registry()
}

pub fn set_optional_feature(feature_name: &str, install: bool) -> Result<()> {
    let verb = if install {
        "Add-WindowsCapability"
    } else {
        "Remove-WindowsCapability"
    };
    let ps_cmd = format!(
        "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; {} -Online -Name '{}'",
        verb,
        feature_name.replace('\'', "''")
    );
    if !is_current_process_elevated() {
        return shell_execute_runas(
            "powershell.exe",
            Some(&format!("-NoProfile -ExecutionPolicy Bypass -Command \"{}\"", ps_cmd)),
        );
    }
    let out = hidden_cmd("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &ps_cmd,
        ])
        .output()?;
    if out.status.success() {
        Ok(())
    } else {
        let d = decode_cmd_output(&out.stderr);
        Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("修改可选功能失败：{}", d.trim()),
                format!("修改選用功能失敗：{}", d.trim()),
                format!("Optional feature update failed: {}", d.trim()),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_custom_vs_default_cursor_schemes() {
        assert!(!is_custom_cursor_active("", ""));
        assert!(!is_custom_cursor_active("Windows 默认", ""));
        assert!(!is_custom_cursor_active("Windows Default", r"C:\Windows\Cursors\aero_arrow.cur"));
        assert!(is_custom_cursor_active("[致美化] 流畅光标", r"C:\Windows\Cursors\Fluent\normal.cur"));
        assert!(is_custom_cursor_active("", r"C:\Users\Admin\AppData\Local\Cursors\custom.ani"));
    }

    #[test]
    fn parses_windows_theme_file_metadata() {
        let tmp = std::env::temp_dir().join("rws_unit_test_sample.theme");
        let content = "[Theme]\r\nDisplayName=My Sample Dark\r\n[Control Panel\\Desktop]\r\nWallpaper=C:\\Windows\\Web\\Wallpaper\\Windows\\img0.jpg\r\n[VisualStyles]\r\nSystemMode=Dark\r\nAppMode=Dark\r\nAutoColorization=0\r\nColorizationColor=0xC40078D4\r\n";
        std::fs::write(&tmp, content).unwrap();
        let parsed = parse_theme_file(&tmp, false).expect("theme should parse");
        let _ = std::fs::remove_file(&tmp);
        assert_eq!(parsed.display_name, "My Sample Dark");
        assert!(parsed.apps_dark);
        assert!(parsed.system_dark);
        assert_eq!(parsed.accent_rgb, (0x00, 0x78, 0xD4));
        assert!(parsed.wallpaper_path.ends_with("img0.jpg"));
    }

    #[test]
    fn queries_windows_themes_and_optional_features_non_empty() {
        let themes = query_windows_themes();
        assert!(!themes.is_empty(), "should find built-in Windows .theme files");
        let feats = query_optional_features_fast_registry();
        assert!(!feats.is_empty(), "CBS CapabilityIndex registry should return optional features");
    }

    #[test]
    fn upserts_default_associations_xml_cleanly() {
        let base = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\r\n<DefaultAssociations>\r\n  <Association Identifier=\".pdf\" ProgId=\"MSEdgePDF\" ApplicationName=\"Microsoft Edge\" />\r\n  <Association Identifier=\".txt\" ProgId=\"txtfile\" ApplicationName=\"Notepad\" />\r\n</DefaultAssociations>\r\n";
        let updated = upsert_default_assoc_xml(base, ".pdf", "ChromeHTML", "Google Chrome & Co");
        assert!(updated.contains("Identifier=\".txt\" ProgId=\"txtfile\""));
        assert!(!updated.contains("MSEdgePDF"));
        assert!(updated.contains("Identifier=\".pdf\" ProgId=\"ChromeHTML\" ApplicationName=\"Google Chrome &amp; Co\""));
        let added = upsert_default_assoc_xml(&updated, "https", "ChromeHTML", "Google Chrome");
        assert!(added.contains("Identifier=\"https\" ProgId=\"ChromeHTML\""));
    }
}
