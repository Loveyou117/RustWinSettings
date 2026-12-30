use crate::app::{DatePickerTarget, SettingsApp, TimePickerTarget};
use crate::ui::{ghost_icon_button, primary_action_button, subtle_action_button};
use chrono::{Datelike, Local, NaiveDate};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, Icon, Sizable as _, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::{ResolvedLang, tr, tr_owned};

#[derive(Debug, Clone)]
pub struct ActiveDatePicker {
    pub target: DatePickerTarget,
    pub title: String,
    pub view_year: i32,
    pub view_month: u32,
    pub selected: NaiveDate,
    pub min_date: Option<NaiveDate>,
    pub max_date: Option<NaiveDate>,
}

#[derive(Debug, Clone)]
pub struct ActiveTimePicker {
    pub target: TimePickerTarget,
    pub title: String,
    pub hour: u32,
    pub minute: u32,
    pub pick_minutes: bool,
}

fn days_in_month(year: i32, month: u32) -> u32 {
    let (ny, nm) = if month == 12 { (year + 1, 1) } else { (year, month + 1) };
    let first_next = NaiveDate::from_ymd_opt(ny, nm, 1).unwrap();
    let first_cur = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
    (first_next - first_cur).num_days() as u32
}

/// Visual Fluent Calendar Date Picker modal (used for Windows Update Pause-Until-Date & System Date).
pub fn render_date_picker_modal(
    app: &mut SettingsApp,
    picker: &ActiveDatePicker,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let lang = app.lang();
    let modal_r = px(app.config.modal_radius_px());
    let today = Local::now().date_naive();
    let year = picker.view_year;
    let month = picker.view_month;
    let first_day = NaiveDate::from_ymd_opt(year, month, 1).unwrap_or(today);
    // Monday = 0 .. Sunday = 6
    let leading_blanks = first_day.weekday().num_days_from_monday() as usize;
    let total_days = days_in_month(year, month) as usize;

    let mut cells: Vec<Option<NaiveDate>> = vec![None; leading_blanks];
    for d in 1..=total_days {
        cells.push(NaiveDate::from_ymd_opt(year, month, d as u32));
    }
    while cells.len() % 7 != 0 {
        cells.push(None);
    }

    let weekdays: [&'static str; 7] = match lang {
        ResolvedLang::EnUs => ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"],
        _ => ["一", "二", "三", "四", "五", "六", "日"],
    };
    let target = picker.target;
    let selected = picker.selected;
    let min_date = picker.min_date;
    let max_date = picker.max_date;

    div()
        .id("date-picker-backdrop")
        .absolute()
        .inset_0()
        .bg(gpui_kit::black().opacity(0.48))
        .occlude()
        .flex()
        .items_center()
        .justify_center()
        .p_6()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.active_date_picker = None;
                cx.notify();
            }),
        )
        .child(
            v_flex()
                .id("date-picker-card")
                .w(px(360.0))
                .rounded(modal_r)
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().popover)
                .shadow_2xl()
                .overflow_hidden()
                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation();
                })
                .child(
                    h_flex()
                        .px_4()
                        .py_3p5()
                        .border_b_1()
                        .border_color(cx.theme().border)
                        .items_center()
                        .justify_between()
                        .child(
                            h_flex()
                                .items_center()
                                .gap_2()
                                .child(Icon::new(IconName::Calendar).small().text_color(cx.theme().primary))
                                .child(
                                    div()
                                        .text_sm()
                                        .font_semibold()
                                        .text_color(cx.theme().foreground)
                                        .child(picker.title.clone()),
                                ),
                        )
                        .child(ghost_icon_button(
                            "dp-close",
                            IconName::X,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                this.active_date_picker = None;
                                cx.notify();
                            }),
                        )),
                )
                .child(
                    v_flex()
                        .p_4()
                        .gap_3()
                        .child(
                            h_flex()
                                .w_full()
                                .items_center()
                                .justify_between()
                                .child(ghost_icon_button(
                                    "dp-prev-month",
                                    IconName::ChevronLeft,
                                    cx,
                                    cx.listener(|this, _, _, cx| {
                                        if let Some(p) = &mut this.active_date_picker {
                                            if p.view_month == 1 {
                                                p.view_year -= 1;
                                                p.view_month = 12;
                                            } else {
                                                p.view_month -= 1;
                                            }
                                            cx.notify();
                                        }
                                    }),
                                ))
                                .child(
                                    div()
                                        .text_sm()
                                        .font_semibold()
                                        .text_color(cx.theme().foreground)
                                        .child(tr_owned(
                                            lang,
                                            format!("{} 年 {:02} 月", year, month),
                                            format!("{} 年 {:02} 月", year, month),
                                            format!("{:04}-{:02}", year, month),
                                        )),
                                )
                                .child(ghost_icon_button(
                                    "dp-next-month",
                                    IconName::ChevronRight,
                                    cx,
                                    cx.listener(|this, _, _, cx| {
                                        if let Some(p) = &mut this.active_date_picker {
                                            if p.view_month == 12 {
                                                p.view_year += 1;
                                                p.view_month = 1;
                                            } else {
                                                p.view_month += 1;
                                            }
                                            cx.notify();
                                        }
                                    }),
                                )),
                        )
                        .child(
                            h_flex().w_full().children(weekdays.iter().map(|w| {
                                div()
                                    .flex_1()
                                    .text_center()
                                    .text_xs()
                                    .font_medium()
                                    .text_color(cx.theme().muted_foreground)
                                    .py_1()
                                    .child(*w)
                            })),
                        )
                        .child(
                            v_flex().w_full().gap_1().children(
                                cells.chunks(7).enumerate().map(|(row_i, week)| {
                                    h_flex().w_full().gap_1().children(
                                        week.iter().enumerate().map(|(col_i, maybe_day)| {
                                            if let Some(d) = *maybe_day {
                                                let disabled = min_date.map(|m| d < m).unwrap_or(false)
                                                    || max_date.map(|m| d > m).unwrap_or(false);
                                                let is_sel = d == selected;
                                                let is_today = d == today;
                                                let mut cell = h_flex()
                                                    .id(SharedString::from(format!("dp-d-{}-{}", row_i, col_i)))
                                                    .flex_1()
                                                    .h(px(34.0))
                                                    .rounded(cx.theme().radius)
                                                    .items_center()
                                                    .justify_center()
                                                    .text_xs()
                                                    .when(is_sel, |el| {
                                                        el.bg(cx.theme().primary)
                                                            .text_color(gpui_kit::white())
                                                            .font_semibold()
                                                    })
                                                    .when(!is_sel && is_today, |el| {
                                                        el.border_1()
                                                            .border_color(cx.theme().primary)
                                                            .text_color(cx.theme().primary)
                                                            .font_semibold()
                                                    })
                                                    .when(!is_sel && !is_today && !disabled, |el| {
                                                        el.text_color(cx.theme().foreground)
                                                            .hover(|h| h.bg(cx.theme().sidebar_accent))
                                                    })
                                                    .when(disabled, |el| {
                                                        el.text_color(cx.theme().muted_foreground.opacity(0.35))
                                                    });

                                                if !disabled {
                                                    cell = cell.cursor_pointer().capture_any_mouse_down(
                                                        cx.listener(move |this, ev: &MouseDownEvent, w, cx| {
                                                            if ev.button == MouseButton::Left {
                                                                w.prevent_default();
                                                                cx.stop_propagation();
                                                                this.active_date_picker = None;
                                                                this.apply_date_picker_selection(target, d, cx);
                                                            }
                                                        }),
                                                    );
                                                }
                                                cell.child(format!("{}", d.day())).into_any_element()
                                            } else {
                                                div().flex_1().h(px(34.0)).into_any_element()
                                            }
                                        }),
                                    )
                                }),
                            ),
                        ),
                )
                .child(
                    h_flex()
                        .px_4()
                        .py_3()
                        .border_t_1()
                        .border_color(cx.theme().border)
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(tr_owned(
                                    lang,
                                    format!(
                                        "已选：{:04}-{:02}-{:02}",
                                        selected.year(),
                                        selected.month(),
                                        selected.day()
                                    ),
                                    format!(
                                        "已選：{:04}-{:02}-{:02}",
                                        selected.year(),
                                        selected.month(),
                                        selected.day()
                                    ),
                                    format!(
                                        "Selected: {:04}-{:02}-{:02}",
                                        selected.year(),
                                        selected.month(),
                                        selected.day()
                                    ),
                                )),
                        )
                        .child(subtle_action_button(
                            "dp-cancel",
                            tr(lang, "取消", "取消", "Cancel"),
                            None,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                this.active_date_picker = None;
                                cx.notify();
                            }),
                        )),
                ),
        )
        .into_any_element()
}

