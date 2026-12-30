use crate::app::SettingsApp;
use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{ActiveTheme, Icon, Sizable as _, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::search_catalog;

pub fn render_command_palette(
    app: &mut SettingsApp,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let query = app.palette_input.read(cx).value().to_string();
    let results = search_catalog(&query);
    let max_idx = results.len().saturating_sub(1);
    if app.palette_selected > max_idx {
        app.palette_selected = max_idx;
    }

    let selected = app.palette_selected;
    let modal_r = px(app.config.modal_radius_px());

    div()
        .id("command-palette-backdrop")
        .absolute()
        .inset_0()
        .bg(gpui_kit::black().opacity(0.48))
        .flex()
        .justify_center()
        .items_start()
        .pt(px(88.0))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.palette_open = false;
                cx.notify();
            }),
        )
        .child(
            v_flex()
                .id("command-palette-modal")
                .w(px(620.0))
                .max_h(px(480.0))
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
                        .py_3()
                        .gap_2p5()
                        .items_center()
                        .border_b_1()
                        .border_color(cx.theme().border)
                        .child(
                            Icon::new(IconName::Search)
                                .small()
                                .text_color(cx.theme().muted_foreground),
                        )
                        .child(
                            div().flex_1().child(
                                Input::new(&app.palette_input)
                                    .appearance(false)
                                    .small(),
                            ),
                        )
                        .child(
                            div()
                                .px_1p5()
                                .py_0p5()
                                .rounded_sm()
                                .bg(cx.theme().muted)
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child("ESC"),
                        ),
                )
                .child(
                    v_flex()
                        .id("command-palette-list")
                        .p_2()
                        .gap_0p5()
                        .max_h(px(380.0))
                        .overflow_y_scroll()
                        .children(results.into_iter().take(12).enumerate().map(|(i, res)| {
                            let is_sel = i == selected;
                            let action = res.item.action.clone();
                            h_flex()
                                .id(SharedString::from(format!("pal-item-{}", res.item.id)))
                                .w_full()
                                .px_3()
                                .py_2()
                                .rounded(cx.theme().radius)
                                .items_center()
                                .justify_between()
                                .gap_3()
                                .cursor_pointer()
                                .when(is_sel, |d| d.bg(cx.theme().sidebar_accent))
                                .hover(|d| d.bg(cx.theme().sidebar_accent))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.execute_quick_action(action.clone(), window, cx);
                                }))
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
                                                .child(res.item.title),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(cx.theme().muted_foreground)
                                                .truncate()
                                                .child(res.item.description),
                                        ),
                                )
                                .child(
                                    div()
                                        .px_2()
                                        .py_0p5()
                                        .rounded_full()
                                        .bg(cx.theme().muted)
                                        .text_xs()
                                        .text_color(cx.theme().muted_foreground)
                                        .child(res.item.category),
                                )
                        })),
                )
                .child(
                    h_flex()
                        .px_4()
                        .py_2()
                        .border_t_1()
                        .border_color(cx.theme().border)
                        .justify_between()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child("全原生零跳转 · 搜索全部 Windows 11 设置与三件套命令")
                        .child("↑↓ 选择 · Enter 执行 · Esc 关闭"),
                ),
        )
        .into_any_element()
}
