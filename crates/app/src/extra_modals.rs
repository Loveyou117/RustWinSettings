use crate::app::SettingsApp;
use crate::ui::{
    danger_action_button, primary_action_button, segmented_options, styled_input,
    subtle_action_button,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::{
    MAX_COMPUTER_NAME_LEN, MAX_PASSWORD_LEN, tr, tr_owned, validate_computer_name,
    validate_env_var_name, validate_windows_password,
};
use rws_win_api::{system_full, user_media_full};

/// Modal: Rename This PC (Item 14 — NetBIOS 15-char strict validation + SetComputerNameExW)
pub fn render_rename_pc_modal(
    app: &mut SettingsApp,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let lang = app.lang();
    let modal_r = px(app.config.modal_radius_px());
    let cur = app.rename_pc_input.read(cx).value().to_string();
    let cur_len = cur.chars().count();
    let err = if cur.is_empty() {
        None
    } else {
        validate_computer_name(&cur).err()
    };

    div()
        .id("rename-pc-backdrop")
        .absolute()
        .inset_0()
        .bg(gpui_kit::black().opacity(0.52))
        .occlude()
        .flex()
        .items_center()
        .justify_center()
        .p_6()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.show_rename_pc_modal = false;
                cx.notify();
            }),
        )
        .child(
            v_flex()
                .id("rename-pc-modal")
                .w(px(460.0))
                .rounded(modal_r)
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().popover)
                .shadow_2xl()
                .overflow_hidden()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    v_flex()
                        .px_5()
                        .py_4()
                        .border_b_1()
                        .border_color(cx.theme().border)
                        .gap_0p5()
                        .child(
                            div()
                                .text_base()
                                .font_semibold()
                                .text_color(cx.theme().foreground)
                                .child(tr(lang, "重命名此电脑", "重新命名此電腦", "Rename this PC")),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(tr(
                                    lang,
                                    "使用字母、数字和连字符（最多 15 字符），修改后重启电脑生效",
                                    "使用字母、數字與連字號（最多 15 字元），修改後重啟電腦生效",
                                    "Use letters, numbers, and hyphens (max 15 chars); reboot required",
                                )),
                        ),
                )
                .child(
                    v_flex()
                        .p_5()
                        .gap_3()
                        .child(
                            h_flex()
                                .w_full()
                                .justify_between()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_medium()
                                        .text_color(cx.theme().foreground)
                                        .child(tr(lang, "新设备名称", "新裝置名稱", "New device name")),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(if err.is_some() {
                                            cx.theme().danger
                                        } else {
                                            cx.theme().muted_foreground
                                        })
                                        .child(format!("{}/{}", cur_len, MAX_COMPUTER_NAME_LEN)),
                                ),
                        )
                        .child(styled_input(
                            &app.rename_pc_input,
                            None,
                            Some(IconName::Laptop),
                            err.is_some(),
                            cx,
                        ))
                        .when_some(err, |col, m| {
                            col.child(div().text_xs().text_color(cx.theme().danger).child(m))
                        }),
                )
                .child(
                    h_flex()
                        .px_5()
                        .py_3p5()
                        .border_t_1()
                        .border_color(cx.theme().border)
                        .justify_end()
                        .gap_2()
                        .child(subtle_action_button(
                            "rpc-cancel",
                            tr(lang, "取消", "取消", "Cancel"),
                            None,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                this.show_rename_pc_modal = false;
                                cx.notify();
                            }),
                        ))
                        .child(primary_action_button(
                            "rpc-ok",
                            tr(lang, "确认重命名", "確認重新命名", "Rename"),
                            Some(IconName::Check),
                            cx,
                            cx.listener(|this, _, _, cx| {
                                let name = this.rename_pc_input.read(cx).value().to_string();
                                if let Err(msg) = validate_computer_name(&name) {
                                    this.toast_err(msg, cx);
                                    return;
                                }
                                let trimmed = name.trim().to_string();
                                this.show_rename_pc_modal = false;
                                cx.spawn(async move |this, cx| {
                                    let n2 = trimmed.clone();
                                    let res = cx
                                        .background_executor()
                                        .spawn(async move { system_full::rename_computer(&n2) })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        let l = this.lang();
                                        match res {
                                            Ok(()) => {
                                                this.sys_info.computer_name = trimmed.clone();
                                                this.toast_ok(
                                                    tr_owned(
                                                        l,
                                                        format!("计算机名已设为「{}」，重启电脑后生效", trimmed),
                                                        format!("電腦名稱已設為「{}」，重啟電腦後生效", trimmed),
                                                        format!("PC renamed to \"{}\"; restart to take effect", trimmed),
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
                        )),
                ),
        )
        .into_any_element()
}

/// Modal: Native Windows Environment Variables Editor (Item 15)
pub fn render_env_vars_modal(
    app: &mut SettingsApp,
    window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let lang = app.lang();
    let modal_r = px(app.config.modal_radius_px());
    let is_sys = app.env_var_scope_sys;
    let entity = cx.entity().clone();
    let list = if is_sys {
        &app.env_vars_sys
    } else {
        &app.env_vars_user
    };

    div()
        .id("env-modal-backdrop")
        .absolute()
        .inset_0()
        .bg(gpui_kit::black().opacity(0.52))
        .occlude()
        .flex()
        .items_center()
        .justify_center()
        .p_6()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.show_env_modal = false;
                cx.notify();
            }),
        )
        .child(
            v_flex()
                .id("env-modal-card")
                .w(px(680.0))
                .max_h(px(600.0))
                .rounded(modal_r)
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().popover)
                .shadow_2xl()
                .overflow_hidden()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    h_flex()
                        .px_5()
                        .py_3p5()
                        .border_b_1()
                        .border_color(cx.theme().border)
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_base()
                                .font_semibold()
                                .text_color(cx.theme().foreground)
                                .child(tr(lang, "环境变量编辑器", "環境變數編輯器", "Environment Variables Editor")),
                        )
                        .child(segmented_options(
                            "env-scope-seg",
                            &[
                                ("user", tr(lang, "用户变量", "使用者變數", "User")),
                                ("sys", tr(lang, "系统变量", "系統變數", "System")),
                            ],
                            if is_sys { "sys" } else { "user" },
                            window,
                            cx,
                            move |val, _, app_cx| {
                                entity.update(app_cx, |this, cx| {
                                    this.env_var_scope_sys = val == "sys";
                                    cx.notify();
                                });
                            },
                        )),
                )
                .child(
                    h_flex()
                        .px_5()
                        .py_3()
                        .gap_2()
                        .border_b_1()
                        .border_color(cx.theme().border)
                        .items_center()
                        .child(styled_input(&app.env_name_input, Some(170.0), None, false, cx))
                        .child(div().flex_1().child(styled_input(&app.env_val_input, None, None, false, cx)))
                        .child(primary_action_button(
                            "env-save-btn",
                            tr(lang, "新增 / 更新", "新增 / 更新", "Set"),
                            Some(IconName::Save),
                            cx,
                            cx.listener(move |this, _, window, cx| {
                                let nm = this.env_name_input.read(cx).value().to_string();
                                let val = this.env_val_input.read(cx).value().to_string();
                                if let Err(m) = validate_env_var_name(&nm) {
                                    this.toast_err(m, cx);
                                    return;
                                }
                                let sys_scope = this.env_var_scope_sys;
                                let l = this.lang();
                                match system_full::set_env_var(sys_scope, &nm, &val) {
                                    Ok(()) => {
                                        if sys_scope {
                                            this.env_vars_sys = system_full::query_env_vars(true);
                                        } else {
                                            this.env_vars_user = system_full::query_env_vars(false);
                                        }
                                        this.env_name_input.update(cx, |i, cx| i.set_value("", window, cx));
                                        this.env_val_input.update(cx, |i, cx| i.set_value("", window, cx));
                                        this.toast_ok(
                                            tr_owned(
                                                l,
                                                format!("已保存环境变量「{}」", nm.trim()),
                                                format!("已儲存環境變數「{}」", nm.trim()),
                                                format!("Saved environment variable \"{}\"", nm.trim()),
                                            ),
                                            cx,
                                        );
                                    }
                                    Err(e) => this.toast_err(format!("{}", e), cx),
                                }
                            }),
                        )),
                )
                .child(
                    div()
                        .relative()
                        .w_full()
                        .h(px(370.0))
                        .overflow_hidden()
                        .child(
                            v_flex()
                                .id("env-list-scroll")
                                .size_full()
                                .p_3()
                                .gap_1()
                                .overflow_y_scroll()
                                .track_scroll(&app.env_scroll)
                                .children(list.iter().enumerate().map(|(i, (k, v))| {
                                    let k_edit = k.clone();
                                    let v_edit = v.clone();
                                    let k_del = k.clone();
                                    h_flex()
                                        .w_full()
                                        .px_3()
                                        .py_2()
                                        .rounded(cx.theme().radius)
                                        .border_1()
                                        .border_color(cx.theme().border)
                                        .items_center()
                                        .justify_between()
                                        .gap_2()
                                        .child(
                                            v_flex()
                                                .flex_1()
                                                .min_w_0()
                                                .gap_0p5()
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_semibold()
                                                        .text_color(cx.theme().foreground)
                                                        .truncate()
                                                        .child(k.clone()),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(cx.theme().muted_foreground)
                                                        .truncate()
                                                        .child(v.clone()),
                                                ),
                                        )
                                        .child(
                                            h_flex()
                                                .gap_1()
                                                .flex_shrink_0()
                                                .child(subtle_action_button(
                                                    SharedString::from(format!("env-ed-{}", i)),
                                                    tr(lang, "编辑", "編輯", "Edit"),
                                                    None,
                                                    cx,
                                                    cx.listener(move |this, _, window, cx| {
                                                        this.env_name_input.update(cx, |inp, cx| {
                                                            inp.set_value(k_edit.clone(), window, cx);
                                                        });
                                                        this.env_val_input.update(cx, |inp, cx| {
                                                            inp.set_value(v_edit.clone(), window, cx);
                                                        });
                                                        cx.notify();
                                                    }),
                                                ))
                                                .child(danger_action_button(
                                                    SharedString::from(format!("env-rm-{}", i)),
                                                    tr(lang, "删除", "刪除", "Delete"),
                                                    Some(IconName::Trash),
                                                    cx,
                                                    cx.listener(move |this, _, _, cx| {
                                                        let sys_scope = this.env_var_scope_sys;
                                                        let l = this.lang();
                                                        match system_full::delete_env_var(sys_scope, &k_del) {
                                                            Ok(()) => {
                                                                if sys_scope {
                                                                    this.env_vars_sys = system_full::query_env_vars(true);
                                                                } else {
                                                                    this.env_vars_user = system_full::query_env_vars(false);
                                                                }
                                                                this.toast_ok(
                                                                    tr_owned(
                                                                        l,
                                                                        format!("已删除环境变量「{}」", k_del),
                                                                        format!("已刪除環境變數「{}」", k_del),
                                                                        format!("Deleted variable \"{}\"", k_del),
                                                                    ),
                                                                    cx,
                                                                );
                                                            }
                                                            Err(e) => this.toast_err(format!("{}", e), cx),
                                                        }
                                                    }),
                                                )),
                                        )
                                })),
                        )
                        .child(Scrollbar::vertical(&app.env_scroll)),
                )
                .child(
                    h_flex()
                        .px_5()
                        .py_3()
                        .border_t_1()
                        .border_color(cx.theme().border)
                        .justify_end()
                        .child(subtle_action_button(
                            "env-close-btn",
                            tr(lang, "关闭", "關閉", "Close"),
                            None,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                this.show_env_modal = false;
                                cx.notify();
                            }),
                        )),
                ),
        )
        .into_any_element()
}

