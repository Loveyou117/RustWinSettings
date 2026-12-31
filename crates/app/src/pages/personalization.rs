use crate::app::{AppSettingsTab, PersonalizationTab, SettingsApp};
use crate::ui::{
    DROPDOWN_W, INPUT_W, card, color_swatch, dropdown_trigger, loading_box, page_header,
    primary_action_button, section_title, section_title_inline, segmented_options, setting_row,
    styled_input, subtle_action_button, switch_row, tab_strip,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::{NavPage, tr, tr_owned, validate_image_path};
use rws_win_api::{integration, native_pages, pers_apps_full, personalization};

/// 1:1 Windows 10/11 Personalization page (Background, Colors, Themes, Lock Screen, Taskbar & Start, Fonts).
pub fn render(
    app: &mut SettingsApp,
    window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let lang = app.lang();
    let entity = cx.entity().clone();
    let tabs = tab_strip(
        "pers-tab",
        &[
            (PersonalizationTab::Background, tr(lang, "背景", "背景", "Background")),
            (PersonalizationTab::Colors, tr(lang, "颜色", "色彩", "Colors")),
            (PersonalizationTab::Themes, tr(lang, "主题", "佈景主題", "Themes")),
            (PersonalizationTab::LockScreen, tr(lang, "锁屏界面", "鎖定畫面", "Lock screen")),
            (PersonalizationTab::Taskbar, tr(lang, "任务栏与开始", "工作列與開始", "Taskbar & Start")),
            (PersonalizationTab::Fonts, tr(lang, "字体", "字型", "Fonts")),
        ],
        app.personalization_tab,
        window,
        cx,
        move |tab, _, app_cx| {
            entity.update(app_cx, |this, cx| {
                this.personalization_tab = tab;
                if tab == PersonalizationTab::Fonts {
                    this.hydrate_page_if_needed(NavPage::Personalization, cx);
                }
                cx.notify();
            });
        },
    );

    let body = match app.personalization_tab {
        PersonalizationTab::Background => render_background(app, window, cx),
        PersonalizationTab::Colors => render_colors(app, cx),
        PersonalizationTab::Themes => render_themes(app, cx),
        PersonalizationTab::LockScreen => render_lockscreen(app, window, cx),
        PersonalizationTab::Taskbar => render_taskbar(app, window, cx),
        PersonalizationTab::Fonts => render_fonts(app, cx),
    };

    v_flex()
        .w_full()
        .child(page_header(
            NavPage::Personalization.title_loc(lang),
            NavPage::Personalization.subtitle_loc(lang),
            Some(
                subtle_action_button(
                    "pers-go-appset",
                    tr(lang, "软件外观设置", "軟體外觀設定", "App Appearance"),
                    Some(IconName::Settings),
                    cx,
                    cx.listener(|this, _, _, cx| {
                        this.app_settings_tab = AppSettingsTab::Appearance;
                        this.navigate(NavPage::AppSettings, cx);
                    }),
                )
                .into_any_element(),
            ),
            cx,
        ))
        .child(tabs)
        .child(body)
        .into_any_element()
}

fn render_background(app: &SettingsApp, window: &mut Window, cx: &mut Context<SettingsApp>) -> Div {
    let lang = app.lang();
    let e_slide = cx.entity().clone();
    let slide_int = match app.pers_extras.slideshow_interval_mins {
        1 => "1",
        10 => "10",
        30 => "30",
        60 => "60",
        _ => "30",
    };
    let fit_label = match app.personalization.wallpaper_fit.as_str() {
        "fit" => tr(lang, "适应", "適應", "Fit"),
        "stretch" => tr(lang, "拉伸", "延展", "Stretch"),
        "tile" => tr(lang, "平铺", "並排", "Tile"),
        "center" => tr(lang, "居中", "置中", "Center"),
        "span" => tr(lang, "跨区", "跨距", "Span"),
        _ => tr(lang, "填充", "填滿", "Fill"),
    };

    let solid_colors: [(&'static str, &'static str, (u8, u8, u8)); 5] = [
        ("bg-solid-slate", tr(lang, "深空灰", "深空灰", "Slate Gray"), (24, 28, 38)),
        ("bg-solid-blue", tr(lang, "沉静蓝", "沉靜藍", "Calm Blue"), (0, 99, 177)),
        ("bg-solid-teal", tr(lang, "青黛绿", "青黛綠", "Teal"), (0, 128, 128)),
        ("bg-solid-plum", tr(lang, "暮光紫", "暮光紫", "Twilight Purple"), (92, 45, 145)),
        ("bg-solid-black", tr(lang, "纯粹黑", "純粹黑", "Pure Black"), (12, 12, 14)),
    ];

    v_flex()
        .w_full()
        .child(section_title(
            tr(lang, "个性化设置背景", "個人化設定背景", "Personalize your background"),
            cx,
        ))
        .child(
            card(cx)
                .child(setting_row(
                    tr(lang, "桌面壁纸图片", "桌面桌布圖片", "Desktop wallpaper"),
                    tr(
                        lang,
                        "选择本地图片（JPG / PNG / BMP / WebP）并立即设为桌面背景",
                        "選擇本機圖片（JPG / PNG / BMP / WebP）並立即設為桌面背景",
                        "Choose a local image (JPG / PNG / BMP / WebP) as your desktop background",
                    ),
                    h_flex()
                        .items_center()
                        .gap_2()
                        .child(styled_input(
                            &app.wallpaper_input,
                            Some(INPUT_W),
                            None,
                            false,
                            cx,
                        ))
                        .child(subtle_action_button(
                            "pers-browse-wp",
                            tr(lang, "浏览照片", "瀏覽相片", "Browse photos"),
                            Some(IconName::FolderOpen),
                            cx,
                            cx.listener(|this, _, window, cx| {
                                let l = this.lang();
                                let dlg_title = tr(l, "选择桌面壁纸图片", "選擇桌面桌布圖片", "Select desktop wallpaper");
                                let dlg_filter = tr(
                                    l,
                                    "图片文件 (*.jpg;*.png;*.bmp;*.webp)",
                                    "圖片檔案 (*.jpg;*.png;*.bmp;*.webp)",
                                    "Image files (*.jpg;*.png;*.bmp;*.webp)",
                                );
                                cx.spawn_in(window, async move |this, cx| {
                                    let picked = cx
                                        .background_executor()
                                        .spawn(async move {
                                            native_pages::pick_file_dialog(
                                                dlg_title,
                                                dlg_filter,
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
                                            let l = this.lang();
                                            this.wallpaper_input.update(cx, |i, cx| {
                                                i.set_value(path.clone(), window, cx);
                                            });
                                            this.integration.current_wallpaper = path;
                                            this.personalization.solid_bg_rgb = None;
                                            match res {
                                                Ok(()) => this.toast_ok(
                                                    tr(l, "桌面壁纸已更换", "桌面桌布已更換", "Desktop wallpaper updated"),
                                                    cx,
                                                ),
                                                Err(e) => this.toast_err(format!("{}", e), cx),
                                            }
                                        });
                                    }
                                })
                                .detach();
                            }),
                        ))
                        .child(primary_action_button(
                            "pers-apply-wp",
                            tr(lang, "应用", "套用", "Apply"),
                            None,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                let path = this.wallpaper_input.read(cx).value().to_string();
                                if let Err(msg) = validate_image_path(&path) {
                                    this.toast_err(msg, cx);
                                    return;
                                }
                                let p = path.trim().to_string();
                                cx.spawn(async move |this, cx| {
                                    let p_bg = p.clone();
                                    let res = cx
                                        .background_executor()
                                        .spawn(async move { integration::set_wallpaper(&p_bg) })
                                        .await;
                                    let _ = this.update(cx, |this, cx| match res {
                                        Ok(()) => {
                                            let l = this.lang();
                                            this.integration.current_wallpaper = p;
                                            this.personalization.solid_bg_rgb = None;
                                            this.toast_ok(
                                                tr(l, "桌面壁纸已应用", "桌面桌布已套用", "Desktop wallpaper applied"),
                                                cx,
                                            );
                                        }
                                        Err(e) => this.toast_err(format!("{}", e), cx),
                                    });
                                })
                                .detach();
                            }),
                        )),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "选择桌面图像的契合度", "選擇桌面影像的契合度", "Choose a fit for your desktop image"),
                    tr(
                        lang,
                        "调整壁纸图片在屏幕上的填充、适应、拉伸或居中显示方式",
                        "調整桌布圖片在螢幕上的填滿、適應、延展或置中顯示方式",
                        "Adjust how the wallpaper fills, fits, stretches, or centers on screen",
                    ),
                    dropdown_trigger(
                        "pers-fit-dd",
                        fit_label,
                        DROPDOWN_W,
                        cx,
                        cx.listener(|this, _, window, cx| {
                            this.open_wallpaper_fit_picker(window, cx);
                        }),
                    ),
                    true,
                    cx,
                )),
        )
        .child(section_title(
            tr(lang, "纯色桌面背景", "純色桌面背景", "Solid color background"),
            cx,
        ))
        .child(
            h_flex()
                .gap_2()
                .flex_wrap()
                .children(solid_colors.into_iter().map(|(id, label, (r, g, b))| {
                    let col: Hsla = Rgba {
                        r: r as f32 / 255.0,
                        g: g as f32 / 255.0,
                        b: b as f32 / 255.0,
                        a: 1.0,
                    }
                    .into();
                    let selected = app.personalization.solid_bg_rgb == Some((r, g, b))
                        && app.integration.current_wallpaper.trim().is_empty();
                    color_swatch(
                        id,
                        col,
                        label,
                        selected,
                        cx,
                        cx.listener(move |this, _, window, cx| {
                            let prev_rgb = this.personalization.solid_bg_rgb;
                            let prev_wp = this.integration.current_wallpaper.clone();
                            this.personalization.solid_bg_rgb = Some((r, g, b));
                            this.integration.current_wallpaper.clear();
                            this.wallpaper_input
                                .update(cx, |i, cx| i.set_value("", window, cx));
                            cx.notify();
                            window.refresh();
                            cx.spawn_in(window, async move |this, cx| {
                                let res = cx
                                    .background_executor()
                                    .spawn(async move {
                                        personalization::set_solid_background_color(r, g, b)
                                    })
                                    .await;
                                let _ = this.update_in(cx, |this, window, cx| match res {
                                    Ok(()) => {
                                        let l = this.lang();
                                        this.toast_ok(
                                            tr_owned(
                                                l,
                                                format!("已设为纯色背景「{}」", label),
                                                format!("已設為純色背景「{}」", label),
                                                format!("Solid background set to \"{}\"", label),
                                            ),
                                            cx,
                                        );
                                    }
                                    Err(e) => {
                                        this.personalization.solid_bg_rgb = prev_rgb;
                                        this.integration.current_wallpaper = prev_wp.clone();
                                        this.wallpaper_input
                                            .update(cx, |i, cx| i.set_value(prev_wp, window, cx));
                                        this.toast_err(format!("{}", e), cx);
                                    }
                                });
                            })
                            .detach();
                        }),
                    )
                })),
        )
        .child(section_title(
            tr(lang, "幻灯片放映与 Windows 聚焦", "投影片放映與 Windows 焦點", "Wallpaper Slideshow & Windows Spotlight"),
            cx,
        ))
        .child({
            let mut sc = card(cx)
                .child(setting_row(
                    tr(lang, "壁纸幻灯片放映文件夹", "桌布投影片放映資料夾", "Slideshow picture folder"),
                    tr(
                        lang,
                        "输入存放多张壁纸的本地目录路径，系统将按间隔自动轮换桌面壁纸",
                        "輸入存放多張桌布的本機目錄路徑，系統將按間隔自動輪換桌面桌布",
                        "Enter a local folder of images to rotate desktop wallpapers automatically",
                    ),
                    h_flex()
                        .items_center()
                        .gap_2()
                        .child(styled_input(&app.slideshow_folder_input, Some(INPUT_W), None, false, cx))
                        .child(primary_action_button(
                            "pers-apply-slide",
                            tr(lang, "启用幻灯片", "啟用投影片", "Enable slideshow"),
                            None,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                let dir = this.slideshow_folder_input.read(cx).value().to_string();
                                let mins = this.pers_extras.slideshow_interval_mins;
                                let shuf = this.pers_extras.slideshow_shuffle;
                                cx.spawn(async move |this, cx| {
                                    let d2 = dir.clone();
                                    let res = cx
                                        .background_executor()
                                        .spawn(async move {
                                            pers_apps_full::set_wallpaper_slideshow(&d2, mins, shuf)
                                        })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        let l = this.lang();
                                        match res {
                                            Ok(()) => {
                                                this.pers_extras.slideshow_folder = dir;
                                                this.toast_ok(
                                                    tr(l, "已启用壁纸幻灯片放映", "已啟用桌布投影片放映", "Wallpaper slideshow enabled"),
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
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "幻灯片切换频率", "投影片切換頻率", "Change picture every"),
                    tr(lang, "设定桌面幻灯片自动更换下一张壁纸的时间间隔", "設定桌面投影片自動更換下一張桌布的時間間隔", "Choose how often the desktop slideshow advances"),
                    segmented_options(
                        "pers-slide-int",
                        &[
                            ("1", tr(lang, "1 分钟", "1 分鐘", "1 min")),
                            ("10", tr(lang, "10 分钟", "10 分鐘", "10 min")),
                            ("30", tr(lang, "30 分钟", "30 分鐘", "30 min")),
                            ("60", tr(lang, "1 小时", "1 小時", "1 hr")),
                        ],
                        slide_int,
                        window,
                        cx,
                        move |val, _, app_cx| {
                            let mins: u32 = val.parse().unwrap_or(30);
                            e_slide.update(app_cx, |this, cx| {
                                this.pers_extras.slideshow_interval_mins = mins;
                                let dir = this.slideshow_folder_input.read(cx).value().to_string();
                                let shuf = this.pers_extras.slideshow_shuffle;
                                if !dir.trim().is_empty() {
                                    cx.background_executor()
                                        .spawn(async move {
                                            let _ = pers_apps_full::set_wallpaper_slideshow(&dir, mins, shuf);
                                        })
                                        .detach();
                                }
                                cx.notify();
                            });
                        },
                    ),
                    false,
                    cx,
                ))
                .child(switch_row(
                    "pers-slide-shuf",
                    tr(lang, "无序播放图片", "隨機播放圖片", "Shuffle slideshow order"),
                    tr(lang, "按随机顺序展示文件夹中的壁纸图片", "以隨機順序顯示資料夾中的桌布圖片", "Display images in a randomized order"),
                    app.pers_extras.slideshow_shuffle,
                    !app.win_caps.supports_desktop_spotlight,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let shuf = *checked;
                        this.pers_extras.slideshow_shuffle = shuf;
                        let dir = this.slideshow_folder_input.read(cx).value().to_string();
                        let mins = this.pers_extras.slideshow_interval_mins;
                        if !dir.trim().is_empty() {
                            cx.background_executor()
                                .spawn(async move {
                                    let _ = pers_apps_full::set_wallpaper_slideshow(&dir, mins, shuf);
                                })
                                .detach();
                        }
                        cx.notify();
                    }),
                ));
            if app.win_caps.supports_desktop_spotlight {
                sc = sc.child(switch_row(
                    "pers-desk-spot",
                    tr(lang, "桌面 Windows 聚焦（Windows 11）", "桌面 Windows 焦點（Windows 11）", "Windows Spotlight on desktop (Windows 11)"),
                    tr(
                        lang,
                        "每日自动推送必应高清精选壁纸至桌面背景",
                        "每日自動推送 Bing 高畫質精選桌布至桌面背景",
                        "Automatically refresh desktop background daily with curated Bing imagery",
                    ),
                    app.pers_extras.desktop_spotlight,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let en = *checked;
                        this.pers_extras.desktop_spotlight = en;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = pers_apps_full::set_desktop_spotlight(en);
                            })
                            .detach();
                        let l = this.lang();
                        this.toast_ok(
                            if en {
                                tr(l, "已开启桌面 Windows 聚焦", "已開啟桌面 Windows 焦點", "Desktop Windows Spotlight enabled")
                            } else {
                                tr(l, "已关闭桌面 Windows 聚焦", "已關閉桌面 Windows 焦點", "Desktop Windows Spotlight disabled")
                            },
                            cx,
                        );
                    }),
                ));
            }
            sc
        })
}

