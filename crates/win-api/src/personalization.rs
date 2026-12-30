use crate::reg::{
    Hive, broadcast_setting_change, delete_tree, key_exists, read_binary, read_dword, read_string,
    write_binary, write_dword, write_string,
};
use anyhow::Result;

const PERSONALIZE_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const DWM_KEY: &str = r"Software\Microsoft\Windows\DWM";
const DESKTOP_KEY: &str = r"Control Panel\Desktop";
const COLORS_KEY: &str = r"Control Panel\Colors";
const SEARCH_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Search";
const IMMERSIVE_SHELL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\ImmersiveShell";
const STUCK_RECTS_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StuckRects3";
const EXPLORER_ADV_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const CLASSIC_MENU_CLSID: &str =
    r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32";
const CLASSIC_MENU_ROOT: &str =
    r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}";
const CONTENT_DELIVERY_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";
const SEARCH_POLICY_KEY: &str = r"Software\Policies\Microsoft\Windows\Explorer";

#[derive(Debug, Clone)]
pub struct PersonalizationState {
    pub apps_dark_mode: bool,
    pub system_dark_mode: bool,
    pub transparency_enabled: bool,
    pub accent_on_start_taskbar: bool,
    pub accent_on_titlebar: bool,
    pub wallpaper_fit: String, // "fill" | "fit" | "stretch" | "tile" | "center" | "span"
    pub solid_bg_rgb: Option<(u8, u8, u8)>,
    pub taskbar_align_left: bool,
    pub taskbar_search_mode: u32, // 0=hidden, 1=icon, 2=box, 3=icon+label
    pub taskbar_task_view: bool,
    pub taskbar_widgets: bool,
    pub taskbar_small_icons: bool, // Win10 exclusive
    pub taskbar_edge: u32,         // Win10 exclusive: 0=left, 1=top, 2=right, 3=bottom
    pub tablet_mode: bool,         // Win10 exclusive
    pub classic_context_menu: bool,
    pub show_file_extensions: bool,
    pub show_hidden_files: bool,
    pub start_recommendations_off: bool,
    pub web_search_disabled: bool,
    pub lock_screen_ads_off: bool,
}

