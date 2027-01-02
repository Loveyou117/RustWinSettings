use crate::app::SettingsApp;
use crate::assets::APP_LOGO_PATH;
use crate::theme_engine::accent_hsla;
use crate::ui::{
    SLIDER_W, card, color_swatch, primary_action_button, segmented_options, setting_row,
    subtle_action_button, switch_row,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::component::slider::Slider;
use gpui_kit::component::{ActiveTheme, Icon, Sizable as _, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::{
    AccentPreset, DarkShade, Density, MaterialStyle, ThemePreference, TintLevel, tr, tr_owned,
};
use rws_win_api::{integration, tray};

pub fn render_onboarding(
    app: &mut SettingsApp,
    window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let lang = app.lang();
    let step = app.onboarding_step;
    let total_steps = 4usize;
    let modal_r = px(app.config.modal_radius_px());

    let step_tab = |idx: usize, title: &'static str, cx: &mut Context<SettingsApp>| {
        let active = idx == step;
        let done = idx < step;
        h_flex()
            .id(SharedString::from(format!("ob-step-{}", idx)))
            .flex_1()
            .px_2p5()
            .py_1p5()
            .rounded(cx.theme().radius)
            .items_center()
            .justify_center()
            .gap_1p5()
            .cursor_pointer()
            .when(active, |d| {
                d.bg(cx.theme().primary.opacity(0.14))
                    .border_1()
                    .border_color(cx.theme().primary.opacity(0.45))
            })
            .when(!active, |d| {
                d.hover(|h| h.bg(cx.theme().sidebar_accent))
            })
            .capture_any_mouse_down(cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                if ev.button == MouseButton::Left {
                    window.prevent_default();
                    cx.stop_propagation();
                    this.onboarding_step = idx;
                    cx.notify();
                }
            }))
            .child(
                div()
                    .size(px(18.0))
                    .rounded_full()
                    .bg(if active {
                        cx.theme().primary
                    } else if done {
                        cx.theme().success
                    } else {
                        cx.theme().muted
                    })
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .font_semibold()
                    .text_color(if active || done {
                        gpui_kit::white()
                    } else {
                        cx.theme().muted_foreground
                    })
                    .child(if done { "✓".into() } else { format!("{}", idx + 1) }),
            )
            .child(
                div()
                    .text_xs()
                    .font_medium()
                    .text_color(if active {
                        cx.theme().foreground
                    } else {
                        cx.theme().muted_foreground
                    })
                    .child(title),
            )
    };

    let body: Div = match step {
        0 => render_step_welcome(app, cx),
        1 => render_step_appearance(app, window, cx),
        2 => render_step_integration(app, cx),
        _ => render_step_finish(app, cx),
    };

    div()
        .id("onboarding-backdrop")
        .absolute()
        .inset_0()
        .bg(gpui_kit::black().opacity(0.52))
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
        .flex()
        .items_center()
        .justify_center()
        .p_6()
        .child(
            v_flex()
                .id("onboarding-modal")
                .w(px(720.0))
                .max_h(px(660.0))
                .rounded(modal_r)
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().popover)
                .shadow_2xl()
                .overflow_hidden()
                .child(
                    h_flex()
                        .px_6()
                        .py_4()
                        .border_b_1()
                        .border_color(cx.theme().border)
                        .items_center()
                        .justify_between()
                        .child(
                            h_flex()
                                .items_center()
                                .gap_3()
                                .child(img(APP_LOGO_PATH).size(px(34.0)))
                                .child(
                                    v_flex()
                                        .child(
                                            div()
                                                .text_base()
                                                .font_semibold()
                                                .text_color(cx.theme().foreground)
                                                .child(tr(
                                                    lang,
                                                    "欢迎使用 RustWinSettings",
                                                    "歡迎使用 RustWinSettings",
                                                    "Welcome to RustWinSettings",
                                                )),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(cx.theme().muted_foreground)
                                                .child(tr(
                                                    lang,
                                                    "快速完成外观、系统接管与更新偏好配置",
                                                    "快速完成外觀、系統接管與更新偏好設定",
                                                    "Quickly set up appearance, system takeover, and update preferences",
                                                )),
                                        ),
                                ),
                        )
                        .child(subtle_action_button(
                            "ob-skip",
                            tr(lang, "跳过引导", "略過引導", "Skip"),
                            None,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                this.finish_onboarding(cx);
                            }),
                        )),
                )
                .child(
                    h_flex()
                        .px_6()
                        .py_2p5()
                        .gap_2()
                        .border_b_1()
                        .border_color(cx.theme().border)
                        .child(step_tab(0, tr(lang, "功能概览", "功能概覽", "Overview"), cx))
                        .child(step_tab(1, tr(lang, "软件外观", "軟體外觀", "Appearance"), cx))
                        .child(step_tab(2, tr(lang, "接管与联动", "接管與聯動", "Integration"), cx))
                        .child(step_tab(3, tr(lang, "完成配置", "完成設定", "Finish"), cx)),
                )
                .child(
                    div()
                        .relative()
                        .h(px(460.0))
                        .w_full()
                        .overflow_hidden()
                        .child(
                            v_flex()
                                .id("onboarding-body-scroll")
                                .size_full()
                                .px_6()
                                .py_5()
                                .overflow_y_scroll()
                                .track_scroll(&app.onboarding_scroll)
                                .child(body),
                        )
                        .child(Scrollbar::vertical(&app.onboarding_scroll)),
                )
                .child(
                    h_flex()
                        .px_6()
                        .py_4()
                        .border_t_1()
                        .border_color(cx.theme().border)
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(tr(
                                    lang,
                                    "所有选项均可随时在「软件设置」与「关于与更新」中修改",
                                    "所有選項均可隨時在「軟體設定」與「關於與更新」中修改",
                                    "All preferences can be changed anytime in App Settings & About",
                                )),
                        )
                        .child(
                            h_flex()
                                .gap_2()
                                .when(step > 0, |row| {
                                    row.child(subtle_action_button(
                                        "ob-prev",
                                        tr(lang, "上一步", "上一步", "Back"),
                                        Some(IconName::ChevronLeft),
                                        cx,
                                        cx.listener(|this, _, _, cx| {
                                            this.onboarding_step =
                                                this.onboarding_step.saturating_sub(1);
                                            cx.notify();
                                        }),
                                    ))
                                })
                                .child(if step + 1 < total_steps {
                                    primary_action_button(
                                        "ob-next",
                                        tr(lang, "下一步", "下一步", "Next"),
                                        None,
                                        cx,
                                        cx.listener(|this, _, _, cx| {
                                            this.onboarding_step += 1;
                                            cx.notify();
                                        }),
                                    )
                                } else {
                                    primary_action_button(
                                        "ob-done",
                                        tr(lang, "完成引导", "完成引導", "Finish"),
                                        Some(IconName::Check),
                                        cx,
                                        cx.listener(|this, _, _, cx| {
                                            this.finish_onboarding(cx);
                                        }),
                                    )
                                }),
                        ),
                ),
        )
        .into_any_element()
}

