use crate::app::SettingsApp;
use crate::assets::APP_LOGO_PATH;
use crate::theme_engine::accent_hsla;
use crate::ui::{card, color_swatch, segmented_options, setting_row, switch_row};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::slider::Slider;
use gpui_kit::component::{ActiveTheme, Icon, Sizable as _, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::{AccentPreset, DarkShade, Density, MaterialStyle, ThemePreference, TintLevel};
use rws_shell_suite::smooth;
use rws_win_api::integration;

pub fn render_onboarding(
    app: &mut SettingsApp,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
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
            .on_click(cx.listener(move |this, _, _, cx| {
                this.onboarding_step = idx;
                cx.notify();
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
        1 => render_step_appearance(app, cx),
        2 => render_step_integration(app, cx),
        _ => render_step_finish(app, cx),
    };

    div()
        .id("onboarding-backdrop")
        .absolute()
        .inset_0()
        .bg(gpui_kit::black().opacity(0.52))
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
                                                .child("欢迎使用 RustWinSettings"),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(cx.theme().muted_foreground)
                                                .child("几秒钟定制你的极致流畅 Windows 11 控制中心"),
                                        ),
                                ),
                        )
                        .child(
                            Button::new("ob-skip")
                                .ghost()
                                .xsmall()
                                .label("跳过引导")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.finish_onboarding(cx);
                                })),
                        ),
                )
                .child(
                    h_flex()
                        .px_6()
                        .py_2p5()
                        .gap_2()
                        .border_b_1()
                        .border_color(cx.theme().border)
                        .child(step_tab(0, "特性概览", cx))
                        .child(step_tab(1, "外观与大 R 角", cx))
                        .child(step_tab(2, "接管与联动", cx))
                        .child(step_tab(3, "准备就绪", cx)),
                )
                .child(
                    v_flex()
                        .id("onboarding-body-scroll")
                        .flex_1()
                        .px_6()
                        .py_5()
                        .overflow_y_scrollbar()
                        .child(body),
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
                                .child("之后可随时在「个性化」与「关于与自动更新」调整"),
                        )
                        .child(
                            h_flex()
                                .gap_2()
                                .when(step > 0, |row| {
                                    row.child(
                                        Button::new("ob-prev")
                                            .secondary()
                                            .small()
                                            .icon(IconName::ChevronLeft)
                                            .label("上一步")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.onboarding_step =
                                                    this.onboarding_step.saturating_sub(1);
                                                cx.notify();
                                            })),
                                    )
                                })
                                .child(if step + 1 < total_steps {
                                    Button::new("ob-next")
                                        .primary()
                                        .small()
                                        .label("下一步")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.onboarding_step += 1;
                                            cx.notify();
                                        }))
                                } else {
                                    Button::new("ob-done")
                                        .primary()
                                        .small()
                                        .icon(IconName::Check)
                                        .label("完成引导")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.finish_onboarding(cx);
                                        }))
                                }),
                        ),
                ),
        )
        .into_any_element()
}

fn render_step_welcome(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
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
                .child("丝滑流畅、零跳转的纯 Rust Windows 11 原生设置"),
        )
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(format!(
                    "当前设备：{} · {} · 已检测 Rust 桌面套件 {}/3 运行中",
                    app.sys_info.computer_name,
                    app.sys_info.os_build,
                    app.active_suite_count()
                )),
        )
        .child(feature(
            IconName::Zap,
            "gpui-fast 硬件加速 + 异步无阻塞管线",
            "无 Electron / WebView2 臃肿依赖，切换深浅色、强调色与拖动大 R 角丝滑零卡顿。",
            cx,
        ))
        .child(feature(
            IconName::SlidersHorizontal,
            "1:1 Windows 11 全量原生重构，彻底告别慢速跳转",
            "分辨率/夜灯/应用音量合成器/蓝牙触控板/Wi-Fi 连接/字体画廊/GPU 分配/WUA 更新历史全部原生内置。",
            cx,
        ))
        .child(feature(
            IconName::Blocks,
            "原生融合 Argus / Arke / Smooth，未装可一键安装",
            "支持接管 Win + I、一键从 GitHub 安装缺失套件、自动检查与热更新。",
            cx,
        ))
}

