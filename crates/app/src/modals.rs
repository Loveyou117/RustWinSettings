use crate::app::{ActivePicker, ConfirmAction, SettingsApp};
use crate::ui::{
    danger_action_button, primary_action_button, segmented_options, styled_input,
    subtle_action_button,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::component::{ActiveTheme, Icon, Sizable as _, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::{
    MAX_PASSWORD_LEN, MAX_USERNAME_LEN, tr, tr_owned, validate_windows_password,
    validate_windows_username,
};
use rws_win_api::{accounts_time, apps, privacy_update};

/// Root-level searchable floating picker (never clipped by cards or scroll containers).
pub fn render_picker_modal(
    app: &mut SettingsApp,
    picker: &ActivePicker,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let lang = app.lang();
    let modal_r = px(app.config.modal_radius_px());
    let query = app.picker_search_input.read(cx).value().to_string().to_lowercase();
    let searchable = picker.searchable || picker.items.len() > 8;
    let filtered: Vec<_> = picker
        .items
        .iter()
        .filter(|it| {
            query.is_empty()
                || it.label.to_lowercase().contains(&query)
                || it.sublabel.to_lowercase().contains(&query)
                || it.value.to_lowercase().contains(&query)
        })
        .cloned()
        .collect();

    let total_found = filtered.len();
    let current_val = picker.current_value.clone();
    let picker_kind = picker.kind;

    div()
        .id("picker-modal-backdrop")
        .absolute()
        .inset_0()
        .bg(gpui_kit::black().opacity(0.45))
        .occlude()
        .flex()
        .items_center()
        .justify_center()
        .p_6()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.active_picker = None;
                cx.notify();
            }),
        )
        .child(
            v_flex()
                .id("picker-modal-card")
                .w(px(520.0))
                .max_h(px(520.0))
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
                        .px_5()
                        .py_3p5()
                        .border_b_1()
                        .border_color(cx.theme().border)
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_sm()
                                .font_semibold()
                                .text_color(cx.theme().foreground)
                                .child(picker.title.clone()),
                        )
                        .child(
                            h_flex()
                                .id("picker-close-btn")
                                .size(px(26.0))
                                .rounded(cx.theme().radius)
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(|h| h.bg(cx.theme().muted))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, w, cx| {
                                        w.prevent_default();
                                        cx.stop_propagation();
                                        this.active_picker = None;
                                        cx.notify();
                                    }),
                                )
                                .child(
                                    Icon::new(IconName::X)
                                        .xsmall()
                                        .text_color(cx.theme().muted_foreground),
                                ),
                        ),
                )
                .when(searchable, |el| {
                    el.child(
                        h_flex()
                            .px_4()
                            .py_2p5()
                            .gap_2()
                            .items_center()
                            .border_b_1()
                            .border_color(cx.theme().border)
                            .child(
                                Icon::new(IconName::Search)
                                    .xsmall()
                                    .text_color(cx.theme().muted_foreground),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .h(px(34.0))
                                    .flex()
                                    .items_center()
                                    .child(Input::new(&app.picker_search_input).appearance(false)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(format!("{}", total_found)),
                            ),
                    )
                })
                .child(
                    div()
                        .relative()
                        .w_full()
                        .max_h(px(390.0))
                        .overflow_hidden()
                        .child(
                            v_flex()
                                .id("picker-items-scroll")
                                .w_full()
                                .max_h(px(390.0))
                                .p_2()
                                .gap_0p5()
                                .overflow_y_scroll()
                                .track_scroll(&app.picker_scroll)
                                .children(filtered.into_iter().enumerate().map(|(idx, item)| {
                                    let is_sel = item.value == current_val;
                                    let val = item.value.clone();
                                    let lbl = item.label.clone();
                                    h_flex()
                                        .id(SharedString::from(format!("pick-opt-{}", idx)))
                                        .w_full()
                                        .px_3()
                                        .py_2()
                                        .rounded(cx.theme().radius)
                                        .items_center()
                                        .justify_between()
                                        .gap_3()
                                        .cursor_pointer()
                                        .when(is_sel, |d| {
                                            d.bg(cx.theme().primary.opacity(0.14))
                                        })
                                        .when(!is_sel, |d| {
                                            d.hover(|h| h.bg(cx.theme().sidebar_accent))
                                        })
                                        .capture_any_mouse_down(
                                            cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                                                if ev.button == MouseButton::Left {
                                                    window.prevent_default();
                                                    cx.stop_propagation();
                                                    this.active_picker = None;
                                                    this.apply_picker_selection(picker_kind, val.clone(), lbl.clone(), window, cx);
                                                }
                                            }),
                                        )
                                        .child(
                                            v_flex()
                                                .flex_1()
                                                .min_w_0()
                                                .gap_0p5()
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_medium()
                                                        .text_color(if is_sel {
                                                            cx.theme().primary
                                                        } else {
                                                            cx.theme().foreground
                                                        })
                                                        .truncate()
                                                        .child(item.label),
                                                )
                                                .when(!item.sublabel.is_empty(), |col| {
                                                    col.child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(cx.theme().muted_foreground)
                                                            .truncate()
                                                            .child(item.sublabel),
                                                    )
                                                }),
                                        )
                                        .when(is_sel, |row| {
                                            row.child(
                                                Icon::new(IconName::Check)
                                                    .xsmall()
                                                    .text_color(cx.theme().primary),
                                            )
                                        })
                                }))
                                .when(total_found == 0, |col| {
                                    col.child(
                                        div()
                                            .py_6()
                                            .text_center()
                                            .text_xs()
                                            .text_color(cx.theme().muted_foreground)
                                            .child(tr(lang, "未找到匹配选项", "找不到相符項目", "No matching options")),
                                    )
                                }),
                        )
                        .child(Scrollbar::vertical(&app.picker_scroll)),
                ),
        )
        .into_any_element()
}

