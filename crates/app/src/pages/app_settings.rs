use crate::app::{AppSettingsTab, SettingsApp};
use crate::theme_engine::{accent_hsla, effective_material};
use crate::ui::{
    DROPDOWN_W, SLIDER_W, card, color_swatch, danger_action_button, dropdown_trigger, page_header,
    primary_action_button, section_title, segmented_options, setting_row, status_pill,
    subtle_action_button, switch_row, tab_strip,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::slider::Slider;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::{
    AccentPreset, AppLanguage, DarkShade, Density, MaterialStyle, NavPage, ThemePreference,
    TintLevel, tr, tr_owned,
};
use rws_win_api::integration;

pub fn render(
    app: &mut SettingsApp,
    window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let lang = app.lang();
    let entity = cx.entity().clone();
    let tabs = tab_strip(
        "appset-tab",
        &[
            (AppSettingsTab::Appearance, tr(lang, "软件外观", "軟體外觀", "Appearance")),
            (AppSettingsTab::General, tr(lang, "语言与通知", "語言與通知", "Language & Toast")),
            (AppSettingsTab::Integration, tr(lang, "启动与接管", "啟動與接管", "Startup & Takeover")),
            (AppSettingsTab::Maintenance, tr(lang, "向导与更新", "精靈與更新", "Wizard & Updates")),
        ],
        app.app_settings_tab,
        window,
        cx,
        move |tab, _, app_cx| {
            entity.update(app_cx, |this, cx| {
                this.app_settings_tab = tab;
                cx.notify();
            });
        },
    );

    let body = match app.app_settings_tab {
        AppSettingsTab::Appearance => render_appearance(app, window, cx),
        AppSettingsTab::General => render_general(app, window, cx),
        AppSettingsTab::Integration => render_integration(app, cx),
        AppSettingsTab::Maintenance => render_maintenance(app, cx),
    };

    v_flex()
        .w_full()
        .child(page_header(
            NavPage::AppSettings.title_loc(lang),
            NavPage::AppSettings.subtitle_loc(lang),
            None,
            cx,
        ))
        .child(tabs)
        .child(body)
        .into_any_element()
}

fn render_appearance(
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
    let eff_mat = effective_material(cfg.material, app.win_caps);
    let mat_str = match eff_mat {
        MaterialStyle::Mica => "mica",
        MaterialStyle::MicaAlt => "mica_alt",
        MaterialStyle::Acrylic => "acrylic",
        MaterialStyle::Solid => "solid",
    };
    let mat_opts: Vec<(&'static str, &'static str)> = if app.win_caps.supports_mica_alt {
        vec![
            ("mica", "Mica"),
            ("mica_alt", "Mica Alt"),
            ("acrylic", "Acrylic"),
            ("solid", tr(lang, "纯色实底", "純色實底", "Solid")),
        ]
    } else if app.win_caps.supports_mica {
        vec![
            ("mica", "Mica"),
            ("acrylic", "Acrylic"),
            ("solid", tr(lang, "纯色实底", "純色實底", "Solid")),
        ]
    } else {
        vec![
            ("acrylic", "Acrylic"),
            ("solid", tr(lang, "纯色实底", "純色實底", "Solid")),
        ]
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
        (AccentPreset::Windows, "app-ac-win", tr(lang, "跟随系统强调色", "跟隨系統強調色", "Follow Windows")),
        (AccentPreset::SkyBlue, "app-ac-sky", tr(lang, "天空蓝", "天空藍", "Sky Blue")),
        (AccentPreset::Emerald, "app-ac-em", tr(lang, "翡翠绿", "翡翠綠", "Emerald")),
        (AccentPreset::Violet, "app-ac-vi", tr(lang, "紫罗兰", "紫羅蘭", "Violet")),
        (AccentPreset::Amber, "app-ac-am", tr(lang, "琥珀橙", "琥珀橘", "Amber")),
        (AccentPreset::Rose, "app-ac-ro", tr(lang, "玫瑰粉", "玫瑰粉", "Rose")),
    ];

    v_flex()
        .w_full()
        .child(section_title(tr(lang, "外观与材质", "外觀與材質", "Appearance & Material"), cx))
        .child(
            card(cx)
                .child(setting_row(
                    tr(lang, "主题模式", "佈景主題模式", "Theme Mode"),
                    tr(lang, "跟随 Windows 系统设置或固定使用深色 / 浅色模式", "跟隨 Windows 系統設定或固定深色 / 淺色模式", "Follow Windows theme or lock Dark / Light mode"),
                    segmented_options(
                        "app-theme",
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
                        tr(lang, "切换 Windows 11 原生云母（Mica）、亚克力或纯色背景", "切換 Windows 11 原生雲母（Mica）、壓克力或純色背景", "Switch between native Mica, Mica Alt, Acrylic, or Solid backdrop")
                    } else {
                        tr(lang, "当前为 Windows 10，支持亚克力与纯色实底（已自动隐藏不支持的 Mica 材质）", "目前為 Windows 10，支援壓克力與純色實底", "Windows 10 detected: Acrylic and Solid supported (Mica hidden)")
                    },
                    segmented_options(
                        "app-mat",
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
                    format!("{} ({:.0} px)", tr(lang, "界面圆角大小", "介面圓角大小", "Corner Radius"), cfg.corner_radius_px),
                    tr_owned(
                        lang,
                        format!("同步调整主页面、卡片与内嵌控件的圆角半径（当前主页面/卡片 {:.0} px，控件 {:.0} px，范围 0–24 px）", cfg.corner_radius_px, cfg.control_radius_px()),
                        format!("同步調整主頁面、卡片與內嵌控制項的圓角半徑（目前主頁面/卡片 {:.0} px，控制項 {:.0} px，範圍 0–24 px）", cfg.corner_radius_px, cfg.control_radius_px()),
                        format!("Adjusts page, card, and control corners (page/cards {:.0} px, controls {:.0} px, range 0–24 px)", cfg.corner_radius_px, cfg.control_radius_px()),
                    ),
                    div().w(px(SLIDER_W)).child(Slider::new(&app.radius_slider)),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "深色背景色调", "深色背景色調", "Dark Surface Shade"),
                    tr(lang, "选择深色模式下的界面背景基调与对比度", "選擇深色模式下的介面背景基調與對比度", "Choose dark mode background tone and contrast"),
                    segmented_options(
                        "app-shade",
                        &[
                            ("slate", tr(lang, "午夜灰", "午夜灰", "Slate")),
                            ("zinc", tr(lang, "炭灰", "炭灰", "Zinc")),
                            ("obsidian", tr(lang, "黑曜石", "黑曜石", "Obsidian")),
                            ("oled", tr(lang, "纯黑", "純黑", "OLED")),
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
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "强调色融合程度", "強調色融合程度", "Surface Accent Tint"),
                    tr(lang, "控制背景画布、侧边栏与卡片融入主题强调色的比例", "控制背景畫布、側邊欄與卡片融入主題強調色的比例", "Blend accent tint softly across surfaces"),
                    segmented_options(
                        "app-tint",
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
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "布局密度", "版面密度", "Layout Density"),
                    tr(lang, "调整列表项的垂直间距与紧凑程度", "調整清單項目的垂直間距與緊湊程度", "Adjust vertical row spacing"),
                    segmented_options(
                        "app-density",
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
                    false,
                    cx,
                ))
                .child(switch_row(
                    "app-cat-colors",
                    tr(lang, "侧边栏彩色分类图标", "側邊欄彩色分類圖示", "Colored Sidebar Icons"),
                    tr(lang, "开启时各分类图标显示独立主题色，关闭则采用单色风格", "開啟時各分類圖示顯示獨立主題色，關閉則採用單色風格", "Show category-colored badges in the sidebar"),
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
                    tr(lang, "折叠侧边导航栏", "摺疊側邊導覽列", "Collapse Sidebar"),
                    tr(lang, "收起文字标签为紧凑图标栏，扩大主内容显示区域", "收起文字標籤為緊湊圖示列，擴大主內容顯示區域", "Compact sidebar into icon-only rail"),
                    cfg.sidebar_collapsed,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, w, cx| {
                        this.config.sidebar_collapsed = *checked;
                        this.apply_and_save_config(w, cx);
                    }),
                )),
        )
        .child(section_title(tr(lang, "软件主题强调色", "軟體主題強調色", "App Accent Color"), cx))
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

fn render_general(app: &SettingsApp, _window: &mut Window, cx: &mut Context<SettingsApp>) -> Div {
    let lang = app.lang();
    let lang_label = match app.config.language {
        AppLanguage::System => tr(lang, "跟随系统语言", "跟隨系統語言", "Follow System Language"),
        AppLanguage::ZhCn => "简体中文 (zh-CN)",
        AppLanguage::ZhTw => "繁體中文 (zh-TW)",
        AppLanguage::EnUs => "English (en-US)",
    };

    let dur = app.config.toast_duration_secs;
    let dur_label = if dur == 0 {
        tr(lang, "永久显示（需手动点击关闭）", "永久顯示（需手動點擊關閉）", "Permanent (manual close)").to_string()
    } else {
        tr_owned(
            lang,
            format!("{} 秒{}", dur, if dur == 6 { "（默认）" } else { "" }),
            format!("{} 秒{}", dur, if dur == 6 { "（預設）" } else { "" }),
            format!("{} s{}", dur, if dur == 6 { " (Default)" } else { "" }),
        )
    };

    v_flex()
        .w_full()
        .child(section_title(tr(lang, "显示语言", "顯示語言", "Display Language"), cx))
        .child(
            card(cx).child(setting_row(
                tr(lang, "界面显示语言", "介面顯示語言", "Interface Language"),
                tr(lang, "选择本软件的界面语言，默认自动跟随 Windows 系统语言", "選擇本軟體的介面語言，預設自動跟隨 Windows 系統語言", "Select interface language (defaults to Windows language)"),
                dropdown_trigger(
                    "appset-lang-dd",
                    lang_label,
                    DROPDOWN_W,
                    cx,
                    cx.listener(|this, _, window, cx| {
                        this.open_language_picker(window, cx);
                    }),
                ),
                true,
                cx,
            )),
        )
        .child(section_title(tr(lang, "右下角提示通知", "右下角提示通知", "Toast Notifications"), cx))
        .child(
            card(cx)
                .child(setting_row(
                    tr(lang, "提示框停留时间", "提示框停留時間", "Toast Display Duration"),
                    tr(lang, "自定义操作反馈提示框的自动关闭时长（默认 6 秒，可设为永久显示）", "自訂操作回饋提示框的自動關閉時長（預設 6 秒，可設為永久顯示）", "Auto-dismiss duration for notifications (default 6s, or Permanent)"),
                    dropdown_trigger(
                        "appset-toast-dd",
                        dur_label,
                        DROPDOWN_W,
                        cx,
                        cx.listener(|this, _, window, cx| {
                            this.open_toast_duration_picker(window, cx);
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "预览提示通知效果", "預覽提示通知效果", "Test Notification"),
                    tr(lang, "点击发送一条示例提示，测试停留时长与单次点击关闭效果", "點擊發送一條範例提示，測試停留時長與單次點擊關閉效果", "Send a sample toast to preview duration and close button"),
                    subtle_action_button(
                        "appset-test-toast",
                        tr(lang, "发送测试提示", "發送測試提示", "Show Sample Toast"),
                        Some(IconName::Bell),
                        cx,
                        cx.listener(|this, _, _, cx| {
                            let l = this.lang();
                            let secs = this.config.toast_duration_secs;
                            let msg = if secs == 0 {
                                tr(
                                    l,
                                    "示例提示：当前设为永久显示，点击右侧 × 可立即关闭",
                                    "範例提示：目前設為永久顯示，點擊右側 × 可立即關閉",
                                    "Sample toast: set to Permanent; click × on the right to dismiss",
                                ).to_string()
                            } else {
                                tr_owned(
                                    l,
                                    format!("示例提示：将在 {} 秒后自动消失，也可点击右侧 × 立即关闭", secs),
                                    format!("範例提示：將在 {} 秒後自動消失，亦可點擊右側 × 立即關閉", secs),
                                    format!("Sample toast: auto-closes in {} s, or click × to dismiss", secs),
                                )
                            };
                            this.toast_ok(msg, cx);
                        }),
                    ),
                    true,
                    cx,
                )),
        )
}

fn render_integration(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
    let lang = app.lang();
    let intg = &app.integration;
    let full_takeover_on = intg.ms_settings_intercepted && intg.desktop_context_intercepted;

    v_flex()
        .w_full()
        .child(section_title(tr(lang, "开机启动与快捷键", "開機啟動與快速鍵", "Startup & Hotkey"), cx))
        .child(
            card(cx)
                .child(switch_row(
                    "as-resident-tray",
                    tr(
                        lang,
                        "后台极速唤醒（关闭窗口时隐藏到系统托盘）",
                        "背景極速喚醒（關閉視窗時隱藏至系統匣）",
                        "Instant Wake (Keep Resident in System Tray)",
                    ),
                    tr(
                        lang,
                        "关闭窗口时自动释放多余内存并常驻后台，使 Win + I 与 Smooth / 右键入口实现 <20ms 秒开（可从托盘右键彻底退出）",
                        "關閉視窗時自動釋放多餘記憶體並常駐背景，讓 Win + I 與 Smooth / 右鍵入口實現 <20ms 秒開（可從系統匣右鍵徹底結束）",
                        "Trim unused RAM and stay warm in system tray on close so Win + I & Smooth wake in <20ms (quit anytime from tray)",
                    ),
                    app.config.keep_resident_in_background,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.config.keep_resident_in_background = v;
                        this.save_config_async(cx);
                        if v {
                            rws_win_api::tray::start_tray_icon(this.ipc_tx.clone());
                        } else {
                            rws_win_api::tray::stop_tray_icon();
                        }
                        let l = this.lang();
                        this.toast_ok(
                            if v {
                                tr(
                                    l,
                                    "已开启后台极速唤醒：关闭窗口将隐藏到托盘，下次 Win + I 秒开",
                                    "已開啟背景極速喚醒：關閉視窗將隱藏至系統匣，下次 Win + I 秒開",
                                    "Instant wake enabled: closing hides to tray for instant Win + I wake",
                                )
                            } else {
                                tr(
                                    l,
                                    "已关闭后台驻留：点击关闭按钮将直接退出程序",
                                    "已關閉背景常駐：點擊關閉按鈕將直接結束程式",
                                    "Resident mode disabled: closing will fully exit the app",
                                )
                            },
                            cx,
                        );
                    }),
                ))
                .child(switch_row(
                    "as-app-autostart",
                    tr(lang, "开机静默预热启动本软件", "開機靜默預熱啟動本軟體", "Pre-warm in Background at Startup"),
                    tr(lang, "登录 Windows 时静默常驻后台托盘，开机后首次按 Win + I 即可秒出", "登入 Windows 時靜默常駐背景系統匣，開機後首次按 Win + I 即可秒開", "Silently pre-warm in system tray at login so even the first Win + I opens instantly"),
                    intg.app_autostart,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.config.autostart_app = v;
                        this.save_config_async(cx);
                        cx.spawn(async move |this, cx| {
                            let (res, st) = cx
                                .background_executor()
                                .spawn(async move {
                                    let r = integration::set_app_autostart(v);
                                    (r, integration::query_integration_state())
                                })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                this.integration = st;
                                let l = this.lang();
                                match res {
                                    Ok(()) => this.toast_ok(
                                        if v {
                                            tr(l, "已开启开机自动启动", "已開啟開機自動啟動", "Startup launch enabled")
                                        } else {
                                            tr(l, "已关闭开机自动启动", "已關閉開機自動啟動", "Startup launch disabled")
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
                    "as-win-i",
                    tr(lang, "接管 Win + I 快捷键", "接管 Win + I 快速鍵", "Intercept Win + I Hotkey"),
                    tr(lang, "按下 Win + I 时直接唤起本软件，替代系统默认设置", "按下 Win + I 時直接喚起本軟體，替代系統預設設定", "Open RustWinSettings instead of stock Settings on Win + I"),
                    intg.hotkey_daemon_running,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        this.set_win_i_interception(*checked, cx);
                    }),
                ))
                .child(switch_row(
                    "as-hotkey-autostart",
                    tr(lang, "开机自动启动快捷键守护服务", "開機自動啟動快速鍵守護服務", "Auto-start Hotkey Daemon"),
                    tr(lang, "后台轻量守护 Win + I 快捷键，开机即生效", "背景輕量守護 Win + I 快速鍵，開機即生效", "Keep Win + I interception active automatically after login"),
                    intg.hotkey_autostart,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.config.autostart_hotkey_daemon = v;
                        this.save_config_async(cx);
                        cx.spawn(async move |this, cx| {
                            let (res, st) = cx
                                .background_executor()
                                .spawn(async move {
                                    let r = integration::set_hotkey_autostart(v);
                                    (r, integration::query_integration_state())
                                })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                this.integration = st;
                                let l = this.lang();
                                match res {
                                    Ok(()) => this.toast_ok(
                                        tr(l, "已更新快捷键守护开机自启设置", "已更新快速鍵守護開機自啟設定", "Hotkey daemon autostart updated"),
                                        cx,
                                    ),
                                    Err(e) => this.toast_err(format!("{}", e), cx),
                                }
                            });
                        })
                        .detach();
                    }),
                )),
        )
        .child(section_title(tr(lang, "全面接管系统设置入口（用户级安全可逆）", "全面接管系統設定入口（使用者級安全可逆）", "System Settings Takeover (Reversible)"), cx))
        .child(
            card(cx)
                .child(switch_row(
                    "as-ms-settings",
                    tr(lang, "接管 ms-settings: 系统设置协议", "接管 ms-settings: 系統設定通訊協定", "Intercept ms-settings: Protocol"),
                    tr(lang, "拦截应用、控制面板及系统链接并自动跳转至本软件对应功能子页", "攔截應用程式、控制台及系統連結並自動跳轉至對應子頁", "Route system settings URIs directly to matching pages in RustWinSettings"),
                    intg.ms_settings_intercepted,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.config.intercept_ms_settings = v;
                        this.save_config_async(cx);
                        cx.spawn(async move |this, cx| {
                            let (res, st) = cx
                                .background_executor()
                                .spawn(async move {
                                    let r = integration::set_ms_settings_intercepted(v);
                                    (r, integration::query_integration_state())
                                })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                this.integration = st;
                                let l = this.lang();
                                match res {
                                    Ok(()) => this.toast_ok(
                                        if v {
                                            tr(l, "已开启 ms-settings: 协议接管", "已開啟 ms-settings: 通訊協定接管", "ms-settings: takeover enabled")
                                        } else {
                                            tr(l, "已恢复默认 ms-settings: 协议", "已還原預設 ms-settings: 通訊協定", "Default ms-settings: protocol restored")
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
                    "as-desktop-ctx",
                    tr(lang, "接管桌面右键「显示设置」与「个性化」", "接管桌面右鍵「顯示設定」與「個人化」", "Intercept Desktop Right-Click Display & Personalize"),
                    tr(lang, "右键桌面点击「显示设置」直达显示页，点击「个性化」直达个性化页（经典菜单完全生效）", "右鍵桌面點擊「顯示設定」直達顯示頁，「個人化」直達個人化頁", "Route Desktop Display Settings & Personalize directly to matching tabs"),
                    intg.desktop_context_intercepted,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.config.intercept_desktop_context = v;
                        this.save_config_async(cx);
                        cx.spawn(async move |this, cx| {
                            let (res, st) = cx
                                .background_executor()
                                .spawn(async move {
                                    let r = integration::set_desktop_context_intercepted(v);
                                    (r, integration::query_integration_state())
                                })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                this.integration = st;
                                let l = this.lang();
                                match res {
                                    Ok(()) => this.toast_ok(
                                        if v {
                                            tr(l, "已接管桌面右键「显示设置」与「个性化」", "已接管桌面右鍵「顯示設定」與「個人化」", "Desktop right-click entries intercepted")
                                        } else {
                                            tr(l, "已还原桌面右键默认入口", "已還原桌面右鍵預設入口", "Desktop right-click defaults restored")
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
                .child(setting_row(
                    tr(lang, "一键全面接管", "一鍵全面接管", "One-Click Full Takeover"),
                    tr(lang, "同时启用 Win + I、ms-settings: 协议与桌面右键「显示设置 / 个性化」接管", "同時啟用 Win + I、ms-settings: 協定與桌面右鍵接管", "Enable Win + I, ms-settings:, and Desktop right-click routing together"),
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(status_pill(
                            if full_takeover_on {
                                tr(lang, "已全面接管", "已全面接管", "Active")
                            } else {
                                tr(lang, "部分/未接管", "部分/未接管", "Partial / Off")
                            },
                            full_takeover_on,
                            cx,
                        ))
                        .child(primary_action_button(
                            "as-full-on",
                            if full_takeover_on {
                                tr(lang, "重新应用", "重新套用", "Re-apply")
                            } else {
                                tr(lang, "一键开启", "一鍵開啟", "Enable All")
                            },
                            None,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                this.config.intercept_win_i = true;
                                this.config.autostart_hotkey_daemon = true;
                                this.config.intercept_ms_settings = true;
                                this.config.intercept_desktop_context = true;
                                this.save_config_async(cx);
                                cx.spawn(async move |this, cx| {
                                    let (res, st) = cx
                                        .background_executor()
                                        .spawn(async {
                                            let r = integration::set_full_system_takeover(true);
                                            (r, integration::query_integration_state())
                                        })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        let l = this.lang();
                                        this.integration = st;
                                        match res {
                                            Ok(()) => this.toast_ok(
                                                tr(l, "已全面接管 Win + I、系统协议与桌面右键入口", "已全面接管 Win + I、系統協定與桌面右鍵入口", "Full system takeover enabled"),
                                                cx,
                                            ),
                                            Err(e) => this.toast_err(format!("{}", e), cx),
                                        }
                                    });
                                })
                                .detach();
                            }),
                        )),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "当前运行权限状态", "目前執行權限狀態", "Current Privilege Level"),
                    if app.integration.is_elevated {
                        tr(lang, "已具备管理员权限，可完整修改防火墙、内核隔离、可选功能与系统更新设置", "已具備系統管理員權限，可完整修改防火牆、核心隔離、選用功能與更新設定", "Running as Administrator with full access to all system settings")
                    } else {
                        tr(lang, "当前为标准权限，部分系统级开关（防火墙/内核隔离/开发者模式）需要管理员权限", "目前為標準權限，部分系統級開關需要系統管理員權限", "Running as standard user; some system-wide settings require Administrator")
                    },
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(status_pill(
                            if app.integration.is_elevated {
                                tr(lang, "管理员权限", "系統管理員", "Administrator")
                            } else {
                                tr(lang, "标准用户", "標準使用者", "Standard User")
                            },
                            app.integration.is_elevated,
                            cx,
                        ))
                        .when(!app.integration.is_elevated, |row| {
                            row.child(primary_action_button(
                                "as-relaunch-admin",
                                tr(lang, "以管理员重启", "以管理員重啟", "Relaunch as Admin"),
                                Some(IconName::Shield),
                                cx,
                                cx.listener(|this, _, _, cx| {
                                    if let Ok(exe) = std::env::current_exe() {
                                        if let Err(e) = rws_win_api::reg::shell_execute_runas(
                                            &exe.to_string_lossy(),
                                            None,
                                        ) {
                                            this.toast_err(format!("{}", e), cx);
                                        } else {
                                            this.quit_application(cx);
                                        }
                                    }
                                }),
                            ))
                        }),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "还原系统默认设置入口", "還原系統預設設定入口", "Restore Windows Defaults"),
                    tr(lang, "停止守护进程并清除全部协议与右键覆盖，随时完整恢复 Windows 原生设置", "停止守護程序並清除全部覆蓋設定，完整還原 Windows 原生設定", "Stop daemon and remove all HKCU overrides cleanly"),
                    h_flex()
                        .gap_2()
                        .child(subtle_action_button(
                            "as-open-native",
                            tr(lang, "打开原版设置", "開啟原版設定", "Open Stock Settings"),
                            None,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                if let Err(e) = integration::open_true_native_settings() {
                                    this.toast_err(format!("{}", e), cx);
                                }
                            }),
                        ))
                        .child(danger_action_button(
                            "as-restore-all",
                            tr(lang, "一键还原", "一鍵還原", "Restore All"),
                            Some(IconName::RotateCcw),
                            cx,
                            cx.listener(|this, _, _, cx| {
                                this.config.intercept_win_i = false;
                                this.config.intercept_ms_settings = false;
                                this.config.intercept_desktop_context = false;
                                this.config.autostart_hotkey_daemon = false;
                                this.config.autostart_app = false;
                                this.save_config_async(cx);
                                cx.spawn(async move |this, cx| {
                                    let st = cx
                                        .background_executor()
                                        .spawn(async {
                                            let _ = integration::restore_all_native_settings();
                                            integration::query_integration_state()
                                        })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        let l = this.lang();
                                        this.integration = st;
                                        this.toast_ok(
                                            tr(l, "已完整还原 Windows 默认设置入口", "已完整還原 Windows 預設設定入口", "Windows default Settings entry points restored"),
                                            cx,
                                        );
                                    });
                                })
                                .detach();
                            }),
                        )),
                    true,
                    cx,
                )),
        )
}

fn render_maintenance(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
    let lang = app.lang();
    v_flex()
        .w_full()
        .child(section_title(tr(lang, "更新与初始向导", "更新與初始精靈", "Updates & Onboarding"), cx))
        .child(
            card(cx)
                .child(switch_row(
                    "as-auto-upd",
                    tr(lang, "启动时自动检查新版本", "啟動時自動檢查新版本", "Check for Updates on Startup"),
                    tr(lang, "在后台静默检测新版本发布，不影响启动速度", "在背景靜默偵測新版本發布，不影響啟動速度", "Silently check GitHub releases in the background"),
                    app.config.auto_check_updates,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        this.config.auto_check_updates = *checked;
                        this.save_config_async(cx);
                        let l = this.lang();
                        this.toast_ok(
                            tr(l, "已更新自动检查更新偏好", "已更新自動檢查更新偏好", "Auto-update preference updated"),
                            cx,
                        );
                    }),
                ))
                .child(setting_row(
                    tr(lang, "重新运行初始设置向导", "重新執行初始設定精靈", "Re-run Setup Wizard"),
                    tr(lang, "再次打开首次启动引导界面，重新配置外观与接管选项", "再次開啟首次啟動引導介面", "Open the first-run onboarding wizard again"),
                    subtle_action_button(
                        "as-rerun-ob",
                        tr(lang, "运行引导", "執行引導", "Open Wizard"),
                        Some(IconName::Sparkles),
                        cx,
                        cx.listener(|this, _, _, cx| {
                            this.show_onboarding = true;
                            this.onboarding_step = 0;
                            cx.notify();
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "查看版本更新日志", "檢視版本更新記錄", "View Changelog"),
                    tr(lang, "展示当前版本的新增功能与重点体验优化", "展示目前版本的新增功能與重點優化", "View What's New for the current version"),
                    subtle_action_button(
                        "as-whats-new",
                        tr(lang, "查看更新日志", "檢視更新記錄", "What's New"),
                        None,
                        cx,
                        cx.listener(|this, _, _, cx| {
                            this.show_whats_new = true;
                            cx.notify();
                        }),
                    ),
                    true,
                    cx,
                )),
        )
}
