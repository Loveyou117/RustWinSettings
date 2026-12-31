use crate::app::{SettingsApp, SystemTab};
use crate::ui::{
    DROPDOWN_W, SLIDER_W, card, danger_action_button, dropdown_trigger, loading_box, page_header,
    progress_banner, progress_bar, section_title, segmented_options, setting_row, status_pill,
    subtle_action_button, switch_row, tab_strip,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::slider::Slider;
use gpui_kit::component::{ActiveTheme, Icon, Sizable as _, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::{NavPage, ResolvedLang, tr, tr_owned};
use rws_shell_suite::process::format_bytes;
use rws_win_api::{
    RecycleBinOutcome, accessibility, advanced, audio_ext, open_folder, power_ext, system,
    system_full,
};

pub fn render(
    app: &mut SettingsApp,
    window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let lang = app.lang();
    let entity = cx.entity().clone();
    let tabs = tab_strip(
        "sys-tab",
        &[
            (SystemTab::Display, tr(lang, "显示", "顯示器", "Display")),
            (SystemTab::Sound, tr(lang, "声音", "音效", "Sound")),
            (SystemTab::Power, tr(lang, "电源与电池", "電源與電池", "Power & battery")),
            (SystemTab::Storage, tr(lang, "存储", "儲存空間", "Storage")),
            (SystemTab::Extras, tr(lang, "通知与系统功能", "通知與系統功能", "Notifications & features")),
            (SystemTab::About, tr(lang, "关于设备", "關於裝置", "About")),
        ],
        app.system_tab,
        window,
        cx,
        move |tab, _, app_cx| {
            entity.update(app_cx, |this, cx| {
                this.system_tab = tab;
                if tab == SystemTab::Sound {
                    this.refresh_audio_sessions(cx);
                }
                cx.notify();
            });
        },
    );

    let body = match app.system_tab {
        SystemTab::Display => render_display(app, cx),
        SystemTab::Sound => render_sound(app, cx),
        SystemTab::Power => render_power(app, window, cx),
        SystemTab::Storage => render_storage(app, cx),
        SystemTab::Extras => render_extras(app, window, cx),
        SystemTab::About => render_about(app, cx),
    };

    v_flex()
        .w_full()
        .child(page_header(
            NavPage::System.title_loc(lang),
            NavPage::System.subtitle_loc(lang),
            None,
            cx,
        ))
        .child(tabs)
        .child(body)
        .into_any_element()
}

fn render_display(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
    let lang = app.lang();
    let sel_idx = app
        .selected_display_idx
        .min(app.displays.len().saturating_sub(1));
    let selected_disp = app.displays.get(sel_idx).cloned();
    let all_devs: Vec<String> = app.displays.iter().map(|x| x.device_name.clone()).collect();
    let has_multi = app.displays.len() > 1;
    let has_pending_layout = app.display_draft_positions.is_some();

    let displays_section = if app.displays.is_empty() && !app.core_hydrated {
        loading_box(
            tr(lang, "正在读取显示器信息", "正在讀取顯示器資訊", "Reading display info"),
            tr(
                lang,
                "检测活动显示适配器与分辨率...",
                "偵測使用中的顯示卡與解析度...",
                "Detecting active display adapters and resolutions...",
            ),
            cx,
        )
    } else if app.displays.is_empty() {
        card(cx).child(setting_row(
            tr(lang, "未检测到活动显示器", "未偵測到使用中的顯示器", "No active display detected"),
            "",
            div(),
            true,
            cx,
        ))
    } else {
        // Compute proportional visual coordinates inside a 760 x 210 canvas (just like Windows 11 Display Arrangement!)
        let canvas_w = 760.0_f32;
        let canvas_h = 200.0_f32;
        let pad = 22.0_f32;
        let effective_rects: Vec<(usize, String, i32, i32, u32, u32, bool)> = app
            .displays
            .iter()
            .enumerate()
            .map(|(i, d)| {
                let (px_x, px_y) = app
                    .display_draft_positions
                    .as_ref()
                    .and_then(|draft| draft.get(i).map(|(_, x, y)| (*x, *y)))
                    .unwrap_or((d.pos_x, d.pos_y));
                (
                    i,
                    d.device_name.clone(),
                    px_x,
                    px_y,
                    d.width.max(640),
                    d.height.max(480),
                    d.is_primary,
                )
            })
            .collect();

        let min_x = effective_rects.iter().map(|r| r.2).min().unwrap_or(0) as f32;
        let min_y = effective_rects.iter().map(|r| r.3).min().unwrap_or(0) as f32;
        let max_x = effective_rects
            .iter()
            .map(|r| r.2 + r.4 as i32)
            .max()
            .unwrap_or(1920) as f32;
        let max_y = effective_rects
            .iter()
            .map(|r| r.3 + r.5 as i32)
            .max()
            .unwrap_or(1080) as f32;
        let span_w = (max_x - min_x).max(1.0);
        let span_h = (max_y - min_y).max(1.0);
        let scale = ((canvas_w - pad * 2.0) / span_w)
            .min((canvas_h - pad * 2.0) / span_h)
            .min(0.085);
        let drawn_w = span_w * scale;
        let drawn_h = span_h * scale;
        let off_x = (canvas_w - drawn_w) * 0.5;
        let off_y = (canvas_h - drawn_h) * 0.5;

        let mut canvas_box = div()
            .relative()
            .w_full()
            .h(px(canvas_h))
            .overflow_hidden();

        for (i, _dev, rx, ry, rw, rh, is_prim) in &effective_rects {
            let idx = *i;
            let disp_num = app.displays[idx].display_index;
            let is_sel = idx == sel_idx;
            let x = off_x + (*rx as f32 - min_x) * scale;
            let y = off_y + (*ry as f32 - min_y) * scale;
            let w = (*rw as f32 * scale).max(66.0);
            let h = (*rh as f32 * scale).max(52.0);
            let bg = if is_sel {
                cx.theme().primary
            } else {
                cx.theme().muted
            };
            let fg = if is_sel {
                gpui_kit::white()
            } else {
                cx.theme().foreground
            };
            canvas_box = canvas_box.child(
                div()
                    .id(SharedString::from(format!("disp-tile-{}", idx)))
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .w(px(w))
                    .h(px(h))
                    .rounded(px(8.0))
                    .border_2()
                    .border_color(if is_sel {
                        gpui_kit::white().opacity(0.65)
                    } else {
                        cx.theme().border
                    })
                    .bg(bg)
                    .shadow_md()
                    .cursor_pointer()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .capture_any_mouse_down(cx.listener(
                        move |this, ev: &MouseDownEvent, window, cx| {
                            if ev.button == MouseButton::Left {
                                window.prevent_default();
                                cx.stop_propagation();
                                this.select_display(idx, cx);
                            }
                        },
                    ))
                    .child(
                        div()
                            .text_xl()
                            .font_bold()
                            .text_color(fg)
                            .child(disp_num.to_string()),
                    )
                    .when(*is_prim, |tile| {
                        tile.child(
                            div()
                                .text_xs()
                                .text_color(fg.opacity(0.85))
                                .child(tr(lang, "主屏", "主螢幕", "Main")),
                        )
                    }),
            );
        }

        let sel_info_bar = selected_disp.as_ref().map(|d| {
            let dev_prim = d.device_name.clone();
            let dev_disc = d.device_name.clone();
            let all_clone = all_devs.clone();
            let is_prim = d.is_primary;
            h_flex()
                .w_full()
                .px_4()
                .py_3()
                .border_t_1()
                .border_color(cx.theme().border)
                .items_center()
                .justify_between()
                .gap_2()
                .flex_wrap()
                .child(
                    v_flex()
                        .gap_0p5()
                        .child(
                            div()
                                .text_sm()
                                .font_medium()
                                .text_color(cx.theme().foreground)
                                .child(format!(
                                    "#{} · {}{}",
                                    d.display_index,
                                    d.adapter_name,
                                    if is_prim {
                                        tr(lang, "（主显示器）", "（主顯示器）", " (Primary)")
                                    } else {
                                        ""
                                    }
                                )),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(format!(
                                    "{} · {} × {} @ {} Hz · ({}, {})",
                                    d.device_name, d.width, d.height, d.refresh_hz, d.pos_x, d.pos_y
                                )),
                        ),
                )
                .child(
                    h_flex()
                        .gap_1p5()
                        .items_center()
                        .flex_wrap()
                        .when(has_multi, |row| {
                            row.child(subtle_action_button(
                                "disp-nudge-left",
                                tr(lang, "左移", "左移", "←"),
                                None,
                                cx,
                                cx.listener(move |this, _, _, cx| {
                                    this.nudge_selected_display(-240, 0, cx);
                                }),
                            ))
                            .child(subtle_action_button(
                                "disp-nudge-right",
                                tr(lang, "右移", "右移", "→"),
                                None,
                                cx,
                                cx.listener(move |this, _, _, cx| {
                                    this.nudge_selected_display(240, 0, cx);
                                }),
                            ))
                            .child(subtle_action_button(
                                "disp-nudge-up",
                                tr(lang, "上移", "上移", "↑"),
                                None,
                                cx,
                                cx.listener(move |this, _, _, cx| {
                                    this.nudge_selected_display(0, -160, cx);
                                }),
                            ))
                            .child(subtle_action_button(
                                "disp-nudge-down",
                                tr(lang, "下移", "下移", "↓"),
                                None,
                                cx,
                                cx.listener(move |this, _, _, cx| {
                                    this.nudge_selected_display(0, 160, cx);
                                }),
                            ))
                        })
                        .when(has_pending_layout, |row| {
                            row.child(crate::ui::primary_action_button(
                                "disp-apply-layout",
                                tr(lang, "应用排列", "套用排列", "Apply"),
                                Some(IconName::Save),
                                cx,
                                cx.listener(|this, _, _, cx| {
                                    this.apply_display_draft_layout(cx);
                                }),
                            ))
                            .child(subtle_action_button(
                                "disp-cancel-layout",
                                tr(lang, "取消", "取消", "Cancel"),
                                None,
                                cx,
                                cx.listener(|this, _, _, cx| {
                                    this.display_draft_positions = None;
                                    cx.notify();
                                }),
                            ))
                        })
                        .child(subtle_action_button(
                            "disp-identify",
                            tr(lang, "标识", "識別", "Identify"),
                            None,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                let disps = this.displays.clone();
                                system_full::identify_displays(&disps);
                                let l = this.lang();
                                this.toast_ok(
                                    tr(l, "已在各显示器左下角显示编号标识", "已在各顯示器左下角顯示編號識別", "Displaying monitor numbers on each screen"),
                                    cx,
                                );
                            }),
                        ))
                        .when(!is_prim && has_multi, |row| {
                            row.child(subtle_action_button(
                                "disp-make-prim",
                                tr(lang, "设为主显示器", "設為主顯示器", "Make primary"),
                                None,
                                cx,
                                cx.listener(move |_this, _, _, cx| {
                                    let dev = dev_prim.clone();
                                    let all = all_clone.clone();
                                    cx.spawn(async move |this, cx| {
                                        let (res, disps) = cx
                                            .background_executor()
                                            .spawn(async move {
                                                let r = system_full::set_primary_display(&dev, &all);
                                                (r, system::query_displays())
                                            })
                                            .await;
                                        let _ = this.update(cx, |this, cx| {
                                            let l = this.lang();
                                            this.displays = disps;
                                            this.display_draft_positions = None;
                                            match res {
                                                Ok(()) => this.toast_ok(
                                                    tr(l, "已切换主显示器", "已切換主顯示器", "Primary display updated"),
                                                    cx,
                                                ),
                                                Err(e) => this.toast_err(format!("{}", e), cx),
                                            }
                                        });
                                    })
                                    .detach();
                                }),
                            ))
                            .child(danger_action_button(
                                "disp-disconnect",
                                tr(lang, "断开此显示器", "中斷此顯示器", "Disconnect"),
                                None,
                                cx,
                                cx.listener(move |_this, _, _, cx| {
                                    let dev = dev_disc.clone();
                                    cx.spawn(async move |this, cx| {
                                        let (res, disps) = cx
                                            .background_executor()
                                            .spawn(async move {
                                                let r = system_full::disconnect_display(&dev);
                                                (r, system::query_displays())
                                            })
                                            .await;
                                        let _ = this.update(cx, |this, cx| {
                                            let l = this.lang();
                                            this.displays = disps;
                                            this.selected_display_idx = 0;
                                            this.display_draft_positions = None;
                                            match res {
                                                Ok(()) => this.toast_ok(
                                                    tr(l, "已断开所选显示器", "已中斷所選顯示器", "Disconnected selected display"),
                                                    cx,
                                                ),
                                                Err(e) => this.toast_err(format!("{}", e), cx),
                                            }
                                        });
                                    })
                                    .detach();
                                }),
                            ))
                        }),
                )
        });

        card(cx)
            .child(
                v_flex()
                    .w_full()
                    .child(
                        div()
                            .px_4()
                            .pt_3()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(tr(
                                lang,
                                "点击下方显示器编号选中要配置的屏幕，多屏时可调整相对排列位置并点击「应用排列」",
                                "點擊下方顯示器編號選取要設定的螢幕，多螢幕時可調整相對排列位置並點擊「套用排列」",
                                "Click a display tile below to select it; use arrows to rearrange multi-monitor positions and click Apply",
                            )),
                    )
                    .child(canvas_box)
                    .when_some(sel_info_bar, |v, bar| v.child(bar)),
            )
    };

    let cur_res_label = selected_disp
        .as_ref()
        .map(|d| format!("{} × {}", d.width, d.height))
        .unwrap_or_else(|| tr(lang, "正在读取...", "正在讀取...", "Reading...").into());
    let cur_hz_label = selected_disp
        .as_ref()
        .map(|d| format!("{} Hz", d.refresh_hz))
        .unwrap_or_else(|| "60 Hz".into());
    let sel_dev_for_hdr = selected_disp
        .as_ref()
        .map(|d| d.device_name.clone())
        .unwrap_or_default();

    v_flex()
        .w_full()
        .child(section_title(
            tr(lang, "显示器排列与选择", "顯示器排列與選取", "Display arrangement & selection"),
            cx,
        ))
        .child(displays_section)
        .child(section_title(
            tr(lang, "缩放与分辨率", "縮放與解析度", "Scale & resolution"),
            cx,
        ))
        .child(
            card(cx)
                .child(setting_row(
                    tr(lang, "显示器分辨率", "顯示器解析度", "Display resolution"),
                    tr(
                        lang,
                        "选择适合当前屏幕的显示分辨率并立即生效",
                        "選擇適合目前螢幕的顯示解析度並立即生效",
                        "Choose a display resolution for your screen",
                    ),
                    dropdown_trigger(
                        "sys-res-dd",
                        cur_res_label,
                        DROPDOWN_W,
                        cx,
                        cx.listener(|this, _, window, cx| {
                            this.open_resolution_picker(window, cx);
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "屏幕刷新率", "螢幕重新整理頻率", "Refresh rate"),
                    tr(
                        lang,
                        "更高的刷新率可提供更顺滑的画面与滚动体验",
                        "更高的重新整理頻率可提供更順暢的畫面與捲動體驗",
                        "A higher refresh rate gives smoother motion and scrolling",
                    ),
                    dropdown_trigger(
                        "sys-hz-dd",
                        cur_hz_label,
                        DROPDOWN_W,
                        cx,
                        cx.listener(|this, _, window, cx| {
                            this.open_refresh_picker(window, cx);
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "显示缩放比例（默认预设）", "顯示縮放比例（預設值）", "Display scale (Preset)"),
                    if app.display_adv.is_custom_dpi {
                        tr_owned(
                            lang,
                            format!("当前已启用自定义全局缩放 ({}%)；选择预设或清除自定义缩放可切换回分屏预设比例", app.display_adv.dpi_percent),
                            format!("目前已啟用自訂全域縮放 ({}%)；選擇預設或清除自訂縮放可切回分螢幕預設比例", app.display_adv.dpi_percent),
                            format!("Custom global scaling ({}%) is active; pick a preset or reset below", app.display_adv.dpi_percent),
                        )
                    } else {
                        tr(
                            lang,
                            "更改文本、应用和其他项目的大小（100%–250% 实时生效）",
                            "變更文字、應用程式與其他項目的大小（100%–250% 即時生效）",
                            "Change the size of text, apps, and other items (100%–250%)",
                        )
                        .to_string()
                    },
                    dropdown_trigger(
                        "sys-dpi-dd",
                        format!("{}%", app.display_adv.dpi_percent),
                        DROPDOWN_W,
                        cx,
                        cx.listener(|this, _, window, cx| {
                            this.open_dpi_scale_picker(window, cx);
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "自定义缩放比例 (100%–500%)", "自訂縮放比例 (100%–500%)", "Custom DPI scaling (100%–500%)"),
                    tr(
                        lang,
                        "输入任意自定义百分比（如 115、135）并应用；注销重新登录后对全部应用生效",
                        "輸入任意自訂百分比（如 115、135）並套用；登出重新登入後對全部應用程式生效",
                        "Enter any custom percentage (e.g. 115, 135); sign out and back in to fully apply",
                    ),
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(crate::ui::styled_input(&app.custom_dpi_input, Some(110.0), None, false, cx))
                        .child(crate::ui::primary_action_button(
                            "sys-dpi-custom-apply",
                            tr(lang, "应用自定义", "套用自訂", "Apply Custom"),
                            Some(IconName::Check),
                            cx,
                            cx.listener(|this, _, _, cx| {
                                let raw = this.custom_dpi_input.read(cx).value().to_string();
                                let clean: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
                                let Ok(pct) = clean.parse::<u32>() else {
                                    let l = this.lang();
                                    this.toast_err(tr(l, "请输入 100–500 之间的数字", "請輸入 100–500 之間的數字", "Enter a number between 100 and 500"), cx);
                                    return;
                                };
                                cx.spawn(async move |this, cx| {
                                    let res = cx
                                        .background_executor()
                                        .spawn(async move { system_full::set_custom_dpi_scale_percent(pct) })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        let l = this.lang();
                                        match res {
                                            Ok(()) => {
                                                this.display_adv.dpi_percent = pct;
                                                this.display_adv.is_custom_dpi = true;
                                                this.toast_ok(
                                                    tr_owned(
                                                        l,
                                                        format!("已设置自定义缩放为 {}%（注销并重新登录后全面生效）", pct),
                                                        format!("已設定自訂縮放為 {}%（登出並重新登入後全面生效）", pct),
                                                        format!("Custom scaling set to {}% (sign out & back in to apply)", pct),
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
                        ))
                        .when(app.display_adv.is_custom_dpi, |row| {
                            row.child(subtle_action_button(
                                "sys-dpi-custom-reset",
                                tr(lang, "关闭自定义", "關閉自訂", "Turn off custom"),
                                None,
                                cx,
                                cx.listener(|_this, _, _, cx| {
                                    cx.spawn(async move |this, cx| {
                                        let res = cx
                                            .background_executor()
                                            .spawn(async { system_full::clear_custom_dpi_scale() })
                                            .await;
                                        let _ = this.update(cx, |this, cx| {
                                            let l = this.lang();
                                            match res {
                                                Ok(()) => {
                                                    this.display_adv.is_custom_dpi = false;
                                                    this.toast_ok(
                                                        tr(l, "已关闭自定义缩放（注销后恢复默认分屏缩放）", "已關閉自訂縮放（登出後恢復預設分螢幕縮放）", "Custom scaling turned off (sign out to restore preset)"),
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
                        }),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "屏幕方向", "顯示方向", "Display orientation"),
                    tr(
                        lang,
                        "切换横向、纵向或翻转显示方向",
                        "切換橫向、直向或翻轉顯示方向",
                        "Switch between Landscape, Portrait, or Flipped orientation",
                    ),
                    dropdown_trigger(
                        "sys-ori-dd",
                        match app.display_adv.orientation {
                            1 => tr(lang, "纵向 (90°)", "直向 (90°)", "Portrait (90°)"),
                            2 => tr(lang, "横向（翻转）", "橫向（翻轉）", "Landscape (flipped)"),
                            3 => tr(lang, "纵向（翻转）", "直向（翻轉）", "Portrait (flipped)"),
                            _ => tr(lang, "横向 (0°)", "橫向 (0°)", "Landscape (0°)"),
                        },
                        DROPDOWN_W,
                        cx,
                        cx.listener(|this, _, window, cx| {
                            this.open_orientation_picker(window, cx);
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "多显示器模式", "多顯示器模式", "Multiple displays layout"),
                    tr(
                        lang,
                        "自动识别并记忆当前投影模式，一键切换扩展、复制、仅屏幕 1 或仅屏幕 2 输出",
                        "自動偵測並記憶目前投影模式，一鍵切換延伸、同步、僅顯示器 1 或僅顯示器 2 輸出",
                        "Displays active projection mode; switch between Extend, Duplicate, PC screen only, or Second screen only",
                    ),
                    dropdown_trigger(
                        "sys-topo-dd",
                        match app.display_topology.as_str() {
                            "clone" => tr(lang, "复制这些显示器", "同步顯示這些顯示器", "Duplicate these displays"),
                            "internal" => tr(lang, "仅在屏幕 1 上显示", "僅在顯示器 1 上顯示", "PC screen only"),
                            "external" => tr(lang, "仅在屏幕 2 上显示", "僅在顯示器 2 上顯示", "Second screen only"),
                            _ => tr(lang, "扩展这些显示器", "延伸這些顯示器", "Extend these displays"),
                        },
                        DROPDOWN_W,
                        cx,
                        cx.listener(|this, _, window, cx| {
                            this.open_topology_picker(window, cx);
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(switch_row(
                    "sys-hdr-sw",
                    tr(lang, "使用 HDR", "使用 HDR", "Use HDR"),
                    if app.display_adv.hdr_supported {
                        tr(
                            lang,
                            "当前显示器支持高动态范围（HDR），开启后呈现更宽广色域与亮度层次",
                            "目前顯示器支援高動態範圍（HDR），開啟後呈現更寬廣色域與亮度層次",
                            "HDR supported on this display — enable for wider dynamic range",
                        )
                    } else {
                        tr(
                            lang,
                            "当前主显示器未报告 HDR 硬件支持（开启可能无效）",
                            "目前主顯示器未回報 HDR 硬體支援（開啟可能無效）",
                            "Primary display did not report HDR support",
                        )
                    },
                    app.display_adv.hdr_enabled,
                    true,
                    cx,
                    cx.listener(move |this, checked: &bool, _, cx| {
                        let v = *checked;
                        let prev = this.display_adv.hdr_enabled;
                        let dev = sel_dev_for_hdr.clone();
                        this.display_adv.hdr_enabled = v;
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move { system_full::set_hdr_enabled_for(&dev, v) })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                match res {
                                    Ok(()) => this.toast_ok(
                                        if v {
                                            tr(l, "已开启 HDR", "已開啟 HDR", "HDR enabled")
                                        } else {
                                            tr(l, "已关闭 HDR", "已關閉 HDR", "HDR disabled")
                                        },
                                        cx,
                                    ),
                                    Err(e) => {
                                        this.display_adv.hdr_enabled = prev;
                                        this.toast_err(format!("{}", e), cx);
                                    }
                                }
                            });
                        })
                        .detach();
                    }),
                )),
        )
        .child(section_title(
            tr(lang, "亮度与夜间模式", "亮度與夜間光線", "Brightness & Night light"),
            cx,
        ))
        .child(
            card(cx)
                .child(switch_row(
                    "sys-nl-sw",
                    tr(lang, "夜间模式", "夜間光線", "Night light"),
                    tr(
                        lang,
                        "降低屏幕蓝光输出，缓解夜间长时间使用时的眼部疲劳",
                        "降低螢幕藍光輸出，減緩夜間長時間使用時的眼部疲勞",
                        "Display warmer colors to reduce blue light and eye strain at night",
                    ),
                    app.night_light_on,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        this.toggle_night_light(*checked, cx);
                    }),
                ))
                .child(setting_row(
                    tr_owned(
                        lang,
                        format!("夜间色温强度（{}%）", app.night_light_strength),
                        format!("夜間色溫強度（{}%）", app.night_light_strength),
                        format!("Night light strength ({}%)", app.night_light_strength),
                    ),
                    tr(
                        lang,
                        "拖动滑块实时调节暖色滤镜强度",
                        "拖曳滑桿即時調整暖色濾鏡強度",
                        "Drag the slider to adjust warm color temperature in real time",
                    ),
                    div().w(px(SLIDER_W)).child(Slider::new(&app.night_light_slider)),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr_owned(
                        lang,
                        format!("内置屏幕亮度（{}%）", app.brightness_percent),
                        format!("內建螢幕亮度（{}%）", app.brightness_percent),
                        format!("Built-in display brightness ({}%)", app.brightness_percent),
                    ),
                    tr(
                        lang,
                        "适用于支持背光控制的笔记本与一体机屏幕",
                        "適用於支援背光控制的筆記型電腦與一體機螢幕",
                        "Works on laptops and all-in-one displays with backlight control",
                    ),
                    div().w(px(SLIDER_W)).child(Slider::new(&app.brightness_slider)),
                    true,
                    cx,
                )),
        )
}

fn render_sound(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
    let lang = app.lang();
    let mut outputs_card = card(cx);
    let olen = app.audio_outputs.len();
    for (i, ep) in app.audio_outputs.iter().enumerate() {
        let id = ep.id.clone();
        let name = ep.name.clone();
        outputs_card = outputs_card.child(setting_row(
            ep.name.clone(),
            if ep.is_default {
                tr(lang, "当前默认播放设备", "目前預設播放裝置", "Current default playback device")
            } else {
                tr(lang, "可用音频输出设备", "可用音訊輸出裝置", "Available audio output device")
            },
            if ep.is_default {
                status_pill(tr(lang, "默认输出", "預設輸出", "Default"), true, cx).into_any_element()
            } else {
                subtle_action_button(
                    SharedString::from(format!("aud-out-{}", i)),
                    tr(lang, "设为默认", "設為預設", "Set default"),
                    None,
                    cx,
                    cx.listener(move |_this, _, _, cx| {
                        let id = id.clone();
                        let nm = name.clone();
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move { audio_ext::set_default_audio_endpoint(&id) })
                                .await;
                            let _ = this.update(cx, |this, cx| match res {
                                Ok(()) => {
                                    let l = this.lang();
                                    this.refresh_audio_sessions(cx);
                                    this.toast_ok(
                                        tr_owned(
                                            l,
                                            format!("默认音频输出已切换为「{}」", nm),
                                            format!("預設音訊輸出已切換為「{}」", nm),
                                            format!("Default audio output set to \"{}\"", nm),
                                        ),
                                        cx,
                                    );
                                }
                                Err(e) => this.toast_err(format!("{}", e), cx),
                            });
                        })
                        .detach();
                    }),
                )
                .into_any_element()
            },
            i + 1 == olen,
            cx,
        ));
    }
    if olen == 0 {
        outputs_card = outputs_card.child(setting_row(
            tr(lang, "未检测到音频输出设备", "未偵測到音訊輸出裝置", "No audio output devices found"),
            "",
            div(),
            true,
            cx,
        ));
    }

    let mut mixer_card = card(cx);
    let slen = app.audio_sessions.len();
    for (i, s) in app.audio_sessions.iter().enumerate() {
        let pid = s.pid;
        let cur_vol = s.volume_percent;
        let cur_mute = s.muted;
        let name = s.name.clone();
        let disp_name = if s.name == "系统声音" {
            tr(lang, "系统声音", "系統音效", "System Sounds").to_string()
        } else {
            s.name.clone()
        };
        let muted_tag = if cur_mute {
            tr(lang, " · 已静音", " · 已靜音", " · Muted")
        } else {
            ""
        };
        mixer_card = mixer_card.child(setting_row(
            format!("{} (PID {})", disp_name, s.pid),
            tr_owned(
                lang,
                format!("当前音量：{}%{}", cur_vol, muted_tag),
                format!("目前音量：{}%{}", cur_vol, muted_tag),
                format!("Volume: {}%{}", cur_vol, muted_tag),
            ),
            h_flex()
                .gap_1()
                .child(subtle_action_button(
                    SharedString::from(format!("mix-dn-{}", i)),
                    "-10%",
                    None,
                    cx,
                    cx.listener(move |this, _, _, cx| {
                        let nv = cur_vol.saturating_sub(10);
                        cx.background_executor()
                            .spawn(async move {
                                let _ = audio_ext::set_app_audio_session(pid, Some(nv), None);
                            })
                            .detach();
                        this.refresh_audio_sessions(cx);
                    }),
                ))
                .child(subtle_action_button(
                    SharedString::from(format!("mix-up-{}", i)),
                    "+10%",
                    None,
                    cx,
                    cx.listener(move |this, _, _, cx| {
                        let nv = (cur_vol + 10).min(100);
                        cx.background_executor()
                            .spawn(async move {
                                let _ = audio_ext::set_app_audio_session(pid, Some(nv), None);
                            })
                            .detach();
                        this.refresh_audio_sessions(cx);
                    }),
                ))
                .child(subtle_action_button(
                    SharedString::from(format!("mix-mt-{}", i)),
                    if cur_mute {
                        tr(lang, "取消静音", "取消靜音", "Unmute")
                    } else {
                        tr(lang, "静音", "靜音", "Mute")
                    },
                    None,
                    cx,
                    cx.listener(move |this, _, _, cx| {
                        let l = this.lang();
                        let nm = name.clone();
                        cx.background_executor()
                            .spawn(async move {
                                let _ = audio_ext::set_app_audio_session(pid, None, Some(!cur_mute));
                            })
                            .detach();
                        this.refresh_audio_sessions(cx);
                        this.toast_ok(
                            tr_owned(
                                l,
                                format!("已切换「{}」静音状态", nm),
                                format!("已切換「{}」靜音狀態", nm),
                                format!("Toggled mute for \"{}\"", nm),
                            ),
                            cx,
                        );
                    }),
                )),
            i + 1 == slen,
            cx,
        ));
    }
    if slen == 0 {
        mixer_card = mixer_card.child(setting_row(
            tr(lang, "当前没有正在播放音频的应用", "目前沒有正在播放音訊的應用程式", "No apps currently playing audio"),
            tr(
                lang,
                "开始播放音频后点击刷新即可单独调节应用音量",
                "開始播放音訊後點擊重新整理即可單獨調整應用程式音量",
                "Click Refresh after audio starts playing to control per-app volume",
            ),
            subtle_action_button(
                "mix-ref",
                tr(lang, "刷新列表", "重新整理", "Refresh"),
                None,
                cx,
                cx.listener(|this, _, _, cx| this.refresh_audio_sessions(cx)),
            ),
            true,
            cx,
        ));
    }

    v_flex()
        .w_full()
        .child(section_title(tr(lang, "主音量", "主音量", "Master volume"), cx))
        .child(
            card(cx)
                .child(setting_row(
                    tr_owned(
                        lang,
                        format!("输出音量（{}%）", app.audio.volume_percent),
                        format!("輸出音量（{}%）", app.audio.volume_percent),
                        format!("Output volume ({}%)", app.audio.volume_percent),
                    ),
                    tr_owned(
                        lang,
                        format!(
                            "共检测到 {} 台输出设备、{} 台输入设备",
                            app.audio_outputs.len(),
                            app.audio_inputs.len()
                        ),
                        format!(
                            "共偵測到 {} 台輸出裝置、{} 台輸入裝置",
                            app.audio_outputs.len(),
                            app.audio_inputs.len()
                        ),
                        format!(
                            "Detected {} output device(s), {} input device(s)",
                            app.audio_outputs.len(),
                            app.audio_inputs.len()
                        ),
                    ),
                    div().w(px(SLIDER_W)).child(Slider::new(&app.volume_slider)),
                    false,
                    cx,
                ))
                .child(switch_row(
                    "sys-mute",
                    tr(lang, "系统静音", "系統靜音", "Mute system"),
                    tr(
                        lang,
                        "静音当前默认音频输出设备",
                        "靜音目前預設音訊輸出裝置",
                        "Mute the default audio output device",
                    ),
                    app.audio.muted,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        let l = this.lang();
                        this.audio.muted = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = system::set_master_mute(v);
                            })
                            .detach();
                        this.toast_ok(
                            if v {
                                tr(l, "已开启系统静音", "已開啟系統靜音", "System muted")
                            } else {
                                tr(l, "已取消静音", "已取消靜音", "System unmuted")
                            },
                            cx,
                        );
                    }),
                )),
        )
        .child(section_title(tr(lang, "输出设备", "輸出裝置", "Output devices"), cx))
        .child(outputs_card)
        .child(section_title(tr(lang, "输入设备与麦克风", "輸入裝置與麥克風", "Input devices & Microphone"), cx))
        .child({
            let mut in_card = card(cx)
                .child(setting_row(
                    tr_owned(
                        lang,
                        format!("麦克风输入音量（{}%）", app.sound_extras.input_volume_percent),
                        format!("麥克風輸入音量（{}%）", app.sound_extras.input_volume_percent),
                        format!("Microphone volume ({}%)", app.sound_extras.input_volume_percent),
                    ),
                    tr(lang, "调节当前默认麦克风采集增益", "調整目前預設麥克風擷取增益", "Adjust default microphone recording level"),
                    div().w(px(SLIDER_W)).child(Slider::new(&app.mic_volume_slider)),
                    false,
                    cx,
                ))
                .child(switch_row(
                    "sys-mic-mute",
                    tr(lang, "麦克风静音", "麥克風靜音", "Mute microphone"),
                    tr(lang, "一键静音当前默认音频输入设备", "一鍵靜音目前預設音訊輸入裝置", "Mute the default audio input device"),
                    app.sound_extras.input_muted,
                    app.audio_inputs.is_empty(),
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        let l = this.lang();
                        this.sound_extras.input_muted = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = system_full::set_input_master_mute(v);
                            })
                            .detach();
                        this.toast_ok(
                            if v {
                                tr(l, "麦克风已静音", "麥克風已靜音", "Microphone muted")
                            } else {
                                tr(l, "已取消麦克风静音", "已取消麥克風靜音", "Microphone unmuted")
                            },
                            cx,
                        );
                    }),
                ));
            let ilen = app.audio_inputs.len();
            for (i, ep) in app.audio_inputs.iter().enumerate() {
                let id = ep.id.clone();
                let nm = ep.name.clone();
                in_card = in_card.child(setting_row(
                    ep.name.clone(),
                    if ep.is_default {
                        tr(lang, "当前默认输入设备", "目前預設輸入裝置", "Current default input device")
                    } else {
                        tr(lang, "可用麦克风设备", "可用麥克風裝置", "Available input device")
                    },
                    if ep.is_default {
                        status_pill(tr(lang, "默认输入", "預設輸入", "Default"), true, cx).into_any_element()
                    } else {
                        subtle_action_button(
                            SharedString::from(format!("aud-in-{}", i)),
                            tr(lang, "设为默认", "設為預設", "Set default"),
                            None,
                            cx,
                            cx.listener(move |_this, _, _, cx| {
                                let id = id.clone();
                                let nm = nm.clone();
                                cx.spawn(async move |this, cx| {
                                    let res = cx
                                        .background_executor()
                                        .spawn(async move { audio_ext::set_default_audio_endpoint(&id) })
                                        .await;
                                    let _ = this.update(cx, |this, cx| match res {
                                        Ok(()) => {
                                            let l = this.lang();
                                            this.refresh_audio_sessions(cx);
                                            this.toast_ok(
                                                tr_owned(
                                                    l,
                                                    format!("默认麦克风已切换为「{}」", nm),
                                                    format!("預設麥克風已切換為「{}」", nm),
                                                    format!("Default microphone set to \"{}\"", nm),
                                                ),
                                                cx,
                                            );
                                        }
                                        Err(e) => this.toast_err(format!("{}", e), cx),
                                    });
                                })
                                .detach();
                            }),
                        )
                        .into_any_element()
                    },
                    i + 1 == ilen,
                    cx,
                ));
            }
            in_card
        })
        .child(section_title(tr(lang, "空间音效与系统提示音", "空間音效與系統提示音", "Spatial sound & system scheme"), cx))
        .child(
            card(cx)
                .child(switch_row(
                    "sys-sonic",
                    tr(lang, "Windows Sonic 空间音效", "Windows Sonic 空間音效", "Windows Sonic spatial sound"),
                    tr(lang, "为耳机与扬声器启用虚拟环绕立体声场", "為耳機與喇叭啟用虛擬環繞立體聲場", "Enable virtual surround sound for headphones"),
                    app.sound_extras.spatial_sonic_enabled,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        let l = this.lang();
                        this.sound_extras.spatial_sonic_enabled = v;
                        cx.background_executor().spawn(async move { let _ = system_full::set_spatial_sonic(v); }).detach();
                        this.toast_ok(tr(l, "已更新空间音效设置", "已更新空間音效設定", "Spatial sound updated"), cx);
                    }),
                ))
                .child(switch_row(
                    "sys-aud-enh",
                    tr(lang, "音频增强处理", "音訊增強處理", "Audio enhancements"),
                    tr(lang, "允许声卡驱动启用均衡器与降噪等音频后处理效果", "允許音效卡驅動啟用等化器與降噪等後處理效果", "Allow audio driver enhancements and EQ processing"),
                    app.sound_extras.audio_enhancements_enabled,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        let l = this.lang();
                        this.sound_extras.audio_enhancements_enabled = v;
                        cx.background_executor().spawn(async move { let _ = system_full::set_audio_enhancements(v); }).detach();
                        this.toast_ok(tr(l, "已更新音频增强设置", "已更新音訊增強設定", "Audio enhancements updated"), cx);
                    }),
                ))
                .child(switch_row(
                    "sys-no-sounds",
                    tr(lang, "关闭系统提示音方案（无声）", "關閉系統提示音方案（無聲）", "Disable Windows system sounds"),
                    tr(lang, "切换 Windows 声音方案为「无声」，消除弹窗与提示叮咚声", "切換 Windows 音效方案為「無聲」，消除提示音", "Switch Windows sound scheme to No Sounds"),
                    app.sound_extras.sound_scheme.eq_ignore_ascii_case(".None"),
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        let l = this.lang();
                        this.sound_extras.sound_scheme = if v { ".None".into() } else { ".Default".into() };
                        cx.background_executor().spawn(async move { let _ = system_full::set_sound_scheme(v); }).detach();
                        this.toast_ok(tr(l, "已更新系统声音方案", "已更新系統音效方案", "System sound scheme updated"), cx);
                    }),
                )),
        )
        .child(section_title(tr(lang, "应用音量合成器", "應用程式音量混音程式", "Volume mixer"), cx))
        .child(mixer_card)
}

fn power_plan_desc(lang: ResolvedLang, name: &str, guid_str: &str, active: bool) -> &'static str {
    if active {
        return tr(lang, "当前正在使用的电源计划", "目前正在使用的電源計畫", "Currently active power plan");
    }
    let g = guid_str.to_lowercase();
    if g.starts_with("381b4222") || name.contains("平衡") || name.to_lowercase().contains("balanced") {
        tr(lang, "自动平衡性能与能耗（推荐）", "自動平衡效能與能耗（建議）", "Balances performance with energy consumption (Recommended)")
    } else if g.starts_with("8c5e7fda") || name.contains("高性能") || name.to_lowercase().contains("high") {
        tr(lang, "优先发挥处理器性能，能耗略高", "優先發揮處理器效能，能耗略高", "Favors performance, may use more energy")
    } else if g.starts_with("a1841308") || name.contains("节能") || name.to_lowercase().contains("saver") {
        tr(lang, "降低系统功耗以延长电池续航", "降低系統功耗以延長電池續航", "Saves energy by reducing performance where possible")
    } else if g.starts_with("e9a42b02") || name.contains("卓越") || name.to_lowercase().contains("ultimate") {
        tr(lang, "面向工作站场景的极致响应模式", "面向工作站場景的極致回應模式", "Maximum responsiveness for workstation workloads")
    } else {
        tr(lang, "自定义系统电源方案", "自訂系統電源方案", "Custom Windows power plan")
    }
}

fn format_timeout_label(lang: ResolvedLang, mins: u32) -> String {
    match mins {
        0 => tr(lang, "从不", "永不", "Never").into(),
        m if m >= 60 && m % 60 == 0 => {
            let h = m / 60;
            tr_owned(
                lang,
                format!("{} 小时", h),
                format!("{} 小時", h),
                if h == 1 { "1 hour".into() } else { format!("{} hours", h) },
            )
        }
        m => tr_owned(
            lang,
            format!("{} 分钟", m),
            format!("{} 分鐘", m),
            if m == 1 { "1 minute".into() } else { format!("{} minutes", m) },
        ),
    }
}

fn button_action_label(lang: ResolvedLang, act: u32) -> &'static str {
    match act {
        0 => tr(lang, "不采取任何操作", "不進行任何動作", "Do nothing"),
        1 => tr(lang, "睡眠", "睡眠", "Sleep"),
        2 => tr(lang, "休眠", "休眠", "Hibernate"),
        _ => tr(lang, "关机", "關機", "Shut down"),
    }
}

fn render_power(app: &SettingsApp, window: &mut Window, cx: &mut Context<SettingsApp>) -> Div {
    let lang = app.lang();
    let e_pmode = cx.entity().clone();
    let mut power_card = card(cx);
    let len = app.power.plans.len();
    for (i, plan) in app.power.plans.iter().enumerate() {
        let guid = plan.guid;
        let name = plan.name.clone();
        power_card = power_card.child(setting_row(
            plan.name.clone(),
            power_plan_desc(lang, &plan.name, &plan.guid_str, plan.active),
            if plan.active {
                status_pill(tr(lang, "使用中", "使用中", "Active"), true, cx).into_any_element()
            } else {
                subtle_action_button(
                    SharedString::from(format!("pwr-{}", plan.guid_str)),
                    tr(lang, "切换", "切換", "Switch"),
                    None,
                    cx,
                    cx.listener(move |_this, _, _, cx| {
                        let nm = name.clone();
                        cx.spawn(async move |this, cx| {
                            let (res, pwr, to) = cx
                                .background_executor()
                                .spawn(async move {
                                    let r = system::set_active_power_plan(guid);
                                    (r, system::query_power_state(), power_ext::query_power_timeouts())
                                })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                this.power = pwr;
                                this.power_timeouts = to;
                                match res {
                                    Ok(()) => this.toast_ok(
                                        tr_owned(
                                            l,
                                            format!("电源计划已切换为「{}」", nm),
                                            format!("電源計畫已切換為「{}」", nm),
                                            format!("Power plan switched to \"{}\"", nm),
                                        ),
                                        cx,
                                    ),
                                    Err(e) => this.toast_err(format!("{}", e), cx),
                                }
                            });
                        })
                        .detach();
                    }),
                )
                .into_any_element()
            },
            i + 1 == len,
            cx,
        ));
    }

    let disp_label = format_timeout_label(lang, app.power_timeouts.ac_display_mins);
    let slp_label = format_timeout_label(lang, app.power_timeouts.ac_sleep_mins);

    let pwr_src = if app.power.has_battery {
        let pct = app.power.battery_percent.unwrap_or(0);
        if app.power.on_ac_power {
            tr_owned(
                lang,
                format!("已接通电源 · 剩余电量 {}%", pct),
                format!("已接通電源 · 剩餘電量 {}%", pct),
                format!("Plugged in · {}% battery", pct),
            )
        } else {
            tr_owned(
                lang,
                format!("使用电池 · 剩余电量 {}%", pct),
                format!("使用電池 · 剩餘電量 {}%", pct),
                format!("On battery · {}%", pct),
            )
        }
    } else {
        tr(lang, "交流电源供电", "交流電源供電", "AC power").into()
    };

    v_flex()
        .w_full()
        .child(section_title(
            tr_owned(
                lang,
                format!("电源计划（{}）", pwr_src),
                format!("電源計畫（{}）", pwr_src),
                format!("Power plans ({})", pwr_src),
            ),
            cx,
        ))
        .child(power_card)
        .child(section_title(
            tr(lang, "屏幕、睡眠与启动选项", "螢幕、睡眠與啟動選項", "Screen, sleep & startup"),
            cx,
        ))
        .child(
            card(cx)
                .child(setting_row(
                    tr(lang, "关闭屏幕时间", "關閉螢幕時間", "Turn off screen after"),
                    tr(
                        lang,
                        "无操作达到指定时长后自动关闭显示器",
                        "無操作達到指定時長後自動關閉顯示器",
                        "Turn off display automatically after inactivity",
                    ),
                    dropdown_trigger(
                        "pwr-disp-dd",
                        disp_label,
                        DROPDOWN_W,
                        cx,
                        cx.listener(|this, _, window, cx| {
                            this.open_power_timeout_picker(false, window, cx);
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "进入睡眠时间", "進入睡眠時間", "Put device to sleep after"),
                    tr(
                        lang,
                        "无操作达到指定时长后使设备进入睡眠状态",
                        "無操作達到指定時長後使裝置進入睡眠狀態",
                        "Put PC into sleep mode automatically after inactivity",
                    ),
                    dropdown_trigger(
                        "pwr-slp-dd",
                        slp_label,
                        DROPDOWN_W,
                        cx,
                        cx.listener(|this, _, window, cx| {
                            this.open_power_timeout_picker(true, window, cx);
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "电源模式", "電源模式", "Power mode"),
                    tr(
                        lang,
                        "在能效续航与处理器爆发性能之间快速切换",
                        "在能效續航與處理器爆發效能之間快速切換",
                        "Optimize your PC based on energy use and performance",
                    ),
                    segmented_options(
                        "pwr-overlay-mode",
                        &[
                            ("efficiency", tr(lang, "最佳能效", "最佳電源效率", "Best efficiency")),
                            ("balanced", tr(lang, "平衡", "平衡", "Balanced")),
                            ("performance", tr(lang, "最佳性能", "最佳效能", "Best performance")),
                        ],
                        &app.power_extras.power_mode,
                        window,
                        cx,
                        move |val, _, app_cx| {
                            e_pmode.update(app_cx, |this, cx| {
                                this.power_extras.power_mode = val.into();
                                cx.spawn(async move |this, cx| {
                                    let res = cx
                                        .background_executor()
                                        .spawn(async move { system_full::set_power_mode(val) })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        let l = this.lang();
                                        match res {
                                            Ok(()) => this.toast_ok(
                                                tr(l, "电源模式已更新", "電源模式已更新", "Power mode updated"),
                                                cx,
                                            ),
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
                    tr(lang, "合盖操作（笔记本）", "蓋上上蓋時（筆電）", "Lid close action (Laptop)"),
                    tr(lang, "关闭笔记本电脑盖子时执行的操作", "蓋上筆記型電腦上蓋時執行的動作", "Choose what happens when closing the laptop lid"),
                    dropdown_trigger(
                        "pwr-lid-dd",
                        button_action_label(lang, app.power_extras.lid_action),
                        DROPDOWN_W,
                        cx,
                        cx.listener(|this, _, window, cx| {
                            this.open_button_action_picker(true, window, cx);
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "按电源按钮操作", "按下電源按鈕時", "Power button action"),
                    tr(lang, "按下主机或笔记本物理电源键时执行的操作", "按下主機或筆電實體電源鍵時執行的動作", "Choose what pressing the physical power button does"),
                    dropdown_trigger(
                        "pwr-btn-dd",
                        button_action_label(lang, app.power_extras.power_button_action),
                        DROPDOWN_W,
                        cx,
                        cx.listener(|this, _, window, cx| {
                            this.open_button_action_picker(false, window, cx);
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "节电模式自动开启电量", "省電模式自動開啟門檻", "Auto battery saver threshold"),
                    if let Some(mins) = app.power_extras.battery_remaining_mins {
                        tr_owned(
                            lang,
                            format!(
                                "预计剩余续航 {} 小时 {} 分钟 · 节电模式：{}",
                                mins / 60,
                                mins % 60,
                                if app.power_extras.battery_saver_active { "已开启" } else { "关闭" }
                            ),
                            format!(
                                "預計剩餘續航 {} 小時 {} 分鐘 · 省電模式：{}",
                                mins / 60,
                                mins % 60,
                                if app.power_extras.battery_saver_active { "已開啟" } else { "關閉" }
                            ),
                            format!(
                                "Est. remaining {}h {}m · Battery saver: {}",
                                mins / 60,
                                mins % 60,
                                if app.power_extras.battery_saver_active { "ON" } else { "OFF" }
                            ),
                        )
                    } else {
                        tr(
                            lang,
                            "电池电量低于设定百分比时自动启用节电模式",
                            "電池電量低於設定百分比時自動啟用省電模式",
                            "Automatically turn on Battery Saver below this level",
                        )
                        .into()
                    },
                    dropdown_trigger(
                        "pwr-bs-dd",
                        if app.power_extras.battery_saver_threshold == 0 {
                            tr(lang, "从不", "永不", "Never").to_string()
                        } else {
                            format!("{}%", app.power_extras.battery_saver_threshold)
                        },
                        DROPDOWN_W,
                        cx,
                        cx.listener(|this, _, window, cx| {
                            this.open_battery_threshold_picker(window, cx);
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(switch_row(
                    "pwr-fastboot",
                    tr(lang, "快速启动", "快速啟動", "Fast startup"),
                    tr(
                        lang,
                        "关机时保存系统内核状态以加快下次开机速度",
                        "關機時保存系統核心狀態以加快下次開機速度",
                        "Save kernel session on shutdown to boot faster next time",
                    ),
                    app.power_timeouts.fast_startup,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        let l = this.lang();
                        this.power_timeouts.fast_startup = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = power_ext::set_fast_startup(v);
                            })
                            .detach();
                        this.toast_ok(
                            tr(l, "已更新快速启动设置", "已更新快速啟動設定", "Fast startup updated"),
                            cx,
                        );
                    }),
                ))
                .child(switch_row(
                    "pwr-hiber",
                    tr(lang, "系统休眠功能", "系統休眠功能", "Hibernate"),
                    tr(
                        lang,
                        "关闭休眠可释放系统盘中的 hiberfil.sys 空间",
                        "關閉休眠可釋放系統磁碟中的 hiberfil.sys 空間",
                        "Disabling hibernate frees hiberfil.sys space on the system drive",
                    ),
                    app.power_timeouts.hibernate_enabled,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        let l = this.lang();
                        this.power_timeouts.hibernate_enabled = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = power_ext::set_hibernate_enabled(v);
                            })
                            .detach();
                        this.toast_ok(
                            if v {
                                tr(l, "已开启休眠功能", "已開啟休眠功能", "Hibernate enabled")
                            } else {
                                tr(l, "已关闭休眠功能", "已關閉休眠功能", "Hibernate disabled")
                            },
                            cx,
                        );
                    }),
                )),
        )
}

fn render_storage(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
    let lang = app.lang();
    let (_, temp_bytes, temp_files) = &app.temp_stats;
    let temp_bytes = *temp_bytes;
    let temp_files = *temp_files;

    let mut drives_card = card(cx);
    let len = app.drives.len();
    for (i, d) in app.drives.iter().enumerate() {
        let row = v_flex()
            .w_full()
            .px_4()
            .py_3()
            .gap_2()
            .when(i + 1 < len, |el| el.border_b_1().border_color(cx.theme().border))
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(
                        h_flex()
                            .items_center()
                            .gap_2()
                            .child(Icon::new(IconName::HardDrive).small().text_color(cx.theme().primary))
                            .child(
                                div()
                                    .text_sm()
                                    .font_medium()
                                    .text_color(cx.theme().foreground)
                                    .child(tr_owned(
                                        lang,
                                        format!("本地磁盘 ({})", d.letter),
                                        format!("本機磁碟 ({})", d.letter),
                                        format!("Local Disk ({})", d.letter),
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(tr_owned(
                                lang,
                                format!(
                                    "可用 {:.1} GB / 总计 {:.1} GB（已用 {:.0}%）",
                                    d.free_gb, d.total_gb, d.used_percent
                                ),
                                format!(
                                    "可用 {:.1} GB / 總計 {:.1} GB（已用 {:.0}%）",
                                    d.free_gb, d.total_gb, d.used_percent
                                ),
                                format!(
                                    "{:.1} GB free of {:.1} GB ({:.0}% used)",
                                    d.free_gb, d.total_gb, d.used_percent
                                ),
                            )),
                    ),
            )
            .child(progress_bar(d.used_percent, cx));
        drives_card = drives_card.child(row);
    }

    let task_banner = app.storage_task_progress.as_ref().map(|(label, pct)| {
        progress_banner(
            tr(lang, "正在执行磁盘清理", "正在執行磁碟清理", "Running disk cleanup"),
            label.clone(),
            *pct,
            cx,
        )
    });

    v_flex()
        .w_full()
        .when_some(task_banner, |el, b| el.child(b))
        .child(section_title(tr(lang, "驱动器空间", "磁碟機空間", "Drives & storage"), cx))
        .child(drives_card)
        .child(section_title(tr(lang, "存储管理与清理", "儲存空間管理與清理", "Storage management & cleanup"), cx))
        .child(
            card(cx)
                .child(switch_row(
                    "sys-storage-sense",
                    tr(lang, "存储感知", "儲存空間感知器", "Storage Sense"),
                    tr(
                        lang,
                        "磁盘空间不足时自动清理临时文件与过期缓存",
                        "磁碟空間不足時自動清理暫存檔案與過期快取",
                        "Automatically free space by cleaning temporary files when disk is low",
                    ),
                    app.system_extras.storage_sense_enabled,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        let l = this.lang();
                        this.system_extras.storage_sense_enabled = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = accessibility::set_storage_sense(v);
                            })
                            .detach();
                        this.toast_ok(
                            tr(l, "已更新存储感知设置", "已更新儲存空間感知器設定", "Storage Sense updated"),
                            cx,
                        );
                    }),
                ))
                .child(setting_row(
                    tr(lang, "临时文件", "暫存檔案", "Temporary files"),
                    tr_owned(
                        lang,
                        format!("当前共 {} 个文件，占用 {}", temp_files, format_bytes(temp_bytes)),
                        format!("目前共 {} 個檔案，佔用 {}", temp_files, format_bytes(temp_bytes)),
                        format!("{} files using {}", temp_files, format_bytes(temp_bytes)),
                    ),
                    subtle_action_button(
                        "sys-clean-temp",
                        tr(lang, "清理临时文件", "清理暫存檔案", "Clean temp files"),
                        Some(IconName::Trash),
                        cx,
                        cx.listener(|this, _, _, cx| {
                            let l = this.lang();
                            this.storage_task_progress = Some((
                                tr(
                                    l,
                                    "正在扫描并删除临时缓存文件...",
                                    "正在掃描並刪除暫存快取檔案...",
                                    "Scanning and deleting temporary files...",
                                )
                                .into(),
                                45.0,
                            ));
                            cx.notify();
                            cx.spawn(async move |this, cx| {
                                let ((removed, freed), stats, drvs) = cx
                                    .background_executor()
                                    .spawn(async {
                                        let r = system::clean_user_temp();
                                        (r, system::temp_folder_stats(), system::query_drives())
                                    })
                                    .await;
                                let _ = this.update(cx, |this, cx| {
                                    let l = this.lang();
                                    this.storage_task_progress = None;
                                    this.temp_stats = stats;
                                    this.drives = drvs;
                                    this.toast_ok(
                                        tr_owned(
                                            l,
                                            format!("已清理 {} 个文件，释放 {}", removed, format_bytes(freed)),
                                            format!("已清理 {} 個檔案，釋放 {}", removed, format_bytes(freed)),
                                            format!("Removed {} files, freed {}", removed, format_bytes(freed)),
                                        ),
                                        cx,
                                    );
                                });
                            })
                            .detach();
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "新内容默认保存位置", "新內容預設儲存位置", "Default save location"),
                    tr(lang, "选择新下载文档、图片与媒体的默认保存驱动器", "選擇新下載文件、圖片與媒體的預設儲存磁碟機", "Choose default drive for newly saved content"),
                    dropdown_trigger(
                        "sys-save-drv-dd",
                        app.default_save_drive.clone(),
                        DROPDOWN_W,
                        cx,
                        cx.listener(|this, _, window, cx| {
                            this.open_default_save_drive_picker(window, cx);
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "回收站", "資源回收筒", "Recycle Bin"),
                    tr(
                        lang,
                        "静默清空所有驱动器中的回收站项目",
                        "靜默清空所有磁碟機中的資源回收筒項目",
                        "Silently empty Recycle Bin across all drives",
                    ),
                    danger_action_button(
                        "sys-empty-bin",
                        tr(lang, "清空回收站", "清空資源回收筒", "Empty Recycle Bin"),
                        Some(IconName::Trash),
                        cx,
                        cx.listener(|this, _, _, cx| {
                            let l = this.lang();
                            this.storage_task_progress = Some((
                                tr(
                                    l,
                                    "正在检查并清空系统回收站...",
                                    "正在檢查並清空系統資源回收筒...",
                                    "Checking and emptying Recycle Bin...",
                                )
                                .into(),
                                60.0,
                            ));
                            cx.notify();
                            cx.spawn(async move |this, cx| {
                                let (res, drvs) = cx
                                    .background_executor()
                                    .spawn(async {
                                        let r = accessibility::empty_recycle_bin();
                                        (r, system::query_drives())
                                    })
                                    .await;
                                let _ = this.update(cx, |this, cx| {
                                    let l = this.lang();
                                    this.storage_task_progress = None;
                                    this.drives = drvs;
                                    match res {
                                        Ok(RecycleBinOutcome::Emptied) => {
                                            this.toast_ok(
                                                tr(l, "已清空系统回收站", "已清空系統資源回收筒", "Recycle Bin emptied"),
                                                cx,
                                            );
                                        }
                                        Ok(RecycleBinOutcome::AlreadyEmpty) => {
                                            this.toast_ok(
                                                tr(l, "回收站当前为空，无需清理", "資源回收筒目前為空，無需清理", "Recycle Bin is already empty"),
                                                cx,
                                            );
                                        }
                                        Err(e) => this.toast_err(format!("{}", e), cx),
                                    }
                                });
                            })
                            .detach();
                        }),
                    ),
                    true,
                    cx,
                )),
        )
        .child(section_title(
            tr(lang, "存储分类空间明细", "儲存空間分類明細", "Storage breakdown by category"),
            cx,
        ))
        .child({
            let mut c = card(cx).child(setting_row(
                tr(lang, "扫描常用文件夹与回收站占用", "掃描常用資料夾與資源回收筒佔用", "Scan user folders & Recycle Bin usage"),
                tr(lang, "统计桌面、文档、下载、图片、视频、音乐与回收站的实际体积", "統計桌面、文件、下載、圖片、視訊、音樂與資源回收筒的實際大小", "Measure Desktop, Documents, Downloads, Pictures, Videos, Music & Recycle Bin"),
                subtle_action_button(
                    "sys-scan-storage",
                    if app.storage_scanning {
                        tr(lang, "扫描中...", "掃描中...", "Scanning...")
                    } else {
                        tr(lang, "开始扫描", "開始掃描", "Scan Now")
                    },
                    Some(IconName::RefreshCw),
                    cx,
                    cx.listener(|this, _, _, cx| {
                        if this.storage_scanning {
                            return;
                        }
                        this.storage_scanning = true;
                        cx.notify();
                        cx.spawn(async move |this, cx| {
                            let items = cx
                                .background_executor()
                                .spawn(async { system_full::scan_storage_breakdown() })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                this.storage_breakdown = items;
                                this.storage_scanning = false;
                                this.toast_ok(tr(l, "存储分类扫描完成", "儲存分類掃描完成", "Storage scan complete"), cx);
                            });
                        })
                        .detach();
                    }),
                ),
                app.storage_breakdown.is_empty(),
                cx,
            ));
            let blen = app.storage_breakdown.len();
            for (i, item) in app.storage_breakdown.iter().enumerate() {
                let lbl = match item.id {
                    "desktop" => tr(lang, "桌面", "桌面", "Desktop"),
                    "documents" => tr(lang, "文档", "文件", "Documents"),
                    "downloads" => tr(lang, "下载", "下載", "Downloads"),
                    "pictures" => tr(lang, "图片", "圖片", "Pictures"),
                    "videos" => tr(lang, "视频", "視訊", "Videos"),
                    "music" => tr(lang, "音乐", "音樂", "Music"),
                    _ => tr(lang, "回收站", "資源回收筒", "Recycle Bin"),
                };
                let open_p = item.path.clone();
                c = c.child(setting_row(
                    lbl,
                    tr_owned(
                        lang,
                        format!("{} · 共 {} 个文件", format_bytes(item.bytes), item.file_count),
                        format!("{} · 共 {} 個檔案", format_bytes(item.bytes), item.file_count),
                        format!("{} · {} item(s)", format_bytes(item.bytes), item.file_count),
                    ),
                    if open_p.is_empty() {
                        status_pill(format_bytes(item.bytes), false, cx).into_any_element()
                    } else {
                        subtle_action_button(
                            SharedString::from(format!("st-open-{}", i)),
                            tr(lang, "打开目录", "開啟目錄", "Open"),
                            Some(IconName::FolderOpen),
                            cx,
                            cx.listener(move |this, _, _, cx| {
                                if let Err(e) = open_folder(&open_p) {
                                    this.toast_err(format!("{}", e), cx);
                                }
                            }),
                        )
                        .into_any_element()
                    },
                    i + 1 == blen,
                    cx,
                ));
            }
            c
        })
}

fn render_extras(app: &SettingsApp, window: &mut Window, cx: &mut Context<SettingsApp>) -> Div {
    let lang = app.lang();
    let ex = &app.system_extras;
    let ns = &app.notif_share;
    let e_fa = cx.entity().clone();
    let e_near = cx.entity().clone();
    let e_proj = cx.entity().clone();
    let fa_str = match ns.focus_assist_mode {
        1 => "1",
        2 => "2",
        _ => "0",
    };
    let near_str = match ns.nearby_sharing_mode {
        1 => "1",
        2 => "2",
        _ => "0",
    };
    let proj_str = match ns.projection_mode {
        1 => "1",
        2 => "2",
        _ => "0",
    };
    v_flex()
        .w_full()
        .child(section_title(
            tr(lang, "通知、多任务与远程连接", "通知、多工與遠端連線", "Notifications, multitasking & remote"),
            cx,
        ))
        .child(
            card(cx)
                .child(switch_row(
                    "sys-notif",
                    tr(lang, "通知横幅", "通知橫幅", "Notifications"),
                    tr(
                        lang,
                        "允许系统与应用在屏幕右下角弹出消息通知",
                        "允許系統與應用程式在螢幕右下角彈出訊息通知",
                        "Allow Windows and apps to show toast notifications",
                    ),
                    ex.notifications_enabled,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        let l = this.lang();
                        this.system_extras.notifications_enabled = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = accessibility::set_notifications_enabled(v);
                            })
                            .detach();
                        this.toast_ok(
                            tr(l, "已更新通知设置", "已更新通知設定", "Notification setting updated"),
                            cx,
                        );
                    }),
                ))
                .child(switch_row(
                    "sys-snap",
                    tr(lang, "贴靠窗口", "貼齊視窗", "Snap windows"),
                    tr(
                        lang,
                        "将窗口拖动至屏幕边缘或悬停最大化按钮时自动分屏排列",
                        "將視窗拖曳至螢幕邊緣或懸停最大化按鈕時自動分割排列",
                        "Automatically arrange windows when dragged to screen edges",
                    ),
                    ex.snap_windows_enabled,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        let l = this.lang();
                        this.system_extras.snap_windows_enabled = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = accessibility::set_snap_windows(v);
                            })
                            .detach();
                        this.toast_ok(
                            tr(l, "已更新贴靠窗口设置", "已更新貼齊視窗設定", "Snap windows updated"),
                            cx,
                        );
                    }),
                ))
                .child(switch_row(
                    "sys-clip-hist",
                    tr(lang, "剪贴板历史记录", "剪貼簿歷程記錄", "Clipboard history"),
                    tr(
                        lang,
                        "保存多条复制的文本与图片，按 Win + V 快速调用",
                        "儲存多筆複製的文字與圖片，按 Win + V 快速呼叫",
                        "Save multiple copied items and press Win + V to paste",
                    ),
                    app.advanced.clipboard_history,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        let l = this.lang();
                        this.advanced.clipboard_history = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = advanced::set_clipboard_history(v);
                            })
                            .detach();
                        this.toast_ok(
                            tr(l, "已更新剪贴板历史设置", "已更新剪貼簿歷程設定", "Clipboard history updated"),
                            cx,
                        );
                    }),
                ))
                .child(setting_row(
                    tr(lang, "清除剪贴板数据", "清除剪貼簿資料", "Clear clipboard data"),
                    tr(
                        lang,
                        "立即清空当前系统剪贴板中的全部内容",
                        "立即清空目前系統剪貼簿中的全部內容",
                        "Immediately clear all items from the system clipboard",
                    ),
                    subtle_action_button(
                        "sys-clear-clip",
                        tr(lang, "清除", "清除", "Clear"),
                        None,
                        cx,
                        cx.listener(|this, _, _, cx| {
                            let l = this.lang();
                            match accessibility::empty_system_clipboard() {
                                Ok(()) => this.toast_ok(
                                    tr(l, "已清空系统剪贴板", "已清空系統剪貼簿", "System clipboard cleared"),
                                    cx,
                                ),
                                Err(e) => this.toast_err(format!("{}", e), cx),
                            }
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(switch_row(
                    "sys-rdp",
                    tr(lang, "远程桌面", "遠端桌面", "Remote Desktop"),
                    tr(
                        lang,
                        "允许其他设备通过远程桌面协议连接到此电脑",
                        "允許其他裝置透過遠端桌面通訊協定連線到此電腦",
                        "Allow other devices to connect to this PC via Remote Desktop",
                    ),
                    ex.remote_desktop_enabled,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        let l = this.lang();
                        this.system_extras.remote_desktop_enabled = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = accessibility::set_remote_desktop(v);
                            })
                            .detach();
                        this.toast_ok(
                            tr(l, "已更新远程桌面设置", "已更新遠端桌面設定", "Remote Desktop updated"),
                            cx,
                        );
                    }),
                )),
        )
        .child(section_title(
            tr(lang, "专注助手、就近共享与无线投影", "專注輔助、鄰近分享與無線投影", "Focus Assist, Nearby Sharing & Projection"),
            cx,
        ))
        .child(
            card(cx)
                .child(setting_row(
                    tr(lang, "专注助手 / 勿扰模式", "專注輔助 / 勿擾模式", "Focus Assist / Do Not Disturb"),
                    tr(lang, "控制工作或游戏期间是否拦截系统与应用通知弹窗", "控制工作或遊戲期間是否攔截通知彈窗", "Suppress notifications during focus or full-screen sessions"),
                    segmented_options(
                        "sys-focus-assist",
                        &[
                            ("0", tr(lang, "关闭", "關閉", "Off")),
                            ("1", tr(lang, "仅优先", "僅優先", "Priority")),
                            ("2", tr(lang, "仅闹钟", "僅鬧鐘", "Alarms")),
                        ],
                        fa_str,
                        window,
                        cx,
                        move |val, _, app_cx| {
                            let m = val.parse::<u32>().unwrap_or(0);
                            e_fa.update(app_cx, |this, cx| {
                                let l = this.lang();
                                this.notif_share.focus_assist_mode = m;
                                cx.background_executor().spawn(async move { let _ = system_full::set_focus_assist(m); }).detach();
                                this.toast_ok(tr(l, "已更新专注助手模式", "已更新專注輔助模式", "Focus Assist updated"), cx);
                            });
                        },
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "就近共享 (Nearby Sharing)", "鄰近分享 (Nearby Sharing)", "Nearby Sharing"),
                    tr(lang, "通过 Wi-Fi 与蓝牙向附近的 Windows 设备快速传输文件", "透過 Wi-Fi 與藍牙向附近的 Windows 裝置傳送檔案", "Share files and links with nearby Windows devices"),
                    segmented_options(
                        "sys-nearby",
                        &[
                            ("0", tr(lang, "关闭", "關閉", "Off")),
                            ("1", tr(lang, "我的设备", "我的裝置", "My devices")),
                            ("2", tr(lang, "所有人", "所有人", "Everyone")),
                        ],
                        near_str,
                        window,
                        cx,
                        move |val, _, app_cx| {
                            let m = val.parse::<u32>().unwrap_or(0);
                            e_near.update(app_cx, |this, cx| {
                                let l = this.lang();
                                this.notif_share.nearby_sharing_mode = m;
                                cx.background_executor().spawn(async move { let _ = system_full::set_nearby_sharing(m); }).detach();
                                this.toast_ok(tr(l, "已更新就近共享设置", "已更新鄰近分享設定", "Nearby Sharing updated"), cx);
                            });
                        },
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "投影到此电脑 (Miracast)", "投影到此電腦 (Miracast)", "Projecting to this PC"),
                    tr(lang, "允许其他 Windows 或手机设备无线投屏到当前屏幕", "允許其他裝置無線投影到目前螢幕", "Allow other devices to project wirelessly to this screen"),
                    segmented_options(
                        "sys-proj",
                        &[
                            ("0", tr(lang, "始终关闭", "一律關閉", "Always off")),
                            ("1", tr(lang, "安全网络", "安全網路", "Secure networks")),
                            ("2", tr(lang, "所有位置", "所有位置", "Everywhere")),
                        ],
                        proj_str,
                        window,
                        cx,
                        move |val, _, app_cx| {
                            let m = val.parse::<u32>().unwrap_or(0);
                            e_proj.update(app_cx, |this, cx| {
                                let l = this.lang();
                                this.notif_share.projection_mode = m;
                                cx.background_executor().spawn(async move { let _ = system_full::set_projection_mode(m); }).detach();
                                this.toast_ok(tr(l, "已更新无线投影设置", "已更新無線投影設定", "Projection setting updated"), cx);
                            });
                        },
                    ),
                    true,
                    cx,
                )),
        )
        .when(!ns.app_rules.is_empty(), |col| {
            let mut app_n_card = card(cx);
            let rlen = ns.app_rules.len().min(16);
            for (i, rule) in ns.app_rules.iter().take(rlen).enumerate() {
                let app_id = rule.app_id.clone();
                app_n_card = app_n_card.child(switch_row(
                    SharedString::from(format!("anotif-{}", i)),
                    rule.display_name.clone(),
                    rule.app_id.clone(),
                    rule.enabled,
                    i + 1 == rlen,
                    cx,
                    cx.listener(move |this, checked: &bool, _, cx| {
                        let v = *checked;
                        let id = app_id.clone();
                        let l = this.lang();
                        if let Some(r) = this.notif_share.app_rules.iter_mut().find(|x| x.app_id == id) {
                            r.enabled = v;
                        }
                        cx.background_executor()
                            .spawn(async move { let _ = system_full::set_app_notification_enabled(&id, v); })
                            .detach();
                        this.toast_ok(tr(l, "已更新应用通知权限", "已更新應用程式通知權限", "App notification updated"), cx);
                    }),
                ));
            }
            col.child(section_title(
                tr(lang, "按应用管理通知", "依應用程式管理通知", "Per-app notification settings"),
                cx,
            ))
            .child(app_n_card)
        })
}

fn render_about(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
    let lang = app.lang();
    let sys = &app.sys_info;
    let act = &app.activation;
    v_flex()
        .w_full()
        .child(section_title(
            tr(lang, "设备规格与系统恢复", "裝置規格與系統復原", "Device specifications & recovery"),
            cx,
        ))
        .child(
            card(cx)
                .child(setting_row(
                    tr(lang, "设备名称", "裝置名稱", "Device name"),
                    &sys.computer_name,
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(tr_owned(
                                    lang,
                                    format!("当前用户：{}", sys.user_name),
                                    format!("目前使用者：{}", sys.user_name),
                                    format!("User: {}", sys.user_name),
                                )),
                        )
                        .child(subtle_action_button(
                            "sys-rename-pc",
                            tr(lang, "重命名此电脑", "重新命名此電腦", "Rename PC"),
                            None,
                            cx,
                            cx.listener(|this, _, window, cx| {
                                let cur = this.sys_info.computer_name.clone();
                                this.rename_pc_input.update(cx, |i, cx| {
                                    i.set_value(cur, window, cx);
                                    i.focus(window, cx);
                                });
                                this.show_rename_pc_modal = true;
                                cx.notify();
                            }),
                        )),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "处理器", "處理器", "Processor"),
                    &sys.cpu_name,
                    div(),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "已安装内存", "已安裝記憶體", "Installed RAM"),
                    tr_owned(
                        lang,
                        format!(
                            "{:.1} GB（当前已用 {:.1} GB · {}%）",
                            sys.total_ram_gb, sys.used_ram_gb, sys.ram_load_percent
                        ),
                        format!(
                            "{:.1} GB（目前已用 {:.1} GB · {}%）",
                            sys.total_ram_gb, sys.used_ram_gb, sys.ram_load_percent
                        ),
                        format!(
                            "{:.1} GB ({:.1} GB used · {}%)",
                            sys.total_ram_gb, sys.used_ram_gb, sys.ram_load_percent
                        ),
                    ),
                    div(),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "Windows 规格与激活", "Windows 規格與啟用", "Windows specifications & activation"),
                    {
                        let ch_loc = if let Some(tail) = act.channel.strip_prefix("数字许可证 / 尾号 ") {
                            tr_owned(
                                lang,
                                format!("数字许可证 / 尾号 {}", tail),
                                format!("數位授權 / 尾碼 {}", tail),
                                format!("Digital license / Ending in {}", tail),
                            )
                        } else if act.channel == "数字许可证" {
                            tr(lang, "数字许可证", "數位授權", "Digital license").into()
                        } else if act.channel == "已由 Windows 许可服务管理" {
                            tr(
                                lang,
                                "已由 Windows 许可服务管理",
                                "已由 Windows 授權服務管理",
                                "Managed by Windows Licensing Service",
                            )
                            .into()
                        } else {
                            act.channel.clone()
                        };
                        format!("{} · {} · {}", sys.os_name, sys.os_build, ch_loc)
                    },
                    status_pill(act.edition.clone(), true, cx),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "环境变量", "環境變數", "Environment variables"),
                    tr(lang, "直接查看、新增、编辑或删除当前用户与系统环境变量", "直接檢視、新增、編輯或刪除使用者與系統環境變數", "View, add, edit, or delete User and System environment variables"),
                    subtle_action_button(
                        "sys-open-env",
                        tr(lang, "管理环境变量", "管理環境變數", "Edit Variables"),
                        Some(IconName::Settings),
                        cx,
                        cx.listener(|this, _, _, cx| {
                            this.env_vars_user = system_full::query_env_vars(false);
                            this.env_vars_sys = system_full::query_env_vars(true);
                            this.show_env_modal = true;
                            cx.notify();
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "重置此电脑", "重設此電腦", "Reset this PC"),
                    tr(lang, "启动 Windows 恢复重置向导（可选择保留个人文件或彻底清理）", "啟動 Windows 重設精靈（可選擇保留個人檔案或完全清除）", "Launch Windows Reset wizard (keep personal files or remove everything)"),
                    subtle_action_button(
                        "sys-reset-pc",
                        tr(lang, "初始化电脑", "重設電腦", "Reset PC"),
                        None,
                        cx,
                        cx.listener(|this, _, _, cx| {
                            if let Err(e) = system_full::launch_reset_this_pc() {
                                this.toast_err(format!("{}", e), cx);
                            }
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "高级启动", "進階啟動", "Advanced startup"),
                    tr(
                        lang,
                        "5 秒后重新启动并进入 Windows 恢复环境",
                        "5 秒後重新啟動並進入 Windows 復原環境",
                        "Restart in 5 seconds into the Windows Recovery Environment",
                    ),
                    danger_action_button(
                        "sys-reboot-rec",
                        tr(lang, "立即重启", "立即重新啟動", "Restart now"),
                        Some(IconName::RotateCcw),
                        cx,
                        cx.listener(|this, _, _, cx| {
                            let l = this.lang();
                            match power_ext::reboot_to_advanced_recovery() {
                                Ok(()) => this.toast_ok(
                                    tr(
                                        l,
                                        "系统将在 5 秒后重启进入恢复环境",
                                        "系統將在 5 秒後重啟進入復原環境",
                                        "System will restart into Recovery Environment in 5 seconds",
                                    ),
                                    cx,
                                ),
                                Err(e) => this.toast_err(format!("{}", e), cx),
                            }
                        }),
                    ),
                    true,
                    cx,
                )),
        )
}