fn render_colors(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
    let lang = app.lang();
    let p = &app.personalization;
    let win_accents: [(&'static str, &'static str, (u8, u8, u8)); 7] = [
        ("win-ac-blue", tr(lang, "Windows 蓝", "Windows 藍", "Windows Blue"), (0, 120, 212)),
        ("win-ac-indigo", tr(lang, "鸢尾紫", "鳶尾紫", "Iris Purple"), (107, 105, 214)),
        ("win-ac-emerald", tr(lang, "森林绿", "森林綠", "Forest Green"), (16, 137, 62)),
        ("win-ac-amber", tr(lang, "暖琥珀", "暖琥珀", "Warm Amber"), (247, 99, 12)),
        ("win-ac-rose", tr(lang, "绯红粉", "緋紅粉", "Crimson Rose"), (232, 17, 35)),
        ("win-ac-teal", tr(lang, "海湾青", "海灣青", "Bay Teal"), (0, 153, 188)),
        ("win-ac-slate", tr(lang, "风暴灰", "風暴灰", "Storm Slate"), (104, 118, 138)),
    ];
    let cur_rgb = app.integration.windows_accent_rgb;

    v_flex()
        .w_full()
        .child(section_title(
            tr(lang, "Windows 颜色模式与效果", "Windows 色彩模式與效果", "Windows color mode & effects"),
            cx,
        ))
        .child(
            card(cx)
                .child(switch_row(
                    "pers-app-dark",
                    tr(lang, "默认应用模式（深色）", "預設應用程式模式（深色）", "Default app mode (Dark)"),
                    tr(
                        lang,
                        "控制所有支持深色主题的桌面与商店应用程序外观",
                        "控制所有支援深色主題的桌面與市集應用程式外觀",
                        "Controls appearance of desktop and Store apps that support dark mode",
                    ),
                    p.apps_dark_mode,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, window, cx| {
                        this.toggle_ui_and_windows_dark(*checked, window, cx);
                    }),
                ))
                .child(switch_row(
                    "pers-sys-dark",
                    tr(lang, "默认 Windows 模式（深色）", "預設 Windows 模式（深色）", "Default Windows mode (Dark)"),
                    tr(
                        lang,
                        "控制任务栏、开始菜单与操作中心的深浅外观",
                        "控制工作列、開始功能表與重要訊息中心的深淺外觀",
                        "Controls light/dark appearance of Taskbar, Start menu, and Action Center",
                    ),
                    p.system_dark_mode,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let apps_d = this.personalization.apps_dark_mode;
                        let v = *checked;
                        let l = this.lang();
                        this.personalization.system_dark_mode = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = personalization::set_dark_mode(apps_d, v);
                            })
                            .detach();
                        this.toast_ok(
                            tr(l, "已更新默认 Windows 模式", "已更新預設 Windows 模式", "Default Windows mode updated"),
                            cx,
                        );
                    }),
                ))
                .child(switch_row(
                    "pers-transp",
                    tr(lang, "透明效果", "透明效果", "Transparency effects"),
                    tr(
                        lang,
                        "使窗口和图面呈半透明显示（云母与亚克力视觉效果）",
                        "使視窗與表面呈半透明顯示（雲母與壓克力視覺效果）",
                        "Make windows and surfaces translucent (Mica & Acrylic effects)",
                    ),
                    p.transparency_enabled,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        let l = this.lang();
                        this.personalization.transparency_enabled = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = personalization::set_transparency(v);
                            })
                            .detach();
                        this.toast_ok(
                            tr(l, "已更新系统透明效果", "已更新系統透明效果", "System transparency updated"),
                            cx,
                        );
                    }),
                ))
                .child(switch_row(
                    "pers-acc-tb",
                    tr(
                        lang,
                        "在「开始」菜单和任务栏上显示强调色",
                        "在「開始」功能表與工作列上顯示強調色",
                        "Show accent color on Start and taskbar",
                    ),
                    tr(
                        lang,
                        "仅在深色 Windows 模式下可用，为任务栏与开始菜单着色",
                        "僅在深色 Windows 模式下可用，為工作列與開始功能表著色",
                        "Available in dark Windows mode to tint Start menu and taskbar",
                    ),
                    p.accent_on_start_taskbar,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        let l = this.lang();
                        this.personalization.accent_on_start_taskbar = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = personalization::set_accent_on_start_taskbar(v);
                            })
                            .detach();
                        this.toast_ok(
                            tr(l, "已更新任务栏强调色显示", "已更新工作列強調色顯示", "Taskbar accent color updated"),
                            cx,
                        );
                    }),
                ))
                .child(switch_row(
                    "pers-acc-title",
                    tr(
                        lang,
                        "在标题栏和窗口边框上显示强调色",
                        "在標題列與視窗框線上顯示強調色",
                        "Show accent color on title bars and window borders",
                    ),
                    tr(
                        lang,
                        "为所有桌面窗口的标题栏与聚焦边框应用 Windows 强调色",
                        "為所有桌面視窗的標題列與聚焦框線套用 Windows 強調色",
                        "Apply Windows accent color to desktop window title bars and borders",
                    ),
                    p.accent_on_titlebar,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        let l = this.lang();
                        this.personalization.accent_on_titlebar = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = personalization::set_accent_on_titlebar(v);
                            })
                            .detach();
                        this.toast_ok(
                            tr(l, "已更新标题栏强调色显示", "已更新標題列強調色顯示", "Title bar accent color updated"),
                            cx,
                        );
                    }),
                )),
        )
        .child(section_title(
            tr(lang, "Windows 系统强调色", "Windows 系統強調色", "Windows accent color"),
            cx,
        ))
        .child(
            h_flex()
                .gap_2()
                .flex_wrap()
                .children(win_accents.into_iter().map(|(id, label, (r, g, b))| {
                    let col: Hsla = Rgba {
                        r: r as f32 / 255.0,
                        g: g as f32 / 255.0,
                        b: b as f32 / 255.0,
                        a: 1.0,
                    }
                    .into();
                    let selected = cur_rgb == Some((r, g, b));
                    color_swatch(
                        id,
                        col,
                        label,
                        selected,
                        cx,
                        cx.listener(move |this, _, window, cx| {
                            let l = this.lang();
                            this.integration.windows_accent_rgb = Some((r, g, b));
                            this.apply_theme_only(window, cx);
                            cx.background_executor()
                                .spawn(async move {
                                    let _ = personalization::set_windows_accent_color(r, g, b);
                                })
                                .detach();
                            this.toast_ok(
                                tr_owned(
                                    l,
                                    format!("Windows 强调色已设为「{}」", label),
                                    format!("Windows 強調色已設為「{}」", label),
                                    format!("Windows accent color set to \"{}\"", label),
                                ),
                                cx,
                            );
                        }),
                    )
                })),
        )
}

