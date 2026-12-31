use crate::app::{ConfirmAction, SettingsApp};
use crate::ui::{
    DROPDOWN_W, card, danger_action_button, datetime_trigger, dropdown_trigger, loading_box,
    page_header, primary_action_button, progress_banner, section_title, setting_row, status_pill,
    subtle_action_button, switch_row,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::{NavPage, tr, tr_owned};
use rws_win_api::{native_pages, privacy_update, security_update_full};

pub fn render(
    app: &mut SettingsApp,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let lang = app.lang();
    let wu = &app.windows_update;
    let is_paused = wu.paused_until.is_some();
    let is_perm_off = wu.permanently_disabled;
    let (ah_start, ah_end) = app.active_hours;

    let pause_btn = |id: &'static str, days: i64, label: &'static str, cx: &mut Context<SettingsApp>| {
        subtle_action_button(
            id,
            label,
            None,
            cx,
            cx.listener(move |_this, _, _, cx| {
                cx.spawn(async move |this, cx| {
                    let (res, fresh) = cx
                        .background_executor()
                        .spawn(async move {
                            let r = privacy_update::pause_windows_update_days(days);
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
                                    format!("Windows 更新已暂停至 {}", until),
                                    format!("Windows Update 已暫停至 {}", until),
                                    format!("Windows Update paused until {}", until),
                                ),
                                cx,
                            ),
                            Err(e) => this.toast_err(
                                tr_owned(
                                    l,
                                    format!("暂停更新失败：{}", e),
                                    format!("暫停更新失敗：{}", e),
                                    format!("Failed to pause updates: {}", e),
                                ),
                                cx,
                            ),
                        }
                    });
                })
                .detach();
            }),
        )
    };

    let hist_section = if !app.update_hist_loaded {
        loading_box(
            tr(lang, "正在读取更新历史记录", "正在讀取更新記錄", "Loading Update History"),
            tr(lang, "正在从系统更新服务获取近期已安装的补丁信息...", "正在自系統更新服務取得近期已安裝的修補程式...", "Fetching installed Windows update history..."),
            cx,
        )
    } else if app.update_history.is_empty() {
        card(cx).child(setting_row(
            tr(lang, "暂无近期更新记录", "尚無近期更新記錄", "No recent update history"),
            tr(lang, "点击右上角「检查更新」可主动刷新更新状态", "點擊右上角「檢查更新」可主動重新整理更新狀態", "Click \"Check for Updates\" in the top right to scan"),
            status_pill(tr(lang, "暂无记录", "尚無記錄", "Empty"), false, cx),
            true,
            cx,
        ))
    } else {
        let mut hist_card = card(cx);
        let len = app.update_history.len();
        for (i, item) in app.update_history.iter().enumerate() {
            hist_card = hist_card.child(setting_row(
                item.title.clone(),
                tr_owned(
                    lang,
                    format!("安装日期：{}", item.date),
                    format!("安裝日期：{}", item.date),
                    format!("Installed: {}", item.date),
                ),
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(item.date.clone()),
                i + 1 == len,
                cx,
            ));
        }
        hist_card
    };

    let ux = &app.update_extras;
    let kb_banner = app.kb_uninstalling.as_ref().map(|kb| {
        progress_banner(
            tr_owned(
                lang,
                format!("正在卸载 Windows 补丁 {}", kb),
                format!("正在解除安裝 Windows 修補程式 {}", kb),
                format!("Uninstalling Windows Update {}", kb),
            ),
            tr(
                lang,
                "已调用 wusa.exe 执行补丁移除，请按系统提示完成并等待刷新列表...",
                "已呼叫 wusa.exe 執行修補程式移除，請依提示完成並等待清單重新整理...",
                "Running wusa.exe uninstaller; follow any prompt and wait for refresh...",
            ),
            55.0,
            cx,
        )
    });

    let kb_section = if !app.kb_list_loaded {
        loading_box(
            tr(lang, "正在枚举已安装的 KB 系统补丁", "正在列舉已安裝的 KB 系統修補程式", "Loading Installed KB Updates"),
            tr(lang, "查询可卸载的累积更新与安全补丁列表...", "查詢可解除安裝的累積更新與安全性修補清單...", "Querying uninstallable Windows hotfixes..."),
            cx,
        )
    } else if ux.installed_kbs.is_empty() {
        card(cx).child(setting_row(
            tr(lang, "未发现可单独卸载的 KB 补丁", "找不到可單獨解除安裝的 KB 修補程式", "No uninstallable KB updates found"),
            "",
            div(),
            true,
            cx,
        ))
    } else {
        let mut kc = card(cx);
        let klen = ux.installed_kbs.len();
        for (i, kb) in ux.installed_kbs.iter().enumerate() {
            let kb_id = kb.kb_id.clone();
            kc = kc.child(setting_row(
                if kb.description.is_empty() {
                    kb.kb_id.clone()
                } else {
                    format!("{} · {}", kb.kb_id, kb.description)
                },
                if kb.installed_on.is_empty() {
                    tr(lang, "Windows 已安装的系统补丁", "Windows 已安裝的系統修補程式", "Installed Windows hotfix").to_string()
                } else {
                    tr_owned(
                        lang,
                        format!("安装日期：{}", kb.installed_on),
                        format!("安裝日期：{}", kb.installed_on),
                        format!("Installed on: {}", kb.installed_on),
                    )
                },
                danger_action_button(
                    SharedString::from(format!("wu-kb-rm-{}", i)),
                    tr(lang, "卸载补丁", "解除安裝", "Uninstall"),
                    Some(IconName::Trash),
                    cx,
                    cx.listener(move |this, _, _, cx| {
                        if this.kb_uninstalling.is_some() {
                            return;
                        }
                        let id = kb_id.clone();
                        this.kb_uninstalling = Some(id.clone());
                        cx.notify();
                        cx.spawn(async move |this, cx| {
                            let (res, fresh_kbs) = cx
                                .background_executor()
                                .spawn(async move {
                                    let r = security_update_full::uninstall_kb_update(&id);
                                    (r, security_update_full::query_installed_kbs())
                                })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                this.kb_uninstalling = None;
                                this.update_extras.installed_kbs = fresh_kbs;
                                match res {
                                    Ok(msg) => this.toast_ok(msg, cx),
                                    Err(e) => this.toast_err(format!("{}", e), cx),
                                }
                            });
                        })
                        .detach();
                    }),
                ),
                i + 1 == klen,
                cx,
            ));
        }
        kc
    };

    let scan_banner = app.wu_scan_progress.as_ref().map(|(step, pct)| {
        progress_banner(
            tr(lang, "正在检查 Windows 更新", "正在檢查 Windows Update", "Checking for Windows Updates"),
            step.clone(),
            *pct,
            cx,
        )
    });

    let scan_result_card = app.wu_scan_result.as_ref().map(|res| {
        if let Some(err) = res.error.as_ref() {
            card(cx)
                .mb_3()
                .child(setting_row(
                    tr(lang, "检查更新未能完成", "檢查更新未能完成", "Could not complete update scan"),
                    err.clone(),
                    status_pill(tr(lang, "异常", "異常", "Error"), false, cx),
                    true,
                    cx,
                ))
        } else if res.updates.is_empty() {
            card(cx)
                .mb_3()
                .child(setting_row(
                    tr(lang, "你使用的是最新版本", "您使用的是最新版本", "You're up to date"),
                    tr_owned(
                        lang,
                        format!("上次检查时间：{} · 未发现待安装的系统更新", res.checked_at),
                        format!("上次檢查時間：{} · 未發現待安裝的系統更新", res.checked_at),
                        format!("Last checked: {} · No pending Windows updates found", res.checked_at),
                    ),
                    status_pill(tr(lang, "已是最新", "已是最新", "Up to date"), true, cx),
                    true,
                    cx,
                ))
        } else {
            let mut rc = card(cx).mb_3().child(setting_row(
                tr_owned(
                    lang,
                    format!("发现 {} 个可用更新", res.updates.len()),
                    format!("發現 {} 個可用更新", res.updates.len()),
                    format!("{} update(s) available", res.updates.len()),
                ),
                tr_owned(
                    lang,
                    format!("检查时间：{} · 点击右侧立即启动 Windows 后台下载与安装", res.checked_at),
                    format!("檢查時間：{} · 點擊右側立即啟動 Windows 背景下載與安裝", res.checked_at),
                    format!("Checked at {} · Click to start downloading and installing updates", res.checked_at),
                ),
                primary_action_button(
                    "wu-download-pending",
                    tr(lang, "下载并安装", "下載並安裝", "Download & Install"),
                    Some(IconName::Download),
                    cx,
                    cx.listener(|this, _, _, cx| {
                        match native_pages::trigger_native_update_scan() {
                            Ok(m) => this.toast_ok(m, cx),
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        }
                    }),
                ),
                false,
                cx,
            ));
            let plen = res.updates.len();
            for (i, pu) in res.updates.iter().enumerate() {
                let desc = if pu.size_mb > 0.0 {
                    format!("{:.1} MB", pu.size_mb)
                } else {
                    tr(lang, "系统更新包", "系統更新套件", "Windows Update package").to_string()
                };
                rc = rc.child(setting_row(
                    pu.title.clone(),
                    desc,
                    status_pill(
                        tr(lang, "可下载", "可下載", "Available"),
                        false,
                        cx,
                    ),
                    i + 1 == plen,
                    cx,
                ));
            }
            rc
        }
    });

    v_flex()
        .w_full()
        .child(page_header(
            NavPage::WindowsUpdate.title_loc(lang),
            NavPage::WindowsUpdate.subtitle_loc(lang),
            Some(
                primary_action_button(
                    "wu-check",
                    if app.wu_scan_progress.is_some() {
                        tr(lang, "正在检查...", "正在檢查...", "Checking...")
                    } else {
                        tr(lang, "检查更新", "檢查更新", "Check for Updates")
                    },
                    Some(IconName::RefreshCw),
                    cx,
                    cx.listener(|this, _, _, cx| {
                        this.start_windows_update_scan(cx);
                    }),
                )
                .into_any_element(),
            ),
            cx,
        ))
        .when_some(scan_banner, |el, b| el.child(b))
        .when_some(scan_result_card, |el, c| el.child(c))
        .when_some(kb_banner, |el, b| el.child(b))
        .child(section_title(tr(lang, "更新状态与控制", "更新狀態與控制", "Update Status & Control"), cx))
        .child(
            card(cx)
                .child(setting_row(
                    tr(lang, "更新服务状态", "更新服務狀態", "Update Service Status"),
                    if is_perm_off {
                        tr(lang, "已通过组策略与系统服务永久禁用 Windows 自动更新", "已透過群組原則與系統服務永久停用 Windows 自動更新", "Automatic updates permanently disabled via Group Policy & services").into()
                    } else {
                        wu.paused_until
                            .as_ref()
                            .map(|t| {
                                tr_owned(
                                    lang,
                                    format!("已暂停自动更新至：{}", t),
                                    format!("已暫停自動更新至：{}", t),
                                    format!("Updates paused until: {}", t),
                                )
                            })
                            .unwrap_or_else(|| {
                                tr(lang, "当前处于自动接收系统更新状态", "目前處於自動接收系統更新狀態", "Automatically receiving Windows updates").into()
                            })
                    },
                    status_pill(
                        if is_perm_off {
                            tr(lang, "已永久禁用", "已永久停用", "Disabled")
                        } else if is_paused {
                            tr(lang, "已暂停", "已暫停", "Paused")
                        } else {
                            tr(lang, "正常接收", "正常接收", "Active")
                        },
                        !is_paused && !is_perm_off,
                        cx,
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "永久禁用 / 恢复 Windows 更新", "永久停用 / 還原 Windows Update", "Permanently Disable / Restore Windows Update"),
                    if is_perm_off {
                        tr(lang, "Windows 自动更新已彻底关闭，点击右侧可随时恢复自动更新与更新服务", "Windows 自動更新已徹底關閉，點擊右側可隨時還原自動更新與更新服務", "Windows Update is disabled; click to restore automatic updates anytime")
                    } else {
                        tr(lang, "通过官方组策略并停止 wuauserv / UsoSvc 服务彻底禁用自动更新，随时可一键恢复", "透過官方群組原則並停止 wuauserv / UsoSvc 服務徹底停用自動更新，隨時可一鍵還原", "Disable via Group Policy and stop wuauserv / UsoSvc; reversible anytime")
                    },
                    if is_perm_off {
                        primary_action_button(
                            "wu-perm-restore",
                            tr(lang, "一键恢复更新", "一鍵還原更新", "Restore Updates"),
                            Some(IconName::RotateCcw),
                            cx,
                            cx.listener(|_this, _, _, cx| {
                                cx.spawn(async move |this, cx| {
                                    let (res, fresh) = cx
                                        .background_executor()
                                        .spawn(async {
                                            let r = privacy_update::set_windows_update_permanent_disabled(false);
                                            (r, privacy_update::query_windows_update())
                                        })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        this.windows_update = fresh;
                                        match res {
                                            Ok(m) => this.toast_ok(m, cx),
                                            Err(e) => this.toast_err(format!("{}", e), cx),
                                        }
                                    });
                                })
                                .detach();
                            }),
                        )
                        .into_any_element()
                    } else {
                        danger_action_button(
                            "wu-perm-disable",
                            tr(lang, "永久禁用 Windows 更新", "永久停用 Windows Update", "Disable Permanently"),
                            Some(IconName::Shield),
                            cx,
                            cx.listener(|this, _, _, cx| {
                                this.confirm_action = Some(ConfirmAction::PermanentDisableWindowsUpdate);
                                cx.notify();
                            }),
                        )
                        .into_any_element()
                    },
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "暂停更新至指定日期", "暫停更新至指定日期", "Pause updates until a date"),
                    tr(lang, "使用日历日期选择器精准指定暂停截止日期（最长 35 天），或使用快捷天数按钮", "使用日曆日期選擇器精準指定暫停截止日期（最長 35 天），或使用快捷天數按鈕", "Pick an exact end date (up to 35 days) or use quick duration buttons"),
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(datetime_trigger(
                            "wu-pause-date",
                            IconName::Calendar,
                            wu.paused_until
                                .as_deref()
                                .map(|s| s.get(..10).unwrap_or(s).to_string())
                                .unwrap_or_else(|| tr(lang, "选择截止日期...", "選擇截止日期...", "Pick end date...").into()),
                            176.0,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                this.open_pause_update_date_picker(cx);
                            }),
                        ))
                        .child(pause_btn("wu-p7", 7, tr(lang, "7 天", "7 天", "7d"), cx))
                        .child(pause_btn("wu-p14", 14, tr(lang, "14 天", "14 天", "14d"), cx))
                        .child(subtle_action_button(
                            "wu-resume",
                            tr(lang, "恢复更新", "恢復更新", "Resume"),
                            None,
                            cx,
                            cx.listener(|_this, _, _, cx| {
                                cx.spawn(async move |this, cx| {
                                    let (res, fresh) = cx
                                        .background_executor()
                                        .spawn(async {
                                            let r = privacy_update::resume_windows_update();
                                            (r, privacy_update::query_windows_update())
                                        })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        let l = this.lang();
                                        this.windows_update = fresh;
                                        match res {
                                            Ok(()) => this.toast_ok(
                                                tr(l, "已取消暂停，恢复接收 Windows 更新", "已取消暫停，恢復接收 Windows Update", "Updates resumed"),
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
                .child(switch_row(
                    "wu-do-p2p",
                    tr(lang, "传递优化（允许从其他设备下载）", "傳遞最佳化（允許從其他電腦下載）", "Delivery Optimization (P2P downloads)"),
                    tr(lang, "关闭后可避免系统更新在后台占用局域网或宽带上行带宽", "關閉後可避免系統更新在背景佔用區域網路或寬頻上傳頻寬", "Turn off to prevent background upload bandwidth usage"),
                    wu.delivery_p2p_enabled,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.windows_update.delivery_p2p_enabled = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = privacy_update::set_delivery_optimization_p2p(v);
                            })
                            .detach();
                        let l = this.lang();
                        this.toast_ok(
                            if v {
                                tr(l, "已开启传递优化", "已開啟傳遞最佳化", "Delivery Optimization enabled")
                            } else {
                                tr(l, "已关闭传递优化", "已關閉傳遞最佳化", "Delivery Optimization disabled")
                            },
                            cx,
                        );
                    }),
                )),
        )
        .child(section_title(
            tr_owned(
                lang,
                format!("使用时段（{:02}:00 – {:02}:00 不自动重启）", ah_start, ah_end),
                format!("使用時段（{:02}:00 – {:02}:00 不自動重新啟動）", ah_start, ah_end),
                format!("Active Hours ({:02}:00 – {:02}:00, no auto-restart)", ah_start, ah_end),
            ),
            cx,
        ))
        .child(
            card(cx)
                .child(setting_row(
                    tr(lang, "使用时段开始时间", "使用時段開始時間", "Active hours start time"),
                    tr(lang, "点击打开可视化时间选择器设定日常工作开始时间（00:00 – 23:00）", "點擊開啟視覺化時間選擇器設定日常工作開始時間（00:00 – 23:00）", "Open visual clock picker to choose start hour (00:00 – 23:00)"),
                    datetime_trigger(
                        "wu-ah-start-tp",
                        IconName::Clock,
                        format!("{:02}:00", ah_start),
                        180.0,
                        cx,
                        cx.listener(|this, _, _, cx| {
                            this.open_active_hours_time_picker(false, cx);
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "使用时段结束时间", "使用時段結束時間", "Active hours end time"),
                    tr(lang, "点击打开可视化时间选择器设定日常工作结束时间（00:00 – 23:00）", "點擊開啟視覺化時間選擇器設定日常工作結束時間（00:00 – 23:00）", "Open visual clock picker to choose end hour (00:00 – 23:00)"),
                    datetime_trigger(
                        "wu-ah-end-tp",
                        IconName::Clock,
                        format!("{:02}:00", ah_end),
                        180.0,
                        cx,
                        cx.listener(|this, _, _, cx| {
                            this.open_active_hours_time_picker(true, cx);
                        }),
                    ),
                    true,
                    cx,
                )),
        )
        .child(section_title(
            tr(lang, "高级更新选项、带宽限速与预览体验计划", "進階更新選項、頻寬限速與測試人員計畫", "Advanced Update Options, Bandwidth & Insider"),
            cx,
        ))
        .child({
            let fmt_mbps = |v: u32| -> String {
                if v == 0 {
                    tr(lang, "无限制", "無限制", "Unlimited").to_string()
                } else {
                    format!("{} MB/s", v)
                }
            };
            card(cx)
                .child(switch_row(
                    "wu-metered",
                    tr(lang, "允许通过按流量计费的连接下载更新", "允許透過計量付費連線下載更新", "Download updates over metered connections"),
                    tr(lang, "关闭可避免在移动热点或流量卡下自动下载大型系统更新包", "關閉可避免在行動熱點或流量卡下自動下載大型系統更新套件", "Turn off to prevent large downloads on cellular or hotspot networks"),
                    ux.metered_download,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let en = *checked;
                        this.update_extras.metered_download = en;
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move {
                                    security_update_full::set_metered_update_download(en)
                                })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                match res {
                                    Ok(()) => this.toast_ok(
                                        tr(l, "已更新按流量计费更新策略", "已更新計量付費更新原則", "Metered download policy updated"),
                                        cx,
                                    ),
                                    Err(e) => {
                                        this.update_extras.metered_download = !en;
                                        this.toast_err(format!("{}", e), cx);
                                    }
                                }
                            });
                        })
                        .detach();
                    }),
                ))
                .child(switch_row(
                    "wu-other-ms",
                    tr(lang, "接收其他 Microsoft 产品的更新", "接收其他 Microsoft 產品的更新", "Receive updates for other Microsoft products"),
                    tr(lang, "通过 Windows 更新同步获取 Office、.NET 与 SQL Server 等微软组件更新", "透過 Windows Update 同步取得 Office、.NET 等微軟元件更新", "Also get updates for Office, .NET, and other Microsoft products"),
                    ux.other_ms_products,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let en = *checked;
                        this.update_extras.other_ms_products = en;
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move {
                                    security_update_full::set_other_ms_products_update(en)
                                })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                match res {
                                    Ok(()) => this.toast_ok(
                                        tr(l, "已更新微软其他产品更新通道", "已更新微軟其他產品更新通道", "Other Microsoft products update setting saved"),
                                        cx,
                                    ),
                                    Err(e) => {
                                        this.update_extras.other_ms_products = !en;
                                        this.toast_err(format!("{}", e), cx);
                                    }
                                }
                            });
                        })
                        .detach();
                    }),
                ))
                .child(setting_row(
                    tr(lang, "后台更新下载带宽上限", "背景更新下載頻寬上限", "Background download bandwidth limit"),
                    tr(lang, "限制系统在后台静默下载补丁时的最大网速，避免影响游戏或会议", "限制系統在背景靜默下載修補程式時的最大網速，避免影響遊戲或會議", "Cap background update download speed to preserve network responsiveness"),
                    dropdown_trigger(
                        "wu-do-bg-dd",
                        fmt_mbps(ux.do_bg_limit_mbps),
                        DROPDOWN_W,
                        cx,
                        cx.listener(|this, _, window, cx| {
                            this.open_delivery_opt_limit_picker(false, window, cx);
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "前台手动更新下载带宽上限", "前景手動更新下載頻寬上限", "Foreground download bandwidth limit"),
                    tr(lang, "限制主动点击检查并下载更新时的最大下行速率", "限制主動點擊檢查並下載更新時的最大下行速率", "Cap foreground update download speed when manually updating"),
                    dropdown_trigger(
                        "wu-do-fg-dd",
                        fmt_mbps(ux.do_fg_limit_mbps),
                        DROPDOWN_W,
                        cx,
                        cx.listener(|this, _, window, cx| {
                            this.open_delivery_opt_limit_picker(true, window, cx);
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "Windows 预览体验计划通道", "Windows 測試人員計畫頻道", "Windows Insider Program channel"),
                    if ux.insider_branch.is_empty() {
                        tr(lang, "当前处于正式发布通道（未加入 Canary / Dev / Beta 预览频道）", "目前處於正式發行頻道（未加入 Canary / Dev / Beta 測試頻道）", "Running public release channel (not enrolled in Insider builds)").to_string()
                    } else {
                        tr_owned(
                            lang,
                            format!("当前预览分支：{}", ux.insider_branch),
                            format!("目前測試分支：{}", ux.insider_branch),
                            format!("Active Insider branch: {}", ux.insider_branch),
                        )
                    },
                    status_pill(
                        if ux.insider_branch.is_empty() {
                            tr(lang, "正式版通道", "正式版頻道", "Release").to_string()
                        } else {
                            ux.insider_branch.clone()
                        },
                        !ux.insider_branch.is_empty(),
                        cx,
                    ),
                    true,
                    cx,
                ))
        })
        .child(section_title(
            tr_owned(
                lang,
                format!("已安装的 KB 系统补丁（{} 项，支持卸载）", ux.installed_kbs.len()),
                format!("已安裝的 KB 系統修補程式（{} 項，支援解除安裝）", ux.installed_kbs.len()),
                format!("Installed KB Updates ({} — Uninstallable)", ux.installed_kbs.len()),
            ),
            cx,
        ))
        .child(kb_section)
        .child(section_title(
            tr_owned(
                lang,
                format!("近期更新历史记录（{} 条）", app.update_history.len()),
                format!("近期更新記錄（{} 筆）", app.update_history.len()),
                format!("Recent Update History ({})", app.update_history.len()),
            ),
            cx,
        ))
        .child(hist_section)
        .into_any_element()
}