fn render_step_welcome(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
    let lang = app.lang();
    let feature = |icon: IconName, title: &'static str, desc: &'static str, cx: &App| {
        h_flex()
            .p_3p5()
            .rounded(cx.theme().radius_lg)
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().group_box)
            .gap_3()
            .items_start()
            .child(
                div()
                    .size(px(36.0))
                    .rounded(cx.theme().radius)
                    .bg(cx.theme().primary.opacity(0.14))
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .child(Icon::new(icon).small().text_color(cx.theme().primary)),
            )
            .child(
                v_flex()
                    .gap_0p5()
                    .child(
                        div()
                            .text_sm()
                            .font_semibold()
                            .text_color(cx.theme().foreground)
                            .child(title),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(desc),
                    ),
            )
    };

    v_flex()
        .gap_3()
        .child(
            div()
                .text_lg()
                .font_semibold()
                .text_color(cx.theme().foreground)
                .child(tr(
                    lang,
                    "流畅轻量的 Windows 10 / 11 原生设置",
                    "流暢輕量的 Windows 10 / 11 原生設定",
                    "Fast, Lightweight Native Settings for Windows 10 / 11",
                )),
        )
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(tr_owned(
                    lang,
                    format!(
                        "当前设备：{} · {} · 已检测桌面套件 {}/3 运行中",
                        app.sys_info.computer_name,
                        app.sys_info.os_build,
                        app.active_suite_count()
                    ),
                    format!(
                        "目前裝置：{} · {} · 已偵測桌面套件 {}/3 執行中",
                        app.sys_info.computer_name,
                        app.sys_info.os_build,
                        app.active_suite_count()
                    ),
                    format!(
                        "Device: {} · {} · Desktop Suite {}/3 running",
                        app.sys_info.computer_name,
                        app.sys_info.os_build,
                        app.active_suite_count()
                    ),
                )),
        )
        .child(feature(
            IconName::Zap,
            tr(lang, "原生硬件加速与异步响应", "原生硬體加速與非同步反應", "Hardware-Accelerated & Instant"),
            tr(
                lang,
                "采用原生图形渲染与后台异步加载，切换深浅色主题、强调色与界面圆角流畅无卡顿。",
                "採用原生圖形渲染與背景非同步載入，切換深淺色主題、強調色與介面圓角流暢無卡頓。",
                "GPU-rendered UI with async hydration for zero-lag themes, accents, and corner radius.",
            ),
            cx,
        ))
        .child(feature(
            IconName::SlidersHorizontal,
            tr(lang, "完整重构 Windows 10 / 11 核心设置", "完整重構 Windows 10 / 11 核心設定", "Full Native Windows 10 / 11 Settings"),
            tr(
                lang,
                "分辨率、夜间模式、应用音量、蓝牙与触控板、无线网络、字体、图形分配与更新历史全部内置。",
                "解析度、夜間光線、應用程式音量、藍牙與觸控板、無線網路、字型、圖形分配與更新記錄全部內建。",
                "Resolution, Night Light, per-app volume, Bluetooth & touchpad, Wi-Fi, fonts, GPU & updates built in.",
            ),
            cx,
        ))
        .child(feature(
            IconName::Blocks,
            tr(lang, "桌面套件统一管理与自动更新", "桌面套件統一管理與自動更新", "Desktop Suite & Auto Updates"),
            tr(
                lang,
                "支持接管 Win + I 快捷键，一键安装与配置 Argus、Arke、Smooth，并支持在线检查更新。",
                "支援接管 Win + I 快捷鍵，一鍵安裝與設定 Argus、Arke、Smooth，並支援線上檢查更新。",
                "Take over Win + I, install & tune Argus, Arke, Smooth in one click, and check GitHub updates.",
            ),
            cx,
        ))
}