fn render_themes(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
    let lang = app.lang();
    let is_dark = app.personalization.apps_dark_mode && app.personalization.system_dark_mode;
    let wp_summary = if app.pers_extras.desktop_spotlight {
        tr(lang, "Windows 聚焦", "Windows 焦點", "Windows Spotlight").to_string()
    } else if app.integration.current_wallpaper.is_empty() {
        tr(lang, "纯色背景", "純色背景", "Solid color").to_string()
    } else {
        std::path::Path::new(&app.integration.current_wallpaper)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(&app.integration.current_wallpaper)
            .to_string()
    };

    let theme_cards = h_flex()
        .w_full()
        .gap_3()
        .flex_wrap()
        .children(app.windows_themes.iter().enumerate().map(|(i, th)| {
            let th_clone = th.clone();
            let (r, g, b) = th.accent_rgb;
            let accent_c: Hsla = Rgba {
                r: r as f32 / 255.0,
                g: g as f32 / 255.0,
                b: b as f32 / 255.0,
                a: 1.0,
            }
            .into();
            let mini_win_bg: Hsla = if th.apps_dark {
                Rgba { r: 0.14, g: 0.15, b: 0.18, a: 0.94 }.into()
            } else {
                Rgba { r: 0.95, g: 0.96, b: 0.98, a: 0.94 }.into()
            };
            let bg_tint: Hsla = if th.system_dark {
                Rgba {
                    r: (r as f32 / 255.0) * 0.35 + 0.08,
                    g: (g as f32 / 255.0) * 0.35 + 0.09,
                    b: (b as f32 / 255.0) * 0.35 + 0.12,
                    a: 1.0,
                }
                .into()
            } else {
                Rgba {
                    r: (r as f32 / 255.0) * 0.25 + 0.72,
                    g: (g as f32 / 255.0) * 0.25 + 0.74,
                    b: (b as f32 / 255.0) * 0.25 + 0.78,
                    a: 1.0,
                }
                .into()
            };
            let wp_exists = !th.wallpaper_path.is_empty()
                && std::path::Path::new(&th.wallpaper_path).exists();
            let wp_pb = std::path::PathBuf::from(&th.wallpaper_path);

            v_flex()
                .id(SharedString::from(format!("win-theme-card-{}", i)))
                .w(px(154.0))
                .rounded(cx.theme().radius)
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().group_box)
                .overflow_hidden()
                .cursor_pointer()
                .hover(|h| h.border_color(cx.theme().primary))
                .capture_any_mouse_down(cx.listener(
                    move |this, ev: &MouseDownEvent, window, cx| {
                        if ev.button != MouseButton::Left {
                            return;
                        }
                        window.prevent_default();
                        cx.stop_propagation();
                        let th_bg = th_clone.clone();
                        let name_disp = th_clone.display_name.clone();
                        this.personalization.apps_dark_mode = th_clone.apps_dark;
                        this.personalization.system_dark_mode = th_clone.system_dark;
                        this.integration.windows_accent_rgb = Some(th_clone.accent_rgb);
                        if !th_clone.wallpaper_path.is_empty() {
                            this.integration.current_wallpaper = th_clone.wallpaper_path.clone();
                        }
                        this.apply_theme_only(window, cx);
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move { pers_apps_full::apply_windows_theme(&th_bg) })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                match res {
                                    Ok(()) => this.toast_ok(
                                        tr_owned(
                                            l,
                                            format!("已切换 Windows 主题「{}」", name_disp),
                                            format!("已切換 Windows 佈景主題「{}」", name_disp),
                                            format!("Applied Windows theme \"{}\"", name_disp),
                                        ),
                                        cx,
                                    ),
                                    Err(e) => this.toast_err(format!("{}", e), cx),
                                }
                            });
                        })
                        .detach();
                    },
                ))
                .child(
                    div()
                        .relative()
                        .w_full()
                        .h(px(88.0))
                        .bg(bg_tint)
                        .overflow_hidden()
                        .when(wp_exists, |d| {
                            d.child(
                                img(wp_pb)
                                    .size_full()
                                    .object_fit(ObjectFit::Cover),
                            )
                        })
                        .child(
                            // Mini Fluent preview window in bottom-right corner just like Windows 11!
                            div()
                                .absolute()
                                .right_2()
                                .bottom_2()
                                .w(px(52.0))
                                .h(px(36.0))
                                .rounded(px(6.0))
                                .bg(mini_win_bg)
                                .border_1()
                                .border_color(gpui_kit::white().opacity(0.22))
                                .flex()
                                .items_end()
                                .justify_center()
                                .pb_1p5()
                                .child(
                                    div()
                                        .w(px(26.0))
                                        .h(px(6.0))
                                        .rounded_full()
                                        .bg(accent_c),
                                ),
                        ),
                )
                .child(
                    v_flex()
                        .px_2p5()
                        .py_2()
                        .gap_0p5()
                        .child(
                            div()
                                .text_xs()
                                .font_medium()
                                .text_color(cx.theme().foreground)
                                .truncate()
                                .child(th.display_name.clone()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(if th.apps_dark {
                                    tr(lang, "深色", "深色", "Dark")
                                } else {
                                    tr(lang, "浅色", "淺色", "Light")
                                }),
                        ),
                )
        }));

    let cur_sound_label = app
        .sound_schemes
        .iter()
        .find(|s| s.key.eq_ignore_ascii_case(&app.sound_extras.sound_scheme))
        .map(|s| s.display_name.clone())
        .unwrap_or_else(|| {
            if app.sound_extras.sound_scheme.eq_ignore_ascii_case(".None") {
                tr(lang, "无声", "無音效", "No Sounds").to_string()
            } else {
                tr(lang, "Windows 默认", "Windows 預設", "Windows Default").to_string()
            }
        });

    v_flex()
        .w_full()
        .child(section_title(
            tr(lang, "主题四项核心设置（背景 / 颜色 / 声音 / 鼠标光标）", "佈景主題四項核心設定（背景 / 色彩 / 音效 / 滑鼠游標）", "Theme Core Components (Background / Colors / Sounds / Cursor)"),
            cx,
        ))
        .child(
            card(cx)
                .child(setting_row(
                    tr(lang, "背景", "背景", "Background"),
                    tr_owned(
                        lang,
                        format!("当前桌面背景：{}", wp_summary),
                        format!("目前桌面背景：{}", wp_summary),
                        format!("Current background: {}", wp_summary),
                    ),
                    subtle_action_button(
                        "theme-go-bg",
                        tr(lang, "更改背景", "變更背景", "Change Background"),
                        Some(IconName::Image),
                        cx,
                        cx.listener(|this, _, _, cx| {
                            this.personalization_tab = PersonalizationTab::Background;
                            cx.notify();
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "颜色", "色彩", "Colors"),
                    tr_owned(
                        lang,
                        format!("当前色彩模式：{}", if is_dark { "深色" } else { "浅色" }),
                        format!("目前色彩模式：{}", if is_dark { "深色" } else { "淺色" }),
                        format!("Current color mode: {}", if is_dark { "Dark" } else { "Light" }),
                    ),
                    subtle_action_button(
                        "theme-go-col",
                        tr(lang, "更改颜色", "變更色彩", "Change Colors"),
                        Some(IconName::Palette),
                        cx,
                        cx.listener(|this, _, _, cx| {
                            this.personalization_tab = PersonalizationTab::Colors;
                            cx.notify();
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "声音方案", "音效配置", "Sounds"),
                    tr_owned(
                        lang,
                        format!("当前系统声音方案：{}（可切换无声/默认，或打开声音事件自定义提示音）", cur_sound_label),
                        format!("目前系統音效配置：{}（可切換無音效/預設，或開啟音效事件自訂提示音）", cur_sound_label),
                        format!("Active sound scheme: {} (switch scheme or customize individual event sounds)", cur_sound_label),
                    ),
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(dropdown_trigger(
                            "theme-sound-dd",
                            cur_sound_label,
                            165.0,
                            cx,
                            cx.listener(|this, _, window, cx| {
                                this.open_sound_scheme_picker(window, cx);
                            }),
                        ))
                        .child(subtle_action_button(
                            "theme-sound-cpl",
                            tr(lang, "自定义提示音", "自訂提示音", "Sound Events"),
                            Some(IconName::Volume2),
                            cx,
                            cx.listener(|this, _, _, cx| {
                                if let Err(e) = rws_win_api::system_full::open_sound_events_cpl() {
                                    this.toast_err(format!("{}", e), cx);
                                }
                            }),
                        )),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "鼠标光标方案与自定义上传", "滑鼠游標配置與自訂上傳", "Mouse cursor scheme & upload"),
                    tr_owned(
                        lang,
                        format!("当前光标方案：{}（支持切换内置/自定义方案，或上传本地 .cur / .ani 光标文件立即应用）", app.active_cursor_scheme),
                        format!("目前游標配置：{}（支援切換內建/自訂方案，或上傳本機 .cur / .ani 游標檔立即套用）", app.active_cursor_scheme),
                        format!("Active cursor: {} (choose scheme or upload a local .cur / .ani cursor file)", app.active_cursor_scheme),
                    ),
                    h_flex()
                        .gap_2()
                        .items_center()
                        .flex_wrap()
                        .child(dropdown_trigger(
                            "theme-cursor-dd",
                            app.active_cursor_scheme.clone(),
                            175.0,
                            cx,
                            cx.listener(|this, _, window, cx| {
                                this.open_cursor_scheme_picker(window, cx);
                            }),
                        ))
                        .child(primary_action_button(
                            "theme-cursor-upload",
                            tr(lang, "上传光标", "上傳游標", "Upload Cursor"),
                            Some(IconName::FolderOpen),
                            cx,
                            cx.listener(|this, _, window, cx| {
                                let l = this.lang();
                                let title = tr(l, "选择鼠标光标文件 (.cur / .ani)", "選擇滑鼠游標檔案 (.cur / .ani)", "Select mouse cursor file (.cur / .ani)");
                                let filt = tr(l, "光标文件 (*.cur;*.ani)", "游標檔案 (*.cur;*.ani)", "Cursor files (*.cur;*.ani)");
                                cx.spawn_in(window, async move |this, cx| {
                                    let picked = cx
                                        .background_executor()
                                        .spawn(async move {
                                            native_pages::pick_file_dialog(title, filt, "*.cur;*.ani")
                                        })
                                        .await;
                                    if let Some(path) = picked {
                                        let res = cx
                                            .background_executor()
                                            .spawn(async move {
                                                let r = pers_apps_full::install_custom_cursor_file(&path, "");
                                                (r, pers_apps_full::query_cursor_schemes())
                                            })
                                            .await;
                                        let _ = this.update(cx, |this, cx| {
                                            let l = this.lang();
                                            let (r, (active, is_cust, list)) = res;
                                            this.active_cursor_scheme = active.clone();
                                            this.a11y_extras.active_cursor_scheme = active;
                                            this.a11y_extras.is_custom_cursor_scheme = is_cust;
                                            this.cursor_schemes = list;
                                            match r {
                                                Ok(name) => this.toast_ok(
                                                    tr_owned(
                                                        l,
                                                        format!("已上传并启用自定义鼠标光标「{}」", name),
                                                        format!("已上傳並啟用自訂滑鼠游標「{}」", name),
                                                        format!("Uploaded and applied custom cursor \"{}\"", name),
                                                    ),
                                                    cx,
                                                ),
                                                Err(e) => this.toast_err(format!("{}", e), cx),
                                            }
                                        });
                                    }
                                })
                                .detach();
                            }),
                        ))
                        .child(subtle_action_button(
                            "theme-cursor-cpl",
                            tr(lang, "详细指针", "詳細指標", "Pointers"),
                            None,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                if let Err(e) = pers_apps_full::open_mouse_cursors_cpl() {
                                    this.toast_err(format!("{}", e), cx);
                                }
                            }),
                        )),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "保存当前主题", "儲存目前佈景主題", "Save current theme"),
                    tr(
                        lang,
                        "将当前壁纸、深浅色与强调色组合保存为新的 Windows 主题文件",
                        "將目前桌布、深淺色與強調色組合儲存為新的 Windows 佈景主題檔案",
                        "Save your current wallpaper, color mode, and accent as a .theme file",
                    ),
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(styled_input(&app.save_theme_name_input, Some(180.0), None, false, cx))
                        .child(primary_action_button(
                            "theme-save-cur",
                            tr(lang, "保存", "儲存", "Save"),
                            Some(IconName::Save),
                            cx,
                            cx.listener(|this, _, window, cx| {
                                let nm = this.save_theme_name_input.read(cx).value().to_string();
                                let l = this.lang();
                                match pers_apps_full::save_current_theme(&nm) {
                                    Ok(_) => {
                                        this.windows_themes = pers_apps_full::query_windows_themes();
                                        this.save_theme_name_input
                                            .update(cx, |i, cx| i.set_value("", window, cx));
                                        this.toast_ok(
                                            tr_owned(
                                                l,
                                                format!("已保存主题「{}」", nm.trim()),
                                                format!("已儲存佈景主題「{}」", nm.trim()),
                                                format!("Saved theme \"{}\"", nm.trim()),
                                            ),
                                            cx,
                                        );
                                    }
                                    Err(e) => this.toast_err(format!("{}", e), cx),
                                }
                            }),
                        )),
                    true,
                    cx,
                )),
        )
        .child(section_title(
            tr(lang, "Windows 内置与自定义主题", "Windows 內建與自訂佈景主題", "Windows & Custom Themes"),
            cx,
        ))
        .child(theme_cards)
        .child(section_title(
            tr(lang, "相关设置", "相關設定", "Related settings"),
            cx,
        ))
        .child(
            card(cx)
                .child(setting_row(
                    tr(lang, "桌面图标设置", "桌面圖示設定", "Desktop icon settings"),
                    tr(lang, "管理「此电脑」「回收站」「控制面板」等桌面系统图标显示", "管理「本機」「資源回收筒」「控制台」等桌面系統圖示", "Show or hide This PC, Recycle Bin, Control Panel on desktop"),
                    subtle_action_button(
                        "theme-go-dicons",
                        tr(lang, "前往配置", "前往設定", "Configure"),
                        None,
                        cx,
                        cx.listener(|this, _, _, cx| {
                            this.personalization_tab = PersonalizationTab::Taskbar;
                            cx.notify();
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "对比度主题与辅助颜色", "對比度佈景主題與輔助色彩", "Contrast themes"),
                    tr(lang, "前往辅助功能配置高对比度与颜色滤镜", "前往協助工具設定高對比與色彩濾鏡", "Open Accessibility for high contrast and color filters"),
                    subtle_action_button(
                        "theme-go-contrast",
                        tr(lang, "前往辅助功能", "前往協助工具", "Accessibility"),
                        None,
                        cx,
                        cx.listener(|this, _, _, cx| {
                            this.navigate(NavPage::Accessibility, cx);
                        }),
                    ),
                    true,
                    cx,
                )),
        )
}

fn render_lockscreen(app: &SettingsApp, window: &mut Window, cx: &mut Context<SettingsApp>) -> Div {
    let lang = app.lang();
    let e_scr_t = cx.entity().clone();
    let scr_label = {
        let lo = app.pers_extras.screensaver_exe.to_lowercase();
        if lo.is_empty() {
            tr(lang, "无（已关闭）", "無（已關閉）", "None (Disabled)")
        } else if lo.contains("scrnsave") {
            tr(lang, "空白屏幕", "空白螢幕", "Blank")
        } else if lo.contains("bubbles") {
            tr(lang, "气泡", "泡泡", "Bubbles")
        } else if lo.contains("mystify") {
            tr(lang, "变幻线", "變幻線", "Mystify")
        } else if lo.contains("ribbons") {
            tr(lang, "彩带", "彩帶", "Ribbons")
        } else if lo.contains("sstext3d") {
            tr(lang, "三维文字", "3D 文字", "3D Text")
        } else {
            tr(lang, "自定义屏幕保护程序", "自訂螢幕保護程式", "Custom screensaver")
        }
    };
    let scr_to = match app.pers_extras.screensaver_timeout_mins {
        5 => "5",
        10 => "10",
        15 => "15",
        30 => "30",
        _ => "10",
    };
    v_flex()
        .w_full()
        .child(section_title(
            tr(lang, "个性化锁屏界面", "個人化鎖定畫面", "Personalize lock screen"),
            cx,
        ))
        .child(
            card(cx)
                .child(setting_row(
                    tr(lang, "锁屏背景图片", "鎖定畫面背景圖片", "Lock screen image"),
                    tr(
                        lang,
                        "选择本地图片设为 Windows 锁屏界面背景",
                        "選擇本機圖片設為 Windows 鎖定畫面背景",
                        "Choose a local image for the Windows lock screen",
                    ),
                    h_flex()
                        .items_center()
                        .gap_2()
                        .child(styled_input(
                            &app.lockscreen_input,
                            Some(INPUT_W),
                            None,
                            false,
                            cx,
                        ))
                        .child(subtle_action_button(
                            "pers-browse-ls",
                            tr(lang, "浏览照片", "瀏覽相片", "Browse photos"),
                            Some(IconName::FolderOpen),
                            cx,
                            cx.listener(|this, _, window, cx| {
                                let l = this.lang();
                                let dlg_title = tr(l, "选择锁屏壁纸图片", "選擇鎖定畫面桌布圖片", "Select lock screen image");
                                let dlg_filter = tr(
                                    l,
                                    "图片文件 (*.jpg;*.png;*.bmp)",
                                    "圖片檔案 (*.jpg;*.png;*.bmp)",
                                    "Image files (*.jpg;*.png;*.bmp)",
                                );
                                cx.spawn_in(window, async move |this, cx| {
                                    let picked = cx
                                        .background_executor()
                                        .spawn(async move {
                                            native_pages::pick_file_dialog(
                                                dlg_title,
                                                dlg_filter,
                                                "*.jpg;*.jpeg;*.png;*.bmp",
                                            )
                                        })
                                        .await;
                                    if let Some(path) = picked {
                                        let p2 = path.clone();
                                        let res = cx
                                            .background_executor()
                                            .spawn(async move {
                                                native_pages::set_lockscreen_image(&p2)
                                            })
                                            .await;
                                        let _ = this.update_in(cx, |this, window, cx| {
                                            let l = this.lang();
                                            this.lockscreen_input.update(cx, |i, cx| {
                                                i.set_value(path.clone(), window, cx);
                                            });
                                            this.lockscreen_image = path;
                                            match res {
                                                Ok(()) => this.toast_ok(
                                                    tr(l, "锁屏壁纸已更新", "鎖定畫面桌布已更新", "Lock screen image updated"),
                                                    cx,
                                                ),
                                                Err(e) => this.toast_err(format!("{}", e), cx),
                                            }
                                        });
                                    }
                                })
                                .detach();
                            }),
                        ))
                        .child(primary_action_button(
                            "pers-apply-ls",
                            tr(lang, "应用", "套用", "Apply"),
                            None,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                let path = this.lockscreen_input.read(cx).value().to_string();
                                if let Err(msg) = validate_image_path(&path) {
                                    this.toast_err(msg, cx);
                                    return;
                                }
                                let p = path.trim().to_string();
                                cx.spawn(async move |this, cx| {
                                    let p_bg = p.clone();
                                    let res = cx
                                        .background_executor()
                                        .spawn(async move {
                                            native_pages::set_lockscreen_image(&p_bg)
                                        })
                                        .await;
                                    let _ = this.update(cx, |this, cx| match res {
                                        Ok(()) => {
                                            let l = this.lang();
                                            this.lockscreen_image = p;
                                            this.toast_ok(
                                                tr(l, "锁屏壁纸已应用", "鎖定畫面桌布已套用", "Lock screen image applied"),
                                                cx,
                                            );
                                        }
                                        Err(e) => this.toast_err(format!("{}", e), cx),
                                    });
                                })
                                .detach();
                            }),
                        )),
                    false,
                    cx,
                ))
                .child(switch_row(
                    "pers-lock-spot",
                    tr(lang, "锁屏界面 Windows 聚焦", "鎖定畫面 Windows 焦點", "Windows Spotlight on lock screen"),
                    tr(
                        lang,
                        "在锁屏界面自动轮换每日精选高清摄影壁纸",
                        "在鎖定畫面自動輪換每日精選高畫質攝影桌布",
                        "Rotate curated daily photography on your lock screen",
                    ),
                    app.pers_extras.lockscreen_spotlight,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let en = *checked;
                        this.pers_extras.lockscreen_spotlight = en;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = pers_apps_full::set_lockscreen_spotlight(en);
                            })
                            .detach();
                        let l = this.lang();
                        this.toast_ok(
                            if en {
                                tr(l, "已开启锁屏 Windows 聚焦", "已開啟鎖定畫面 Windows 焦點", "Lock screen Spotlight enabled")
                            } else {
                                tr(l, "已关闭锁屏 Windows 聚焦", "已關閉鎖定畫面 Windows 焦點", "Lock screen Spotlight disabled")
                            },
                            cx,
                        );
                    }),
                ))
                .child(switch_row(
                    "pers-lock-ads",
                    tr(
                        lang,
                        "关闭锁屏界面上的趣味事实与提示",
                        "關閉鎖定畫面上的趣聞、提示與秘訣",
                        "Disable fun facts and tips on lock screen",
                    ),
                    tr(
                        lang,
                        "禁用锁屏界面自动推送的内容推荐与提示文案",
                        "停用鎖定畫面自動推送的內容推薦與提示文字",
                        "Turn off recommended content and tips shown on the lock screen",
                    ),
                    app.personalization.lock_screen_ads_off,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        let l = this.lang();
                        this.personalization.lock_screen_ads_off = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = personalization::set_disable_lock_screen_ads(v);
                            })
                            .detach();
                        this.toast_ok(
                            tr(l, "已更新锁屏推荐设置", "已更新鎖定畫面推薦設定", "Lock screen tips setting updated"),
                            cx,
                        );
                    }),
                )),
        )
        .child(section_title(
            tr(lang, "屏幕保护程序", "螢幕保護程式", "Screen saver"),
            cx,
        ))
        .child(
            card(cx)
                .child(setting_row(
                    tr(lang, "屏幕保护程序样式", "螢幕保護程式樣式", "Screen saver style"),
                    tr(lang, "电脑空闲一段时间后自动启动的屏幕保护动画", "電腦閒置一段時間後自動啟動的螢幕保護動畫", "Animation shown after your PC sits idle"),
                    dropdown_trigger(
                        "pers-scr-dd",
                        scr_label,
                        DROPDOWN_W,
                        cx,
                        cx.listener(|this, _, window, cx| {
                            this.open_screensaver_picker(window, cx);
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "空闲等待时间", "閒置等待時間", "Wait time before starting"),
                    tr(lang, "无键盘鼠标操作达到该时长后触发屏幕保护程序", "無鍵盤滑鼠操作達到該時長後觸發螢幕保護程式", "Minutes of inactivity before launching screen saver"),
                    segmented_options(
                        "pers-scr-to",
                        &[
                            ("5", tr(lang, "5 分钟", "5 分鐘", "5 min")),
                            ("10", tr(lang, "10 分钟", "10 分鐘", "10 min")),
                            ("15", tr(lang, "15 分钟", "15 分鐘", "15 min")),
                            ("30", tr(lang, "30 分钟", "30 分鐘", "30 min")),
                        ],
                        scr_to,
                        window,
                        cx,
                        move |val, _, app_cx| {
                            let mins: u32 = val.parse().unwrap_or(10);
                            e_scr_t.update(app_cx, |this, cx| {
                                this.pers_extras.screensaver_timeout_mins = mins;
                                let path = this.pers_extras.screensaver_exe.clone();
                                let sec = this.pers_extras.screensaver_secure;
                                cx.background_executor()
                                    .spawn(async move {
                                        let _ = pers_apps_full::set_screensaver(&path, mins, sec);
                                    })
                                    .detach();
                                let l = this.lang();
                                this.toast_ok(
                                    tr_owned(
                                        l,
                                        format!("屏保等待时间已设为 {} 分钟", mins),
                                        format!("螢幕保護等待時間已設為 {} 分鐘", mins),
                                        format!("Screen saver wait set to {} min", mins),
                                    ),
                                    cx,
                                );
                            });
                        },
                    ),
                    false,
                    cx,
                ))
                .child(switch_row(
                    "pers-scr-sec",
                    tr(lang, "恢复时显示登录屏幕", "恢復時顯示登入畫面", "On resume, display logon screen"),
                    tr(lang, "从屏幕保护程序唤醒时要求输入密码或 PIN 解锁", "從螢幕保護程式喚醒時要求輸入密碼或 PIN 解鎖", "Require password or PIN when waking from screen saver"),
                    app.pers_extras.screensaver_secure,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let sec = *checked;
                        this.pers_extras.screensaver_secure = sec;
                        let path = this.pers_extras.screensaver_exe.clone();
                        let mins = this.pers_extras.screensaver_timeout_mins;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = pers_apps_full::set_screensaver(&path, mins, sec);
                            })
                            .detach();
                        let l = this.lang();
                        this.toast_ok(
                            tr(l, "已更新屏保恢复锁定设置", "已更新螢幕保護恢復鎖定設定", "Screen saver lock setting updated"),
                            cx,
                        );
                    }),
                )),
        )
}

