use crate::app::SettingsApp;
use crate::ui::{card, page_header, section_title, setting_row, status_pill, switch_row};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::*;
use rws_win_api::{accounts_time, native_pages};

pub fn render(
    app: &mut SettingsApp,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let mut users_card = card(cx);
    let ulen = app.local_users.len();
    for (i, u) in app.local_users.iter().enumerate() {
        let is_curr = u.name.eq_ignore_ascii_case(&app.sys_info.user_name);
        users_card = users_card.child(setting_row(
            format!("{}{}", u.name, if is_curr { "（当前登录）" } else { "" }),
            format!("权限组：{}", u.role),
            status_pill(if u.enabled { "已启用" } else { "已禁用" }, u.enabled, cx),
            i + 1 == ulen,
            cx,
        ));
    }
    if ulen == 0 {
        users_card = users_card.child(setting_row("正在枚举本机用户账户...", "", div(), true, cx));
    }

    v_flex()
        .w_full()
        .child(page_header(
            "账户",
            "原生查看与创建本地用户、动态锁、一键锁屏与注销会话",
            Some(
                h_flex()
                    .gap_2()
                    .child(
                        Button::new("acc-lock-now")
                            .secondary()
                            .small()
                            .icon(IconName::Lock)
                            .label("立即锁屏")
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Err(e) = native_pages::lock_workstation() {
                                    this.toast_err(format!("{}", e), cx);
                                }
                            })),
                    )
                    .child(
                        Button::new("acc-signout")
                            .danger()
                            .small()
                            .label("注销当前用户")
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Err(e) = native_pages::sign_out_user() {
                                    this.toast_err(format!("{}", e), cx);
                                }
                            })),
                    )
                    .into_any_element(),
            ),
            cx,
        ))
        .child(section_title("本机用户账户 (NetUserEnum)", cx))
        .child(users_card)
        .child(section_title("新建本地账户与登录安全", cx))
        .child(
            card(cx)
                .child(setting_row(
                    "创建新本地用户",
                    "快速新增 Windows 本地账户（无需微软在线账号）",
                    h_flex()
                        .gap_1p5()
                        .child(div().w(px(140.0)).child(Input::new(&app.new_user_name_input).small()))
                        .child(div().w(px(140.0)).child(Input::new(&app.new_user_pwd_input).small()))
                        .child(
                            Button::new("acc-add-user")
                                .primary()
                                .small()
                                .label("创建")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    let u = this.new_user_name_input.read(cx).value().to_string();
                                    let p = this.new_user_pwd_input.read(cx).value().to_string();
                                    cx.spawn_in(window, async move |this, cx| {
                                        let res = cx
                                            .background_executor()
                                            .spawn(async move { native_pages::create_local_user(&u, &p) })
                                            .await;
                                        let users = accounts_time::query_local_users();
                                        let _ = this.update_in(cx, |this, window, cx| {
                                            this.local_users = users;
                                            match res {
                                                Ok(msg) => {
                                                    this.new_user_name_input
                                                        .update(cx, |i, cx| i.set_value("", window, cx));
                                                    this.new_user_pwd_input
                                                        .update(cx, |i, cx| i.set_value("", window, cx));
                                                    this.toast_ok(msg, cx);
                                                }
                                                Err(e) => this.toast_err(format!("{}", e), cx),
                                            }
                                        });
                                    })
                                    .detach();
                                })),
                        ),
                    false,
                    cx,
                ))
                .child(switch_row(
                    "acc-dyn-lock",
                    "动态锁（配对设备离开时自动锁定电脑）",
                    "检测到已配对蓝牙手机远离后自动锁定 Windows",
                    app.dynamic_lock,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.dynamic_lock = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = native_pages::set_dynamic_lock(v);
                            })
                            .detach();
                        this.toast_ok("已更新动态锁设置", cx);
                    }),
                )),
        )
        .into_any_element()
}
