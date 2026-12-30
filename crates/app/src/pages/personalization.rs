use crate::app::{PersonalizationTab, SettingsApp};
use crate::theme_engine::accent_hsla;
use crate::ui::{
    card, color_swatch, page_header, section_title, segmented_options, setting_row, switch_row,
    tab_strip,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::slider::Slider;
use gpui_kit::component::{ActiveTheme, Icon, Sizable as _, h_flex, v_flex};
use gpui_kit::*;
use rws_core::{AccentPreset, DarkShade, Density, MaterialStyle, ThemePreference, TintLevel};
use rws_win_api::{integration, native_pages, personalization};

pub fn render(
    app: &mut SettingsApp,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let entity = cx.entity().clone();
    let tabs = tab_strip(
        "pers-tab",
        &[
            (PersonalizationTab::AppAppearance, "本软件外观 · 大 R 角 · Mica"),
            (PersonalizationTab::WindowsStyle, "Windows 壁纸 · 锁屏 · 颜色"),
            (PersonalizationTab::Fonts, "已安装字体画廊"),
            (PersonalizationTab::Tweaks, "右键菜单 · 去广告精简"),
        ],
        app.personalization_tab,
        cx,
        move |tab, _, app_cx| {
            entity.update(app_cx, |this, cx| {
                this.personalization_tab = tab;
                cx.notify();
            });
        },
    );

    let body = match app.personalization_tab {
        PersonalizationTab::AppAppearance => render_app_appearance(app, cx),
        PersonalizationTab::WindowsStyle => render_windows_style(app, cx),
        PersonalizationTab::Fonts => render_fonts(app, cx),
        PersonalizationTab::Tweaks => render_tweaks(app, cx),
    };

    v_flex()
        .w_full()
        .child(page_header(
            "个性化",
            "自定义大 R 角像素、Mica/Acrylic 材质与表面着色，同时原生管理 Windows 壁纸、锁屏与字体",
            Some(
                Button::new("pers-re-onboard")
                    .secondary()
                    .small()
                    .icon(IconName::Sparkles)
                    .label("重新运行引导向导")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.onboarding_step = 0;
                        this.show_onboarding = true;
                        cx.notify();
                    }))
                    .into_any_element(),
            ),
            cx,
        ))
        .child(tabs)
        .child(body)
        .into_any_element()
}

