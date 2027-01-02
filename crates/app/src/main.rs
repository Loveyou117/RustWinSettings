#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod assets;
mod datetime_picker;
mod extra_modals;
mod modals;
mod net_app_modals;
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
use rws_core::{AppConfig, AppLanguage, MaterialStyle, NavPage, SettingsRoute, route_ms_settings_full};
use rws_win_api::{integration, personalization, query_windows_capabilities};

fn main() {
    let args: Vec<String> = std::env::args().collect();

    // Graceful quit entrypoint (used by uninstaller / scripts to close a resident tray instance cleanly).
    if args.iter().any(|a| a.eq_ignore_ascii_case("--quit")) {
        let _ = integration::try_forward_uri_to_running_instance("__QUIT__");
        return;
    }

    // Uninstaller / user recovery entrypoint: restores all stock Windows settings hooks cleanly.
    if args.iter().any(|a| a.eq_ignore_ascii_case("--restore-settings")) {
        let _ = integration::restore_all_native_settings();
        let mut cfg = AppConfig::load();
        cfg.intercept_win_i = false;
        cfg.intercept_ms_settings = false;
        cfg.intercept_desktop_context = false;
        cfg.autostart_hotkey_daemon = false;
        cfg.autostart_app = false;
        let caps = query_windows_capabilities();
        if !caps.supports_mica
            && matches!(cfg.material, MaterialStyle::Mica | MaterialStyle::MicaAlt)
        {
            cfg.material = MaterialStyle::Solid;
        }
        let _ = cfg.save();
        return;
    }

    // Silent post-install initializer called by Inno Setup to persist chosen language & takeover mode.
    if args.iter().any(|a| a.eq_ignore_ascii_case("--init-install")) {
        let mut cfg = AppConfig::load();
        for a in &args {
            if let Some(lang_val) = a.strip_prefix("--lang=") {
                cfg.language = AppLanguage::from_cli_str(lang_val);
            } else if let Some(mode) = a.strip_prefix("--takeover=") {
                match mode.to_lowercase().as_str() {
                    "hotkey" => {
                        cfg.intercept_win_i = true;
                        cfg.autostart_hotkey_daemon = true;
                        cfg.intercept_ms_settings = false;
                        cfg.intercept_desktop_context = false;
                        let _ = integration::set_hotkey_autostart(true);
                        let _ = integration::start_hotkey_daemon();
                        let _ = integration::set_ms_settings_intercepted(false);
                        let _ = integration::set_desktop_context_intercepted(false);
                    }
                    "full" => {
                        cfg.intercept_win_i = true;
                        cfg.autostart_hotkey_daemon = true;
                        cfg.intercept_ms_settings = true;
                        cfg.intercept_desktop_context = true;
                        let _ = integration::set_full_system_takeover(true);
                    }
                    _ => {
                        cfg.intercept_win_i = false;
                        cfg.autostart_hotkey_daemon = false;
                        cfg.intercept_ms_settings = false;
                        cfg.intercept_desktop_context = false;
                    }
                }
            } else if let Some(prewarm) = a.strip_prefix("--prewarm=") {
                match prewarm.to_lowercase().as_str() {
                    "on" | "1" | "true" => {
                        cfg.autostart_app = true;
                        cfg.keep_resident_in_background = true;
                        let _ = integration::set_app_autostart(true);
                    }
                    "off" | "0" | "false" => {
                        cfg.autostart_app = false;
                        let _ = integration::set_app_autostart(false);
                    }
                    _ => {}
                }
            }
        }
        let caps = query_windows_capabilities();
        if !caps.supports_mica
            && matches!(cfg.material, MaterialStyle::Mica | MaterialStyle::MicaAlt)
        {
            cfg.material = MaterialStyle::Solid;
        }
        let _ = cfg.save();
        return;
    }

    let raw_uri = args
        .iter()
        .skip(1)
        .find(|a| a.to_lowercase().starts_with("ms-settings:"))
        .cloned();

    let force_onboarding = args
        .iter()
        .any(|a| a.eq_ignore_ascii_case("--onboarding") || a.eq_ignore_ascii_case("--onboarding-step2"));
    let force_whats_new = args.iter().any(|a| a.eq_ignore_ascii_case("--whats-new"));
    let start_in_background = args
        .iter()
        .any(|a| a.eq_ignore_ascii_case("--background") || a.eq_ignore_ascii_case("--minimized"));

    // Single-instance zero-latency Named Pipe IPC: if RustWinSettings is already running,
    // wake it & forward the URI in <1 ms (unless we were explicitly asked to start hidden in background).
    if !force_onboarding && !force_whats_new {
        if start_in_background {
            if integration::try_forward_uri_to_running_instance("__PING__") {
                return;
            }
        } else {
            let forward_uri = raw_uri.as_deref().unwrap_or("ms-settings:home");
            if integration::try_forward_uri_to_running_instance(forward_uri) {
                return;
            }
        }
    }

    let initial_route = if args.iter().any(|a| a.eq_ignore_ascii_case("--appearance")) {
        SettingsRoute {
            page: NavPage::AppSettings,
            sub_tab: Some("appearance"),
        }
    } else if let Some(uri) = &raw_uri {
        route_ms_settings_full(uri)
    } else {
        SettingsRoute {
            page: NavPage::Home,
            sub_tab: None,
        }
    };

    gpui_kit::application()
        .with_assets(SlimAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            app::bind_keys(cx);

            let mut cfg = AppConfig::load();
            let heal_hotkey = cfg.intercept_win_i;
            let heal_autostart = cfg.autostart_hotkey_daemon;
            std::thread::spawn(move || {
                integration::ensure_hotkey_daemon_healthy(heal_hotkey, heal_autostart);
            });
            rws_core::set_active_lang(rws_core::ResolvedLang::from_pref(cfg.language));
            let caps = query_windows_capabilities();
            if !caps.supports_mica
                && matches!(cfg.material, MaterialStyle::Mica | MaterialStyle::MicaAlt)
            {
                cfg.material = MaterialStyle::Solid;
            }
            let pers = personalization::query_personalization();
            let win_accent = integration::read_windows_accent_rgb();
            let (applied_dark, applied_material) = theme_engine::apply_app_theme_diff(
                &cfg,
                caps,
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
                window_background: theme_engine::window_backdrop_for(applied_material),
                show: !start_in_background,
                focus: !start_in_background,
                ..TitleBar::window_options()
            };

            gpui_kit::open_window(options, cx, move |window, cx| {
                let entity = cx.new(|cx| {
                    SettingsApp::new(
                        initial_route,
                        force_onboarding,
                        force_whats_new,
                        start_in_background,
                        cfg,
                        caps,
                        applied_dark,
                        applied_material,
                        window,
                        cx,
                    )
                });
                let entity_for_close = entity.clone();
                window.on_window_should_close(cx, move |_window, cx| {
                    if app::is_force_quit_requested() {
                        rws_win_api::tray::stop_tray_icon();
                        return true;
                    }
                    let keep_resident =
                        entity_for_close.read(cx).config.keep_resident_in_background;
                    if keep_resident {
                        integration::hide_own_window_and_trim_memory();
                        false
                    } else {
                        rws_win_api::tray::stop_tray_icon();
                        true
                    }
                });
                entity
            })
            .detach_and_log_err(cx);
        });
}