/// Dedicated modal dialog for creating a new local Windows user account with role selection.
pub fn render_create_user_modal(
    app: &mut SettingsApp,
    window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let lang = app.lang();
    let modal_r = px(app.config.modal_radius_px());
    let is_admin = app.create_user_is_admin;
    let entity = cx.entity().clone();

    let cur_name = app.new_user_name_input.read(cx).value().to_string();
    let cur_pwd = app.new_user_pwd_input.read(cx).value().to_string();
    let existing_names: Vec<String> = app.local_users.iter().map(|u| u.name.clone()).collect();
    let name_len = cur_name.chars().count();
    let pwd_len = cur_pwd.chars().count();
    let name_err = if cur_name.is_empty() {
        None
    } else {
        validate_windows_username(&cur_name, &existing_names).err()
    };
    let pwd_err = validate_windows_password(&cur_pwd).err();

    div()
        .id("create-user-backdrop")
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
                this.show_create_user_modal = false;
                cx.notify();
            }),
        )
        .child(
            v_flex()
                .id("create-user-modal")
                .w(px(460.0))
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
                        .px_5()
                        .py_4()
                        .border_b_1()
                        .border_color(cx.theme().border)
                        .items_center()
                        .justify_between()
                        .child(
                            v_flex()
                                .gap_0p5()
                                .child(
                                    div()
                                        .text_base()
                                        .font_semibold()
                                        .text_color(cx.theme().foreground)
                                        .child(tr(lang, "创建本地用户账户", "建立本機使用者帳戶", "Create Local Account")),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(cx.theme().muted_foreground)
                                        .child(tr(
                                            lang,
                                            "后台静默创建新的 Windows 本地账户，无需绑定在线账号",
                                            "背景靜默建立新的 Windows 本機帳戶，無須綁定線上帳號",
                                            "Create a local Windows account silently without an online account",
                                        )),
                                ),
                        ),
                )
                .child(
                    v_flex()
                        .p_5()
                        .gap_4()
                        .child(
                            v_flex()
                                .gap_1p5()
                                .child(
                                    h_flex()
                                        .w_full()
                                        .items_center()
                                        .justify_between()
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_medium()
                                                .text_color(cx.theme().foreground)
                                                .child(tr(lang, "用户名", "使用者名稱", "Username")),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(if name_err.is_some() {
                                                    cx.theme().danger
                                                } else {
                                                    cx.theme().muted_foreground
                                                })
                                                .child(format!("{}/{}", name_len, MAX_USERNAME_LEN)),
                                        ),
                                )
                                .child(styled_input(
                                    &app.new_user_name_input,
                                    None,
                                    Some(IconName::User),
                                    name_err.is_some(),
                                    cx,
                                ))
                                .when_some(name_err, |col, err_msg| {
                                    col.child(
                                        div()
                                            .text_xs()
                                            .text_color(cx.theme().danger)
                                            .child(err_msg),
                                    )
                                }),
                        )
                        .child(
                            v_flex()
                                .gap_1p5()
                                .child(
                                    h_flex()
                                        .w_full()
                                        .items_center()
                                        .justify_between()
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_medium()
                                                .text_color(cx.theme().foreground)
                                                .child(tr(
                                                    lang,
                                                    "登录密码（留空则无密码登录）",
                                                    "登入密碼（留空則免密碼登入）",
                                                    "Password (leave blank for none)",
                                                )),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(if pwd_err.is_some() {
                                                    cx.theme().danger
                                                } else {
                                                    cx.theme().muted_foreground
                                                })
                                                .child(format!("{}/{}", pwd_len, MAX_PASSWORD_LEN)),
                                        ),
                                )
                                .child(styled_input(
                                    &app.new_user_pwd_input,
                                    None,
                                    Some(IconName::Lock),
                                    pwd_err.is_some(),
                                    cx,
                                ))
                                .when_some(pwd_err, |col, err_msg| {
                                    col.child(
                                        div()
                                            .text_xs()
                                            .text_color(cx.theme().danger)
                                            .child(err_msg),
                                    )
                                }),
                        )
                        .child(
                            h_flex()
                                .w_full()
                                .items_center()
                                .justify_between()
                                .child(
                                    v_flex()
                                        .gap_0p5()
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_medium()
                                                .text_color(cx.theme().foreground)
                                                .child(tr(lang, "账户类型", "帳戶類型", "Account Type")),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(cx.theme().muted_foreground)
                                                .child(if is_admin {
                                                    tr(lang, "管理员拥有系统完全控制权限", "系統管理員擁有完整系統控制權限", "Administrators have full system control")
                                                } else {
                                                    tr(lang, "标准用户适合日常安全使用", "標準使用者適合日常安全使用", "Standard users are recommended for daily use")
                                                }),
                                        ),
                                )
                                .child(segmented_options(
                                    "cu-role",
                                    &[
                                        ("standard", tr(lang, "标准用户", "標準使用者", "Standard")),
                                        ("admin", tr(lang, "管理员", "系統管理員", "Administrator")),
                                    ],
                                    if is_admin { "admin" } else { "standard" },
                                    window,
                                    cx,
                                    move |val, _, app_cx| {
                                        entity.update(app_cx, |this, cx| {
                                            this.create_user_is_admin = val == "admin";
                                            cx.notify();
                                        });
                                    },
                                )),
                        ),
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
                            "cu-cancel",
                            tr(lang, "取消", "取消", "Cancel"),
                            None,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                this.show_create_user_modal = false;
                                cx.notify();
                            }),
                        ))
                        .child(primary_action_button(
                            "cu-submit",
                            tr(lang, "确认创建", "確認建立", "Create"),
                            Some(IconName::User),
                            cx,
                            cx.listener(|this, _, window, cx| {
                                this.submit_create_local_user(window, cx);
                            }),
                        )),
                ),
        )
        .into_any_element()
}

