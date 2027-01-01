use crate::theme_engine::density_row_py;
use gpui_kit::assets::IconName;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, Icon, Sizable as _, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::Density;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

/// Standardized uniform dimensions across all pages & modals.
pub const INPUT_W: f32 = 276.0;
pub const INPUT_H: f32 = 36.0;
pub const SLIDER_W: f32 = 240.0;
pub const DROPDOWN_W: f32 = 256.0;
pub const DROPDOWN_W_WIDE: f32 = 330.0;

#[derive(Default)]
struct SlideTrackState {
    track_left: f32,
    item_bounds: Vec<(f32, f32)>,
    curr_idx: usize,
    from_rect: Option<(f32, f32)>,
    anim_epoch: u64,
    initialized: bool,
}

pub fn page_header(
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    right: Option<AnyElement>,
    cx: &App,
) -> Div {
    let mut header = h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .gap_4()
        .pb_4()
        .mb_4()
        .border_b_1()
        .border_color(cx.theme().border)
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_1()
                .child(
                    div()
                        .text_2xl()
                        .font_semibold()
                        .text_color(cx.theme().foreground)
                        .child(title.into()),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(subtitle.into()),
                ),
        );
    if let Some(el) = right {
        header = header.child(h_flex().flex_shrink_0().items_center().child(el));
    }
    header
}

pub fn section_title(label: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .text_xs()
        .font_semibold()
        .text_color(cx.theme().muted_foreground)
        .mt_5()
        .mb_2()
        .px_1()
        .child(label.into())
}

/// Inline section heading without top margin (for use inside horizontal headers with search inputs).
pub fn section_title_inline(label: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .text_xs()
        .font_semibold()
        .text_color(cx.theme().muted_foreground)
        .px_1()
        .child(label.into())
}

/// Elevated surface card honoring continuous `radius_lg` (default 16px).
pub fn card(cx: &App) -> Div {
    let rad = cx.theme().radius_lg;
    v_flex()
        .w_full()
        .rounded(rad)
        .border_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().group_box)
        .shadow_xs()
        .overflow_hidden()
}

/// Sleek animated loading box with rotating spinner for asynchronous data hydration.
pub fn loading_box(
    title: impl Into<SharedString>,
    desc: impl Into<SharedString>,
    cx: &App,
) -> Div {
    h_flex()
        .w_full()
        .px_5()
        .py_5()
        .rounded(cx.theme().radius_lg)
        .border_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().group_box)
        .shadow_xs()
        .items_center()
        .gap_3p5()
        .child(
            div()
                .size(px(36.0))
                .rounded(cx.theme().radius)
                .bg(cx.theme().primary.opacity(0.12))
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .child(Spinner::new().small().color(cx.theme().primary)),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_0p5()
                .child(
                    div()
                        .text_sm()
                        .font_medium()
                        .text_color(cx.theme().foreground)
                        .child(title.into()),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(desc.into()),
                ),
        )
}

/// Animated progress card for silent background operations (user creation, Bluetooth scan, cleanup, install).
pub fn progress_banner(
    title: impl Into<SharedString>,
    desc: impl Into<SharedString>,
    percent: f64,
    cx: &App,
) -> Div {
    let pct = percent.clamp(0.0, 100.0);
    v_flex()
        .w_full()
        .p_4()
        .mb_4()
        .rounded(cx.theme().radius_lg)
        .border_1()
        .border_color(cx.theme().primary.opacity(0.4))
        .bg(cx.theme().primary.opacity(0.07))
        .gap_2p5()
        .child(
            h_flex()
                .w_full()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    h_flex()
                        .flex_1()
                        .min_w_0()
                        .items_center()
                        .gap_2p5()
                        .child(Spinner::new().small().color(cx.theme().primary))
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_0p5()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_semibold()
                                        .text_color(cx.theme().foreground)
                                        .child(title.into()),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(cx.theme().muted_foreground)
                                        .child(desc.into()),
                                ),
                        ),
                )
                .child(
                    div()
                        .px_2p5()
                        .py_0p5()
                        .rounded_full()
                        .bg(cx.theme().primary.opacity(0.16))
                        .text_xs()
                        .font_semibold()
                        .text_color(cx.theme().primary)
                        .child(format!("{:.0}%", pct)),
                ),
        )
        .child(progress_bar(pct, cx))
}

