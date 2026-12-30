use crate::app::{PersonalizationTab, SettingsApp, SuiteTab, SystemTab, UpdateStatus};
use crate::assets::APP_LOGO_PATH;
use crate::theme_engine::category_color;
use crate::ui::{
    bento_tile, card, link_row, page_header, progress_bar, section_title, status_pill,
    switch_row_icon,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, Sizable as _, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::{APP_VERSION, NavPage, QuickActionKind};

pub fn render(
    app: &mut SettingsApp,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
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
            .on_click(cx.listener(move |this, _, _, cx| {
                this.suite_tab = tab;
                this.navigate(NavPage::ShellSuite, cx);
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
                            "运行中"
                        } else if installed {
                            "已安装"
                        } else {
                            "可一键安装"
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
                        "未启动".into()
                    } else {
                        "点击前往安装".into()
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
                                        "Win+I 已接管"
                                    } else {
                                        "原生模式"
                                    },
                                    app.integration.hotkey_daemon_running,
                                    cx,
                                ))
                                .when_some(update_tag, |row, tag| {
                                    row.child(status_pill(format!("发现 {}", tag), true, cx))
                                }),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(format!(
                                    "{} · {} · 已连续运行 {} 小时 {} 分钟 · v{}",
                                    sys.os_name,
                                    sys.os_build,
                                    sys.uptime_hours,
                                    sys.uptime_minutes,
                                    APP_VERSION
                                )),
                        ),
                ),
        )
        .child(
            h_flex()
                .gap_2()
                .child(
                    Button::new("home-appearance")
                        .secondary()
                        .small()
                        .icon(IconName::Sparkles)
                        .label("圆角与外观")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.personalization_tab = PersonalizationTab::AppAppearance;
                            this.navigate(NavPage::Personalization, cx);
                        })),
                )
                .child(
                    Button::new("home-cmdk")
                        .primary()
                        .small()
                        .icon(IconName::Search)
                        .label("秒搜 (Ctrl+K)")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_palette(window, cx);
                        })),
                ),
        );

    v_flex()
        .w_full()
        .child(page_header(
            "主页",
            "极速无广告、全原生重构的 Windows 11 快捷控制中心",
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
                    "处理器",
                    sys.cpu_name.clone(),
                    format!("{} 块活动显示器", app.displays.len()),
                    cx,
                ))
                .child(bento_tile(
                    IconName::Zap,
                    category_color(NavPage::Gaming),
                    "内存与音频",
                    ram_val,
                    format!(
                        "主音量 {}%{}",
                        app.audio.volume_percent,
                        if app.audio.muted { " (已静音)" } else { "" }
                    ),
                    cx,
                ))
                .child(
                    bento_tile(
                        IconName::HardDrive,
                        category_color(NavPage::WindowsUpdate),
                        "系统盘空间",
                        primary_drive
                            .as_ref()
                            .map(|d| format!("{} 可用 {:.1} GB", d.letter, d.free_gb))
                            .unwrap_or_else(|| "正在读取...".into()),
                        primary_drive
                            .as_ref()
                            .map(|d| format!("总计 {:.0} GB · 已用 {:.0}%", d.total_gb, d.used_percent))
                            .unwrap_or_default(),
                        cx,
                    )
                    .when_some(primary_drive, |el, d| {
                        el.child(progress_bar(d.used_percent, cx))
                    }),
                ),
        )
        .child(section_title("RUST 桌面三件套状态（支持一键安装与深度管理）", cx))
        .child(
            h_flex()
                .w_full()
                .gap_3()
                .child(suite_card(
                    "hm-argus",
                    "Argus",
                    "GPUI 任务管理器",
                    app.argus.installed,
                    app.argus.process.running,
                    app.argus.process.total_mem_mb,
                    if app.argus.replaces_taskmgr {
                        "已接管 TaskMgr".into()
                    } else if app.argus.installed {
                        "独立运行".into()
                    } else {
                        "未安装".into()
                    },
                    SuiteTab::Argus,
                    cx,
                ))
                .child(suite_card(
                    "hm-arke",
                    "Arke",
                    "GPUI 资源管理器",
                    app.arke.installed,
                    app.arke.process.running,
                    app.arke.process.total_mem_mb,
                    if app.arke.config.open_folders_in_arke {
                        "已接管 Explorer".into()
                    } else if app.arke.installed {
                        "独立运行".into()
                    } else {
                        "未安装".into()
                    },
                    SuiteTab::Arke,
                    cx,
                ))
                .child(suite_card(
                    "hm-smooth",
                    "Smooth",
                    "原生任务栏壳层",
                    app.smooth.installed,
                    app.smooth.process.running,
                    app.smooth.process.total_mem_mb,
                    if !app.smooth.config.tool_settings.is_empty() {
                        "已接入本设置".into()
                    } else if app.smooth.installed {
                        "已安装".into()
                    } else {
                        "绿色版一键部署".into()
                    },
                    SuiteTab::Smooth,
                    cx,
                )),
        )
        .child(section_title("常用快捷开关（零阻塞实时响应）", cx))
        .child(
            card(cx)
                .child(switch_row_icon(
                    "hm-dark",
                    den,
                    IconName::Moon,
                    "深色模式（Windows 系统 + 应用）",
                    "乐观刷新零卡顿，异步同步 Windows 注册表",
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
                    "夜间护眼模式（原生 Gamma 色温调节）",
                    format!("当前滤蓝光暖色强度：{}%", app.night_light_strength),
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
                    "系统代理",
                    if app.network.proxy_server.is_empty() {
                        "未配置代理服务器".into()
                    } else {
                        format!("当前服务器：{}", app.network.proxy_server)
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
                    "系统静音",
                    format!("主音量 {}%", app.audio.volume_percent),
                    app.audio.muted,
                    false,
                    cx,
                    cx.listener(|this, _, window, cx| {
                        this.execute_quick_action(QuickActionKind::ToggleMute, window, cx);
                    }),
                ))
                .child(switch_row_icon(
                    "hm-classic-menu",
                    den,
                    IconName::Layers,
                    "Windows 11 经典完整右键菜单",
                    "直接显示全部右键项，告别二次折叠",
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
                )),
        )
        .child(section_title("推荐直达", cx))
        .child(
            card(cx)
                .child(link_row(
                    "hm-go-sound",
                    IconName::Volume2,
                    "显示分辨率、声音合成器与电源计划",
                    "直接切换屏幕刷新率、默认播放设备与每应用独立音量",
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
                    "替换 Windows 自带设置 & 一键安装 Rust 三件套",
                    "接管 Win + I、ms-settings: 协议，并下载部署 Argus / Arke / Smooth",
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
                    format!("关于 RustWinSettings v{} 与在线热更新", APP_VERSION),
                    "检查 GitHub 最新版本、查看更新日志或重温首次引导",
                    true,
                    cx,
                    cx.listener(|this, _, _, cx| {
                        this.navigate(NavPage::AboutApp, cx);
                    }),
                )),
        )
        .into_any_element()
}
