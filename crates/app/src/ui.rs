use crate::theme_engine::density_row_py;
use gpui_kit::assets::IconName;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, Icon, Sizable as _, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::Density;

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
        .pb_4()
        .mb_4()
        .border_b_1()
        .border_color(cx.theme().border)
        .child(
            v_flex()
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
        header = header.child(el);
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

/// Elevated Arke/Smooth-inspired surface card honoring continuous `radius_lg` (default 16px).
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
    F: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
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
        .on_click(on_click)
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

/// Arke / Smooth / macOS-inspired recessed segmented control track with elevated concentric active pill.
pub fn segmented_options<F>(
    id_prefix: &str,
    options: &[(&'static str, &'static str)],
    current: &str,
    cx: &App,
    on_select: F,
) -> Div
where
    F: Fn(&'static str, &mut Window, &mut App) + Clone + 'static,
{
    let outer_r = cx.theme().radius;
    let inner_r = px((f32::from(outer_r) - 2.0).max(2.0));
    let is_dark = cx.theme().is_dark();
    let track_bg = if is_dark {
        gpui_kit::black().opacity(0.28)
    } else {
        cx.theme().muted
    };
    let active_bg = if is_dark {
        cx.theme().primary.opacity(0.22)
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

    let mut row = h_flex()
        .gap_0p5()
        .p(px(3.0))
        .rounded(outer_r)
        .bg(track_bg)
        .border_1()
        .border_color(cx.theme().border);

    for &(val, label) in options {
        let active = current == val;
        let cb = on_select.clone();
        let pill = h_flex()
            .id(SharedString::from(format!("{}-{}", id_prefix, val)))
            .px_2p5()
            .py_1()
            .rounded(inner_r)
            .text_xs()
            .cursor_pointer()
            .when(active, |d| {
                d.bg(active_bg)
                    .border_1()
                    .border_color(active_border)
                    .text_color(active_fg)
                    .font_semibold()
                    .shadow_xs()
            })
            .when(!active, |d| {
                d.text_color(cx.theme().muted_foreground)
                    .hover(|h| h.text_color(cx.theme().foreground))
            })
            .on_click(move |_, w, app_cx| cb(val, w, app_cx))
            .child(label);
        row = row.child(pill);
    }
    row
}

/// Recessed pill-track horizontal tab bar matching Smooth / Arke aesthetics.
pub fn tab_strip<T, F>(
    prefix: &'static str,
    tabs: &[(T, &'static str)],
    current: T,
    cx: &App,
    on_select: F,
) -> Div
where
    T: Copy + PartialEq + 'static,
    F: Fn(T, &mut Window, &mut App) + Clone + 'static,
{
    let outer_r = cx.theme().radius;
    let inner_r = px((f32::from(outer_r) - 2.0).max(2.0));
    let is_dark = cx.theme().is_dark();
    let track_bg = if is_dark {
        gpui_kit::black().opacity(0.28)
    } else {
        cx.theme().muted
    };
    let active_bg = if is_dark {
        cx.theme().primary.opacity(0.22)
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

    let mut bar = h_flex()
        .gap_1()
        .p(px(4.0))
        .mb_4()
        .rounded(outer_r)
        .bg(track_bg)
        .border_1()
        .border_color(cx.theme().border)
        .flex_wrap();

    for (idx, &(tab, label)) in tabs.iter().enumerate() {
        let active = current == tab;
        let cb = on_select.clone();
        let pill = h_flex()
            .id(SharedString::from(format!("{}-{}", prefix, idx)))
            .px_3()
            .py_1p5()
            .rounded(inner_r)
            .text_xs()
            .cursor_pointer()
            .when(active, |d| {
                d.bg(active_bg)
                    .border_1()
                    .border_color(active_border)
                    .text_color(active_fg)
                    .font_semibold()
                    .shadow_xs()
            })
            .when(!active, |d| {
                d.text_color(cx.theme().muted_foreground)
                    .hover(|h| h.text_color(cx.theme().foreground))
            })
            .on_click(move |_, w, app_cx| cb(tab, w, app_cx))
            .child(label);
        bar = bar.child(pill);
    }
    bar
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
    F: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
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
        .on_click(on_click)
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
