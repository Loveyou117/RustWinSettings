use crate::assets::APP_LOGO_PATH;
use crate::onboarding::render_onboarding;
use crate::pages;
use crate::palette::render_command_palette;
use crate::theme_engine::{apply_app_theme_diff, category_color};
use crate::whats_new::render_whats_new;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::slider::{SliderEvent, SliderState};
use gpui_kit::component::{ActiveTheme, Icon, Sizable as _, StyledExt, TitleBar, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::{
    APP_VERSION, AppConfig, MaterialStyle, NavPage, QuickActionKind, ThemePreference,
    search_catalog,
};
use rws_shell_suite::{
    ArgusStatus, ArkeStatus, SmoothStatus, SuiteApp, argus, arke, install_suite_app, smooth,
};
use rws_updater::{ReleaseInfo, check_self_update, download_and_apply_hot_update};
use rws_win_api::{
    AccessibilityState, ActivationSummary, AdvancedState, AppAudioSession, AudioEndpointInfo,
    AudioState, ColorFilterState, DevicesState, DisplayInfo, DisplayModeOption, DriveInfo,
    GpuAppPref, InstalledApp, IntegrationState, LocalUserInfo, MsixAppInfo, NetworkState,
    PersonalizationState, PowerState, PowerTimeouts, PrivacySecurityState, ScannedBluetoothDevice,
    ServiceInfo, StartupItem, SystemExtrasState, SystemInfo, TimeLanguageState, TouchpadSettings,
    UpdateHistoryItem, VpnEntry, WifiNetworkInfo, WindowsUpdateState, accessibility, accounts_time,
    advanced, apps, audio_ext, devices, devices_ext, display_ext, integration, native_pages,
    network, network_ext, personalization, power_ext, privacy_update, system, wifi,
};
use std::sync::mpsc;

gpui_kit::actions!(
    rws,
    [
        TogglePalette,
        ClosePalette,
        PaletteUp,
        PaletteDown,
        RefreshAll
    ]
);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("ctrl-k", TogglePalette, None),
        KeyBinding::new("escape", ClosePalette, None),
        KeyBinding::new("up", PaletteUp, None),
        KeyBinding::new("down", PaletteDown, None),
        KeyBinding::new("f5", RefreshAll, None),
    ]);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemTab {
    Display,
    Sound,
    Power,
    Storage,
    Extras,
    About,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuiteTab {
    Takeover,
    Smooth,
    Argus,
    Arke,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppsTab {
    Startup,
    Installed,
    StoreApps,
    Services,
    Defaults,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersonalizationTab {
    WindowsStyle,
    AppAppearance,
    Fonts,
    Tweaks,
}

#[derive(Debug, Clone)]
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate(String),
    Available(ReleaseInfo),
    Downloading { label: String, percent: f64 },
    Error(String),
}

#[derive(Debug, Clone)]
pub struct SuiteInstallProgress {
    pub app: SuiteApp,
    pub label: String,
    pub percent: f64,
}

/// Persistent off-thread worker for rapid slider writes (audio volume, mouse speed, night light)
/// so dragging sliders NEVER initializes COM or blocks the GPUI render loop!
enum FastWorkerMsg {
    SetVolume(u32),
    SetMouseSpeed(u32),
    SetNightLight(bool, u32),
}

fn spawn_fast_worker() -> mpsc::Sender<FastWorkerMsg> {
    let (tx, rx) = mpsc::channel::<FastWorkerMsg>();
    std::thread::spawn(move || {
        while let Ok(mut msg) = rx.recv() {
            // Coalesce burst slider drag events: keep only the latest value in queue!
            while let Ok(newer) = rx.try_recv() {
                msg = newer;
            }
            match msg {
                FastWorkerMsg::SetVolume(v) => {
                    let _ = system::set_master_volume(v);
                }
                FastWorkerMsg::SetMouseSpeed(s) => {
                    let _ = devices::set_mouse_speed(s);
                }
                FastWorkerMsg::SetNightLight(en, strength) => {
                    let _ = display_ext::apply_night_light_gamma(en, strength);
                }
            }
        }
    });
    tx
}

pub struct SettingsApp {
    pub config: AppConfig,
    pub applied_dark: bool,
    pub applied_material: MaterialStyle,

    pub active_page: NavPage,
    pub system_tab: SystemTab,
    pub suite_tab: SuiteTab,
    pub apps_tab: AppsTab,
    pub personalization_tab: PersonalizationTab,

    // Onboarding & Post-update What's New workflow
    pub show_onboarding: bool,
    pub onboarding_step: usize,
    pub pending_whats_new_after_onboarding: bool,
    pub show_whats_new: bool,

    // Auto-updater & Suite 1-click installer
    pub update_status: UpdateStatus,
    pub suite_installing: Option<SuiteInstallProgress>,

    // Command palette & inputs / sliders
    pub palette_open: bool,
    pub palette_selected: usize,
    pub palette_input: Entity<InputState>,
    pub proxy_input: Entity<InputState>,
    pub wallpaper_input: Entity<InputState>,
    pub lockscreen_input: Entity<InputState>,
    pub apps_filter_input: Entity<InputState>,
    pub fonts_filter_input: Entity<InputState>,
    pub wifi_pwd_input: Entity<InputState>,
    pub new_user_name_input: Entity<InputState>,
    pub new_user_pwd_input: Entity<InputState>,
    pub volume_slider: Entity<SliderState>,
    pub mouse_speed_slider: Entity<SliderState>,
    pub radius_slider: Entity<SliderState>,
    pub night_light_slider: Entity<SliderState>,
    pub brightness_slider: Entity<SliderState>,
    pub focus_handle: FocusHandle,
    fast_tx: mpsc::Sender<FastWorkerMsg>,

    // Core Windows state (all heavy items hydrated asynchronously!)
    pub sys_info: SystemInfo,
    pub displays: Vec<DisplayInfo>,
    pub display_modes: Vec<DisplayModeOption>,
    pub night_light_on: bool,
    pub night_light_strength: u32,
    pub brightness_percent: u32,
    pub audio: AudioState,
    pub audio_outputs: Vec<AudioEndpointInfo>,
    pub audio_inputs: Vec<AudioEndpointInfo>,
    pub audio_sessions: Vec<AppAudioSession>,
    pub power: PowerState,
    pub power_timeouts: PowerTimeouts,
    pub activation: ActivationSummary,
    pub drives: Vec<DriveInfo>,
    pub temp_stats: (std::path::PathBuf, u64, usize),
    pub personalization: PersonalizationState,
    pub lockscreen_image: String,
    pub installed_fonts: Vec<(String, String)>,
    pub network: NetworkState,
    pub wifi_networks: Vec<WifiNetworkInfo>,
    pub wifi_connect_ssid: Option<String>,
    pub vpn_entries: Vec<VpnEntry>,
    pub devices: DevicesState,
    pub bt_devices: Vec<ScannedBluetoothDevice>,
    pub bt_scanning: bool,
    pub touchpad: TouchpadSettings,
    pub advanced: AdvancedState,
    pub system_extras: SystemExtrasState,
    pub accessibility: AccessibilityState,
    pub color_filter: ColorFilterState,
    pub privacy: PrivacySecurityState,
    pub windows_update: WindowsUpdateState,
    pub update_history: Vec<UpdateHistoryItem>,
    pub active_hours: (u32, u32),
    pub local_users: Vec<LocalUserInfo>,
    pub dynamic_lock: bool,
    pub time_lang: TimeLanguageState,
    pub keyboard_layouts: Vec<(String, String)>,
    pub online_speech: bool,
    pub gpu_app_prefs: Vec<GpuAppPref>,
    pub gamedvr_fps60: bool,
    pub integration: IntegrationState,

    pub startup_items: Vec<StartupItem>,
    pub installed_apps: Vec<InstalledApp>,
    pub msix_apps: Vec<MsixAppInfo>,
    pub default_assocs: Vec<(&'static str, String)>,
    pub services: Vec<ServiceInfo>,

    pub apps_loaded: bool,
    pub devices_loaded: bool,
    pub wifi_loaded: bool,
    pub users_loaded: bool,
    pub fonts_loaded: bool,
    pub update_hist_loaded: bool,

    // Rust Shell Suite
    pub argus: ArgusStatus,
    pub arke: ArkeStatus,
    pub smooth: SmoothStatus,

    pub status_message: Option<(String, bool)>,
    _subscriptions: Vec<Subscription>,
}

impl SettingsApp {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        initial_page: NavPage,
        force_onboarding: bool,
        force_whats_new: bool,
        config: AppConfig,
        applied_dark: bool,
        applied_material: MaterialStyle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        window.set_window_title("RustWinSettings");

        let fast_tx = spawn_fast_worker();

        // Microsecond-level reads ONLY for instantaneous first paint!
        let sys_info = system::query_system_info();
        let personalization = personalization::query_personalization();
        let advanced = advanced::query_advanced_state();
        let system_extras = accessibility::query_system_extras();
        let a11y = accessibility::query_accessibility();
        let color_filter = native_pages::query_color_filter_and_kbd();
        let privacy = privacy_update::query_privacy_security();
        let windows_update = privacy_update::query_windows_update();
        let active_hours = native_pages::query_active_hours();
        let time_lang = accounts_time::query_time_language();
        let keyboard_layouts = native_pages::query_keyboard_layouts();
        let online_speech = native_pages::query_online_speech();
        let gpu_app_prefs = native_pages::query_gpu_app_prefs();
        let gamedvr_fps60 = native_pages::query_gamedvr_fps_60();
        let dynamic_lock = native_pages::query_dynamic_lock();
        let lockscreen_image = native_pages::read_lockscreen_image();
        let touchpad = devices_ext::query_touchpad_settings();
        let activation = power_ext::query_activation_summary();
        let integration_st = integration::query_integration_state();
        let mouse = devices::query_mouse_settings();
        let default_assocs = native_pages::query_default_associations();
        let smooth_st = smooth::inspect_smooth();

        let palette_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("输入关键词搜索全部 Windows 11 设置、Argus / Arke / Smooth...")
        });
        let proxy_input = cx.new(|cx| InputState::new(window, cx).placeholder("例如 127.0.0.1:10090"));
        let wp_init = integration_st.current_wallpaper.clone();
        let wallpaper_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("点击右侧「浏览」选择本地壁纸图片")
                .default_value(wp_init)
        });
        let ls_init = lockscreen_image.clone();
        let lockscreen_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("点击右侧「浏览」选择锁屏壁纸图片")
                .default_value(ls_init)
        });
        let apps_filter_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("实时筛选应用、商店程序、启动项或服务...")
        });
        let fonts_filter_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("按字体名称搜索已安装字体..."));
        let wifi_pwd_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("输入 Wi-Fi 密码（已保存网络可留空）"));
        let new_user_name_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("新本地用户名"));
        let new_user_pwd_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("登录密码（可留空）"));

        let volume_slider = cx.new(|_| SliderState::new().min(0.0).max(100.0).step(1.0).default_value(50.0));
        let mouse_init = mouse.speed as f32;
        let mouse_speed_slider =
            cx.new(|_| SliderState::new().min(1.0).max(20.0).step(1.0).default_value(mouse_init));
        let rad_init = config.corner_radius_px;
        let radius_slider =
            cx.new(|_| SliderState::new().min(0.0).max(24.0).step(1.0).default_value(rad_init));
        let night_light_slider =
            cx.new(|_| SliderState::new().min(10.0).max(75.0).step(5.0).default_value(40.0));
        let brightness_slider =
            cx.new(|_| SliderState::new().min(5.0).max(100.0).step(5.0).default_value(80.0));

        let mut subs = Vec::new();
        subs.push(cx.subscribe_in(
            &palette_input,
            window,
            |this, _, ev: &InputEvent, window, cx| match ev {
                InputEvent::Change => {
                    this.palette_selected = 0;
                    cx.notify();
                }
                InputEvent::PressEnter { .. } => {
                    if this.palette_open {
                        let q = this.palette_input.read(cx).value().to_string();
                        let results = search_catalog(&q);
                        if let Some(res) = results.get(this.palette_selected) {
                            let act = res.item.action.clone();
                            this.execute_quick_action(act, window, cx);
                        }
                    }
                }
                _ => {}
            },
        ));

        subs.push(cx.subscribe(&apps_filter_input, |_, _, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::Change) {
                cx.notify();
            }
        }));
        subs.push(cx.subscribe(&fonts_filter_input, |_, _, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::Change) {
                cx.notify();
            }
        }));

        // Zero-lag coalesced slider subscriptions!
        subs.push(cx.subscribe(&volume_slider, |this, _, ev: &SliderEvent, cx| {
            let val = match ev {
                SliderEvent::Change(v) | SliderEvent::Release(v) => v.end().round() as u32,
            };
            this.audio.volume_percent = val;
            let _ = this.fast_tx.send(FastWorkerMsg::SetVolume(val));
            cx.notify();
        }));

        subs.push(cx.subscribe(&mouse_speed_slider, |this, _, ev: &SliderEvent, cx| {
            let val = match ev {
                SliderEvent::Change(v) | SliderEvent::Release(v) => v.end().round() as u32,
            };
            this.devices.mouse.speed = val;
            let _ = this.fast_tx.send(FastWorkerMsg::SetMouseSpeed(val));
            cx.notify();
        }));

        // Instant in-memory large R-corner slider (0..=24px) — only saves to disk on Release!
        subs.push(cx.subscribe_in(
            &radius_slider,
            window,
            |this, _, ev: &SliderEvent, window, cx| match ev {
                SliderEvent::Change(v) => {
                    this.config.corner_radius_px = v.end().round().clamp(0.0, 24.0);
                    this.apply_theme_only(window, cx);
                }
                SliderEvent::Release(v) => {
                    this.config.corner_radius_px = v.end().round().clamp(0.0, 24.0);
                    this.apply_and_save_config(window, cx);
                }
            },
        ));

        subs.push(cx.subscribe(&night_light_slider, |this, _, ev: &SliderEvent, cx| {
            let val = match ev {
                SliderEvent::Change(v) | SliderEvent::Release(v) => v.end().round() as u32,
            };
            this.night_light_strength = val;
            if this.night_light_on {
                let _ = this.fast_tx.send(FastWorkerMsg::SetNightLight(true, val));
            }
            cx.notify();
        }));

        subs.push(cx.subscribe(&brightness_slider, |this, _, ev: &SliderEvent, cx| {
            if let SliderEvent::Release(v) = ev {
                let val = v.end().round() as u32;
                this.brightness_percent = val;
                cx.spawn(async move |this, cx| {
                    let res = cx
                        .background_executor()
                        .spawn(async move { display_ext::set_laptop_brightness(val) })
                        .await;
                    let _ = this.update(cx, |this, cx| match res {
                        Ok(()) => this.toast_ok(format!("屏幕亮度已调至 {}%", val), cx),
                        Err(e) => this.toast_err(format!("{}", e), cx),
                    });
                })
                .detach();
                cx.notify();
            }
        }));

        // Background async hydration immediately after first paint
        cx.spawn_in(window, async move |this, cx| {
            let (displays, modes, audio, outs, ins, sessions, power, timeouts, drives, net, startups, argus_s, arke_s) = cx
                .background_executor()
                .spawn(async {
                    let disps = system::query_displays();
                    let modes = disps
                        .first()
                        .map(|d| display_ext::query_display_modes(&d.device_name))
                        .unwrap_or_default();
                    let (outs, ins) = audio_ext::query_audio_endpoints();
                    let sessions = audio_ext::query_app_audio_sessions();
                    (
                        disps,
                        modes,
                        system::query_audio_state(),
                        outs,
                        ins,
                        sessions,
                        system::query_power_state(),
                        power_ext::query_power_timeouts(),
                        system::query_drives(),
                        network::query_network_state(),
                        apps::query_startup_items(),
                        argus::inspect_argus_fast(),
                        arke::inspect_arke_fast(),
                    )
                })
                .await;

            let _ = this.update_in(cx, |this, window, cx| {
                let vol = audio.volume_percent as f32;
                let proxy_srv = net.proxy_server.clone();
                this.displays = displays;
                this.display_modes = modes;
                this.audio = audio;
                this.audio_outputs = outs;
                this.audio_inputs = ins;
                this.audio_sessions = sessions;
                this.power = power;
                this.power_timeouts = timeouts;
                this.drives = drives;
                this.network = net;
                this.startup_items = startups;
                this.argus = argus_s;
                this.arke = arke_s;
                this.volume_slider.update(cx, |s, cx| s.set_value(vol, window, cx));
                if !proxy_srv.is_empty() {
                    this.proxy_input.update(cx, |i, cx| i.set_value(proxy_srv, window, cx));
                }
                cx.notify();
            });

            // Phase 2 background cache sizing
            let (temp_stats, argus_bytes, arke_bytes) = cx
                .background_executor()
                .spawn(async {
                    (
                        system::temp_folder_stats(),
                        rws_shell_suite::process::dir_size_bytes(&argus::argus_local_dir()),
                        rws_shell_suite::process::dir_size_bytes(&arke::arke_local_dir()),
                    )
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.temp_stats = temp_stats;
                this.argus.history_bytes = argus_bytes;
                this.arke.index_cache_bytes = arke_bytes;
                cx.notify();
            });
        })
        .detach();

        // Requirement #8: After every upgrade (or first install), show Onboarding first, then What's New!
        let is_upgraded = !config.last_seen_version.is_empty() && config.last_seen_version != APP_VERSION;
        let is_brand_new = !config.onboarding_done;
        let show_onboarding = if force_whats_new && !force_onboarding {
            false
        } else {
            force_onboarding || is_brand_new || is_upgraded
        };
        let pending_whats_new_after_onboarding = !force_whats_new && (is_brand_new || is_upgraded);
        let show_whats_new = force_whats_new;
        let auto_check = config.auto_check_updates;
        let start_p_tab = if std::env::args().any(|a| a.eq_ignore_ascii_case("--appearance")) {
            PersonalizationTab::AppAppearance
        } else {
            PersonalizationTab::WindowsStyle
        };
        let start_ob_step = if std::env::args().any(|a| a.eq_ignore_ascii_case("--onboarding-step2")) {
            1
        } else {
            0
        };

        let mut app = Self {
            config,
            applied_dark,
            applied_material,
            active_page: initial_page,
            system_tab: SystemTab::Display,
            suite_tab: SuiteTab::Takeover,
            apps_tab: AppsTab::Startup,
            personalization_tab: start_p_tab,
            show_onboarding,
            onboarding_step: start_ob_step,
            pending_whats_new_after_onboarding,
            show_whats_new,
            update_status: UpdateStatus::Idle,
            suite_installing: None,
            palette_open: false,
            palette_selected: 0,
            palette_input,
            proxy_input,
            wallpaper_input,
            lockscreen_input,
            apps_filter_input,
            fonts_filter_input,
            wifi_pwd_input,
            new_user_name_input,
            new_user_pwd_input,
            volume_slider,
            mouse_speed_slider,
            radius_slider,
            night_light_slider,
            brightness_slider,
            focus_handle: cx.focus_handle(),
            fast_tx,
            sys_info,
            displays: Vec::new(),
            display_modes: Vec::new(),
            night_light_on: false,
            night_light_strength: 40,
            brightness_percent: 80,
            audio: AudioState {
                volume_percent: 50,
                muted: false,
                default_device: "正在加载音频设备...".into(),
                active_device_count: 0,
            },
            audio_outputs: Vec::new(),
            audio_inputs: Vec::new(),
            audio_sessions: Vec::new(),
            power: PowerState {
                plans: Vec::new(),
                on_ac_power: true,
                has_battery: false,
                battery_percent: None,
            },
            power_timeouts: PowerTimeouts {
                ac_display_mins: 15,
                dc_display_mins: 5,
                ac_sleep_mins: 30,
                dc_sleep_mins: 15,
                fast_startup: true,
                hibernate_enabled: true,
            },
            activation,
            drives: Vec::new(),
            temp_stats: (std::env::temp_dir(), 0, 0),
            personalization,
            lockscreen_image,
            installed_fonts: Vec::new(),
            network: NetworkState {
                proxy_enabled: false,
                proxy_server: String::new(),
                adapters: Vec::new(),
            },
            wifi_networks: Vec::new(),
            wifi_connect_ssid: None,
            vpn_entries: Vec::new(),
            devices: DevicesState {
                bluetooth_devices: Vec::new(),
                mouse,
                printers: Vec::new(),
                autoplay_enabled: true,
            },
            bt_devices: Vec::new(),
            bt_scanning: false,
            touchpad,
            advanced,
            system_extras,
            accessibility: a11y,
            color_filter,
            privacy,
            windows_update,
            update_history: Vec::new(),
            active_hours,
            local_users: Vec::new(),
            dynamic_lock,
            time_lang,
            keyboard_layouts,
            online_speech,
            gpu_app_prefs,
            gamedvr_fps60,
            integration: integration_st,
            startup_items: Vec::new(),
            installed_apps: Vec::new(),
            msix_apps: Vec::new(),
            default_assocs,
            services: Vec::new(),
            apps_loaded: false,
            devices_loaded: false,
            wifi_loaded: false,
            users_loaded: false,
            fonts_loaded: false,
            update_hist_loaded: false,
            argus: ArgusStatus {
                installed: false,
                exe_path: std::path::PathBuf::from(r"C:\Program Files\Argus\argus.exe"),
                config_dir: argus::argus_config_dir(),
                local_dir: argus::argus_local_dir(),
                history_bytes: 0,
                process: Default::default(),
                replaces_taskmgr: false,
                ifeo_debugger: None,
                config: rws_shell_suite::ArgusConfig {
                    kernel_sensors: true,
                    nav_position: "top".into(),
                    gpu_layout: "grid".into(),
                    default_page: "processes".into(),
                    tray_rate_notice: true,
                },
            },
            arke: ArkeStatus {
                installed: false,
                exe_path: std::path::PathBuf::from(r"C:\Program Files\Arke\arke.exe"),
                config_dir: arke::arke_config_dir(),
                local_dir: arke::arke_local_dir(),
                index_cache_bytes: 0,
                process: Default::default(),
                config: rws_shell_suite::ArkeConfig {
                    theme: "system".into(),
                    material: "mica".into(),
                    tab_layout: "horizontal".into(),
                    density: "standard".into(),
                    default_view: "details".into(),
                    open_folders_in_arke: false,
                    win_e_opens_arke: false,
                    show_hidden: false,
                    show_extensions: true,
                    show_thumbnails: true,
                    folder_sizes: true,
                    global_search: true,
                    fast_copy: true,
                    fast_recycle: true,
                    keep_running: true,
                    autostart: true,
                    tray_icon: true,
                },
            },
            smooth: smooth_st,
            status_message: None,
            _subscriptions: subs,
        };

        app.hydrate_page_if_needed(initial_page, cx);
        if auto_check {
            app.start_check_update(true, cx);
        }
        app
    }

    pub fn toast_ok(&mut self, msg: impl Into<String>, cx: &mut Context<Self>) {
        self.status_message = Some((msg.into(), false));
        cx.notify();
    }

    pub fn toast_err(&mut self, msg: impl Into<String>, cx: &mut Context<Self>) {
        self.status_message = Some((msg.into(), true));
        cx.notify();
    }

    pub fn save_config_async(&self, cx: &mut Context<Self>) {
        let cfg = self.config.clone();
        cx.background_executor()
            .spawn(async move {
                let _ = cfg.save();
            })
            .detach();
    }

    pub fn apply_theme_only(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (d, m) = apply_app_theme_diff(
            &self.config,
            self.personalization.apps_dark_mode,
            self.integration.windows_accent_rgb,
            Some(self.applied_dark),
            Some(self.applied_material),
            Some(window),
            cx,
        );
        self.applied_dark = d;
        self.applied_material = m;
        cx.notify();
    }

    pub fn apply_and_save_config(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.apply_theme_only(window, cx);
        self.save_config_async(cx);
    }

    pub fn finish_onboarding(&mut self, cx: &mut Context<Self>) {
        self.config.onboarding_done = true;
        self.show_onboarding = false;
        if self.pending_whats_new_after_onboarding {
            self.pending_whats_new_after_onboarding = false;
            self.show_whats_new = true;
        } else {
            self.config.last_seen_version = APP_VERSION.to_string();
        }
        self.save_config_async(cx);
        cx.notify();
    }

    pub fn dismiss_whats_new(&mut self, cx: &mut Context<Self>) {
        self.show_whats_new = false;
        self.config.last_seen_version = APP_VERSION.to_string();
        self.save_config_async(cx);
        self.toast_ok("欢迎使用 RustWinSettings！任意位置按 Ctrl+K 可秒搜全部设置", cx);
    }

    pub fn start_check_update(&mut self, silent: bool, cx: &mut Context<Self>) {
        if matches!(
            self.update_status,
            UpdateStatus::Checking | UpdateStatus::Downloading { .. }
        ) {
            return;
        }
        if !silent {
            self.update_status = UpdateStatus::Checking;
            cx.notify();
        }
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async { check_self_update() })
                .await;
            let _ = this.update(cx, |this, cx| match res {
                Ok(rel) if rel.is_newer => {
                    let tag = rel.tag.clone();
                    this.update_status = UpdateStatus::Available(rel);
                    this.toast_ok(format!("发现新版本 {}，前往「关于与自动更新」可一键热更新", tag), cx);
                }
                Ok(rel) => {
                    this.update_status = UpdateStatus::UpToDate(rel.tag.clone());
                    if !silent {
                        this.toast_ok(format!("当前已是最新版本 ({})", rel.tag), cx);
                    }
                    cx.notify();
                }
                Err(e) => {
                    if !silent {
                        this.update_status = UpdateStatus::Error(e.to_string());
                        this.toast_err(format!("检查更新失败: {}", e), cx);
                    } else {
                        this.update_status = UpdateStatus::Idle;
                    }
                }
            });
        })
        .detach();
    }

    pub fn start_hot_update(&mut self, release: ReleaseInfo, cx: &mut Context<Self>) {
        let tag = release.tag.clone();
        self.update_status = UpdateStatus::Downloading {
            label: format!("正在下载 {} 更新包...", tag),
            percent: 5.0,
        };
        cx.notify();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    download_and_apply_hot_update(&release, |_dl, _tot| {})
                })
                .await;
            let _ = this.update(cx, |this, cx| match res {
                Ok(()) => {
                    this.update_status = UpdateStatus::Downloading {
                        label: "更新包校验通过，正在自动替换并重启...".into(),
                        percent: 100.0,
                    };
                    this.toast_ok("热更新已就绪，软件将在 1 秒后自动重启完成升级！", cx);
                }
                Err(e) => {
                    this.update_status = UpdateStatus::Error(e.to_string());
                    this.toast_err(format!("热更新失败: {}", e), cx);
                }
            });
        })
        .detach();
    }

    pub fn start_install_suite_app(&mut self, app: SuiteApp, cx: &mut Context<Self>) {
        if self.suite_installing.is_some() {
            self.toast_err("已有套件正在安装中，请稍候完成", cx);
            return;
        }
        self.suite_installing = Some(SuiteInstallProgress {
            app,
            label: format!("正在从 GitHub 获取并下载 {} 最新版...", app.display_name()),
            percent: 15.0,
        });
        cx.notify();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { install_suite_app(app, |_stage, _dl, _tot| {}) })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.suite_installing = None;
                this.refresh_suite(cx);
                match res {
                    Ok(msg) => this.toast_ok(msg, cx),
                    Err(e) => this.toast_err(format!("安装 {} 失败: {}", app.display_name(), e), cx),
                }
            });
        })
        .detach();
    }

    pub fn set_win_i_interception(&mut self, enable: bool, cx: &mut Context<Self>) {
        self.config.intercept_win_i = enable;
        self.save_config_async(cx);
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    if enable {
                        integration::start_hotkey_daemon()
                    } else {
                        integration::stop_hotkey_daemon()
                    }
                })
                .await;
            let st = integration::query_integration_state();
            let _ = this.update(cx, |this, cx| {
                this.integration = st;
                match res {
                    Ok(()) => this.toast_ok(
                        if enable {
                            "Win + I 接管已开启（rws-hotkey 守护运行中）"
                        } else {
                            "已关闭 Win + I 接管并恢复系统默认快捷键"
                        },
                        cx,
                    ),
                    Err(e) => this.toast_err(format!("{}", e), cx),
                }
            });
        })
        .detach();
    }

    pub fn toggle_night_light(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.night_light_on = enabled;
        let strength = self.night_light_strength;
        let _ = self
            .fast_tx
            .send(FastWorkerMsg::SetNightLight(enabled, strength));
        self.toast_ok(
            if enabled {
                format!("已开启原生夜间护眼模式（滤蓝光 {}%）", strength)
            } else {
                "已关闭夜间护眼模式并恢复标准色温".to_string()
            },
            cx,
        );
    }

    pub fn hydrate_page_if_needed(&mut self, page: NavPage, cx: &mut Context<Self>) {
        match page {
            NavPage::Apps if !self.apps_loaded => {
                self.apps_loaded = true;
                cx.spawn(async move |this, cx| {
                    let (installed, msix, svcs) = cx
                        .background_executor()
                        .spawn(async {
                            (
                                apps::query_installed_apps(),
                                native_pages::query_msix_apps(),
                                apps::query_services(),
                            )
                        })
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        this.installed_apps = installed;
                        this.msix_apps = msix;
                        this.services = svcs;
                        cx.notify();
                    });
                })
                .detach();
            }
            NavPage::BluetoothAndDevices if !self.devices_loaded => {
                self.devices_loaded = true;
                cx.spawn(async move |this, cx| {
                    let (dev, bt) = cx
                        .background_executor()
                        .spawn(async {
                            (
                                devices::query_devices_state(),
                                devices_ext::scan_bluetooth_devices(false),
                            )
                        })
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        this.devices = dev;
                        this.bt_devices = bt;
                        cx.notify();
                    });
                })
                .detach();
            }
            NavPage::NetworkAndInternet if !self.wifi_loaded => {
                self.wifi_loaded = true;
                cx.spawn(async move |this, cx| {
                    let (nets, vpns) = cx
                        .background_executor()
                        .spawn(async {
                            (
                                wifi::query_wifi_networks(),
                                network_ext::query_vpn_connections(),
                            )
                        })
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        this.wifi_networks = nets;
                        this.vpn_entries = vpns;
                        cx.notify();
                    });
                })
                .detach();
            }
            NavPage::Accounts if !self.users_loaded => {
                self.users_loaded = true;
                cx.spawn(async move |this, cx| {
                    let users = cx
                        .background_executor()
                        .spawn(async { accounts_time::query_local_users() })
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        this.local_users = users;
                        cx.notify();
                    });
                })
                .detach();
            }
            NavPage::Personalization if !self.fonts_loaded => {
                self.fonts_loaded = true;
                cx.spawn(async move |this, cx| {
                    let fonts = cx
                        .background_executor()
                        .spawn(async { native_pages::query_installed_fonts() })
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        this.installed_fonts = fonts;
                        cx.notify();
                    });
                })
                .detach();
            }
            NavPage::WindowsUpdate if !self.update_hist_loaded => {
                self.update_hist_loaded = true;
                cx.spawn(async move |this, cx| {
                    let hist = cx
                        .background_executor()
                        .spawn(async { native_pages::query_update_history() })
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        this.update_history = hist;
                        cx.notify();
                    });
                })
                .detach();
            }
            _ => {}
        }
    }

    pub fn navigate(&mut self, page: NavPage, cx: &mut Context<Self>) {
        self.active_page = page;
        self.hydrate_page_if_needed(page, cx);
        cx.notify();
    }

    pub fn refresh_suite(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let (ag, ak, sm, intg) = cx
                .background_executor()
                .spawn(async {
                    (
                        argus::inspect_argus_fast(),
                        arke::inspect_arke_fast(),
                        smooth::inspect_smooth(),
                        integration::query_integration_state(),
                    )
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.argus = ag;
                this.arke = ak;
                this.smooth = sm;
                this.integration = intg;
                cx.notify();
            });
            let (ag_b, ak_b) = cx
                .background_executor()
                .spawn(async {
                    (
                        rws_shell_suite::process::dir_size_bytes(&argus::argus_local_dir()),
                        rws_shell_suite::process::dir_size_bytes(&arke::arke_local_dir()),
                    )
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.argus.history_bytes = ag_b;
                this.arke.index_cache_bytes = ak_b;
                cx.notify();
            });
        })
        .detach();
    }

    pub fn refresh_audio_sessions(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let (audio, outs, ins, sessions) = cx
                .background_executor()
                .spawn(async {
                    let (outs, ins) = audio_ext::query_audio_endpoints();
                    (
                        system::query_audio_state(),
                        outs,
                        ins,
                        audio_ext::query_app_audio_sessions(),
                    )
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.audio = audio;
                this.audio_outputs = outs;
                this.audio_inputs = ins;
                this.audio_sessions = sessions;
                cx.notify();
            });
        })
        .detach();
    }

    pub fn refresh_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sys_info = system::query_system_info();
        self.personalization = personalization::query_personalization();
        self.advanced = advanced::query_advanced_state();
        self.system_extras = accessibility::query_system_extras();
        self.accessibility = accessibility::query_accessibility();
        self.color_filter = native_pages::query_color_filter_and_kbd();
        self.privacy = privacy_update::query_privacy_security();
        self.windows_update = privacy_update::query_windows_update();
        self.active_hours = native_pages::query_active_hours();
        self.time_lang = accounts_time::query_time_language();
        self.apps_loaded = false;
        self.devices_loaded = false;
        self.wifi_loaded = false;
        self.users_loaded = false;
        self.update_hist_loaded = false;
        self.hydrate_page_if_needed(self.active_page, cx);
        self.refresh_audio_sessions(cx);
        self.refresh_suite(cx);
        let _ = window;
        self.toast_ok("已在后台刷新全部系统与套件状态", cx);
    }

    pub fn open_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.palette_open = true;
        self.palette_selected = 0;
        self.palette_input.update(cx, |inp, cx| {
            inp.set_value("", window, cx);
            inp.focus(window, cx);
        });
        cx.notify();
    }

    pub fn toggle_ui_and_windows_dark(
        &mut self,
        dark: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Optimistic instant UI theme flip + off-thread Windows Registry write!
        self.personalization.apps_dark_mode = dark;
        self.personalization.system_dark_mode = dark;
        if self.config.theme == ThemePreference::System {
            self.apply_theme_only(window, cx);
        } else {
            cx.notify();
        }
        cx.background_executor()
            .spawn(async move {
                let _ = personalization::set_dark_mode(dark, dark);
            })
            .detach();
        self.toast_ok(
            if dark {
                "已切换 Windows 为深色模式"
            } else {
                "已切换 Windows 为浅色模式"
            },
            cx,
        );
    }

    pub fn execute_quick_action(
        &mut self,
        action: QuickActionKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.palette_open = false;
        match action {
            QuickActionKind::Navigate(page) => self.navigate(page, cx),
            QuickActionKind::ToggleDarkMode => {
                let target = !self.personalization.apps_dark_mode;
                self.toggle_ui_and_windows_dark(target, window, cx);
            }
            QuickActionKind::ToggleProxy => {
                let next = !self.network.proxy_enabled;
                let srv = self.proxy_input.read(cx).value().to_string();
                self.network.proxy_enabled = next;
                cx.background_executor()
                    .spawn(async move {
                        let _ = network::set_system_proxy(
                            next,
                            if srv.is_empty() { None } else { Some(&srv) },
                        );
                    })
                    .detach();
                self.toast_ok(if next { "已开启系统代理" } else { "已关闭系统代理" }, cx);
            }
            QuickActionKind::ToggleClassicContextMenu => {
                let next = !self.personalization.classic_context_menu;
                self.personalization.classic_context_menu = next;
                cx.background_executor()
                    .spawn(async move {
                        let _ = personalization::set_classic_context_menu(next);
                    })
                    .detach();
                self.toast_ok("已更新 Win11 经典右键菜单设置", cx);
            }
            QuickActionKind::ToggleMute => {
                let next = !self.audio.muted;
                self.audio.muted = next;
                cx.background_executor()
                    .spawn(async move {
                        let _ = system::set_master_mute(next);
                    })
                    .detach();
                self.toast_ok(if next { "系统已静音" } else { "已取消静音" }, cx);
            }
            QuickActionKind::ToggleGameMode => {
                let next = !self.advanced.game_mode;
                self.advanced.game_mode = next;
                cx.background_executor()
                    .spawn(async move {
                        let _ = advanced::set_game_mode(next);
                    })
                    .detach();
                self.toast_ok(if next { "已开启游戏模式" } else { "已关闭游戏模式" }, cx);
            }
            QuickActionKind::ToggleNightLight => {
                let next = !self.night_light_on;
                self.toggle_night_light(next, cx);
            }
            QuickActionKind::ToggleSmoothTaskbar => {
                let next = !self.smooth.config.replace_taskbar;
                self.smooth.config.replace_taskbar = next;
                cx.background_executor()
                    .spawn(async move {
                        let _ = smooth::set_smooth_bool("general", "replace_taskbar", next);
                    })
                    .detach();
                self.toast_ok("已更新 Smooth replace_taskbar", cx);
            }
            QuickActionKind::RestartSmooth => {
                cx.background_executor()
                    .spawn(async {
                        let _ = smooth::restart_smooth();
                    })
                    .detach();
                self.toast_ok("正在重启 Smooth 任务栏", cx);
            }
            QuickActionKind::LaunchArgus => {
                let _ = argus::launch_argus();
                self.toast_ok("正在启动 Argus 任务管理器", cx);
            }
            QuickActionKind::LaunchArke => {
                let _ = arke::launch_arke();
                self.toast_ok("正在启动 Arke 资源管理器", cx);
            }
            QuickActionKind::OpenOnboarding => {
                self.onboarding_step = 0;
                self.show_onboarding = true;
                cx.notify();
            }
            QuickActionKind::OpenWhatsNew => {
                self.show_whats_new = true;
                cx.notify();
            }
            QuickActionKind::CheckUpdates => {
                self.navigate(NavPage::AboutApp, cx);
                self.start_check_update(false, cx);
            }
        }
    }

    pub fn active_suite_count(&self) -> usize {
        [
            self.argus.process.running,
            self.arke.process.running,
            self.smooth.process.running,
        ]
        .into_iter()
        .filter(|&b| b)
        .count()
    }

    fn nav_icon(page: NavPage) -> IconName {
        match page {
            NavPage::Home => IconName::House,
            NavPage::System => IconName::Laptop,
            NavPage::BluetoothAndDevices => IconName::Bluetooth,
            NavPage::NetworkAndInternet => IconName::Wifi,
            NavPage::Personalization => IconName::Palette,
            NavPage::Apps => IconName::Grid2x2,
            NavPage::Accounts => IconName::User,
            NavPage::TimeAndLanguage => IconName::Clock,
            NavPage::Gaming => IconName::Gamepad2,
            NavPage::Accessibility => IconName::Accessibility,
            NavPage::PrivacyAndSecurity => IconName::Shield,
            NavPage::WindowsUpdate => IconName::RefreshCw,
            NavPage::ShellSuite => IconName::Blocks,
            NavPage::AboutApp => IconName::Sparkles,
        }
    }
}