/// Reusable confirmation & action dialog for sensitive operations (Delete User, Missing Uninstaller, Defender, WU).
pub fn render_confirm_modal(
    app: &mut SettingsApp,
    action: &ConfirmAction,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let lang = app.lang();
    let modal_r = px(app.config.modal_radius_px());

    let (title, body, primary_label, secondary_extra) = match action {
        ConfirmAction::DeleteLocalUser(name) => (
            tr(lang, "确认删除本地账户", "確認刪除本機帳戶", "Delete Local Account").to_string(),
            tr_owned(
                lang,
                format!("确定要永久删除本地用户「{}」吗？此操作不可撤销，请确认该账户下重要文件已提前备份。", name),
                format!("確定要永久刪除本機使用者「{}」嗎？此操作無法復原，請確認該帳戶的重要檔案已提前備份。", name),
                format!("Permanently delete local user \"{}\"? This cannot be undone; back up important files first.", name),
            ),
            tr(lang, "确认删除", "確認刪除", "Delete Account").to_string(),
            None,
        ),
        ConfirmAction::MissingUninstaller {
            app_name,
            expected_path,
            ..
        } => (
            tr_owned(
                lang,
                format!("未找到「{}」的卸载程序", app_name),
                format!("找不到「{}」的解除安裝程式", app_name),
                format!("Uninstaller Not Found for \"{}\"", app_name),
            ),
            tr_owned(
                lang,
                format!("系统记录的卸载程序已不存在（{}）。你可以尝试通过 Winget 软件库卸载，或直接从应用列表中清理此无效残留项。", expected_path),
                format!("系統記錄的解除安裝程式已不存在（{}）。您可以嘗試透過 Winget 解除安裝，或直接清理此無效殘留項目。", expected_path),
                format!("The recorded uninstaller no longer exists ({}). Try uninstalling via Winget, or remove this stale entry from the app list.", expected_path),
            ),
            tr(lang, "清理无效残留项", "清理無效殘留項目", "Remove Stale Entry").to_string(),
            Some(tr(lang, "尝试 Winget 卸载", "嘗試 Winget 解除安裝", "Try Winget Uninstall").to_string()),
        ),
        ConfirmAction::PermanentDisableDefender => (
            tr(lang, "确认永久关闭 Windows Defender", "確認永久關閉 Windows Defender", "Permanently Disable Windows Defender").to_string(),
            tr(
                lang,
                "将通过 Windows 官方组策略持久停用实时防护与反病毒监控（不删除系统核心文件，随时可在本页点击「重新启用」完整恢复）。若系统开启了「篡改保护」，请先点击下方按钮在 Windows 安全中心关闭篡改保护后再重启生效。",
                "將透過 Windows 官方群組原則持久停用即時防護與防毒監控（不會刪除系統核心檔案，隨時可在本頁點擊「重新啟用」完整還原）。若系統已開啟「竄改保護」，請先於 Windows 安全性關閉後再重新開機。",
                "Applies official Windows Group Policies to permanently turn off real-time antivirus monitoring (system files stay intact and can be restored anytime). If Tamper Protection is on, disable it in Windows Security first and reboot.",
            ).to_string(),
            tr(lang, "确认永久关闭", "確認永久關閉", "Disable Permanently").to_string(),
            Some(tr(lang, "打开安全中心关闭篡改保护", "開啟安全性關閉竄改保護", "Open Windows Security").to_string()),
        ),
        ConfirmAction::PermanentDisableWindowsUpdate => (
            tr(lang, "确认永久禁用 Windows 更新", "確認永久停用 Windows Update", "Permanently Disable Windows Update").to_string(),
            tr(
                lang,
                "将写入组策略禁用自动更新并停止系统更新服务（wuauserv / UsoSvc）。系统将不再自动下载更新或重启；随时可回到本页点击「一键恢复更新」重新启用。",
                "將寫入群組原則停用自動更新並停止系統更新服務（wuauserv / UsoSvc）。系統將不再自動下載更新或重新開機；隨時可回到本頁一鍵還原。",
                "Applies Group Policies and stops Windows Update services (wuauserv / UsoSvc) to prevent automatic downloads and restarts. You can re-enable updates anytime from this page.",
            ).to_string(),
            tr(lang, "确认永久禁用", "確認永久停用", "Disable Permanently").to_string(),
            None,
        ),
    };

    let act_primary = action.clone();
    let act_extra = action.clone();

    div()
        .id("confirm-modal-backdrop")
        .absolute()
        .inset_0()
        .bg(gpui_kit::black().opacity(0.54))
        .occlude()
        .flex()
        .items_center()
        .justify_center()
        .p_6()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.confirm_action = None;
                cx.notify();
            }),
        )
        .child(
            v_flex()
                .id("confirm-modal-card")
                .w(px(500.0))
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
                        .px_5()
                        .py_4()
                        .gap_3()
                        .items_center()
                        .border_b_1()
                        .border_color(cx.theme().border)
                        .child(
                            div()
                                .size(px(32.0))
                                .rounded(cx.theme().radius)
                                .bg(cx.theme().danger.opacity(0.14))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(Icon::new(IconName::Shield).small().text_color(cx.theme().danger)),
                        )
                        .child(
                            div()
                                .text_base()
                                .font_semibold()
                                .text_color(cx.theme().foreground)
                                .child(title),
                        ),
                )
                .child(
                    div()
                        .p_5()
                        .text_xs()
                        .line_height(relative(1.65))
                        .text_color(cx.theme().muted_foreground)
                        .child(body),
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
                            "cfm-cancel",
                            tr(lang, "取消", "取消", "Cancel"),
                            None,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                this.confirm_action = None;
                                cx.notify();
                            }),
                        ))
                        .when_some(secondary_extra, |row, lbl| {
                            let a = act_extra.clone();
                            row.child(subtle_action_button(
                                "cfm-extra",
                                lbl,
                                None,
                                cx,
                                cx.listener(move |this, _, _, cx| {
                                    this.confirm_action = None;
                                    match &a {
                                        ConfirmAction::MissingUninstaller { app_name, .. } => {
                                            let nm = app_name.clone();
                                            let l = this.lang();
                                            this.uninstall_progress = Some((
                                                tr_owned(
                                                    l,
                                                    format!("正在通过 Winget 卸载「{}」", nm),
                                                    format!("正在透過 Winget 解除安裝「{}」", nm),
                                                    format!("Uninstalling \"{}\" via Winget", nm),
                                                ),
                                                tr(
                                                    l,
                                                    "正在后台静默执行 Winget 卸载流程，请稍候...",
                                                    "正在背景靜默執行 Winget 解除安裝流程，請稍候...",
                                                    "Running Winget uninstall silently in background...",
                                                ).into(),
                                                30.0,
                                            ));
                                            cx.notify();
                                            cx.spawn(async move |this, cx| {
                                                let nm_bg = nm.clone();
                                                let res = cx
                                                    .background_executor()
                                                    .spawn(async move { apps::winget_uninstall_app(&nm_bg) })
                                                    .await;
                                                let _ = this.update(cx, |this, cx| {
                                                    let l = this.lang();
                                                    this.uninstall_progress = Some((
                                                        tr_owned(
                                                            l,
                                                            format!("正在卸载「{}」", nm),
                                                            format!("正在解除安裝「{}」", nm),
                                                            format!("Uninstalling \"{}\"", nm),
                                                        ),
                                                        tr(
                                                            l,
                                                            "卸载完成，正在刷新已安装应用列表...",
                                                            "解除安裝完成，正在重新整理應用程式清單...",
                                                            "Uninstall finished, refreshing installed apps...",
                                                        ).into(),
                                                        85.0,
                                                    ));
                                                    cx.notify();
                                                });
                                                let list = cx
                                                    .background_executor()
                                                    .spawn(async { apps::query_installed_apps() })
                                                    .await;
                                                let _ = this.update(cx, |this, cx| {
                                                    this.uninstall_progress = None;
                                                    this.installed_apps = list;
                                                    match res {
                                                        Ok(m) => this.toast_ok(m, cx),
                                                        Err(e) => this.toast_err(format!("{}", e), cx),
                                                    }
                                                });
                                            })
                                            .detach();
                                        }
                                        ConfirmAction::PermanentDisableDefender => {
                                            if let Err(e) = privacy_update::open_windows_security_threat_settings() {
                                                this.toast_err(format!("{}", e), cx);
                                            }
                                        }
                                        _ => {}
                                    }
                                    cx.notify();
                                }),
                            ))
                        })
                        .child(danger_action_button(
                            "cfm-ok",
                            primary_label,
                            None,
                            cx,
                            cx.listener(move |this, _, _, cx| {
                                let act = act_primary.clone();
                                this.confirm_action = None;
                                match act {
                                    ConfirmAction::DeleteLocalUser(name) => {
                                        cx.spawn(async move |this, cx| {
                                            let (res, users) = cx
                                                .background_executor()
                                                .spawn(async move {
                                                    let r = accounts_time::delete_local_user(&name);
                                                    (r, accounts_time::query_local_users())
                                                })
                                                .await;
                                            let _ = this.update(cx, |this, cx| {
                                                this.local_users = users;
                                                match res {
                                                    Ok(m) => this.toast_ok(m, cx),
                                                    Err(e) => this.toast_err(format!("{}", e), cx),
                                                }
                                            });
                                        })
                                        .detach();
                                    }
                                    ConfirmAction::MissingUninstaller {
                                        app_name,
                                        reg_hive_hkcu,
                                        reg_subkey,
                                        ..
                                    } => {
                                        cx.spawn(async move |this, cx| {
                                            let (res, list) = cx
                                                .background_executor()
                                                .spawn(async move {
                                                    let r = apps::remove_stale_uninstall_entry(
                                                        reg_hive_hkcu,
                                                        &reg_subkey,
                                                    );
                                                    (r, apps::query_installed_apps())
                                                })
                                                .await;
                                            let _ = this.update(cx, |this, cx| {
                                                this.installed_apps = list;
                                                match res {
                                                    Ok(()) => {
                                                        let l = this.lang();
                                                        this.toast_ok(
                                                            tr_owned(
                                                                l,
                                                                format!("已清理「{}」的无效卸载残留项", app_name),
                                                                format!("已清理「{}」的無效解除安裝殘留項目", app_name),
                                                                format!("Removed stale uninstall entry for \"{}\"", app_name),
                                                            ),
                                                            cx,
                                                        );
                                                    }
                                                    Err(e) => this.toast_err(format!("{}", e), cx),
                                                }
                                            });
                                        })
                                        .detach();
                                    }
                                    ConfirmAction::PermanentDisableDefender => {
                                        cx.spawn(async move |this, cx| {
                                            let (res, fresh) = cx
                                                .background_executor()
                                                .spawn(async {
                                                    let r = privacy_update::set_defender_permanent_disabled(true);
                                                    (r, privacy_update::query_privacy_security())
                                                })
                                                .await;
                                            let _ = this.update(cx, |this, cx| {
                                                this.privacy = fresh;
                                                match res {
                                                    Ok(m) => this.toast_ok(m, cx),
                                                    Err(e) => this.toast_err(format!("{}", e), cx),
                                                }
                                            });
                                        })
                                        .detach();
                                    }
                                    ConfirmAction::PermanentDisableWindowsUpdate => {
                                        cx.spawn(async move |this, cx| {
                                            let (res, fresh) = cx
                                                .background_executor()
                                                .spawn(async {
                                                    let r = privacy_update::set_windows_update_permanent_disabled(true);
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
                                    }
                                }
                                cx.notify();
                            }),
                        )),
                ),
        )
        .into_any_element()
}