/// Visual Time Picker modal (AM / PM segmented 24h clock grid + optional minute stepper).
pub fn render_time_picker_modal(
    app: &mut SettingsApp,
    picker: &ActiveTimePicker,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let lang = app.lang();
    let modal_r = px(app.config.modal_radius_px());
    let sel_h = picker.hour;
    let sel_m = picker.minute;
    let target = picker.target;
    let pick_mins = picker.pick_minutes;

    let hour_grid = |range: std::ops::Range<u32>, section_lbl: &'static str, cx: &mut Context<SettingsApp>| {
        let hours: Vec<u32> = range.collect();
        v_flex()
            .w_full()
            .gap_1p5()
            .child(
                div()
                    .text_xs()
                    .font_medium()
                    .text_color(cx.theme().muted_foreground)
                    .child(section_lbl),
            )
            .child(
                v_flex().w_full().gap_1p5().children(
                    hours.chunks(4).enumerate().map(|(ri, row)| {
                        h_flex().w_full().gap_1p5().children(row.iter().map(|&h| {
                            let active = h == sel_h;
                            h_flex()
                                .id(SharedString::from(format!("tp-h-{}-{}", ri, h)))
                                .flex_1()
                                .h(px(34.0))
                                .rounded(cx.theme().radius)
                                .border_1()
                                .border_color(if active {
                                    cx.theme().primary
                                } else {
                                    cx.theme().border
                                })
                                .bg(if active {
                                    cx.theme().primary
                                } else {
                                    cx.theme().group_box
                                })
                                .items_center()
                                .justify_center()
                                .text_xs()
                                .font_semibold()
                                .text_color(if active {
                                    gpui_kit::white()
                                } else {
                                    cx.theme().foreground
                                })
                                .cursor_pointer()
                                .hover(|st| {
                                    if active {
                                        st
                                    } else {
                                        st.border_color(cx.theme().primary.opacity(0.6))
                                            .bg(cx.theme().sidebar_accent)
                                    }
                                })
                                .capture_any_mouse_down(
                                    cx.listener(move |this, ev: &MouseDownEvent, w, cx| {
                                        if ev.button == MouseButton::Left {
                                            w.prevent_default();
                                            cx.stop_propagation();
                                            if pick_mins {
                                                if let Some(tp) = &mut this.active_time_picker {
                                                    tp.hour = h;
                                                }
                                                cx.notify();
                                            } else {
                                                this.active_time_picker = None;
                                                this.apply_time_picker_selection(target, h, 0, cx);
                                            }
                                        }
                                    }),
                                )
                                .child(format!("{:02}:00", h))
                        }))
                    }),
                ),
            )
    };

    div()
        .id("time-picker-backdrop")
        .absolute()
        .inset_0()
        .bg(gpui_kit::black().opacity(0.48))
        .occlude()
        .flex()
        .items_center()
        .justify_center()
        .p_6()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.active_time_picker = None;
                cx.notify();
            }),
        )
        .child(
            v_flex()
                .id("time-picker-card")
                .w(px(400.0))
                .rounded(modal_r)
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().popover)
                .shadow_2xl()
                .overflow_hidden()
                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation();
                })
                .child(
                    h_flex()
                        .px_4()
                        .py_3p5()
                        .border_b_1()
                        .border_color(cx.theme().border)
                        .items_center()
                        .justify_between()
                        .child(
                            h_flex()
                                .items_center()
                                .gap_2()
                                .child(Icon::new(IconName::Clock).small().text_color(cx.theme().primary))
                                .child(
                                    div()
                                        .text_sm()
                                        .font_semibold()
                                        .text_color(cx.theme().foreground)
                                        .child(picker.title.clone()),
                                ),
                        )
                        .child(ghost_icon_button(
                            "tp-close",
                            IconName::X,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                this.active_time_picker = None;
                                cx.notify();
                            }),
                        )),
                )
                .child(
                    v_flex()
                        .p_4()
                        .gap_3p5()
                        .child(
                            h_flex()
                                .w_full()
                                .py_2()
                                .rounded(cx.theme().radius)
                                .bg(cx.theme().primary.opacity(0.10))
                                .border_1()
                                .border_color(cx.theme().primary.opacity(0.28))
                                .items_center()
                                .justify_center()
                                .child(
                                    div()
                                        .text_xl()
                                        .font_semibold()
                                        .text_color(cx.theme().primary)
                                        .child(format!("{:02} : {:02}", sel_h, sel_m)),
                                ),
                        )
                        .child(hour_grid(
                            0..12,
                            tr(lang, "上午 (00:00 – 11:00)", "上午 (00:00 – 11:00)", "AM (00:00 – 11:00)"),
                            cx,
                        ))
                        .child(hour_grid(
                            12..24,
                            tr(lang, "下午 (12:00 – 23:00)", "下午 (12:00 – 23:00)", "PM (12:00 – 23:00)"),
                            cx,
                        ))
                        .when(pick_mins, |col| {
                            col.child(
                                h_flex()
                                    .w_full()
                                    .pt_1()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_medium()
                                            .text_color(cx.theme().muted_foreground)
                                            .child(tr(lang, "分钟调节", "分鐘調整", "Minutes")),
                                    )
                                    .child(
                                        h_flex()
                                            .gap_1p5()
                                            .items_center()
                                            .child(subtle_action_button(
                                                "tp-m-minus",
                                                tr(lang, "-5 分", "-5 分", "-5m"),
                                                None,
                                                cx,
                                                cx.listener(|this, _, _, cx| {
                                                    if let Some(tp) = &mut this.active_time_picker {
                                                        tp.minute = (tp.minute + 55) % 60;
                                                        cx.notify();
                                                    }
                                                }),
                                            ))
                                            .child(subtle_action_button(
                                                "tp-m-m1",
                                                "-1",
                                                None,
                                                cx,
                                                cx.listener(|this, _, _, cx| {
                                                    if let Some(tp) = &mut this.active_time_picker {
                                                        tp.minute = (tp.minute + 59) % 60;
                                                        cx.notify();
                                                    }
                                                }),
                                            ))
                                            .child(subtle_action_button(
                                                "tp-m-p1",
                                                "+1",
                                                None,
                                                cx,
                                                cx.listener(|this, _, _, cx| {
                                                    if let Some(tp) = &mut this.active_time_picker {
                                                        tp.minute = (tp.minute + 1) % 60;
                                                        cx.notify();
                                                    }
                                                }),
                                            ))
                                            .child(subtle_action_button(
                                                "tp-m-plus",
                                                tr(lang, "+5 分", "+5 分", "+5m"),
                                                None,
                                                cx,
                                                cx.listener(|this, _, _, cx| {
                                                    if let Some(tp) = &mut this.active_time_picker {
                                                        tp.minute = (tp.minute + 5) % 60;
                                                        cx.notify();
                                                    }
                                                }),
                                            )),
                                    ),
                            )
                        }),
                )
                .child(
                    h_flex()
                        .px_4()
                        .py_3()
                        .border_t_1()
                        .border_color(cx.theme().border)
                        .justify_end()
                        .gap_2()
                        .child(subtle_action_button(
                            "tp-cancel",
                            tr(lang, "取消", "取消", "Cancel"),
                            None,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                this.active_time_picker = None;
                                cx.notify();
                            }),
                        ))
                        .when(pick_mins, |row| {
                            row.child(primary_action_button(
                                "tp-apply",
                                tr(lang, "应用时间", "套用時間", "Apply Time"),
                                Some(IconName::Check),
                                cx,
                                cx.listener(move |this, _, _, cx| {
                                    this.active_time_picker = None;
                                    this.apply_time_picker_selection(target, sel_h, sel_m, cx);
                                }),
                            ))
                        }),
                ),
        )
        .into_any_element()
}
