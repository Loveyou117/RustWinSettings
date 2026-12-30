pub mod config;
pub mod i18n;
pub mod registry;
pub mod validation;
pub mod version;

pub use config::{
    AccentPreset, AppConfig, AppLanguage, DarkShade, Density, MaterialStyle, ThemePreference,
    TintLevel,
};
pub use i18n::{ResolvedLang, active_lang, set_active_lang, t_cur, t_cur_owned, tr, tr_owned};
pub use registry::{
    NavPage, QuickActionKind, SearchResult, SettingItem, SettingsRoute, catalog,
    route_ms_settings_full, route_ms_settings_uri, search_catalog,
};
pub use validation::{
    MAX_COMPUTER_NAME_LEN, MAX_HOTSPOT_SSID_LEN, MAX_PASSWORD_LEN, MAX_PATH_LEN, MAX_PROXY_LEN,
    MAX_SEARCH_LEN, MAX_USERNAME_LEN, clamp_input_len, validate_computer_name,
    validate_env_var_name, validate_hotspot_ssid, validate_image_path, validate_ipv4,
    validate_ntp_server, validate_proxy_server, validate_wifi_password, validate_windows_password,
    validate_windows_username,
};
pub use version::{APP_VERSION, CURRENT_CHANGELOG, ChangelogEntry, changelog_for, is_newer_version};
