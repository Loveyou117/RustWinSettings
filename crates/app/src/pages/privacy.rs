use crate::app::{ConfirmAction, SettingsApp};
use crate::ui::{
    INPUT_W, card, danger_action_button, loading_box, page_header, primary_action_button,
    section_title, segmented_options, setting_row, status_pill, styled_input,
    subtle_action_button, switch_row,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::{NavPage, ResolvedLang, tr, tr_owned};
use rws_win_api::{advanced, native_pages, privacy_update, security_update_full};

fn localized_perm(lang: ResolvedLang, key: &'static str, fallback_lbl: &'static str, fallback_desc: &'static str) -> (&'static str, &'static str) {
    match key {
        "location" => (
            tr(lang, "位置权限", "位置權限", "Location"),
            tr(lang, "允许应用访问设备地理位置", "允許應用程式存取裝置地理位置", "Allow apps to access your device's location"),
        ),
        "webcam" => (
            tr(lang, "相机权限", "相機權限", "Camera"),
            tr(lang, "允许桌面与商店程序调用摄像头", "允許桌面與市集程式呼叫攝影機", "Allow desktop and Store apps to access the camera"),
        ),
        "microphone" => (
            tr(lang, "麦克风权限", "麥克風權限", "Microphone"),
            tr(lang, "允许应用访问系统音频输入与录音", "允許應用程式存取系統音訊輸入與錄音", "Allow apps to access your microphone"),
        ),
        "userNotificationListener" => (
            tr(lang, "通知访问权限", "通知存取權限", "Notifications"),
            tr(lang, "允许应用读取和转发系统通知", "允許應用程式讀取與轉寄系統通知", "Allow apps to read and forward notifications"),
        ),
        "userAccountInformation" => (
            tr(lang, "账户信息权限", "帳戶資訊權限", "Account info"),
            tr(lang, "允许应用访问你的用户名和头像", "允許應用程式存取您的使用者名稱與頭像", "Allow apps to access your name and picture"),
        ),
        "contacts" => (
            tr(lang, "通讯录权限", "連絡人權限", "Contacts"),
            tr(lang, "允许应用读取联系人列表", "允許應用程式讀取連絡人清單", "Allow apps to access your contacts"),
        ),
        "appointments" => (
            tr(lang, "日历权限", "行事曆權限", "Calendar"),
            tr(lang, "允许应用访问系统日程安排", "允許應用程式存取系統行程安排", "Allow apps to access your calendar"),
        ),
        "appDiagnostics" => (
            tr(lang, "应用诊断信息权限", "應用程式診斷權限", "App diagnostics"),
            tr(lang, "允许应用获取其他应用的诊断数据", "允許應用程式取得其他應用程式的診斷資料", "Allow apps to access diagnostic info about other apps"),
        ),
        _ => (fallback_lbl, fallback_desc),
    }
}

fn fw_toggle(
    profile: &'static str,
    lbl_cn: &'static str,
    lbl_tw: &'static str,
    lbl_en: &'static str,
    cx: &Context<SettingsApp>,
) -> impl Fn(&bool, &mut Window, &mut App) + 'static {
    cx.listener(move |_this, checked: &bool, _, cx| {
        let v = *checked;
        cx.spawn(async move |this, cx| {
            let (res, fresh) = cx
                .background_executor()
                .spawn(async move {
                    let r = native_pages::set_firewall_profile(profile, v);
                    (r, privacy_update::query_privacy_security())
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                let l = this.lang();
                this.privacy = fresh;
                match res {
                    Ok(()) => this.toast_ok(
                        tr_owned(
                            l,
                            format!("{}防火墙已{}", lbl_cn, if v { "开启" } else { "关闭" }),
                            format!("{}防火牆已{}", lbl_tw, if v { "開啟" } else { "關閉" }),
                            format!("{} firewall {}", lbl_en, if v { "enabled" } else { "disabled" }),
                        ),
                        cx,
                    ),
                    Err(e) => this.toast_err(format!("{}", e), cx),
                }
            });
        })
        .detach();
    })
}