fn render_step_appearance(
    app: &SettingsApp,
    window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> Div {
    let lang = app.lang();
    let cfg = &app.config;
    let win_rgb = app.integration.windows_accent_rgb;

    let theme_str = match cfg.theme {
        ThemePreference::System => "system",
        ThemePreference::Dark => "dark",
        ThemePreference::Light => "light",
    };
    let mat_opts: Vec<(&'static str, &'static str)> = if app.win_caps.supports_mica_alt {
        vec![
            ("mica", "Mica"),
            ("mica_alt", "Mica Alt"),
            ("acrylic", "Acrylic"),
            ("solid", tr(lang, "纯色", "純色", "Solid")),
        ]
    } else if app.win_caps.supports_mica {
        vec![
            ("mica", "Mica"),
            ("acrylic", "Acrylic"),
            ("solid", tr(lang, "纯色", "純色", "Solid")),
        ]
    } else {
        vec![
            ("acrylic", "Acrylic"),
            ("solid", tr(lang, "纯色实底", "純色實底", "Solid")),
        ]
    };
    let eff_mat = crate::theme_engine::effective_material(cfg.material, app.win_caps);
    let mat_str = match eff_mat {
        MaterialStyle::Mica => "mica",
        MaterialStyle::MicaAlt => "mica_alt",
        MaterialStyle::Acrylic => "acrylic",
        MaterialStyle::Solid => "solid",
    };
    let shade_str = match cfg.dark_shade {
        DarkShade::Slate => "slate",
        DarkShade::Zinc => "zinc",
        DarkShade::Obsidian => "obsidian",
        DarkShade::Oled => "oled",
    };
    let tint_str = match cfg.surface_tint {
        TintLevel::None => "none",
        TintLevel::Subtle => "subtle",
        TintLevel::Vivid => "vivid",
    };
    let den_str = match cfg.density {
        Density::Compact => "compact",
        Density::Standard => "standard",
        Density::Comfortable => "comfortable",
    };

    let et = cx.entity().clone();
    let em = cx.entity().clone();
    let es = cx.entity().clone();
    let etint = cx.entity().clone();
    let ed = cx.entity().clone();

    let accents: &[(AccentPreset, &'static str, &'static str)] = &[
        (AccentPreset::Windows, "ob-ac-win", tr(lang, "跟随系统", "跟隨系統", "Follow OS")),
        (AccentPreset::SkyBlue, "ob-ac-sky", tr(lang, "天空蓝", "天空藍", "Sky Blue")),
        (AccentPreset::Emerald, "ob-ac-em", tr(lang, "翡翠绿", "翡翠綠", "Emerald")),
        (AccentPreset::Violet, "ob-ac-vi", tr(lang, "紫罗兰", "紫羅蘭", "Violet")),
        (AccentPreset::Amber, "ob-ac-am", tr(lang, "琥珀橙", "琥珀橘", "Amber")),
        (AccentPreset::Rose, "ob-ac-ro", tr(lang, "玫瑰粉", "玫瑰粉", "Rose")),
    ];

    v_flex()
        .gap_3()
        .child(
            card(cx)
                .child(setting_row(
                    tr(lang, "主题模式", "佈景主題模式", "Theme Mode"),
                    tr(
                        lang,
                        "跟随 Windows 系统或固定使用深色 / 浅色界面",
                        "跟隨 Windows 系統或固定使用深色 / 淺色介面",
                        "Follow Windows or lock Dark / Light mode",
                    ),
                    segmented_options(
                        "ob-theme",
                        &[
                            ("system", tr(lang, "跟随系统", "跟隨系統", "System")),
                            ("dark", tr(lang, "深色", "深色", "Dark")),
                            ("light", tr(lang, "浅色", "淺色", "Light")),
                        ],
                        theme_str,
                        window,
                        cx,
                        move |val, w, app_cx| {
                            et.update(app_cx, |this, cx| {
                                this.config.theme = match val {
                                    "dark" => ThemePreference::Dark,
                                    "light" => ThemePreference::Light,
                                    _ => ThemePreference::System,
                                };
                                this.apply_and_save_config(w, cx);
                            });
                        },
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "窗口材质", "視窗材質", "Window Material"),
                    if app.win_caps.supports_mica {
                        tr(
                            lang,
                            "支持 Windows 11 云母（Mica）、亚克力与纯色实底",
                            "支援 Windows 11 雲母（Mica）、壓克力與純色實底",
                            "Native Windows 11 Mica, Mica Alt, Acrylic, or Solid",
                        )
                    } else {
                        tr(
                            lang,
                            "当前系统为 Windows 10，支持亚克力与纯色实底（自动隐藏 Mica 选项）",
                            "目前系統為 Windows 10，支援壓克力與純色實底（自動隱藏 Mica 選項）",
                            "Windows 10 detected: Acrylic and Solid supported (Mica hidden)",
                        )
                    },
                    segmented_options(
                        "ob-mat",
                        &mat_opts,
                        mat_str,
                        window,
                        cx,
                        move |val, w, app_cx| {
                            em.update(app_cx, |this, cx| {
                                this.config.material = match val {
                                    "mica_alt" => MaterialStyle::MicaAlt,
                                    "acrylic" => MaterialStyle::Acrylic,
                                    "solid" => MaterialStyle::Solid,
                                    _ => MaterialStyle::Mica,
                                };
                                this.apply_and_save_config(w, cx);
                            });
                        },
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr_owned(
                        lang,
                        format!("界面圆角大小：{:.0} px", cfg.corner_radius_px),
                        format!("介面圓角大小：{:.0} px", cfg.corner_radius_px),
                        format!("Corner Radius: {:.0} px", cfg.corner_radius_px),
                    ),
                    tr(
                        lang,
                        "同步调整主页面、卡片与控件的圆角半径（默认 16 px，范围 0–24 px）",
                        "同步調整主頁面、卡片與控制項的圓角半徑（預設 16 px，範圍 0–24 px）",
                        "Adjusts main page, cards, and control corners (default 16 px, range 0–24 px)",
                    ),
                    div().w(px(SLIDER_W)).child(Slider::new(&app.radius_slider)),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "深色色调与强调色融合", "深色色調與強調色融合", "Dark Shade & Surface Tint"),
                    tr(
                        lang,
                        "自定义深色背景基调与界面主题色融合程度",
                        "自訂深色背景基調與介面主題色融合程度",
                        "Tune dark background shade and accent tint blending",
                    ),
                    h_flex()
                        .gap_2()
                        .child(segmented_options(
                            "ob-shade",
                            &[
                                ("slate", tr(lang, "午夜", "午夜", "Slate")),
                                ("zinc", tr(lang, "炭灰", "炭灰", "Zinc")),
                                ("obsidian", tr(lang, "黑曜", "黑曜", "Obsidian")),
                                ("oled", "OLED"),
                            ],
                            shade_str,
                            window,
                            cx,
                            move |val, w, app_cx| {
                                es.update(app_cx, |this, cx| {
                                    this.config.dark_shade = match val {
                                        "zinc" => DarkShade::Zinc,
                                        "obsidian" => DarkShade::Obsidian,
                                        "oled" => DarkShade::Oled,
                                        _ => DarkShade::Slate,
                                    };
                                    this.apply_and_save_config(w, cx);
                                });
                            },
                        ))
                        .child(segmented_options(
                            "ob-tint",
                            &[
                                ("none", tr(lang, "中性", "中性", "Neutral")),
                                ("subtle", tr(lang, "柔和", "柔和", "Subtle")),
                                ("vivid", tr(lang, "浓郁", "濃郁", "Vivid")),
                            ],
                            tint_str,
                            window,
                            cx,
                            move |val, w, app_cx| {
                                etint.update(app_cx, |this, cx| {
                                    this.config.surface_tint = match val {
                                        "none" => TintLevel::None,
                                        "vivid" => TintLevel::Vivid,
                                        _ => TintLevel::Subtle,
                                    };
                                    this.apply_and_save_config(w, cx);
                                });
                            },
                        )),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "布局密度", "版面密度", "Layout Density"),
                    tr(lang, "调整列表行间距与留白比例", "調整清單行距與留白比例", "Adjust row spacing and breathing room"),
                    segmented_options(
                        "ob-den",
                        &[
                            ("compact", tr(lang, "紧凑", "緊湊", "Compact")),
                            ("standard", tr(lang, "标准", "標準", "Standard")),
                            ("comfortable", tr(lang, "宽松", "寬鬆", "Comfortable")),
                        ],
                        den_str,
                        window,
                        cx,
                        move |val, w, app_cx| {
                            ed.update(app_cx, |this, cx| {
                                this.config.density = match val {
                                    "compact" => Density::Compact,
                                    "comfortable" => Density::Comfortable,
                                    _ => Density::Standard,
                                };
                                this.apply_and_save_config(w, cx);
                            });
                        },
                    ),
                    true,
                    cx,
                )),
        )
        .child(
            v_flex()
                .gap_2()
                .child(
                    div()
                        .text_xs()
                        .font_semibold()
                        .text_color(cx.theme().muted_foreground)
                        .child(tr(lang, "主题强调色", "佈景主題強調色", "Accent Color")),
                )
                .child(
                    h_flex()
                        .gap_2()
                        .flex_wrap()
                        .children(accents.iter().map(|&(preset, id, label)| {
                            let col = accent_hsla(preset, win_rgb);
                            let selected = cfg.accent == preset;
                            color_swatch(
                                id,
                                col,
                                label,
                                selected,
                                cx,
                                cx.listener(move |this, _, w, cx| {
                                    this.config.accent = preset;
                                    this.apply_and_save_config(w, cx);
                                }),
                            )
                        })),
                ),
        )
}

