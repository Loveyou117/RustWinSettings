use crate::app::{ConfirmAction, SettingsApp};
use crate::ui::{
    DROPDOWN_W, card, danger_action_button, dropdown_trigger, loading_box, page_header,
    primary_action_button, progress_banner, section_title, setting_row, status_pill,
    subtle_action_button, switch_row,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::{NavPage, tr, tr_owned};
use rws_win_api::{accounts_time, native_pages, user_media_full};

pub fn render(
    app: &mut SettingsApp,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let lang = app.lang();
    let msa = &app.microsoft_account;

    let users_section = if !app.users_loaded {
        loading_box(
            tr(lang, "正在读取本机用户账户", "正在讀取本機使用者帳戶", "Loading Local Accounts"),
            tr(lang, "枚举当前系统已注册的本地账户...", "正在列舉目前系統的本機帳戶...", "Enumerating local Windows user accounts..."),
            cx,
        )
    } else {
        let mut users_card = card(cx);
        let ulen = app.local_users.len();
        for (i, u) in app.local_users.iter().enumerate() {
            let is_curr = u.name.eq_ignore_ascii_case(&app.sys_info.user_name);
            let uname_en = u.name.clone();
            let uname_pwd = u.name.clone();
            let uname_role = u.name.clone();
            let uname_del = u.name.clone();
            let currently_enabled = u.enabled;
            let currently_admin = u.is_admin;
            let protected = u.is_builtin_protected || is_curr;

            let mut controls = h_flex()
                .items_center()
                .gap_2()
                .child(status_pill(
                    if u.enabled {
                        tr(lang, "已启用", "已啟用", "Enabled")
                    } else {
                        tr(lang, "已禁用", "已停用", "Disabled")
                    },
                    u.enabled,
                    cx,
                ))
                .child(subtle_action_button(
                    SharedString::from(format!("acc-pwd-{}", i)),
                    tr(lang, "改密", "改密", "Password"),
                    Some(IconName::Lock),
                    cx,
                    cx.listener(move |this, _, window, cx| {
                        this.change_pwd_user = Some(uname_pwd.clone());
                        this.change_pwd_input
                            .update(cx, |inp, cx| inp.set_value("", window, cx));
                        this.change_pwd_input.update(cx, |inp, cx| inp.focus(window, cx));
                        cx.notify();
                    }),
                ));

            if !is_curr {
                controls = controls.child(subtle_action_button(
                    SharedString::from(format!("acc-en-{}", i)),
                    if currently_enabled {
                        tr(lang, "停用", "停用", "Disable")
                    } else {
                        tr(lang, "启用", "啟用", "Enable")
                    },
                    None,
                    cx,
                    cx.listener(move |_this, _, _, cx| {
                        let name = uname_en.clone();
                        let next_en = !currently_enabled;
                        cx.spawn(async move |this, cx| {
                            let (res, users) = cx
                                .background_executor()
                                .spawn(async move {
                                    let r = accounts_time::set_local_user_enabled(&name, next_en);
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
                    }),
                ));
            }

            if !protected {
                controls = controls
                    .child(subtle_action_button(
                        SharedString::from(format!("acc-role-{}", i)),
                        if currently_admin {
                            tr(lang, "设为标准用户", "設為標準使用者", "Make Standard")
                        } else {
                            tr(lang, "设为管理员", "設為管理員", "Make Admin")
                        },
                        None,
                        cx,
                        cx.listener(move |_this, _, _, cx| {
                            let name = uname_role.clone();
                            let make_adm = !currently_admin;
                            cx.spawn(async move |this, cx| {
                                let (res, users) = cx
                                    .background_executor()
                                    .spawn(async move {
                                        let r = accounts_time::set_local_user_admin(&name, make_adm);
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
                        }),
                    ))
                    .child(danger_action_button(
                        SharedString::from(format!("acc-del-{}", i)),
                        tr(lang, "删除", "刪除", "Delete"),
                        Some(IconName::Trash),
                        cx,
                        cx.listener(move |this, _, _, cx| {
                            this.confirm_action = Some(ConfirmAction::DeleteLocalUser(uname_del.clone()));
                            cx.notify();
                        }),
                    ));
            }

            let role_loc = if u.is_admin {
                tr(lang, "管理员", "系統管理員", "Administrator")
            } else if u.role == "来宾" {
                tr(lang, "来宾", "來賓", "Guest")
            } else {
                tr(lang, "标准用户", "標準使用者", "Standard user")
            };

            users_card = users_card.child(setting_row(
                if is_curr {
                    tr_owned(
                        lang,
                        format!("{}（当前登录）", u.name),
                        format!("{}（目前登入）", u.name),
                        format!("{} (Current)", u.name),
                    )
                } else {
                    u.name.clone()
                },
                tr_owned(
                    lang,
                    format!("账户类型：{}", role_loc),
                    format!("帳戶類型：{}", role_loc),
                    format!("Account type: {}", role_loc),
                ),
                controls,
                i + 1 == ulen,
                cx,
            ));
        }
        if ulen == 0 {
            users_card = users_card.child(setting_row(
                tr(lang, "未找到本地用户账户", "找不到本機使用者帳戶", "No local accounts found"),
                "",
                div(),
                true,
                cx,
            ));
        }
        users_card
    };

    let creating_banner = app.creating_user_progress.as_ref().map(|(step, pct)| {
        progress_banner(
            tr(lang, "正在静默创建本地用户", "正在靜默建立本機使用者", "Creating Local User Silently"),
            step.clone(),
            *pct,
            cx,
        )
    });

    v_flex()
        .w_full()
        .child(page_header(
            NavPage::Accounts.title_loc(lang),
            NavPage::Accounts.subtitle_loc(lang),
            Some(
                h_flex()
                    .gap_2()
                    .child(subtle_action_button(
                        "acc-lock-now",
                        tr(lang, "锁定电脑", "鎖定電腦", "Lock PC"),
                        Some(IconName::Lock),
                        cx,
                        cx.listener(|this, _, _, cx| {
                            if let Err(e) = native_pages::lock_workstation() {
                                this.toast_err(format!("{}", e), cx);
                            }
                        }),
                    ))
                    .child(danger_action_button(
                        "acc-signout",
                        tr(lang, "注销", "登出", "Sign out"),
                        None,
                        cx,
                        cx.listener(|this, _, _, cx| {
                            if let Err(e) = native_pages::sign_out_user() {
                                this.toast_err(format!("{}", e), cx);
                            }
                        }),
                    ))
                    .into_any_element(),
            ),
            cx,
        ))
        .when_some(creating_banner, |el, b| el.child(b))
        .child(section_title(
            tr(lang, "Microsoft 账户", "Microsoft 帳戶", "Microsoft Account"),
            cx,
        ))
        .child(
            card(cx).child(setting_row(
                if msa.connected {
                    tr_owned(
                        lang,
                        format!("已关联 Microsoft 账户：{}", msa.email),
                        format!("已關聯 Microsoft 帳戶：{}", msa.email),
                        format!("Connected Microsoft account: {}", msa.email),
                    )
                } else {
                    tr(lang, "使用 Microsoft 账户登录", "使用 Microsoft 帳戶登入", "Sign in with a Microsoft account").into()
                },
                if msa.connected {
                    tr(
                        lang,
                        "可在云端同步设置、Microsoft Store 应用与 OneDrive 数据",
                        "可在雲端同步設定、Microsoft Store 應用程式與 OneDrive 資料",
                        "Sync settings, Microsoft Store apps, and OneDrive in the cloud",
                    )
                } else {
                    tr(
                        lang,
                        "当前使用本地账户登录；可随时切换或添加 Microsoft 在线账户",
                        "目前使用本機帳戶登入；可隨時切換或新增 Microsoft 線上帳戶",
                        "Currently signed in with a local account; sign in with Microsoft anytime",
                    )
                },
                h_flex()
                    .items_center()
                    .gap_2()
                    .child(status_pill(
                        if msa.connected {
                            tr(lang, "已登录", "已登入", "Signed in")
                        } else {
                            tr(lang, "本地账户", "本機帳戶", "Local")
                        },
                        msa.connected,
                        cx,
                    ))
                    .child({
                        let already_conn = msa.connected;
                        subtle_action_button(
                            "acc-msa-signin",
                            if already_conn {
                                tr(lang, "管理账户", "管理帳戶", "Manage Account")
                            } else {
                                tr(lang, "登录微软账户", "登入微軟帳戶", "Sign in to Microsoft")
                            },
                            Some(IconName::User),
                            cx,
                            cx.listener(move |this, _, _, cx| {
                                let l = this.lang();
                                this.toast_ok(
                                    tr(
                                        l,
                                        "正在唤起 Windows 原生 Microsoft 账户登录弹窗...",
                                        "正在喚起 Windows 原生 Microsoft 帳戶登入視窗...",
                                        "Opening native Windows Microsoft account sign-in dialog...",
                                    ),
                                    cx,
                                );
                                cx.spawn(async move |this, cx| {
                                    let res = cx
                                        .background_executor()
                                        .spawn(async move {
                                            accounts_time::launch_microsoft_account_dialog(already_conn)
                                        })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        this.microsoft_account = accounts_time::query_microsoft_account();
                                        if let Err(e) = res {
                                            this.toast_err(format!("{}", e), cx);
                                        }
                                        cx.notify();
                                    });
                                })
                                .detach();
                            }),
                        )
                    }),
                false,
                cx,
            ))
            .child(setting_row(
                tr(lang, "用户账户头像", "使用者帳戶頭像", "Account profile picture"),
                if app.signin_options.avatar_path.is_empty() {
                    tr(
                        lang,
                        "选择本地图片自定义登录界面与开始菜单中的账户头像",
                        "選擇本機圖片自訂登入畫面與開始功能表中的帳戶頭像",
                        "Choose a local image for your Windows sign-in and Start menu avatar",
                    )
                    .to_string()
                } else {
                    tr_owned(
                        lang,
                        format!("当前头像文件：{}", app.signin_options.avatar_path),
                        format!("目前頭像檔案：{}", app.signin_options.avatar_path),
                        format!("Current avatar: {}", app.signin_options.avatar_path),
                    )
                },
                subtle_action_button(
                    "acc-change-avatar",
                    tr(lang, "更换账户头像", "更換帳戶頭像", "Change avatar"),
                    Some(IconName::FolderOpen),
                    cx,
                    cx.listener(|this, _, window, cx| {
                        let l = this.lang();
                        let title = tr(l, "选择账户头像图片", "選擇帳戶頭像圖片", "Select account picture");
                        let filt = tr(l, "图片文件 (*.jpg;*.png;*.bmp)", "圖片檔案 (*.jpg;*.png;*.bmp)", "Images (*.jpg;*.png;*.bmp)");
                        cx.spawn_in(window, async move |this, cx| {
                            let picked = cx
                                .background_executor()
                                .spawn(async move {
                                    native_pages::pick_file_dialog(title, filt, "*.jpg;*.jpeg;*.png;*.bmp")
                                })
                                .await;
                            if let Some(path) = picked {
                                let p2 = path.clone();
                                let res = cx
                                    .background_executor()
                                    .spawn(async move { user_media_full::set_user_account_picture(&p2) })
                                    .await;
                                let _ = this.update(cx, |this, cx| {
                                    let l = this.lang();
                                    match res {
                                        Ok(()) => {
                                            this.signin_options.avatar_path = path;
                                            this.toast_ok(
                                                tr(l, "账户头像已更新（重新登录后全面生效）", "帳戶頭像已更新（重新登入後全面生效）", "Account picture updated"),
                                                cx,
                                            );
                                        }
                                        Err(e) => this.toast_err(format!("{}", e), cx),
                                    }
                                });
                            }
                        })
                        .detach();
                    }),
                ),
                true,
                cx,
            )),
        )
        .child(section_title(tr(lang, "本机用户账户", "本機使用者帳戶", "Local User Accounts"), cx))
        .child(users_section)
        .child(section_title(tr(lang, "登录选项与安全策略", "登入選項與安全性原則", "Sign-in Options & Security"), cx))
        .child(
            card(cx)
                .child(setting_row(
                    tr(lang, "账户登录密码", "帳戶登入密碼", "Account password"),
                    tr_owned(
                        lang,
                        format!("当前登录账户：{} · 直接修改或清除本地登录密码", app.sys_info.user_name),
                        format!("目前登入帳戶：{} · 直接變更或清除本機登入密碼", app.sys_info.user_name),
                        format!("Current account: {} · Change or clear local Windows password", app.sys_info.user_name),
                    ),
                    subtle_action_button(
                        "acc-curr-pwd",
                        tr(lang, "更改密码", "變更密碼", "Change password"),
                        Some(IconName::Lock),
                        cx,
                        cx.listener(|this, _, window, cx| {
                            this.change_pwd_user = Some(this.sys_info.user_name.clone());
                            this.change_pwd_input
                                .update(cx, |inp, cx| inp.set_value("", window, cx));
                            this.change_pwd_input.update(cx, |inp, cx| inp.focus(window, cx));
                            cx.notify();
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(switch_row(
                    "acc-hello-only",
                    tr(lang, "提高安全性：仅允许 Windows Hello 登录", "提高安全性：僅允許 Windows Hello 登入", "For improved security, only allow Windows Hello sign-in"),
                    tr(
                        lang,
                        "开启后要求此设备上的 Microsoft 账户优先使用 PIN、指纹或人脸等无密码方式登录",
                        "開啟後要求此裝置上的 Microsoft 帳戶優先使用 PIN、指紋或臉部等無密碼方式登入",
                        "Require passwordless Windows Hello (PIN / biometrics) for Microsoft accounts on this device",
                    ),
                    app.signin_options.passwordless_hello_only,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        let prev = this.signin_options.passwordless_hello_only;
                        this.signin_options.passwordless_hello_only = v;
                        cx.notify();
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move { user_media_full::set_passwordless_hello_only(v) })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                match res {
                                    Ok(()) => this.toast_ok(
                                        tr(l, "已更新 Windows Hello 登录安全策略", "已更新 Windows Hello 登入安全性原則", "Windows Hello sign-in policy updated"),
                                        cx,
                                    ),
                                    Err(e) => {
                                        this.signin_options.passwordless_hello_only = prev;
                                        this.toast_err(format!("{}", e), cx);
                                    }
                                }
                            });
                        })
                        .detach();
                    }),
                ))
                .child(setting_row(
                    tr(lang, "如果你已离开，Windows 应在何时要求你重新登录", "如果您已離開，Windows 應在何時要求重新登入", "If you've been away, when should Windows require you to sign in again"),
                    tr(
                        lang,
                        "控制电脑从睡眠状态唤醒后是否需要输入密码或 PIN 重新验证身份",
                        "控制電腦從睡眠狀態喚醒後是否需要輸入密碼或 PIN 重新驗證身分",
                        "Choose whether Windows asks for sign-in when waking from sleep",
                    ),
                    dropdown_trigger(
                        "acc-wakeup-signin-dd",
                        if app.signin_options.wakeup_require_signin {
                            tr(lang, "当电脑从睡眠中唤醒时", "當電腦從睡眠中喚醒時", "When PC wakes up from sleep")
                        } else {
                            tr(lang, "从不", "永不", "Never")
                        },
                        DROPDOWN_W,
                        cx,
                        cx.listener(|this, _, window, cx| {
                            this.open_wakeup_signin_picker(window, cx);
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(switch_row(
                    "acc-dyn-lock",
                    tr(lang, "动态锁", "動態鎖定", "Dynamic lock"),
                    tr(
                        lang,
                        "当已配对的蓝牙设备离开信号范围时自动锁定 Windows",
                        "當已配對的藍牙裝置離開訊號範圍時自動鎖定 Windows",
                        "Automatically lock Windows when a paired Bluetooth device moves away",
                    ),
                    app.dynamic_lock,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.dynamic_lock = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = native_pages::set_dynamic_lock(v);
                            })
                            .detach();
                        let l = this.lang();
                        this.toast_ok(
                            tr(l, "已更新动态锁设置", "已更新動態鎖定設定", "Dynamic lock updated"),
                            cx,
                        );
                    }),
                ))
                .child(setting_row(
                    tr(lang, "Windows Hello (PIN / 人脸 / 指纹)", "Windows Hello (PIN / 臉部 / 指紋)", "Windows Hello (PIN / Face / Fingerprint)"),
                    tr_owned(
                        lang,
                        format!(
                            "当前状态：{} · 打开 Windows 原生登录选项以设置或更改 PIN 码、指纹及面部识别",
                            if app.signin_options.hello_pin_configured { "已配置 PIN" } else { "未配置 PIN" }
                        ),
                        format!(
                            "目前狀態：{} · 開啟 Windows 原生登入選項以設定或變更 PIN 碼、指紋及臉部辨識",
                            if app.signin_options.hello_pin_configured { "已設定 PIN" } else { "未設定 PIN" }
                        ),
                        format!(
                            "Status: {} · Open native Windows Hello to set up or change PIN, Fingerprint, or Face",
                            if app.signin_options.hello_pin_configured { "PIN configured" } else { "PIN not set" }
                        ),
                    ),
                    primary_action_button(
                        "acc-hello-pin",
                        if app.signin_options.hello_pin_configured {
                            tr(lang, "管理 PIN / Hello", "管理 PIN / Hello", "Manage PIN / Hello")
                        } else {
                            tr(lang, "设置 Windows Hello PIN", "設定 Windows Hello PIN", "Set up PIN")
                        },
                        Some(IconName::Shield),
                        cx,
                        cx.listener(|this, _, _, cx| {
                            if let Err(e) = user_media_full::launch_windows_hello_pin_setup() {
                                this.toast_err(format!("{}", e), cx);
                            }
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "高级用户账户与自动登录 (netplwiz)", "進階使用者帳戶與自動登入 (netplwiz)", "Advanced User Accounts & Auto-logon (netplwiz)"),
                    tr_owned(
                        lang,
                        format!(
                            "自动登录：{} · 以管理员权限打开经典用户账户控制台管理自动登录策略",
                            if app.signin_options.auto_logon_enabled { "已开启" } else { "未开启" }
                        ),
                        format!(
                            "自動登入：{} · 以系統管理員權限開啟經典使用者帳戶主控台管理自動登入原則",
                            if app.signin_options.auto_logon_enabled { "已開啟" } else { "未開啟" }
                        ),
                        format!(
                            "Auto-logon: {} · Opens elevated classic User Accounts panel",
                            if app.signin_options.auto_logon_enabled { "Enabled" } else { "Off" }
                        ),
                    ),
                    subtle_action_button(
                        "acc-netplwiz",
                        tr(lang, "打开账户控制台", "開啟帳戶主控台", "Open netplwiz"),
                        Some(IconName::Settings),
                        cx,
                        cx.listener(|this, _, _, cx| {
                            if let Err(e) = user_media_full::launch_netplwiz() {
                                this.toast_err(format!("{}", e), cx);
                            }
                        }),
                    ),
                    true,
                    cx,
                )),
        )
        .child(section_title(tr(lang, "添加账户与组织接入", "新增帳戶與組織存取", "Add Account & Work or School"), cx))
        .child(
            card(cx)
                .child(setting_row(
                    tr(lang, "创建本地用户账户", "建立本機使用者帳戶", "Create Local User Account"),
                    tr(
                        lang,
                        "弹出配置窗口输入用户名、密码，并自由指定为「标准用户」或「管理员」",
                        "彈出設定視窗輸入使用者名稱與密碼，並自由指定為「標準使用者」或「管理員」",
                        "Open a dialog to set username, optional password, and Standard or Admin role",
                    ),
                    primary_action_button(
                        "acc-open-create-modal",
                        tr(lang, "创建本地账户", "建立本機帳戶", "Create Account"),
                        Some(IconName::User),
                        cx,
                        cx.listener(|this, _, window, cx| {
                            this.create_user_is_admin = false;
                            this.new_user_name_input
                                .update(cx, |i, cx| i.set_value("", window, cx));
                            this.new_user_pwd_input
                                .update(cx, |i, cx| i.set_value("", window, cx));
                            this.show_create_user_modal = true;
                            this.new_user_name_input.update(cx, |i, cx| i.focus(window, cx));
                            cx.notify();
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "连接工作或学校账户", "連線公司或學校帳戶", "Access work or school"),
                    if app.signin_options.work_school_joined.is_empty() {
                        tr(
                            lang,
                            "当前未加入企业 Azure AD / 域账户，可随时添加组织凭据",
                            "目前未加入企業 Azure AD / 網域帳戶，可隨時新增組織認證",
                            "Not connected to an organization Entra ID / domain account",
                        )
                        .to_string()
                    } else {
                        tr_owned(
                            lang,
                            format!("已关联组织账户：{}", app.signin_options.work_school_joined),
                            format!("已關聯組織帳戶：{}", app.signin_options.work_school_joined),
                            format!("Connected organization: {}", app.signin_options.work_school_joined),
                        )
                    },
                    subtle_action_button(
                        "acc-work-school",
                        tr(lang, "连接组织账户", "連線組織帳戶", "Connect"),
                        None,
                        cx,
                        cx.listener(|_this, _, _, cx| {
                            cx.spawn(async move |this, cx| {
                                let res = cx
                                    .background_executor()
                                    .spawn(async { accounts_time::launch_microsoft_account_dialog(false) })
                                    .await;
                                let _ = this.update(cx, |this, cx| {
                                    if let Err(e) = res {
                                        this.toast_err(format!("{}", e), cx);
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
        .into_any_element()
}