/// Modal: Change Local User Password (Item 34 — strict 127-char validation)
pub fn render_change_pwd_modal(
    app: &mut SettingsApp,
    username: &str,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let lang = app.lang();
    let modal_r = px(app.config.modal_radius_px());
    let cur = app.change_pwd_input.read(cx).value().to_string();
    let len = cur.chars().count();
    let err = validate_windows_password(&cur).err();
    let uname = username.to_string();

    div()
        .id("chpwd-backdrop")
        .absolute()
        .inset_0()
        .bg(gpui_kit::black().opacity(0.52))
        .occlude()
        .flex()
        .items_center()
        .justify_center()
        .p_6()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.change_pwd_user = None;
                cx.notify();
            }),
        )
        .child(
            v_flex()
                .id("chpwd-modal")
                .w(px(440.0))
                .rounded(modal_r)
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().popover)
                .shadow_2xl()
                .overflow_hidden()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    v_flex()
                        .px_5()
                        .py_4()
                        .border_b_1()
                        .border_color(cx.theme().border)
                        .gap_0p5()
                        .child(
                            div()
                                .text_base()
                                .font_semibold()
                                .text_color(cx.theme().foreground)
                                .child(tr_owned(
                                    lang,
                                    format!("修改密码 · {}", username),
                                    format!("變更密碼 · {}", username),
                                    format!("Change Password · {}", username),
                                )),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(tr(
                                    lang,
                                    "为本地账户设置新的 Windows 登录密码（留空则清除密码）",
                                    "為本機帳戶設定新的 Windows 登入密碼（留空則清除密碼）",
                                    "Set a new Windows sign-in password (leave blank to clear)",
                                )),
                        ),
                )
                .child(
                    v_flex()
                        .p_5()
                        .gap_2()
                        .child(
                            h_flex()
                                .w_full()
                                .justify_between()
                                .child(div().text_xs().font_medium().child(tr(lang, "新密码", "新密碼", "New password")))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(if err.is_some() {
                                            cx.theme().danger
                                        } else {
                                            cx.theme().muted_foreground
                                        })
                                        .child(format!("{}/{}", len, MAX_PASSWORD_LEN)),
                                ),
                        )
                        .child(styled_input(
                            &app.change_pwd_input,
                            None,
                            Some(IconName::Lock),
                            err.is_some(),
                            cx,
                        ))
                        .when_some(err, |col, m| {
                            col.child(div().text_xs().text_color(cx.theme().danger).child(m))
                        }),
                )
                .child(
                    h_flex()
                        .px_5()
                        .py_3p5()
                        .border_t_1()
                        .border_color(cx.theme().border)
                        .justify_end()
                        .gap_2()
                        .child(subtle_action_button(
                            "chpwd-cancel",
                            tr(lang, "取消", "取消", "Cancel"),
                            None,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                this.change_pwd_user = None;
                                cx.notify();
                            }),
                        ))
                        .child(primary_action_button(
                            "chpwd-ok",
                            tr(lang, "保存新密码", "儲存新密碼", "Save Password"),
                            Some(IconName::Check),
                            cx,
                            cx.listener(move |this, _, window, cx| {
                                let pwd = this.change_pwd_input.read(cx).value().to_string();
                                if let Err(m) = validate_windows_password(&pwd) {
                                    this.toast_err(m, cx);
                                    return;
                                }
                                let u = uname.clone();
                                this.change_pwd_user = None;
                                this.change_pwd_input.update(cx, |i, cx| i.set_value("", window, cx));
                                cx.spawn(async move |this, cx| {
                                    let res = cx
                                        .background_executor()
                                        .spawn(async move {
                                            user_media_full::change_local_user_password(&u, &pwd)
                                        })
                                        .await;
                                    let _ = this.update(cx, |this, cx| match res {
                                        Ok(m) => {
                                            this.refresh_hello_detail(cx);
                                            this.toast_ok(m, cx);
                                        }
                                        Err(e) => this.toast_err(format!("{}", e), cx),
                                    });
                                })
                                .detach();
                            }),
                        )),
                ),
        )
        .into_any_element()
}