pub fn render(
    app: &mut SettingsApp,
    window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let lang = app.lang();
    let sec = &app.privacy;
    let adv = &app.advanced;
    let sx = &app.security_extras;
    let e_uac = cx.entity().clone();
    let uac_cur = match sx.uac_level {
        0 => "0",
        1 => "1",
        3 => "3",
        _ => "2",
    };

    let mut perm_card = card(cx);
    let plen = sec.permissions.len();
    for (i, perm) in sec.permissions.iter().enumerate() {
        let key = perm.key;
        let (lbl, desc) = localized_perm(lang, key, perm.label, perm.desc);
        perm_card = perm_card.child(switch_row(
            SharedString::from(format!("perm-{}", key)),
            lbl,
            desc,
            perm.allowed,
            i + 1 == plen,
            cx,
            cx.listener(move |this, checked: &bool, _, cx| {
                let v = *checked;
                if let Some(p) = this.privacy.permissions.iter_mut().find(|p| p.key == key) {
                    p.allowed = v;
                }
                cx.background_executor()
                    .spawn(async move {
                        let _ = privacy_update::set_consent_permission(key, v);
                    })
                    .detach();
                let l = this.lang();
                this.toast_ok(
                    tr_owned(
                        l,
                        format!("「{}」权限已设为{}", lbl, if v { "允许" } else { "禁止" }),
                        format!("「{}」權限已設為{}", lbl, if v { "允許" } else { "拒絕" }),
                        format!("{} permission set to {}", lbl, if v { "Allow" } else { "Deny" }),
                    ),
                    cx,
                );
            }),
        ));
    }

    v_flex()
        .w_full()
        .child(page_header(
            NavPage::PrivacyAndSecurity.title_loc(lang),
            NavPage::PrivacyAndSecurity.subtitle_loc(lang),
            Some(
                primary_action_button(
                    "priv-defender-scan",
                    tr(lang, "执行快速扫描", "執行快速掃描", "Quick Scan"),
                    Some(IconName::Shield),
                    cx,
                    cx.listener(|this, _, _, cx| {
                        match native_pages::run_defender_quick_scan() {
                            Ok(msg) => this.toast_ok(msg, cx),
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        }
                    }),
                )
                .into_any_element(),
            ),
            cx,
        ))
        .child(section_title(
            tr(lang, "Windows Defender 病毒与威胁防护", "Windows Defender 病毒與威脅防護", "Windows Defender Virus & Threat Protection"),
            cx,
        ))
        .child(
            card(cx)
                .child(switch_row(
                    "priv-def-rt",
                    tr(lang, "实时病毒防护", "即時病毒防護", "Real-time protection"),
                    tr(
                        lang,
                        "即时监控并拦截潜在恶意程序；若系统开启了「篡改保护」，请先在下方关闭篡改保护",
                        "即時監控並攔截潛在惡意程式；若系統開啟了「竄改保護」，請先於下方關閉",
                        "Monitor and block threats in real time (disable Tamper Protection below if blocked)",
                    ),
                    sec.defender_realtime,
                    false,
                    cx,
                    cx.listener(|_this, checked: &bool, _, cx| {
                        let v = *checked;
                        cx.spawn(async move |this, cx| {
                            let (res, fresh) = cx
                                .background_executor()
                                .spawn(async move {
                                    let r = privacy_update::set_defender_realtime(v);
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
                    }),
                ))
                .child(setting_row(
                    tr(lang, "Windows 篡改保护状态", "Windows 竄改保護狀態", "Windows Tamper Protection"),
                    if sec.defender_tamper_protection {
                        tr(
                            lang,
                            "当前处于开启状态（Windows 默认保护，关闭后才允许外部策略停用 Defender）",
                            "目前處於開啟狀態（Windows 預設保護，關閉後才允許外部原則停用 Defender）",
                            "Currently ON (Windows default; turn off in Windows Security to allow policy disable)",
                        )
                    } else {
                        tr(
                            lang,
                            "篡改保护已关闭，允许执行 Defender 停用或永久关闭策略",
                            "竄改保護已關閉，允許執行 Defender 停用或永久關閉原則",
                            "Tamper Protection is OFF; Defender disable policies are allowed",
                        )
                    },
                    h_flex()
                        .items_center()
                        .gap_2()
                        .child(status_pill(
                            if sec.defender_tamper_protection {
                                tr(lang, "已开启", "已開啟", "Enabled")
                            } else {
                                tr(lang, "已关闭", "已關閉", "Disabled")
                            },
                            sec.defender_tamper_protection,
                            cx,
                        ))
                        .child(subtle_action_button(
                            "priv-open-sec",
                            tr(lang, "打开安全中心", "開啟安全性", "Windows Security"),
                            Some(IconName::Shield),
                            cx,
                            cx.listener(|this, _, _, cx| {
                                if let Err(e) = privacy_update::open_windows_security_threat_settings() {
                                    this.toast_err(format!("{}", e), cx);
                                }
                            }),
                        )),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "永久关闭 / 重新启用 Windows Defender", "永久關閉 / 重新啟用 Windows Defender", "Permanently Disable / Re-enable Defender"),
                    if sec.defender_permanently_disabled {
                        tr(
                            lang,
                            "已通过系统组策略持久停用 Defender（不破坏系统核心文件，随时可一键重新启用）",
                            "已透過系統群組原則持久停用 Defender（不破壞系統檔案，隨時可一鍵重新啟用）",
                            "Defender disabled via Group Policy (system files untouched; restore anytime)",
                        )
                    } else {
                        tr(
                            lang,
                            "通过官方组策略持久禁用实时防护与反病毒服务，关闭后随时可在此重新启用",
                            "透過官方群組原則持久停用即時防護與防毒服務，關閉後隨時可在此重新啟用",
                            "Persistently disable real-time antivirus via Group Policy; restore anytime here",
                        )
                    },
                    h_flex()
                        .items_center()
                        .gap_2()
                        .child(status_pill(
                            if sec.defender_permanently_disabled {
                                tr(lang, "已永久关闭", "已永久關閉", "Disabled")
                            } else {
                                tr(lang, "防护生效中", "防護生效中", "Active")
                            },
                            !sec.defender_permanently_disabled,
                            cx,
                        ))
                        .child(if sec.defender_permanently_disabled {
                            primary_action_button(
                                "priv-def-reenable",
                                tr(lang, "重新启用 Defender", "重新啟用 Defender", "Re-enable Defender"),
                                Some(IconName::Shield),
                                cx,
                                cx.listener(|_this, _, _, cx| {
                                    cx.spawn(async move |this, cx| {
                                        let (res, fresh) = cx
                                            .background_executor()
                                            .spawn(async {
                                                let r = privacy_update::set_defender_permanent_disabled(false);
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
                                }),
                            )
                            .into_any_element()
                        } else {
                            danger_action_button(
                                "priv-def-perm-off",
                                tr(lang, "永久关闭 Defender", "永久關閉 Defender", "Disable Permanently"),
                                Some(IconName::Shield),
                                cx,
                                cx.listener(|this, _, _, cx| {
                                    this.confirm_action = Some(ConfirmAction::PermanentDisableDefender);
                                    cx.notify();
                                }),
                            )
                            .into_any_element()
                        }),
                    true,
                    cx,
                )),
        )
        .child(section_title(
            tr(lang, "Defender 排除项管理", "Defender 排除項目管理", "Defender Exclusions"),
            cx,
        ))
        .child({
            let mut ex_card = card(cx).child(setting_row(
                tr(lang, "添加白名单目录或进程", "新增白名單目錄或處理程序", "Add exclusion folder or process"),
                tr(
                    lang,
                    "输入文件夹路径（如 D:\\Projects）或进程名（如 rustc.exe），避免 Defender 误报或拖慢编译",
                    "輸入資料夾路徑（如 D:\\Projects）或程序名稱（如 rustc.exe），避免 Defender 誤判或拖慢編譯",
                    "Enter a folder path (e.g. D:\\Projects) or process name (e.g. rustc.exe)",
                ),
                h_flex()
                    .items_center()
                    .gap_2()
                    .child(styled_input(&app.defender_excl_input, Some(INPUT_W), None, false, cx))
                    .child(primary_action_button(
                        "priv-excl-add-path",
                        tr(lang, "添加路径", "新增路徑", "Add Path"),
                        Some(IconName::FolderOpen),
                        cx,
                        cx.listener(|this, _, window, cx| {
                            let val = this.defender_excl_input.read(cx).value().to_string();
                            if val.trim().is_empty() {
                                let l = this.lang();
                                this.toast_err(tr(l, "请先输入排除路径", "請先輸入排除路徑", "Enter a path first"), cx);
                                return;
                            }
                            this.defender_excl_input.update(cx, |inp, cx| inp.set_value("", window, cx));
                            cx.spawn(async move |this, cx| {
                                let (res, (paths, procs)) = cx
                                    .background_executor()
                                    .spawn(async move {
                                        let r = security_update_full::modify_defender_exclusion(false, true, &val);
                                        (r, security_update_full::query_defender_exclusions())
                                    })
                                    .await;
                                let _ = this.update(cx, |this, cx| {
                                    let l = this.lang();
                                    this.security_extras.defender_exclusion_paths = paths;
                                    this.security_extras.defender_exclusion_procs = procs;
                                    match res {
                                        Ok(()) => this.toast_ok(tr(l, "已添加 Defender 路径排除项", "已新增 Defender 路徑排除項目", "Defender path exclusion added"), cx),
                                        Err(e) => this.toast_err(format!("{}", e), cx),
                                    }
                                });
                            })
                            .detach();
                        }),
                    ))
                    .child(subtle_action_button(
                        "priv-excl-add-proc",
                        tr(lang, "添加进程", "新增程序", "Add Process"),
                        None,
                        cx,
                        cx.listener(|this, _, window, cx| {
                            let val = this.defender_excl_input.read(cx).value().to_string();
                            if val.trim().is_empty() {
                                let l = this.lang();
                                this.toast_err(tr(l, "请先输入进程名", "請先輸入程序名稱", "Enter a process name first"), cx);
                                return;
                            }
                            this.defender_excl_input.update(cx, |inp, cx| inp.set_value("", window, cx));
                            cx.spawn(async move |this, cx| {
                                let (res, (paths, procs)) = cx
                                    .background_executor()
                                    .spawn(async move {
                                        let r = security_update_full::modify_defender_exclusion(true, true, &val);
                                        (r, security_update_full::query_defender_exclusions())
                                    })
                                    .await;
                                let _ = this.update(cx, |this, cx| {
                                    let l = this.lang();
                                    this.security_extras.defender_exclusion_paths = paths;
                                    this.security_extras.defender_exclusion_procs = procs;
                                    match res {
                                        Ok(()) => this.toast_ok(tr(l, "已添加 Defender 进程排除项", "已新增 Defender 程序排除項目", "Defender process exclusion added"), cx),
                                        Err(e) => this.toast_err(format!("{}", e), cx),
                                    }
                                });
                            })
                            .detach();
                        }),
                    )),
                app.security_extras_loaded
                    && sx.defender_exclusion_paths.is_empty()
                    && sx.defender_exclusion_procs.is_empty(),
                cx,
            ));
            if !app.security_extras_loaded {
                ex_card = ex_card.child(loading_box(
                    tr(lang, "正在读取 Defender 排除项与 BitLocker 状态", "正在讀取 Defender 排除項目與 BitLocker 狀態", "Loading Defender exclusions & BitLocker"),
                    tr(lang, "查询 Windows 安全中心当前白名单规则...", "查詢 Windows 安全性目前白名單規則...", "Querying Windows Security exclusion rules..."),
                    cx,
                ));
            } else {
                let mut all_excl: Vec<(bool, String)> = Vec::new();
                for p in &sx.defender_exclusion_paths {
                    all_excl.push((false, p.clone()));
                }
                for p in &sx.defender_exclusion_procs {
                    all_excl.push((true, p.clone()));
                }
                let elen = all_excl.len();
                for (i, (is_proc, val)) in all_excl.into_iter().enumerate() {
                    let v_rm = val.clone();
                    ex_card = ex_card.child(setting_row(
                        val,
                        if is_proc {
                            tr(lang, "排除进程", "排除程序", "Excluded process")
                        } else {
                            tr(lang, "排除路径", "排除路徑", "Excluded folder/file")
                        },
                        danger_action_button(
                            SharedString::from(format!("priv-excl-rm-{}", i)),
                            tr(lang, "移除", "移除", "Remove"),
                            Some(IconName::Trash),
                            cx,
                            cx.listener(move |_this, _, _, cx| {
                                let v = v_rm.clone();
                                cx.spawn(async move |this, cx| {
                                    let (res, (paths, procs)) = cx
                                        .background_executor()
                                        .spawn(async move {
                                            let r = security_update_full::modify_defender_exclusion(is_proc, false, &v);
                                            (r, security_update_full::query_defender_exclusions())
                                        })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        let l = this.lang();
                                        this.security_extras.defender_exclusion_paths = paths;
                                        this.security_extras.defender_exclusion_procs = procs;
                                        match res {
                                            Ok(()) => this.toast_ok(tr(l, "已移除 Defender 排除项", "已移除 Defender 排除項目", "Defender exclusion removed"), cx),
                                            Err(e) => this.toast_err(format!("{}", e), cx),
                                        }
                                    });
                                })
                                .detach();
                            }),
                        ),
                        i + 1 == elen,
                        cx,
                    ));
                }
            }
            ex_card
        })
        .child(section_title(
            tr(lang, "设备安全、内核隔离与 UAC", "裝置安全性、核心隔離與 UAC", "Device Security, Core Isolation & UAC"),
            cx,
        ))
        .child(
            card(cx)
                .child(switch_row(
                    "priv-hvci",
                    tr(lang, "内核隔离：内存完整性 (HVCI)", "核心隔離：記憶體完整性 (HVCI)", "Core Isolation: Memory Integrity (HVCI)"),
                    tr(
                        lang,
                        "通过虚拟化安全隔离阻止恶意驱动向高权限系统进程注入代码（重启后生效）",
                        "透過虛擬化安全隔離防止惡意驅動程式向高權限程序注入程式碼（重新啟動後生效）",
                        "Use virtualization-based security to block unsigned driver injection (reboot required)",
                    ),
                    sx.hvci_enabled,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let en = *checked;
                        this.security_extras.hvci_enabled = en;
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move { security_update_full::set_hvci_enabled(en) })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                match res {
                                    Ok(()) => this.toast_ok(
                                        tr(l, "已更新内存完整性策略（重启电脑后生效）", "已更新記憶體完整性原則（重新啟動電腦後生效）", "Memory Integrity updated (takes effect after restart)"),
                                        cx,
                                    ),
                                    Err(e) => {
                                        this.security_extras.hvci_enabled = !en;
                                        this.toast_err(format!("{}", e), cx);
                                    }
                                }
                            });
                        })
                        .detach();
                    }),
                ))
                .child(setting_row(
                    tr(lang, "用户账户控制 (UAC) 通知级别", "使用者帳戶控制 (UAC) 通知層級", "User Account Control (UAC) level"),
                    tr(
                        lang,
                        "控制应用程序请求管理员权限或修改系统设置时的安全弹窗频率",
                        "控制應用程式要求系統管理員權限或變更系統設定時的安全提示頻率",
                        "Choose when Windows notifies you before apps make changes to your PC",
                    ),
                    segmented_options(
                        "priv-uac-lvl",
                        &[
                            ("0", tr(lang, "从不通知", "永不通知", "Never")),
                            ("1", tr(lang, "不调暗桌面", "不調暗桌面", "No dim")),
                            ("2", tr(lang, "默认推荐", "預設推薦", "Default")),
                            ("3", tr(lang, "始终通知", "一律通知", "Always")),
                        ],
                        uac_cur,
                        window,
                        cx,
                        move |val, _, app_cx| {
                            let lvl: u32 = val.parse().unwrap_or(2);
                            e_uac.update(app_cx, |this, cx| {
                                let prev = this.security_extras.uac_level;
                                this.security_extras.uac_level = lvl;
                                cx.notify();
                                cx.spawn(async move |this, cx| {
                                    let res = cx
                                        .background_executor()
                                        .spawn(async move { security_update_full::set_uac_level(lvl) })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        let l = this.lang();
                                        match res {
                                            Ok(()) => this.toast_ok(
                                                tr(l, "UAC 安全通知级别已更新", "UAC 安全通知層級已更新", "UAC notification level updated"),
                                                cx,
                                            ),
                                            Err(e) => {
                                                this.security_extras.uac_level = prev;
                                                this.toast_err(format!("{}", e), cx);
                                            }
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
                .child(switch_row(
                    "priv-fmd",
                    tr(lang, "查找我的设备", "尋找我的裝置", "Find my device"),
                    tr(
                        lang,
                        "定期向 Microsoft 账户同步设备位置以便在设备遗失时远程定位与锁定",
                        "定期向 Microsoft 帳戶同步裝置位置以便在裝置遺失時遠端定位與鎖定",
                        "Periodically report device location to locate or lock a lost PC",
                    ),
                    sx.find_my_device,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let en = *checked;
                        this.security_extras.find_my_device = en;
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move { security_update_full::set_find_my_device(en) })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                match res {
                                    Ok(()) => this.toast_ok(
                                        tr(l, "已更新「查找我的设备」设置", "已更新「尋找我的裝置」設定", "Find my device updated"),
                                        cx,
                                    ),
                                    Err(e) => {
                                        this.security_extras.find_my_device = !en;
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
            tr(lang, "BitLocker 驱动器加密", "BitLocker 磁碟機加密", "BitLocker Drive Encryption"),
            cx,
        ))
        .child({
            let mut bl_card = card(cx);
            if let Some(busy_msg) = app.bitlocker_busy.as_ref() {
                bl_card = bl_card.child(crate::ui::progress_banner(
                    tr(lang, "正在执行 BitLocker 驱动器加密/解密操作", "正在執行 BitLocker 磁碟機加密/解密", "Updating BitLocker Drive Encryption"),
                    busy_msg.clone(),
                    55.0,
                    cx,
                ));
            }
            let blen = sx.bitlocker_volumes.len();
            if blen == 0 {
                bl_card = bl_card.child(setting_row(
                    tr(lang, "未检测到支持 BitLocker 的驱动器分区", "未偵測到支援 BitLocker 的磁碟區", "No BitLocker-capable drives detected"),
                    tr(lang, "当前系统版本或磁盘分区不支持 BitLocker 驱动器加密", "目前系統版本或磁碟區不支援 BitLocker 加密", "Current Windows edition or volumes do not expose BitLocker"),
                    div(),
                    true,
                    cx,
                ));
            }
            for (i, vol) in sx.bitlocker_volumes.iter().enumerate() {
                let drv_toggle = vol.drive.clone();
                let drv_key = vol.drive.clone();
                let is_encrypted = vol.protection_on
                    || vol.status_text.to_lowercase().contains("encrypted")
                    || vol.status_text.to_lowercase().contains("encryptioninprogress");
                let is_last = i + 1 == blen && app.bitlocker_recovery_key.is_none();
                bl_card = bl_card.child(setting_row(
                    tr_owned(
                        lang,
                        format!("驱动器 {}", vol.drive),
                        format!("磁碟機 {}", vol.drive),
                        format!("Drive {}", vol.drive),
                    ),
                    tr_owned(
                        lang,
                        format!("加密进度：{} · 状态：{}", vol.percentage, vol.status_text),
                        format!("加密進度：{} · 狀態：{}", vol.percentage, vol.status_text),
                        format!("Encrypted: {} · Status: {}", vol.percentage, vol.status_text),
                    ),
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(status_pill(
                            if is_encrypted {
                                tr(lang, "已开启加密", "已開啟加密", "Encrypted")
                            } else {
                                tr(lang, "未开启加密", "未開啟加密", "Off")
                            },
                            is_encrypted,
                            cx,
                        ))
                        .child(if is_encrypted {
                            danger_action_button(
                                SharedString::from(format!("priv-bl-off-{}", i)),
                                tr(lang, "关闭 BitLocker", "關閉 BitLocker", "Turn Off"),
                                Some(IconName::Shield),
                                cx,
                                cx.listener(move |this, _, _, cx| {
                                    if this.bitlocker_busy.is_some() {
                                        return;
                                    }
                                    let d = drv_toggle.clone();
                                    let l = this.lang();
                                    this.bitlocker_busy = Some(tr_owned(
                                        l,
                                        format!("正在关闭并解密驱动器 {}...", d),
                                        format!("正在關閉並解密磁碟機 {}...", d),
                                        format!("Turning off BitLocker on {}...", d),
                                    ));
                                    cx.notify();
                                    cx.spawn(async move |this, cx| {
                                        let (res, vols) = cx
                                            .background_executor()
                                            .spawn(async move {
                                                let r = security_update_full::disable_bitlocker_drive(&d);
                                                (r, security_update_full::query_bitlocker_volumes())
                                            })
                                            .await;
                                        let _ = this.update(cx, |this, cx| {
                                            this.bitlocker_busy = None;
                                            this.security_extras.bitlocker_volumes = vols;
                                            match res {
                                                Ok(m) => this.toast_ok(m, cx),
                                                Err(e) => this.toast_err(format!("{}", e), cx),
                                            }
                                        });
                                    })
                                    .detach();
                                }),
                            )
                            .into_any_element()
                        } else {
                            primary_action_button(
                                SharedString::from(format!("priv-bl-on-{}", i)),
                                tr(lang, "开启 BitLocker", "開啟 BitLocker", "Turn On"),
                                Some(IconName::Lock),
                                cx,
                                cx.listener(move |this, _, _, cx| {
                                    if this.bitlocker_busy.is_some() {
                                        return;
                                    }
                                    let d = drv_toggle.clone();
                                    let l = this.lang();
                                    this.bitlocker_busy = Some(tr_owned(
                                        l,
                                        format!("正在为驱动器 {} 启用 BitLocker 加密并生成恢复密钥...", d),
                                        format!("正在為磁碟機 {} 啟用 BitLocker 加密並產生復原金鑰...", d),
                                        format!("Enabling BitLocker on {} and generating recovery key...", d),
                                    ));
                                    cx.notify();
                                    cx.spawn(async move |this, cx| {
                                        let (res, vols) = cx
                                            .background_executor()
                                            .spawn(async move {
                                                let r = security_update_full::enable_bitlocker_drive(&d);
                                                (r, security_update_full::query_bitlocker_volumes())
                                            })
                                            .await;
                                        let _ = this.update(cx, |this, cx| {
                                            this.bitlocker_busy = None;
                                            this.security_extras.bitlocker_volumes = vols;
                                            match res {
                                                Ok(m) => this.toast_ok(m, cx),
                                                Err(e) => this.toast_err(format!("{}", e), cx),
                                            }
                                        });
                                    })
                                    .detach();
                                }),
                            )
                            .into_any_element()
                        })
                        .when(is_encrypted, |row| {
                            row.child(subtle_action_button(
                                SharedString::from(format!("priv-bl-key-{}", i)),
                                tr(lang, "查看恢复密钥", "檢視復原金鑰", "Recovery Key"),
                                Some(IconName::Lock),
                                cx,
                                cx.listener(move |_this, _, _, cx| {
                                    let d = drv_key.clone();
                                    cx.spawn(async move |this, cx| {
                                        let d2 = d.clone();
                                        let res = cx
                                            .background_executor()
                                            .spawn(async move {
                                                security_update_full::query_bitlocker_recovery_key(&d2)
                                            })
                                            .await;
                                        let _ = this.update(cx, |this, cx| {
                                            let l = this.lang();
                                            match res {
                                                Ok(key) => {
                                                    this.bitlocker_recovery_key = Some((d, key));
                                                    this.toast_ok(
                                                        tr(l, "已读取 BitLocker 恢复密钥", "已讀取 BitLocker 復原金鑰", "BitLocker recovery key loaded"),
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
                    is_last,
                    cx,
                ));
            }
            if let Some((drv, key)) = &app.bitlocker_recovery_key {
                bl_card = bl_card.child(setting_row(
                    tr_owned(
                        lang,
                        format!("BitLocker 恢复密钥（{}）", drv),
                        format!("BitLocker 復原金鑰（{}）", drv),
                        format!("BitLocker Recovery Key ({})", drv),
                    ),
                    tr(lang, "请妥善离线备份此 48 位恢复密钥，切勿泄露", "請妥善離線備份此 48 位復原金鑰，切勿外洩", "Back up this 48-digit recovery password safely offline"),
                    div()
                        .text_xs()
                        .font_semibold()
                        .text_color(cx.theme().primary)
                        .child(key.clone()),
                    true,
                    cx,
                ));
            }
            bl_card
        })
        .child(section_title(tr(lang, "Windows 防火墙", "Windows 防火牆", "Windows Firewall"), cx))
        .child(
            card(cx)
                .child(switch_row(
                    "fw-domain",
                    tr(lang, "域网络防火墙", "網域網路防火牆", "Domain network firewall"),
                    tr(lang, "企业域网络环境下的网络流量防护", "企業網域網路環境下的網路流量防護", "Firewall protection for enterprise domain networks"),
                    sec.firewall_domain,
                    false,
                    cx,
                    fw_toggle("domainprofile", "域网络", "網域網路", "Domain", cx),
                ))
                .child(switch_row(
                    "fw-private",
                    tr(lang, "专用网络防火墙", "私人網路防火牆", "Private network firewall"),
                    tr(lang, "家庭或受信任局域网环境下的网络防护", "家庭或受信任區域網路環境下的網路防護", "Firewall protection for home or trusted LANs"),
                    sec.firewall_private,
                    false,
                    cx,
                    fw_toggle("privateprofile", "专用网络", "私人網路", "Private", cx),
                ))
                .child(switch_row(
                    "fw-public",
                    tr(lang, "公用网络防火墙", "公用網路防火牆", "Public network firewall"),
                    tr(lang, "公共 Wi-Fi 环境下的严格安全防护（建议始终开启）", "公用 Wi-Fi 環境下的嚴格安全防護（建議始終開啟）", "Strict protection for public Wi-Fi (recommended ON)"),
                    sec.firewall_public,
                    true,
                    cx,
                    fw_toggle("publicprofile", "公用网络", "公用網路", "Public", cx),
                )),
        )
        .child(section_title(tr(lang, "应用权限", "應用程式權限", "App Permissions"), cx))
        .child(perm_card)
        .child(section_title(tr(lang, "常规隐私与开发者选项", "一般隱私與開發人員選項", "General Privacy & Developer"), cx))
        .child(
            card(cx)
                .child(switch_row(
                    "priv-ad-id",
                    tr(lang, "关闭广告 ID 追踪", "關閉廣告識別碼追蹤", "Disable Advertising ID tracking"),
                    tr(lang, "阻止应用使用广告标识符提供个性化广告", "防止應用程式使用廣告識別碼提供個人化廣告", "Prevent apps from using advertising ID for personalized ads"),
                    adv.advertising_id_off,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.advanced.advertising_id_off = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = advanced::set_advertising_id_off(v);
                            })
                            .detach();
                        let l = this.lang();
                        this.toast_ok(tr(l, "已更新广告 ID 设置", "已更新廣告識別碼設定", "Advertising ID setting updated"), cx);
                    }),
                ))
                .child(switch_row(
                    "priv-tailored",
                    tr(lang, "关闭诊断数据定制体验", "關閉診斷資料量身打造的體驗", "Disable tailored diagnostic experiences"),
                    tr(lang, "阻止使用诊断数据提供个性化提示与推荐", "防止使用診斷資料提供個人化提示與推薦", "Stop Windows from using diagnostic data for tips and recommendations"),
                    adv.tailored_exp_off,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.advanced.tailored_exp_off = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = advanced::set_tailored_exp_off(v);
                            })
                            .detach();
                        let l = this.lang();
                        this.toast_ok(
                            tr(l, "已更新诊断数据定制体验设置", "已更新診斷資料量身打造體驗設定", "Tailored experiences setting updated"),
                            cx,
                        );
                    }),
                ))
                .child(switch_row(
                    "priv-dev",
                    tr(lang, "开发人员模式", "開發人員模式", "Developer Mode"),
                    tr(lang, "允许创建符号链接、安装本地开发包及使用高级调试功能", "允許建立符號連結、安裝本機開發套件與使用進階偵錯功能", "Allow symlinks, sideloading apps, and advanced debugging"),
                    adv.developer_mode,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let l = this.lang();
                        match advanced::set_developer_mode(*checked) {
                            Ok(()) => {
                                this.advanced.developer_mode = *checked;
                                this.toast_ok(
                                    tr(l, "已更新开发人员模式", "已更新開發人員模式", "Developer Mode updated"),
                                    cx,
                                );
                            }
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        }
                    }),
                )),
        )
        .into_any_element()
}
