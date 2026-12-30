use crate::app::SettingsApp;
use crate::ui::{
    DROPDOWN_W, DROPDOWN_W_WIDE, INPUT_W, card, danger_action_button, datetime_trigger,
    dropdown_trigger, page_header, primary_action_button, section_title, segmented_options,
    setting_row, status_pill, styled_input, subtle_action_button, switch_row,
};
use chrono::{Datelike, Local};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::*;
use rws_core::{NavPage, ResolvedLang, tr, tr_owned, validate_ntp_server};
use rws_win_api::{accounts_time, advanced, native_pages, user_media_full};

pub fn render(
    app: &mut SettingsApp,
    window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let lang = app.lang();
    let tl = &app.time_lang;
    let now_str = match lang {
        ResolvedLang::EnUs => Local::now().format("%Y-%m-%d  %H:%M:%S").to_string(),
        _ => Local::now().format("%Y年%m月%d日  %H:%M:%S").to_string(),
    };
    let is_24h = tl.short_time_format.contains('H');
    let entity_fmt = cx.entity().clone();

    let mut kbd_card = card(cx);
    let active_kbds = &app.active_keyboard_layouts;
    if active_kbds.is_empty() {
        kbd_card = kbd_card.child(setting_row(
            tr(lang, "默认系统键盘布局", "預設系統鍵盤配置", "Default System Keyboard Layout"),
            tr_owned(
                lang,
                format!("当前区域设置：{}", tl.locale_name),
                format!("目前地區設定：{}", tl.locale_name),
                format!("Current locale: {}", tl.locale_name),
            ),
            status_pill(tr(lang, "首选", "首選", "Primary"), true, cx),
            false,
            cx,
        ));
    } else {
        for (i, (_, klid, name)) in active_kbds.iter().enumerate() {
            let k_prom = klid.clone();
            let k_rm = klid.clone();
            let nm_prom = name.clone();
            let nm_rm = name.clone();
            let mut ctrl = h_flex().items_center().gap_2().child(status_pill(
                if i == 0 {
                    tr(lang, "首选", "首選", "Primary")
                } else {
                    tr(lang, "已启用", "已啟用", "Active")
                },
                i == 0,
                cx,
            ));
            if i > 0 {
                ctrl = ctrl.child(subtle_action_button(
                    SharedString::from(format!("kbd-top-{}", i)),
                    tr(lang, "设为首选", "設為首選", "Set Primary"),
                    None,
                    cx,
                    cx.listener(move |_this, _, _, cx| {
                        let k = k_prom.clone();
                        let nm = nm_prom.clone();
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move {
                                    accounts_time::set_primary_keyboard_layout(&k)
                                        .map(|_| accounts_time::query_active_keyboard_layouts())
                                })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                match res {
                                    Ok(fresh) => {
                                        this.active_keyboard_layouts = fresh;
                                        this.toast_ok(
                                            tr_owned(
                                                l,
                                                format!("已将「{}」设为首选键盘布局", nm),
                                                format!("已將「{}」設為首選鍵盤配置", nm),
                                                format!("Set \"{}\" as primary keyboard layout", nm),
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
                ));
            }
            if active_kbds.len() > 1 {
                ctrl = ctrl.child(danger_action_button(
                    SharedString::from(format!("kbd-rm-{}", i)),
                    tr(lang, "移除", "移除", "Remove"),
                    Some(IconName::Trash),
                    cx,
                    cx.listener(move |_this, _, _, cx| {
                        let k = k_rm.clone();
                        let nm = nm_rm.clone();
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move {
                                    accounts_time::remove_keyboard_layout(&k)
                                        .map(|_| accounts_time::query_active_keyboard_layouts())
                                })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                match res {
                                    Ok(fresh) => {
                                        this.active_keyboard_layouts = fresh;
                                        this.toast_ok(
                                            tr_owned(
                                                l,
                                                format!("已移除键盘布局「{}」", nm),
                                                format!("已移除鍵盤配置「{}」", nm),
                                                format!("Removed keyboard layout \"{}\"", nm),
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
                ));
            }

            kbd_card = kbd_card.child(setting_row(
                name.clone(),
                tr_owned(
                    lang,
                    format!("键盘布局顺位 #{} · 区域 {}", i + 1, tl.locale_name),
                    format!("鍵盤配置順位 #{} · 地區 {}", i + 1, tl.locale_name),
                    format!("Layout priority #{} · Locale {}", i + 1, tl.locale_name),
                ),
                ctrl,
                false,
                cx,
            ));
        }
    }

    let total_kbds = app.all_keyboard_layouts.len().max(200);
    kbd_card = kbd_card.child(setting_row(
        tr(lang, "添加新的键盘布局", "新增鍵盤配置", "Add a Keyboard Layout"),
        tr_owned(
            lang,
            format!("从 Windows 全部 {} 种系统键盘布局中搜索并添加", total_kbds),
            format!("自 Windows 全部 {} 種系統鍵盤配置中搜尋並新增", total_kbds),
            format!("Search and add from all {} Windows keyboard layouts", total_kbds),
        ),
        subtle_action_button(
            "tl-add-kbd-btn",
            tr(lang, "选择并添加键盘布局", "選擇並新增鍵盤配置", "Add Keyboard Layout"),
            Some(IconName::Plus),
            cx,
            cx.listener(|this, _, window, cx| {
                this.open_add_keyboard_picker(window, cx);
            }),
        ),
        true,
        cx,
    ));

    let total_tzs = app.all_timezones.len().max(140);
    v_flex()
        .w_full()
        .child(page_header(
            NavPage::TimeAndLanguage.title_loc(lang),
            NavPage::TimeAndLanguage.subtitle_loc(lang),
            Some(
                primary_action_button(
                    "tl-ntp-sync",
                    tr(lang, "立即同步时间", "立即同步時間", "Sync Now"),
                    Some(IconName::RefreshCw),
                    cx,
                    cx.listener(|this, _, _, cx| {
                        let l = this.lang();
                        this.toast_ok(
                            tr(l, "正在后台同步网络时间...", "正在背景同步網路時間...", "Syncing network time in background..."),
                            cx,
                        );
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async { advanced::sync_ntp_time() })
                                .await;
                            let _ = this.update(cx, |this, cx| match res {
                                Ok(msg) => this.toast_ok(msg, cx),
                                Err(e) => this.toast_err(format!("{}", e), cx),
                            });
                        })
                        .detach();
                    }),
                )
                .into_any_element(),
            ),
            cx,
        ))
        .child(section_title(tr(lang, "日期与时间", "日期與時間", "Date & Time"), cx))
        .child(
            card(cx)
                .child(setting_row(
                    tr(lang, "当前系统时间", "目前系統時間", "Current System Time"),
                    tr_owned(
                        lang,
                        format!("当前时区：{}", tl.timezone_display),
                        format!("目前時區：{}", tl.timezone_display),
                        format!("Current time zone: {}", tl.timezone_display),
                    ),
                    div()
                        .text_sm()
                        .font_semibold()
                        .text_color(cx.theme().primary)
                        .child(now_str),
                    false,
                    cx,
                ))
                .child(switch_row(
                    "tl-auto-time",
                    tr(lang, "自动设置时间", "自動設定時間", "Set time automatically"),
                    tr(
                        lang,
                        "通过 Windows 时间服务自动校准本地日期与时间（关闭后可手动调整）",
                        "透過 Windows 時間服務自動校準本機日期與時間（關閉後可手動調整）",
                        "Sync system clock via Windows Time service (turn off to set manually)",
                    ),
                    app.auto_time_sync,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.auto_time_sync = v;
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move { accounts_time::set_auto_time_sync(v) })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                match res {
                                    Ok(()) => this.toast_ok(
                                        if v {
                                            tr(l, "已开启自动设置时间", "已開啟自動設定時間", "Automatic time sync enabled")
                                        } else {
                                            tr(
                                                l,
                                                "已关闭自动设置时间，可使用下方日期与时间选择器手动修改",
                                                "已關閉自動設定時間，可使用下方日期與時間選擇器手動修改",
                                                "Automatic time disabled; use the date & time pickers below",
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
                .child(setting_row(
                    tr(lang, "手动设置日期与时间", "手動設定日期與時間", "Set date and time manually"),
                    tr(
                        lang,
                        "通过日历日期选择器与时钟时间选择器直接修改系统日期与时间",
                        "透過日曆日期選擇器與時鐘時間選擇器直接修改系統日期與時間",
                        "Pick a date and time directly using visual calendar & clock pickers",
                    ),
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(datetime_trigger(
                            "tl-manual-date",
                            IconName::Calendar,
                            format!(
                                "{:04}-{:02}-{:02}",
                                app.manual_date.year(),
                                app.manual_date.month(),
                                app.manual_date.day()
                            ),
                            154.0,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                this.open_manual_date_picker(cx);
                            }),
                        ))
                        .child(datetime_trigger(
                            "tl-manual-time",
                            IconName::Clock,
                            format!("{:02}:{:02}", app.manual_time.0, app.manual_time.1),
                            120.0,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                this.open_manual_time_picker(cx);
                            }),
                        )),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "系统时区", "系統時區", "Time zone"),
                    tr_owned(
                        lang,
                        format!("完整支持全部 {} 个 Windows 时区，可按城市或 UTC 偏移搜索切换", total_tzs),
                        format!("完整支援全部 {} 個 Windows 時區，可依城市或 UTC 位移搜尋切換", total_tzs),
                        format!("Supports all {} Windows time zones; search by city or UTC offset", total_tzs),
                    ),
                    dropdown_trigger(
                        "tl-tz-dd",
                        tl.timezone_display.clone(),
                        DROPDOWN_W_WIDE,
                        cx,
                        cx.listener(|this, _, window, cx| {
                            this.open_timezone_picker(window, cx);
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(switch_row(
                    "tl-auto-tz",
                    tr(lang, "自动设置时区", "自動設定時區", "Set time zone automatically"),
                    tr(
                        lang,
                        "根据当前网络定位自动切换系统时区（启用 tzautoupdate 服务）",
                        "根據目前網路定位自動切換系統時區（啟用 tzautoupdate 服務）",
                        "Automatically update time zone based on location",
                    ),
                    app.time_lang_extras.auto_timezone,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let en = *checked;
                        this.time_lang_extras.auto_timezone = en;
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move { user_media_full::set_auto_timezone(en) })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                match res {
                                    Ok(()) => this.toast_ok(
                                        tr(l, "已更新自动时区设置", "已更新自動時區設定", "Automatic time zone updated"),
                                        cx,
                                    ),
                                    Err(e) => {
                                        this.time_lang_extras.auto_timezone = !en;
                                        this.toast_err(format!("{}", e), cx);
                                    }
                                }
                            });
                        })
                        .detach();
                    }),
                ))
                .child(switch_row(
                    "tl-auto-dst",
                    tr(lang, "自动调整夏令时", "自動調整日光節約時間", "Adjust for daylight saving time automatically"),
                    tr(
                        lang,
                        "在实行夏令时的地区自动提前或回调系统时钟",
                        "在實行日光節約時間的地區自動調整系統時鐘",
                        "Automatically adjust clock for daylight saving time transitions",
                    ),
                    app.time_lang_extras.auto_dst,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let en = *checked;
                        this.time_lang_extras.auto_dst = en;
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move { user_media_full::set_auto_dst(en) })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                match res {
                                    Ok(()) => this.toast_ok(
                                        tr(l, "已更新夏令时设置", "已更新日光節約時間設定", "Daylight saving setting updated"),
                                        cx,
                                    ),
                                    Err(e) => {
                                        this.time_lang_extras.auto_dst = !en;
                                        this.toast_err(format!("{}", e), cx);
                                    }
                                }
                            });
                        })
                        .detach();
                    }),
                ))
                .child(setting_row(
                    tr(lang, "自定义 NTP 时间服务器", "自訂 NTP 時間伺服器", "Custom NTP time server"),
                    tr(
                        lang,
                        "如 time.windows.com、ntp.aliyun.com 或 pool.ntp.org",
                        "如 time.windows.com、ntp.aliyun.com 或 pool.ntp.org",
                        "e.g. time.windows.com, time.cloudflare.com, or pool.ntp.org",
                    ),
                    {
                        let n_val = app.ntp_server_input.read(cx).value().to_string();
                        let n_bad = !n_val.trim().is_empty() && validate_ntp_server(&n_val).is_err();
                        h_flex()
                            .items_center()
                            .gap_2()
                            .child(styled_input(&app.ntp_server_input, Some(INPUT_W), None, n_bad, cx))
                            .child(primary_action_button(
                                "tl-ntp-save",
                                tr(lang, "保存并同步", "儲存並同步", "Save & Sync"),
                                None,
                                cx,
                                cx.listener(|this, _, _, cx| {
                                    let srv = this.ntp_server_input.read(cx).value().to_string();
                                    if let Err(msg) = validate_ntp_server(&srv) {
                                        this.toast_err(msg, cx);
                                        return;
                                    }
                                    let s = srv.trim().to_string();
                                    cx.spawn(async move |this, cx| {
                                        let s2 = s.clone();
                                        let res = cx
                                            .background_executor()
                                            .spawn(async move { user_media_full::set_ntp_server(&s2) })
                                            .await;
                                        let _ = this.update(cx, |this, cx| {
                                            let l = this.lang();
                                            match res {
                                                Ok(()) => {
                                                    this.time_lang_extras.ntp_server = s;
                                                    this.toast_ok(
                                                        tr(l, "NTP 时间服务器已更新并触发同步", "NTP 時間伺服器已更新並觸發同步", "NTP server updated and synced"),
                                                        cx,
                                                    );
                                                }
                                                Err(e) => this.toast_err(format!("{}", e), cx),
                                            }
                                        });
                                    })
                                    .detach();
                                }),
                            ))
                    },
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "时间显示格式", "時間顯示格式", "Time format"),
                    if is_24h {
                        tr(lang, "当前采用 24 小时制显示时间", "目前採用 24 小時制顯示時間", "Currently using 24-hour clock format")
                    } else {
                        tr(lang, "当前采用 12 小时制（上午 / 下午）显示时间", "目前採用 12 小時制（上午 / 下午）顯示時間", "Currently using 12-hour clock format (AM/PM)")
                    },
                    segmented_options(
                        "tl-timefmt",
                        &[
                            ("24", tr(lang, "24 小时制", "24 小時制", "24-hour")),
                            ("12", tr(lang, "12 小时制", "12 小時制", "12-hour")),
                        ],
                        if is_24h { "24" } else { "12" },
                        window,
                        cx,
                        move |val, _, app_cx| {
                            let h24 = val == "24";
                            entity_fmt.update(app_cx, |this, cx| {
                                this.time_lang.short_time_format =
                                    if h24 { "HH:mm".into() } else { "h:mm tt".into() };
                                cx.background_executor()
                                    .spawn(async move {
                                        let _ = native_pages::set_24h_time_format(h24);
                                    })
                                    .detach();
                                let l = this.lang();
                                this.toast_ok(
                                    if h24 {
                                        tr(l, "已切换为 24 小时制", "已切換為 24 小時制", "Switched to 24-hour format")
                                    } else {
                                        tr(l, "已切换为 12 小时制", "已切換為 12 小時制", "Switched to 12-hour format")
                                    },
                                    cx,
                                );
                            });
                        },
                    ),
                    true,
                    cx,
                )),
        )
        .child(section_title(
            tr(lang, "国家或地区与系统语言", "國家或地區與系統語言", "Country/Region & Windows Languages"),
            cx,
        ))
        .child({
            let country_lbl = match app.time_lang_extras.country_geo_id {
                45 => tr(lang, "中国", "中國", "China").to_string(),
                244 => tr(lang, "美国", "美國", "United States").to_string(),
                122 => tr(lang, "日本", "日本", "Japan").to_string(),
                242 => tr(lang, "英国", "英國", "United Kingdom").to_string(),
                94 => tr(lang, "德国", "德國", "Germany").to_string(),
                237 => tr(lang, "中国台湾", "台灣", "Taiwan").to_string(),
                104 => tr(lang, "中国香港", "香港", "Hong Kong").to_string(),
                215 => tr(lang, "新加坡", "新加坡", "Singapore").to_string(),
                134 => tr(lang, "韩国", "韓國", "South Korea").to_string(),
                39 => tr(lang, "加拿大", "加拿大", "Canada").to_string(),
                12 => tr(lang, "澳大利亚", "澳洲", "Australia").to_string(),
                other => format!("GeoID #{}", other),
            };
            let langs_summary = app.time_lang_extras.installed_ui_langs.join(", ");
            card(cx)
                .child(setting_row(
                    tr(lang, "国家或地区", "國家或地區", "Country or region"),
                    tr(lang, "Windows 与应用商店会据此提供本地化内容与服务", "Windows 與市集將據此提供在地化內容與服務", "Windows and apps use this to provide localized content"),
                    dropdown_trigger(
                        "tl-country-dd",
                        country_lbl,
                        DROPDOWN_W,
                        cx,
                        cx.listener(|this, _, window, cx| {
                            this.open_country_region_picker(window, cx);
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "区域格式（日期 / 货币 / 数字）", "地區格式（日期 / 貨幣 / 數字）", "Regional format (Date / Currency / Numbers)"),
                    tr(lang, "控制日期排列、货币符号与数字分组显示规则", "控制日期排列、貨幣符號與數字分組顯示規則", "Controls date ordering, currency symbols, and number grouping"),
                    dropdown_trigger(
                        "tl-regfmt-dd",
                        tl.locale_name.clone(),
                        DROPDOWN_W,
                        cx,
                        cx.listener(|this, _, window, cx| {
                            this.open_regional_format_picker(window, cx);
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "Windows 首选语言包", "Windows 慣用語言套件", "Windows preferred languages"),
                    tr_owned(
                        lang,
                        format!("已安装语言：{}", langs_summary),
                        format!("已安裝語言：{}", langs_summary),
                        format!("Installed languages: {}", langs_summary),
                    ),
                    subtle_action_button(
                        "tl-add-win-lang",
                        tr(lang, "添加系统语言", "新增系統語言", "Add a language"),
                        Some(IconName::Plus),
                        cx,
                        cx.listener(|this, _, window, cx| {
                            this.open_add_windows_language_picker(window, cx);
                        }),
                    ),
                    true,
                    cx,
                ))
        })
        .child(section_title(tr(lang, "语言与键盘布局", "語言與鍵盤配置", "Language & Keyboard Layouts"), cx))
        .child(kbd_card)
        .child(section_title(tr(lang, "键入与语音", "輸入與語音", "Typing & Speech"), cx))
        .child(
            card(cx)
                .child(switch_row(
                    "tl-spell",
                    tr(lang, "突出显示拼写错误的单词", "醒目提示拼錯的字詞", "Highlight misspelled words"),
                    tr(lang, "在输入文本时提供系统级拼写检查与纠错提示", "在輸入文字時提供系統級拼字檢查與更正提示", "Enable system-wide spell checking while typing"),
                    tl.auto_spellcheck,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.time_lang.auto_spellcheck = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = accounts_time::set_typing_spellcheck(v);
                            })
                            .detach();
                        let l = this.lang();
                        this.toast_ok(tr(l, "已更新拼写检查设置", "已更新拼字檢查設定", "Spellcheck setting updated"), cx);
                    }),
                ))
                .child(switch_row(
                    "tl-predict",
                    tr(lang, "硬件键盘文本建议", "硬體鍵盤文字建議", "Text suggestions on hardware keyboard"),
                    tr(lang, "使用物理键盘输入时自动显示候选词建议", "使用實體鍵盤輸入時自動顯示候選詞建議", "Show word suggestions while typing on a physical keyboard"),
                    tl.text_suggestions,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.time_lang.text_suggestions = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = accounts_time::set_typing_suggestions(v);
                            })
                            .detach();
                        let l = this.lang();
                        this.toast_ok(
                            tr(l, "已更新键盘文本建议设置", "已更新鍵盤文字建議設定", "Keyboard text suggestions updated"),
                            cx,
                        );
                    }),
                ))
                .child(switch_row(
                    "tl-speech",
                    tr(lang, "联机语音识别", "線上語音辨識", "Online speech recognition"),
                    tr(lang, "允许应用与听写功能使用云端语音识别服务", "允許應用程式與聽寫功能使用雲端語音辨識服務", "Allow apps and dictation to use cloud speech recognition"),
                    app.online_speech,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.online_speech = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = native_pages::set_online_speech(v);
                            })
                            .detach();
                        let l = this.lang();
                        this.toast_ok(
                            if v {
                                tr(l, "已开启联机语音识别", "已開啟線上語音辨識", "Online speech recognition enabled")
                            } else {
                                tr(l, "已关闭联机语音识别", "已關閉線上語音辨識", "Online speech recognition disabled")
                            },
                            cx,
                        );
                    }),
                )),
        )
        .into_any_element()
}