fn render_taskbar(app: &SettingsApp, window: &mut Window, cx: &mut Context<SettingsApp>) -> Div {
    let lang = app.lang();
    let p = &app.personalization;
    let caps = app.win_caps;
    let e_align = cx.entity().clone();
    let e_edge = cx.entity().clone();
    let e_search = cx.entity().clone();
    let search_str = match p.taskbar_search_mode {
        0 => "0",
        1 => "1",
        2 => "2",
        _ => if caps.is_win11 { "3" } else { "1" },
    };
    let edge_str = match p.taskbar_edge {
        0 => "0",
        1 => "1",
        2 => "2",
        _ => "3",
    };

    let search_opts: Vec<(&'static str, &'static str)> = if caps.is_win11 {
        vec![
            ("0", tr(lang, "隐藏", "隱藏", "Hide")),
            ("1", tr(lang, "仅图标", "僅圖示", "Icon only")),
            ("3", tr(lang, "图标和标签", "圖示和標籤", "Icon & label")),
            ("2", tr(lang, "搜索框", "搜尋方塊", "Search box")),
        ]
    } else {
        vec![
            ("0", tr(lang, "隐藏", "隱藏", "Hide")),
            ("1", tr(lang, "显示搜索图标", "顯示搜尋圖示", "Search icon")),
            ("2", tr(lang, "显示搜索框", "顯示搜尋方塊", "Search box")),
        ]
    };

    let mut tb_card = card(cx);
    if caps.supports_taskbar_align {
        tb_card = tb_card.child(setting_row(
            tr(lang, "任务栏对齐方式", "工作列對齊方式", "Taskbar alignment"),
            tr(
                lang,
                "设置 Windows 11 任务栏图标居中或靠左排列",
                "設定 Windows 11 工作列圖示置中或靠左排列",
                "Align Windows 11 taskbar icons to the center or left",
            ),
            segmented_options(
                "tb-align",
                &[
                    ("center", tr(lang, "居中", "置中", "Center")),
                    ("left", tr(lang, "靠左", "靠左", "Left")),
                ],
                if p.taskbar_align_left { "left" } else { "center" },
                window,
                cx,
                move |val, _, app_cx| {
                    let left = val == "left";
                    e_align.update(app_cx, |this, cx| {
                        let l = this.lang();
                        this.personalization.taskbar_align_left = left;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = personalization::set_taskbar_align_left(left);
                            })
                            .detach();
                        this.toast_ok(
                            if left {
                                tr(l, "任务栏已设为靠左对齐", "工作列已設為靠左對齊", "Taskbar aligned left")
                            } else {
                                tr(l, "任务栏已设为居中对齐", "工作列已設為置中對齊", "Taskbar aligned center")
                            },
                            cx,
                        );
                    });
                },
            ),
            false,
            cx,
        ));
    }
    if caps.supports_taskbar_edge {
        tb_card = tb_card.child(setting_row(
            tr(lang, "任务栏在屏幕上的位置（Windows 10）", "工作列在螢幕上的位置（Windows 10）", "Taskbar location on screen (Windows 10)"),
            tr(
                lang,
                "选择任务栏停靠在桌面底部、顶部、左侧或右侧（重启资源管理器生效）",
                "選擇工作列停靠在桌面底部、頂部、左側或右側（重啟檔案總管生效）",
                "Dock taskbar at bottom, top, left, or right (restart Explorer to apply)",
            ),
            segmented_options(
                "tb-edge",
                &[
                    ("3", tr(lang, "底部", "底部", "Bottom")),
                    ("1", tr(lang, "顶部", "頂部", "Top")),
                    ("0", tr(lang, "左侧", "左側", "Left")),
                    ("2", tr(lang, "右侧", "右側", "Right")),
                ],
                edge_str,
                window,
                cx,
                move |val, _, app_cx| {
                    let edge = val.parse::<u32>().unwrap_or(3);
                    e_edge.update(app_cx, |this, cx| {
                        let l = this.lang();
                        this.personalization.taskbar_edge = edge;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = personalization::set_taskbar_edge(edge);
                            })
                            .detach();
                        this.toast_ok(
                            tr(
                                l,
                                "已更新任务栏停靠位置（重启资源管理器后生效）",
                                "已更新工作列停靠位置（重啟檔案總管後生效）",
                                "Taskbar position updated (restart Explorer to take effect)",
                            ),
                            cx,
                        );
                    });
                },
            ),
            false,
            cx,
        ));
    }
    if caps.supports_small_taskbar {
        tb_card = tb_card.child(switch_row(
            "tb-small-icons",
            tr(lang, "使用小任务栏按钮（Windows 10）", "使用小型工作列按鈕（Windows 10）", "Use small taskbar buttons (Windows 10)"),
            tr(
                lang,
                "缩小任务栏高度与图标尺寸，腾出更多桌面显示空间",
                "縮小工作列高度與圖示尺寸，騰出更多桌面顯示空間",
                "Reduce taskbar height and icon size for more screen space",
            ),
            p.taskbar_small_icons,
            false,
            cx,
            cx.listener(|this, checked: &bool, _, cx| {
                let v = *checked;
                let l = this.lang();
                this.personalization.taskbar_small_icons = v;
                cx.background_executor()
                    .spawn(async move {
                        let _ = personalization::set_taskbar_small_icons(v);
                    })
                    .detach();
                this.toast_ok(
                    tr(l, "已更新小任务栏按钮设置", "已更新小型工作列按鈕設定", "Small taskbar buttons updated"),
                    cx,
                );
            }),
        ));
    }
    tb_card = tb_card
        .child(setting_row(
            tr(lang, "任务栏搜索样式", "工作列搜尋樣式", "Taskbar search"),
            tr(
                lang,
                "控制任务栏上搜索按钮的展示形态",
                "控制工作列上搜尋按鈕的顯示樣式",
                "Control how search appears on the taskbar",
            ),
            segmented_options(
                "tb-search",
                &search_opts,
                search_str,
                window,
                cx,
                move |val, _, app_cx| {
                    let mode = val.parse::<u32>().unwrap_or(1);
                    e_search.update(app_cx, |this, cx| {
                        let l = this.lang();
                        this.personalization.taskbar_search_mode = mode;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = personalization::set_taskbar_search_mode(mode);
                            })
                            .detach();
                        this.toast_ok(
                            tr(l, "已更新任务栏搜索样式", "已更新工作列搜尋樣式", "Taskbar search style updated"),
                            cx,
                        );
                    });
                },
            ),
            false,
            cx,
        ))
        .child(switch_row(
            "tb-taskview",
            tr(lang, "任务视图按钮", "工作檢視按鈕", "Task view button"),
            tr(
                lang,
                "在任务栏上显示多桌面与任务视图切换按钮",
                "在工作列上顯示多桌面與工作檢視切換按鈕",
                "Show the virtual desktops and Task View button on the taskbar",
            ),
            p.taskbar_task_view,
            false,
            cx,
            cx.listener(|this, checked: &bool, _, cx| {
                let v = *checked;
                let l = this.lang();
                this.personalization.taskbar_task_view = v;
                cx.background_executor()
                    .spawn(async move {
                        let _ = personalization::set_taskbar_task_view(v);
                    })
                    .detach();
                this.toast_ok(
                    tr(l, "已更新任务视图按钮设置", "已更新工作檢視按鈕設定", "Task view button updated"),
                    cx,
                );
            }),
        ))
        .child(switch_row(
            "tb-autohide",
            tr(lang, "自动隐藏任务栏", "自動隱藏工作列", "Automatically hide the taskbar"),
            tr(
                lang,
                "鼠标离开屏幕边缘时收起任务栏以最大化应用视口空间",
                "滑鼠離開螢幕邊緣時收合工作列以最大化應用程式檢視空間",
                "Collapse the taskbar when not hovering near the screen edge",
            ),
            app.pers_extras.taskbar_auto_hide,
            false,
            cx,
            cx.listener(|this, checked: &bool, _, cx| {
                let en = *checked;
                this.pers_extras.taskbar_auto_hide = en;
                cx.background_executor()
                    .spawn(async move {
                        let _ = pers_apps_full::set_taskbar_auto_hide(en);
                    })
                    .detach();
                let l = this.lang();
                this.toast_ok(
                    if en {
                        tr(l, "已开启任务栏自动隐藏", "已開啟工作列自動隱藏", "Taskbar auto-hide enabled")
                    } else {
                        tr(l, "已关闭任务栏自动隐藏", "已關閉工作列自動隱藏", "Taskbar auto-hide disabled")
                    },
                    cx,
                );
            }),
        ))
        .child(switch_row(
            "tb-mm",
            tr(lang, "在所有显示器上显示任务栏", "在所有顯示器上顯示工作列", "Show taskbar on all displays"),
            tr(
                lang,
                "连接多台显示器时在每块副屏底部同步展示任务栏",
                "連接多台顯示器時在每塊副螢幕底部同步顯示工作列",
                "Display a taskbar across all connected monitors",
            ),
            app.pers_extras.taskbar_multi_monitor,
            !caps.supports_widgets
                && !caps.supports_tablet_mode
                && !caps.supports_taskbar_seconds
                && !caps.supports_start_fullscreen,
            cx,
            cx.listener(|this, checked: &bool, _, cx| {
                let en = *checked;
                this.pers_extras.taskbar_multi_monitor = en;
                cx.background_executor()
                    .spawn(async move {
                        let _ = pers_apps_full::set_taskbar_multi_monitor(en);
                    })
                    .detach();
                let l = this.lang();
                this.toast_ok(
                    tr(l, "已更新多显示器任务栏设置", "已更新多顯示器工作列設定", "Multi-display taskbar updated"),
                    cx,
                );
            }),
        ));
    if caps.supports_taskbar_seconds {
        tb_card = tb_card.child(switch_row(
            "tb-seconds",
            tr(lang, "在系统托盘时钟中显示秒数（Windows 11）", "在系統匣時鐘中顯示秒數（Windows 11）", "Show seconds in system tray clock (Windows 11)"),
            tr(
                lang,
                "在右下角任务栏时间上精确显示当前秒数",
                "在右下角工作列時間上精確顯示目前秒數",
                "Display live seconds in the bottom-right taskbar clock",
            ),
            app.pers_extras.taskbar_show_seconds,
            !caps.supports_widgets && !caps.supports_tablet_mode && !caps.supports_start_fullscreen,
            cx,
            cx.listener(|this, checked: &bool, _, cx| {
                let en = *checked;
                this.pers_extras.taskbar_show_seconds = en;
                cx.background_executor()
                    .spawn(async move {
                        let _ = pers_apps_full::set_taskbar_show_seconds(en);
                    })
                    .detach();
                let l = this.lang();
                this.toast_ok(
                    tr(l, "已更新任务栏时钟秒数显示", "已更新工作列時鐘秒數顯示", "Taskbar clock seconds updated"),
                    cx,
                );
            }),
        ));
    }
    if caps.supports_start_fullscreen {
        tb_card = tb_card.child(switch_row(
            "tb-start-fs",
            tr(lang, "使用全屏「开始」菜单（Windows 10）", "使用全螢幕「開始」功能表（Windows 10）", "Use Start full screen (Windows 10)"),
            tr(
                lang,
                "打开开始菜单时以全屏磁贴视图展示",
                "開啟開始功能表時以全螢幕動態磚檢視顯示",
                "Expand the Start menu to full screen when opened",
            ),
            app.pers_extras.start_fullscreen,
            !caps.supports_widgets && !caps.supports_tablet_mode,
            cx,
            cx.listener(|this, checked: &bool, _, cx| {
                let en = *checked;
                this.pers_extras.start_fullscreen = en;
                cx.background_executor()
                    .spawn(async move {
                        let _ = pers_apps_full::set_start_fullscreen(en);
                    })
                    .detach();
                let l = this.lang();
                this.toast_ok(
                    tr(l, "已更新全屏开始菜单设置", "已更新全螢幕開始功能表設定", "Full-screen Start setting updated"),
                    cx,
                );
            }),
        ));
    }
    if caps.supports_widgets {
        tb_card = tb_card.child(switch_row(
            "tb-widgets",
            tr(lang, "小组件按钮", "小工具按鈕", "Widgets button"),
            tr(
                lang,
                "在任务栏左侧显示天气与资讯小组件入口",
                "在工作列左側顯示天氣與資訊小工具入口",
                "Show weather and news widgets entry on the taskbar",
            ),
            p.taskbar_widgets,
            true,
            cx,
            cx.listener(|this, checked: &bool, _, cx| {
                let v = *checked;
                let l = this.lang();
                this.personalization.taskbar_widgets = v;
                cx.background_executor()
                    .spawn(async move {
                        let _ = personalization::set_taskbar_widgets(v);
                    })
                    .detach();
                this.toast_ok(
                    tr(l, "已更新小组件按钮设置", "已更新小工具按鈕設定", "Widgets button updated"),
                    cx,
                );
            }),
        ));
    }
    if caps.supports_tablet_mode {
        tb_card = tb_card.child(switch_row(
            "tb-tablet-mode",
            tr(lang, "平板模式（Windows 10）", "平板電腦模式（Windows 10）", "Tablet mode (Windows 10)"),
            tr(
                lang,
                "针对触控设备优化开始菜单与全屏窗口交互体验",
                "針對觸控裝置最佳化開始功能表與全螢幕視窗互動體驗",
                "Optimize Start menu and full-screen windows for touch devices",
            ),
            p.tablet_mode,
            true,
            cx,
            cx.listener(|this, checked: &bool, _, cx| {
                let v = *checked;
                let l = this.lang();
                this.personalization.tablet_mode = v;
                cx.background_executor()
                    .spawn(async move {
                        let _ = personalization::set_tablet_mode(v);
                    })
                    .detach();
                this.toast_ok(
                    if v {
                        tr(l, "已开启平板模式", "已開啟平板電腦模式", "Tablet mode enabled")
                    } else {
                        tr(l, "已关闭平板模式", "已關閉平板電腦模式", "Tablet mode disabled")
                    },
                    cx,
                );
            }),
        ));
    }

    let mut shell_card = card(cx);
    if caps.supports_modern_ctx_menu {
        shell_card = shell_card
            .child(switch_row(
                "pers-classic-menu",
                tr(lang, "恢复经典完整右键菜单", "還原傳統完整右鍵選單", "Restore classic context menu"),
                tr(
                    lang,
                    "直接展示完整桌面与文件右键菜单，无需点击「显示更多选项」（重启资源管理器生效）",
                    "直接顯示完整桌面與檔案右鍵選單，無需點擊「顯示其他選項」（重啟檔案總管生效）",
                    "Show full desktop and file right-click menu directly without 'Show more options' (restart Explorer)",
                ),
                p.classic_context_menu,
                false,
                cx,
                cx.listener(|this, checked: &bool, _, cx| {
                    let v = *checked;
                    let l = this.lang();
                    this.personalization.classic_context_menu = v;
                    cx.background_executor()
                        .spawn(async move {
                            let _ = personalization::set_classic_context_menu(v);
                        })
                        .detach();
                    this.toast_ok(
                        tr(l, "已更新右键菜单样式", "已更新右鍵選單樣式", "Context menu style updated"),
                        cx,
                    );
                }),
            ))
            .child(switch_row(
                "pers-start-rec",
                tr(lang, "关闭开始菜单推荐内容", "關閉開始功能表推薦內容", "Disable Start menu recommendations"),
                tr(
                    lang,
                    "隐藏开始菜单中的推广应用、提示与账户通知横幅",
                    "隱藏開始功能表中的推廣應用程式、提示與帳戶通知橫幅",
                    "Hide promoted apps, tips, and account banners in Start menu",
                ),
                p.start_recommendations_off,
                false,
                cx,
                cx.listener(|this, checked: &bool, _, cx| {
                    let v = *checked;
                    let l = this.lang();
                    this.personalization.start_recommendations_off = v;
                    cx.background_executor()
                        .spawn(async move {
                            let _ = personalization::set_disable_start_recommendations(v);
                        })
                        .detach();
                    this.toast_ok(
                        tr(l, "已更新开始菜单推荐设置", "已更新開始功能表推薦設定", "Start recommendations setting updated"),
                        cx,
                    );
                }),
            ));
    }
    shell_card = shell_card
        .child(switch_row(
            "pers-web-search",
            tr(lang, "关闭搜索栏在线网页推荐", "關閉搜尋列線上網頁推薦", "Disable web search in Start"),
            tr(
                lang,
                "让 Windows 搜索专注检索本地文件与应用程序",
                "讓 Windows 搜尋專注於檢索本機檔案與應用程式",
                "Focus Windows Search exclusively on local files and apps",
            ),
            p.web_search_disabled,
            false,
            cx,
            cx.listener(|this, checked: &bool, _, cx| {
                let v = *checked;
                let l = this.lang();
                this.personalization.web_search_disabled = v;
                cx.background_executor()
                    .spawn(async move {
                        let _ = personalization::set_disable_web_search(v);
                    })
                    .detach();
                this.toast_ok(
                    tr(l, "已更新搜索栏在线建议设置", "已更新搜尋列線上建議設定", "Search web suggestions updated"),
                    cx,
                );
            }),
        ))
        .child(switch_row(
            "pers-file-ext",
            tr(lang, "始终显示文件扩展名", "一律顯示副檔名", "Always show file extensions"),
            tr(
                lang,
                "在文件资源管理器中完整展示文件后缀名",
                "在檔案總管中完整顯示檔案副檔名",
                "Display full file name extensions in File Explorer",
            ),
            p.show_file_extensions,
            false,
            cx,
            cx.listener(|this, checked: &bool, _, cx| {
                let v = *checked;
                let l = this.lang();
                this.personalization.show_file_extensions = v;
                cx.background_executor()
                    .spawn(async move {
                        let _ = personalization::set_show_file_extensions(v);
                    })
                    .detach();
                this.toast_ok(
                    tr(l, "已更新文件扩展名显示", "已更新副檔名顯示", "File extensions visibility updated"),
                    cx,
                );
            }),
        ))
        .child(switch_row(
            "pers-hidden",
            tr(lang, "显示隐藏的文件和文件夹", "顯示隱藏的檔案與資料夾", "Show hidden files and folders"),
            tr(
                lang,
                "在文件资源管理器中显示带有隐藏属性的项目",
                "在檔案總管中顯示具有隱藏屬性的項目",
                "Display items with the hidden attribute in File Explorer",
            ),
            p.show_hidden_files,
            true,
            cx,
            cx.listener(|this, checked: &bool, _, cx| {
                let v = *checked;
                let l = this.lang();
                this.personalization.show_hidden_files = v;
                cx.background_executor()
                    .spawn(async move {
                        let _ = personalization::set_show_hidden_files(v);
                    })
                    .detach();
                this.toast_ok(
                    tr(l, "已更新隐藏文件显示设置", "已更新隱藏檔案顯示設定", "Hidden files visibility updated"),
                    cx,
                );
            }),
        ));

    let desktop_icon_switch = |id: &'static str,
                               guid: &'static str,
                               title: &'static str,
                               val: bool,
                               last: bool,
                               cx: &mut Context<SettingsApp>| {
        switch_row(
            id,
            title,
            tr(lang, "控制该系统图标是否显示在 Windows 桌面上", "控制該系統圖示是否顯示在 Windows 桌面上", "Show or hide this system icon on the Windows desktop"),
            val,
            last,
            cx,
            cx.listener(move |this, checked: &bool, _, cx| {
                let vis = *checked;
                match guid {
                    pers_apps_full::GUID_THIS_PC => this.pers_extras.icon_this_pc = vis,
                    pers_apps_full::GUID_RECYCLE_BIN => this.pers_extras.icon_recycle_bin = vis,
                    pers_apps_full::GUID_CONTROL_PANEL => this.pers_extras.icon_control_panel = vis,
                    pers_apps_full::GUID_NETWORK => this.pers_extras.icon_network = vis,
                    _ => this.pers_extras.icon_user_files = vis,
                }
                cx.background_executor()
                    .spawn(async move {
                        let _ = pers_apps_full::set_desktop_icon_visible(guid, vis);
                    })
                    .detach();
                let l = this.lang();
                this.toast_ok(
                    tr_owned(
                        l,
                        format!("桌面图标「{}」已{}", title, if vis { "显示" } else { "隐藏" }),
                        format!("桌面圖示「{}」已{}", title, if vis { "顯示" } else { "隱藏" }),
                        format!("Desktop icon \"{}\" {}", title, if vis { "shown" } else { "hidden" }),
                    ),
                    cx,
                );
            }),
        )
    };

    let mut root = v_flex()
        .w_full()
        .child(section_title(
            tr(lang, "任务栏行为与项目", "工作列行為與項目", "Taskbar behaviors & items"),
            cx,
        ))
        .child(tb_card)
        .child(section_title(
            tr(lang, "桌面系统图标显示", "桌面系統圖示顯示", "Desktop system icons"),
            cx,
        ))
        .child(
            card(cx)
                .child(desktop_icon_switch(
                    "dicon-pc",
                    pers_apps_full::GUID_THIS_PC,
                    tr(lang, "此电脑", "本機", "This PC"),
                    app.pers_extras.icon_this_pc,
                    false,
                    cx,
                ))
                .child(desktop_icon_switch(
                    "dicon-bin",
                    pers_apps_full::GUID_RECYCLE_BIN,
                    tr(lang, "回收站", "資源回收筒", "Recycle Bin"),
                    app.pers_extras.icon_recycle_bin,
                    false,
                    cx,
                ))
                .child(desktop_icon_switch(
                    "dicon-cp",
                    pers_apps_full::GUID_CONTROL_PANEL,
                    tr(lang, "控制面板", "控制台", "Control Panel"),
                    app.pers_extras.icon_control_panel,
                    false,
                    cx,
                ))
                .child(desktop_icon_switch(
                    "dicon-net",
                    pers_apps_full::GUID_NETWORK,
                    tr(lang, "网络", "網路", "Network"),
                    app.pers_extras.icon_network,
                    false,
                    cx,
                ))
                .child(desktop_icon_switch(
                    "dicon-usr",
                    pers_apps_full::GUID_USER_FILES,
                    tr(lang, "用户的文件", "使用者的檔案", "User's Files"),
                    app.pers_extras.icon_user_files,
                    true,
                    cx,
                )),
        )
        .child(section_title(
            if caps.is_win11 {
                tr(lang, "开始菜单、右键菜单与资源管理器", "開始功能表、右鍵選單與檔案總管", "Start menu, context menu & Explorer")
            } else {
                tr(lang, "搜索与文件资源管理器", "搜尋與檔案總管", "Search & File Explorer")
            },
            cx,
        ))
        .child(shell_card);

    if caps.supports_dynamic_lighting {
        let e_dl = cx.entity().clone();
        let dl_b = match app.pers_extras.dynamic_lighting_brightness {
            0..=37 => "25",
            38..=62 => "50",
            63..=87 => "75",
            _ => "100",
        };
        root = root
            .child(section_title(
                tr(lang, "动态光效（Windows 11 RGB 外设）", "動態光效（Windows 11 RGB 周邊）", "Dynamic Lighting (Windows 11)"),
                cx,
            ))
            .child(
                card(cx)
                    .child(switch_row(
                        "pers-dl-en",
                        tr(lang, "在我的设备上使用动态光效", "在我的裝置上使用動態光效", "Use Dynamic Lighting on my devices"),
                        tr(lang, "通过 Windows 统一控制兼容 HID LampArray 的 RGB 键盘与鼠标灯光", "透過 Windows 統一控制相容 HID LampArray 的 RGB 鍵盤與滑鼠燈光", "Control compatible HID LampArray RGB peripherals natively in Windows"),
                        app.pers_extras.dynamic_lighting_enabled,
                        false,
                        cx,
                        cx.listener(|this, checked: &bool, _, cx| {
                            let en = *checked;
                            this.pers_extras.dynamic_lighting_enabled = en;
                            let amb = this.pers_extras.dynamic_lighting_ambient;
                            let br = this.pers_extras.dynamic_lighting_brightness;
                            cx.background_executor()
                                .spawn(async move {
                                    let _ = pers_apps_full::set_dynamic_lighting(en, amb, br);
                                })
                                .detach();
                            let l = this.lang();
                            this.toast_ok(tr(l, "已更新动态光效开关", "已更新動態光效開關", "Dynamic Lighting updated"), cx);
                        }),
                    ))
                    .child(switch_row(
                        "pers-dl-amb",
                        tr(lang, "前景中的兼容应用始终控制照明", "前景中的相容應用程式一律控制照明", "Compatible apps in foreground always control lighting"),
                        tr(lang, "游戏或驱动应用处于前台时优先接管外设 RGB 灯效", "遊戲或驅動程式處於前景時優先接管周邊 RGB 燈效", "Allow foreground apps to take priority over RGB lighting"),
                        app.pers_extras.dynamic_lighting_ambient,
                        false,
                        cx,
                        cx.listener(|this, checked: &bool, _, cx| {
                            let amb = *checked;
                            this.pers_extras.dynamic_lighting_ambient = amb;
                            let en = this.pers_extras.dynamic_lighting_enabled;
                            let br = this.pers_extras.dynamic_lighting_brightness;
                            cx.background_executor()
                                .spawn(async move {
                                    let _ = pers_apps_full::set_dynamic_lighting(en, amb, br);
                                })
                                .detach();
                            let l = this.lang();
                            this.toast_ok(tr(l, "已更新前景灯效控制", "已更新前景燈效控制", "Foreground lighting priority updated"), cx);
                        }),
                    ))
                    .child(setting_row(
                        tr(lang, "动态光效亮度", "動態光效亮度", "Dynamic Lighting brightness"),
                        tr(lang, "调节支持动态光效外设的统一 LED 亮度档位", "調整支援動態光效周邊的統一 LED 亮度檔位", "Set LED brightness level for Dynamic Lighting devices"),
                        segmented_options(
                            "pers-dl-br",
                            &[("25", "25%"), ("50", "50%"), ("75", "75%"), ("100", "100%")],
                            dl_b,
                            window,
                            cx,
                            move |val, _, app_cx| {
                                let br: u32 = val.parse().unwrap_or(80);
                                e_dl.update(app_cx, |this, cx| {
                                    this.pers_extras.dynamic_lighting_brightness = br;
                                    let en = this.pers_extras.dynamic_lighting_enabled;
                                    let amb = this.pers_extras.dynamic_lighting_ambient;
                                    cx.background_executor()
                                        .spawn(async move {
                                            let _ = pers_apps_full::set_dynamic_lighting(en, amb, br);
                                        })
                                        .detach();
                                    let l = this.lang();
                                    this.toast_ok(
                                        tr_owned(
                                            l,
                                            format!("动态光效亮度已设为 {}%", br),
                                            format!("動態光效亮度已設為 {}%", br),
                                            format!("Dynamic Lighting brightness set to {}%", br),
                                        ),
                                        cx,
                                    );
                                });
                            },
                        ),
                        true,
                        cx,
                    )),
            );
    }

    root
}

