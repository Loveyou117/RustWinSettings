use crate::assets::APP_LOGO_PATH;
use crate::datetime_picker::{
    ActiveDatePicker, ActiveTimePicker, render_date_picker_modal, render_time_picker_modal,
};
use crate::extra_modals::{
    render_change_pwd_modal, render_env_vars_modal, render_fp_enroll_modal, render_rename_pc_modal,
};
use crate::modals::{render_confirm_modal, render_create_user_modal, render_picker_modal};
use crate::net_app_modals::{
    render_default_app_modal, render_net_config_modal, render_wifi_connect_modal,
};
use crate::onboarding::render_onboarding;
use crate::pages;
use crate::palette::render_command_palette;
use crate::theme_engine::{apply_app_theme_diff, category_color};
use crate::ui::{floating_progress_card, ghost_icon_button, primary_action_button};
use crate::whats_new::render_whats_new;
use chrono::{Datelike, Local, NaiveDate, Timelike};
use gpui_kit::assets::IconName;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::component::slider::{SliderEvent, SliderState};
use gpui_kit::component::{ActiveTheme, Icon, Sizable as _, StyledExt, TitleBar, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::{
    APP_VERSION, AppConfig, AppLanguage, MAX_COMPUTER_NAME_LEN, MAX_HOTSPOT_SSID_LEN,
    MAX_PASSWORD_LEN, MAX_PATH_LEN, MAX_PROXY_LEN, MAX_SEARCH_LEN, MAX_USERNAME_LEN, MaterialStyle,
    NavPage, QuickActionKind, ResolvedLang, SettingsRoute, ThemePreference, clamp_input_len,
    route_ms_settings_full, search_catalog, set_active_lang, tr, tr_owned,
    validate_windows_password, validate_windows_username,
};
use rws_shell_suite::{
    ArgusStatus, ArkeStatus, SmoothStatus, SuiteApp, argus, arke, install_suite_app, smooth,
};
use rws_updater::{ReleaseInfo, check_self_update, download_and_apply_hot_update};
use rws_win_api::{
    A11yExtrasState, AccessibilityState, ActivationSummary, AdapterInfo, AdvancedState,
    AppAliasItem, AppAudioSession, AudioEndpointInfo, AudioState, ColorFilterState,
    CursorSchemeItem, DefaultAppCandidate, DevicesExtrasState, DevicesState, DisplayAdvancedState,
    DisplayInfo, DisplayModeOption, DohMode, DriveInfo, GamingExtrasState, GpuAppPref,
    InstalledApp, IntegrationState, KeyboardLayoutOption, LocalUserInfo, MicrosoftAccountInfo,
    MsixAppInfo, NetworkExtrasState, NetworkState, NotifAndShareState, OptionalFeatureItem,
    PersonalizationExtrasState, PersonalizationState, PowerExtrasState, PowerState, PowerTimeouts,
    PrivacySecurityState, ScannedBluetoothDevice, SecurityExtrasState, ServiceInfo,
    SignInOptionsState, SoundExtrasState, SoundSchemeItem, StartupItem, StorageCategoryItem,
    SystemExtrasState,
    SystemInfo, TimeLangExtrasState, TimeLanguageState, TimezoneOption, TouchpadSettings,
    UpdateExtrasState, UpdateHistoryItem, VpnEntry, WifiNetworkInfo, WindowsCapabilities,
    WindowsHelloDetailState, WindowsThemeItem, WindowsUpdateState, WuScanResult, accessibility,
    accounts_time, advanced,
    apps, audio_ext, devices, devices_ext, display_ext, integration, native_pages, net_dev_full,
    network, network_ext, pers_apps_full, personalization, power_ext, privacy_update,
    security_update_full, system, system_full, tray, user_media_full, wifi,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

static FORCE_QUIT_REQUESTED: AtomicBool = AtomicBool::new(false);

pub fn is_force_quit_requested() -> bool {
    FORCE_QUIT_REQUESTED.load(Ordering::SeqCst)
}

pub fn request_force_quit() {
    FORCE_QUIT_REQUESTED.store(true, Ordering::SeqCst);
    tray::stop_tray_icon();
}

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
    OptionalFeatures,
    Aliases,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppsSortMode {
    Name,
    SizeDesc,
    DateDesc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersonalizationTab {
    Background,
    Colors,
    Themes,
    LockScreen,
    Taskbar,
    Fonts,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppSettingsTab {
    Appearance,
    General,
    Integration,
    Maintenance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickerKind {
    DisplayResolution,
    DisplayRefreshRate,
    DisplayDpiScale,
    DisplayOrientation,
    DisplayTopology,
    PowerDisplayTimeout,
    PowerSleepTimeout,
    LidAction,
    PowerButtonAction,
    BatterySaverThreshold,
    DefaultSaveDrive,
    Timezone,
    AddKeyboardLayout,
    CountryRegion,
    RegionalFormat,
    AddWindowsLanguage,
    WallpaperFit,
    ScreensaverPreset,
    DeliveryOptBgLimit,
    DeliveryOptFgLimit,
    AppLanguage,
    ToastDuration,
    CursorScheme,
    SoundScheme,
    WakeupSignin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetConfigTab {
    Ip,
    Dns,
}

#[derive(Debug, Clone)]
pub struct NetConfigModalState {
    pub adapter_name: String,
    pub tab: NetConfigTab,
    pub ip_manual: bool,
    pub ipv4_enabled: bool,
    pub ipv6_enabled: bool,
    pub dns_manual: bool,
    pub dns_ipv4_enabled: bool,
    pub dns_ipv6_enabled: bool,
    pub doh4_primary: DohMode,
    pub doh4_secondary: DohMode,
    pub doh6_primary: DohMode,
    pub doh6_secondary: DohMode,
}

#[derive(Debug, Clone)]
pub struct DefaultAppModalState {
    pub label: String,
    pub target: String,
    pub current_friendly: String,
    pub candidates: Vec<DefaultAppCandidate>,
    pub has_user_choice_lock: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelloMethod {
    Face,
    Fingerprint,
    Pin,
    SecurityKey,
}

#[derive(Debug, Clone)]
pub struct FingerprintEnrollModalState {
    pub sensor_name: String,
    pub samples: u32,
    pub status_text: String,
    pub done: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct PickerItem {
    pub value: String,
    pub label: String,
    pub sublabel: String,
}

#[derive(Debug, Clone)]
pub struct ActivePicker {
    pub kind: PickerKind,
    pub title: String,
    pub current_value: String,
    pub items: Vec<PickerItem>,
    pub searchable: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatePickerTarget {
    PauseUpdateUntil,
    ManualSystemDate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimePickerTarget {
    ActiveHoursStart,
    ActiveHoursEnd,
    ManualSystemTime,
}

#[derive(Debug, Clone)]
pub enum ConfirmAction {
    DeleteLocalUser(String),
    MissingUninstaller {
        app_name: String,
        expected_path: String,
        reg_hive_hkcu: bool,
        reg_subkey: String,
    },
    PermanentDisableDefender,
    PermanentDisableWindowsUpdate,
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
    SetInputVolume(u32),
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
                FastWorkerMsg::SetInputVolume(v) => {
                    let _ = system_full::set_input_master_volume(v);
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
    pub win_caps: WindowsCapabilities,
    pub applied_dark: bool,
    pub applied_material: MaterialStyle,

    pub active_page: NavPage,
    pub prev_page: NavPage,
    pub nav_anim_epoch: u64,
    pub nav_anim_active: bool,
    pub system_tab: SystemTab,
    pub suite_tab: SuiteTab,
    pub apps_tab: AppsTab,
    pub personalization_tab: PersonalizationTab,
    pub app_settings_tab: AppSettingsTab,

    // Onboarding, What's New & Interactive Overlays
    pub show_onboarding: bool,
    pub onboarding_step: usize,
    pub pending_whats_new_after_onboarding: bool,
    pub show_whats_new: bool,
    pub active_picker: Option<ActivePicker>,
    pub active_date_picker: Option<ActiveDatePicker>,
    pub active_time_picker: Option<ActiveTimePicker>,
    pub show_create_user_modal: bool,
    pub create_user_is_admin: bool,
    pub confirm_action: Option<ConfirmAction>,
    pub show_rename_pc_modal: bool,
    pub show_env_modal: bool,
    pub env_var_scope_sys: bool,
    pub wifi_connect_ssid: Option<String>,
    pub net_config_modal: Option<NetConfigModalState>,
    pub default_app_modal: Option<DefaultAppModalState>,
    pub change_pwd_user: Option<String>,

    // Auto-updater, Suite installer & silent background progress banners
    pub update_status: UpdateStatus,
    pub suite_installing: Option<SuiteInstallProgress>,
    pub creating_user_progress: Option<(String, f64)>,
    pub storage_task_progress: Option<(String, f64)>,
    pub uninstall_progress: Option<(String, String, f64)>,
    pub optional_feature_busy: Option<String>,
    pub kb_uninstalling: Option<String>,
    pub bitlocker_busy: Option<String>,
    pub wu_scan_progress: Option<(String, f64)>,
    pub wu_scan_result: Option<WuScanResult>,

    // Command palette & inputs / sliders
    pub palette_open: bool,
    pub palette_selected: usize,
    pub palette_input: Entity<InputState>,
    pub picker_search_input: Entity<InputState>,
    pub proxy_input: Entity<InputState>,
    pub wallpaper_input: Entity<InputState>,
    pub lockscreen_input: Entity<InputState>,
    pub apps_filter_input: Entity<InputState>,
    pub fonts_filter_input: Entity<InputState>,
    pub wifi_pwd_input: Entity<InputState>,
    pub new_user_name_input: Entity<InputState>,
    pub new_user_pwd_input: Entity<InputState>,
    pub rename_pc_input: Entity<InputState>,
    pub env_name_input: Entity<InputState>,
    pub env_val_input: Entity<InputState>,
    pub hotspot_ssid_input: Entity<InputState>,
    pub hotspot_pwd_input: Entity<InputState>,
    pub static_ip_input: Entity<InputState>,
    pub static_mask_input: Entity<InputState>,
    pub static_gw_input: Entity<InputState>,
    pub net_dns4_primary_input: Entity<InputState>,
    pub net_dns4_secondary_input: Entity<InputState>,
    pub net_ipv6_input: Entity<InputState>,
    pub net_ipv6_prefix_input: Entity<InputState>,
    pub net_ipv6_gw_input: Entity<InputState>,
    pub net_dns6_primary_input: Entity<InputState>,
    pub net_dns6_secondary_input: Entity<InputState>,
    pub save_theme_name_input: Entity<InputState>,
    pub custom_dpi_input: Entity<InputState>,
    pub slideshow_folder_input: Entity<InputState>,
    pub change_pwd_input: Entity<InputState>,
    pub ntp_server_input: Entity<InputState>,
    pub capture_folder_input: Entity<InputState>,
    pub defender_excl_input: Entity<InputState>,
    pub custom_ext_input: Entity<InputState>,
    pub volume_slider: Entity<SliderState>,
    pub mic_volume_slider: Entity<SliderState>,
    pub mouse_speed_slider: Entity<SliderState>,
    pub radius_slider: Entity<SliderState>,
    pub night_light_slider: Entity<SliderState>,
    pub brightness_slider: Entity<SliderState>,
    pub focus_handle: FocusHandle,
    pub main_scroll: ScrollHandle,
    pub sidebar_scroll: ScrollHandle,
    pub onboarding_scroll: ScrollHandle,
    pub picker_scroll: ScrollHandle,
    pub whats_new_scroll: ScrollHandle,
    pub env_scroll: ScrollHandle,
    pub net_config_scroll: ScrollHandle,
    pub default_app_scroll: ScrollHandle,
    fast_tx: mpsc::Sender<FastWorkerMsg>,

    // Core Windows state (all heavy items hydrated asynchronously!)
    pub sys_info: SystemInfo,
    pub displays: Vec<DisplayInfo>,
    pub selected_display_idx: usize,
    pub display_draft_positions: Option<Vec<(String, i32, i32)>>,
    pub display_modes: Vec<DisplayModeOption>,
    pub display_adv: DisplayAdvancedState,
    pub display_topology: String,
    pub night_light_on: bool,
    pub night_light_strength: u32,
    pub brightness_percent: u32,
    pub audio: AudioState,
    pub sound_extras: SoundExtrasState,
    pub sound_schemes: Vec<SoundSchemeItem>,
    pub audio_outputs: Vec<AudioEndpointInfo>,
    pub audio_inputs: Vec<AudioEndpointInfo>,
    pub audio_sessions: Vec<AppAudioSession>,
    pub power: PowerState,
    pub power_timeouts: PowerTimeouts,
    pub power_extras: PowerExtrasState,
    pub activation: ActivationSummary,
    pub drives: Vec<DriveInfo>,
    pub temp_stats: (std::path::PathBuf, u64, usize),
    pub storage_breakdown: Vec<StorageCategoryItem>,
    pub storage_scanning: bool,
    pub default_save_drive: String,
    pub notif_share: NotifAndShareState,
    pub env_vars_user: Vec<(String, String)>,
    pub env_vars_sys: Vec<(String, String)>,
    pub personalization: PersonalizationState,
    pub pers_extras: PersonalizationExtrasState,
    pub windows_themes: Vec<WindowsThemeItem>,
    pub cursor_schemes: Vec<CursorSchemeItem>,
    pub active_cursor_scheme: String,
    pub lockscreen_image: String,
    pub installed_fonts: Vec<(String, String)>,
    pub network: NetworkState,
    pub network_extras: NetworkExtrasState,
    pub wifi_networks: Vec<WifiNetworkInfo>,
    pub vpn_entries: Vec<VpnEntry>,
    pub devices: DevicesState,
    pub devices_extras: DevicesExtrasState,
    pub bt_devices: Vec<ScannedBluetoothDevice>,
    pub bt_scanning: bool,
    pub touchpad: TouchpadSettings,
    pub advanced: AdvancedState,
    pub system_extras: SystemExtrasState,
    pub accessibility: AccessibilityState,
    pub a11y_extras: A11yExtrasState,
    pub color_filter: ColorFilterState,
    pub privacy: PrivacySecurityState,
    pub security_extras: SecurityExtrasState,
    pub security_extras_loaded: bool,
    pub bitlocker_recovery_key: Option<(String, String)>,
    pub windows_update: WindowsUpdateState,
    pub update_extras: UpdateExtrasState,
    pub kb_list_loaded: bool,
    pub update_history: Vec<UpdateHistoryItem>,
    pub active_hours: (u32, u32),
    pub local_users: Vec<LocalUserInfo>,
    pub microsoft_account: MicrosoftAccountInfo,
    pub signin_options: SignInOptionsState,
    pub hello_detail: WindowsHelloDetailState,
    pub hello_detail_loaded: bool,
    pub hello_expanded: Option<HelloMethod>,
    pub fp_enroll_modal: Option<FingerprintEnrollModalState>,
    pub dynamic_lock: bool,
    pub time_lang: TimeLanguageState,
    pub time_lang_extras: TimeLangExtrasState,
    pub auto_time_sync: bool,
    pub manual_date: NaiveDate,
    pub manual_time: (u32, u32),
    pub all_timezones: Vec<TimezoneOption>,
    pub all_keyboard_layouts: Vec<KeyboardLayoutOption>,
    pub active_keyboard_layouts: Vec<(String, String, String)>,
    pub online_speech: bool,
    pub gpu_app_prefs: Vec<GpuAppPref>,
    pub gamedvr_fps60: bool,
    pub gaming_extras: GamingExtrasState,
    pub xbox_net_result: Option<String>,
    pub integration: IntegrationState,

    pub startup_items: Vec<StartupItem>,
    pub installed_apps: Vec<InstalledApp>,
    pub apps_sort_mode: AppsSortMode,
    pub msix_apps: Vec<MsixAppInfo>,
    pub default_assocs: Vec<(&'static str, String)>,
    pub managed_default_assocs: Vec<(String, String)>,
    pub services: Vec<ServiceInfo>,
    pub optional_features: Vec<OptionalFeatureItem>,
    pub optional_features_loaded: bool,
    pub optional_features_loading: bool,
    pub opt_feat_filter: u8,
    pub app_aliases: Vec<AppAliasItem>,
    pub app_aliases_loaded: bool,

    pub apps_loaded: bool,
    pub apps_loading: bool,
    pub devices_loaded: bool,
    pub devices_loading: bool,
    pub wifi_loaded: bool,
    pub wifi_loading: bool,
    pub users_loaded: bool,
    pub users_loading: bool,
    pub fonts_loaded: bool,
    pub fonts_loading: bool,
    pub update_hist_loaded: bool,
    pub update_hist_loading: bool,
    pub core_hydrated: bool,

    // Rust Shell Suite
    pub argus: ArgusStatus,
    pub arke: ArkeStatus,
    pub smooth: SmoothStatus,

    pub status_message: Option<(String, bool)>,
    pub toast_epoch: u64,
    pub ipc_tx: mpsc::Sender<String>,
    _subscriptions: Vec<Subscription>,
}

impl SettingsApp {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        initial_route: SettingsRoute,
        force_onboarding: bool,
        force_whats_new: bool,
        start_in_background: bool,
        config: AppConfig,
        win_caps: WindowsCapabilities,
        applied_dark: bool,
        applied_material: MaterialStyle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let init_lang = ResolvedLang::from_pref(config.language);
        set_active_lang(init_lang);
        window.set_window_title(tr(
            init_lang,
            "设置 - RustWinSettings",
            "設定 - RustWinSettings",
            "Settings - RustWinSettings",
        ));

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
        let auto_time_sync = accounts_time::query_auto_time_sync();
        let now_local = Local::now();
        let manual_date = now_local.date_naive();
        let manual_time = (now_local.hour(), now_local.minute());
        let active_keyboard_layouts = accounts_time::query_active_keyboard_layouts();
        let microsoft_account = accounts_time::query_microsoft_account();
        let online_speech = native_pages::query_online_speech();
        let gpu_app_prefs = native_pages::query_gpu_app_prefs();
        let gamedvr_fps60 = native_pages::query_gamedvr_fps_60();
        let dynamic_lock = native_pages::query_dynamic_lock();
        let lockscreen_image = native_pages::read_lockscreen_image();
        let touchpad = devices_ext::query_touchpad_settings();
        let activation = power_ext::query_activation_summary();
        let integration_st = integration::query_integration_state_fast();
        let mouse = devices::query_mouse_settings();
        let default_assocs = native_pages::query_default_associations();
        let managed_default_assocs = pers_apps_full::query_managed_default_assocs();
        let smooth_st = smooth::default_smooth_status();
        let sound_extras = SoundExtrasState {
            input_volume_percent: 80,
            input_muted: false,
            sound_scheme: ".Default".to_string(),
            spatial_sonic_enabled: false,
            audio_enhancements_enabled: true,
        };
        let power_extras = system_full::query_power_extras();
        let default_save_drive = system_full::query_default_save_drive();
        let notif_share = system_full::query_notif_and_share();
        let pers_extras = pers_apps_full::query_personalization_extras();
        let signin_options = user_media_full::query_signin_options_fast();
        let time_lang_extras = user_media_full::query_time_lang_extras();
        let gaming_extras = user_media_full::query_gaming_extras();
        let (cur_scheme_init, is_custom_cur, cur_schemes_init) =
            pers_apps_full::query_cursor_schemes();
        let a11y_extras = A11yExtrasState {
            magnifier_running: false,
            narrator_running: false,
            cursor_style: 0,
            cursor_color_rgb: (255, 215, 0),
            audio_flash_mode: 0,
            live_captions_running: false,
            voice_access_running: false,
            active_cursor_scheme: cur_scheme_init.clone(),
            is_custom_cursor_scheme: is_custom_cur,
        };
        let security_extras = security_update_full::query_security_extras_fast();
        let update_extras = security_update_full::query_update_extras_fast();

        let palette_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(tr(
                init_lang,
                "搜索 Windows 10 / 11 设置、软件设置与桌面套件...",
                "搜尋 Windows 10 / 11 設定、軟體設定與桌面套件...",
                "Search Windows 10/11 settings, app settings, and shell suite...",
            ))
        });
        let picker_search_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(tr(
                init_lang,
                "输入关键词快速筛选...",
                "輸入關鍵字快速篩選...",
                "Type keywords to filter...",
            ))
        });
        let proxy_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(tr(
                init_lang,
                "例如 127.0.0.1:10090",
                "例如 127.0.0.1:10090",
                "e.g. 127.0.0.1:10090",
            ))
        });
        let wp_init = integration_st.current_wallpaper.clone();
        let wallpaper_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(tr(
                    init_lang,
                    "选择或粘贴桌面壁纸路径",
                    "選擇或貼上桌面桌布路徑",
                    "Choose or paste wallpaper image path",
                ))
                .default_value(wp_init)
        });
        let ls_init = lockscreen_image.clone();
        let lockscreen_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(tr(
                    init_lang,
                    "选择或粘贴锁屏壁纸路径",
                    "選擇或貼上鎖定畫面桌布路徑",
                    "Choose or paste lock screen image path",
                ))
                .default_value(ls_init)
        });
        let apps_filter_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(tr(
                init_lang,
                "搜索应用、启动项或服务...",
                "搜尋應用程式、啟動項目或服務...",
                "Search apps, startup items, or services...",
            ))
        });
        let fonts_filter_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(tr(
                init_lang,
                "搜索已安装字体名称...",
                "搜尋已安裝字型名稱...",
                "Search installed fonts...",
            ))
        });
        let wifi_pwd_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(tr(
                init_lang,
                "8–63 位 Wi-Fi 密码（可留空）",
                "8–63 位 Wi-Fi 密碼（可留空）",
                "8–63 char Wi-Fi password (opt.)",
            ))
        });
        let new_user_name_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(tr(
                init_lang,
                "最多 20 字符，不含 / \\ @ : 等符号",
                "最多 20 字元，不含 / \\ @ : 等符號",
                "Up to 20 chars, no / \\ @ : etc.",
            ))
        });
        let new_user_pwd_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(tr(
                init_lang,
                "最多 127 字符（可留空免密登录）",
                "最多 127 字元（可留空免密登入）",
                "Up to 127 chars (blank for no password)",
            ))
        });
        let rename_pc_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(tr(init_lang, "输入新计算机名（最多 15 字符）", "輸入新電腦名稱（最多 15 字元）", "New PC name (max 15 chars)"))
                .default_value(sys_info.computer_name.clone())
        });
        let env_name_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(tr(init_lang, "变量名（如 JAVA_HOME）", "變數名稱（如 JAVA_HOME）", "Variable name (e.g. JAVA_HOME)"))
        });
        let env_val_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(tr(init_lang, "变量值", "變數值", "Variable value"))
        });
        let hotspot_ssid_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(tr(init_lang, "移动热点名称 (SSID)", "行動熱點名稱 (SSID)", "Hotspot name (SSID)"))
        });
        let hotspot_pwd_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(tr(init_lang, "8–63 位热点密码", "8–63 位熱點密碼", "8–63 char hotspot password"))
        });
        let static_ip_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("192.168.1.100")
        });
        let static_mask_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("255.255.255.0")
                .default_value("255.255.255.0")
        });
        let static_gw_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("192.168.1.1")
        });
        let net_dns4_primary_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("223.5.5.5 / 1.1.1.1")
        });
        let net_dns4_secondary_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("223.6.6.6 / 1.0.0.1")
        });
        let net_ipv6_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("2001:db8::10")
        });
        let net_ipv6_prefix_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("64")
                .default_value("64")
        });
        let net_ipv6_gw_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("fe80::1")
        });
        let net_dns6_primary_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("2400:3200::1 / 2606:4700:4700::1111")
        });
        let net_dns6_secondary_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("2400:3200:baba::1 / 2606:4700:4700::1001")
        });
        let save_theme_name_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(tr(
                init_lang,
                "输入自定义主题名称",
                "輸入自訂佈景主題名稱",
                "Enter custom theme name",
            ))
        });
        let custom_dpi_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("100–500")
                .default_value("125")
        });
        let ss_init = pers_extras.slideshow_folder.clone();
        let slideshow_folder_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(tr(init_lang, "输入幻灯片图片文件夹路径", "輸入投影片圖片資料夾路徑", "Enter slideshow image folder path"))
                .default_value(ss_init)
        });
        let change_pwd_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(tr(init_lang, "输入新密码（留空则清除密码）", "輸入新密碼（留空則清除密碼）", "New password (blank to clear)"))
        });
        let ntp_init = time_lang_extras.ntp_server.clone();
        let ntp_server_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("time.windows.com")
                .default_value(ntp_init)
        });
        let cap_init = gaming_extras.capture_folder.clone();
        let capture_folder_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(tr(init_lang, "录屏保存文件夹路径", "錄影儲存資料夾路徑", "Captures folder path"))
                .default_value(cap_init)
        });
        let defender_excl_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(tr(init_lang, "输入要排除的目录、文件或进程名（如 C:\\Dev）", "輸入要排除的目錄、檔案或處理程序名", "Folder, file, or process name (e.g. C:\\Dev)"))
        });
        let custom_ext_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(tr(init_lang, "例如 .md / .json / .mkv", "例如 .md / .json / .mkv", "e.g. .md, .json, .mkv"))
        });

        let volume_slider = cx.new(|_| SliderState::new().min(0.0).max(100.0).step(1.0).default_value(50.0));
        let mic_init = sound_extras.input_volume_percent as f32;
        let mic_volume_slider = cx.new(|_| SliderState::new().min(0.0).max(100.0).step(1.0).default_value(mic_init));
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
            |this, inp, ev: &InputEvent, window, cx| match ev {
                InputEvent::Change => {
                    let cur = inp.read(cx).value().to_string();
                    if let Some(clamped) = clamp_input_len(&cur, MAX_SEARCH_LEN) {
                        inp.update(cx, |i, cx| i.set_value(clamped, window, cx));
                    }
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

        subs.push(cx.subscribe_in(&apps_filter_input, window, |_, inp, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::Change) {
                let cur = inp.read(cx).value().to_string();
                if let Some(clamped) = clamp_input_len(&cur, MAX_SEARCH_LEN) {
                    inp.update(cx, |i, cx| i.set_value(clamped, window, cx));
                }
                cx.notify();
            }
        }));
        subs.push(cx.subscribe_in(&picker_search_input, window, |_, inp, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::Change) {
                let cur = inp.read(cx).value().to_string();
                if let Some(clamped) = clamp_input_len(&cur, MAX_SEARCH_LEN) {
                    inp.update(cx, |i, cx| i.set_value(clamped, window, cx));
                }
                cx.notify();
            }
        }));
        subs.push(cx.subscribe_in(&fonts_filter_input, window, |_, inp, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::Change) {
                let cur = inp.read(cx).value().to_string();
                if let Some(clamped) = clamp_input_len(&cur, MAX_SEARCH_LEN) {
                    inp.update(cx, |i, cx| i.set_value(clamped, window, cx));
                }
                cx.notify();
            }
        }));
        subs.push(cx.subscribe_in(&new_user_name_input, window, |_, inp, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::Change) {
                let cur = inp.read(cx).value().to_string();
                if let Some(clamped) = clamp_input_len(&cur, MAX_USERNAME_LEN) {
                    inp.update(cx, |i, cx| i.set_value(clamped, window, cx));
                }
                cx.notify();
            }
        }));
        subs.push(cx.subscribe_in(&new_user_pwd_input, window, |_, inp, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::Change) {
                let cur = inp.read(cx).value().to_string();
                if let Some(clamped) = clamp_input_len(&cur, MAX_PASSWORD_LEN) {
                    inp.update(cx, |i, cx| i.set_value(clamped, window, cx));
                }
                cx.notify();
            }
        }));
        subs.push(cx.subscribe_in(&proxy_input, window, |_, inp, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::Change) {
                let cur = inp.read(cx).value().to_string();
                if let Some(clamped) = clamp_input_len(&cur, MAX_PROXY_LEN) {
                    inp.update(cx, |i, cx| i.set_value(clamped, window, cx));
                }
                cx.notify();
            }
        }));
        subs.push(cx.subscribe_in(&wifi_pwd_input, window, |_, inp, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::Change) {
                let cur = inp.read(cx).value().to_string();
                if let Some(clamped) = clamp_input_len(&cur, 64) {
                    inp.update(cx, |i, cx| i.set_value(clamped, window, cx));
                }
                cx.notify();
            }
        }));
        subs.push(cx.subscribe_in(&wallpaper_input, window, |_, inp, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::Change) {
                let cur = inp.read(cx).value().to_string();
                if let Some(clamped) = clamp_input_len(&cur, MAX_PATH_LEN) {
                    inp.update(cx, |i, cx| i.set_value(clamped, window, cx));
                }
                cx.notify();
            }
        }));
        subs.push(cx.subscribe_in(&lockscreen_input, window, |_, inp, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::Change) {
                let cur = inp.read(cx).value().to_string();
                if let Some(clamped) = clamp_input_len(&cur, MAX_PATH_LEN) {
                    inp.update(cx, |i, cx| i.set_value(clamped, window, cx));
                }
                cx.notify();
            }
        }));

        subs.push(cx.subscribe_in(&rename_pc_input, window, |_, inp, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::Change) {
                let cur = inp.read(cx).value().to_string();
                if let Some(clamped) = clamp_input_len(&cur, MAX_COMPUTER_NAME_LEN) {
                    inp.update(cx, |i, cx| i.set_value(clamped, window, cx));
                }
                cx.notify();
            }
        }));
        subs.push(cx.subscribe_in(&change_pwd_input, window, |_, inp, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::Change) {
                let cur = inp.read(cx).value().to_string();
                if let Some(clamped) = clamp_input_len(&cur, MAX_PASSWORD_LEN) {
                    inp.update(cx, |i, cx| i.set_value(clamped, window, cx));
                }
                cx.notify();
            }
        }));
        subs.push(cx.subscribe_in(&hotspot_ssid_input, window, |_, inp, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::Change) {
                let cur = inp.read(cx).value().to_string();
                if let Some(clamped) = clamp_input_len(&cur, MAX_HOTSPOT_SSID_LEN) {
                    inp.update(cx, |i, cx| i.set_value(clamped, window, cx));
                }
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
        subs.push(cx.subscribe(&mic_volume_slider, |this, _, ev: &SliderEvent, cx| {
            let val = match ev {
                SliderEvent::Change(v) | SliderEvent::Release(v) => v.end().round() as u32,
            };
            this.sound_extras.input_volume_percent = val;
            let _ = this.fast_tx.send(FastWorkerMsg::SetInputVolume(val));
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
                        Ok(()) => {
                            let l = this.lang();
                            this.toast_ok(
                                tr_owned(
                                    l,
                                    format!("屏幕亮度已调至 {}%", val),
                                    format!("螢幕亮度已調至 {}%", val),
                                    format!("Screen brightness set to {}%", val),
                                ),
                                cx,
                            );
                        }
                        Err(e) => this.toast_err(format!("{}", e), cx),
                    });
                })
                .detach();
                cx.notify();
            }
        }));

        // Fast independent task for Windows Hello hardware & security detection
        cx.spawn(async move |this, cx| {
            let hello_det = cx
                .background_executor()
                .spawn(async { user_media_full::query_windows_hello_detail() })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.signin_options.hello_pin_configured = hello_det.pin_configured;
                this.hello_detail = hello_det;
                this.hello_detail_loaded = true;
                cx.notify();
            });
        })
        .detach();

        // Background async hydration immediately after first paint
        cx.spawn_in(window, async move |this, cx| {
            let (displays, modes, disp_adv, disp_topo, audio, outs, ins, sessions, power, timeouts, drives, net, startups, argus_s, arke_s, smooth_s, intg_s) = cx
                .background_executor()
                .spawn(async {
                    let disps = system::query_displays();
                    let primary_dev = disps.first().map(|d| d.device_name.as_str()).unwrap_or("");
                    let modes = disps
                        .first()
                        .map(|d| display_ext::query_display_modes(&d.device_name))
                        .unwrap_or_default();
                    let disp_adv = system_full::query_display_advanced(primary_dev);
                    let disp_topo = system_full::query_multi_display_topology();
                    let (outs, ins) = audio_ext::query_audio_endpoints();
                    let sessions = audio_ext::query_app_audio_sessions();
                    (
                        disps,
                        modes,
                        disp_adv,
                        disp_topo,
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
                        smooth::inspect_smooth(),
                        integration::query_integration_state(),
                    )
                })
                .await;

            let _ = this.update_in(cx, |this, window, cx| {
                let vol = audio.volume_percent as f32;
                let proxy_srv = net.proxy_server.clone();
                let init_dpi_s = disp_adv.dpi_percent.to_string();
                this.displays = displays;
                this.display_modes = modes;
                this.display_adv = disp_adv;
                this.display_topology = disp_topo;
                this.custom_dpi_input.update(cx, |i, cx| i.set_value(init_dpi_s, window, cx));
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
                this.smooth = smooth_s;
                this.integration = intg_s;
                this.volume_slider.update(cx, |s, cx| s.set_value(vol, window, cx));
                if !proxy_srv.is_empty() {
                    this.proxy_input.update(cx, |i, cx| i.set_value(proxy_srv, window, cx));
                }
                cx.notify();
            });

            // Phase 2: silent background pre-warming of remaining pages + full timezone, keyboard, themes, sounds & cursors!
            let (temp_stats, argus_bytes, arke_bytes, users, fonts, all_tzs, all_kbds, dev_ex, net_ex, snd_ex, snd_schemes, a11y_ex, win_themes, cur_schemes) = cx
                .background_executor()
                .spawn(async {
                    (
                        system::temp_folder_stats(),
                        rws_shell_suite::process::dir_size_bytes(&argus::argus_local_dir()),
                        rws_shell_suite::process::dir_size_bytes(&arke::arke_local_dir()),
                        accounts_time::query_local_users(),
                        native_pages::query_installed_fonts(),
                        accounts_time::query_all_timezones(),
                        accounts_time::query_all_keyboard_layouts(),
                        net_dev_full::query_devices_extras(),
                        net_dev_full::query_network_extras(),
                        system_full::query_sound_extras(),
                        system_full::query_sound_schemes(),
                        user_media_full::query_a11y_extras(),
                        pers_apps_full::query_windows_themes(),
                        pers_apps_full::query_cursor_schemes(),
                    )
                })
                .await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.core_hydrated = true;
                this.temp_stats = temp_stats;
                this.argus.history_bytes = argus_bytes;
                this.arke.index_cache_bytes = arke_bytes;
                this.all_timezones = all_tzs;
                this.all_keyboard_layouts = all_kbds;
                this.devices_extras = dev_ex;
                let mic_v = snd_ex.input_volume_percent as f32;
                this.sound_extras = snd_ex;
                this.sound_schemes = snd_schemes;
                this.mic_volume_slider.update(cx, |s, cx| s.set_value(mic_v, window, cx));
                let (cur_scheme_name, cur_is_custom, cur_scheme_list) = cur_schemes;
                this.active_cursor_scheme = cur_scheme_name.clone();
                this.a11y_extras = a11y_ex;
                this.a11y_extras.active_cursor_scheme = cur_scheme_name;
                this.a11y_extras.is_custom_cursor_scheme = cur_is_custom;
                this.windows_themes = win_themes;
                this.cursor_schemes = cur_scheme_list;
                if !net_ex.hotspot_ssid.is_empty() {
                    let s = net_ex.hotspot_ssid.clone();
                    this.hotspot_ssid_input.update(cx, |i, cx| i.set_value(s, window, cx));
                }
                if !net_ex.hotspot_password.is_empty() {
                    let p = net_ex.hotspot_password.clone();
                    this.hotspot_pwd_input.update(cx, |i, cx| i.set_value(p, window, cx));
                }
                this.network_extras = net_ex;
                if !this.users_loaded {
                    this.local_users = users;
                    this.users_loaded = true;
                    this.users_loading = false;
                }
                if !this.fonts_loaded {
                    this.installed_fonts = fonts;
                    this.fonts_loaded = true;
                    this.fonts_loading = false;
                }
                cx.notify();
            });

            // Phase 3: pre-warm Apps, Devices, Network/Wi-Fi in background
            let (installed, msix, svcs, dev, bt, nets, vpns) = cx
                .background_executor()
                .spawn(async {
                    (
                        apps::query_installed_apps(),
                        native_pages::query_msix_apps(),
                        apps::query_services(),
                        devices::query_devices_state(),
                        devices_ext::scan_bluetooth_devices(false),
                        wifi::query_wifi_networks(),
                        network_ext::query_vpn_connections(),
                    )
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if !this.apps_loaded {
                    this.installed_apps = installed;
                    this.msix_apps = msix;
                    this.services = svcs;
                    this.apps_loaded = true;
                    this.apps_loading = false;
                }
                if !this.devices_loaded {
                    this.devices = dev;
                    this.bt_devices = bt;
                    this.devices_loaded = true;
                    this.devices_loading = false;
                }
                if !this.wifi_loaded {
                    this.wifi_networks = nets;
                    this.vpn_entries = vpns;
                    this.wifi_loaded = true;
                    this.wifi_loading = false;
                }
                cx.notify();
            });

            // Phase 4: pre-warm Windows Update History silently in background (hidden PowerShell UTF-8)
            let hist = cx
                .background_executor()
                .spawn(async { native_pages::query_update_history() })
                .await;
            let _ = this.update(cx, |this, cx| {
                if !this.update_hist_loaded {
                    this.update_history = hist;
                    this.update_hist_loaded = true;
                    this.update_hist_loading = false;
                }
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
        let initial_page = initial_route.page;
        let start_ob_step = if std::env::args().any(|a| a.eq_ignore_ascii_case("--onboarding-step2")) {
            1
        } else {
            0
        };

        let (ipc_tx, ipc_rx) = mpsc::channel::<String>();

        let mut app = Self {
            config,
            win_caps,
            applied_dark,
            applied_material,
            active_page: initial_page,
            prev_page: initial_page,
            nav_anim_epoch: 0,
            nav_anim_active: false,
            system_tab: SystemTab::Display,
            suite_tab: SuiteTab::Takeover,
            apps_tab: AppsTab::Startup,
            personalization_tab: PersonalizationTab::Background,
            app_settings_tab: AppSettingsTab::Appearance,
            show_onboarding,
            onboarding_step: start_ob_step,
            pending_whats_new_after_onboarding,
            show_whats_new,
            active_picker: None,
            active_date_picker: None,
            active_time_picker: None,
            show_create_user_modal: false,
            create_user_is_admin: false,
            confirm_action: None,
            show_rename_pc_modal: false,
            show_env_modal: false,
            env_var_scope_sys: false,
            wifi_connect_ssid: None,
            net_config_modal: None,
            default_app_modal: None,
            change_pwd_user: None,
            update_status: UpdateStatus::Idle,
            suite_installing: None,
            creating_user_progress: None,
            storage_task_progress: None,
            uninstall_progress: None,
            optional_feature_busy: None,
            kb_uninstalling: None,
            bitlocker_busy: None,
            wu_scan_progress: None,
            wu_scan_result: None,
            palette_open: false,
            palette_selected: 0,
            palette_input,
            picker_search_input,
            proxy_input,
            wallpaper_input,
            lockscreen_input,
            apps_filter_input,
            fonts_filter_input,
            wifi_pwd_input,
            new_user_name_input,
            new_user_pwd_input,
            rename_pc_input,
            env_name_input,
            env_val_input,
            hotspot_ssid_input,
            hotspot_pwd_input,
            static_ip_input,
            static_mask_input,
            static_gw_input,
            net_dns4_primary_input,
            net_dns4_secondary_input,
            net_ipv6_input,
            net_ipv6_prefix_input,
            net_ipv6_gw_input,
            net_dns6_primary_input,
            net_dns6_secondary_input,
            save_theme_name_input,
            custom_dpi_input,
            slideshow_folder_input,
            change_pwd_input,
            ntp_server_input,
            capture_folder_input,
            defender_excl_input,
            custom_ext_input,
            volume_slider,
            mic_volume_slider,
            mouse_speed_slider,
            radius_slider,
            night_light_slider,
            brightness_slider,
            focus_handle: cx.focus_handle(),
            main_scroll: ScrollHandle::new(),
            sidebar_scroll: ScrollHandle::new(),
            onboarding_scroll: ScrollHandle::new(),
            picker_scroll: ScrollHandle::new(),
            whats_new_scroll: ScrollHandle::new(),
            env_scroll: ScrollHandle::new(),
            net_config_scroll: ScrollHandle::new(),
            default_app_scroll: ScrollHandle::new(),
            fast_tx,
            sys_info,
            displays: Vec::new(),
            selected_display_idx: 0,
            display_draft_positions: None,
            display_modes: Vec::new(),
            display_adv: DisplayAdvancedState {
                dpi_percent: 100,
                is_custom_dpi: false,
                available_dpi: vec![100, 125, 150, 175, 200, 225, 250],
                orientation: 0,
                hdr_supported: false,
                hdr_enabled: false,
            },
            display_topology: "extend".to_string(),
            night_light_on: false,
            night_light_strength: 40,
            brightness_percent: 80,
            audio: AudioState {
                volume_percent: 50,
                muted: false,
                default_device: tr(
                    init_lang,
                    "正在加载音频设备...",
                    "正在載入音訊裝置...",
                    "Loading audio device...",
                )
                .into(),
                active_device_count: 0,
            },
            sound_extras,
            sound_schemes: Vec::new(),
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
            power_extras,
            activation,
            drives: Vec::new(),
            temp_stats: (std::env::temp_dir(), 0, 0),
            storage_breakdown: Vec::new(),
            storage_scanning: false,
            default_save_drive,
            notif_share,
            env_vars_user: Vec::new(),
            env_vars_sys: Vec::new(),
            personalization,
            pers_extras,
            windows_themes: Vec::new(),
            cursor_schemes: cur_schemes_init,
            active_cursor_scheme: cur_scheme_init,
            lockscreen_image,
            installed_fonts: Vec::new(),
            network: NetworkState {
                proxy_enabled: false,
                proxy_server: String::new(),
                adapters: Vec::new(),
            },
            network_extras: NetworkExtrasState {
                airplane_mode: false,
                hotspot_supported: false,
                hotspot_enabled: false,
                hotspot_ssid: String::new(),
                hotspot_password: String::new(),
                metered_enabled: false,
                total_rx_bytes: 0,
                total_tx_bytes: 0,
            },
            wifi_networks: Vec::new(),
            vpn_entries: Vec::new(),
            devices: DevicesState {
                bluetooth_devices: Vec::new(),
                mouse,
                printers: Vec::new(),
                autoplay_enabled: true,
            },
            devices_extras: DevicesExtrasState {
                bluetooth_radio_available: false,
                bluetooth_radio_on: false,
                usb_notify_errors: true,
                pen_right_handed: true,
                pen_show_visual_effects: true,
                pen_show_cursor: true,
                cameras_scanners: Vec::new(),
            },
            bt_devices: Vec::new(),
            bt_scanning: false,
            touchpad,
            advanced,
            system_extras,
            accessibility: a11y,
            a11y_extras,
            color_filter,
            privacy,
            security_extras,
            security_extras_loaded: false,
            bitlocker_recovery_key: None,
            windows_update,
            update_extras,
            kb_list_loaded: false,
            update_history: Vec::new(),
            active_hours,
            local_users: Vec::new(),
            microsoft_account,
            signin_options,
            hello_detail: WindowsHelloDetailState::default(),
            hello_detail_loaded: false,
            hello_expanded: None,
            fp_enroll_modal: None,
            dynamic_lock,
            time_lang,
            time_lang_extras,
            auto_time_sync,
            manual_date,
            manual_time,
            all_timezones: Vec::new(),
            all_keyboard_layouts: Vec::new(),
            active_keyboard_layouts,
            online_speech,
            gpu_app_prefs,
            gamedvr_fps60,
            gaming_extras,
            xbox_net_result: None,
            integration: integration_st,
            startup_items: Vec::new(),
            installed_apps: Vec::new(),
            apps_sort_mode: AppsSortMode::Name,
            msix_apps: Vec::new(),
            default_assocs,
            managed_default_assocs,
            services: Vec::new(),
            optional_features: Vec::new(),
            optional_features_loaded: false,
            optional_features_loading: false,
            opt_feat_filter: 0,
            app_aliases: Vec::new(),
            app_aliases_loaded: false,
            apps_loaded: false,
            apps_loading: false,
            devices_loaded: false,
            devices_loading: false,
            wifi_loaded: false,
            wifi_loading: false,
            users_loaded: false,
            users_loading: false,
            fonts_loaded: false,
            fonts_loading: false,
            update_hist_loaded: false,
            update_hist_loading: false,
            core_hydrated: false,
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
            toast_epoch: 0,
            ipc_tx: ipc_tx.clone(),
            _subscriptions: subs,
        };

        app.apply_route(initial_route, cx);

        let init_radius = app.config.corner_radius_px;
        let supports_corners = app.win_caps.supports_dwm_corners;
        if supports_corners {
            cx.spawn(async move |_, cx| {
                cx.background_executor().timer(Duration::from_millis(60)).await;
                rws_win_api::reg::apply_process_window_corners(init_radius, true);
            })
            .detach();
        }

        // Single-instance zero-latency Named Pipe listener + optional resident System Tray icon
        integration::start_single_instance_ipc(ipc_tx.clone());
        if app.config.keep_resident_in_background || start_in_background {
            tray::start_tray_icon(ipc_tx);
        }
        if start_in_background {
            cx.spawn(async move |_, cx| {
                cx.background_executor().timer(Duration::from_millis(450)).await;
                integration::hide_own_window_and_trim_memory();
            })
            .detach();
        }

        // Event-driven zero-latency IPC consumer: blocks on background thread (0ms poll delay, 0% idle CPU!)
        let shared_rx = Arc::new(Mutex::new(ipc_rx));
        cx.spawn(async move |this, cx| {
            loop {
                let rx_c = shared_rx.clone();
                let next = cx
                    .background_executor()
                    .spawn(async move {
                        let guard = rx_c.lock().ok()?;
                        guard.recv().ok()
                    })
                    .await;
                let Some(uri) = next else {
                    break;
                };
                if uri == "__PING__" || uri == "__HIDE__" {
                    continue;
                }
                if uri == "__QUIT__" {
                    let _ = this.update(cx, |this, cx| {
                        this.quit_application(cx);
                    });
                    break;
                }
                let _ = this.update(cx, |this, cx| {
                    if uri == "__SHOW__" {
                        integration::show_and_focus_own_window();
                        cx.notify();
                    } else if uri == "__APP_SETTINGS__" {
                        this.apply_route(
                            SettingsRoute {
                                page: NavPage::AppSettings,
                                sub_tab: None,
                            },
                            cx,
                        );
                        integration::show_and_focus_own_window();
                    } else {
                        let route = route_ms_settings_full(&uri);
                        this.apply_route(route, cx);
                        integration::show_and_focus_own_window();
                    }
                });
            }
        })
        .detach();

        // Live process sync for Accessibility tools (Magnifier, Narrator, Live Captions, Voice Access)
        // Polls (<1 ms CreateToolhelp32Snapshot) only while viewing the Accessibility page so manual closures auto-sync!
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_millis(1500)).await;
                let on_a11y = this
                    .read_with(cx, |this, _| this.active_page == NavPage::Accessibility)
                    .unwrap_or(false);
                if !on_a11y {
                    continue;
                }
                let (mag, nar, cap, voice) = cx
                    .background_executor()
                    .spawn(async { user_media_full::query_a11y_running_flags() })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    if this.a11y_extras.magnifier_running != mag
                        || this.a11y_extras.narrator_running != nar
                        || this.a11y_extras.live_captions_running != cap
                        || this.a11y_extras.voice_access_running != voice
                    {
                        this.a11y_extras.magnifier_running = mag;
                        this.a11y_extras.narrator_running = nar;
                        this.a11y_extras.live_captions_running = cap;
                        this.a11y_extras.voice_access_running = voice;
                        cx.notify();
                    }
                });
            }
        })
        .detach();

        app.hydrate_page_if_needed(initial_page, cx);
        if auto_check {
            app.start_check_update(true, cx);
        }
        app
    }

    pub fn lang(&self) -> ResolvedLang {
        ResolvedLang::from_pref(self.config.language)
    }

    pub fn quit_application(&mut self, cx: &mut Context<Self>) {
        request_force_quit();
        cx.quit();
    }

    pub fn apply_route(&mut self, route: SettingsRoute, cx: &mut Context<Self>) {
        if let Some(sub) = route.sub_tab {
            match route.page {
                NavPage::System => {
                    self.system_tab = match sub {
                        "sound" => SystemTab::Sound,
                        "power" => SystemTab::Power,
                        "storage" => SystemTab::Storage,
                        "extras" => SystemTab::Extras,
                        "about" => SystemTab::About,
                        _ => SystemTab::Display,
                    };
                }
                NavPage::Personalization => {
                    self.personalization_tab = match sub {
                        "colors" => PersonalizationTab::Colors,
                        "themes" => PersonalizationTab::Themes,
                        "lockscreen" => PersonalizationTab::LockScreen,
                        "taskbar" => PersonalizationTab::Taskbar,
                        "fonts" => PersonalizationTab::Fonts,
                        _ => PersonalizationTab::Background,
                    };
                }
                NavPage::Apps => {
                    self.apps_tab = match sub {
                        "installed" => AppsTab::Installed,
                        "store" => AppsTab::StoreApps,
                        "services" => AppsTab::Services,
                        "defaults" => AppsTab::Defaults,
                        _ => AppsTab::Startup,
                    };
                }
                NavPage::AppSettings => {
                    self.app_settings_tab = match sub {
                        "general" => AppSettingsTab::General,
                        "integration" => AppSettingsTab::Integration,
                        "maintenance" => AppSettingsTab::Maintenance,
                        _ => AppSettingsTab::Appearance,
                    };
                }
                _ => {}
            }
        }
        self.navigate(route.page, cx);
    }

    fn show_toast(&mut self, msg: String, is_err: bool, cx: &mut Context<Self>) {
        self.toast_epoch = self.toast_epoch.wrapping_add(1);
        let epoch = self.toast_epoch;
        self.status_message = Some((msg, is_err));
        let secs = self.config.toast_duration_secs;
        if secs > 0 {
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_secs(secs as u64))
                    .await;
                let _ = this.update(cx, |this, cx| {
                    if this.toast_epoch == epoch {
                        this.status_message = None;
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }

    pub fn toast_ok(&mut self, msg: impl Into<String>, cx: &mut Context<Self>) {
        self.show_toast(msg.into(), false, cx);
    }

    pub fn toast_err(&mut self, msg: impl Into<String>, cx: &mut Context<Self>) {
        self.show_toast(msg.into(), true, cx);
    }

    pub fn open_picker(
        &mut self,
        kind: PickerKind,
        title: impl Into<String>,
        current_value: impl Into<String>,
        items: Vec<PickerItem>,
        searchable: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.picker_search_input
            .update(cx, |i, cx| i.set_value("", window, cx));
        let should_focus = searchable || items.len() > 8;
        self.active_picker = Some(ActivePicker {
            kind,
            title: title.into(),
            current_value: current_value.into(),
            items,
            searchable,
        });
        if should_focus {
            self.picker_search_input.update(cx, |i, cx| i.focus(window, cx));
        }
        cx.notify();
    }

    pub fn open_language_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let l = self.lang();
        let cur = match self.config.language {
            AppLanguage::System => "system",
            AppLanguage::ZhCn => "zh-cn",
            AppLanguage::ZhTw => "zh-tw",
            AppLanguage::EnUs => "en-us",
        };
        let sys_code = ResolvedLang::detect_system().code();
        let items = vec![
            PickerItem {
                value: "system".into(),
                label: tr(l, "跟随系统语言 (Auto)", "跟隨系統語言 (Auto)", "Follow System (Auto)").into(),
                sublabel: tr_owned(
                    l,
                    format!("当前系统检测：{}", sys_code),
                    format!("目前系統偵測：{}", sys_code),
                    format!("Detected system locale: {}", sys_code),
                ),
            },
            PickerItem {
                value: "zh-cn".into(),
                label: "简体中文 (zh-CN)".into(),
                sublabel: "Simplified Chinese".into(),
            },
            PickerItem {
                value: "zh-tw".into(),
                label: "繁體中文 (zh-TW)".into(),
                sublabel: "Traditional Chinese".into(),
            },
            PickerItem {
                value: "en-us".into(),
                label: "English (en-US)".into(),
                sublabel: "English (United States)".into(),
            },
        ];
        self.open_picker(
            PickerKind::AppLanguage,
            tr(l, "选择界面显示语言", "選擇介面顯示語言", "Select interface language"),
            cur,
            items,
            false,
            window,
            cx,
        );
    }

    pub fn open_toast_duration_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let l = self.lang();
        let cur = self.config.toast_duration_secs.to_string();
        let items = vec![
            PickerItem {
                value: "3".into(),
                label: tr(l, "3 秒", "3 秒", "3 seconds").into(),
                sublabel: tr(l, "快速提示后自动消失", "快速提示後自動消失", "Dismisses quickly").into(),
            },
            PickerItem {
                value: "6".into(),
                label: tr(l, "6 秒（默认）", "6 秒（預設）", "6 seconds (Default)").into(),
                sublabel: tr(l, "推荐停留时长", "建議停留時長", "Recommended duration").into(),
            },
            PickerItem {
                value: "10".into(),
                label: tr(l, "10 秒", "10 秒", "10 seconds").into(),
                sublabel: tr(l, "较长阅读时间", "較長閱讀時間", "Longer reading time").into(),
            },
            PickerItem {
                value: "15".into(),
                label: tr(l, "15 秒", "15 秒", "15 seconds").into(),
                sublabel: tr(l, "适合排查详细状态", "適合排查詳細狀態", "Good for detailed messages").into(),
            },
            PickerItem {
                value: "30".into(),
                label: tr(l, "30 秒", "30 秒", "30 seconds").into(),
                sublabel: tr(l, "超长停留", "超長停留", "Extended visibility").into(),
            },
            PickerItem {
                value: "0".into(),
                label: tr(l, "永久显示", "永久顯示", "Always visible").into(),
                sublabel: tr(l, "不自动消失，直到手动点击关闭", "不自動消失，直到手動點擊關閉", "Stay visible until manually closed").into(),
            },
        ];
        self.open_picker(
            PickerKind::ToastDuration,
            tr(l, "选择提示框停留时间", "選擇提示框停留時間", "Notification toast duration"),
            cur,
            items,
            false,
            window,
            cx,
        );
    }

    pub fn selected_display(&self) -> Option<&DisplayInfo> {
        self.displays
            .get(self.selected_display_idx)
            .or_else(|| self.displays.first())
    }

    pub fn select_display(&mut self, idx: usize, cx: &mut Context<Self>) {
        if idx >= self.displays.len() {
            return;
        }
        self.selected_display_idx = idx;
        let dev = self.displays[idx].device_name.clone();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let (modes, adv) = cx
                .background_executor()
                .spawn(async move {
                    (
                        display_ext::query_display_modes(&dev),
                        system_full::query_display_advanced(&dev),
                    )
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.display_modes = modes;
                this.display_adv = adv;
                cx.notify();
            });
        })
        .detach();
    }

    pub fn nudge_selected_display(&mut self, dx: i32, dy: i32, cx: &mut Context<Self>) {
        let Some(sel_dev) = self.selected_display().map(|d| d.device_name.clone()) else {
            return;
        };
        let draft = self.display_draft_positions.get_or_insert_with(|| {
            self.displays
                .iter()
                .map(|d| (d.device_name.clone(), d.pos_x, d.pos_y))
                .collect()
        });
        if let Some((_, x, y)) = draft.iter_mut().find(|(n, _, _)| n == &sel_dev) {
            *x += dx;
            *y += dy;
        }
        cx.notify();
    }

    pub fn apply_display_draft_layout(&mut self, cx: &mut Context<Self>) {
        let Some(positions) = self.display_draft_positions.take() else {
            return;
        };
        cx.notify();
        cx.spawn(async move |this, cx| {
            let (res, disps) = cx
                .background_executor()
                .spawn(async move {
                    let r = system_full::apply_display_layout(&positions);
                    (r, system::query_displays())
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                let l = this.lang();
                this.displays = disps;
                match res {
                    Ok(()) => this.toast_ok(
                        tr(l, "多显示器排列布局已应用", "多顯示器排列配置已套用", "Multi-display arrangement applied"),
                        cx,
                    ),
                    Err(e) => this.toast_err(format!("{}", e), cx),
                }
            });
        })
        .detach();
    }

    pub fn open_net_config_modal(
        &mut self,
        adapter: &AdapterInfo,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ip_manual = !adapter.dhcp_v4_enabled;
        let dns_manual = !adapter.dns_v4_dhcp || !adapter.dns_v6_dhcp;
        let init_ip4 = if ip_manual && !adapter.is_apipa_v4 {
            adapter.ipv4.clone()
        } else {
            String::new()
        };
        let init_mask = if ip_manual && !adapter.subnet_mask_v4.is_empty() {
            adapter.subnet_mask_v4.clone()
        } else {
            "255.255.255.0".to_string()
        };
        let init_gw4 = if ip_manual {
            adapter.gateway_v4.clone()
        } else {
            String::new()
        };
        let init_dns4_p = if !adapter.dns_v4_dhcp {
            adapter.dns_v4_primary.clone()
        } else {
            String::new()
        };
        let init_dns4_s = if !adapter.dns_v4_dhcp {
            adapter.dns_v4_secondary.clone()
        } else {
            String::new()
        };
        let init_ip6 = if !adapter.dhcp_v6_enabled {
            adapter.ipv6.clone()
        } else {
            String::new()
        };
        let init_pre6 = if adapter.prefix_len_v6 > 0 {
            adapter.prefix_len_v6.to_string()
        } else {
            "64".to_string()
        };
        let init_gw6 = adapter.gateway_v6.clone();
        let init_dns6_p = if !adapter.dns_v6_dhcp {
            adapter.dns_v6_primary.clone()
        } else {
            String::new()
        };
        let init_dns6_s = if !adapter.dns_v6_dhcp {
            adapter.dns_v6_secondary.clone()
        } else {
            String::new()
        };

        self.static_ip_input.update(cx, |i, cx| i.set_value(init_ip4, window, cx));
        self.static_mask_input.update(cx, |i, cx| i.set_value(init_mask, window, cx));
        self.static_gw_input.update(cx, |i, cx| i.set_value(init_gw4, window, cx));
        self.net_dns4_primary_input.update(cx, |i, cx| i.set_value(init_dns4_p, window, cx));
        self.net_dns4_secondary_input.update(cx, |i, cx| i.set_value(init_dns4_s, window, cx));
        self.net_ipv6_input.update(cx, |i, cx| i.set_value(init_ip6, window, cx));
        self.net_ipv6_prefix_input.update(cx, |i, cx| i.set_value(init_pre6, window, cx));
        self.net_ipv6_gw_input.update(cx, |i, cx| i.set_value(init_gw6, window, cx));
        self.net_dns6_primary_input.update(cx, |i, cx| i.set_value(init_dns6_p, window, cx));
        self.net_dns6_secondary_input.update(cx, |i, cx| i.set_value(init_dns6_s, window, cx));

        self.net_config_modal = Some(NetConfigModalState {
            adapter_name: adapter.name.clone(),
            tab: NetConfigTab::Ip,
            ip_manual,
            ipv4_enabled: true,
            ipv6_enabled: !adapter.dhcp_v6_enabled,
            dns_manual,
            dns_ipv4_enabled: true,
            dns_ipv6_enabled: !adapter.dns_v6_dhcp,
            doh4_primary: DohMode::Off,
            doh4_secondary: DohMode::Off,
            doh6_primary: DohMode::Off,
            doh6_secondary: DohMode::Off,
        });
        cx.notify();
    }

    pub fn open_default_app_modal(
        &mut self,
        label: String,
        target: impl Into<String>,
        current_friendly: String,
        cx: &mut Context<Self>,
    ) {
        let t = target.into();
        let locked = pers_apps_full::has_user_choice_lock(&t);
        self.default_app_modal = Some(DefaultAppModalState {
            label,
            target: t.clone(),
            current_friendly,
            candidates: Vec::new(),
            has_user_choice_lock: locked,
        });
        cx.notify();
        cx.spawn(async move |this, cx| {
            let cands = cx
                .background_executor()
                .spawn(async move { pers_apps_full::query_candidate_apps_for_assoc(&t) })
                .await;
            let _ = this.update(cx, |this, cx| {
                if let Some(m) = this.default_app_modal.as_mut() {
                    m.candidates = cands;
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn refresh_hello_detail(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let detail = cx
                .background_executor()
                .spawn(async { user_media_full::query_windows_hello_detail() })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.signin_options.hello_pin_configured = detail.pin_configured;
                this.hello_detail = detail;
                this.hello_detail_loaded = true;
                cx.notify();
            });
        })
        .detach();
    }

    pub fn start_fingerprint_enrollment(
        &mut self,
        unit_id: u32,
        sensor_name: String,
        cx: &mut Context<Self>,
    ) {
        let l = self.lang();
        self.fp_enroll_modal = Some(FingerprintEnrollModalState {
            sensor_name,
            samples: 0,
            status_text: tr(
                l,
                "正在初始化指纹识别器，请准备将手指轻触传感器...",
                "正在初始化指紋辨識器，請準備將手指輕觸感應器...",
                "Initializing fingerprint sensor; get ready to touch it...",
            )
            .to_string(),
            done: false,
            error: None,
        });
        cx.notify();

        let (tx, rx) = mpsc::channel::<(Option<u32>, Option<String>, Option<Result<(), String>>)>();
        std::thread::spawn(move || {
            let tx_prog = tx.clone();
            let res = user_media_full::enroll_winbio_fingerprint(unit_id, move |step, msg| {
                let _ = tx_prog.send((Some(step), Some(msg), None));
            });
            let _ = tx.send((None, None, Some(res.map_err(|e| format!("{}", e)))));
        });

        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_millis(120)).await;
            let mut finished = false;
            while let Ok((step, msg, done_res)) = rx.try_recv() {
                let _ = this.update(cx, |this, cx| {
                    let l = this.lang();
                    let mut should_refresh = false;
                    if let Some(m) = this.fp_enroll_modal.as_mut() {
                        if let Some(s) = step {
                            m.samples = s;
                        }
                        if let Some(txt) = msg {
                            m.status_text = txt;
                        }
                        if let Some(r) = done_res {
                            finished = true;
                            m.done = true;
                            match r {
                                Ok(()) => {
                                    m.status_text = tr(
                                        l,
                                        "指纹录入成功！已安全保存到 Windows 生物识别数据库。",
                                        "指紋登錄成功！已安全儲存至 Windows 生物辨識資料庫。",
                                        "Fingerprint enrolled and saved to Windows Biometric database!",
                                    )
                                    .to_string();
                                    should_refresh = true;
                                }
                                Err(err) => {
                                    m.error = Some(err);
                                }
                            }
                        }
                        if should_refresh {
                            this.refresh_hello_detail(cx);
                        }
                        cx.notify();
                    } else {
                        finished = true;
                    }
                });
            }
            if finished {
                break;
            }
        })
        .detach();
    }

    pub fn open_cursor_scheme_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let l = self.lang();
        if self.cursor_schemes.is_empty() {
            let (active, is_cust, list) = pers_apps_full::query_cursor_schemes();
            self.active_cursor_scheme = active.clone();
            self.a11y_extras.active_cursor_scheme = active;
            self.a11y_extras.is_custom_cursor_scheme = is_cust;
            self.cursor_schemes = list;
        }
        let items: Vec<PickerItem> = self
            .cursor_schemes
            .iter()
            .map(|c| PickerItem {
                value: c.name.clone(),
                label: c.name.clone(),
                sublabel: if c.is_user {
                    tr(l, "用户自定义光标方案", "使用者自訂游標方案", "Custom cursor scheme").into()
                } else {
                    tr(l, "Windows 系统内置光标", "Windows 系統內建游標", "Built-in Windows scheme").into()
                },
            })
            .collect();
        let cur = self.active_cursor_scheme.clone();
        self.open_picker(
            PickerKind::CursorScheme,
            tr(l, "选择鼠标光标方案", "選擇滑鼠游標方案", "Select mouse cursor scheme"),
            cur,
            items,
            true,
            window,
            cx,
        );
    }

    pub fn open_sound_scheme_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let l = self.lang();
        if self.sound_schemes.is_empty() {
            self.sound_schemes = system_full::query_sound_schemes();
        }
        let items: Vec<PickerItem> = self
            .sound_schemes
            .iter()
            .map(|s| PickerItem {
                value: s.key.clone(),
                label: s.display_name.clone(),
                sublabel: s.key.clone(),
            })
            .collect();
        let cur = self.sound_extras.sound_scheme.clone();
        self.open_picker(
            PickerKind::SoundScheme,
            tr(l, "选择系统声音方案", "選擇系統音效配置", "Select Windows sound scheme"),
            cur,
            items,
            false,
            window,
            cx,
        );
    }

    pub fn open_wakeup_signin_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let l = self.lang();
        let items = vec![
            PickerItem {
                value: "1".into(),
                label: tr(l, "当电脑从睡眠中唤醒时", "當電腦從睡眠中喚醒時", "When PC wakes up from sleep").into(),
                sublabel: tr(l, "推荐：唤醒后要求密码或 Windows Hello 验证", "建議：喚醒後要求密碼或 Windows Hello 驗證", "Recommended: require sign-in after sleep").into(),
            },
            PickerItem {
                value: "0".into(),
                label: tr(l, "从不", "永不", "Never").into(),
                sublabel: tr(l, "睡眠唤醒后直接进入桌面", "睡眠喚醒後直接進入桌面", "Go straight to desktop on wake").into(),
            },
        ];
        let cur = if self.signin_options.wakeup_require_signin { "1" } else { "0" };
        self.open_picker(
            PickerKind::WakeupSignin,
            tr(l, "从睡眠唤醒时的重新登录策略", "從睡眠喚醒時的重新登入原則", "Require sign-in after waking from sleep"),
            cur,
            items,
            false,
            window,
            cx,
        );
    }

    pub fn start_windows_update_scan(&mut self, cx: &mut Context<Self>) {
        if self.wu_scan_progress.is_some() {
            return;
        }
        let l = self.lang();
        if self.windows_update.permanently_disabled {
            self.toast_err(
                tr(
                    l,
                    "Windows 更新当前处于永久禁用状态，请先点击下方「一键恢复更新」",
                    "Windows Update 目前處於永久停用狀態，請先點擊下方「一鍵還原更新」",
                    "Windows Update is permanently disabled; click Restore Updates first",
                ),
                cx,
            );
            return;
        }
        self.wu_scan_progress = Some((
            tr(
                l,
                "正在连接 Windows 更新服务 (WUA) 检查可用更新...",
                "正在連線 Windows Update 服務 (WUA) 檢查可用更新...",
                "Connecting to Windows Update Agent (WUA) to scan for updates...",
            )
            .into(),
            20.0,
        ));
        cx.notify();

        cx.spawn(async move |this, cx| {
            let _ = this.update(cx, |this, cx| {
                let l = this.lang();
                this.wu_scan_progress = Some((
                    tr(
                        l,
                        "正在查询待下载与待安装的系统及驱动更新，请稍候...",
                        "正在查詢待下載與待安裝的系統及驅動程式更新，請稍候...",
                        "Scanning pending system and driver updates, please wait...",
                    )
                    .into(),
                    52.0,
                ));
                cx.notify();
            });

            let scan_res = cx
                .background_executor()
                .spawn(async { native_pages::scan_pending_windows_updates() })
                .await;

            let _ = this.update(cx, |this, cx| {
                let l = this.lang();
                this.wu_scan_progress = Some((
                    tr(
                        l,
                        "正在同步刷新近期更新历史与已安装补丁列表...",
                        "正在同步重新整理近期更新記錄與已安裝修補清單...",
                        "Refreshing update history and installed KB list...",
                    )
                    .into(),
                    86.0,
                ));
                cx.notify();
            });

            let (hist, kbs) = cx
                .background_executor()
                .spawn(async {
                    (
                        native_pages::query_update_history(),
                        security_update_full::query_installed_kbs(),
                    )
                })
                .await;

            let _ = this.update(cx, |this, cx| {
                let l = this.lang();
                this.wu_scan_progress = None;
                this.update_history = hist;
                this.update_hist_loaded = true;
                this.update_hist_loading = false;
                this.update_extras.installed_kbs = kbs;
                this.kb_list_loaded = true;
                if let Some(err) = scan_res.error.clone() {
                    this.wu_scan_result = Some(scan_res);
                    this.toast_err(err, cx);
                } else {
                    let cnt = scan_res.updates.len();
                    this.wu_scan_result = Some(scan_res);
                    if cnt == 0 {
                        this.toast_ok(
                            tr(l, "检查完成：当前已是最新版本", "檢查完成：目前已是最新版本", "Scan complete: You're up to date"),
                            cx,
                        );
                    } else {
                        this.toast_ok(
                            tr_owned(
                                l,
                                format!("检查完成：发现 {} 个可用更新", cnt),
                                format!("檢查完成：發現 {} 個可用更新", cnt),
                                format!("Scan complete: {} update(s) available", cnt),
                            ),
                            cx,
                        );
                    }
                }
            });
        })
        .detach();
    }

    pub fn open_resolution_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let l = self.lang();
        let cur = self
            .selected_display()
            .map(|d| format!("{}x{}", d.width, d.height))
            .unwrap_or_default();
        let mut seen = std::collections::HashSet::new();
        let mut items = Vec::new();
        for m in &self.display_modes {
            let key = format!("{}x{}", m.width, m.height);
            if seen.insert(key.clone()) {
                items.push(PickerItem {
                    value: key,
                    label: format!("{} × {}", m.width, m.height),
                    sublabel: if m.width >= 3840 {
                        tr(l, "4K 超高清", "4K 超高清", "4K UHD").into()
                    } else if m.width >= 2560 {
                        tr(l, "2K 高清", "2K 高清", "2K QHD").into()
                    } else if m.width == 1920 && m.height == 1080 {
                        "Full HD (1080p)".into()
                    } else {
                        String::new()
                    },
                });
            }
        }
        self.open_picker(
            PickerKind::DisplayResolution,
            tr(l, "选择显示器分辨率", "選擇顯示器解析度", "Select display resolution"),
            cur,
            items,
            false,
            window,
            cx,
        );
    }

    pub fn open_refresh_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let l = self.lang();
        let (cw, ch, chz) = self
            .selected_display()
            .map(|d| (d.width, d.height, d.refresh_hz))
            .unwrap_or((1920, 1080, 60));
        let mut hz_set: Vec<u32> = self
            .display_modes
            .iter()
            .filter(|m| m.width == cw && m.height == ch)
            .map(|m| m.refresh_hz)
            .collect();
        hz_set.sort_by(|a, b| b.cmp(a));
        hz_set.dedup();
        if hz_set.is_empty() {
            hz_set.push(chz);
        }
        let items = hz_set
            .into_iter()
            .map(|hz| PickerItem {
                value: hz.to_string(),
                label: format!("{} Hz", hz),
                sublabel: tr_owned(
                    l,
                    format!("当前分辨率 {} × {}", cw, ch),
                    format!("目前解析度 {} × {}", cw, ch),
                    format!("Current resolution {} × {}", cw, ch),
                ),
            })
            .collect();
        self.open_picker(
            PickerKind::DisplayRefreshRate,
            tr(l, "选择屏幕刷新率", "選擇螢幕重新整理頻率", "Select refresh rate"),
            chz.to_string(),
            items,
            false,
            window,
            cx,
        );
    }

    pub fn open_power_timeout_picker(&mut self, is_sleep: bool, window: &mut Window, cx: &mut Context<Self>) {
        let l = self.lang();
        let cur = if is_sleep {
            self.power_timeouts.ac_sleep_mins
        } else {
            self.power_timeouts.ac_display_mins
        };
        let presets: &[u32] = &[1, 2, 3, 5, 10, 15, 20, 30, 45, 60, 120, 180, 240, 300, 0];
        let items = presets
            .iter()
            .map(|&mins| {
                let lbl = match mins {
                    0 => tr(l, "从不", "永不", "Never").to_string(),
                    m if m >= 60 && m % 60 == 0 => {
                        let h = m / 60;
                        tr_owned(
                            l,
                            format!("{} 小时", h),
                            format!("{} 小時", h),
                            if h == 1 { "1 hour".into() } else { format!("{} hours", h) },
                        )
                    }
                    m => tr_owned(
                        l,
                        format!("{} 分钟", m),
                        format!("{} 分鐘", m),
                        if m == 1 { "1 minute".into() } else { format!("{} minutes", m) },
                    ),
                };
                PickerItem {
                    value: mins.to_string(),
                    label: lbl,
                    sublabel: String::new(),
                }
            })
            .collect();
        self.open_picker(
            if is_sleep {
                PickerKind::PowerSleepTimeout
            } else {
                PickerKind::PowerDisplayTimeout
            },
            if is_sleep {
                tr(l, "选择进入睡眠时间", "選擇進入睡眠時間", "Put device to sleep after")
            } else {
                tr(l, "选择关闭屏幕时间", "選擇關閉螢幕時間", "Turn off screen after")
            },
            cur.to_string(),
            items,
            false,
            window,
            cx,
        );
    }

    pub fn open_timezone_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let l = self.lang();
        if self.all_timezones.is_empty() {
            self.all_timezones = accounts_time::query_all_timezones();
        }
        let items = self
            .all_timezones
            .iter()
            .map(|tz| PickerItem {
                value: tz.key_name.clone(),
                label: tz.display_name.clone(),
                sublabel: String::new(),
            })
            .collect();
        let cur = self.time_lang.timezone_key.clone();
        self.open_picker(
            PickerKind::Timezone,
            tr(
                l,
                "选择系统时区（支持搜索全部时区）",
                "選擇系統時區（支援搜尋全部時區）",
                "Select time zone (search all system zones)",
            ),
            cur,
            items,
            true,
            window,
            cx,
        );
    }

    pub fn open_add_keyboard_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let l = self.lang();
        if self.all_keyboard_layouts.is_empty() {
            self.all_keyboard_layouts = accounts_time::query_all_keyboard_layouts();
        }
        let items = self
            .all_keyboard_layouts
            .iter()
            .map(|k| PickerItem {
                value: k.klid.clone(),
                label: k.display_name.clone(),
                sublabel: String::new(),
            })
            .collect();
        self.open_picker(
            PickerKind::AddKeyboardLayout,
            tr(
                l,
                "添加键盘布局（支持搜索全部系统布局）",
                "新增鍵盤配置（支援搜尋全部系統配置）",
                "Add keyboard layout (search all layouts)",
            ),
            "",
            items,
            true,
            window,
            cx,
        );
    }

    pub fn open_active_hours_time_picker(&mut self, is_end: bool, cx: &mut Context<Self>) {
        let l = self.lang();
        let cur = if is_end {
            self.active_hours.1
        } else {
            self.active_hours.0
        };
        self.active_time_picker = Some(ActiveTimePicker {
            target: if is_end {
                TimePickerTarget::ActiveHoursEnd
            } else {
                TimePickerTarget::ActiveHoursStart
            },
            title: if is_end {
                tr(l, "选择使用时段结束时间", "選擇使用時段結束時間", "Select active hours end time").into()
            } else {
                tr(l, "选择使用时段开始时间", "選擇使用時段開始時間", "Select active hours start time").into()
            },
            hour: cur % 24,
            minute: 0,
            pick_minutes: false,
        });
        cx.notify();
    }

    pub fn open_pause_update_date_picker(&mut self, cx: &mut Context<Self>) {
        let l = self.lang();
        let today = Local::now().date_naive();
        let min_d = today + chrono::Duration::days(1);
        let max_d = today + chrono::Duration::days(35);
        let init = self
            .windows_update
            .paused_until
            .as_deref()
            .and_then(|s| NaiveDate::parse_from_str(s.get(..10).unwrap_or(s), "%Y-%m-%d").ok())
            .filter(|&d| d >= min_d && d <= max_d)
            .unwrap_or_else(|| today + chrono::Duration::days(7));
        self.active_date_picker = Some(ActiveDatePicker {
            target: DatePickerTarget::PauseUpdateUntil,
            title: tr(
                l,
                "选择暂停更新截止日期（最长 35 天）",
                "選擇暫停更新截止日期（最長 35 天）",
                "Pause updates until date (max 35 days)",
            )
            .into(),
            view_year: init.year(),
            view_month: init.month(),
            selected: init,
            min_date: Some(min_d),
            max_date: Some(max_d),
        });
        cx.notify();
    }

    pub fn open_manual_date_picker(&mut self, cx: &mut Context<Self>) {
        let l = self.lang();
        let init = self.manual_date;
        self.active_date_picker = Some(ActiveDatePicker {
            target: DatePickerTarget::ManualSystemDate,
            title: tr(l, "选择系统日期", "選擇系統日期", "Select system date").into(),
            view_year: init.year(),
            view_month: init.month(),
            selected: init,
            min_date: NaiveDate::from_ymd_opt(2000, 1, 1),
            max_date: NaiveDate::from_ymd_opt(2099, 12, 31),
        });
        cx.notify();
    }

    pub fn open_manual_time_picker(&mut self, cx: &mut Context<Self>) {
        let l = self.lang();
        let (h, m) = self.manual_time;
        self.active_time_picker = Some(ActiveTimePicker {
            target: TimePickerTarget::ManualSystemTime,
            title: tr(l, "设置系统时间", "設定系統時間", "Set system time").into(),
            hour: h % 24,
            minute: m % 60,
            pick_minutes: true,
        });
        cx.notify();
    }

    pub fn apply_date_picker_selection(
        &mut self,
        target: DatePickerTarget,
        date: NaiveDate,
        cx: &mut Context<Self>,
    ) {
        match target {
            DatePickerTarget::PauseUpdateUntil => {
                let (y, m, d) = (date.year(), date.month(), date.day());
                cx.spawn(async move |this, cx| {
                    let (res, fresh) = cx
                        .background_executor()
                        .spawn(async move {
                            let r = privacy_update::pause_windows_update_until_date(y, m, d);
                            (r, privacy_update::query_windows_update())
                        })
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        let l = this.lang();
                        this.windows_update = fresh;
                        match res {
                            Ok(until) => this.toast_ok(
                                tr_owned(
                                    l,
                                    format!("已暂停 Windows 更新至 {}", until),
                                    format!("已暫停 Windows 更新至 {}", until),
                                    format!("Windows Update paused until {}", until),
                                ),
                                cx,
                            ),
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        }
                    });
                })
                .detach();
            }
            DatePickerTarget::ManualSystemDate => {
                self.manual_date = date;
                let (h, min) = self.manual_time;
                let (y, m, d) = (date.year() as u16, date.month() as u16, date.day() as u16);
                cx.spawn(async move |this, cx| {
                    let res = cx
                        .background_executor()
                        .spawn(async move {
                            accounts_time::set_system_local_datetime(y, m, d, h as u16, min as u16)
                        })
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        let l = this.lang();
                        this.time_lang = accounts_time::query_time_language();
                        match res {
                            Ok(()) => this.toast_ok(
                                tr_owned(
                                    l,
                                    format!("系统日期已调整为 {:04}-{:02}-{:02}", y, m, d),
                                    format!("系統日期已調整為 {:04}-{:02}-{:02}", y, m, d),
                                    format!("System date set to {:04}-{:02}-{:02}", y, m, d),
                                ),
                                cx,
                            ),
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        }
                    });
                })
                .detach();
            }
        }
        cx.notify();
    }

    pub fn apply_time_picker_selection(
        &mut self,
        target: TimePickerTarget,
        hour: u32,
        minute: u32,
        cx: &mut Context<Self>,
    ) {
        let l = self.lang();
        match target {
            TimePickerTarget::ActiveHoursStart => {
                let e = self.active_hours.1;
                self.active_hours = (hour, e);
                cx.background_executor()
                    .spawn(async move {
                        let _ = native_pages::set_active_hours(hour, e);
                    })
                    .detach();
                self.toast_ok(
                    tr_owned(
                        l,
                        format!("使用时段开始时间已设为 {:02}:00", hour),
                        format!("使用時段開始時間已設為 {:02}:00", hour),
                        format!("Active hours start set to {:02}:00", hour),
                    ),
                    cx,
                );
            }
            TimePickerTarget::ActiveHoursEnd => {
                let s = self.active_hours.0;
                self.active_hours = (s, hour);
                cx.background_executor()
                    .spawn(async move {
                        let _ = native_pages::set_active_hours(s, hour);
                    })
                    .detach();
                self.toast_ok(
                    tr_owned(
                        l,
                        format!("使用时段结束时间已设为 {:02}:00", hour),
                        format!("使用時段結束時間已設為 {:02}:00", hour),
                        format!("Active hours end set to {:02}:00", hour),
                    ),
                    cx,
                );
            }
            TimePickerTarget::ManualSystemTime => {
                self.manual_time = (hour, minute);
                let d = self.manual_date;
                let (y, m, day) = (d.year() as u16, d.month() as u16, d.day() as u16);
                cx.spawn(async move |this, cx| {
                    let res = cx
                        .background_executor()
                        .spawn(async move {
                            accounts_time::set_system_local_datetime(
                                y,
                                m,
                                day,
                                hour as u16,
                                minute as u16,
                            )
                        })
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        let l = this.lang();
                        this.time_lang = accounts_time::query_time_language();
                        match res {
                            Ok(()) => this.toast_ok(
                                tr_owned(
                                    l,
                                    format!("系统时间已调整为 {:02}:{:02}", hour, minute),
                                    format!("系統時間已調整為 {:02}:{:02}", hour, minute),
                                    format!("System time set to {:02}:{:02}", hour, minute),
                                ),
                                cx,
                            ),
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        }
                    });
                })
                .detach();
            }
        }
        cx.notify();
    }

    pub fn open_wallpaper_fit_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let l = self.lang();
        let items = vec![
            PickerItem {
                value: "fill".into(),
                label: tr(l, "填充", "填滿", "Fill").into(),
                sublabel: tr(l, "按比例填满整个屏幕（推荐）", "按比例填滿整個螢幕（建議）", "Proportionally fill entire screen (Recommended)").into(),
            },
            PickerItem {
                value: "fit".into(),
                label: tr(l, "适应", "適應", "Fit").into(),
                sublabel: tr(l, "完整显示图片不裁切", "完整顯示圖片不裁切", "Display whole image without cropping").into(),
            },
            PickerItem {
                value: "stretch".into(),
                label: tr(l, "拉伸", "延展", "Stretch").into(),
                sublabel: tr(l, "拉伸以覆盖整个屏幕", "延展以覆蓋整個螢幕", "Stretch image to cover entire screen").into(),
            },
            PickerItem {
                value: "tile".into(),
                label: tr(l, "平铺", "並排", "Tile").into(),
                sublabel: tr(l, "按原尺寸重复平铺", "按原尺寸重複並排", "Repeat image at original size").into(),
            },
            PickerItem {
                value: "center".into(),
                label: tr(l, "居中", "置中", "Center").into(),
                sublabel: tr(l, "原始尺寸居中显示", "原始尺寸置中顯示", "Center image at original size").into(),
            },
            PickerItem {
                value: "span".into(),
                label: tr(l, "跨区", "跨距", "Span").into(),
                sublabel: tr(l, "横跨多台显示器展示", "橫跨多台顯示器顯示", "Span across multiple monitors").into(),
            },
        ];
        let cur = self.personalization.wallpaper_fit.clone();
        self.open_picker(
            PickerKind::WallpaperFit,
            tr(l, "选择桌面背景适应度", "選擇桌面背景契合度", "Choose desktop background fit"),
            cur,
            items,
            false,
            window,
            cx,
        );
    }

    pub fn apply_picker_selection(
        &mut self,
        kind: PickerKind,
        val: String,
        label: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let l = self.lang();
        match kind {
            PickerKind::AppLanguage => {
                self.config.language = AppLanguage::from_cli_str(&val);
                let l = self.lang();
                set_active_lang(l);
                self.sync_localized_placeholders(window, cx);
                self.save_config_async(cx);
                self.toast_ok(
                    tr_owned(
                        l,
                        format!("界面语言已切换为「{}」", label),
                        format!("介面語言已切換為「{}」", label),
                        format!("Interface language switched to \"{}\"", label),
                    ),
                    cx,
                );
                window.refresh();
            }
            PickerKind::ToastDuration => {
                let secs = val.parse::<u32>().unwrap_or(6);
                self.config.toast_duration_secs = secs;
                self.save_config_async(cx);
                self.toast_ok(
                    if secs == 0 {
                        tr(l, "提示框已设为永久显示", "提示框已設為永久顯示", "Notification toast set to always visible").into()
                    } else {
                        tr_owned(
                            l,
                            format!("提示框停留时间已设为 {} 秒", secs),
                            format!("提示框停留時間已設為 {} 秒", secs),
                            format!("Notification toast duration set to {} s", secs),
                        )
                    },
                    cx,
                );
            }
            PickerKind::DisplayResolution => {
                if let Some((ws, hs)) = val.split_once('x') {
                    if let (Ok(w), Ok(h)) = (ws.parse::<u32>(), hs.parse::<u32>()) {
                        let dev = self
                            .selected_display()
                            .map(|d| d.device_name.clone())
                            .unwrap_or_default();
                        let cur_hz = self.selected_display().map(|d| d.refresh_hz).unwrap_or(60);
                        let best_hz = self
                            .display_modes
                            .iter()
                            .filter(|m| m.width == w && m.height == h)
                            .map(|m| m.refresh_hz)
                            .find(|&hz| hz == cur_hz)
                            .or_else(|| {
                                self.display_modes
                                    .iter()
                                    .filter(|m| m.width == w && m.height == h)
                                    .map(|m| m.refresh_hz)
                                    .max()
                            })
                            .unwrap_or(cur_hz);
                        cx.spawn(async move |this, cx| {
                            let (res, disps) = cx
                                .background_executor()
                                .spawn(async move {
                                    let r = display_ext::apply_display_mode(&dev, w, h, best_hz);
                                    (r, system::query_displays())
                                })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                this.displays = disps;
                                match res {
                                    Ok(()) => this.toast_ok(
                                        tr_owned(
                                            l,
                                            format!("分辨率已切换为 {} × {} @ {} Hz", w, h, best_hz),
                                            format!("解析度已切換為 {} × {} @ {} Hz", w, h, best_hz),
                                            format!("Resolution changed to {} × {} @ {} Hz", w, h, best_hz),
                                        ),
                                        cx,
                                    ),
                                    Err(e) => this.toast_err(format!("{}", e), cx),
                                }
                            });
                        })
                        .detach();
                    }
                }
            }
            PickerKind::DisplayRefreshRate => {
                if let Ok(hz) = val.parse::<u32>() {
                    if let Some(d) = self.selected_display() {
                        let dev = d.device_name.clone();
                        let (w, h) = (d.width, d.height);
                        cx.spawn(async move |this, cx| {
                            let (res, disps) = cx
                                .background_executor()
                                .spawn(async move {
                                    let r = display_ext::apply_display_mode(&dev, w, h, hz);
                                    (r, system::query_displays())
                                })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                this.displays = disps;
                                match res {
                                    Ok(()) => this.toast_ok(
                                        tr_owned(
                                            l,
                                            format!("刷新率已切换为 {} Hz", hz),
                                            format!("重新整理頻率已切換為 {} Hz", hz),
                                            format!("Refresh rate changed to {} Hz", hz),
                                        ),
                                        cx,
                                    ),
                                    Err(e) => this.toast_err(format!("{}", e), cx),
                                }
                            });
                        })
                        .detach();
                    }
                }
            }
            PickerKind::PowerDisplayTimeout => {
                let mins = val.parse::<u32>().unwrap_or(15);
                self.power_timeouts.ac_display_mins = mins;
                self.power_timeouts.dc_display_mins = mins;
                cx.background_executor()
                    .spawn(async move {
                        let _ = power_ext::set_display_timeout_mins(mins, mins);
                    })
                    .detach();
                self.toast_ok(
                    tr_owned(
                        l,
                        format!("关闭屏幕时间已设为「{}」", label),
                        format!("關閉螢幕時間已設為「{}」", label),
                        format!("Screen off timeout set to \"{}\"", label),
                    ),
                    cx,
                );
            }
            PickerKind::PowerSleepTimeout => {
                let mins = val.parse::<u32>().unwrap_or(30);
                self.power_timeouts.ac_sleep_mins = mins;
                self.power_timeouts.dc_sleep_mins = mins;
                cx.background_executor()
                    .spawn(async move {
                        let _ = power_ext::set_sleep_timeout_mins(mins, mins);
                    })
                    .detach();
                self.toast_ok(
                    tr_owned(
                        l,
                        format!("进入睡眠时间已设为「{}」", label),
                        format!("進入睡眠時間已設為「{}」", label),
                        format!("Sleep timeout set to \"{}\"", label),
                    ),
                    cx,
                );
            }
            PickerKind::Timezone => {
                let tz_key = val.clone();
                let lbl = label.clone();
                cx.spawn(async move |this, cx| {
                    let res = cx
                        .background_executor()
                        .spawn(async move {
                            accounts_time::set_timezone(&tz_key)
                                .map(|_| accounts_time::query_time_language())
                        })
                        .await;
                    let _ = this.update(cx, |this, cx| match res {
                        Ok(fresh) => {
                            let l = this.lang();
                            this.time_lang = fresh;
                            this.toast_ok(
                                tr_owned(
                                    l,
                                    format!("系统时区已切换为「{}」", lbl),
                                    format!("系統時區已切換為「{}」", lbl),
                                    format!("Time zone changed to \"{}\"", lbl),
                                ),
                                cx,
                            );
                        }
                        Err(e) => this.toast_err(format!("{}", e), cx),
                    });
                })
                .detach();
            }
            PickerKind::AddKeyboardLayout => {
                let klid = val.clone();
                let lbl = label.clone();
                cx.spawn(async move |this, cx| {
                    let res = cx
                        .background_executor()
                        .spawn(async move {
                            accounts_time::add_keyboard_layout(&klid)
                                .map(|_| accounts_time::query_active_keyboard_layouts())
                        })
                        .await;
                    let _ = this.update(cx, |this, cx| match res {
                        Ok(fresh) => {
                            let l = this.lang();
                            this.active_keyboard_layouts = fresh;
                            this.toast_ok(
                                tr_owned(
                                    l,
                                    format!("已添加键盘布局「{}」", lbl),
                                    format!("已新增鍵盤配置「{}」", lbl),
                                    format!("Added keyboard layout \"{}\"", lbl),
                                ),
                                cx,
                            );
                        }
                        Err(e) => this.toast_err(format!("{}", e), cx),
                    });
                })
                .detach();
            }
            PickerKind::WallpaperFit => {
                self.personalization.wallpaper_fit = val.clone();
                let v = val.clone();
                cx.background_executor()
                    .spawn(async move {
                        let _ = personalization::set_wallpaper_fit(&v);
                    })
                    .detach();
                self.toast_ok(
                    tr_owned(
                        l,
                        format!("桌面背景适应度已设为「{}」", label),
                        format!("桌面背景契合度已設為「{}」", label),
                        format!("Desktop background fit set to \"{}\"", label),
                    ),
                    cx,
                );
            }
            PickerKind::DisplayDpiScale => {
                if let Ok(pct) = val.parse::<u32>() {
                    let dev = self
                        .selected_display()
                        .map(|d| d.device_name.clone())
                        .unwrap_or_default();
                    self.display_adv.dpi_percent = pct;
                    cx.spawn(async move |this, cx| {
                        let res = cx
                            .background_executor()
                            .spawn(async move { system_full::set_dpi_scale_percent_for(&dev, pct) })
                            .await;
                        let _ = this.update(cx, |this, cx| {
                            let l = this.lang();
                            match res {
                                Ok(()) => this.toast_ok(
                                    tr_owned(
                                        l,
                                        format!("显示缩放比例已设为 {}%", pct),
                                        format!("顯示縮放比例已設為 {}%", pct),
                                        format!("Display scaling set to {}%", pct),
                                    ),
                                    cx,
                                ),
                                Err(e) => this.toast_err(format!("{}", e), cx),
                            }
                        });
                    })
                    .detach();
                }
            }
            PickerKind::DisplayOrientation => {
                if let Ok(o) = val.parse::<u32>() {
                    let dev = self
                        .selected_display()
                        .map(|d| d.device_name.clone())
                        .unwrap_or_default();
                    self.display_adv.orientation = o;
                    cx.spawn(async move |this, cx| {
                        let (res, disps) = cx
                            .background_executor()
                            .spawn(async move {
                                let r = system_full::set_display_orientation(&dev, o);
                                (r, system::query_displays())
                            })
                            .await;
                        let _ = this.update(cx, |this, cx| {
                            let l = this.lang();
                            this.displays = disps;
                            match res {
                                Ok(()) => this.toast_ok(
                                    tr_owned(
                                        l,
                                        format!("屏幕方向已切换为「{}」", label),
                                        format!("螢幕方向已切換為「{}」", label),
                                        format!("Display orientation set to \"{}\"", label),
                                    ),
                                    cx,
                                ),
                                Err(e) => this.toast_err(format!("{}", e), cx),
                            }
                        });
                    })
                    .detach();
                }
            }
            PickerKind::DisplayTopology => {
                let mode = val.clone();
                self.display_topology = mode.clone();
                cx.spawn(async move |this, cx| {
                    let (res, disps, topo) = cx
                        .background_executor()
                        .spawn(async move {
                            let r = system_full::set_multi_display_topology(&mode);
                            (
                                r,
                                system::query_displays(),
                                system_full::query_multi_display_topology(),
                            )
                        })
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        let l = this.lang();
                        this.displays = disps;
                        this.display_topology = topo;
                        match res {
                            Ok(()) => this.toast_ok(
                                tr_owned(
                                    l,
                                    format!("多显示器布局已设为「{}」", label),
                                    format!("多顯示器配置已設為「{}」", label),
                                    format!("Multi-display mode set to \"{}\"", label),
                                ),
                                cx,
                            ),
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        }
                    });
                })
                .detach();
            }
            PickerKind::LidAction => {
                let act = val.parse::<u32>().unwrap_or(1);
                self.power_extras.lid_action = act;
                cx.background_executor()
                    .spawn(async move {
                        let _ = system_full::set_button_action(true, act);
                    })
                    .detach();
                self.toast_ok(
                    tr_owned(
                        l,
                        format!("合盖操作已设为「{}」", label),
                        format!("蓋上上蓋動作已設為「{}」", label),
                        format!("Lid close action set to \"{}\"", label),
                    ),
                    cx,
                );
            }
            PickerKind::PowerButtonAction => {
                let act = val.parse::<u32>().unwrap_or(3);
                self.power_extras.power_button_action = act;
                cx.background_executor()
                    .spawn(async move {
                        let _ = system_full::set_button_action(false, act);
                    })
                    .detach();
                self.toast_ok(
                    tr_owned(
                        l,
                        format!("按电源按钮操作已设为「{}」", label),
                        format!("按下電源按鈕動作已設為「{}」", label),
                        format!("Power button action set to \"{}\"", label),
                    ),
                    cx,
                );
            }
            PickerKind::BatterySaverThreshold => {
                let pct = val.parse::<u32>().unwrap_or(20);
                self.power_extras.battery_saver_threshold = pct;
                cx.background_executor()
                    .spawn(async move {
                        let _ = system_full::set_battery_saver_threshold(pct);
                    })
                    .detach();
                self.toast_ok(
                    tr_owned(
                        l,
                        format!("节电模式自动开启阈值已设为「{}」", label),
                        format!("省電模式自動開啟門檻已設為「{}」", label),
                        format!("Battery saver threshold set to \"{}\"", label),
                    ),
                    cx,
                );
            }
            PickerKind::DefaultSaveDrive => {
                self.default_save_drive = val.clone();
                let dl = val.clone();
                cx.background_executor()
                    .spawn(async move {
                        let _ = system_full::set_default_save_drive(&dl);
                    })
                    .detach();
                self.toast_ok(
                    tr_owned(
                        l,
                        format!("新内容默认保存盘符已设为 {}", label),
                        format!("新內容預設儲存磁碟機已設為 {}", label),
                        format!("Default save drive set to {}", label),
                    ),
                    cx,
                );
            }
            PickerKind::ScreensaverPreset => {
                self.pers_extras.screensaver_exe = val.clone();
                let exe = val.clone();
                let mins = self.pers_extras.screensaver_timeout_mins;
                let sec = self.pers_extras.screensaver_secure;
                cx.background_executor()
                    .spawn(async move {
                        let _ = pers_apps_full::set_screensaver(&exe, mins, sec);
                    })
                    .detach();
                self.toast_ok(
                    tr_owned(
                        l,
                        format!("屏幕保护程序已设为「{}」", label),
                        format!("螢幕保護裝置已設為「{}」", label),
                        format!("Screen saver set to \"{}\"", label),
                    ),
                    cx,
                );
            }
            PickerKind::CountryRegion => {
                if let Ok(geo) = val.parse::<i32>() {
                    self.time_lang_extras.country_geo_id = geo;
                    cx.spawn(async move |this, cx| {
                        let res = cx
                            .background_executor()
                            .spawn(async move { user_media_full::set_country_geo_id(geo) })
                            .await;
                        let _ = this.update(cx, |this, cx| {
                            let l = this.lang();
                            match res {
                                Ok(()) => this.toast_ok(
                                    tr_owned(
                                        l,
                                        format!("国家或地区已设为「{}」", label),
                                        format!("國家或地區已設為「{}」", label),
                                        format!("Country or region set to \"{}\"", label),
                                    ),
                                    cx,
                                ),
                                Err(e) => this.toast_err(format!("{}", e), cx),
                            }
                        });
                    })
                    .detach();
                }
            }
            PickerKind::RegionalFormat => {
                let loc = val.clone();
                self.time_lang.locale_name = loc.clone();
                cx.background_executor()
                    .spawn(async move {
                        let _ = user_media_full::set_regional_format(&loc);
                    })
                    .detach();
                self.toast_ok(
                    tr_owned(
                        l,
                        format!("区域格式已切换为「{}」", label),
                        format!("地區格式已切換為「{}」", label),
                        format!("Regional format switched to \"{}\"", label),
                    ),
                    cx,
                );
            }
            PickerKind::AddWindowsLanguage => {
                let tag = val.clone();
                cx.spawn(async move |this, cx| {
                    let res = cx
                        .background_executor()
                        .spawn(async move { user_media_full::install_windows_language_pack(&tag) })
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        this.time_lang_extras = user_media_full::query_time_lang_extras();
                        match res {
                            Ok(m) => this.toast_ok(m, cx),
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        }
                    });
                })
                .detach();
            }
            PickerKind::DeliveryOptBgLimit => {
                let mbps = val.parse::<u32>().unwrap_or(0);
                self.update_extras.do_bg_limit_mbps = mbps;
                let fg = self.update_extras.do_fg_limit_mbps;
                cx.background_executor()
                    .spawn(async move {
                        let _ = security_update_full::set_delivery_opt_bandwidth(mbps, fg);
                    })
                    .detach();
                self.toast_ok(
                    tr_owned(
                        l,
                        format!("后台下载限速已设为「{}」", label),
                        format!("背景下載限速已設為「{}」", label),
                        format!("Background download limit set to \"{}\"", label),
                    ),
                    cx,
                );
            }
            PickerKind::DeliveryOptFgLimit => {
                let mbps = val.parse::<u32>().unwrap_or(0);
                self.update_extras.do_fg_limit_mbps = mbps;
                let bg = self.update_extras.do_bg_limit_mbps;
                cx.background_executor()
                    .spawn(async move {
                        let _ = security_update_full::set_delivery_opt_bandwidth(bg, mbps);
                    })
                    .detach();
                self.toast_ok(
                    tr_owned(
                        l,
                        format!("前台下载限速已设为「{}」", label),
                        format!("前景下載限速已設為「{}」", label),
                        format!("Foreground download limit set to \"{}\"", label),
                    ),
                    cx,
                );
            }
            PickerKind::CursorScheme => {
                let scheme_name = val.clone();
                let raw_val = self
                    .cursor_schemes
                    .iter()
                    .find(|c| c.name == scheme_name)
                    .map(|c| c.values.clone())
                    .unwrap_or_default();
                let is_custom = self
                    .cursor_schemes
                    .iter()
                    .find(|c| c.name == scheme_name)
                    .map(|c| c.is_user)
                    .unwrap_or(false);
                self.active_cursor_scheme = scheme_name.clone();
                self.a11y_extras.active_cursor_scheme = scheme_name.clone();
                self.a11y_extras.is_custom_cursor_scheme = is_custom;
                cx.notify();
                cx.spawn(async move |this, cx| {
                    let sn = scheme_name.clone();
                    let res = cx
                        .background_executor()
                        .spawn(async move { pers_apps_full::apply_cursor_scheme(&sn, &raw_val) })
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        let l = this.lang();
                        match res {
                            Ok(()) => this.toast_ok(
                                tr_owned(
                                    l,
                                    format!("已切换鼠标光标方案为「{}」", label),
                                    format!("已切換滑鼠游標方案為「{}」", label),
                                    format!("Mouse cursor scheme changed to \"{}\"", label),
                                ),
                                cx,
                            ),
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        }
                    });
                })
                .detach();
            }
            PickerKind::SoundScheme => {
                let key = val.clone();
                self.sound_extras.sound_scheme = key.clone();
                cx.notify();
                cx.spawn(async move |this, cx| {
                    let res = cx
                        .background_executor()
                        .spawn(async move { system_full::apply_sound_scheme(&key) })
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        let l = this.lang();
                        match res {
                            Ok(()) => this.toast_ok(
                                tr_owned(
                                    l,
                                    format!("系统声音方案已切换为「{}」", label),
                                    format!("系統音效配置已切換為「{}」", label),
                                    format!("Sound scheme switched to \"{}\"", label),
                                ),
                                cx,
                            ),
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        }
                    });
                })
                .detach();
            }
            PickerKind::WakeupSignin => {
                let req = val == "1";
                self.signin_options.wakeup_require_signin = req;
                cx.notify();
                cx.spawn(async move |this, cx| {
                    let res = cx
                        .background_executor()
                        .spawn(async move { user_media_full::set_wakeup_signin_required(req) })
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        let l = this.lang();
                        match res {
                            Ok(()) => this.toast_ok(
                                tr_owned(
                                    l,
                                    format!("唤醒登录策略已设为「{}」", label),
                                    format!("喚醒登入原則已設為「{}」", label),
                                    format!("Wake-up sign-in policy set to \"{}\"", label),
                                ),
                                cx,
                            ),
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        }
                    });
                })
                .detach();
            }
        }
    }

    pub fn open_dpi_scale_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let l = self.lang();
        let items = self
            .display_adv
            .available_dpi
            .iter()
            .map(|&p| PickerItem {
                value: p.to_string(),
                label: format!("{}%", p),
                sublabel: if p == 100 {
                    tr(l, "标准 1:1 缩放", "標準 1:1 縮放", "Standard 1:1 scale").into()
                } else {
                    String::new()
                },
            })
            .collect();
        let cur = self.display_adv.dpi_percent.to_string();
        self.open_picker(
            PickerKind::DisplayDpiScale,
            tr(l, "选择显示缩放比例 (DPI)", "選擇顯示縮放比例 (DPI)", "Select display scale (DPI)"),
            cur,
            items,
            false,
            window,
            cx,
        );
    }

    pub fn open_orientation_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let l = self.lang();
        let items = vec![
            PickerItem { value: "0".into(), label: tr(l, "横向 (0°)", "橫向 (0°)", "Landscape (0°)").into(), sublabel: String::new() },
            PickerItem { value: "1".into(), label: tr(l, "纵向 (90°)", "直向 (90°)", "Portrait (90°)").into(), sublabel: String::new() },
            PickerItem { value: "2".into(), label: tr(l, "横向（翻转 180°）", "橫向（翻轉 180°）", "Landscape (flipped 180°)").into(), sublabel: String::new() },
            PickerItem { value: "3".into(), label: tr(l, "纵向（翻转 270°）", "直向（翻轉 270°）", "Portrait (flipped 270°)").into(), sublabel: String::new() },
        ];
        let cur = self.display_adv.orientation.to_string();
        self.open_picker(
            PickerKind::DisplayOrientation,
            tr(l, "选择屏幕旋转方向", "選擇螢幕旋轉方向", "Select display orientation"),
            cur,
            items,
            false,
            window,
            cx,
        );
    }

    pub fn open_topology_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let l = self.lang();
        let items = vec![
            PickerItem { value: "extend".into(), label: tr(l, "扩展这些显示器", "延伸這些顯示器", "Extend these displays").into(), sublabel: String::new() },
            PickerItem { value: "clone".into(), label: tr(l, "复制这些显示器", "同步顯示這些顯示器", "Duplicate these displays").into(), sublabel: String::new() },
            PickerItem { value: "internal".into(), label: tr(l, "仅在屏幕 1 上显示", "僅在顯示器 1 上顯示", "PC screen only").into(), sublabel: String::new() },
            PickerItem { value: "external".into(), label: tr(l, "仅在屏幕 2 上显示", "僅在顯示器 2 上顯示", "Second screen only").into(), sublabel: String::new() },
        ];
        let cur_topo = self.display_topology.clone();
        self.open_picker(
            PickerKind::DisplayTopology,
            tr(l, "多显示器投影模式", "多顯示器投影模式", "Multi-display layout"),
            cur_topo,
            items,
            false,
            window,
            cx,
        );
    }

    pub fn open_button_action_picker(&mut self, is_lid: bool, window: &mut Window, cx: &mut Context<Self>) {
        let l = self.lang();
        let items = vec![
            PickerItem { value: "0".into(), label: tr(l, "不采取任何操作", "不進行任何動作", "Do nothing").into(), sublabel: String::new() },
            PickerItem { value: "1".into(), label: tr(l, "睡眠", "睡眠", "Sleep").into(), sublabel: String::new() },
            PickerItem { value: "2".into(), label: tr(l, "休眠", "休眠", "Hibernate").into(), sublabel: String::new() },
            PickerItem { value: "3".into(), label: tr(l, "关机", "關機", "Shut down").into(), sublabel: String::new() },
        ];
        let cur = if is_lid {
            self.power_extras.lid_action.to_string()
        } else {
            self.power_extras.power_button_action.to_string()
        };
        self.open_picker(
            if is_lid { PickerKind::LidAction } else { PickerKind::PowerButtonAction },
            if is_lid {
                tr(l, "关闭笔记本盖子时的操作", "蓋上筆記型電腦上蓋時", "When I close the lid")
            } else {
                tr(l, "按电源按钮时的操作", "按下電源按鈕時", "When I press the power button")
            },
            cur,
            items,
            false,
            window,
            cx,
        );
    }

    pub fn open_battery_threshold_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let l = self.lang();
        let items: Vec<PickerItem> = [0u32, 10, 20, 30, 40, 50, 100]
            .into_iter()
            .map(|p| PickerItem {
                value: p.to_string(),
                label: if p == 0 {
                    tr(l, "从不自动开启", "永不自動開啟", "Never").into()
                } else if p == 100 {
                    tr(l, "始终开启 (100%)", "一律開啟 (100%)", "Always (100%)").into()
                } else {
                    format!("{}%", p)
                },
                sublabel: String::new(),
            })
            .collect();
        let cur = self.power_extras.battery_saver_threshold.to_string();
        self.open_picker(
            PickerKind::BatterySaverThreshold,
            tr(l, "节电模式自动开启电量阈值", "省電模式自動開啟電量門檻", "Battery saver auto-enable threshold"),
            cur,
            items,
            false,
            window,
            cx,
        );
    }

    pub fn open_default_save_drive_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let l = self.lang();
        let items: Vec<PickerItem> = self
            .drives
            .iter()
            .map(|d| PickerItem {
                value: d.letter.clone(),
                label: format!("{} ({:.1} GB free)", d.letter, d.free_gb),
                sublabel: format!("{:.1} GB / {:.1} GB", d.free_gb, d.total_gb),
            })
            .collect();
        let cur = self.default_save_drive.clone();
        self.open_picker(
            PickerKind::DefaultSaveDrive,
            tr(l, "新内容默认保存盘符", "新內容預設儲存磁碟機", "Default save location drive"),
            cur,
            items,
            false,
            window,
            cx,
        );
    }

    pub fn open_screensaver_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let l = self.lang();
        let items = vec![
            PickerItem { value: "".into(), label: tr(l, "无（关闭屏幕保护）", "無（關閉螢幕保護）", "None (Disabled)").into(), sublabel: String::new() },
            PickerItem { value: r"C:\Windows\System32\scrnsave.scr".into(), label: tr(l, "空白屏幕", "空白螢幕", "Blank").into(), sublabel: "scrnsave.scr".into() },
            PickerItem { value: r"C:\Windows\System32\Bubbles.scr".into(), label: tr(l, "气泡", "泡泡", "Bubbles").into(), sublabel: "Bubbles.scr".into() },
            PickerItem { value: r"C:\Windows\System32\Mystify.scr".into(), label: tr(l, "变幻线", "變幻線", "Mystify").into(), sublabel: "Mystify.scr".into() },
            PickerItem { value: r"C:\Windows\System32\Ribbons.scr".into(), label: tr(l, "彩带", "彩帶", "Ribbons").into(), sublabel: "Ribbons.scr".into() },
            PickerItem { value: r"C:\Windows\System32\ssText3d.scr".into(), label: tr(l, "三维文字", "立體文字", "3D Text").into(), sublabel: "ssText3d.scr".into() },
        ];
        let cur = self.pers_extras.screensaver_exe.clone();
        self.open_picker(
            PickerKind::ScreensaverPreset,
            tr(l, "选择屏幕保护程序", "選擇螢幕保護裝置", "Select screen saver"),
            cur,
            items,
            false,
            window,
            cx,
        );
    }

    pub fn open_country_region_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let l = self.lang();
        let countries: &[(i32, &str, &str, &str)] = &[
            (45, "中国", "中國", "China"),
            (237, "中国台湾", "台灣", "Taiwan"),
            (104, "中国香港特别行政区", "香港特別行政區", "Hong Kong SAR"),
            (244, "美国", "美國", "United States"),
            (242, "英国", "英國", "United Kingdom"),
            (122, "日本", "日本", "Japan"),
            (134, "韩国", "南韓", "South Korea"),
            (215, "新加坡", "新加坡", "Singapore"),
            (94, "德国", "德國", "Germany"),
            (84, "法国", "法國", "France"),
            (39, "加拿大", "加拿大", "Canada"),
            (12, "澳大利亚", "澳洲", "Australia"),
        ];
        let items = countries
            .iter()
            .map(|&(id, cn, tw, en)| PickerItem {
                value: id.to_string(),
                label: tr(l, cn, tw, en).into(),
                sublabel: format!("GeoID {}", id),
            })
            .collect();
        let cur = self.time_lang_extras.country_geo_id.to_string();
        self.open_picker(
            PickerKind::CountryRegion,
            tr(l, "选择国家或地区", "選擇國家或地區", "Select country or region"),
            cur,
            items,
            true,
            window,
            cx,
        );
    }

    pub fn open_regional_format_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let l = self.lang();
        let items = vec![
            PickerItem { value: "zh-CN".into(), label: "中文（简体，中国）".into(), sublabel: "zh-CN".into() },
            PickerItem { value: "zh-TW".into(), label: "中文（繁體，台灣）".into(), sublabel: "zh-TW".into() },
            PickerItem { value: "zh-HK".into(), label: "中文（繁體，香港）".into(), sublabel: "zh-HK".into() },
            PickerItem { value: "en-US".into(), label: "English (United States)".into(), sublabel: "en-US".into() },
            PickerItem { value: "en-GB".into(), label: "English (United Kingdom)".into(), sublabel: "en-GB".into() },
            PickerItem { value: "ja-JP".into(), label: "日本語（日本）".into(), sublabel: "ja-JP".into() },
            PickerItem { value: "ko-KR".into(), label: "한국어(대한민국)".into(), sublabel: "ko-KR".into() },
            PickerItem { value: "de-DE".into(), label: "Deutsch (Deutschland)".into(), sublabel: "de-DE".into() },
            PickerItem { value: "fr-FR".into(), label: "Français (France)".into(), sublabel: "fr-FR".into() },
        ];
        let cur = self.time_lang.locale_name.clone();
        self.open_picker(
            PickerKind::RegionalFormat,
            tr(l, "选择区域格式", "選擇地區格式", "Select regional format"),
            cur,
            items,
            true,
            window,
            cx,
        );
    }

    pub fn open_add_windows_language_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let l = self.lang();
        let items = vec![
            PickerItem { value: "zh-CN".into(), label: "中文（简体，中国）".into(), sublabel: "zh-CN".into() },
            PickerItem { value: "zh-TW".into(), label: "中文（繁體，台灣）".into(), sublabel: "zh-TW".into() },
            PickerItem { value: "en-US".into(), label: "English (United States)".into(), sublabel: "en-US".into() },
            PickerItem { value: "ja-JP".into(), label: "日本語 (Japanese)".into(), sublabel: "ja-JP".into() },
            PickerItem { value: "ko-KR".into(), label: "한국어 (Korean)".into(), sublabel: "ko-KR".into() },
            PickerItem { value: "de-DE".into(), label: "Deutsch (German)".into(), sublabel: "de-DE".into() },
            PickerItem { value: "fr-FR".into(), label: "Français (French)".into(), sublabel: "fr-FR".into() },
            PickerItem { value: "es-ES".into(), label: "Español (Spanish)".into(), sublabel: "es-ES".into() },
        ];
        self.open_picker(
            PickerKind::AddWindowsLanguage,
            tr(l, "添加 Windows 首选语言", "新增 Windows 慣用語言", "Add Windows preferred language"),
            "",
            items,
            true,
            window,
            cx,
        );
    }

    pub fn open_delivery_opt_limit_picker(&mut self, is_fg: bool, window: &mut Window, cx: &mut Context<Self>) {
        let l = self.lang();
        let items: Vec<PickerItem> = [0u32, 5, 10, 20, 50, 100]
            .into_iter()
            .map(|m| PickerItem {
                value: m.to_string(),
                label: if m == 0 {
                    tr(l, "无限制", "無限制", "Unlimited").into()
                } else {
                    format!("{} MB/s", m)
                },
                sublabel: String::new(),
            })
            .collect();
        let cur = if is_fg {
            self.update_extras.do_fg_limit_mbps.to_string()
        } else {
            self.update_extras.do_bg_limit_mbps.to_string()
        };
        self.open_picker(
            if is_fg { PickerKind::DeliveryOptFgLimit } else { PickerKind::DeliveryOptBgLimit },
            if is_fg {
                tr(l, "前台更新下载带宽限速", "前景更新下載頻寬限速", "Foreground download bandwidth limit")
            } else {
                tr(l, "后台更新下载带宽限速", "背景更新下載頻寬限速", "Background download bandwidth limit")
            },
            cur,
            items,
            false,
            window,
            cx,
        );
    }

    pub fn submit_create_local_user(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.creating_user_progress.is_some() {
            return;
        }
        let l = self.lang();
        let u = self.new_user_name_input.read(cx).value().to_string();
        let p = self.new_user_pwd_input.read(cx).value().to_string();
        let is_admin = self.create_user_is_admin;
        let existing: Vec<String> = self.local_users.iter().map(|x| x.name.clone()).collect();
        if let Err(msg) = validate_windows_username(&u, &existing) {
            self.toast_err(msg, cx);
            return;
        }
        if let Err(msg) = validate_windows_password(&p) {
            self.toast_err(msg, cx);
            return;
        }
        self.show_create_user_modal = false;
        let role_zh = if is_admin { "管理员" } else { "标准" };
        let role_tw = if is_admin { "系統管理員" } else { "標準" };
        let role_en = if is_admin { "administrator" } else { "standard" };
        self.creating_user_progress = Some((
            tr_owned(
                l,
                format!("正在静默创建{}账户「{}」...", role_zh, u.trim()),
                format!("正在靜默建立{}帳戶「{}」...", role_tw, u.trim()),
                format!("Silently creating {} account \"{}\"...", role_en, u.trim()),
            ),
            35.0,
        ));
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            let u_bg = u.clone();
            let res = cx
                .background_executor()
                .spawn(async move { accounts_time::create_local_user_with_role(&u_bg, &p, is_admin) })
                .await;
            let _ = this.update(cx, |this, cx| {
                let l = this.lang();
                this.creating_user_progress = Some((
                    tr(
                        l,
                        "正在同步刷新本机账户列表...",
                        "正在同步重新整理本機帳戶清單...",
                        "Refreshing local user accounts...",
                    )
                    .into(),
                    82.0,
                ));
                cx.notify();
            });
            let users = cx
                .background_executor()
                .spawn(async { accounts_time::query_local_users() })
                .await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.creating_user_progress = None;
                this.local_users = users;
                match res {
                    Ok(msg) => {
                        this.new_user_name_input
                            .update(cx, |i, cx| i.set_value("", window, cx));
                        this.new_user_pwd_input
                            .update(cx, |i, cx| i.set_value("", window, cx));
                        this.create_user_is_admin = false;
                        this.toast_ok(msg, cx);
                    }
                    Err(e) => this.toast_err(format!("{}", e), cx),
                }
            });
        })
        .detach();
    }

    pub fn save_config_async(&self, cx: &mut Context<Self>) {
        let cfg = self.config.clone();
        cx.background_executor()
            .spawn(async move {
                let _ = cfg.save();
            })
            .detach();
    }

    /// Synchronizes all InputState placeholders & OS window title immediately on language change.
    pub fn sync_localized_placeholders(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let l = self.lang();
        window.set_window_title(tr(
            l,
            "设置 - RustWinSettings",
            "設定 - RustWinSettings",
            "Settings - RustWinSettings",
        ));
        self.palette_input.update(cx, |i, cx| {
            i.set_placeholder(
                tr(
                    l,
                    "搜索 Windows 10 / 11 设置、软件设置与桌面套件...",
                    "搜尋 Windows 10 / 11 設定、軟體設定與桌面套件...",
                    "Search Windows 10/11 settings, app settings, and shell suite...",
                ),
                window,
                cx,
            );
        });
        self.picker_search_input.update(cx, |i, cx| {
            i.set_placeholder(
                tr(l, "输入关键词快速筛选...", "輸入關鍵字快速篩選...", "Type keywords to filter..."),
                window,
                cx,
            );
        });
        self.proxy_input.update(cx, |i, cx| {
            i.set_placeholder(
                tr(l, "例如 127.0.0.1:10090", "例如 127.0.0.1:10090", "e.g. 127.0.0.1:10090"),
                window,
                cx,
            );
        });
        self.wallpaper_input.update(cx, |i, cx| {
            i.set_placeholder(
                tr(
                    l,
                    "选择或粘贴桌面壁纸路径",
                    "選擇或貼上桌面桌布路徑",
                    "Choose or paste wallpaper image path",
                ),
                window,
                cx,
            );
        });
        self.lockscreen_input.update(cx, |i, cx| {
            i.set_placeholder(
                tr(
                    l,
                    "选择或粘贴锁屏壁纸路径",
                    "選擇或貼上鎖定畫面桌布路徑",
                    "Choose or paste lock screen image path",
                ),
                window,
                cx,
            );
        });
        self.apps_filter_input.update(cx, |i, cx| {
            i.set_placeholder(
                tr(
                    l,
                    "搜索应用、启动项或服务...",
                    "搜尋應用程式、啟動項目或服務...",
                    "Search apps, startup items, or services...",
                ),
                window,
                cx,
            );
        });
        self.fonts_filter_input.update(cx, |i, cx| {
            i.set_placeholder(
                tr(
                    l,
                    "搜索已安装字体名称...",
                    "搜尋已安裝字型名稱...",
                    "Search installed fonts...",
                ),
                window,
                cx,
            );
        });
        self.wifi_pwd_input.update(cx, |i, cx| {
            i.set_placeholder(
                tr(
                    l,
                    "输入 8–63 位 Wi-Fi 密码（可留空）",
                    "輸入 8–63 位 Wi-Fi 密碼（可留空）",
                    "Enter 8–63 char Wi-Fi password (optional)",
                ),
                window,
                cx,
            );
        });
        self.new_user_name_input.update(cx, |i, cx| {
            i.set_placeholder(
                tr(
                    l,
                    "最多 20 字符，不含 / \\ @ : 等符号",
                    "最多 20 字元，不含 / \\ @ : 等符號",
                    "Up to 20 chars, no / \\ @ : etc.",
                ),
                window,
                cx,
            );
        });
        self.new_user_pwd_input.update(cx, |i, cx| {
            i.set_placeholder(
                tr(
                    l,
                    "最多 127 字符（可留空免密登录）",
                    "最多 127 字元（可留空免密登入）",
                    "Up to 127 chars (blank for no password)",
                ),
                window,
                cx,
            );
        });
        self.rename_pc_input.update(cx, |i, cx| {
            i.set_placeholder(
                tr(l, "输入新计算机名（最多 15 字符）", "輸入新電腦名稱（最多 15 字元）", "New PC name (max 15 chars)"),
                window,
                cx,
            );
        });
        self.env_name_input.update(cx, |i, cx| {
            i.set_placeholder(
                tr(l, "变量名（如 JAVA_HOME）", "變數名稱（如 JAVA_HOME）", "Variable name (e.g. JAVA_HOME)"),
                window,
                cx,
            );
        });
        self.env_val_input.update(cx, |i, cx| {
            i.set_placeholder(tr(l, "变量值", "變數值", "Variable value"), window, cx);
        });
        self.hotspot_ssid_input.update(cx, |i, cx| {
            i.set_placeholder(tr(l, "移动热点名称 (SSID)", "行動熱點名稱 (SSID)", "Hotspot name (SSID)"), window, cx);
        });
        self.hotspot_pwd_input.update(cx, |i, cx| {
            i.set_placeholder(tr(l, "8–63 位热点密码", "8–63 位熱點密碼", "8–63 char hotspot password"), window, cx);
        });
        self.slideshow_folder_input.update(cx, |i, cx| {
            i.set_placeholder(tr(l, "输入幻灯片图片文件夹路径", "輸入投影片圖片資料夾路徑", "Enter slideshow image folder path"), window, cx);
        });
        self.change_pwd_input.update(cx, |i, cx| {
            i.set_placeholder(tr(l, "输入新密码（留空则清除密码）", "輸入新密碼（留空則清除密碼）", "New password (blank to clear)"), window, cx);
        });
        self.capture_folder_input.update(cx, |i, cx| {
            i.set_placeholder(tr(l, "录屏保存文件夹路径", "錄影儲存資料夾路徑", "Captures folder path"), window, cx);
        });
        self.defender_excl_input.update(cx, |i, cx| {
            i.set_placeholder(
                tr(l, "输入要排除的目录、文件或进程名（如 C:\\Dev）", "輸入要排除的目錄、檔案或處理程序名", "Folder, file, or process name (e.g. C:\\Dev)"),
                window,
                cx,
            );
        });
        self.save_theme_name_input.update(cx, |i, cx| {
            i.set_placeholder(
                tr(l, "输入自定义主题名称", "輸入自訂佈景主題名稱", "Enter custom theme name"),
                window,
                cx,
            );
        });
    }

    pub fn apply_theme_only(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (d, m) = apply_app_theme_diff(
            &self.config,
            self.win_caps,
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
        window.refresh();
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
        let l = self.lang();
        self.show_whats_new = false;
        self.config.last_seen_version = APP_VERSION.to_string();
        self.save_config_async(cx);
        self.toast_ok(
            tr(
                l,
                "欢迎使用 RustWinSettings！任意位置按 Ctrl+K 可秒搜全部设置",
                "歡迎使用 RustWinSettings！任意位置按 Ctrl+K 可秒搜全部設定",
                "Welcome to RustWinSettings! Press Ctrl+K anywhere to search all settings",
            ),
            cx,
        );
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
            let _ = this.update(cx, |this, cx| {
                let l = this.lang();
                match res {
                    Ok(rel) if rel.is_newer => {
                        let tag = rel.tag.clone();
                        this.update_status = UpdateStatus::Available(rel);
                        this.toast_ok(
                            tr_owned(
                                l,
                                format!("发现新版本 {}，前往「关于与自动更新」可一键热更新", tag),
                                format!("發現新版本 {}，前往「關於與自動更新」可一鍵熱更新", tag),
                                format!("New version {} available — open About & Updates to install", tag),
                            ),
                            cx,
                        );
                    }
                    Ok(rel) => {
                        this.update_status = UpdateStatus::UpToDate(rel.tag.clone());
                        if !silent {
                            this.toast_ok(
                                tr_owned(
                                    l,
                                    format!("当前已是最新版本 ({})", rel.tag),
                                    format!("目前已是最新版本 ({})", rel.tag),
                                    format!("You are up to date ({})", rel.tag),
                                ),
                                cx,
                            );
                        }
                        cx.notify();
                    }
                    Err(e) => {
                        if !silent {
                            this.update_status = UpdateStatus::Error(e.to_string());
                            this.toast_err(
                                tr_owned(
                                    l,
                                    format!("检查更新失败: {}", e),
                                    format!("檢查更新失敗: {}", e),
                                    format!("Update check failed: {}", e),
                                ),
                                cx,
                            );
                        } else {
                            this.update_status = UpdateStatus::Idle;
                        }
                    }
                }
            });
        })
        .detach();
    }

    pub fn start_hot_update(&mut self, release: ReleaseInfo, cx: &mut Context<Self>) {
        let l = self.lang();
        let tag = release.tag.clone();
        self.update_status = UpdateStatus::Downloading {
            label: tr_owned(
                l,
                format!("正在下载 {} 更新包...", tag),
                format!("正在下載 {} 更新包...", tag),
                format!("Downloading {} update package...", tag),
            ),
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
            let _ = this.update(cx, |this, cx| {
                let l = this.lang();
                match res {
                    Ok(()) => {
                        request_force_quit();
                        this.update_status = UpdateStatus::Downloading {
                            label: tr(
                                l,
                                "更新包校验通过，正在自动替换并重启...",
                                "更新包驗證通過，正在自動取代並重新啟動...",
                                "Package verified, replacing and restarting...",
                            )
                            .into(),
                            percent: 100.0,
                        };
                        this.toast_ok(
                            tr(
                                l,
                                "热更新已就绪，软件将在 1 秒后自动重启完成升级！",
                                "熱更新已就緒，軟體將在 1 秒後自動重新啟動完成升級！",
                                "Hot update ready — restarting in 1 second to complete upgrade!",
                            ),
                            cx,
                        );
                    }
                    Err(e) => {
                        this.update_status = UpdateStatus::Error(e.to_string());
                        this.toast_err(
                            tr_owned(
                                l,
                                format!("热更新失败: {}", e),
                                format!("熱更新失敗: {}", e),
                                format!("Hot update failed: {}", e),
                            ),
                            cx,
                        );
                    }
                }
            });
        })
        .detach();
    }

    pub fn start_install_suite_app(&mut self, app: SuiteApp, cx: &mut Context<Self>) {
        let l = self.lang();
        if self.suite_installing.is_some() {
            self.toast_err(
                tr(
                    l,
                    "已有套件正在安装中，请稍候完成",
                    "已有套件正在安裝中，請稍候完成",
                    "Another suite app is currently installing, please wait",
                ),
                cx,
            );
            return;
        }
        self.suite_installing = Some(SuiteInstallProgress {
            app,
            label: tr_owned(
                l,
                format!("正在从 GitHub 获取并下载 {} 最新版...", app.display_name()),
                format!("正在從 GitHub 取得並下載 {} 最新版...", app.display_name()),
                format!("Fetching and downloading latest {} from GitHub...", app.display_name()),
            ),
            percent: 15.0,
        });
        cx.notify();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { install_suite_app(app, |_stage, _dl, _tot| {}) })
                .await;
            let _ = this.update(cx, |this, cx| {
                let l = this.lang();
                this.suite_installing = None;
                this.refresh_suite(cx);
                match res {
                    Ok(msg) => this.toast_ok(msg, cx),
                    Err(e) => this.toast_err(
                        tr_owned(
                            l,
                            format!("安装 {} 失败: {}", app.display_name(), e),
                            format!("安裝 {} 失敗: {}", app.display_name(), e),
                            format!("Failed to install {}: {}", app.display_name(), e),
                        ),
                        cx,
                    ),
                }
            });
        })
        .detach();
    }

    pub fn set_win_i_interception(&mut self, enable: bool, cx: &mut Context<Self>) {
        self.config.intercept_win_i = enable;
        self.save_config_async(cx);
        cx.spawn(async move |this, cx| {
            let (res, st) = cx
                .background_executor()
                .spawn(async move {
                    let r = if enable {
                        integration::start_hotkey_daemon()
                    } else {
                        integration::stop_hotkey_daemon()
                    };
                    (r, integration::query_integration_state())
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                let l = this.lang();
                this.integration = st;
                match res {
                    Ok(()) => this.toast_ok(
                        if enable {
                            tr(l, "已开启 Win + I 快捷键接管", "已開啟 Win + I 快速鍵接管", "Win + I interception enabled")
                        } else {
                            tr(l, "已关闭 Win + I 快捷键接管", "已關閉 Win + I 快速鍵接管", "Win + I interception disabled")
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
        let l = self.lang();
        self.night_light_on = enabled;
        let strength = self.night_light_strength;
        let _ = self
            .fast_tx
            .send(FastWorkerMsg::SetNightLight(enabled, strength));
        self.toast_ok(
            if enabled {
                tr_owned(
                    l,
                    format!("已开启原生夜间护眼模式（滤蓝光 {}%）", strength),
                    format!("已開啟原生夜間護眼模式（濾藍光 {}%）", strength),
                    format!("Night light enabled ({}% warm filter)", strength),
                )
            } else {
                tr(
                    l,
                    "已关闭夜间护眼模式并恢复标准色温",
                    "已關閉夜間護眼模式並恢復標準色溫",
                    "Night light disabled — standard color temperature restored",
                )
                .to_string()
            },
            cx,
        );
    }

    pub fn hydrate_page_if_needed(&mut self, page: NavPage, cx: &mut Context<Self>) {
        match page {
            NavPage::Apps if !self.apps_loaded && !self.apps_loading => {
                self.apps_loading = true;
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
                        this.apps_loaded = true;
                        this.apps_loading = false;
                        cx.notify();
                    });
                })
                .detach();
            }
            NavPage::BluetoothAndDevices if !self.devices_loaded && !self.devices_loading => {
                self.devices_loading = true;
                cx.spawn(async move |this, cx| {
                    let (dev, bt, cams) = cx
                        .background_executor()
                        .spawn(async {
                            (
                                devices::query_devices_state(),
                                devices_ext::scan_bluetooth_devices(false),
                                net_dev_full::query_cameras_and_scanners(),
                            )
                        })
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        this.devices = dev;
                        this.bt_devices = bt;
                        this.devices_extras.cameras_scanners = cams;
                        this.devices_loaded = true;
                        this.devices_loading = false;
                        cx.notify();
                    });
                })
                .detach();
            }
            NavPage::PrivacyAndSecurity if !self.security_extras_loaded => {
                self.security_extras_loaded = true;
                cx.spawn(async move |this, cx| {
                    let ((paths, procs), bl) = cx
                        .background_executor()
                        .spawn(async {
                            (
                                security_update_full::query_defender_exclusions(),
                                security_update_full::query_bitlocker_volumes(),
                            )
                        })
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        this.security_extras.defender_exclusion_paths = paths;
                        this.security_extras.defender_exclusion_procs = procs;
                        this.security_extras.bitlocker_volumes = bl;
                        cx.notify();
                    });
                })
                .detach();
            }
            NavPage::WindowsUpdate if !self.kb_list_loaded => {
                self.kb_list_loaded = true;
                cx.spawn(async move |this, cx| {
                    let (hist, kbs) = cx
                        .background_executor()
                        .spawn(async {
                            (
                                native_pages::query_update_history(),
                                security_update_full::query_installed_kbs(),
                            )
                        })
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        if !this.update_hist_loaded {
                            this.update_history = hist;
                            this.update_hist_loaded = true;
                            this.update_hist_loading = false;
                        }
                        this.update_extras.installed_kbs = kbs;
                        cx.notify();
                    });
                })
                .detach();
            }
            NavPage::NetworkAndInternet if !self.wifi_loaded && !self.wifi_loading => {
                self.wifi_loading = true;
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
                        this.wifi_loaded = true;
                        this.wifi_loading = false;
                        cx.notify();
                    });
                })
                .detach();
            }
            NavPage::Accounts if !self.users_loaded && !self.users_loading => {
                self.users_loading = true;
                cx.spawn(async move |this, cx| {
                    let (users, hello) = cx
                        .background_executor()
                        .spawn(async {
                            (
                                accounts_time::query_local_users(),
                                user_media_full::query_windows_hello_detail(),
                            )
                        })
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        this.local_users = users;
                        this.signin_options.hello_pin_configured = hello.pin_configured;
                        this.hello_detail = hello;
                        this.hello_detail_loaded = true;
                        this.users_loaded = true;
                        this.users_loading = false;
                        cx.notify();
                    });
                })
                .detach();
            }
            NavPage::Accounts if !self.hello_detail_loaded => {
                self.refresh_hello_detail(cx);
            }
            NavPage::Personalization if !self.fonts_loaded && !self.fonts_loading => {
                self.fonts_loading = true;
                cx.spawn(async move |this, cx| {
                    let fonts = cx
                        .background_executor()
                        .spawn(async { native_pages::query_installed_fonts() })
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        this.installed_fonts = fonts;
                        this.fonts_loaded = true;
                        this.fonts_loading = false;
                        cx.notify();
                    });
                })
                .detach();
            }
            NavPage::WindowsUpdate if !self.update_hist_loaded && !self.update_hist_loading => {
                self.update_hist_loading = true;
                cx.spawn(async move |this, cx| {
                    let hist = cx
                        .background_executor()
                        .spawn(async { native_pages::query_update_history() })
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        this.update_history = hist;
                        this.update_hist_loaded = true;
                        this.update_hist_loading = false;
                        cx.notify();
                    });
                })
                .detach();
            }
            _ => {}
        }
    }

    pub fn navigate(&mut self, page: NavPage, cx: &mut Context<Self>) {
        if self.active_page != page {
            self.prev_page = self.active_page;
            self.active_page = page;
            self.nav_anim_epoch = self.nav_anim_epoch.wrapping_add(1);
            let epoch = self.nav_anim_epoch;
            self.nav_anim_active = true;
            self.main_scroll.set_offset(point(px(0.0), px(0.0)));
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(290))
                    .await;
                let _ = this.update(cx, |this, cx| {
                    if this.nav_anim_epoch == epoch {
                        this.nav_anim_active = false;
                        cx.notify();
                    }
                });
            })
            .detach();
        }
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
        let l = self.lang();
        self.toast_ok(
            tr(
                l,
                "已在后台刷新全部系统与套件状态",
                "已在背景重新整理全部系統與套件狀態",
                "Refreshed all system and suite states in background",
            ),
            cx,
        );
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
        let l = self.lang();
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
                tr(l, "已切换 Windows 为深色模式", "已切換 Windows 為深色模式", "Switched Windows to Dark mode")
            } else {
                tr(l, "已切换 Windows 为浅色模式", "已切換 Windows 為淺色模式", "Switched Windows to Light mode")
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
        let l = self.lang();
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
                self.toast_ok(
                    if next {
                        tr(l, "已开启系统代理", "已開啟系統代理", "System proxy enabled")
                    } else {
                        tr(l, "已关闭系统代理", "已關閉系統代理", "System proxy disabled")
                    },
                    cx,
                );
            }
            QuickActionKind::ToggleClassicContextMenu => {
                let next = !self.personalization.classic_context_menu;
                self.personalization.classic_context_menu = next;
                cx.background_executor()
                    .spawn(async move {
                        let _ = personalization::set_classic_context_menu(next);
                    })
                    .detach();
                self.toast_ok(
                    tr(l, "已更新经典右键菜单设置", "已更新傳統右鍵選單設定", "Classic context menu setting updated"),
                    cx,
                );
            }
            QuickActionKind::ToggleMute => {
                let next = !self.audio.muted;
                self.audio.muted = next;
                cx.background_executor()
                    .spawn(async move {
                        let _ = system::set_master_mute(next);
                    })
                    .detach();
                self.toast_ok(
                    if next {
                        tr(l, "系统已静音", "系統已靜音", "System muted")
                    } else {
                        tr(l, "已取消静音", "已取消靜音", "System unmuted")
                    },
                    cx,
                );
            }
            QuickActionKind::ToggleGameMode => {
                let next = !self.advanced.game_mode;
                self.advanced.game_mode = next;
                cx.background_executor()
                    .spawn(async move {
                        let _ = advanced::set_game_mode(next);
                    })
                    .detach();
                self.toast_ok(
                    if next {
                        tr(l, "已开启游戏模式", "已開啟遊戲模式", "Game Mode enabled")
                    } else {
                        tr(l, "已关闭游戏模式", "已關閉遊戲模式", "Game Mode disabled")
                    },
                    cx,
                );
            }
            QuickActionKind::ToggleNightLight => {
                let next = !self.night_light_on;
                self.toggle_night_light(next, cx);
            }
            QuickActionKind::ToggleSmoothTaskbar => {
                self.suite_tab = SuiteTab::Smooth;
                self.navigate(NavPage::ShellSuite, cx);
                self.toast_ok(
                    tr(
                        l,
                        "为防止覆盖自定义配置，请在 Smooth 应用自身设置中调整任务栏选项",
                        "為避免覆蓋自訂設定，請於 Smooth 應用程式自身設定中調整工作列選項",
                        "To protect your custom config, please adjust Smooth taskbar options inside Smooth itself",
                    ),
                    cx,
                );
            }
            QuickActionKind::RestartSmooth => {
                cx.background_executor()
                    .spawn(async {
                        let _ = smooth::restart_smooth();
                    })
                    .detach();
                self.toast_ok(
                    tr(l, "正在重启 Smooth 任务栏", "正在重啟 Smooth 工作列", "Restarting Smooth taskbar"),
                    cx,
                );
            }
            QuickActionKind::LaunchArgus => {
                let _ = argus::launch_argus();
                self.toast_ok(
                    tr(l, "正在启动 Argus 任务管理器", "正在啟動 Argus 工作管理員", "Launching Argus Task Manager"),
                    cx,
                );
            }
            QuickActionKind::LaunchArke => {
                let _ = arke::launch_arke();
                self.toast_ok(
                    tr(l, "正在启动 Arke 资源管理器", "正在啟動 Arke 檔案總管", "Launching Arke File Explorer"),
                    cx,
                );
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

    fn nav_item_y(page: NavPage) -> f32 {
        match page {
            NavPage::Home => 0.0,
            NavPage::System => 38.0,
            NavPage::BluetoothAndDevices => 76.0,
            NavPage::NetworkAndInternet => 114.0,
            NavPage::Personalization => 152.0,
            NavPage::Apps => 190.0,
            NavPage::Accounts => 228.0,
            NavPage::TimeAndLanguage => 266.0,
            NavPage::Gaming => 304.0,
            NavPage::Accessibility => 342.0,
            NavPage::PrivacyAndSecurity => 380.0,
            NavPage::WindowsUpdate => 418.0,
            NavPage::ShellSuite => 473.0,
            NavPage::AppSettings => 511.0,
            NavPage::AboutApp => 549.0,
        }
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
            NavPage::AppSettings => IconName::Settings,
            NavPage::AboutApp => IconName::Sparkles,
        }
    }
}

