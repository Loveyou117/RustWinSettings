use gpui_kit::component::theme::{Theme, ThemeMode, ThemeTokens};
use gpui_kit::{App, Hsla, Pixels, Rgba, Window, WindowBackgroundAppearance, hsla, px};
use rws_core::{
    AccentPreset, AppConfig, DarkShade, Density, MaterialStyle, NavPage, ThemePreference, TintLevel,
};
use rws_win_api::WindowsCapabilities;

/// Clamp user-chosen material to what the current Windows build actually supports.
/// Windows 10 (< 22000) does NOT have DWM Mica / Mica Alt, so fall back cleanly to Solid.
pub fn effective_material(pref: MaterialStyle, caps: WindowsCapabilities) -> MaterialStyle {
    match pref {
        MaterialStyle::MicaAlt if !caps.supports_mica_alt => {
            if caps.supports_mica {
                MaterialStyle::Mica
            } else {
                MaterialStyle::Solid
            }
        }
        MaterialStyle::Mica if !caps.supports_mica => MaterialStyle::Solid,
        other => other,
    }
}

pub fn resolve_is_dark(pref: ThemePreference, win_apps_dark: bool) -> bool {
    match pref {
        ThemePreference::System => win_apps_dark,
        ThemePreference::Dark => true,
        ThemePreference::Light => false,
    }
}

pub fn accent_hsla(preset: AccentPreset, win_rgb: Option<(u8, u8, u8)>) -> Hsla {
    match preset {
        AccentPreset::Windows => {
            if let Some((r, g, b)) = win_rgb {
                let c: Hsla = Rgba {
                    r: r as f32 / 255.0,
                    g: g as f32 / 255.0,
                    b: b as f32 / 255.0,
                    a: 1.0,
                }
                .into();
                hsla(c.h, c.s.max(0.58), c.l.clamp(0.46, 0.58), 1.0)
            } else {
                hsla(214.0 / 360.0, 0.90, 0.56, 1.0)
            }
        }
        AccentPreset::SkyBlue => hsla(210.0 / 360.0, 0.92, 0.55, 1.0),
        AccentPreset::Emerald => hsla(158.0 / 360.0, 0.78, 0.43, 1.0),
        AccentPreset::Violet => hsla(258.0 / 360.0, 0.82, 0.60, 1.0),
        AccentPreset::Amber => hsla(32.0 / 360.0, 0.92, 0.50, 1.0),
        AccentPreset::Rose => hsla(346.0 / 360.0, 0.82, 0.56, 1.0),
    }
}

pub fn category_color(page: NavPage) -> Hsla {
    match page {
        NavPage::Home => hsla(199.0 / 360.0, 0.89, 0.54, 1.0),
        NavPage::System => hsla(217.0 / 360.0, 0.91, 0.58, 1.0),
        NavPage::BluetoothAndDevices => hsla(239.0 / 360.0, 0.84, 0.64, 1.0),
        NavPage::NetworkAndInternet => hsla(189.0 / 360.0, 0.92, 0.44, 1.0),
        NavPage::Personalization => hsla(271.0 / 360.0, 0.80, 0.62, 1.0),
        NavPage::Apps => hsla(160.0 / 360.0, 0.82, 0.42, 1.0),
        NavPage::Accounts => hsla(38.0 / 360.0, 0.92, 0.50, 1.0),
        NavPage::TimeAndLanguage => hsla(173.0 / 360.0, 0.78, 0.42, 1.0),
        NavPage::Gaming => hsla(346.0 / 360.0, 0.82, 0.56, 1.0),
        NavPage::Accessibility => hsla(258.0 / 360.0, 0.84, 0.62, 1.0),
        NavPage::PrivacyAndSecurity => hsla(25.0 / 360.0, 0.94, 0.54, 1.0),
        NavPage::WindowsUpdate => hsla(201.0 / 360.0, 0.94, 0.48, 1.0),
        NavPage::ShellSuite => hsla(18.0 / 360.0, 0.90, 0.52, 1.0),
        NavPage::AppSettings => hsla(258.0 / 360.0, 0.80, 0.60, 1.0),
        NavPage::AboutApp => hsla(220.0 / 360.0, 0.75, 0.58, 1.0),
    }
}

pub fn window_backdrop_for(material: MaterialStyle) -> WindowBackgroundAppearance {
    match material {
        MaterialStyle::Mica => WindowBackgroundAppearance::MicaBackdrop,
        MaterialStyle::MicaAlt => WindowBackgroundAppearance::MicaAltBackdrop,
        MaterialStyle::Acrylic => WindowBackgroundAppearance::Blurred,
        MaterialStyle::Solid => WindowBackgroundAppearance::Opaque,
    }
}

