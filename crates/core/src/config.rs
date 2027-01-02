use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ThemePreference {
    #[default]
    System,
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DarkShade {
    #[default]
    Slate,
    Zinc,
    Obsidian,
    Oled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum MaterialStyle {
    #[default]
    Mica,
    MicaAlt,
    Acrylic,
    Solid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AccentPreset {
    #[default]
    Windows,
    SkyBlue,
    Emerald,
    Violet,
    Amber,
    Rose,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Density {
    Compact,
    #[default]
    Standard,
    Comfortable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AppLanguage {
    #[default]
    System,
    ZhCn,
    ZhTw,
    EnUs,
}

impl AppLanguage {
    pub fn from_cli_str(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "zh-cn" | "zh_cn" | "chinesesimplified" | "chs" | "zh" => Self::ZhCn,
            "zh-tw" | "zh_tw" | "chinesetraditional" | "cht" => Self::ZhTw,
            "en" | "en-us" | "en_us" | "english" => Self::EnUs,
            _ => Self::System,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TintLevel {
    None,
    #[default]
    Subtle,
    Vivid,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub onboarding_done: bool,
    pub last_seen_version: String,
    pub auto_check_updates: bool,
    pub language: AppLanguage,
    /// Bottom-right toast auto-dismiss seconds (default 6; 0 = permanent until closed).
    pub toast_duration_secs: u32,
    pub theme: ThemePreference,
    pub dark_shade: DarkShade,
    pub material: MaterialStyle,
    pub accent: AccentPreset,
    pub surface_tint: TintLevel,
    pub density: Density,
    /// Large modern default corner radius (16px), user-tunable 0.0..=24.0 px
    pub corner_radius_px: f32,
    pub background_image: Option<String>,
    pub background_opacity: u8,
    pub ui_scale_percent: u8,
    pub sidebar_collapsed: bool,
    pub show_category_colors: bool,
    pub intercept_win_i: bool,
    pub intercept_ms_settings: bool,
    pub intercept_desktop_context: bool,
    pub autostart_hotkey_daemon: bool,
    pub autostart_app: bool,
    /// Keep a warm hidden window in system tray on close for <20ms instant Win+I / Smooth wake.
    #[serde(default = "default_true")]
    pub keep_resident_in_background: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            onboarding_done: false,
            last_seen_version: String::new(),
            auto_check_updates: true,
            language: AppLanguage::System,
            toast_duration_secs: 6,
            theme: ThemePreference::System,
            dark_shade: DarkShade::Slate,
            material: MaterialStyle::Mica,
            accent: AccentPreset::Windows,
            surface_tint: TintLevel::Subtle,
            density: Density::Standard,
            corner_radius_px: 16.0,
            background_image: None,
            background_opacity: 18,
            ui_scale_percent: 100,
            sidebar_collapsed: false,
            show_category_colors: true,
            intercept_win_i: false,
            intercept_ms_settings: false,
            intercept_desktop_context: false,
            autostart_hotkey_daemon: false,
            autostart_app: false,
            keep_resident_in_background: true,
        }
    }
}

impl AppConfig {
    pub fn config_path() -> PathBuf {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\Users\Administrator\AppData\Roaming"));
        base.join("RustWinSettings").join("config.json")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if let Ok(content) = std::fs::read_to_string(&path) {
            let clean = content.trim_start_matches('\u{feff}');
            if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(clean) {
                cfg.corner_radius_px = cfg.corner_radius_px.clamp(0.0, 24.0);
                cfg.background_opacity = cfg.background_opacity.min(60);
                cfg.ui_scale_percent = cfg.ui_scale_percent.clamp(90, 115);
                return cfg;
            }
        }
        Self::default()
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(path, json)?;
        Ok(())
    }

    /// Concentric control radius derived from outer card radius.
    pub fn control_radius_px(&self) -> f32 {
        (self.corner_radius_px - 5.0).clamp(3.0, 18.0)
    }

    /// Concentric modal/dialog radius derived from outer card radius.
    pub fn modal_radius_px(&self) -> f32 {
        (self.corner_radius_px + 4.0).clamp(4.0, 26.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_has_large_corner_radius() {
        let cfg = AppConfig::default();
        assert_eq!(cfg.corner_radius_px, 16.0);
        assert_eq!(cfg.control_radius_px(), 11.0);
        assert_eq!(cfg.modal_radius_px(), 20.0);
    }
}
