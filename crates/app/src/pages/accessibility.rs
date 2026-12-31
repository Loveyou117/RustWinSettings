use crate::app::SettingsApp;
use crate::ui::{
    card, color_swatch, page_header, section_title, segmented_options, setting_row, status_pill,
    subtle_action_button, switch_row,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, Icon, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::{NavPage, tr, tr_owned};
use rws_win_api::{accessibility, native_pages, pers_apps_full, user_media_full};

pub fn render(
    app: &mut SettingsApp,
    window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let lang = app.lang();
    let a = &app.accessibility;
    let cf = &app.color_filter;
    let scale_cur = match a.text_scale_percent {
        100 => "100",
        115 => "115",
        125 => "125",
        150 => "150",
        175 => "175",
        _ => "100",
    };
    let cursor_cur = match a.cursor_size {
        1 => "1",
        2 => "2",
        3 => "3",
        4 => "4",
        5 => "5",
        _ => "1",
    };
    let filter_cur = match cf.filter_type {
        1 => "1",
        2 => "2",
        3 => "3",
        4 => "4",
        5 => "5",
        _ => "0",
    };

    let es = cx.entity().clone();
    let ec = cx.entity().clone();
    let ef = cx.entity().clone();
    let e_cstyle = cx.entity().clone();
    let e_flash = cx.entity().clone();
    let cstyle_cur = match app.a11y_extras.cursor_style {
        1 => "1",
        2 => "2",
        3 => "3",
        _ => "0",
    };
    let flash_cur = match app.a11y_extras.audio_flash_mode {
        1 => "1",
        2 => "2",
        3 => "3",
        _ => "0",
    };
    let cursor_swatches: [(&'static str, &'static str, (u8, u8, u8)); 5] = [
        ("cur-c-lime", tr(lang, "荧光绿", "螢光綠", "Lime"), (166, 255, 0)),
        ("cur-c-yellow", tr(lang, "明黄", "明黃", "Yellow"), (255, 215, 0)),
        ("cur-c-cyan", tr(lang, "青蓝", "青藍", "Cyan"), (0, 210, 255)),
        ("cur-c-magenta", tr(lang, "洋红", "洋紅", "Magenta"), (255, 64, 180)),
        ("cur-c-orange", tr(lang, "亮橙", "亮橙", "Orange"), (255, 128, 0)),
    ];

    v_flex()
        .w_full()
        .child(page_header(
            NavPage::Accessibility.title_loc(lang),
            NavPage::Accessibility.subtitle_loc(lang),
            None,
            cx,
        ))
        .child(section_title(
            tr(lang, "视觉与听觉", "視覺與聽覺", "Vision & Hearing"),
            cx,
        ))
        .child(
            card(cx)
                .child(setting_row(
                    tr_owned(
                        lang,
                        format!("文本大小（{}%）", a.text_scale_percent),
                        format!("文字大小（{}%）", a.text_scale_percent),
                        format!("Text size ({}%)", a.text_scale_percent),
                    ),
                    tr(
                        lang,
                        "调整 Windows 系统与应用中的全局文字显示比例",
                        "調整 Windows 系統與應用程式中的全域文字顯示比例",
                        "Scale text across Windows and modern apps",
                    ),
                    segmented_options(
                        "a11y-scale",
                        &[
                            ("100", "100%"),
                            ("115", "115%"),
                            ("125", "125%"),
                            ("150", "150%"),
                            ("175", "175%"),
                        ],
                        scale_cur,
                        window,
                        cx,
                        move |val, _, app_cx| {
                            let pct: u32 = val.parse().unwrap_or(100);
                            es.update(app_cx, |this, cx| {
                                let prev = this.accessibility.text_scale_percent;
                                this.accessibility.text_scale_percent = pct;
                                cx.notify();
                                cx.spawn(async move |this, cx| {
                                    let res = cx
                                        .background_executor()
                                        .spawn(async move { accessibility::set_text_scale(pct) })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        let l = this.lang();
                                        match res {
                                            Ok(()) => this.toast_ok(
                                                tr_owned(
                                                    l,
                                                    format!("全局文本大小已设为 {}%", pct),
                                                    format!("全域文字大小已設為 {}%", pct),
                                                    format!("Text size set to {}%", pct),
                                                ),
                                                cx,
                                            ),
                                            Err(e) => {
                                                this.accessibility.text_scale_percent = prev;
                                                this.toast_err(format!("{}", e), cx);
                                            }
                                        }
                                    });
                                })
                                .detach();
                            });
                        },
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr_owned(
                        lang,
                        format!("鼠标指针大小（级别 {}）", a.cursor_size),
                        format!("滑鼠指標大小（級別 {}）", a.cursor_size),
                        format!("Mouse pointer size (Level {})", a.cursor_size),
                    ),
                    tr(
                        lang,
                        "立即调整系统鼠标指针尺寸，提升高分辨率屏幕下的辨识度",
                        "立即調整系統滑鼠指標尺寸，提升高解析度螢幕下的辨識度",
                        "Resize the live Windows mouse cursor immediately",
                    ),
                    segmented_options(
                        "a11y-cursor",
                        &[
                            ("1", tr(lang, "标准", "標準", "Normal")),
                            ("2", tr(lang, "中", "中", "Medium")),
                            ("3", tr(lang, "大", "大", "Large")),
                            ("4", tr(lang, "较大", "較大", "XL")),
                            ("5", tr(lang, "超大", "超大", "XXL")),
                        ],
                        cursor_cur,
                        window,
                        cx,
                        move |val, _, app_cx| {
                            let sz: u32 = val.parse().unwrap_or(1);
                            ec.update(app_cx, |this, cx| {
                                let prev = this.accessibility.cursor_size;
                                this.accessibility.cursor_size = sz;
                                cx.notify();
                                cx.spawn(async move |this, cx| {
                                    let res = cx
                                        .background_executor()
                                        .spawn(async move { accessibility::set_cursor_size(sz) })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        let l = this.lang();
                                        match res {
                                            Ok(()) => this.toast_ok(
                                                tr_owned(
                                                    l,
                                                    format!("鼠标指针大小已设为级别 {}", sz),
                                                    format!("滑鼠指標大小已設為級別 {}", sz),
                                                    format!("Mouse pointer size set to level {}", sz),
                                                ),
                                                cx,
                                            ),
                                            Err(e) => {
                                                this.accessibility.cursor_size = prev;
                                                this.toast_err(format!("{}", e), cx);
                                            }
                                        }
                                    });
                                })
                                .detach();
                            });
                        },
                    ),
                    false,
                    cx,
                ))
                .when(app.a11y_extras.is_custom_cursor_scheme, |c| {
                    let scheme_name = app.a11y_extras.active_cursor_scheme.clone();
                    c.child(
                        h_flex()
                            .w_full()
                            .px_4()
                            .py_3()
                            .bg(cx.theme().warning.opacity(0.10))
                            .border_b_1()
                            .border_color(cx.theme().warning.opacity(0.32))
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                h_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .items_center()
                                    .gap_2p5()
                                    .child(
                                        Icon::new(IconName::TriangleAlert)
                                            .size(px(16.0))
                                            .text_color(cx.theme().warning),
                                    )
                                    .child(
                                        v_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .gap_0p5()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_semibold()
                                                    .text_color(cx.theme().foreground)
                                                    .child(tr_owned(
                                                        lang,
                                                        format!("检测到自定义鼠标光标方案「{}」", scheme_name),
                                                        format!("偵測到自訂滑鼠游標方案「{}」", scheme_name),
                                                        format!("Custom cursor scheme \"{}\" is active", scheme_name),
                                                    )),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child(tr(
                                                        lang,
                                                        "第三方或非默认光标会覆盖 Windows 的指针样式（白色/黑色/反色/彩色）设置；如需生效请先恢复 Windows 默认光标。",
                                                        "第三方或非預設游標會覆蓋 Windows 的指標樣式設定；如需生效請先還原 Windows 預設游標。",
                                                        "Custom cursor files override Windows pointer styles (White/Black/Inverted/Custom). Restore default cursors to use pointer styles.",
                                                    )),
                                            ),
                                    ),
                            )
                            .child(subtle_action_button(
                                "a11y-restore-default-cursor",
                                tr(lang, "恢复默认光标", "還原預設游標", "Restore Default"),
                                Some(IconName::RotateCcw),
                                cx,
                                cx.listener(|_this, _, _, cx| {
                                    cx.spawn(async move |this, cx| {
                                        let res = cx
                                            .background_executor()
                                            .spawn(async {
                                                pers_apps_full::apply_cursor_scheme("Windows 默认", "")
                                            })
                                            .await;
                                        let _ = this.update(cx, |this, cx| {
                                            let l = this.lang();
                                            match res {
                                                Ok(()) => {
                                                    this.a11y_extras.is_custom_cursor_scheme = false;
                                                    this.a11y_extras.active_cursor_scheme =
                                                        "Windows 默认".into();
                                                    this.active_cursor_scheme =
                                                        "Windows 默认".into();
                                                    this.toast_ok(
                                                        tr(
                                                            l,
                                                            "已恢复 Windows 默认鼠标光标，现在可以自由切换指针样式",
                                                            "已還原 Windows 預設滑鼠游標，現在可自由切換指標樣式",
                                                            "Restored default Windows cursors; pointer styles are now active",
                                                        ),
                                                        cx,
                                                    );
                                                }
                                                Err(e) => this.toast_err(format!("{}", e), cx),
                                            }
                                        });
                                    })
                                    .detach();
                                }),
                            )),
                    )
                })
                .child(setting_row(
                    tr(lang, "鼠标指针样式", "滑鼠指標樣式", "Mouse pointer style"),
                    tr(
                        lang,
                        "在白色、黑色、反色或高对比彩色鼠标指针方案之间即时切换",
                        "在白色、黑色、反色或高對比彩色滑鼠指標之間即時切換",
                        "Switch between White, Black, Inverted, or Custom colored pointer",
                    ),
                    segmented_options(
                        "a11y-cur-style",
                        &[
                            ("0", tr(lang, "白色", "白色", "White")),
                            ("1", tr(lang, "黑色", "黑色", "Black")),
                            ("2", tr(lang, "反色", "反轉", "Inverted")),
                            ("3", tr(lang, "自定义彩色", "自訂彩色", "Custom")),
                        ],
                        cstyle_cur,
                        window,
                        cx,
                        move |val, _, app_cx| {
                            let st: u32 = val.parse().unwrap_or(0);
                            e_cstyle.update(app_cx, |this, cx| {
                                this.a11y_extras.cursor_style = st;
                                let rgb = this.a11y_extras.cursor_color_rgb;
                                let custom_active = this.a11y_extras.is_custom_cursor_scheme;
                                let custom_name = this.a11y_extras.active_cursor_scheme.clone();
                                cx.notify();
                                cx.spawn(async move |this, cx| {
                                    let res = cx
                                        .background_executor()
                                        .spawn(async move {
                                            user_media_full::set_cursor_style_and_color(st, rgb)
                                        })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        let l = this.lang();
                                        match res {
                                            Ok(()) => {
                                                if custom_active {
                                                    this.toast_ok(
                                                        tr_owned(
                                                            l,
                                                            format!("已保存指针样式，但当前正在使用自定义光标「{}」，点击上方「恢复默认光标」后立即生效", custom_name),
                                                            format!("已儲存指標樣式，但目前正使用自訂游標「{}」，點擊上方「還原預設游標」後立即生效", custom_name),
                                                            format!("Saved style, but custom cursor \"{}\" overrides it. Click Restore Default above.", custom_name),
                                                        ),
                                                        cx,
                                                    );
                                                } else {
                                                    this.toast_ok(
                                                        tr(l, "鼠标指针样式已更新", "滑鼠指標樣式已更新", "Mouse pointer style updated"),
                                                        cx,
                                                    );
                                                }
                                            }
                                            Err(e) => this.toast_err(format!("{}", e), cx),
                                        }
                                    });
                                })
                                .detach();
                            });
                        },
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "自定义指针高亮色", "自訂指標醒目色", "Custom pointer color"),
                    tr(lang, "点击色块自动启用彩色指针并应用所选高可见度配色", "點擊色塊自動啟用彩色指標並套用所選高能見度配色", "Click a swatch to apply custom pointer color"),
                    h_flex()
                        .gap_1p5()
                        .flex_wrap()
                        .children(cursor_swatches.into_iter().map(|(id, lbl, (r, g, b))| {
                            let col: Hsla = Rgba {
                                r: r as f32 / 255.0,
                                g: g as f32 / 255.0,
                                b: b as f32 / 255.0,
                                a: 1.0,
                            }
                            .into();
                            let sel = app.a11y_extras.cursor_style == 3
                                && app.a11y_extras.cursor_color_rgb == (r, g, b);
                            color_swatch(
                                id,
                                col,
                                lbl,
                                sel,
                                cx,
                                cx.listener(move |this, _, _, cx| {
                                    this.a11y_extras.cursor_style = 3;
                                    this.a11y_extras.cursor_color_rgb = (r, g, b);
                                    let custom_active = this.a11y_extras.is_custom_cursor_scheme;
                                    let custom_name = this.a11y_extras.active_cursor_scheme.clone();
                                    cx.notify();
                                    cx.spawn(async move |this, cx| {
                                        let res = cx
                                            .background_executor()
                                            .spawn(async move {
                                                user_media_full::set_cursor_style_and_color(3, (r, g, b))
                                            })
                                            .await;
                                        let _ = this.update(cx, |this, cx| {
                                            let l = this.lang();
                                            match res {
                                                Ok(()) => {
                                                    if custom_active {
                                                        this.toast_ok(
                                                            tr_owned(
                                                                l,
                                                                format!("指针高亮色已设为「{}」，因自定义光标「{}」生效中，恢复默认光标后可见", lbl, custom_name),
                                                                format!("指標醒目色已設為「{}」，因自訂游標「{}」生效中，還原預設游標後可見", lbl, custom_name),
                                                                format!("Color set to \"{}\", overridden by custom cursor \"{}\"", lbl, custom_name),
                                                            ),
                                                            cx,
                                                        );
                                                    } else {
                                                        this.toast_ok(
                                                            tr_owned(
                                                                l,
                                                                format!("鼠标指针颜色已设为「{}」", lbl),
                                                                format!("滑鼠指標顏色已設為「{}」", lbl),
                                                                format!("Pointer color set to \"{}\"", lbl),
                                                            ),
                                                            cx,
                                                        );
                                                    }
                                                }
                                                Err(e) => this.toast_err(format!("{}", e), cx),
                                            }
                                        });
                                    })
                                    .detach();
                                }),
                            )
                        })),
                    false,
                    cx,
                ))
                .child(switch_row(
                    "a11y-anim",
                    tr(lang, "动画效果", "動畫效果", "Animation effects"),
                    tr(
                        lang,
                        "控制 Windows 窗口最小化、切换与菜单展开过渡动画",
                        "控制 Windows 視窗最小化、切換與功能表展開過渡動畫",
                        "Enable window minimize/maximize and UI transition animations",
                    ),
                    a.animations_enabled,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        let prev = this.accessibility.animations_enabled;
                        this.accessibility.animations_enabled = v;
                        cx.notify();
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move { accessibility::set_animations_enabled(v) })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                match res {
                                    Ok(()) => this.toast_ok(
                                        tr(
                                            l,
                                            if v { "已开启系统动画效果" } else { "已关闭系统动画效果" },
                                            if v { "已開啟系統動畫效果" } else { "已關閉系統動畫效果" },
                                            if v { "Animation effects enabled" } else { "Animation effects disabled" },
                                        ),
                                        cx,
                                    ),
                                    Err(e) => {
                                        this.accessibility.animations_enabled = prev;
                                        this.toast_err(format!("{}", e), cx);
                                    }
                                }
                            });
                        })
                        .detach();
                    }),
                ))
                .child(switch_row(
                    "a11y-scroll",
                    tr(lang, "始终显示滚动条", "永遠顯示捲軸", "Always show scrollbars"),
                    tr(
                        lang,
                        "避免系统在静止时自动隐藏窗口滚动条",
                        "避免系統在靜止時自動隱藏視窗捲軸",
                        "Prevent Windows apps from automatically hiding scrollbars",
                    ),
                    a.always_show_scrollbars,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        let prev = this.accessibility.always_show_scrollbars;
                        this.accessibility.always_show_scrollbars = v;
                        cx.notify();
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move { accessibility::set_always_show_scrollbars(v) })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                match res {
                                    Ok(()) => this.toast_ok(
                                        tr(
                                            l,
                                            if v { "已开启始终显示滚动条" } else { "已恢复自动隐藏滚动条" },
                                            if v { "已開啟永遠顯示捲軸" } else { "已恢復自動隱藏捲軸" },
                                            if v { "Scrollbars will always stay visible" } else { "Scrollbars will auto-hide" },
                                        ),
                                        cx,
                                    ),
                                    Err(e) => {
                                        this.accessibility.always_show_scrollbars = prev;
                                        this.toast_err(format!("{}", e), cx);
                                    }
                                }
                            });
                        })
                        .detach();
                    }),
                ))
                .child(switch_row(
                    "a11y-mono",
                    tr(lang, "单声道音频", "單聲道音訊", "Mono audio"),
                    tr(
                        lang,
                        "将左右音频声道合并为单一通道实时输出",
                        "將左右音訊聲道合併為單一通道即時輸出",
                        "Combine left and right audio channels into one live channel",
                    ),
                    a.mono_audio,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        let prev = this.accessibility.mono_audio;
                        this.accessibility.mono_audio = v;
                        cx.notify();
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move { accessibility::set_mono_audio(v) })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                match res {
                                    Ok(()) => this.toast_ok(
                                        tr(
                                            l,
                                            if v { "已开启单声道音频" } else { "已关闭单声道音频（恢复立体声）" },
                                            if v { "已開啟單聲道音訊" } else { "已關閉單聲道音訊（恢復立體聲）" },
                                            if v { "Mono audio enabled" } else { "Mono audio disabled (stereo)" },
                                        ),
                                        cx,
                                    ),
                                    Err(e) => {
                                        this.accessibility.mono_audio = prev;
                                        this.toast_err(format!("{}", e), cx);
                                    }
                                }
                            });
                        })
                        .detach();
                    }),
                ))
                .child(setting_row(
                    tr(lang, "音频视觉闪烁提醒", "音訊視覺閃爍提醒", "Flash my screen during audio notifications"),
                    tr(
                        lang,
                        "当系统发出提示音时同步以视觉闪烁方式提醒（适合听障或静音环境）",
                        "當系統發出提示音時同步以視覺閃爍方式提醒（適合聽障或靜音環境）",
                        "Visually flash title bar, window, or entire screen on system audio alerts",
                    ),
                    segmented_options(
                        "a11y-audio-flash",
                        &[
                            ("0", tr(lang, "关闭", "關閉", "Off")),
                            ("1", tr(lang, "标题栏", "標題列", "Title bar")),
                            ("2", tr(lang, "活动窗口", "作用中視窗", "Window")),
                            ("3", tr(lang, "整个屏幕", "整個螢幕", "Screen")),
                        ],
                        flash_cur,
                        window,
                        cx,
                        move |val, _, app_cx| {
                            let mode: u32 = val.parse().unwrap_or(0);
                            e_flash.update(app_cx, |this, cx| {
                                let prev = this.a11y_extras.audio_flash_mode;
                                this.a11y_extras.audio_flash_mode = mode;
                                cx.notify();
                                cx.spawn(async move |this, cx| {
                                    let res = cx
                                        .background_executor()
                                        .spawn(async move { user_media_full::set_audio_flash_mode(mode) })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        let l = this.lang();
                                        match res {
                                            Ok(()) => this.toast_ok(
                                                tr(l, "已更新音频视觉闪烁提醒", "已更新音訊視覺閃爍提醒", "Visual audio alert updated"),
                                                cx,
                                            ),
                                            Err(e) => {
                                                this.a11y_extras.audio_flash_mode = prev;
                                                this.toast_err(format!("{}", e), cx);
                                            }
                                        }
                                    });
                                })
                                .detach();
                            });
                        },
                    ),
                    true,
                    cx,
                )),
        )
        .child(section_title(
            tr(lang, "放大镜、讲述人与实时语音辅助", "放大鏡、朗讀程式與即時語音輔助", "Magnifier, Narrator & Speech Tools"),
            cx,
        ))
        .child({
            let mut tools = card(cx)
                .child(switch_row(
                    "a11y-magnify",
                    tr(lang, "放大镜（Win + 加号）", "放大鏡（Win + 加號）", "Magnifier (Win + Plus)"),
                    tr(lang, "实时放大屏幕局部或全屏内容以清晰阅读细节", "即時放大螢幕局部或全螢幕內容以清晰閱讀細節", "Enlarge part or all of your screen for easier viewing"),
                    app.a11y_extras.magnifier_running,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let en = *checked;
                        this.a11y_extras.magnifier_running = en;
                        cx.notify();
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move { user_media_full::set_magnifier_running(en) })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                match res {
                                    Ok(()) => this.toast_ok(
                                        if en {
                                            tr(l, "已启动放大镜", "已啟動放大鏡", "Magnifier started")
                                        } else {
                                            tr(l, "已关闭放大镜", "已關閉放大鏡", "Magnifier closed")
                                        },
                                        cx,
                                    ),
                                    Err(e) => {
                                        this.a11y_extras.magnifier_running = !en;
                                        this.toast_err(format!("{}", e), cx);
                                    }
                                }
                            });
                        })
                        .detach();
                    }),
                ))
                .child(switch_row(
                    "a11y-narrator",
                    tr(lang, "讲述人（屏幕阅读器）", "朗讀程式（螢幕閱讀器）", "Narrator (Screen reader)"),
                    tr(lang, "朗读屏幕上的文本、按钮与系统事件", "朗讀螢幕上的文字、按鈕與系統事件", "Read aloud text, buttons, and UI events on screen"),
                    app.a11y_extras.narrator_running,
                    !app.win_caps.supports_win11_a11y,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let en = *checked;
                        this.a11y_extras.narrator_running = en;
                        cx.notify();
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move { user_media_full::set_narrator_running(en) })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                match res {
                                    Ok(()) => this.toast_ok(
                                        if en {
                                            tr(l, "已启动讲述人", "已啟動朗讀程式", "Narrator started")
                                        } else {
                                            tr(l, "已关闭讲述人", "已關閉朗讀程式", "Narrator closed")
                                        },
                                        cx,
                                    ),
                                    Err(e) => {
                                        this.a11y_extras.narrator_running = !en;
                                        this.toast_err(format!("{}", e), cx);
                                    }
                                }
                            });
                        })
                        .detach();
                    }),
                ));
            if app.win_caps.supports_win11_a11y {
                tools = tools
                    .child(switch_row(
                        "a11y-captions",
                        tr(lang, "实时字幕（Windows 11）", "即時字幕（Windows 11）", "Live Captions (Windows 11)"),
                        tr(lang, "将电脑播放的任意视频、会议与语音实时转写为浮动字幕", "將電腦播放的任何影片、會議與語音即時轉錄為浮動字幕", "Transcribe spoken audio from any app or meeting into live captions"),
                        app.a11y_extras.live_captions_running,
                        false,
                        cx,
                        cx.listener(|this, checked: &bool, _, cx| {
                            let en = *checked;
                            this.a11y_extras.live_captions_running = en;
                            cx.notify();
                            cx.spawn(async move |this, cx| {
                                let res = cx
                                    .background_executor()
                                    .spawn(async move { user_media_full::set_live_captions_running(en) })
                                    .await;
                                let _ = this.update(cx, |this, cx| {
                                    let l = this.lang();
                                    match res {
                                        Ok(()) => this.toast_ok(
                                            if en {
                                                tr(l, "已启动实时字幕", "已啟動即時字幕", "Live Captions started")
                                            } else {
                                                tr(l, "已关闭实时字幕", "已關閉即時字幕", "Live Captions closed")
                                            },
                                            cx,
                                        ),
                                        Err(e) => {
                                            this.a11y_extras.live_captions_running = !en;
                                            this.toast_err(format!("{}", e), cx);
                                        }
                                    }
                                });
                            })
                            .detach();
                        }),
                    ))
                    .child(switch_row(
                        "a11y-voice",
                        tr(lang, "语音访问（Windows 11）", "語音存取（Windows 11）", "Voice Access (Windows 11)"),
                        tr(lang, "通过自然语音指令免手操作 Windows 界面与文本输入", "透過自然語音指令免手操作 Windows 介面與文字輸入", "Control Windows and dictate text hands-free with your voice"),
                        app.a11y_extras.voice_access_running,
                        true,
                        cx,
                        cx.listener(|this, checked: &bool, _, cx| {
                            let en = *checked;
                            this.a11y_extras.voice_access_running = en;
                            cx.notify();
                            cx.spawn(async move |this, cx| {
                                let res = cx
                                    .background_executor()
                                    .spawn(async move { user_media_full::set_voice_access_running(en) })
                                    .await;
                                let _ = this.update(cx, |this, cx| {
                                    let l = this.lang();
                                    match res {
                                        Ok(()) => this.toast_ok(
                                            if en {
                                                tr(l, "已启动语音访问", "已啟動語音存取", "Voice Access started")
                                            } else {
                                                tr(l, "已关闭语音访问", "已關閉語音存取", "Voice Access closed")
                                            },
                                            cx,
                                        ),
                                        Err(e) => {
                                            this.a11y_extras.voice_access_running = !en;
                                            this.toast_err(format!("{}", e), cx);
                                        }
                                    }
                                });
                            })
                            .detach();
                        }),
                    ));
            }
            tools
        })
        .child(section_title(
            tr(lang, "颜色滤镜与对比度", "色彩濾鏡與對比度", "Color Filters & Contrast"),
            cx,
        ))
        .child(
            card(cx)
                .child(switch_row(
                    "a11y-cf-en",
                    tr(lang, "颜色滤镜", "色彩濾鏡", "Color filters"),
                    tr(
                        lang,
                        "实时启用灰度、反色或色觉辅助滤镜（快捷键 Win + Ctrl + C）",
                        "即時啟用灰階、反轉或色覺輔助濾鏡（快捷鍵 Win + Ctrl + C）",
                        "Apply live grayscale, inverted, or colorblindness filters (Win + Ctrl + C)",
                    ),
                    cf.enabled,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let en = *checked;
                        let prev = this.color_filter.enabled;
                        let ft = this.color_filter.filter_type;
                        this.color_filter.enabled = en;
                        cx.notify();
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move { native_pages::set_color_filter(en, ft) })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                match res {
                                    Ok(()) => this.toast_ok(
                                        tr(
                                            l,
                                            if en { "已启用颜色滤镜" } else { "已关闭颜色滤镜" },
                                            if en { "已啟用色彩濾鏡" } else { "已關閉色彩濾鏡" },
                                            if en { "Color filter enabled" } else { "Color filter disabled" },
                                        ),
                                        cx,
                                    ),
                                    Err(e) => {
                                        this.color_filter.enabled = prev;
                                        this.toast_err(format!("{}", e), cx);
                                    }
                                }
                            });
                        })
                        .detach();
                    }),
                ))
                .child(setting_row(
                    tr(lang, "滤镜类型", "濾鏡類型", "Filter type"),
                    tr(
                        lang,
                        "选择所需的色彩过滤或色觉补偿方案（开启滤镜时立即生效）",
                        "選擇所需的色彩過濾或色覺補償方案（開啟濾鏡時立即生效）",
                        "Choose color filter profile (applies live when enabled)",
                    ),
                    segmented_options(
                        "a11y-cf-mode",
                        &[
                            ("0", tr(lang, "灰度", "灰階", "Grayscale")),
                            ("1", tr(lang, "反色", "反轉", "Inverted")),
                            ("2", tr(lang, "灰度反色", "灰階反轉", "Gray Inv.")),
                            ("3", tr(lang, "绿弱", "綠弱", "Deuter.")),
                            ("4", tr(lang, "红弱", "紅弱", "Protan.")),
                            ("5", tr(lang, "蓝黄", "藍黃", "Tritan.")),
                        ],
                        filter_cur,
                        window,
                        cx,
                        move |val, _, app_cx| {
                            let ft: u32 = val.parse().unwrap_or(0);
                            ef.update(app_cx, |this, cx| {
                                let prev = this.color_filter.filter_type;
                                this.color_filter.filter_type = ft;
                                let en = this.color_filter.enabled;
                                cx.notify();
                                cx.spawn(async move |this, cx| {
                                    let res = cx
                                        .background_executor()
                                        .spawn(async move { native_pages::set_color_filter(en, ft) })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        let l = this.lang();
                                        match res {
                                            Ok(()) => this.toast_ok(
                                                tr(
                                                    l,
                                                    "已切换颜色滤镜类型",
                                                    "已切換色彩濾鏡類型",
                                                    "Color filter type updated",
                                                ),
                                                cx,
                                            ),
                                            Err(e) => {
                                                this.color_filter.filter_type = prev;
                                                this.toast_err(format!("{}", e), cx);
                                            }
                                        }
                                    });
                                })
                                .detach();
                            });
                        },
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "对比度主题状态", "對比度佈景主題狀態", "Contrast theme status"),
                    tr(
                        lang,
                        "按下 左 Alt + 左 Shift + PrintScreen 可随时开关高对比度主题",
                        "按下 左 Alt + 左 Shift + PrintScreen 可隨時開關高對比佈景主題",
                        "Press Left Alt + Left Shift + PrintScreen to toggle High Contrast",
                    ),
                    status_pill(
                        if cf.high_contrast {
                            tr(lang, "已启用", "已啟用", "Enabled")
                        } else {
                            tr(lang, "标准主题", "標準主題", "Standard")
                        },
                        cf.high_contrast,
                        cx,
                    ),
                    true,
                    cx,
                )),
        )
        .child(section_title(
            tr(lang, "键盘辅助", "鍵盤輔助", "Keyboard Assistance"),
            cx,
        ))
        .child(
            card(cx)
                .child(switch_row(
                    "a11y-sticky",
                    tr(lang, "粘滞键", "相黏鍵", "Sticky Keys"),
                    tr(
                        lang,
                        "允许逐个按下 Ctrl、Alt、Shift 键来触发组合快捷键",
                        "允許逐個按下 Ctrl、Alt、Shift 鍵來觸發組合快捷鍵",
                        "Press one key at a time for Ctrl, Alt, or Shift shortcuts",
                    ),
                    cf.sticky_keys,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        let prev = this.color_filter.sticky_keys;
                        this.color_filter.sticky_keys = v;
                        cx.notify();
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move { native_pages::set_sticky_keys(v) })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                match res {
                                    Ok(()) => this.toast_ok(
                                        tr(
                                            l,
                                            if v { "已开启粘滞键" } else { "已关闭粘滞键" },
                                            if v { "已開啟相黏鍵" } else { "已關閉相黏鍵" },
                                            if v { "Sticky Keys enabled" } else { "Sticky Keys disabled" },
                                        ),
                                        cx,
                                    ),
                                    Err(e) => {
                                        this.color_filter.sticky_keys = prev;
                                        this.toast_err(format!("{}", e), cx);
                                    }
                                }
                            });
                        })
                        .detach();
                    }),
                ))
                .child(switch_row(
                    "a11y-filter",
                    tr(lang, "筛选键", "篩選鍵", "Filter Keys"),
                    tr(
                        lang,
                        "自动忽略短暂或重复误触的键盘输入",
                        "自動忽略短暫或重複誤觸的鍵盤輸入",
                        "Ignore brief or repeated keystrokes automatically",
                    ),
                    cf.filter_keys,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        let prev = this.color_filter.filter_keys;
                        this.color_filter.filter_keys = v;
                        cx.notify();
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move { native_pages::set_filter_keys(v) })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                match res {
                                    Ok(()) => this.toast_ok(
                                        tr(
                                            l,
                                            if v { "已开启筛选键" } else { "已关闭筛选键" },
                                            if v { "已開啟篩選鍵" } else { "已關閉篩選鍵" },
                                            if v { "Filter Keys enabled" } else { "Filter Keys disabled" },
                                        ),
                                        cx,
                                    ),
                                    Err(e) => {
                                        this.color_filter.filter_keys = prev;
                                        this.toast_err(format!("{}", e), cx);
                                    }
                                }
                            });
                        })
                        .detach();
                    }),
                )),
        )
        .into_any_element()
}
