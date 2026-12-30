use crate::app::SettingsApp;
use crate::assets::APP_LOGO_PATH;
use crate::ui::{ghost_icon_button, primary_action_button};
use gpui_kit::assets::IconName;
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::component::{ActiveTheme, Icon, Sizable as _, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::{changelog_for, tr, tr_owned};

pub fn render_whats_new(
    app: &mut SettingsApp,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let lang = app.lang();
    let cl = changelog_for(lang);
    let modal_r = px(app.config.modal_radius_px());
    let card_r = cx.theme().radius_lg;

    let bullet_list = |items: &[&'static str], color: Hsla, cx: &App| {
        v_flex().w_full().min_w_0().gap_2p5().children(items.iter().map(|line| {
            h_flex()
                .w_full()
                .min_w_0()
                .items_start()
                .gap_2p5()
                .child(
                    div()
                        .mt(px(6.0))
                        .size(px(6.0))
                        .rounded_full()
                        .bg(color)
                        .flex_shrink_0(),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_xs()
                        .line_height(relative(1.55))
                        .text_color(cx.theme().foreground)
                        .child(*line),
                )
        }))
    };

    div()
        .id("whats-new-backdrop")
        .absolute()
        .inset_0()
        .bg(gpui_kit::black().opacity(0.55))
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
        .flex()
        .items_center()
        .justify_center()
        .p_6()
        .child(
            v_flex()
                .id("whats-new-modal")
                .w(px(680.0))
                .max_h(px(660.0))
                .rounded(modal_r)
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().popover)
                .shadow_2xl()
                .overflow_hidden()
                .child(
                    h_flex()
                        .px_6()
                        .py_4()
                        .border_b_1()
                        .border_color(cx.theme().border)
                        .items_center()
                        .justify_between()
                        .child(
                            h_flex()
                                .items_center()
                                .gap_3()
                                .child(img(APP_LOGO_PATH).size(px(36.0)))
                                .child(
                                    v_flex()
                                        .gap_0p5()
                                        .child(
                                            h_flex()
                                                .items_center()
                                                .gap_2()
                                                .child(
                                                    div()
                                                        .text_base()
                                                        .font_semibold()
                                                        .text_color(cx.theme().foreground)
                                                        .child(tr(
                                                            lang,
                                                            "更新内容 · What's New",
                                                            "更新內容 · What's New",
                                                            "What's New",
                                                        )),
                                                )
                                                .child(
                                                    div()
                                                        .px_2()
                                                        .py_0p5()
                                                        .rounded_full()
                                                        .bg(cx.theme().primary.opacity(0.16))
                                                        .text_xs()
                                                        .font_semibold()
                                                        .text_color(cx.theme().primary)
                                                        .child(format!("v{}", cl.version)),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(cx.theme().muted_foreground)
                                                .child(tr_owned(
                                                    lang,
                                                    format!("{} · 发布于 {}", cl.title, cl.date),
                                                    format!("{} · 發佈於 {}", cl.title, cl.date),
                                                    format!("{} · Released {}", cl.title, cl.date),
                                                )),
                                        ),
                                ),
                        )
                        .child(ghost_icon_button(
                            "wn-close-x",
                            IconName::X,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                this.dismiss_whats_new(cx);
                            }),
                        )),
                )
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_h_0()
                        .w_full()
                        .overflow_hidden()
                        .child(
                            v_flex()
                                .id("wn-scroll")
                                .size_full()
                                .min_w_0()
                                .px_6()
                                .py_5()
                                .gap_4()
                                .overflow_y_scroll()
                                .track_scroll(&app.whats_new_scroll)
                                .child(
                                    v_flex()
                                        .w_full()
                                        .min_w_0()
                                        .p_4()
                                        .rounded(card_r)
                                        .border_1()
                                        .border_color(cx.theme().border)
                                        .bg(cx.theme().group_box)
                                        .gap_3()
                                        .child(
                                            h_flex()
                                                .items_center()
                                                .gap_2()
                                                .child(
                                                    Icon::new(IconName::Sparkles)
                                                        .small()
                                                        .text_color(cx.theme().primary),
                                                )
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .font_semibold()
                                                        .text_color(cx.theme().foreground)
                                                        .child(tr(lang, "新增功能", "新增功能", "New Features")),
                                                ),
                                        )
                                        .child(bullet_list(
                                            cl.features,
                                            cx.theme().primary,
                                            cx,
                                        )),
                                )
                                .child(
                                    v_flex()
                                        .w_full()
                                        .min_w_0()
                                        .p_4()
                                        .rounded(card_r)
                                        .border_1()
                                        .border_color(cx.theme().border)
                                        .bg(cx.theme().group_box)
                                        .gap_3()
                                        .child(
                                            h_flex()
                                                .items_center()
                                                .gap_2()
                                                .child(
                                                    Icon::new(IconName::Zap)
                                                        .small()
                                                        .text_color(cx.theme().success),
                                                )
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .font_semibold()
                                                        .text_color(cx.theme().foreground)
                                                        .child(tr(
                                                            lang,
                                                            "优化改进",
                                                            "最佳化改進",
                                                            "Optimizations & Improvements",
                                                        )),
                                                ),
                                        )
                                        .child(bullet_list(
                                            cl.optimizations,
                                            cx.theme().success,
                                            cx,
                                        )),
                                )
                                .when(!cl.fixes.is_empty(), |scroll| {
                                    scroll.child(
                                        v_flex()
                                            .w_full()
                                            .min_w_0()
                                            .p_4()
                                            .rounded(card_r)
                                            .border_1()
                                            .border_color(cx.theme().border)
                                            .bg(cx.theme().group_box)
                                            .gap_3()
                                            .child(
                                                h_flex()
                                                    .items_center()
                                                    .gap_2()
                                                    .child(
                                                        Icon::new(IconName::Shield)
                                                            .small()
                                                            .text_color(cx.theme().warning),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_sm()
                                                            .font_semibold()
                                                            .text_color(cx.theme().foreground)
                                                            .child(tr(
                                                                lang,
                                                                "修复的 Bug",
                                                                "修復的 Bug",
                                                                "Bug Fixes",
                                                            )),
                                                    ),
                                            )
                                            .child(bullet_list(
                                                cl.fixes,
                                                cx.theme().warning,
                                                cx,
                                            )),
                                    )
                                }),
                        )
                        .child(Scrollbar::vertical(&app.whats_new_scroll)),
                )
                .child(
                    h_flex()
                        .px_6()
                        .py_4()
                        .border_t_1()
                        .border_color(cx.theme().border)
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(tr(
                                    lang,
                                    "开源协议：MIT · github.com/Loveyou117/RustWinSettings",
                                    "開源授權：MIT · github.com/Loveyou117/RustWinSettings",
                                    "License: MIT · github.com/Loveyou117/RustWinSettings",
                                )),
                        )
                        .child(primary_action_button(
                            "wn-confirm",
                            tr(lang, "知道了，开始体验", "知道了，開始體驗", "Got it, get started"),
                            Some(IconName::Check),
                            cx,
                            cx.listener(|this, _, _, cx| {
                                this.dismiss_whats_new(cx);
                            }),
                        )),
                ),
        )
        .into_any_element()
}