fn render_app_appearance(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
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
        (AccentPreset::Windows, "app-ac-win", "跟随 Windows 强调色"),
        (AccentPreset::SkyBlue, "app-ac-sky", "天空蓝"),
        (AccentPreset::Emerald, "app-ac-em", "翡翠绿"),
        (AccentPreset::Violet, "app-ac-vi", "紫罗兰"),
        (AccentPreset::Amber, "app-ac-am", "铁锈琥珀"),
        (AccentPreset::Rose, "app-ac-ro", "玫瑰粉"),
    ];

    v_flex()
        .w_full()
        .child(section_title("界面深度定制（参照 Arke / Smooth · 内存差分极速无卡顿）", cx))
        .child(
            card(cx)
                .child(setting_row(
                    "界面主题模式",
                    "跟随系统、深色或浅色",
                    segmented_options(
                        "app-theme",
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
                        "app-mat",
                        &[
                            ("mica", "Mica 云母"),
                            ("mica_alt", "Mica Alt"),
                            ("acrylic", "Acrylic"),
                            ("solid", "纯色实底"),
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
                    format!(
                        "大 R 角像素微调：卡片 {:.0} px · 控件 {:.0} px",
                        cfg.corner_radius_px,
                        cfg.control_radius_px()
                    ),
                    "默认 16 px 大 R 角，支持 0–24 px 逐像素实时拖动并自动计算同心内圆角",
                    div().w(px(240.0)).child(Slider::new(&app.radius_slider)),
                    false,
                    cx,
                ))
                .child(setting_row(
                    "深色模式基调 (Dark Shade)",
                    "参照 Arke，提供午夜灰、炭灰、黑曜石与纯黑 OLED",
                    segmented_options(
                        "app-shade",
                        &[
                            ("slate", "午夜灰"),
                            ("zinc", "炭灰"),
                            ("obsidian", "黑曜石"),
                            ("oled", "纯黑 OLED"),
                        ],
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
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    "强调色表面着色 (Surface Tint)",
                    "让画布、侧边栏与卡片柔和融入当前主题强调色",
                    segmented_options(
                        "app-tint",
                        &[("none", "纯中性"), ("subtle", "微融"), ("vivid", "浓郁")],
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
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    "界面密度 (Density)",
                    "调整卡片行间距与信息紧凑度",
                    segmented_options(
                        "app-den",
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
                    false,
                    cx,
                ))
                .child(switch_row(
                    "app-cat-colors",
                    "侧边栏彩色分类图标徽章",
                    "关闭后呈现极简 Linear 单色风格",
                    cfg.show_category_colors,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, w, cx| {
                        this.config.show_category_colors = *checked;
                        this.apply_and_save_config(w, cx);
                    }),
                ))
                .child(switch_row(
                    "app-side-collapse",
                    "折叠侧边导航栏为紧凑图标模式",
                    "释放更多横向内容空间",
                    cfg.sidebar_collapsed,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, w, cx| {
                        this.config.sidebar_collapsed = *checked;
                        this.apply_and_save_config(w, cx);
                    }),
                )),
        )
        .child(section_title("强调色预设 (Accent Color)", cx))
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
        )
}

fn render_windows_style(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
    let p = &app.personalization;
    v_flex()
        .w_full()
        .child(section_title("Windows 系统颜色（异步无阻塞写入）", cx))
        .child(
            card(cx)
                .child(switch_row(
                    "pers-app-dark",
                    "Windows 应用深色模式 (AppsUseLightTheme)",
                    "控制所有支持深色模式的桌面与商店应用",
                    p.apps_dark_mode,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, window, cx| {
                        this.toggle_ui_and_windows_dark(*checked, window, cx);
                    }),
                ))
                .child(switch_row(
                    "pers-sys-dark",
                    "Windows 系统壳层深色模式 (SystemUsesLightTheme)",
                    "控制任务栏、开始菜单与系统托盘亮暗主题",
                    p.system_dark_mode,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let apps_d = this.personalization.apps_dark_mode;
                        let v = *checked;
                        this.personalization.system_dark_mode = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = personalization::set_dark_mode(apps_d, v);
                            })
                            .detach();
                        this.toast_ok("已更新系统壳层深浅色", cx);
                    }),
                ))
                .child(switch_row(
                    "pers-transp",
                    "全局透明效果（Mica / Acrylic）",
                    "开启 Windows 11 系统毛玻璃与云母特效",
                    p.transparency_enabled,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.personalization.transparency_enabled = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = personalization::set_transparency(v);
                            })
                            .detach();
                        this.toast_ok("已更新系统透明效果", cx);
                    }),
                )),
        )
        .child(section_title("桌面壁纸与锁屏壁纸（原生文件选择对话框）", cx))
        .child(
            card(cx)
                .child(setting_row(
                    "桌面壁纸",
                    "通过系统文件框挑选任意 JPG / PNG / BMP 图片并即时生效",
                    h_flex()
                        .gap_1p5()
                        .child(div().w(px(220.0)).child(Input::new(&app.wallpaper_input).small()))
                        .child(
                            Button::new("pers-browse-wp")
                                .secondary()
                                .small()
                                .icon(IconName::FolderOpen)
                                .label("浏览")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    cx.spawn_in(window, async move |this, cx| {
                                        let picked = cx
                                            .background_executor()
                                            .spawn(async {
                                                native_pages::pick_file_dialog(
                                                    "选择桌面壁纸图片",
                                                    "图片文件 (*.jpg;*.png;*.bmp;*.webp)",
                                                    "*.jpg;*.jpeg;*.png;*.bmp;*.webp",
                                                )
                                            })
                                            .await;
                                        if let Some(path) = picked {
                                            let p2 = path.clone();
                                            let res = cx
                                                .background_executor()
                                                .spawn(async move { integration::set_wallpaper(&p2) })
                                                .await;
                                            let _ = this.update_in(cx, |this, window, cx| {
                                                this.wallpaper_input.update(cx, |i, cx| {
                                                    i.set_value(path.clone(), window, cx);
                                                });
                                                this.integration.current_wallpaper = path;
                                                match res {
                                                    Ok(()) => this.toast_ok("桌面壁纸已即时更换", cx),
                                                    Err(e) => this.toast_err(format!("{}", e), cx),
                                                }
                                            });
                                        }
                                    })
                                    .detach();
                                })),
                        )
                        .child(
                            Button::new("pers-apply-wp")
                                .primary()
                                .small()
                                .label("应用")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    let p = this.wallpaper_input.read(cx).value().to_string();
                                    let p2 = p.clone();
                                    cx.spawn(async move |this, cx| {
                                        let res = cx
                                            .background_executor()
                                            .spawn(async move { integration::set_wallpaper(&p2) })
                                            .await;
                                        let _ = this.update(cx, |this, cx| match res {
                                            Ok(()) => {
                                                this.integration.current_wallpaper = p;
                                                this.toast_ok("桌面壁纸已应用", cx);
                                            }
                                            Err(e) => this.toast_err(format!("{}", e), cx),
                                        });
                                    })
                                    .detach();
                                })),
                        ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    "锁屏界面壁纸 (PersonalizationCSP)",
                    "选择本地高清图片设为 Windows 锁屏背景",
                    h_flex()
                        .gap_1p5()
                        .child(div().w(px(220.0)).child(Input::new(&app.lockscreen_input).small()))
                        .child(
                            Button::new("pers-browse-ls")
                                .secondary()
                                .small()
                                .icon(IconName::FolderOpen)
                                .label("浏览")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    cx.spawn_in(window, async move |this, cx| {
                                        let picked = cx
                                            .background_executor()
                                            .spawn(async {
                                                native_pages::pick_file_dialog(
                                                    "选择锁屏壁纸图片",
                                                    "图片文件 (*.jpg;*.png;*.bmp)",
                                                    "*.jpg;*.jpeg;*.png;*.bmp",
                                                )
                                            })
                                            .await;
                                        if let Some(path) = picked {
                                            let p2 = path.clone();
                                            let res = cx
                                                .background_executor()
                                                .spawn(async move { native_pages::set_lockscreen_image(&p2) })
                                                .await;
                                            let _ = this.update_in(cx, |this, window, cx| {
                                                this.lockscreen_input.update(cx, |i, cx| {
                                                    i.set_value(path.clone(), window, cx);
                                                });
                                                this.lockscreen_image = path;
                                                match res {
                                                    Ok(()) => this.toast_ok("锁屏壁纸已设置成功", cx),
                                                    Err(e) => this.toast_err(format!("{}", e), cx),
                                                }
                                            });
                                        }
                                    })
                                    .detach();
                                })),
                        ),
                    true,
                    cx,
                )),
        )
}

