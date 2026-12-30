use crate::app::SettingsApp;
use crate::ui::{
    card, page_header, section_title, segmented_options, setting_row, status_pill, switch_row,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, Sizable as _, h_flex, v_flex};
use gpui_kit::*;
use rws_win_api::{native_pages, privacy_update};

pub fn render(
    app: &mut SettingsApp,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let wu = &app.windows_update;
    let is_paused = wu.paused_until.is_some();
    let (ah_start, ah_end) = app.active_hours;

    let ah_start_str = match ah_start {
        7 => "7",
        8 => "8",
        9 => "9",
        10 => "10",
        _ => "8",
    };
    let ah_end_str = match ah_end {
        19 => "19",
        21 => "21",
        22 => "22",
        23 => "23",
        _ => "23",
    };

    let es = cx.entity().clone();
    let ee = cx.entity().clone();

    let pause_btn = |id: &'static str, days: i64, label: &'static str, cx: &mut Context<SettingsApp>| {
        Button::new(id)
            .secondary()
            .xsmall()
            .label(label)
            .on_click(cx.listener(move |this, _, _, cx| {
                match privacy_update::pause_windows_update_days(days) {
                    Ok(until) => {
                        this.windows_update = privacy_update::query_windows_update();
                        this.toast_ok(format!("Windows 更新已暂停至 {}", until), cx);
                    }
                    Err(e) => this.toast_err(format!("暂停更新失败: {}", e), cx),
                }
            }))
    };

    let mut hist_card = card(cx);
    if app.update_history.is_empty() {
        hist_card = hist_card.child(setting_row(
            if app.update_hist_loaded {
                "暂无近期已安装更新记录"
            } else {
                "正在从 Windows Update COM 引擎读取更新历史..."
            },
            "点击顶部「检查更新」可主动触发扫描并刷新列表",
            status_pill("WUA", true, cx),
            true,
            cx,
        ));
    } else {
        let len = app.update_history.len();
        for (i, item) in app.update_history.iter().enumerate() {
            hist_card = hist_card.child(setting_row(
                item.title.clone(),
                format!("安装日期：{}", item.date),
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(item.date.clone()),
                i + 1 == len,
                cx,
            ));
        }
    }

    v_flex()
        .w_full()
        .child(page_header(
            "Windows 更新",
            "原生触发更新扫描、暂停更新、配置防打扰使用时段、禁用 P2P 并查看补丁历史记录",
            Some(
                Button::new("wu-check")
                    .primary()
                    .small()
                    .icon(IconName::RefreshCw)
                    .label("立即检查更新")
                    .on_click(cx.listener(|this, _, _, cx| {
                        match native_pages::trigger_native_update_scan() {
                            Ok(msg) => {
                                this.toast_ok(msg, cx);
                                cx.spawn(async move |this, cx| {
                                    let hist = cx
                                        .background_executor()
                                        .spawn(async { native_pages::query_update_history() })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        this.update_history = hist;
                                        cx.notify();
                                    });
                                })
                                .detach();
                            }
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        }
                    }))
                    .into_any_element(),
            ),
            cx,
        ))
        .child(section_title("更新状态与暂停控制", cx))
        .child(
            card(cx)
                .child(setting_row(
                    "当前更新状态",
                    wu.paused_until
                        .as_ref()
                        .map(|t| format!("已暂停自动更新至：{}", t))
                        .unwrap_or_else(|| "当前处于自动接收 Windows 更新状态".into()),
                    status_pill(if is_paused { "已暂停" } else { "正常接收" }, !is_paused, cx),
                    false,
                    cx,
                ))
                .child(setting_row(
                    "暂停更新（直接写入 UX\\Settings 策略）",
                    "快速延长暂停时间，或随时点击「恢复更新」",
                    h_flex()
                        .gap_1p5()
                        .child(pause_btn("wu-p7", 7, "暂停 7 天", cx))
                        .child(pause_btn("wu-p14", 14, "暂停 14 天", cx))
                        .child(pause_btn("wu-p35", 35, "暂停 35 天", cx))
                        .child(
                            Button::new("wu-resume")
                                .ghost()
                                .xsmall()
                                .label("恢复更新")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    match privacy_update::resume_windows_update() {
                                        Ok(()) => {
                                            this.windows_update =
                                                privacy_update::query_windows_update();
                                            this.toast_ok("已恢复 Windows 更新", cx);
                                        }
                                        Err(e) => this.toast_err(format!("{}", e), cx),
                                    }
                                })),
                        ),
                    false,
                    cx,
                ))
                .child(switch_row(
                    "wu-do-p2p",
                    "传递优化：允许从其他电脑 P2P 上传/下载更新",
                    "建议关闭，防止 Windows Update 在后台偷跑局域网和宽带上行流量",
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
                        this.toast_ok(
                            if v {
                                "已开启传递优化 P2P"
                            } else {
                                "已禁用传递优化 P2P 上传"
                            },
                            cx,
                        );
                    }),
                )),
        )
        .child(section_title(
            format!("防打扰使用时段（当前 {:02}:00 – {:02}:00 不自动重启）", ah_start, ah_end),
            cx,
        ))
        .child(
            card(cx)
                .child(setting_row(
                    "开始时间 (ActiveHoursStart)",
                    "在此时间之后设备不会因更新自动重启",
                    segmented_options(
                        "wu-ah-start",
                        &[("7", "07:00"), ("8", "08:00"), ("9", "09:00"), ("10", "10:00")],
                        ah_start_str,
                        cx,
                        move |val, _, app_cx| {
                            let s: u32 = val.parse().unwrap_or(8);
                            es.update(app_cx, |this, cx| {
                                let e = this.active_hours.1;
                                match native_pages::set_active_hours(s, e) {
                                    Ok(()) => {
                                        this.active_hours = (s, e);
                                        this.toast_ok(
                                            format!("使用时段已更新为 {:02}:00 - {:02}:00", s, e),
                                            cx,
                                        );
                                    }
                                    Err(err) => this.toast_err(format!("写入失败（需管理员）: {}", err), cx),
                                }
                            });
                        },
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    "结束时间 (ActiveHoursEnd)",
                    "建议设至深夜 23:00，避免工作或游戏时被打断",
                    segmented_options(
                        "wu-ah-end",
                        &[("19", "19:00"), ("21", "21:00"), ("22", "22:00"), ("23", "23:00")],
                        ah_end_str,
                        cx,
                        move |val, _, app_cx| {
                            let e: u32 = val.parse().unwrap_or(23);
                            ee.update(app_cx, |this, cx| {
                                let s = this.active_hours.0;
                                match native_pages::set_active_hours(s, e) {
                                    Ok(()) => {
                                        this.active_hours = (s, e);
                                        this.toast_ok(
                                            format!("使用时段已更新为 {:02}:00 - {:02}:00", s, e),
                                            cx,
                                        );
                                    }
                                    Err(err) => this.toast_err(format!("写入失败（需管理员）: {}", err), cx),
                                }
                            });
                        },
                    ),
                    true,
                    cx,
                )),
        )
        .child(section_title(
            format!("近期更新历史记录（WUA COM · {} 条）", app.update_history.len()),
            cx,
        ))
        .child(hist_card)
        .into_any_element()
}