impl Render for SettingsApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang();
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
                        .child(ghost_icon_button(
                            "tb-sidebar-toggle",
                            IconName::PanelLeft,
                            cx,
                            cx.listener(|this, _, w, cx| {
                                this.config.sidebar_collapsed = !this.config.sidebar_collapsed;
                                this.apply_and_save_config(w, cx);
                            }),
                        ))
                        .child(img(APP_LOGO_PATH).size(px(18.0)))
                        .child(
                            div()
                                .text_xs()
                                .font_semibold()
                                .text_color(cx.theme().foreground)
                                .child(tr(lang, "设置", "設定", "Settings")),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(format!("· v{}", APP_VERSION)),
                        ),
                )
                .child(
                    h_flex()
                        .items_center()
                        .gap_1()
                        .when(has_update, |row| {
                            row.child(primary_action_button(
                                "tb-update-pill",
                                tr(lang, "有新版本", "有新版本", "Update"),
                                Some(IconName::Download),
                                cx,
                                cx.listener(|this, _, _, cx| {
                                    this.navigate(NavPage::AboutApp, cx);
                                }),
                            ))
                        })
                        .child(ghost_icon_button(
                            "tb-refresh",
                            IconName::RefreshCw,
                            cx,
                            cx.listener(|this, _, window, cx| {
                                this.refresh_all(window, cx);
                            }),
                        ))
                        .child(ghost_icon_button(
                            "tb-theme",
                            if is_dark {
                                IconName::Sun
                            } else {
                                IconName::Moon
                            },
                            cx,
                            cx.listener(move |this, _, window, cx| {
                                this.config.theme = if is_dark {
                                    ThemePreference::Light
                                } else {
                                    ThemePreference::Dark
                                };
                                this.apply_and_save_config(window, cx);
                            }),
                        )),
                ),
        );

        let nav_animating = self.nav_anim_active
            && (Self::nav_item_y(self.prev_page) - Self::nav_item_y(self.active_page)).abs() > 0.5;

        let nav_item = |page: NavPage, cx: &mut Context<Self>| {
            let selected = self.active_page == page;
            let settled_selected = selected && !nav_animating;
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
                .flex_shrink_0()
                .w_full()
                .h(px(36.0))
                .px_2p5()
                .rounded(cx.theme().radius)
                .items_center()
                .justify_between()
                .cursor_pointer()
                .when(settled_selected, |d| {
                    d.bg(cx.theme().sidebar_accent)
                        .child(
                            div()
                                .absolute()
                                .left_0()
                                .top(px(8.0))
                                .h(px(20.0))
                                .w(px(3.0))
                                .rounded_full()
                                .bg(cx.theme().primary),
                        )
                })
                .when(selected, |d| {
                    d.text_color(cx.theme().foreground).font_semibold()
                })
                .when(!selected, |d| {
                    d.text_color(cx.theme().sidebar_foreground)
                        .hover(|h| h.bg(cx.theme().sidebar_accent.opacity(0.55)))
                })
                .capture_any_mouse_down(
                    cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                        if ev.button == MouseButton::Left {
                            window.prevent_default();
                            cx.stop_propagation();
                            this.navigate(page, cx);
                        }
                    }),
                )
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
                            el.child(div().text_sm().truncate().child(page.title_loc(lang)))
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

        let from_y = Self::nav_item_y(self.prev_page);
        let to_y = Self::nav_item_y(self.active_page);
        let nav_epoch = self.nav_anim_epoch;
        let nav_radius = cx.theme().radius;

        let nav_slide_pill = if (from_y - to_y).abs() > 0.5 {
            div()
                .absolute()
                .rounded(nav_radius)
                .bg(cx.theme().sidebar_accent)
                .with_animation(
                    SharedString::from(format!("nav-pill-{}", nav_epoch)),
                    Animation::new(Duration::from_millis(280)),
                    move |el, t| {
                        let e = 1.0 - (1.0 - t).powi(3);
                        let squeeze = (t * std::f32::consts::PI).sin();
                        let cur_center = (from_y + 18.0) + ((to_y + 18.0) - (from_y + 18.0)) * e;
                        let cur_h = 36.0 * (1.0 - 0.42 * squeeze);
                        let x_inset = 10.0 * squeeze;
                        el.top(px(cur_center - cur_h * 0.5))
                            .h(px(cur_h))
                            .left(px(x_inset))
                            .right(px(x_inset))
                    },
                )
                .into_any_element()
        } else {
            div()
                .absolute()
                .top(px(to_y))
                .h(px(36.0))
                .left_0()
                .right_0()
                .rounded(nav_radius)
                .bg(cx.theme().sidebar_accent)
                .into_any_element()
        };

        let nav_slide_bar = if (from_y - to_y).abs() > 0.5 {
            div()
                .absolute()
                .left(px(0.0))
                .w(px(3.0))
                .rounded_full()
                .bg(cx.theme().primary)
                .with_animation(
                    SharedString::from(format!("nav-bar-{}", nav_epoch)),
                    Animation::new(Duration::from_millis(280)),
                    move |el, t| {
                        let e = 1.0 - (1.0 - t).powi(3);
                        let squeeze = (t * std::f32::consts::PI).sin();
                        let cur_center = (from_y + 18.0) + ((to_y + 18.0) - (from_y + 18.0)) * e;
                        let bar_h = 20.0 * (1.0 - 0.50 * squeeze);
                        el.top(px(cur_center - bar_h * 0.5)).h(px(bar_h))
                    },
                )
                .into_any_element()
        } else {
            div()
                .absolute()
                .left(px(0.0))
                .top(px(to_y + 8.0))
                .h(px(20.0))
                .w(px(3.0))
                .rounded_full()
                .bg(cx.theme().primary)
                .into_any_element()
        };

        let sidebar_width = if collapsed { px(64.0) } else { px(248.0) };
        let user_initial = self
            .sys_info
            .user_name
            .chars()
            .next()
            .unwrap_or('U')
            .to_uppercase()
            .to_string();

        // Dedicated sidebar search box (placed outside TitleBar drag area so it is 100% clickable!)
        let sidebar_search = h_flex()
            .id("sidebar-search-btn")
            .w_full()
            .h(px(34.0))
            .px_2p5()
            .rounded(cx.theme().radius)
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().group_box)
            .items_center()
            .when(collapsed, |d| d.justify_center())
            .when(!collapsed, |d| d.justify_between())
            .cursor_pointer()
            .hover(|s| s.border_color(cx.theme().primary))
            .capture_any_mouse_down(
                cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                    if ev.button == MouseButton::Left {
                        window.prevent_default();
                        cx.stop_propagation();
                        this.open_palette(window, cx);
                    }
                }),
            )
            .child(
                h_flex()
                    .items_center()
                    .gap_2()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(Icon::new(IconName::Search).xsmall())
                    .when(!collapsed, |d| d.child(tr(lang, "查找设置", "搜尋設定", "Find a setting"))),
            )
            .when(!collapsed, |d| {
                d.child(
                    div()
                        .px_1p5()
                        .py_0p5()
                        .rounded_sm()
                        .bg(cx.theme().muted)
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child("Ctrl K"),
                )
            });

        let sidebar = v_flex()
            .w(sidebar_width)
            .flex_shrink_0()
            .h_full()
            .bg(gpui_kit::transparent_black())
            .p_2p5()
            .pt_1p5()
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
                    .capture_any_mouse_down(
                        cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                            if ev.button == MouseButton::Left {
                                window.prevent_default();
                                cx.stop_propagation();
                                this.navigate(NavPage::Accounts, cx);
                            }
                        }),
                    )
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
            .child(sidebar_search)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_hidden()
                    .child(
                        v_flex()
                            .id("sidebar-scroll")
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.sidebar_scroll)
                            .child(
                                v_flex()
                                    .relative()
                                    .w_full()
                                    .gap(px(2.0))
                                    .when(nav_animating, |v| {
                                        v.child(nav_slide_pill).child(nav_slide_bar)
                                    })
                                    .children(
                                        NavPage::windows_pages().iter().copied().map(|p| nav_item(p, cx)),
                                    )
                                    .child(
                                        div()
                                            .flex_shrink_0()
                                            .h(px(15.0))
                                            .w_full()
                                            .px_2()
                                            .flex()
                                            .items_center()
                                            .child(
                                                div()
                                                    .w_full()
                                                    .h(px(1.0))
                                                    .bg(cx.theme().sidebar_border),
                                            ),
                                    )
                                    .children(
                                        NavPage::suite_and_app_pages()
                                            .iter()
                                            .copied()
                                            .map(|p| nav_item(p, cx)),
                                    ),
                            ),
                    )
                    .child(Scrollbar::vertical(&self.sidebar_scroll)),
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
            NavPage::AppSettings => pages::app_settings::render(self, window, cx),
            NavPage::AboutApp => pages::about_app::render(self, window, cx),
        };

        let page_radius = cx.theme().radius_lg;

        let mut root = v_flex()
            .relative()
            .size_full()
            .bg(cx.theme().sidebar)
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
                if this.active_date_picker.is_some() {
                    this.active_date_picker = None;
                    cx.notify();
                } else if this.active_time_picker.is_some() {
                    this.active_time_picker = None;
                    cx.notify();
                } else if this.active_picker.is_some() {
                    this.active_picker = None;
                    cx.notify();
                } else if this.confirm_action.is_some() {
                    this.confirm_action = None;
                    cx.notify();
                } else if this.show_rename_pc_modal {
                    this.show_rename_pc_modal = false;
                    cx.notify();
                } else if this.show_env_modal {
                    this.show_env_modal = false;
                    cx.notify();
                } else if this.wifi_connect_ssid.is_some() {
                    this.wifi_connect_ssid = None;
                    cx.notify();
                } else if this.net_config_modal.is_some() {
                    this.net_config_modal = None;
                    cx.notify();
                } else if this.default_app_modal.is_some() {
                    this.default_app_modal = None;
                    cx.notify();
                } else if this.change_pwd_user.is_some() {
                    this.change_pwd_user = None;
                    cx.notify();
                } else if this.show_create_user_modal {
                    this.show_create_user_modal = false;
                    cx.notify();
                } else if this.palette_open {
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
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .pr_2p5()
                            .pb_2p5()
                            .pt_0p5()
                            .child(
                                div()
                                    .relative()
                                    .size_full()
                                    .rounded(page_radius)
                                    .border_1()
                                    .border_color(cx.theme().border)
                                    .bg(cx.theme().background)
                                    .shadow_sm()
                                    .overflow_hidden()
                                    .child(
                                        div()
                                            .id("main-scroll-canvas")
                                            .size_full()
                                            .overflow_y_scroll()
                                            .track_scroll(&self.main_scroll)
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
                                    )
                                    .child(Scrollbar::vertical(&self.main_scroll))
                                    .when(
                                        self.uninstall_progress.is_some()
                                            || self.optional_feature_busy.is_some(),
                                        |panel| {
                                            let mut stack = v_flex()
                                                .id("floating-task-overlay")
                                                .absolute()
                                                .bottom_5()
                                                .left_6()
                                                .w(px(460.0))
                                                .max_w(px(520.0))
                                                .gap_2p5()
                                                .occlude()
                                                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                                    cx.stop_propagation();
                                                });
                                            if let Some((title, desc, pct)) =
                                                self.uninstall_progress.as_ref()
                                            {
                                                stack = stack.child(floating_progress_card(
                                                    title.clone(),
                                                    desc.clone(),
                                                    *pct,
                                                    cx,
                                                ));
                                            }
                                            if let Some(nm) = self.optional_feature_busy.as_ref() {
                                                stack = stack.child(floating_progress_card(
                                                    tr_owned(
                                                        lang,
                                                        format!("正在配置 Windows 可选功能「{}」", nm),
                                                        format!("正在設定 Windows 選用功能「{}」", nm),
                                                        format!("Configuring optional feature \"{}\"", nm),
                                                    ),
                                                    tr(
                                                        lang,
                                                        "DISM 正在后台静默下载或移除组件，请耐心等待...",
                                                        "DISM 正在背景靜默下載或移除元件，請耐心等候...",
                                                        "DISM is silently configuring the capability in background...",
                                                    ),
                                                    55.0,
                                                    cx,
                                                ));
                                            }
                                            panel.child(stack)
                                        },
                                    ),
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
                    .id("toast-banner")
                    .absolute()
                    .bottom_5()
                    .right_6()
                    .max_w(px(520.0))
                    .pl_4()
                    .pr_2p5()
                    .py_2p5()
                    .rounded(cx.theme().radius)
                    .border_1()
                    .border_color(border_col)
                    .bg(cx.theme().popover)
                    .shadow_lg()
                    .occlude()
                    .items_center()
                    .gap_2p5()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_xs()
                            .text_color(cx.theme().foreground)
                            .child(msg),
                    )
                    .child(
                        h_flex()
                            .id("toast-close-hit")
                            .size(px(26.0))
                            .flex_shrink_0()
                            .rounded(cx.theme().radius)
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|h| h.bg(cx.theme().muted))
                            .capture_any_mouse_down(cx.listener(
                                |this, ev: &MouseDownEvent, window, cx| {
                                    if ev.button == MouseButton::Left {
                                        window.prevent_default();
                                        cx.stop_propagation();
                                        this.toast_epoch = this.toast_epoch.wrapping_add(1);
                                        this.status_message = None;
                                        cx.notify();
                                    }
                                },
                            ))
                            .child(
                                Icon::new(IconName::X)
                                    .xsmall()
                                    .text_color(cx.theme().muted_foreground),
                            ),
                    ),
            );
        }

        if self.palette_open {
            root = root.child(render_command_palette(self, window, cx));
        }
        if let Some(picker) = self.active_picker.clone() {
            root = root.child(render_picker_modal(self, &picker, window, cx));
        }
        if let Some(dp) = self.active_date_picker.clone() {
            root = root.child(render_date_picker_modal(self, &dp, window, cx));
        }
        if let Some(tp) = self.active_time_picker.clone() {
            root = root.child(render_time_picker_modal(self, &tp, window, cx));
        }
        if self.show_create_user_modal {
            root = root.child(render_create_user_modal(self, window, cx));
        }
        if self.show_rename_pc_modal {
            root = root.child(render_rename_pc_modal(self, window, cx));
        }
        if self.show_env_modal {
            root = root.child(render_env_vars_modal(self, window, cx));
        }
        if let Some(ssid) = self.wifi_connect_ssid.clone() {
            root = root.child(render_wifi_connect_modal(self, &ssid, window, cx));
        }
        if self.net_config_modal.is_some() {
            root = root.child(render_net_config_modal(self, window, cx));
        }
        if self.default_app_modal.is_some() {
            root = root.child(render_default_app_modal(self, window, cx));
        }
        if let Some(uname) = self.change_pwd_user.clone() {
            root = root.child(render_change_pwd_modal(self, &uname, window, cx));
        }
        if self.fp_enroll_modal.is_some() {
            root = root.child(render_fp_enroll_modal(self, window, cx));
        }
        if let Some(act) = self.confirm_action.clone() {
            root = root.child(render_confirm_modal(self, &act, window, cx));
        }
        if self.show_onboarding {
            root = root.child(render_onboarding(self, window, cx));
        } else if self.show_whats_new {
            root = root.child(render_whats_new(self, window, cx));
        }

        root
    }
}

#[cfg(test)]
mod tests {
    use super::SettingsApp;
    use rws_core::NavPage;

    #[::core::prelude::v1::test]
    fn sidebar_nav_item_y_matches_fixed_36px_rows_and_15px_divider() {
        let win_pages = NavPage::windows_pages();
        assert_eq!(win_pages.len(), 12);
        for (i, &p) in win_pages.iter().enumerate() {
            assert_eq!(SettingsApp::nav_item_y(p), (i as f32) * 38.0);
        }
        // 12 * 36px + 11 * 2px = 454px; + 2px gap + 15px divider + 2px gap = 473.0
        assert_eq!(SettingsApp::nav_item_y(NavPage::ShellSuite), 473.0);
        assert_eq!(SettingsApp::nav_item_y(NavPage::AppSettings), 511.0);
        assert_eq!(SettingsApp::nav_item_y(NavPage::AboutApp), 549.0);
    }
}