/// Floating overlay progress card (non-layout-shifting; opaque popover surface + shadow).
pub fn floating_progress_card(
    title: impl Into<SharedString>,
    desc: impl Into<SharedString>,
    percent: f64,
    cx: &App,
) -> Div {
    let pct = percent.clamp(0.0, 100.0);
    v_flex()
        .w_full()
        .p_4()
        .rounded(cx.theme().radius_lg)
        .border_1()
        .border_color(cx.theme().primary.opacity(0.45))
        .bg(cx.theme().popover)
        .shadow_xl()
        .gap_2p5()
        .child(
            h_flex()
                .w_full()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    h_flex()
                        .flex_1()
                        .min_w_0()
                        .items_center()
                        .gap_2p5()
                        .child(Spinner::new().small().color(cx.theme().primary))
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_0p5()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_semibold()
                                        .text_color(cx.theme().foreground)
                                        .truncate()
                                        .child(title.into()),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(cx.theme().muted_foreground)
                                        .child(desc.into()),
                                ),
                        ),
                )
                .child(
                    div()
                        .px_2p5()
                        .py_0p5()
                        .rounded_full()
                        .bg(cx.theme().primary.opacity(0.16))
                        .text_xs()
                        .font_semibold()
                        .text_color(cx.theme().primary)
                        .flex_shrink_0()
                        .child(format!("{:.0}%", pct)),
                ),
        )
        .child(progress_bar(pct, cx))
}

pub fn setting_row_dense(
    density: Density,
    icon: Option<IconName>,
    title: impl Into<SharedString>,
    desc: impl Into<SharedString>,
    control: impl IntoElement,
    is_last: bool,
    cx: &App,
) -> Div {
    let py = density_row_py(density);
    let mut left = h_flex().flex_1().min_w_0().items_center().gap_3();
    if let Some(ic) = icon {
        left = left.child(
            div()
                .size(px(32.0))
                .rounded(cx.theme().radius)
                .bg(cx.theme().primary.opacity(0.12))
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .child(Icon::new(ic).small().text_color(cx.theme().primary)),
        );
    }
    left = left.child(
        v_flex()
            .flex_1()
            .min_w_0()
            .gap_0p5()
            .child(
                div()
                    .text_sm()
                    .font_medium()
                    .text_color(cx.theme().foreground)
                    .child(title.into()),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(desc.into()),
            ),
    );

    let mut row = h_flex()
        .w_full()
        .px_4()
        .py(py)
        .items_center()
        .justify_between()
        .gap_4()
        .child(left)
        .child(h_flex().flex_shrink_0().items_center().gap_2().child(control));

    if !is_last {
        row = row.border_b_1().border_color(cx.theme().border);
    }
    row
}

pub fn setting_row(
    title: impl Into<SharedString>,
    desc: impl Into<SharedString>,
    control: impl IntoElement,
    is_last: bool,
    cx: &App,
) -> Div {
    setting_row_dense(Density::Standard, None, title, desc, control, is_last, cx)
}

pub fn switch_row<F>(
    id: impl Into<ElementId>,
    title: impl Into<SharedString>,
    desc: impl Into<SharedString>,
    checked: bool,
    is_last: bool,
    cx: &App,
    on_change: F,
) -> Div
where
    F: Fn(&bool, &mut Window, &mut App) + 'static,
{
    let sw = Switch::new(id).checked(checked).on_change(on_change);
    setting_row(title, desc, sw, is_last, cx)
}

pub fn switch_row_icon<F>(
    id: impl Into<ElementId>,
    density: Density,
    icon: IconName,
    title: impl Into<SharedString>,
    desc: impl Into<SharedString>,
    checked: bool,
    is_last: bool,
    cx: &App,
    on_change: F,
) -> Div
where
    F: Fn(&bool, &mut Window, &mut App) + 'static,
{
    let sw = Switch::new(id).checked(checked).on_change(on_change);
    setting_row_dense(density, Some(icon), title, desc, sw, is_last, cx)
}