fn render_step_appearance(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
    let cfg = &app.config;
    let win_rgb = app.integration.windows_accent_rgb;

    let theme_str = match cfg.theme {
        ThemePreference::System => "system",
        ThemePreference::Dark => "dark",
        ThemePreference::Light => "light",
    };
    let mat_str = match cfg.material {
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
        (AccentPreset::Windows, "ob-ac-win", "跟随系统"),
        (AccentPreset::SkyBlue, "ob-ac-sky", "天空蓝"),
        (AccentPreset::Emerald, "ob-ac-em", "翡翠绿"),
        (AccentPreset::Violet, "ob-ac-vi", "紫罗兰"),
        (AccentPreset::Amber, "ob-ac-am", "铁锈琥珀"),
        (AccentPreset::Rose, "ob-ac-ro", "玫瑰粉"),
    ];

    v_flex()
        .gap_3()
        .child(
            card(cx)
                .child(setting_row(
                    "颜色主题",
                    "跟随系统或指定深色 / 浅色（差分增量刷新，丝滑无卡顿）",
                    segmented_options(
                        "ob-theme",
                        &[("system", "跟随系统"), ("dark", "深色"), ("light", "浅色")],
                        theme_str,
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
                    "窗口材质（Windows 11 DWM 原生）",
                    "Mica 云母 / Mica Alt / Acrylic 毛玻璃 / 纯色实底",
                    segmented_options(
                        "ob-mat",
                        &[
                            ("mica", "Mica"),
                            ("mica_alt", "Mica Alt"),
                            ("acrylic", "Acrylic"),
                            ("solid", "纯色"),
                        ],
                        mat_str,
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
                    format!("大 R 角自定义：{:.0} px（默认 16 px）", cfg.corner_radius_px),
                    "拖动滑块在 0–24 px 之间连续调节同心圆角",
                    div().w(px(220.0)).child(Slider::new(&app.radius_slider)),
                    false,
                    cx,
                ))
                .child(setting_row(
                    "深色基调 & 表面着色 (Tint)",
                    "参照 Arke，自定义暗色色温与界面强调色融合度",
                    h_flex()
                        .gap_2()
                        .child(segmented_options(
                            "ob-shade",
                            &[("slate", "午夜"), ("zinc", "炭灰"), ("obsidian", "黑曜"), ("oled", "OLED")],
                            shade_str,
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
                            &[("none", "无着色"), ("subtle", "微融"), ("vivid", "浓郁")],
                            tint_str,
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
                    "界面密度",
                    "平衡高信息密度与宽松留白",
                    segmented_options(
                        "ob-den",
                        &[("compact", "紧凑"), ("standard", "标准"), ("comfortable", "宽松")],
                        den_str,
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
                        .child("主题强调色"),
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
    let smooth_bound = !app.smooth.config.tool_settings.trim().is_empty();

    v_flex()
        .gap_3()
        .child(
            card(cx)
                .child(switch_row(
                    "ob-win-i",
                    "接管 Win + I 快捷键（替换 Windows 自带设置）",
                    "启动仅 230 KB 的 rws-hotkey 守护程序，按 Win + I 瞬间唤起 RustWinSettings",
                    app.integration.hotkey_daemon_running,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        this.set_win_i_interception(*checked, cx);
                    }),
                ))
                .child(switch_row(
                    "ob-autostart",
                    "开机自启 Win + I 热键守护",
                    "开机后按 Win + I 即可直接唤起本软件",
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
                        this.toast_ok("已更新热键守护开机自启", cx);
                    }),
                ))
                .child(switch_row(
                    "ob-ms-proto",
                    "接管用户级 ms-settings: 协议（100% 可逆）",
                    "点击外部设置链接时直接打开本软件对应原生分区",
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
                        this.toast_ok("已更新 ms-settings: 协议接管", cx);
                    }),
                ))
                .child(switch_row(
                    "ob-smooth-bind",
                    "自动接入 Smooth 任务栏默认设置 ([tools].settings)",
                    "写入 Smooth config.toml，点击任务栏设置即启动本软件",
                    smooth_bound,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let res = if *checked {
                            smooth::bind_this_app_as_smooth_settings().map(|_| ())
                        } else {
                            smooth::clear_smooth_settings_binding()
                        };
                        match res {
                            Ok(()) => {
                                this.smooth = smooth::inspect_smooth();
                                this.toast_ok("已更新 Smooth 设置联动", cx);
                            }
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        }
                    }),
                ))
                .child(switch_row(
                    "ob-auto-update",
                    "启动时自动检测 GitHub 新版本更新",
                    "从 Loveyou117/RustWinSettings 免限流检测新版本并提示热更新",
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
                .child("配置已完成！"),
        )
        .child(
            v_flex()
                .w_full()
                .p_4()
                .rounded(cx.theme().radius_lg)
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().group_box)
                .child(summary_row("窗口材质", format!("{:?}", app.config.material), cx))
                .child(summary_row("圆角半径 (R 角)", format!("{:.0} px", app.config.corner_radius_px), cx))
                .child(summary_row(
                    "Win + I 接管",
                    if app.integration.hotkey_daemon_running {
                        "已启用（rws-hotkey 运行中）".into()
                    } else {
                        "未启用".into()
                    },
                    cx,
                ))
                .child(summary_row(
                    "自动检测更新",
                    if app.config.auto_check_updates {
                        "已开启 (Loveyou117/RustWinSettings)".into()
                    } else {
                        "仅手动检查".into()
                    },
                    cx,
                )),
        )
}