/// Modal: Interactive WinBio Fingerprint Enrollment Wizard (in-app, zero Windows Settings redirect)
pub fn render_fp_enroll_modal(
    app: &mut SettingsApp,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let Some(st) = app.fp_enroll_modal.clone() else {
        return div().into_any_element();
    };
    let lang = app.lang();
    let modal_r = px(app.config.modal_radius_px());
    let pct = if st.done && st.error.is_none() {
        100.0
    } else {
        ((st.samples as f32) * 16.0).clamp(8.0, 92.0)
    };

    div()
        .id("fp-enroll-backdrop")
        .absolute()
        .inset_0()
        .bg(gpui_kit::black().opacity(0.55))
        .occlude()
        .flex()
        .items_center()
        .justify_center()
        .p_6()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(
            v_flex()
                .id("fp-enroll-modal")
                .w(px(460.0))
                .rounded(modal_r)
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().popover)
                .shadow_2xl()
                .overflow_hidden()
                .child(
                    v_flex()
                        .px_5()
                        .py_4()
                        .border_b_1()
                        .border_color(cx.theme().border)
                        .gap_0p5()
                        .child(
                            div()
                                .text_base()
                                .font_semibold()
                                .text_color(cx.theme().foreground)
                                .child(tr(
                                    lang,
                                    "指纹识别录入向导 (Windows Hello)",
                                    "指紋辨識登錄精靈 (Windows Hello)",
                                    "Fingerprint Enrollment (Windows Hello)",
                                )),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(st.sensor_name.clone()),
                        ),
                )
                .child(
                    v_flex()
                        .p_5()
                        .gap_3()
                        .child(
                            div()
                                .text_sm()
                                .text_color(cx.theme().foreground)
                                .child(st.status_text.clone()),
                        )
                        .child(
                            div()
                                .w_full()
                                .h(px(8.0))
                                .rounded_full()
                                .bg(cx.theme().secondary)
                                .overflow_hidden()
                                .child(
                                    div()
                                        .h_full()
                                        .w(relative(pct / 100.0))
                                        .rounded_full()
                                        .bg(if st.error.is_some() {
                                            cx.theme().danger
                                        } else {
                                            cx.theme().primary
                                        }),
                                ),
                        )
                        .when_some(st.error.clone(), |col, err| {
                            col.child(
                                div()
                                    .p_3()
                                    .rounded(cx.theme().radius)
                                    .bg(cx.theme().danger.opacity(0.10))
                                    .border_1()
                                    .border_color(cx.theme().danger.opacity(0.35))
                                    .text_xs()
                                    .text_color(cx.theme().danger)
                                    .child(err),
                            )
                        }),
                )
                .child(
                    h_flex()
                        .px_5()
                        .py_3p5()
                        .border_t_1()
                        .border_color(cx.theme().border)
                        .justify_end()
                        .child(subtle_action_button(
                            "fp-enroll-close",
                            if st.done {
                                tr(lang, "完成", "完成", "Done")
                            } else {
                                tr(lang, "取消", "取消", "Cancel")
                            },
                            None,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                this.fp_enroll_modal = None;
                                cx.notify();
                            }),
                        )),
                ),
        )
        .into_any_element()
}
