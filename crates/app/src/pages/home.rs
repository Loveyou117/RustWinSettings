use crate::app::{AppSettingsTab, SettingsApp, SuiteTab, SystemTab, UpdateStatus};
use crate::assets::APP_LOGO_PATH;
use crate::theme_engine::category_color;
use crate::ui::{
    bento_tile, card, link_row, page_header, primary_action_button, progress_bar, section_title,
    status_pill, subtle_action_button, switch_row_icon,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::{APP_VERSION, NavPage, QuickActionKind, tr, tr_owned};

pub fn render(
    app: &mut SettingsApp,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let lang = app.lang();
    let sys = &app.sys_info;
    let den = app.config.density;
    let primary_drive = app.drives.first().cloned();
    let ram_val = format!(
        "{:.1} / {:.1} GB ({}%)",
        sys.used_ram_gb, sys.total_ram_gb, sys.ram_load_percent
    );
    let update_tag = match &app.update_status {
        UpdateStatus::Available(rel) => Some(rel.tag.clone()),
        _ => None,
    };

    let suite_card = |id: &'static str,
                      name: &'static str,
                      role: &'static str,
                      installed: bool,
                      running: bool,
                      mem_mb: f64,
                      badge: String,
                      tab: SuiteTab,
                      cx: &mut Context<SettingsApp>| {
        v_flex()
            .id(id)
            .flex_1()
            .min_w_0()
            .p_3p5()
            .rounded(cx.theme().radius_lg)
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().group_box)
            .shadow_xs()
            .gap_1p5()
            .cursor_pointer()
            .hover(|s| s.border_color(cx.theme().primary))
            .capture_any_mouse_down(cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                if ev.button == MouseButton::Left {
                    window.prevent_default();
                    cx.stop_propagation();
                    this.suite_tab = tab;
                    this.navigate(NavPage::ShellSuite, cx);
                }
            }))
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_sm()
                            .font_semibold()
                            .text_color(cx.theme().foreground)
                            .child(name),
                    )
                    .child(status_pill(
                        if running {
                            tr(lang, "运行中", "執行中", "Running")
                        } else if installed {
                            tr(lang, "已安装", "已安裝", "Installed")
                        } else {
                            tr(lang, "未安装", "未安裝", "Not installed")
                        },
                        running,
                        cx,
                    )),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(role),
            )
            .child(
                h_flex()
                    .pt_1()
                    .justify_between()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(if running {
                        format!("{:.1} MB", mem_mb)
                    } else if installed {
                        tr(lang, "未启动", "未啟動", "Stopped").into()
                    } else {
                        tr(lang, "点击前往安装", "點擊前往安裝", "Click to install").into()
                    })
                    .child(badge),
            )
    };

    let hero = h_flex()
        .w_full()
        .p_5()
        .mb_4()
        .rounded(cx.theme().radius_lg)
        .border_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().group_box)
        .shadow_xs()
        .items_center()
        .justify_between()
        .gap_4()
        .child(
            h_flex()
                .items_center()
                .gap_4()
                .child(
                    div()
                        .size(px(56.0))
                        .rounded(cx.theme().radius_lg)
                        .bg(cx.theme().primary.opacity(0.12))
                        .border_1()
                        .border_color(cx.theme().primary.opacity(0.28))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(img(APP_LOGO_PATH).size(px(40.0))),
                )
                .child(
                    v_flex()
                        .gap_1()
                        .child(
                            h_flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .text_lg()
                                        .font_semibold()
                                        .text_color(cx.theme().foreground)
                                        .child(sys.computer_name.clone()),
                                )
                                .child(status_pill(
                                    if app.integration.hotkey_daemon_running {
                                        tr(lang, "已接管 Win+I", "已接管 Win+I", "Win+I Active")
                                    } else {
                                        tr(lang, "标准模式", "標準模式", "Standard")
                                    },
                                    app.integration.hotkey_daemon_running,
                                    cx,
                                ))
                                .when_some(update_tag, |row, tag| {
                                    row.child(status_pill(
                                        tr_owned(
                                            lang,
                                            format!("发现 {}", tag),
                                            format!("發現 {}", tag),
                                            format!("New {}", tag),
                                        ),
                                        true,
                                        cx,
                                    ))
                                }),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(tr_owned(
                                    lang,
                                    format!(
                                        "{} · {} · 已连续运行 {} 小时 {} 分钟 · v{}",
                                        sys.os_name,
                                        sys.os_build,
                                        sys.uptime_hours,
                                        sys.uptime_minutes,
                                        APP_VERSION
                                    ),
                                    format!(
                                        "{} · {} · 已連續執行 {} 小時 {} 分鐘 · v{}",
                                        sys.os_name,
                                        sys.os_build,
                                        sys.uptime_hours,
                                        sys.uptime_minutes,
                                        APP_VERSION
                                    ),
                                    format!(
                                        "{} · {} · Uptime {}h {}m · v{}",
                                        sys.os_name,
                                        sys.os_build,
                                        sys.uptime_hours,
                                        sys.uptime_minutes,
                                        APP_VERSION
                                    ),
                                )),
                        ),
                ),
        )
        .child(
            h_flex()
                .gap_2()
                .child(subtle_action_button(
                    "home-appearance",
                    tr(lang, "软件设置", "軟體設定", "App Settings"),
                    Some(IconName::Settings),
                    cx,
                    cx.listener(|this, _, _, cx| {
                        this.app_settings_tab = AppSettingsTab::Appearance;
                        this.navigate(NavPage::AppSettings, cx);
                    }),
                ))
                .child(primary_action_button(
                    "home-cmdk",
                    tr(lang, "全局搜索", "全域搜尋", "Search All"),
                    Some(IconName::Search),
                    cx,
                    cx.listener(|this, _, window, cx| {
                        this.open_palette(window, cx);
                    }),
                )),
        );

    v_flex()
        .w_full()
        .child(page_header(
            NavPage::Home.title_loc(lang),
            NavPage::Home.subtitle_loc(lang),
            None,
            cx,
        ))
        .child(hero)
        .child(
            h_flex()
                .w_full()
                .gap_3()
                .child(bento_tile(
                    IconName::Cpu,
                    category_color(NavPage::System),
                    tr(lang, "处理器", "處理器", "Processor"),
                    sys.cpu_name.clone(),
                    tr_owned(
                        lang,
                        format!("{} 台活动显示器", app.displays.len()),
                        format!("{} 部作用中顯示器", app.displays.len()),
                        format!("{} active display(s)", app.displays.len()),
                    ),
                    cx,
                ))
                .child(bento_tile(
                    IconName::Zap,
                    category_color(NavPage::Gaming),
                    tr(lang, "内存与音频", "記憶體與音訊", "Memory & Audio"),
                    ram_val,
                    tr_owned(
                        lang,
                        format!("主音量 {}%{}", app.audio.volume_percent, if app.audio.muted { "（已静音）" } else { "" }),
                        format!("主音量 {}%{}", app.audio.volume_percent, if app.audio.muted { "（已靜音）" } else { "" }),
                        format!("Volume {}%{}", app.audio.volume_percent, if app.audio.muted { " (Muted)" } else { "" }),
                    ),
                    cx,
                ))
                .child(
                    bento_tile(
                        IconName::HardDrive,
                        category_color(NavPage::WindowsUpdate),
                        tr(lang, "系统盘空间", "系統磁碟空間", "System Drive"),
                        primary_drive
                            .as_ref()
                            .map(|d| {
                                tr_owned(
                                    lang,
                                    format!("{} 可用 {:.1} GB", d.letter, d.free_gb),
                                    format!("{} 可用 {:.1} GB", d.letter, d.free_gb),
                                    format!("{} {:.1} GB free", d.letter, d.free_gb),
                                )
                            })
                            .unwrap_or_else(|| tr(lang, "正在读取...", "正在讀取...", "Loading...").into()),
                        primary_drive
                            .as_ref()
                            .map(|d| {
                                tr_owned(
                                    lang,
                                    format!("总计 {:.0} GB · 已用 {:.0}%", d.total_gb, d.used_percent),
                                    format!("總計 {:.0} GB · 已用 {:.0}%", d.total_gb, d.used_percent),
                                    format!("{:.0} GB total · {:.0}% used", d.total_gb, d.used_percent),
                                )
                            })
                            .unwrap_or_default(),
                        cx,
                    )
                    .when_some(primary_drive, |el, d| {
                        el.child(progress_bar(d.used_percent, cx))
                    }),
                ),
        )
        .child(section_title(tr(lang, "桌面组件套件", "桌面元件套件", "Desktop Suite"), cx))
        .child(
            h_flex()
                .w_full()
                .gap_3()
                .child(suite_card(
                    "hm-argus",
                    "Argus",
                    tr(lang, "任务管理器", "工作管理員", "Task Manager"),
                    app.argus.installed,
                    app.argus.process.running,
                    app.argus.process.total_mem_mb,
                    if app.argus.replaces_taskmgr {
                        tr(lang, "已接管任务管理器", "已接管工作管理員", "Default TaskMgr").into()
                    } else if app.argus.installed {
                        tr(lang, "独立运行", "獨立執行", "Standalone").into()
                    } else {
                        tr(lang, "可一键安装", "可一鍵安裝", "1-Click Install").into()
                    },
                    SuiteTab::Argus,
                    cx,
                ))
                .child(suite_card(
                    "hm-arke",
                    "Arke",
                    tr(lang, "文件资源管理器", "檔案總管", "File Explorer"),
                    app.arke.installed,
                    app.arke.process.running,
                    app.arke.process.total_mem_mb,
                    if app.arke.config.open_folders_in_arke {
                        tr(lang, "已接管资源管理器", "已接管檔案總管", "Default Explorer").into()
                    } else if app.arke.installed {
                        tr(lang, "独立运行", "獨立執行", "Standalone").into()
                    } else {
                        tr(lang, "可一键安装", "可一鍵安裝", "1-Click Install").into()
                    },
                    SuiteTab::Arke,
                    cx,
                ))
                .child(suite_card(
                    "hm-smooth",
                    "Smooth",
                    tr(lang, "任务栏组件", "工作列元件", "Taskbar"),
                    app.smooth.installed,
                    app.smooth.process.running,
                    app.smooth.process.total_mem_mb,
                    if !app.smooth.config.tool_settings.is_empty() {
                        tr(lang, "已关联本设置", "已關聯本設定", "Linked").into()
                    } else if app.smooth.installed {
                        tr(lang, "已安装", "已安裝", "Installed").into()
                    } else {
                        tr(lang, "可一键部署", "可一鍵部署", "1-Click Deploy").into()
                    },
                    SuiteTab::Smooth,
                    cx,
                )),
        )
        .child(section_title(tr(lang, "常用快捷设置", "常用快捷設定", "Quick Settings"), cx))
        .child(
            card(cx)
                .child(switch_row_icon(
                    "hm-dark",
                    den,
                    IconName::Moon,
                    tr(lang, "深色模式", "深色模式", "Dark mode"),
                    tr(
                        lang,
                        "同步切换 Windows 系统与应用深色主题",
                        "同步切換 Windows 系統與應用程式深色佈景主題",
                        "Toggle dark theme across Windows and apps",
                    ),
                    app.personalization.apps_dark_mode,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, window, cx| {
                        this.toggle_ui_and_windows_dark(*checked, window, cx);
                    }),
                ))
                .child(switch_row_icon(
                    "hm-nightlight",
                    den,
                    IconName::Sun,
                    tr(lang, "夜间模式", "夜間光線", "Night light"),
                    tr_owned(
                        lang,
                        format!("当前色温过滤强度：{}%", app.night_light_strength),
                        format!("目前色溫過濾強度：{}%", app.night_light_strength),
                        format!("Current warm filter strength: {}%", app.night_light_strength),
                    ),
                    app.night_light_on,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        this.toggle_night_light(*checked, cx);
                    }),
                ))
                .child(switch_row_icon(
                    "hm-proxy",
                    den,
                    IconName::Globe,
                    tr(lang, "系统代理", "系統 Proxy", "System proxy"),
                    if app.network.proxy_server.is_empty() {
                        tr(lang, "未配置代理服务器", "未設定 Proxy 伺服器", "No proxy server configured").into()
                    } else {
                        tr_owned(
                            lang,
                            format!("当前服务器：{}", app.network.proxy_server),
                            format!("目前伺服器：{}", app.network.proxy_server),
                            format!("Current server: {}", app.network.proxy_server),
                        )
                    },
                    app.network.proxy_enabled,
                    false,
                    cx,
                    cx.listener(|this, _, window, cx| {
                        this.execute_quick_action(QuickActionKind::ToggleProxy, window, cx);
                    }),
                ))
                .child(switch_row_icon(
                    "hm-mute",
                    den,
                    if app.audio.muted {
                        IconName::VolumeX
                    } else {
                        IconName::Volume2
                    },
                    tr(lang, "系统静音", "系統靜音", "System mute"),
                    tr_owned(
                        lang,
                        format!("主音量 {}%", app.audio.volume_percent),
                        format!("主音量 {}%", app.audio.volume_percent),
                        format!("Master volume {}%", app.audio.volume_percent),
                    ),
                    app.audio.muted,
                    !app.win_caps.supports_modern_ctx_menu,
                    cx,
                    cx.listener(|this, _, window, cx| {
                        this.execute_quick_action(QuickActionKind::ToggleMute, window, cx);
                    }),
                ))
                .when(app.win_caps.supports_modern_ctx_menu, |c| {
                    c.child(switch_row_icon(
                        "hm-classic-menu",
                        den,
                        IconName::Layers,
                        tr(lang, "经典右键菜单", "經典右鍵選單", "Classic right-click menu"),
                        tr(
                            lang,
                            "直接显示完整右键菜单项，无需二次展开",
                            "直接顯示完整右鍵選單項目，無須二次展開",
                            "Show full context menu directly without clicking Show more options",
                        ),
                        app.personalization.classic_context_menu,
                        true,
                        cx,
                        cx.listener(|this, _, window, cx| {
                            this.execute_quick_action(
                                QuickActionKind::ToggleClassicContextMenu,
                                window,
                                cx,
                            );
                        }),
                    ))
                }),
        )
        .child(section_title(tr(lang, "推荐设置", "推薦設定", "Recommended"), cx))
        .child(
            card(cx)
                .child(link_row(
                    "hm-go-sound",
                    IconName::Volume2,
                    tr(lang, "显示、声音与电源", "顯示器、音效與電源", "Display, Sound & Power"),
                    tr(
                        lang,
                        "调整屏幕分辨率与刷新率、音频输出设备与应用音量",
                        "調整螢幕解析度與更新率、音訊輸出裝置與應用程式音量",
                        "Adjust resolution, refresh rate, output devices, and per-app volume",
                    ),
                    false,
                    cx,
                    cx.listener(|this, _, _, cx| {
                        this.system_tab = SystemTab::Display;
                        this.navigate(NavPage::System, cx);
                    }),
                ))
                .child(link_row(
                    "hm-go-takeover",
                    IconName::Blocks,
                    tr(lang, "系统接管与桌面套件", "系統接管與桌面套件", "System Takeover & Desktop Suite"),
                    tr(
                        lang,
                        "管理 Win + I 快捷键接管并安装或配置 Argus、Arke、Smooth",
                        "管理 Win + I 快捷鍵接管並安裝或設定 Argus、Arke、Smooth",
                        "Manage Win + I takeover and install or tune Argus, Arke, and Smooth",
                    ),
                    false,
                    cx,
                    cx.listener(|this, _, _, cx| {
                        this.suite_tab = SuiteTab::Takeover;
                        this.navigate(NavPage::ShellSuite, cx);
                    }),
                ))
                .child(link_row(
                    "hm-go-about",
                    IconName::Sparkles,
                    tr_owned(
                        lang,
                        format!("关于与软件更新（v{}）", APP_VERSION),
                        format!("關於與軟體更新（v{}）", APP_VERSION),
                        format!("About & Updates (v{})", APP_VERSION),
                    ),
                    tr(
                        lang,
                        "检查新版本更新、查看更新日志或重新运行初始引导",
                        "檢查新版本更新、檢視更新記錄或重新執行初始引導",
                        "Check for updates, view changelog, or re-run the setup wizard",
                    ),
                    true,
                    cx,
                    cx.listener(|this, _, _, cx| {
                        this.navigate(NavPage::AboutApp, cx);
                    }),
                )),
        )
        .into_any_element()
}