fn render_fonts(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
    let filter = app.fonts_filter_input.read(cx).value().to_string().to_lowercase();
    let filtered: Vec<_> = app
        .installed_fonts
        .iter()
        .filter(|(name, file)| {
            filter.is_empty()
                || name.to_lowercase().contains(&filter)
                || file.to_lowercase().contains(&filter)
        })
        .take(60)
        .cloned()
        .collect();

    let mut c = card(cx);
    let len = filtered.len();
    for (i, (name, file)) in filtered.into_iter().enumerate() {
        c = c.child(setting_row(
            name,
            format!("字体文件：{}", file),
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child("Aa Bb 永和九年 0123"),
            i + 1 == len,
            cx,
        ));
    }
    if len == 0 {
        c = c.child(setting_row(
            if app.installed_fonts.is_empty() {
                "正在后台读取系统已安装字体..."
            } else {
                "未找到匹配字体"
            },
            "",
            div(),
            true,
            cx,
        ));
    }

    v_flex()
        .w_full()
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .mb_3()
                .child(section_title(
                    format!("已安装字体 ({})", app.installed_fonts.len()),
                    cx,
                ))
                .child(
                    div().w(px(260.0)).child(
                        Input::new(&app.fonts_filter_input).small().prefix(
                            Icon::new(IconName::Search)
                                .xsmall()
                                .text_color(cx.theme().muted_foreground),
                        ),
                    ),
                ),
        )
        .child(c)
}

fn render_tweaks(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
    let p = &app.personalization;
    v_flex()
        .w_full()
        .child(section_title("右键菜单与文件显示微调", cx))
        .child(
            card(cx)
                .child(switch_row(
                    "tw-classic-menu",
                    "恢复 Windows 10 经典完整右键菜单",
                    "告别「显示更多选项」二次折叠",
                    p.classic_context_menu,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.personalization.classic_context_menu = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = personalization::set_classic_context_menu(v);
                            })
                            .detach();
                        this.toast_ok("已更新右键菜单设置", cx);
                    }),
                ))
                .child(switch_row(
                    "tw-ext",
                    "始终显示文件扩展名",
                    "在系统文件对话框与资源管理器中显示后缀名",
                    p.show_file_extensions,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.personalization.show_file_extensions = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = personalization::set_show_file_extensions(v);
                            })
                            .detach();
                        this.toast_ok("已更新扩展名显示", cx);
                    }),
                ))
                .child(switch_row(
                    "tw-hidden",
                    "显示隐藏文件和文件夹",
                    "展示隐藏属性文件",
                    p.show_hidden_files,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.personalization.show_hidden_files = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = personalization::set_show_hidden_files(v);
                            })
                            .detach();
                        this.toast_ok("已更新隐藏文件显示", cx);
                    }),
                )),
        )
        .child(section_title("去广告与精简（Debloat）", cx))
        .child(
            card(cx)
                .child(switch_row(
                    "tw-no-start",
                    "关闭开始菜单推荐与应用推广",
                    "隐藏 Microsoft Store 推广和账号引导",
                    p.start_recommendations_off,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.personalization.start_recommendations_off = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = personalization::set_disable_start_recommendations(v);
                            })
                            .detach();
                        this.toast_ok("已更新开始菜单推荐策略", cx);
                    }),
                ))
                .child(switch_row(
                    "tw-no-bing",
                    "禁用系统搜索框 Bing 网页建议",
                    "只搜本地应用与文件，消除网页卡顿",
                    p.web_search_disabled,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.personalization.web_search_disabled = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = personalization::set_disable_web_search(v);
                            })
                            .detach();
                        this.toast_ok("已更新搜索建议策略", cx);
                    }),
                ))
                .child(switch_row(
                    "tw-no-lock",
                    "关闭锁屏提示与花絮推广",
                    "保持锁屏界面纯净清爽",
                    p.lock_screen_ads_off,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.personalization.lock_screen_ads_off = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = personalization::set_disable_lock_screen_ads(v);
                            })
                            .detach();
                        this.toast_ok("已更新锁屏推广策略", cx);
                    }),
                )),
        )
}