pub fn query_personalization() -> PersonalizationState {
    let apps_light = read_dword(Hive::Hkcu, PERSONALIZE_KEY, "AppsUseLightTheme").unwrap_or(1);
    let sys_light = read_dword(Hive::Hkcu, PERSONALIZE_KEY, "SystemUsesLightTheme").unwrap_or(1);
    let transp = read_dword(Hive::Hkcu, PERSONALIZE_KEY, "EnableTransparency").unwrap_or(1);
    let accent_start = read_dword(Hive::Hkcu, PERSONALIZE_KEY, "ColorPrevalence").unwrap_or(0);
    let accent_title = read_dword(Hive::Hkcu, DWM_KEY, "ColorPrevalence").unwrap_or(0);

    let wp_style = read_string(Hive::Hkcu, DESKTOP_KEY, "WallpaperStyle").unwrap_or_else(|| "10".into());
    let wp_tile = read_string(Hive::Hkcu, DESKTOP_KEY, "TileWallpaper").unwrap_or_else(|| "0".into());
    let wallpaper_fit = match (wp_style.trim(), wp_tile.trim()) {
        ("0", "1") => "tile",
        ("0", _) => "center",
        ("2", _) => "stretch",
        ("6", _) => "fit",
        ("22", _) => "span",
        _ => "fill",
    }
    .to_string();

    let taskbar_align_left = read_dword(Hive::Hkcu, EXPLORER_ADV_KEY, "TaskbarAl").unwrap_or(1) == 0;
    let taskbar_search_mode = read_dword(Hive::Hkcu, SEARCH_KEY, "SearchboxTaskbarMode").unwrap_or(1);
    let taskbar_task_view = read_dword(Hive::Hkcu, EXPLORER_ADV_KEY, "ShowTaskViewButton").unwrap_or(1) != 0;
    let taskbar_widgets = read_dword(Hive::Hkcu, EXPLORER_ADV_KEY, "TaskbarDa").unwrap_or(0) != 0;
    let taskbar_small_icons =
        read_dword(Hive::Hkcu, EXPLORER_ADV_KEY, "TaskbarSmallIcons").unwrap_or(0) != 0;
    let tablet_mode = read_dword(Hive::Hkcu, IMMERSIVE_SHELL_KEY, "TabletMode").unwrap_or(0) != 0;
    let taskbar_edge = read_binary(Hive::Hkcu, STUCK_RECTS_KEY, "Settings")
        .and_then(|b| b.get(12).copied())
        .map(|v| v as u32)
        .filter(|&v| v <= 3)
        .unwrap_or(3);

    let classic_context_menu = key_exists(Hive::Hkcu, CLASSIC_MENU_CLSID);
    let hide_ext = read_dword(Hive::Hkcu, EXPLORER_ADV_KEY, "HideFileExt").unwrap_or(1);
    let hidden = read_dword(Hive::Hkcu, EXPLORER_ADV_KEY, "Hidden").unwrap_or(2);
    let start_iris =
        read_dword(Hive::Hkcu, EXPLORER_ADV_KEY, "Start_IrisRecommendations").unwrap_or(1);
    let web_search =
        read_dword(Hive::Hkcu, SEARCH_POLICY_KEY, "DisableSearchBoxSuggestions").unwrap_or(0);
    let lock_ads = read_dword(
        Hive::Hkcu,
        CONTENT_DELIVERY_KEY,
        "RotatingLockScreenOverlayEnabled",
    )
    .unwrap_or(1);

    let cur_wp = read_string(Hive::Hkcu, DESKTOP_KEY, "WallPaper").unwrap_or_default();
    let solid_bg_rgb = if cur_wp.trim().is_empty() {
        parse_rgb_triplet(
            &read_string(Hive::Hkcu, COLORS_KEY, "Background").unwrap_or_default(),
        )
    } else {
        None
    };

    PersonalizationState {
        apps_dark_mode: apps_light == 0,
        system_dark_mode: sys_light == 0,
        transparency_enabled: transp != 0,
        accent_on_start_taskbar: accent_start != 0,
        accent_on_titlebar: accent_title != 0,
        wallpaper_fit,
        solid_bg_rgb,
        taskbar_align_left,
        taskbar_search_mode,
        taskbar_task_view,
        taskbar_widgets,
        taskbar_small_icons,
        taskbar_edge,
        tablet_mode,
        classic_context_menu,
        show_file_extensions: hide_ext == 0,
        show_hidden_files: hidden == 1,
        start_recommendations_off: start_iris == 0,
        web_search_disabled: web_search == 1,
        lock_screen_ads_off: lock_ads == 0,
    }
}

pub fn set_dark_mode(apps_dark: bool, system_dark: bool) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        PERSONALIZE_KEY,
        "AppsUseLightTheme",
        if apps_dark { 0 } else { 1 },
    )?;
    write_dword(
        Hive::Hkcu,
        PERSONALIZE_KEY,
        "SystemUsesLightTheme",
        if system_dark { 0 } else { 1 },
    )?;
    broadcast_setting_change("ImmersiveColorSet");
    Ok(())
}

pub fn set_transparency(enabled: bool) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        PERSONALIZE_KEY,
        "EnableTransparency",
        if enabled { 1 } else { 0 },
    )?;
    broadcast_setting_change("ImmersiveColorSet");
    Ok(())
}

pub fn set_classic_context_menu(enabled: bool) -> Result<()> {
    if enabled {
        write_string(Hive::Hkcu, CLASSIC_MENU_CLSID, "", "")?;
    } else {
        delete_tree(Hive::Hkcu, CLASSIC_MENU_ROOT)?;
    }
    Ok(())
}

pub fn set_show_file_extensions(show: bool) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        EXPLORER_ADV_KEY,
        "HideFileExt",
        if show { 0 } else { 1 },
    )?;
    broadcast_setting_change("ShellState");
    Ok(())
}

pub fn set_show_hidden_files(show: bool) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        EXPLORER_ADV_KEY,
        "Hidden",
        if show { 1 } else { 2 },
    )?;
    broadcast_setting_change("ShellState");
    Ok(())
}

pub fn set_disable_start_recommendations(disabled: bool) -> Result<()> {
    let v = if disabled { 0 } else { 1 };
    write_dword(Hive::Hkcu, EXPLORER_ADV_KEY, "Start_IrisRecommendations", v)?;
    write_dword(Hive::Hkcu, EXPLORER_ADV_KEY, "Start_AccountNotifications", v)?;
    write_dword(Hive::Hkcu, CONTENT_DELIVERY_KEY, "SubscribedContent-338388Enabled", v)?;
    write_dword(Hive::Hkcu, CONTENT_DELIVERY_KEY, "SubscribedContent-338389Enabled", v)?;
    Ok(())
}