pub fn density_row_py(density: Density) -> Pixels {
    match density {
        Density::Compact => px(8.0),
        Density::Standard => px(12.0),
        Density::Comfortable => px(16.0),
    }
}

fn tint_mix(base: Hsla, accent: Hsla, level: TintLevel, dark: bool) -> Hsla {
    let factor = match level {
        TintLevel::None => 0.0,
        TintLevel::Subtle => if dark { 0.045 } else { 0.025 },
        TintLevel::Vivid => if dark { 0.11 } else { 0.06 },
    };
    if factor <= 0.0 {
        return base;
    }
    let b = base.to_rgb();
    let a = accent.to_rgb();
    let mixed: Hsla = Rgba {
        r: b.r * (1.0 - factor) + a.r * factor,
        g: b.g * (1.0 - factor) + a.g * factor,
        b: b.b * (1.0 - factor) + a.b * factor,
        a: b.a,
    }
    .into();
    mixed
}

/// Zero-lag differential theme application:
/// - Calls `window.set_background_appearance` ONLY if `material` actually changed (avoids DWM rebuild hitch).
/// - Calls `Theme::change` ONLY if Light/Dark polarity actually changed (avoids DirectWrite font scan hitch).
/// - Uses fast in-memory `Theme::update` for accent, dark shade, tint, and continuous px corner radius!
pub fn apply_app_theme_diff(
    cfg: &AppConfig,
    caps: WindowsCapabilities,
    win_apps_dark: bool,
    win_accent_rgb: Option<(u8, u8, u8)>,
    prev_dark: Option<bool>,
    prev_material: Option<MaterialStyle>,
    window: Option<&mut Window>,
    cx: &mut App,
) -> (bool, MaterialStyle) {
    let dark = resolve_is_dark(cfg.theme, win_apps_dark);
    let mode = if dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    let eff_mat = effective_material(cfg.material, caps);

    let has_window = window.is_some();
    if prev_material != Some(eff_mat) {
        if let Some(w) = window {
            w.set_background_appearance(window_backdrop_for(eff_mat));
        }
    }

    if has_window && caps.supports_dwm_corners {
        rws_win_api::reg::apply_process_window_corners(cfg.corner_radius_px, false);
    }

    if prev_dark != Some(dark) {
        Theme::change(mode, None, cx);
    }

    let primary = accent_hsla(cfg.accent, win_accent_rgb);
    let primary_hover = hsla(primary.h, primary.s, (primary.l + 0.045).min(0.74), 1.0);
    let primary_active = hsla(primary.h, primary.s, (primary.l - 0.055).max(0.24), 1.0);
    let r_lg = px(cfg.corner_radius_px.clamp(0.0, 24.0));
    let r_md = px(cfg.control_radius_px());
    let is_glass = eff_mat != MaterialStyle::Solid;

    Theme::update(cx, |theme| {
        theme.radius = r_md;
        theme.radius_lg = r_lg;

        theme.colors.primary = primary;
        theme.colors.primary_hover = primary_hover;
        theme.colors.primary_active = primary_active;
        theme.colors.primary_foreground = gpui_kit::white();
        theme.colors.button_primary = primary;
        theme.colors.button_primary_hover = primary_hover;
        theme.colors.button_primary_active = primary_active;
        theme.colors.button_primary_foreground = gpui_kit::white();
        theme.colors.ring = primary;
        theme.colors.slider_bar = primary;
        theme.colors.progress_bar = primary;
        theme.colors.link = primary;

        if dark {
            let (raw_bg, raw_card, raw_side, raw_muted, border_c) = match cfg.dark_shade {
                DarkShade::Slate => (
                    hsla(222.0 / 360.0, 0.22, 0.100, 1.0),
                    hsla(222.0 / 360.0, 0.20, 0.142, 1.0),
                    hsla(222.0 / 360.0, 0.26, 0.064, 1.0),
                    hsla(222.0 / 360.0, 0.18, 0.180, 1.0),
                    hsla(220.0 / 360.0, 0.16, 0.24, 0.68),
                ),
                DarkShade::Zinc => (
                    hsla(240.0 / 360.0, 0.06, 0.095, 1.0),
                    hsla(240.0 / 360.0, 0.06, 0.138, 1.0),
                    hsla(240.0 / 360.0, 0.06, 0.060, 1.0),
                    hsla(240.0 / 360.0, 0.06, 0.180, 1.0),
                    hsla(240.0 / 360.0, 0.05, 0.24, 0.68),
                ),
                DarkShade::Obsidian => (
                    hsla(230.0 / 360.0, 0.16, 0.066, 1.0),
                    hsla(230.0 / 360.0, 0.15, 0.108, 1.0),
                    hsla(230.0 / 360.0, 0.22, 0.036, 1.0),
                    hsla(230.0 / 360.0, 0.14, 0.150, 1.0),
                    hsla(230.0 / 360.0, 0.12, 0.21, 0.72),
                ),
                DarkShade::Oled => (
                    hsla(0.0, 0.0, 0.042, 1.0),
                    hsla(0.0, 0.0, 0.086, 1.0),
                    hsla(0.0, 0.0, 0.0, 1.0),
                    hsla(0.0, 0.0, 0.135, 1.0),
                    hsla(0.0, 0.0, 0.20, 0.74),
                ),
            };

            let base_bg = tint_mix(raw_bg, primary, cfg.surface_tint, true);
            let card_bg = tint_mix(raw_card, primary, cfg.surface_tint, true);
            let side_bg = tint_mix(raw_side, primary, cfg.surface_tint, true);

            theme.colors.muted = raw_muted;
            theme.colors.secondary = raw_muted;
            theme.colors.secondary_hover = hsla(raw_muted.h, raw_muted.s, raw_muted.l + 0.05, 1.0);

            if is_glass {
                let page_alpha = match eff_mat {
                    MaterialStyle::Acrylic => 0.62,
                    MaterialStyle::MicaAlt => 0.56,
                    _ => 0.52,
                };
                let chrome_alpha = match eff_mat {
                    MaterialStyle::Acrylic => 0.34,
                    MaterialStyle::MicaAlt => 0.28,
                    _ => 0.22,
                };
                theme.colors.background = base_bg.alpha(page_alpha);
                theme.colors.sidebar = side_bg.alpha(chrome_alpha);
                theme.colors.group_box = card_bg.alpha(0.76);
                theme.colors.border = hsla(0.0, 0.0, 1.0, 0.105);
                theme.colors.sidebar_border = hsla(0.0, 0.0, 1.0, 0.085);
                theme.colors.sidebar_accent = hsla(0.0, 0.0, 1.0, 0.09);
                theme.colors.popover = card_bg;
            } else {
                theme.colors.background = base_bg;
                theme.colors.sidebar = side_bg;
                theme.colors.group_box = card_bg;
                theme.colors.border = border_c;
                theme.colors.sidebar_border = border_c;
                theme.colors.sidebar_accent = hsla(0.0, 0.0, 1.0, 0.085);
                theme.colors.popover = card_bg;
            }
        } else {
            // Refined Fluent Light Mode: cool mist chrome + luminous alabaster rounded main page + pure white cards
            let raw_bg = hsla(220.0 / 360.0, 0.26, 0.968, 1.0);
            let raw_side = hsla(220.0 / 360.0, 0.22, 0.922, 1.0);
            let raw_card = hsla(0.0, 0.0, 1.0, 1.0);
            let raw_muted = hsla(220.0 / 360.0, 0.16, 0.912, 1.0);

            let base_bg = tint_mix(raw_bg, primary, cfg.surface_tint, false);
            let side_bg = tint_mix(raw_side, primary, cfg.surface_tint, false);
            let card_bg = tint_mix(raw_card, primary, cfg.surface_tint, false);

            theme.colors.muted = raw_muted;
            theme.colors.secondary = raw_muted;
            theme.colors.secondary_hover = hsla(220.0 / 360.0, 0.16, 0.875, 1.0);

            if is_glass {
                theme.colors.background = base_bg.alpha(0.68);
                theme.colors.sidebar = side_bg.alpha(0.32);
                theme.colors.group_box = card_bg.alpha(0.86);
                theme.colors.border = hsla(222.0 / 360.0, 0.20, 0.15, 0.095);
                theme.colors.sidebar_border = hsla(222.0 / 360.0, 0.20, 0.15, 0.075);
                theme.colors.sidebar_accent = hsla(222.0 / 360.0, 0.20, 0.15, 0.065);
                theme.colors.popover = card_bg;
            } else {
                theme.colors.background = base_bg;
                theme.colors.sidebar = side_bg;
                theme.colors.group_box = card_bg;
                theme.colors.border = hsla(222.0 / 360.0, 0.18, 0.86, 1.0);
                theme.colors.sidebar_border = hsla(222.0 / 360.0, 0.18, 0.86, 1.0);
                theme.colors.sidebar_accent = hsla(222.0 / 360.0, 0.20, 0.15, 0.065);
                theme.colors.popover = card_bg;
            }
        }

        theme.colors.title_bar = gpui_kit::transparent_black();
        theme.colors.title_bar_border = gpui_kit::transparent_black();
        theme.tokens = ThemeTokens::from(&theme.colors);
    });

    (dark, eff_mat)
}