fn render_step_integration(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
    let lang = app.lang();

    v_flex()
        .gap_3()
        .child(
            card(cx)
                .child(switch_row(
                    "ob-prewarm-autostart",
                    tr(
                        lang,
                        "开机默认静默预热启动本软件（推荐）",
                        "開機預設靜默預熱啟動本軟體（推薦）",
                        "Pre-warm in System Tray at Windows Startup (Recommended)",
                    ),
                    tr(
                        lang,
                        "登录 Windows 时静默常驻托盘（不弹窗、约占 5.5 MB 内存），开机首次按 Win + I 即可 10ms 秒开",
                        "登入 Windows 時靜默常駐系統匣（不彈窗、約佔 5.5 MB 記憶體），開機首次按 Win + I 即可 10ms 秒開",
                        "Silently pre-warm in system tray at login (~5.5 MB RAM, no window) for instant ~10ms Win + I wake",
                    ),
                    app.integration.app_autostart,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let val = *checked;
                        this.config.autostart_app = val;
                        this.integration.app_autostart = val;
                        if val && !this.config.keep_resident_in_background {
                            this.config.keep_resident_in_background = true;
                            tray::start_tray_icon(this.ipc_tx.clone());
                        }
                        this.save_config_async(cx);
                        cx.spawn(async move |this, cx| {
                            let (res, st) = cx
                                .background_executor()
                                .spawn(async move {
                                    let r = integration::set_app_autostart(val);
                                    (r, integration::query_integration_state())
                                })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                this.integration = st;
                                let l = this.lang();
                                match res {
                                    Ok(()) => this.toast_ok(
                                        if val {
                                            tr(
                                                l,
                                                "已开启开机静默预热（下次登录 Windows 自动在托盘就绪）",
                                                "已開啟開機靜默預熱（下次登入 Windows 自動於系統匣就緒）",
                                                "Startup pre-warming enabled (silently ready in tray at login)",
                                            )
                                        } else {
                                            tr(
                                                l,
                                                "已关闭开机静默预热启动",
                                                "已關閉開機靜默預熱啟動",
                                                "Startup pre-warming disabled",
                                            )
                                        },
                                        cx,
                                    ),
                                    Err(e) => this.toast_err(format!("{}", e), cx),
                                }
                            });
                        })
                        .detach();
                    }),
                ))
                .child(switch_row(
                    "ob-resident-tray",
                    tr(
                        lang,
                        "后台极速唤醒（关闭窗口时隐藏到系统托盘）",
                        "背景極速喚醒（關閉視窗時隱藏至系統匣）",
                        "Instant Wake (Hide to System Tray on Close)",
                    ),
                    tr(
                        lang,
                        "关闭窗口时自动压缩内存至约 5.5 MB 且 0% 空闲 CPU，可随时从托盘右键彻底退出",
                        "關閉視窗時自動壓縮記憶體至約 5.5 MB 且 0% 閒置 CPU，可隨時從系統匣右鍵徹底結束",
                        "Trims RAM to ~5.5 MB with 0% idle CPU on close; right-click tray icon anytime to quit",
                    ),
                    app.config.keep_resident_in_background,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let val = *checked;
                        this.config.keep_resident_in_background = val;
                        this.save_config_async(cx);
                        if val {
                            tray::start_tray_icon(this.ipc_tx.clone());
                        } else {
                            tray::stop_tray_icon();
                        }
                        cx.notify();
                    }),
                ))
                .child(switch_row(
                    "ob-win-i",
                    tr(
                        lang,
                        "接管 Win + I 快捷键（替换 Windows 自带设置）",
                        "接管 Win + I 快捷鍵（取代 Windows 內建設定）",
                        "Take over Win + I shortcut (replace stock Settings)",
                    ),
                    tr(
                        lang,
                        "启动轻量级 rws-hotkey 守护程序，按 Win + I 瞬间唤起 RustWinSettings",
                        "啟動輕量級 rws-hotkey 守護程式，按 Win + I 瞬間喚起 RustWinSettings",
                        "Run the lightweight rws-hotkey daemon so Win + I opens RustWinSettings",
                    ),
                    app.integration.hotkey_daemon_running,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        this.set_win_i_interception(*checked, cx);
                    }),
                ))
                .child(switch_row(
                    "ob-autostart",
                    tr(lang, "开机自启 Win + I 热键守护", "開機自動啟動 Win + I 熱鍵守護", "Start Win + I daemon on logon"),
                    tr(lang, "开机后按 Win + I 即可直接唤起本软件", "開機後按 Win + I 即可直接喚起本軟體", "Launch the hotkey daemon automatically when Windows starts"),
                    app.integration.hotkey_autostart,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let val = *checked;
                        this.config.autostart_hotkey_daemon = val;
                        this.integration.hotkey_autostart = val;
                        this.save_config_async(cx);
                        cx.background_executor()
                            .spawn(async move {
                                let _ = integration::set_hotkey_autostart(val);
                            })
                            .detach();
                        let l = this.lang();
                        this.toast_ok(
                            tr(l, "已更新热键守护开机自启", "已更新熱鍵守護開機自啟", "Hotkey autostart updated"),
                            cx,
                        );
                    }),
                ))
                .child(switch_row(
                    "ob-ms-proto",
                    tr(lang, "接管用户级 ms-settings: 协议（100% 可逆）", "接管使用者級 ms-settings: 協定（100% 可逆）", "Take over user-level ms-settings: protocol (reversible)"),
                    tr(lang, "通过非提权极速中继接管 Smooth、外部设置链接与控制面板跳转", "透過非提權極速中繼接管 Smooth、外部設定連結與控制台跳轉", "Route Smooth & external ms-settings: links directly via fast non-elevated relay"),
                    app.integration.ms_settings_intercepted,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let val = *checked;
                        this.config.intercept_ms_settings = val;
                        this.integration.ms_settings_intercepted = val;
                        this.save_config_async(cx);
                        cx.background_executor()
                            .spawn(async move {
                                let _ = integration::set_ms_settings_intercepted(val);
                            })
                            .detach();
                        let l = this.lang();
                        this.toast_ok(
                            tr(l, "已更新 ms-settings: 协议接管", "已更新 ms-settings: 協定接管", "ms-settings: protocol takeover updated"),
                            cx,
                        );
                    }),
                ))
                .child(switch_row(
                    "ob-auto-update",
                    tr(lang, "启动时自动检测 GitHub 新版本更新", "啟動時自動偵測 GitHub 新版本更新", "Auto-check GitHub for updates on startup"),
                    tr(lang, "从 Loveyou117/RustWinSettings 免限流检测新版本并提示热更新", "自 Loveyou117/RustWinSettings 免限流偵測新版本並提示熱更新", "Checks Loveyou117/RustWinSettings Releases for newer versions"),
                    app.config.auto_check_updates,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        this.config.auto_check_updates = *checked;
                        this.save_config_async(cx);
                        cx.notify();
                    }),
                )),
        )
}