impl Render for SettingsApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_dark = cx.theme().is_dark();
        let collapsed = self.config.sidebar_collapsed;
        let show_colors = self.config.show_category_colors;
        let suite_running = self.active_suite_count();
        let has_update = matches!(self.update_status, UpdateStatus::Available(_));

        let title_bar = TitleBar::new().child(
            h_flex()
                .w_full()
                .items_center()
                .justify_between()
                .pr_2()
                .child(
                    h_flex()
                        .items_center()
                        .gap_1p5()
                        .child(
                            Button::new("tb-sidebar-toggle")
                                .ghost()
                                .xsmall()
                                .icon(IconName::PanelLeft)
                                .on_click(cx.listener(|this, _, w, cx| {
                                    this.config.sidebar_collapsed = !this.config.sidebar_collapsed;
                                    this.apply_and_save_config(w, cx);
                                })),
                        )
                        .child(img(APP_LOGO_PATH).size(px(18.0)))
                        .child(
                            div()
                                .text_xs()
                                .font_semibold()
                                .text_color(cx.theme().foreground)
                                .child("设置"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(format!("· RustWinSettings v{}", APP_VERSION)),
                        ),
                )
                .child(
                    h_flex()
                        .id("titlebar-search-pill")
                        .w(px(360.0))
                        .h(px(24.0))
                        .px_2p5()
                        .rounded(cx.theme().radius)
                        .border_1()
                        .border_color(cx.theme().border)
                        .bg(cx.theme().group_box)
                        .items_center()
                        .justify_between()
                        .cursor_pointer()
                        .hover(|s| s.border_color(cx.theme().primary))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_palette(window, cx);
                        }))
                        .child(
                            h_flex()
                                .items_center()
                                .gap_1p5()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(Icon::new(IconName::Search).xsmall())
                                .child("查找设置（分辨率、音量合成器、大 R 角、更新）..."),
                        )
                        .child(
                            div()
                                .px_1p5()
                                .rounded_sm()
                                .bg(cx.theme().muted)
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child("Ctrl K"),
                        ),
                )
                .child(
                    h_flex()
                        .items_center()
                        .gap_1()
                        .when(has_update, |row| {
                            row.child(
                                Button::new("tb-update-pill")
                                    .primary()
                                    .xsmall()
                                    .icon(IconName::Download)
                                    .label("有新版本")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.navigate(NavPage::AboutApp, cx);
                                    })),
                            )
                        })
                        .child(
                            Button::new("tb-refresh")
                                .ghost()
                                .xsmall()
                                .icon(IconName::RefreshCw)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.refresh_all(window, cx);
                                })),
                        )
                        .child(
                            Button::new("tb-theme")
                                .ghost()
                                .xsmall()
                                .icon(if is_dark {
                                    IconName::Sun
                                } else {
                                    IconName::Moon
                                })
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.config.theme = if is_dark {
                                        ThemePreference::Light
                                    } else {
                                        ThemePreference::Dark
                                    };
                                    this.apply_and_save_config(window, cx);
                                })),
                        ),
                ),
        );

        let nav_item = |page: NavPage, cx: &mut Context<Self>| {
            let selected = self.active_page == page;
            let icon = Self::nav_icon(page);
            let ic_col = if show_colors {
                category_color(page)
            } else if selected {
                cx.theme().primary
            } else {
                cx.theme().muted_foreground
            };

            h_flex()
                .id(SharedString::from(format!("nav-{:?}", page)))
                .relative()
                .w_full()
                .px_2p5()
                .py_1p5()
                .rounded(cx.theme().radius)
                .items_center()
                .justify_between()
                .cursor_pointer()
                .when(selected, |d| {
                    d.bg(cx.theme().sidebar_accent)
                        .text_color(cx.theme().foreground)
                        .font_semibold()
                })
                .when(!selected, |d| {
                    d.text_color(cx.theme().sidebar_foreground)
                        .hover(|h| h.bg(cx.theme().sidebar_accent.opacity(0.65)))
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.navigate(page, cx);
                }))
                .when(selected, |d| {
                    d.child(
                        div()
                            .absolute()
                            .left(px(0.0))
                            .top(px(7.0))
                            .bottom(px(7.0))
                            .w(px(3.0))
                            .rounded_full()
                            .bg(cx.theme().primary),
                    )
                })
                .child(
                    h_flex()
                        .items_center()
                        .gap_2p5()
                        .child(
                            div()
                                .size(px(24.0))
                                .rounded(px((f32::from(cx.theme().radius) - 3.0).max(4.0)))
                                .bg(if show_colors {
                                    ic_col.opacity(if selected { 0.22 } else { 0.13 })
                                } else {
                                    gpui_kit::transparent_black()
                                })
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(Icon::new(icon).xsmall().text_color(ic_col)),
                        )
                        .when(!collapsed, |el| {
                            el.child(div().text_sm().truncate().child(page.title()))
                        }),
                )
                .when(!collapsed && page == NavPage::ShellSuite, |el| {
                    el.child(
                        div()
                            .px_1p5()
                            .py_0p5()
                            .rounded_full()
                            .bg(cx.theme().success.opacity(0.18))
                            .text_xs()
                            .text_color(cx.theme().success)
                            .child(format!("{}/3", suite_running)),
                    )
                })
                .when(!collapsed && page == NavPage::AboutApp && has_update, |el| {
                    el.child(div().size(px(7.0)).rounded_full().bg(cx.theme().primary))
                })
        };

        let sidebar_width = if collapsed { px(62.0) } else { px(244.0) };
        let user_initial = self
            .sys_info
            .user_name
            .chars()
            .next()
            .unwrap_or('U')
            .to_uppercase()
            .to_string();

        let sidebar = v_flex()
            .w(sidebar_width)
            .flex_shrink_0()
            .h_full()
            .bg(cx.theme().sidebar)
            .border_r_1()
            .border_color(cx.theme().sidebar_border)
            .p_2p5()
            .gap_2()
            .child(
                h_flex()
                    .id("sidebar-profile")
                    .px_2()
                    .py_2()
                    .rounded(cx.theme().radius)
                    .items_center()
                    .gap_2p5()
                    .cursor_pointer()
                    .hover(|s| s.bg(cx.theme().sidebar_accent.opacity(0.6)))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.navigate(NavPage::Accounts, cx);
                    }))
                    .child(
                        div()
                            .size(px(32.0))
                            .rounded_full()
                            .bg(cx.theme().primary.opacity(0.20))
                            .border_1()
                            .border_color(cx.theme().primary.opacity(0.45))
                            .flex()
                            .items_center()
                            .justify_center()
                            .flex_shrink_0()
                            .child(
                                div()
                                    .text_xs()
                                    .font_semibold()
                                    .text_color(cx.theme().primary)
                                    .child(user_initial),
                            ),
                    )
                    .when(!collapsed, |el| {
                        el.child(
                            v_flex()
                                .min_w_0()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_semibold()
                                        .text_color(cx.theme().foreground)
                                        .truncate()
                                        .child(self.sys_info.user_name.clone()),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(cx.theme().muted_foreground)
                                        .truncate()
                                        .child(self.sys_info.computer_name.clone()),
                                ),
                        )
                    }),
            )
            .child(
                v_flex()
                    .id("sidebar-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .gap_0p5()
                    .children(NavPage::windows_pages().iter().copied().map(|p| nav_item(p, cx)))
                    .child(
                        div()
                            .my_2()
                            .mx_2()
                            .h(px(1.0))
                            .bg(cx.theme().sidebar_border),
                    )
                    .children(
                        NavPage::suite_and_app_pages()
                            .iter()
                            .copied()
                            .map(|p| nav_item(p, cx)),
                    ),
            );

        let content: AnyElement = match self.active_page {
            NavPage::Home => pages::home::render(self, window, cx),
            NavPage::System => pages::system::render(self, window, cx),
            NavPage::BluetoothAndDevices => pages::devices::render(self, window, cx),
            NavPage::NetworkAndInternet => pages::network::render(self, window, cx),
            NavPage::Personalization => pages::personalization::render(self, window, cx),
            NavPage::Apps => pages::apps::render(self, window, cx),
            NavPage::Accounts => pages::accounts::render(self, window, cx),
            NavPage::TimeAndLanguage => pages::time_language::render(self, window, cx),
            NavPage::Gaming => pages::gaming::render(self, window, cx),
            NavPage::Accessibility => pages::accessibility::render(self, window, cx),
            NavPage::PrivacyAndSecurity => pages::privacy::render(self, window, cx),
            NavPage::WindowsUpdate => pages::update::render(self, window, cx),
            NavPage::ShellSuite => pages::suite::render(self, window, cx),
            NavPage::AboutApp => pages::about_app::render(self, window, cx),
        };

        let mut root = v_flex()
            .relative()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(|this, _: &TogglePalette, window, cx| {
                if this.palette_open {
                    this.palette_open = false;
                    cx.notify();
                } else {
                    this.open_palette(window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &ClosePalette, _, cx| {
                if this.palette_open {
                    this.palette_open = false;
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &PaletteUp, _, cx| {
                if this.palette_open && this.palette_selected > 0 {
                    this.palette_selected -= 1;
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &PaletteDown, _, cx| {
                if this.palette_open {
                    this.palette_selected += 1;
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &RefreshAll, window, cx| {
                this.refresh_all(window, cx);
            }))
            .child(title_bar)
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(sidebar)
                    .child(
                        div()
                            .id("main-scroll-canvas")
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_y_scrollbar()
                            .child(
                                v_flex()
                                    .w_full()
                                    .max_w(px(920.0))
                                    .mx_auto()
                                    .px_8()
                                    .py_6()
                                    .pb_16()
                                    .child(content),
                            ),
                    ),
            );

        if let Some((msg, is_err)) = self.status_message.clone() {
            let border_col = if is_err {
                cx.theme().danger
            } else {
                cx.theme().primary
            };
            root = root.child(
                h_flex()
                    .absolute()
                    .bottom_4()
                    .right_6()
                    .max_w(px(500.0))
                    .px_4()
                    .py_2p5()
                    .rounded(cx.theme().radius)
                    .border_1()
                    .border_color(border_col)
                    .bg(cx.theme().popover)
                    .shadow_lg()
                    .items_center()
                    .gap_2p5()
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().foreground)
                            .child(msg),
                    )
                    .child(
                        Button::new("toast-close")
                            .ghost()
                            .xsmall()
                            .icon(IconName::X)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.status_message = None;
                                cx.notify();
                            })),
                    ),
            );
        }

        if self.palette_open {
            root = root.child(render_command_palette(self, window, cx));
        }
        if self.show_onboarding {
            root = root.child(render_onboarding(self, window, cx));
        } else if self.show_whats_new {
            root = root.child(render_whats_new(self, window, cx));
        }

        root
    }
}
