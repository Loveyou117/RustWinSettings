#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod assets;
mod onboarding;
mod pages;
mod palette;
mod theme_engine;
mod ui;
mod whats_new;

use app::SettingsApp;
use assets::SlimAssets;
use gpui_kit::component::TitleBar;
use gpui_kit::*;
use rws_core::{AppConfig, NavPage, route_ms_settings_uri};
use rws_shell_suite::smooth;
use rws_win_api::{integration, personalization};

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|a| a.eq_ignore_ascii_case("--restore-settings")) {
        let _ = integration::restore_all_native_settings();
        let _ = smooth::clear_smooth_settings_binding();
        let mut cfg = AppConfig::load();
        cfg.intercept_win_i = false;
        cfg.intercept_ms_settings = false;
        cfg.autostart_hotkey_daemon = false;
        let _ = cfg.save();
        return;
    }

    let initial_page = if args.iter().any(|a| a.eq_ignore_ascii_case("--appearance")) {
        NavPage::Personalization
    } else {
        args.iter()
            .skip(1)
            .find(|a| a.to_lowercase().starts_with("ms-settings:"))
            .map(|uri| route_ms_settings_uri(uri))
            .unwrap_or(NavPage::Home)
    };

    let force_onboarding = args
        .iter()
        .any(|a| a.eq_ignore_ascii_case("--onboarding") || a.eq_ignore_ascii_case("--onboarding-step2"));
    let force_whats_new = args.iter().any(|a| a.eq_ignore_ascii_case("--whats-new"));

    gpui_kit::application()
        .with_assets(SlimAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            app::bind_keys(cx);

            let cfg = AppConfig::load();
            let pers = personalization::query_personalization();
            let win_accent = integration::read_windows_accent_rgb();
            let (applied_dark, applied_material) = theme_engine::apply_app_theme_diff(
                &cfg,
                pers.apps_dark_mode,
                win_accent,
                None,
                None,
                None,
                cx,
            );

            let bounds = Bounds::centered(None, size(px(1220.0), px(800.0)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(900.0), px(620.0))),
                window_background: theme_engine::window_backdrop_for(cfg.material),
                ..TitleBar::window_options()
            };

            gpui_kit::open_window(options, cx, move |window, cx| {
                cx.new(|cx| {
                    SettingsApp::new(
                        initial_page,
                        force_onboarding,
                        force_whats_new,
                        cfg,
                        applied_dark,
                        applied_material,
                        window,
                        cx,
                    )
                })
            })
            .detach_and_log_err(cx);
        });
}
