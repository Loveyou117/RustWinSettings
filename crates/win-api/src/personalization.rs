use crate::reg::{
    Hive, broadcast_setting_change, delete_tree, key_exists, read_dword, write_dword, write_string,
};
use anyhow::Result;

const PERSONALIZE_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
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

    PersonalizationState {
        apps_dark_mode: apps_light == 0,
        system_dark_mode: sys_light == 0,
        transparency_enabled: transp != 0,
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