pub fn link_row<F>(
    id: impl Into<ElementId>,
    icon: IconName,
    title: impl Into<SharedString>,
    desc: impl Into<SharedString>,
    is_last: bool,
    cx: &App,
    on_click: F,
) -> Stateful<Div>
where
    F: Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
{
    let mut row = h_flex()
        .id(id)
        .w_full()
        .px_4()
        .py_3()
        .items_center()
        .justify_between()
        .gap_3()
        .cursor_pointer()
        .hover(|s| s.bg(cx.theme().sidebar_accent))
        .capture_any_mouse_down(move |ev, window, cx| {
            if ev.button == MouseButton::Left {
                window.prevent_default();
                cx.stop_propagation();
                on_click(ev, window, cx);
            }
        })
        .child(
            h_flex()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .size(px(32.0))
                        .rounded(cx.theme().radius)
                        .bg(cx.theme().primary.opacity(0.12))
                        .flex()
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                        .child(Icon::new(icon).small().text_color(cx.theme().primary)),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_0p5()
                        .child(
                            div()
                                .text_sm()
                                .font_medium()
                                .text_color(cx.theme().foreground)
                                .child(title.into()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(desc.into()),
                        ),
                ),
        )
        .child(
            Icon::new(IconName::ChevronRight)
                .small()
                .text_color(cx.theme().muted_foreground),
        );

    if !is_last {
        row = row.border_b_1().border_color(cx.theme().border);
    }
    row
}

pub fn status_pill(text: impl Into<SharedString>, active: bool, cx: &App) -> Div {
    let (bg, fg, dot) = if active {
        (
            cx.theme().success.opacity(0.15),
            cx.theme().success,
            cx.theme().success,
        )
    } else {
        (
            cx.theme().muted,
            cx.theme().muted_foreground,
            cx.theme().muted_foreground,
        )
    };
    h_flex()
        .items_center()
        .gap_1p5()
        .px_2p5()
        .py_0p5()
        .rounded_full()
        .bg(bg)
        .child(div().size(px(6.0)).rounded_full().bg(dot))
        .child(div().text_xs().font_medium().text_color(fg).child(text.into()))
}

pub fn bento_tile(
    icon: IconName,
    icon_color: Hsla,
    label: impl Into<SharedString>,
    value: impl Into<SharedString>,
    sub: impl Into<SharedString>,
    cx: &App,
) -> Div {
    v_flex()
        .flex_1()
        .min_w_0()
        .p_4()
        .rounded(cx.theme().radius_lg)
        .border_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().group_box)
        .shadow_xs()
        .gap_2()
        .child(
            h_flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_xs()
                        .font_medium()
                        .text_color(cx.theme().muted_foreground)
                        .child(label.into()),
                )
                .child(
                    div()
                        .size(px(28.0))
                        .rounded(cx.theme().radius)
                        .bg(icon_color.opacity(0.15))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(Icon::new(icon).xsmall().text_color(icon_color)),
                ),
        )
        .child(
            div()
                .text_base()
                .font_semibold()
                .text_color(cx.theme().foreground)
                .truncate()
                .child(value.into()),
        )
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .truncate()
                .child(sub.into()),
        )
}