pub fn set_disable_web_search(disabled: bool) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        SEARCH_POLICY_KEY,
        "DisableSearchBoxSuggestions",
        if disabled { 1 } else { 0 },
    )?;
    Ok(())
}

pub fn set_disable_lock_screen_ads(disabled: bool) -> Result<()> {
    let v = if disabled { 0 } else { 1 };
    write_dword(
        Hive::Hkcu,
        CONTENT_DELIVERY_KEY,
        "RotatingLockScreenOverlayEnabled",
        v,
    )?;
    write_dword(
        Hive::Hkcu,
        CONTENT_DELIVERY_KEY,
        "SubscribedContent-338387Enabled",
        v,
    )?;
    Ok(())
}

pub fn set_wallpaper_fit(fit: &str) -> Result<()> {
    use windows::Win32::System::Com::{
        CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    };
    use windows::Win32::UI::Shell::{
        DESKTOP_WALLPAPER_POSITION, DWPOS_CENTER, DWPOS_FILL, DWPOS_FIT, DWPOS_SPAN,
        DWPOS_STRETCH, DWPOS_TILE, DesktopWallpaper, IDesktopWallpaper,
    };

    let (style, tile, pos): (&str, &str, DESKTOP_WALLPAPER_POSITION) = match fit {
        "fit" => ("6", "0", DWPOS_FIT),
        "stretch" => ("2", "0", DWPOS_STRETCH),
        "tile" => ("0", "1", DWPOS_TILE),
        "center" => ("0", "0", DWPOS_CENTER),
        "span" => ("22", "0", DWPOS_SPAN),
        _ => ("10", "0", DWPOS_FILL), // fill
    };
    write_string(Hive::Hkcu, DESKTOP_KEY, "WallpaperStyle", style)?;
    write_string(Hive::Hkcu, DESKTOP_KEY, "TileWallpaper", tile)?;

    // Apply immediately via COM IDesktopWallpaper::SetPosition (zero-lag, instant repaint).
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        if let Ok(wp) = CoCreateInstance::<_, IDesktopWallpaper>(&DesktopWallpaper, None, CLSCTX_ALL)
        {
            let _ = wp.SetPosition(pos);
        }
    }
    broadcast_setting_change("Desktop");
    Ok(())
}

fn parse_rgb_triplet(s: &str) -> Option<(u8, u8, u8)> {
    let mut parts = s.split_whitespace();
    let r = parts.next()?.parse::<u8>().ok()?;
    let g = parts.next()?.parse::<u8>().ok()?;
    let b = parts.next()?.parse::<u8>().ok()?;
    Some((r, g, b))
}

/// Switches the Windows 10/11 desktop cleanly to a solid color using COM `IDesktopWallpaper`
/// (`SetBackgroundColor` + `Enable(false)` only when wallpaper is currently enabled),
/// plus `SetSysColors(COLOR_DESKTOP)` and registry sync — instantaneous and zero UI stutter!
pub fn set_solid_background_color(r: u8, g: u8, b: u8) -> Result<()> {
    use windows::Win32::Foundation::COLORREF;
    use windows::Win32::Graphics::Gdi::{COLOR_DESKTOP, SetSysColors};
    use windows::Win32::System::Com::{
        CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    };
    use windows::Win32::UI::Shell::{DesktopWallpaper, IDesktopWallpaper};

    let colorref_u32: u32 = (r as u32) | ((g as u32) << 8) | ((b as u32) << 16);
    let colorref = COLORREF(colorref_u32);

    // Persist to registry so both Settings and legacy Win32 apps agree.
    write_string(
        Hive::Hkcu,
        COLORS_KEY,
        "Background",
        &format!("{} {} {}", r, g, b),
    )?;
    let _ = write_string(Hive::Hkcu, DESKTOP_KEY, "WallPaper", "");

    // Primary path: official Windows 10/11 COM IDesktopWallpaper interface.
    let com_ok = unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        if let Ok(wp) = CoCreateInstance::<_, IDesktopWallpaper>(&DesktopWallpaper, None, CLSCTX_ALL)
        {
            let set_res = wp.SetBackgroundColor(colorref);
            // Only disable image wallpaper if currently enabled (avoids unnecessary desktop fade;
            // subsequent solid-color switches execute in 0ms!).
            let enabled_now = wp.GetStatus().map(|s| (s.0 & 1) != 0).unwrap_or(true);
            let en_res = if enabled_now {
                wp.Enable(false)
            } else {
                Ok(())
            };
            set_res.is_ok() && en_res.is_ok()
        } else {
            false
        }
    };

    // Always update live Win32 COLOR_DESKTOP too (instant fallback if COM unavailable).
    unsafe {
        let elem = [COLOR_DESKTOP.0 as i32];
        let cols = [colorref];
        let _ = SetSysColors(1, elem.as_ptr(), cols.as_ptr());
    }

    if !com_ok {
        broadcast_setting_change("Desktop");
    }
    Ok(())
}

