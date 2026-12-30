pub mod config;
pub mod registry;
pub mod version;

pub use config::{
    AccentPreset, AppConfig, DarkShade, Density, MaterialStyle, ThemePreference, TintLevel,
};
pub use registry::{
    NavPage, QuickActionKind, SearchResult, SettingItem, catalog, route_ms_settings_uri,
    search_catalog,
};
pub use version::{APP_VERSION, CURRENT_CHANGELOG, ChangelogEntry, is_newer_version};