/// Core shared builder for recessed pill-track horizontal selectors with:
/// - Instant single-click (`on_mouse_down`) response — never requires 2 clicks!
/// - Elastic shrink → glide → expand floating pill indicator animation!
fn render_sliding_track<F>(
    id_prefix: &str,
    labels: &[&'static str],
    current_idx: usize,
    is_tab_bar: bool,
    window: &mut Window,
    cx: &mut App,
    on_select_idx: F,
) -> Div
where
    F: Fn(usize, &mut Window, &mut App) + Clone + 'static,
{
    let count = labels.len();
    let outer_r = cx.theme().radius;
    let inner_r = px((f32::from(outer_r) - 2.0).max(2.0));
    let pad_px = if is_tab_bar { 4.0f32 } else { 3.0f32 };
    let is_dark = cx.theme().is_dark();

    let track_bg = if is_dark {
        gpui_kit::black().opacity(0.28)
    } else {
        cx.theme().muted
    };
    let active_bg = if is_dark {
        cx.theme().primary.opacity(0.24)
    } else {
        gpui_kit::white()
    };
    let active_border = if is_dark {
        cx.theme().primary.opacity(0.55)
    } else {
        cx.theme().border
    };
    let active_fg = if is_dark {
        cx.theme().foreground
    } else {
        cx.theme().primary
    };

    let lang_code = rws_core::active_lang().code();
    let state_rc: Rc<RefCell<SlideTrackState>> = window
        .use_keyed_state(format!("slide-track-{}-{}", id_prefix, lang_code), cx, |_, _| {
            Rc::new(RefCell::new(SlideTrackState::default()))
        })
        .read(cx)
        .clone();

    let (anim_epoch, from_rect, to_rect, has_measured) = {
        let mut st = state_rc.borrow_mut();
        if st.item_bounds.len() != count {
            st.item_bounds.resize(count, (0.0, 0.0));
        }
        if !st.initialized {
            st.curr_idx = current_idx;
            st.initialized = true;
        } else if st.curr_idx != current_idx {
            if let Some(&(fl, fw)) = st.item_bounds.get(st.curr_idx) {
                if fw > 1.0 {
                    st.from_rect = Some((fl, fw));
                }
            }
            st.curr_idx = current_idx;
            st.anim_epoch = st.anim_epoch.wrapping_add(1);
        }
        let to = st.item_bounds.get(current_idx).copied().unwrap_or((0.0, 0.0));
        let measured = to.1 > 1.0;
        let from = st.from_rect.unwrap_or(to);
        (st.anim_epoch, from, to, measured)
    };

    let st_track = state_rc.clone();
    let mut track = h_flex()
        .relative()
        .gap(if is_tab_bar { px(4.0) } else { px(2.0) })
        .p(px(pad_px))
        .when(is_tab_bar, |d| d.mb_4())
        .rounded(outer_r)
        .bg(track_bg)
        .border_1()
        .border_color(cx.theme().border)
        .child(
            div().absolute().inset_0().child(canvas(
                move |bounds, _, _| {
                    st_track.borrow_mut().track_left = f32::from(bounds.origin.x);
                },
                |_, _, _, _| {},
            )),
        );

    // Floating liquid-pill indicator underneath item labels:
    // Shrinks slightly on departure, glides along X to target, and expands back to target width!
    if has_measured {
        let (fl, fw) = from_rect;
        let (tl, tw) = to_rect;
        let anim_id = SharedString::from(format!("{}-pill-anim-{}", id_prefix, anim_epoch));
        let base_pill = div()
            .absolute()
            .rounded(inner_r)
            .bg(active_bg)
            .border_1()
            .border_color(active_border)
            .shadow_xs();

        if (fl - tl).abs() > 0.5 || (fw - tw).abs() > 0.5 {
            track = track.child(base_pill.with_animation(
                anim_id,
                Animation::new(Duration::from_millis(260)),
                move |el, t| {
                    let e = 1.0 - (1.0 - t).powi(3);
                    let squeeze = (t * std::f32::consts::PI).sin();
                    let from_c = fl + fw * 0.5;
                    let to_c = tl + tw * 0.5;
                    let cur_c = from_c + (to_c - from_c) * e;
                    let base_w = fw + (tw - fw) * e;
                    let cur_w = (base_w * (1.0 - 0.34 * squeeze)).max(18.0);
                    let cur_l = cur_c - cur_w * 0.5;
                    let v_inset = pad_px + 2.5 * squeeze;
                    el.left(px(cur_l))
                        .w(px(cur_w))
                        .top(px(v_inset))
                        .bottom(px(v_inset))
                },
            ));
        } else {
            track = track.child(
                base_pill
                    .left(px(tl))
                    .w(px(tw))
                    .top(px(pad_px))
                    .bottom(px(pad_px)),
            );
        }
    }

    for (idx, &label) in labels.iter().enumerate() {
        let active = idx == current_idx;
        let cb = on_select_idx.clone();
        let st_item = state_rc.clone();
        let pill = h_flex()
            .id(SharedString::from(format!("{}-item-{}", id_prefix, idx)))
            .relative()
            .px(if is_tab_bar { px(12.0) } else { px(10.0) })
            .py(if is_tab_bar { px(6.0) } else { px(4.0) })
            .rounded(inner_r)
            .text_xs()
            .cursor_pointer()
            .when(active && !has_measured, |d| {
                d.bg(active_bg)
                    .border_1()
                    .border_color(active_border)
                    .shadow_xs()
            })
            .when(active, |d| d.text_color(active_fg).font_semibold())
            .when(!active, |d| {
                d.text_color(cx.theme().muted_foreground)
                    .hover(|h| h.text_color(cx.theme().foreground))
            })
            .capture_any_mouse_down(move |ev, w, app_cx| {
                if ev.button == MouseButton::Left {
                    w.prevent_default();
                    app_cx.stop_propagation();
                    cb(idx, w, app_cx);
                }
            })
            .child(
                div().absolute().inset_0().child(canvas(
                    move |bounds, _, _| {
                        let mut st = st_item.borrow_mut();
                        let rel_l = f32::from(bounds.origin.x) - st.track_left;
                        let w = f32::from(bounds.size.width);
                        if idx < st.item_bounds.len() {
                            st.item_bounds[idx] = (rel_l, w);
                        }
                    },
                    |_, _, _, _| {},
                )),
            )
            .child(label);
        track = track.child(pill);
    }

    track
}

/// Single-click recessed segmented control with elastic shrink → slide → expand indicator.
pub fn segmented_options<F>(
    id_prefix: &str,
    options: &[(&'static str, &'static str)],
    current: &str,
    window: &mut Window,
    cx: &mut App,
    on_select: F,
) -> Div
where
    F: Fn(&'static str, &mut Window, &mut App) + Clone + 'static,
{
    let labels: Vec<&'static str> = options.iter().map(|&(_, l)| l).collect();
    let values: Rc<Vec<&'static str>> = Rc::new(options.iter().map(|&(v, _)| v).collect());
    let cur_idx = options.iter().position(|&(v, _)| v == current).unwrap_or(0);
    render_sliding_track(id_prefix, &labels, cur_idx, false, window, cx, move |idx, w, app_cx| {
        if let Some(&val) = values.get(idx) {
            on_select(val, w, app_cx);
        }
    })
}

/// Single-click horizontal tab bar with elastic shrink → slide → expand indicator.
pub fn tab_strip<T, F>(
    prefix: &'static str,
    tabs: &[(T, &'static str)],
    current: T,
    window: &mut Window,
    cx: &mut App,
    on_select: F,
) -> Div
where
    T: Copy + PartialEq + 'static,
    F: Fn(T, &mut Window, &mut App) + Clone + 'static,
{
    let labels: Vec<&'static str> = tabs.iter().map(|&(_, l)| l).collect();
    let vals: Rc<Vec<T>> = Rc::new(tabs.iter().map(|&(t, _)| t).collect());
    let cur_idx = tabs.iter().position(|&(t, _)| t == current).unwrap_or(0);
    render_sliding_track(prefix, &labels, cur_idx, true, window, cx, move |idx, w, app_cx| {
        if let Some(&t) = vals.get(idx) {
            on_select(t, w, app_cx);
        }
    })
}

pub fn progress_bar(percent: f64, cx: &App) -> Div {
    let pct = percent.clamp(0.0, 100.0) as f32 / 100.0;
    let bar_color = if percent > 88.0 {
        cx.theme().danger
    } else if percent > 72.0 {
        cx.theme().warning
    } else {
        cx.theme().primary
    };
    div()
        .w_full()
        .h(px(6.0))
        .rounded_full()
        .bg(cx.theme().muted)
        .overflow_hidden()
        .child(div().h_full().w(relative(pct)).rounded_full().bg(bar_color))
}

pub fn color_swatch<F>(
    id: &'static str,
    color: Hsla,
    label: &'static str,
    selected: bool,
    cx: &App,
    on_click: F,
) -> Stateful<Div>
where
    F: Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
{
    h_flex()
        .id(id)
        .px_3()
        .py_1p5()
        .rounded(cx.theme().radius)
        .border_1()
        .border_color(if selected { color } else { cx.theme().border })
        .bg(if selected {
            color.opacity(0.14)
        } else {
            cx.theme().group_box
        })
        .items_center()
        .gap_2()
        .cursor_pointer()
        .when(!selected, |el| {
            el.hover(move |h| {
                h.bg(cx.theme().sidebar_accent)
                    .border_color(color.opacity(0.65))
            })
        })
        .capture_any_mouse_down(move |ev, w, app_cx| {
            if ev.button == MouseButton::Left {
                w.prevent_default();
                app_cx.stop_propagation();
                on_click(ev, w, app_cx);
            }
        })
        .child(div().size(px(12.0)).rounded_full().bg(color))
        .child(
            div()
                .text_xs()
                .font_medium()
                .text_color(cx.theme().foreground)
                .child(label),
        )
        .when(selected, |el| {
            el.child(Icon::new(IconName::Check).xsmall().text_color(color))
        })
}

/// Sleek, refined outlined danger button (replaces bulky solid-red pills for Uninstall / Delete / Sign out).
pub fn danger_action_button<F>(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon: Option<IconName>,
    cx: &App,
    on_click: F,
) -> Stateful<Div>
where
    F: Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
{
    let is_dark = cx.theme().is_dark();
    let fg = if is_dark {
        hsla(355.0 / 360.0, 0.90, 0.72, 1.0)
    } else {
        hsla(352.0 / 360.0, 0.78, 0.44, 1.0)
    };
    let bg = cx.theme().danger.opacity(if is_dark { 0.10 } else { 0.07 });
    let border = cx.theme().danger.opacity(if is_dark { 0.36 } else { 0.30 });
    let hover_bg = cx.theme().danger;

    let mut btn = h_flex()
        .id(id)
        .h(px(32.0))
        .px_3()
        .rounded(cx.theme().radius)
        .border_1()
        .border_color(border)
        .bg(bg)
        .items_center()
        .justify_center()
        .gap_1p5()
        .text_xs()
        .font_medium()
        .text_color(fg)
        .cursor_pointer()
        .hover(move |h| h.bg(hover_bg).border_color(hover_bg).text_color(gpui_kit::white()))
        .capture_any_mouse_down(move |ev, w, app_cx| {
            if ev.button == MouseButton::Left {
                w.prevent_default();
                app_cx.stop_propagation();
                on_click(ev, w, app_cx);
            }
        });

    if let Some(ic) = icon {
        btn = btn.child(Icon::new(ic).xsmall());
    }
    btn.child(label.into())
}

/// Instant single-click primary accent button (never loses first click when an Input is focused).
pub fn primary_action_button<F>(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon: Option<IconName>,
    cx: &App,
    on_click: F,
) -> Stateful<Div>
where
    F: Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
{
    let bg = cx.theme().primary;
    let hover_bg = cx.theme().primary_hover;
    let mut btn = h_flex()
        .id(id)
        .h(px(32.0))
        .px_3p5()
        .rounded(cx.theme().radius)
        .bg(bg)
        .items_center()
        .justify_center()
        .gap_1p5()
        .text_xs()
        .font_medium()
        .text_color(gpui_kit::white())
        .cursor_pointer()
        .hover(move |h| h.bg(hover_bg))
        .capture_any_mouse_down(move |ev, w, app_cx| {
            if ev.button == MouseButton::Left {
                w.prevent_default();
                app_cx.stop_propagation();
                on_click(ev, w, app_cx);
            }
        });

    if let Some(ic) = icon {
        btn = btn.child(Icon::new(ic).xsmall().text_color(gpui_kit::white()));
    }
    btn.child(label.into())
}

/// Matched-height subtle action button for secondary inline actions (Enable / Disable / Role / Cancel).
pub fn subtle_action_button<F>(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon: Option<IconName>,
    cx: &App,
    on_click: F,
) -> Stateful<Div>
where
    F: Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
{
    let mut btn = h_flex()
        .id(id)
        .h(px(32.0))
        .px_3()
        .rounded(cx.theme().radius)
        .border_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().muted.opacity(0.65))
        .items_center()
        .justify_center()
        .gap_1p5()
        .text_xs()
        .font_medium()
        .text_color(cx.theme().foreground)
        .cursor_pointer()
        .hover(|h| h.bg(cx.theme().secondary_hover).border_color(cx.theme().primary.opacity(0.5)))
        .capture_any_mouse_down(move |ev, w, app_cx| {
            if ev.button == MouseButton::Left {
                w.prevent_default();
                app_cx.stop_propagation();
                on_click(ev, w, app_cx);
            }
        });

    if let Some(ic) = icon {
        btn = btn.child(Icon::new(ic).xsmall().text_color(cx.theme().muted_foreground));
    }
    btn.child(label.into())
}

/// Instant single-click ghost icon button (ideal for TitleBar controls, modal close, compact tool icons).
pub fn ghost_icon_button<F>(
    id: impl Into<ElementId>,
    icon: IconName,
    cx: &App,
    on_click: F,
) -> Stateful<Div>
where
    F: Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
{
    h_flex()
        .id(id)
        .size(px(28.0))
        .rounded(cx.theme().radius)
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|h| h.bg(cx.theme().muted))
        .capture_any_mouse_down(move |ev, w, app_cx| {
            if ev.button == MouseButton::Left {
                w.prevent_default();
                app_cx.stop_propagation();
                on_click(ev, w, app_cx);
            }
        })
        .child(Icon::new(icon).xsmall().text_color(cx.theme().foreground))
}

/// Unified 36px-tall ergonomic text input wrapper used across ALL pages and modals.
/// Prevents cramped 24px inputs and keeps corner radius crisp (clamped to <= 10px for text fields).
pub fn styled_input(
    state: &Entity<InputState>,
    width_px: Option<f32>,
    prefix_icon: Option<IconName>,
    invalid: bool,
    cx: &App,
) -> Div {
    let rad = px(f32::from(cx.theme().radius).min(10.0));
    let border_col = if invalid {
        cx.theme().danger
    } else {
        cx.theme().border
    };
    let mut box_el = h_flex()
        .h(px(INPUT_H))
        .px_3()
        .gap_2()
        .rounded(rad)
        .border_1()
        .border_color(border_col)
        .bg(cx.theme().background)
        .items_center();

    if let Some(w) = width_px {
        box_el = box_el.w(px(w));
    } else {
        box_el = box_el.w_full();
    }

    if let Some(ic) = prefix_icon {
        box_el = box_el.child(
            Icon::new(ic)
                .xsmall()
                .text_color(cx.theme().muted_foreground),
        );
    }

    box_el.child(
        div()
            .flex_1()
            .min_w_0()
            .child(Input::new(state).appearance(false)),
    )
}

/// Single-click Date / Time visual picker trigger button (replaces plain dropdowns for date/time).
pub fn datetime_trigger<F>(
    id: impl Into<ElementId>,
    icon: IconName,
    label: impl Into<SharedString>,
    width_px: f32,
    cx: &App,
    on_open: F,
) -> Stateful<Div>
where
    F: Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
{
    h_flex()
        .id(id)
        .w(px(width_px))
        .h(px(34.0))
        .px_3()
        .rounded(cx.theme().radius)
        .border_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().background)
        .items_center()
        .justify_between()
        .gap_2()
        .cursor_pointer()
        .hover(|h| h.border_color(cx.theme().primary.opacity(0.8)))
        .capture_any_mouse_down(move |ev, w, app_cx| {
            if ev.button == MouseButton::Left {
                w.prevent_default();
                app_cx.stop_propagation();
                on_open(ev, w, app_cx);
            }
        })
        .child(
            h_flex()
                .items_center()
                .gap_2()
                .min_w_0()
                .child(Icon::new(icon).xsmall().text_color(cx.theme().primary))
                .child(
                    div()
                        .text_xs()
                        .font_semibold()
                        .text_color(cx.theme().foreground)
                        .truncate()
                        .child(label.into()),
                ),
        )
        .child(
            Icon::new(IconName::ChevronDown)
                .xsmall()
                .text_color(cx.theme().muted_foreground),
        )
}

/// Native Windows 11-styled single-click dropdown trigger button (opens root-level searchable picker).
pub fn dropdown_trigger<F>(
    id: impl Into<ElementId>,
    current_label: impl Into<SharedString>,
    width_px: f32,
    cx: &App,
    on_open: F,
) -> Stateful<Div>
where
    F: Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
{
    h_flex()
        .id(id)
        .w(px(width_px))
        .h(px(32.0))
        .px_3()
        .rounded(cx.theme().radius)
        .border_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().background)
        .items_center()
        .justify_between()
        .gap_2()
        .cursor_pointer()
        .hover(|h| h.border_color(cx.theme().primary.opacity(0.75)))
        .capture_any_mouse_down(move |ev, w, app_cx| {
            if ev.button == MouseButton::Left {
                w.prevent_default();
                app_cx.stop_propagation();
                on_open(ev, w, app_cx);
            }
        })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_xs()
                .font_medium()
                .text_color(cx.theme().foreground)
                .truncate()
                .child(current_label.into()),
        )
        .child(
            Icon::new(IconName::ChevronDown)
                .xsmall()
                .text_color(cx.theme().muted_foreground),
        )
}