pub fn set_windows_accent_color(r: u8, g: u8, b: u8) -> Result<()> {
    let abgr: u32 = 0xFF00_0000 | ((b as u32) << 16) | ((g as u32) << 8) | (r as u32);
    write_dword(Hive::Hkcu, DWM_KEY, "AccentColor", abgr)?;
    write_dword(Hive::Hkcu, DWM_KEY, "ColorizationColor", abgr)?;
    write_dword(Hive::Hkcu, DWM_KEY, "ColorizationAfterglow", abgr)?;
    broadcast_setting_change("ImmersiveColorSet");
    Ok(())
}

pub fn set_accent_on_start_taskbar(enabled: bool) -> Result<()> {
    write_dword(Hive::Hkcu, PERSONALIZE_KEY, "ColorPrevalence", if enabled { 1 } else { 0 })?;
    broadcast_setting_change("ImmersiveColorSet");
    Ok(())
}

pub fn set_accent_on_titlebar(enabled: bool) -> Result<()> {
    write_dword(Hive::Hkcu, DWM_KEY, "ColorPrevalence", if enabled { 1 } else { 0 })?;
    broadcast_setting_change("ImmersiveColorSet");
    Ok(())
}

pub fn set_taskbar_align_left(left: bool) -> Result<()> {
    write_dword(Hive::Hkcu, EXPLORER_ADV_KEY, "TaskbarAl", if left { 0 } else { 1 })?;
    broadcast_setting_change("TraySettings");
    Ok(())
}

pub fn set_taskbar_search_mode(mode: u32) -> Result<()> {
    write_dword(Hive::Hkcu, SEARCH_KEY, "SearchboxTaskbarMode", mode.min(3))?;
    broadcast_setting_change("TraySettings");
    Ok(())
}

pub fn set_taskbar_task_view(show: bool) -> Result<()> {
    write_dword(Hive::Hkcu, EXPLORER_ADV_KEY, "ShowTaskViewButton", if show { 1 } else { 0 })?;
    broadcast_setting_change("TraySettings");
    Ok(())
}

pub fn set_taskbar_widgets(show: bool) -> Result<()> {
    write_dword(Hive::Hkcu, EXPLORER_ADV_KEY, "TaskbarDa", if show { 1 } else { 0 })?;
    broadcast_setting_change("TraySettings");
    Ok(())
}

/// Windows 10 exclusive: toggle small taskbar icons.
pub fn set_taskbar_small_icons(small: bool) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        EXPLORER_ADV_KEY,
        "TaskbarSmallIcons",
        if small { 1 } else { 0 },
    )?;
    broadcast_setting_change("TraySettings");
    Ok(())
}

/// Windows 10 exclusive: toggle Tablet Mode.
pub fn set_tablet_mode(enabled: bool) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        IMMERSIVE_SHELL_KEY,
        "TabletMode",
        if enabled { 1 } else { 0 },
    )?;
    broadcast_setting_change("ShellState");
    Ok(())
}

/// Windows 10 exclusive: set taskbar edge (0=left, 1=top, 2=right, 3=bottom).
pub fn set_taskbar_edge(edge: u32) -> Result<()> {
    if let Some(mut bytes) = read_binary(Hive::Hkcu, STUCK_RECTS_KEY, "Settings") {
        if bytes.len() > 12 {
            bytes[12] = (edge.min(3)) as u8;
            write_binary(Hive::Hkcu, STUCK_RECTS_KEY, "Settings", &bytes)?;
            broadcast_setting_change("TraySettings");
        }
    }
    Ok(())
}