fn render_step_finish(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
    let lang = app.lang();
    let summary_row = |label: &'static str, val: String, cx: &App| {
        h_flex()
            .justify_between()
            .py_1p5()
            .child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(label),
            )
            .child(
                div()
                    .text_xs()
                    .font_semibold()
                    .text_color(cx.theme().foreground)
                    .child(val),
            )
    };

    let mat_label = match crate::theme_engine::effective_material(app.config.material, app.win_caps) {
        MaterialStyle::Mica => "Mica",
        MaterialStyle::MicaAlt => "Mica Alt",
        MaterialStyle::Acrylic => "Acrylic",
        MaterialStyle::Solid => tr(lang, "纯色实底", "純色實底", "Solid"),
    };

    v_flex()
        .gap_4()
        .items_center()
        .py_3()
        .child(
            div()
                .size(px(54.0))
                .rounded_full()
                .bg(cx.theme().success.opacity(0.16))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    Icon::new(IconName::CircleCheck)
                        .large()
                        .text_color(cx.theme().success),
                ),
        )
        .child(
            div()
                .text_lg()
                .font_semibold()
                .text_color(cx.theme().foreground)
                .child(tr(lang, "配置已完成！", "設定已完成！", "All Set!")),
        )
        .child(
            v_flex()
                .w_full()
                .p_4()
                .rounded(cx.theme().radius_lg)
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().group_box)
                .child(summary_row(
                    tr(lang, "窗口材质", "視窗材質", "Window Material"),
                    mat_label.to_string(),
                    cx,
                ))
                .child(summary_row(
                    tr(lang, "界面圆角大小", "介面圓角大小", "Corner Radius"),
                    format!("{:.0} px", app.config.corner_radius_px),
                    cx,
                ))
                .child(summary_row(
                    tr(lang, "开机默认静默预热", "開機預設靜默預熱", "Startup Pre-warming"),
                    if app.integration.app_autostart {
                        tr(lang, "已开启（--background 托盘驻留）", "已開啟（--background 系統匣駐留）", "Enabled (--background tray)").into()
                    } else {
                        tr(lang, "未开启", "未開啟", "Disabled").into()
                    },
                    cx,
                ))
                .child(summary_row(
                    tr(lang, "后台极速唤醒", "背景極速喚醒", "Instant Wake Mode"),
                    if app.config.keep_resident_in_background {
                        tr(lang, "已开启（关闭隐藏至托盘）", "已開啟（關閉隱藏至系統匣）", "Enabled (hide to tray)").into()
                    } else {
                        tr(lang, "已关闭（直接退出）", "已關閉（直接結束）", "Disabled (exit on close)").into()
                    },
                    cx,
                ))
                .child(summary_row(
                    tr(lang, "Win + I 接管", "Win + I 接管", "Win + I Takeover"),
                    if app.integration.hotkey_daemon_running {
                        tr(lang, "已启用（rws-hotkey 运行中）", "已啟用（rws-hotkey 執行中）", "Enabled (rws-hotkey running)").into()
                    } else {
                        tr(lang, "未启用", "未啟用", "Disabled").into()
                    },
                    cx,
                ))
                .child(summary_row(
                    tr(lang, "自动检测更新", "自動偵測更新", "Auto Update Check"),
                    if app.config.auto_check_updates {
                        tr(lang, "已开启 (Loveyou117/RustWinSettings)", "已開啟 (Loveyou117/RustWinSettings)", "Enabled (Loveyou117/RustWinSettings)").into()
                    } else {
                        tr(lang, "仅手动检查", "僅手動檢查", "Manual only").into()
                    },
                    cx,
                )),
        )
}