fn render_fonts(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
    let lang = app.lang();
    let q = app.fonts_filter_input.read(cx).value().to_string().to_lowercase();
    let total = app.installed_fonts.len();
    let body = if !app.fonts_loaded {
        loading_box(
            tr(lang, "正在加载系统字体库", "正在載入系統字型庫", "Loading system fonts"),
            tr(
                lang,
                "读取本机已安装的 TrueType / OpenType 字体...",
                "讀取本機已安裝的 TrueType / OpenType 字型...",
                "Reading installed TrueType / OpenType fonts...",
            ),
            cx,
        )
    } else {
        let filtered: Vec<_> = app
            .installed_fonts
            .iter()
            .filter(|(name, file)| {
                q.is_empty()
                    || name.to_lowercase().contains(&q)
                    || file.to_lowercase().contains(&q)
            })
            .take(80)
            .cloned()
            .collect();
        let mut c = card(cx);
        let len = filtered.len();
        for (i, (name, file)) in filtered.into_iter().enumerate() {
            c = c.child(setting_row(
                name,
                file,
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child("Aa Bb 永 123"),
                i + 1 == len,
                cx,
            ));
        }
        if len == 0 {
            c = c.child(setting_row(
                tr(lang, "未找到匹配的字体", "找不到符合的字型", "No matching fonts found"),
                "",
                div(),
                true,
                cx,
            ));
        }
        c
    };

    v_flex()
        .w_full()
        .child(
            h_flex()
                .w_full()
                .mt_5()
                .mb_2()
                .items_center()
                .justify_between()
                .child(section_title_inline(
                    tr_owned(
                        lang,
                        format!("已安装的字体（共 {} 款）", total),
                        format!("已安裝的字型（共 {} 款）", total),
                        format!("Installed fonts ({})", total),
                    ),
                    cx,
                ))
                .child(
                    h_flex()
                        .items_center()
                        .gap_2()
                        .child(primary_action_button(
                            "pers-install-font",
                            tr(lang, "安装新字体", "安裝新字型", "Install font"),
                            Some(IconName::Plus),
                            cx,
                            cx.listener(|this, _, window, cx| {
                                let l = this.lang();
                                let dlg_title = tr(l, "选择要安装的字体文件", "選擇要安裝的字型檔案", "Select font file to install");
                                let dlg_filter = tr(
                                    l,
                                    "字体文件 (*.ttf;*.otf;*.ttc)",
                                    "字型檔案 (*.ttf;*.otf;*.ttc)",
                                    "Font files (*.ttf;*.otf;*.ttc)",
                                );
                                cx.spawn_in(window, async move |this, cx| {
                                    let picked = cx
                                        .background_executor()
                                        .spawn(async move {
                                            native_pages::pick_file_dialog(
                                                dlg_title,
                                                dlg_filter,
                                                "*.ttf;*.otf;*.ttc",
                                            )
                                        })
                                        .await;
                                    if let Some(path) = picked {
                                        let (res, fonts) = cx
                                            .background_executor()
                                            .spawn(async move {
                                                let r = pers_apps_full::install_font_file(&path);
                                                (r, native_pages::query_installed_fonts())
                                            })
                                            .await;
                                        let _ = this.update(cx, |this, cx| {
                                            let l = this.lang();
                                            this.installed_fonts = fonts;
                                            match res {
                                                Ok(name) => this.toast_ok(
                                                    tr_owned(
                                                        l,
                                                        format!("已安装字体「{}」并立即生效", name),
                                                        format!("已安裝字型「{}」並立即生效", name),
                                                        format!("Font \"{}\" installed and activated", name),
                                                    ),
                                                    cx,
                                                ),
                                                Err(e) => this.toast_err(format!("{}", e), cx),
                                            }
                                        });
                                    }
                                })
                                .detach();
                            }),
                        ))
                        .child(styled_input(
                            &app.fonts_filter_input,
                            Some(INPUT_W),
                            Some(IconName::Search),
                            false,
                            cx,
                        )),
                ),
        )
        .child(body)
}
