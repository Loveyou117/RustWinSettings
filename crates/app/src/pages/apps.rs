use crate::app::{AppsSortMode, AppsTab, ConfirmAction, SettingsApp};
use crate::ui::{
    INPUT_W, card, danger_action_button, loading_box, page_header, primary_action_button,
    progress_banner, segmented_options, setting_row, status_pill, styled_input,
    subtle_action_button, switch_row, tab_strip,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::{NavPage, tr, tr_owned};
use rws_shell_suite::process::format_bytes;
use rws_win_api::{UninstallOutcome, apps, native_pages, pers_apps_full};

pub fn render(
    app: &mut SettingsApp,
    window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let lang = app.lang();
    let filter = app.apps_filter_input.read(cx).value().to_string().to_lowercase();
    let entity = cx.entity().clone();

    let tabs = tab_strip(
        "apps-tab",
        &[
            (AppsTab::Startup, tr(lang, "启动项", "啟動項目", "Startup")),
            (AppsTab::Installed, tr(lang, "桌面应用", "桌面應用", "Installed Apps")),
            (AppsTab::StoreApps, tr(lang, "商店应用", "市集應用", "Store Apps")),
            (AppsTab::Services, tr(lang, "系统服务", "系統服務", "Services")),
            (AppsTab::Defaults, tr(lang, "默认应用", "預設應用", "Defaults")),
            (AppsTab::OptionalFeatures, tr(lang, "可选功能", "選用功能", "Optional Features")),
            (AppsTab::Aliases, tr(lang, "命令行别名", "命令列別名", "App Aliases")),
        ],
        app.apps_tab,
        window,
        cx,
        move |tab, _, app_cx| {
            entity.update(app_cx, |this, cx| {
                this.apps_tab = tab;
                this.hydrate_page_if_needed(NavPage::Apps, cx);
                if tab == AppsTab::OptionalFeatures
                    && !this.optional_features_loaded
                    && !this.optional_features_loading
                {
                    this.optional_features_loading = true;
                    cx.spawn(async move |this, cx| {
                        let list = cx
                            .background_executor()
                            .spawn(async { pers_apps_full::query_optional_features() })
                            .await;
                        let _ = this.update(cx, |this, cx| {
                            this.optional_features = list;
                            this.optional_features_loaded = true;
                            this.optional_features_loading = false;
                            cx.notify();
                        });
                    })
                    .detach();
                }
                if tab == AppsTab::Aliases && !this.app_aliases_loaded {
                    cx.spawn(async move |this, cx| {
                        let list = cx
                            .background_executor()
                            .spawn(async { pers_apps_full::query_app_execution_aliases() })
                            .await;
                        let _ = this.update(cx, |this, cx| {
                            this.app_aliases = list;
                            this.app_aliases_loaded = true;
                            cx.notify();
                        });
                    })
                    .detach();
                }
                cx.notify();
            });
        },
    );

    let list_card = match app.apps_tab {
        AppsTab::Startup => {
            let filtered: Vec<_> = app
                .startup_items
                .iter()
                .filter(|s| {
                    filter.is_empty()
                        || s.name.to_lowercase().contains(&filter)
                        || s.command.to_lowercase().contains(&filter)
                })
                .cloned()
                .collect();
            if filtered.is_empty() && !app.core_hydrated {
                loading_box(
                    tr(lang, "正在加载开机启动项", "正在載入開機啟動項目", "Loading Startup Apps"),
                    tr(lang, "读取当前用户与系统启动配置...", "正在讀取目前使用者與系統啟動設定...", "Reading user and system startup entries..."),
                    cx,
                )
            } else {
                let mut c = card(cx);
                let len = filtered.len();
                for (i, item) in filtered.into_iter().enumerate() {
                    let item_clone = item.clone();
                    let scope_loc = if item.scope == "当前用户" {
                        tr(lang, "当前用户", "目前使用者", "Current user")
                    } else {
                        tr(lang, "系统全局", "系統全域", "All users")
                    };
                    c = c.child(switch_row(
                        SharedString::from(format!("st-item-{}-{}", i, item.name)),
                        format!("{} ({})", item.name, scope_loc),
                        item.command.clone(),
                        item.enabled,
                        i + 1 == len,
                        cx,
                        cx.listener(move |_this, checked: &bool, _, cx| {
                            let b = *checked;
                            let it = item_clone.clone();
                            cx.spawn(async move |this, cx| {
                                let (res, items) = cx
                                    .background_executor()
                                    .spawn(async move {
                                        let r = apps::set_startup_item_enabled(&it, b);
                                        (r, apps::query_startup_items())
                                    })
                                    .await;
                                let _ = this.update(cx, |this, cx| {
                                    let l = this.lang();
                                    this.startup_items = items;
                                    match res {
                                        Ok(()) => this.toast_ok(
                                            tr(l, "已更新启动项状态", "已更新啟動項目狀態", "Startup item updated"),
                                            cx,
                                        ),
                                        Err(e) => this.toast_err(format!("{}", e), cx),
                                    }
                                });
                            })
                            .detach();
                        }),
                    ));
                }
                if len == 0 {
                    c = c.child(setting_row(
                        tr(lang, "未找到匹配的启动项", "找不到相符的啟動項目", "No matching startup items"),
                        "",
                        div(),
                        true,
                        cx,
                    ));
                }
                c
            }
        }
        AppsTab::Installed => {
            if !app.apps_loaded {
                loading_box(
                    tr(lang, "正在加载已安装桌面应用", "正在載入已安裝桌面應用程式", "Loading Installed Apps"),
                    tr(lang, "读取系统应用程序清单...", "正在讀取系統應用程式清單...", "Reading installed programs registry..."),
                    cx,
                )
            } else {
                let mut filtered: Vec<_> = app
                    .installed_apps
                    .iter()
                    .filter(|a| {
                        filter.is_empty()
                            || a.name.to_lowercase().contains(&filter)
                            || a.publisher.to_lowercase().contains(&filter)
                    })
                    .cloned()
                    .collect();
                match app.apps_sort_mode {
                    AppsSortMode::Name => {
                        filtered.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
                    }
                    AppsSortMode::SizeDesc => {
                        filtered.sort_by(|a, b| b.size_kb.cmp(&a.size_kb).then_with(|| a.name.cmp(&b.name)));
                    }
                    AppsSortMode::DateDesc => {
                        filtered.sort_by(|a, b| b.install_date.cmp(&a.install_date).then_with(|| a.name.cmp(&b.name)));
                    }
                }
                filtered.truncate(100);
                let sort_cur = match app.apps_sort_mode {
                    AppsSortMode::Name => "name",
                    AppsSortMode::SizeDesc => "size",
                    AppsSortMode::DateDesc => "date",
                };
                let e_sort = cx.entity().clone();
                let mut c = card(cx).child(setting_row(
                    tr_owned(
                        lang,
                        format!("排序方式（共 {} 款已安装应用）", app.installed_apps.len()),
                        format!("排序方式（共 {} 款已安裝應用程式）", app.installed_apps.len()),
                        format!("Sort by ({} installed apps)", app.installed_apps.len()),
                    ),
                    tr(lang, "按应用名称、占用体积或安装日期排列桌面程序列表", "依應用程式名稱、佔用容量或安裝日期排列清單", "Order desktop apps by name, disk size, or install date"),
                    segmented_options(
                        "apps-sort-mode",
                        &[
                            ("name", tr(lang, "名称", "名稱", "Name")),
                            ("size", tr(lang, "体积大小", "容量大小", "Size")),
                            ("date", tr(lang, "安装日期", "安裝日期", "Install date")),
                        ],
                        sort_cur,
                        window,
                        cx,
                        move |val, _, app_cx| {
                            e_sort.update(app_cx, |this, cx| {
                                this.apps_sort_mode = match val {
                                    "size" => AppsSortMode::SizeDesc,
                                    "date" => AppsSortMode::DateDesc,
                                    _ => AppsSortMode::Name,
                                };
                                cx.notify();
                            });
                        },
                    ),
                    filtered.is_empty(),
                    cx,
                ));
                let len = filtered.len();
                for (i, item) in filtered.into_iter().enumerate() {
                    let app_item = item.clone();
                    let app_name = item.name.clone();
                    let mut parts: Vec<String> = Vec::new();
                    if !item.publisher.is_empty() {
                        parts.push(item.publisher.clone());
                    }
                    if !item.version.is_empty() {
                        parts.push(format!("v{}", item.version));
                    }
                    if item.size_kb > 0 {
                        parts.push(format_bytes(item.size_kb * 1024));
                    }
                    if item.install_date.len() == 8 && item.install_date.chars().all(|ch| ch.is_ascii_digit()) {
                        parts.push(format!(
                            "{}-{}-{}",
                            &item.install_date[0..4],
                            &item.install_date[4..6],
                            &item.install_date[6..8]
                        ));
                    }
                    let meta = if parts.is_empty() {
                        tr(lang, "桌面应用程序", "桌面應用程式", "Desktop Application").to_string()
                    } else {
                        parts.join(" · ")
                    };
                    c = c.child(setting_row(
                        item.name,
                        meta,
                        danger_action_button(
                            SharedString::from(format!("uninst-{}", i)),
                            tr(lang, "卸载", "解除安裝", "Uninstall"),
                            Some(IconName::Trash),
                            cx,
                            cx.listener(move |this, _, _, cx| {
                                let l = this.lang();
                                if this.uninstall_progress.is_some() {
                                    this.toast_err(
                                        tr(
                                            l,
                                            "已有应用正在卸载中，请稍候完成后再试",
                                            "已有應用程式正在解除安裝中，請稍候再試",
                                            "Another app is currently uninstalling; please wait",
                                        ),
                                        cx,
                                    );
                                    return;
                                }
                                let item_bg = app_item.clone();
                                let nm = app_name.clone();
                                let hive = app_item.reg_hive_hkcu;
                                let sub = app_item.reg_subkey.clone();
                                this.uninstall_progress = Some((
                                    tr_owned(
                                        l,
                                        format!("正在卸载「{}」", nm),
                                        format!("正在解除安裝「{}」", nm),
                                        format!("Uninstalling \"{}\"", nm),
                                    ),
                                    tr(
                                        l,
                                        "已启动卸载程序，等待卸载进程结束并自动刷新应用列表...",
                                        "已啟動解除安裝程式，等待程序結束並自動重新整理清單...",
                                        "Uninstaller launched; waiting for completion to refresh app list...",
                                    ).into(),
                                    32.0,
                                ));
                                cx.notify();
                                cx.spawn(async move |this, cx| {
                                    let res = cx
                                        .background_executor()
                                        .spawn(async move {
                                            apps::launch_uninstaller_for_app_and_wait(&item_bg)
                                        })
                                        .await;
                                    match res {
                                        Ok(UninstallOutcome::Launched) => {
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
                                                        "卸载程序已结束，正在同步刷新应用列表...",
                                                        "解除安裝程式已結束，正在同步重新整理清單...",
                                                        "Uninstaller finished; refreshing installed apps...",
                                                    ).into(),
                                                    86.0,
                                                ));
                                                cx.notify();
                                            });
                                            let list = cx
                                                .background_executor()
                                                .spawn(async { apps::query_installed_apps() })
                                                .await;
                                            let _ = this.update(cx, |this, cx| {
                                                let l = this.lang();
                                                this.uninstall_progress = None;
                                                this.installed_apps = list;
                                                this.toast_ok(
                                                    tr_owned(
                                                        l,
                                                        format!("「{}」卸载流程已完成", nm),
                                                        format!("「{}」解除安裝流程已完成", nm),
                                                        format!("Finished uninstalling \"{}\"", nm),
                                                    ),
                                                    cx,
                                                );
                                            });
                                        }
                                        Ok(UninstallOutcome::MissingUninstaller { expected_path }) => {
                                            let _ = this.update(cx, |this, cx| {
                                                this.uninstall_progress = None;
                                                this.confirm_action = Some(ConfirmAction::MissingUninstaller {
                                                    app_name: nm.clone(),
                                                    expected_path,
                                                    reg_hive_hkcu: hive,
                                                    reg_subkey: sub,
                                                });
                                                cx.notify();
                                            });
                                        }
                                        Err(e) => {
                                            let _ = this.update(cx, |this, cx| {
                                                this.uninstall_progress = None;
                                                this.toast_err(format!("{}", e), cx);
                                            });
                                        }
                                    }
                                })
                                .detach();
                            }),
                        ),
                        i + 1 == len,
                        cx,
                    ));
                }
                if len == 0 {
                    c = c.child(setting_row(
                        tr(lang, "未找到匹配的应用程序", "找不到相符的應用程式", "No matching applications"),
                        "",
                        div(),
                        true,
                        cx,
                    ));
                }
                c
            }
        }
        AppsTab::StoreApps => {
            if !app.apps_loaded {
                loading_box(
                    tr(lang, "正在加载 Microsoft Store 应用", "正在載入 Microsoft Store 應用程式", "Loading Store Apps"),
                    tr(lang, "读取系统已安装的商店应用包...", "正在讀取已安裝的市集應用程式套件...", "Reading installed MSIX packages..."),
                    cx,
                )
            } else {
                let filtered: Vec<_> = app
                    .msix_apps
                    .iter()
                    .filter(|a| {
                        filter.is_empty()
                            || a.display_name.to_lowercase().contains(&filter)
                            || a.full_name.to_lowercase().contains(&filter)
                    })
                    .take(80)
                    .cloned()
                    .collect();
                let mut c = card(cx);
                let len = filtered.len();
                for (i, pkg) in filtered.into_iter().enumerate() {
                    let full = pkg.full_name.clone();
                    let disp = pkg.display_name.clone();
                    c = c.child(setting_row(
                        pkg.display_name,
                        pkg.full_name,
                        danger_action_button(
                            SharedString::from(format!("msix-rm-{}", i)),
                            tr(lang, "卸载", "解除安裝", "Uninstall"),
                            Some(IconName::Trash),
                            cx,
                            cx.listener(move |this, _, _, cx| {
                                let l = this.lang();
                                if this.uninstall_progress.is_some() {
                                    this.toast_err(
                                        tr(
                                            l,
                                            "已有应用正在卸载中，请稍候完成后再试",
                                            "已有應用程式正在解除安裝中，請稍候再試",
                                            "Another app is currently uninstalling; please wait",
                                        ),
                                        cx,
                                    );
                                    return;
                                }
                                let f = full.clone();
                                let d = disp.clone();
                                this.uninstall_progress = Some((
                                    tr_owned(
                                        l,
                                        format!("正在卸载商店应用「{}」", d),
                                        format!("正在解除安裝市集應用「{}」", d),
                                        format!("Uninstalling Store App \"{}\"", d),
                                    ),
                                    tr(
                                        l,
                                        "正在后台移除应用包，请勿关闭窗口...",
                                        "正在背景移除應用程式套件，請勿關閉視窗...",
                                        "Removing package silently in background...",
                                    ).into(),
                                    35.0,
                                ));
                                cx.notify();
                                cx.spawn(async move |this, cx| {
                                    let res = cx
                                        .background_executor()
                                        .spawn(async move { native_pages::remove_msix_app(&f) })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        let l = this.lang();
                                        this.uninstall_progress = Some((
                                            tr_owned(
                                                l,
                                                format!("正在卸载商店应用「{}」", d),
                                                format!("正在解除安裝市集應用「{}」", d),
                                                format!("Uninstalling Store App \"{}\"", d),
                                            ),
                                            tr(
                                                l,
                                                "正在刷新商店应用列表...",
                                                "正在重新整理市集應用程式清單...",
                                                "Refreshing Store apps list...",
                                            ).into(),
                                            85.0,
                                        ));
                                        cx.notify();
                                    });
                                    let list = cx
                                        .background_executor()
                                        .spawn(async { native_pages::query_msix_apps() })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        let l = this.lang();
                                        this.uninstall_progress = None;
                                        this.msix_apps = list;
                                        match res {
                                            Ok(()) => this.toast_ok(
                                                tr_owned(
                                                    l,
                                                    format!("已卸载商店应用「{}」", d),
                                                    format!("已解除安裝市集應用「{}」", d),
                                                    format!("Uninstalled Store app \"{}\"", d),
                                                ),
                                                cx,
                                            ),
                                            Err(e) => this.toast_err(format!("{}", e), cx),
                                        }
                                    });
                                })
                                .detach();
                            }),
                        ),
                        i + 1 == len,
                        cx,
                    ));
                }
                if len == 0 {
                    c = c.child(setting_row(
                        tr(lang, "未找到匹配的商店应用", "找不到相符的市集應用程式", "No matching Store apps"),
                        "",
                        div(),
                        true,
                        cx,
                    ));
                }
                c
            }
        }
        AppsTab::Services => {
            if !app.apps_loaded {
                loading_box(
                    tr(lang, "正在加载系统服务", "正在載入系統服務", "Loading Windows Services"),
                    tr(lang, "查询 Windows 服务运行状态...", "正在查詢 Windows 服務執行狀態...", "Querying Windows service status..."),
                    cx,
                )
            } else {
                let filtered: Vec<_> = app
                    .services
                    .iter()
                    .filter(|s| {
                        filter.is_empty()
                            || s.name.to_lowercase().contains(&filter)
                            || s.display_name.to_lowercase().contains(&filter)
                    })
                    .take(80)
                    .cloned()
                    .collect();
                let mut c = card(cx);
                let len = filtered.len();
                for (i, svc) in filtered.into_iter().enumerate() {
                    let svc_name = svc.name.clone();
                    let svc_disp = svc.display_name.clone();
                    let running = svc.running;
                    c = c.child(setting_row(
                        svc.display_name,
                        svc.name,
                        h_flex()
                            .gap_2()
                            .child(status_pill(
                                if running {
                                    tr(lang, "运行中", "執行中", "Running")
                                } else {
                                    tr(lang, "已停止", "已停止", "Stopped")
                                },
                                running,
                                cx,
                            ))
                            .child(subtle_action_button(
                                SharedString::from(format!("svc-act-{}", i)),
                                if running {
                                    tr(lang, "停止", "停止", "Stop")
                                } else {
                                    tr(lang, "启动", "啟動", "Start")
                                },
                                None,
                                cx,
                                cx.listener(move |_this, _, _, cx| {
                                    let sn = svc_name.clone();
                                    let sd = svc_disp.clone();
                                    cx.spawn(async move |this, cx| {
                                        let (res, svcs) = cx
                                            .background_executor()
                                            .spawn(async move {
                                                let r = apps::set_service_running(&sn, !running);
                                                (r, apps::query_services())
                                            })
                                            .await;
                                        let _ = this.update(cx, |this, cx| {
                                            let l = this.lang();
                                            this.services = svcs;
                                            match res {
                                                Ok(()) => this.toast_ok(
                                                    tr_owned(
                                                        l,
                                                        format!("服务「{}」已{}", sd, if !running { "启动" } else { "停止" }),
                                                        format!("服務「{}」已{}", sd, if !running { "啟動" } else { "停止" }),
                                                        format!("Service \"{}\" {}", sd, if !running { "started" } else { "stopped" }),
                                                    ),
                                                    cx,
                                                ),
                                                Err(e) => this.toast_err(format!("{}", e), cx),
                                            }
                                        });
                                    })
                                    .detach();
                                }),
                            )),
                        i + 1 == len,
                        cx,
                    ));
                }
                if len == 0 {
                    c = c.child(setting_row(
                        tr(lang, "未找到匹配的系统服务", "找不到相符的系統服務", "No matching services"),
                        "",
                        div(),
                        true,
                        cx,
                    ));
                }
                c
            }
        }
        AppsTab::Defaults => {
            let mut c = card(cx).child(setting_row(
                tr(lang, "管理任意自定义扩展名", "管理任意自訂副檔名", "Manage Any Custom Extension"),
                tr(
                    lang,
                    "输入如 .md、.json、.mkv 等扩展名直接在本软件内查看与修改默认打开程序",
                    "輸入如 .md、.json、.mkv 等副檔名直接在本軟體內檢視與修改預設開啟程式",
                    "Enter any file extension (e.g. .md, .json, .mkv) to view or change its default app in-app",
                ),
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(styled_input(&app.custom_ext_input, Some(220.0), None, false, cx))
                    .child(primary_action_button(
                        "def-custom-open",
                        tr(lang, "查找并更改", "尋找並變更", "Find & Change"),
                        Some(IconName::Search),
                        cx,
                        cx.listener(|this, _, _, cx| {
                            let l = this.lang();
                            let raw = this.custom_ext_input.read(cx).value().trim().to_string();
                            if raw.is_empty() {
                                this.toast_err(
                                    tr(l, "请先输入文件扩展名（例如 .md）", "請先輸入副檔名（例如 .md）", "Please enter an extension (e.g. .md)"),
                                    cx,
                                );
                                return;
                            }
                            let clean = if raw.starts_with('.') {
                                raw.to_lowercase()
                            } else {
                                format!(".{}", raw.to_lowercase())
                            };
                            let cur = pers_apps_full::query_assoc_current_friendly(&clean);
                            let lbl = tr_owned(
                                l,
                                format!("自定义扩展名 ({})", clean),
                                format!("自訂副檔名 ({})", clean),
                                format!("Custom Extension ({})", clean),
                            );
                            this.open_default_app_modal(lbl, clean, cur, cx);
                        }),
                    )),
                false,
                cx,
            ));

            if !app.managed_default_assocs.is_empty() {
                let cnt = app.managed_default_assocs.len();
                c = c.child(setting_row(
                    tr_owned(
                        lang,
                        format!("已通过官方策略托管 {} 项默认应用", cnt),
                        format!("已透過官方原則託管 {} 項預設應用程式", cnt),
                        format!("{} Default App(s) Managed via Official Policy", cnt),
                    ),
                    tr(
                        lang,
                        "已写入 Windows DefaultAssociationsConfiguration 策略 XML，将在下次登录 Windows 时生效",
                        "已寫入 Windows DefaultAssociationsConfiguration 原則 XML，將在下次登入 Windows 時生效",
                        "Saved to Windows DefaultAssociationsConfiguration XML; takes effect at next Windows sign-in",
                    ),
                    danger_action_button(
                        "def-clear-policy",
                        tr(lang, "清除策略托管", "清除原則託管", "Clear Policy"),
                        None,
                        cx,
                        cx.listener(|this, _, _, cx| {
                            let l = this.lang();
                            match pers_apps_full::clear_default_assoc_policy() {
                                Ok(()) => {
                                    this.managed_default_assocs.clear();
                                    this.toast_ok(
                                        tr(l, "已清除官方默认应用策略托管", "已清除官方預設應用程式原則託管", "Cleared default associations policy"),
                                        cx,
                                    );
                                }
                                Err(e) => this.toast_err(format!("{}", e), cx),
                            }
                        }),
                    ),
                    false,
                    cx,
                ));
            }

            let len = app.default_assocs.len();
            for (i, (label, prog_id)) in app.default_assocs.iter().enumerate() {
                let (lbl_loc, target_ext): (&'static str, &'static str) = match *label {
                    "默认网页浏览器 (HTTP)" | "默认浏览器 (HTTP)" => (
                        tr(lang, "默认网页浏览器 (HTTP)", "預設網頁瀏覽器 (HTTP)", "Default Web Browser (HTTP)"),
                        "http",
                    ),
                    "HTTPS 协议" | "默认浏览器 (HTTPS)" => (
                        tr(lang, "HTTPS 协议", "HTTPS 通訊協定", "HTTPS Protocol"),
                        "https",
                    ),
                    "PDF 文档 (.pdf)" | "默认 PDF 阅读器 (.pdf)" => (
                        tr(lang, "PDF 文档 (.pdf)", "PDF 文件 (.pdf)", "PDF Document (.pdf)"),
                        ".pdf",
                    ),
                    "纯文本 (.txt)" | "默认文本编辑器 (.txt)" => (
                        tr(lang, "纯文本 (.txt)", "純文字 (.txt)", "Plain Text (.txt)"),
                        ".txt",
                    ),
                    "图片 (.png)" => (tr(lang, "图片 (.png)", "圖片 (.png)", "Image (.png)"), ".png"),
                    "视频 (.mp4)" => (tr(lang, "视频 (.mp4)", "視訊 (.mp4)", "Video (.mp4)"), ".mp4"),
                    "默认邮件客户端 (mailto)" => (
                        tr(lang, "默认邮件客户端 (mailto)", "預設郵件用戶端 (mailto)", "Default Mail Client (mailto)"),
                        ".eml",
                    ),
                    other => (other, ".txt"),
                };
                let prog_loc = if prog_id == "系统默认" {
                    tr(lang, "系统默认", "系統預設", "System Default").to_string()
                } else {
                    prog_id.clone()
                };
                let managed_target = app
                    .managed_default_assocs
                    .iter()
                    .find(|(id, _)| id.eq_ignore_ascii_case(target_ext))
                    .map(|(_, app_nm)| app_nm.clone());
                let prog_for_modal = prog_loc.clone();
                let lbl_for_modal = lbl_loc.to_string();
                let desc = if let Some(ref m_app) = managed_target {
                    tr_owned(
                        lang,
                        format!("已写入官方策略：{}（下次登录生效）· 点击「更改」在本软件内修改", m_app),
                        format!("已寫入官方原則：{}（下次登入生效）· 點擊「變更」在本軟體內修改", m_app),
                        format!("Policy staged: {} (applies on next sign-in) · Click Change to modify in-app", m_app),
                    )
                } else {
                    tr(
                        lang,
                        "当前系统默认关联程序（点击「更改」直接在本软件内修改）",
                        "目前系統預設關聯程式（點擊「變更」直接在本軟體內修改）",
                        "Current default handler (click Change to modify inside RustWinSettings)",
                    )
                    .to_string()
                };
                c = c.child(setting_row(
                    lbl_loc,
                    desc,
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(status_pill(prog_loc, true, cx))
                        .child(subtle_action_button(
                            SharedString::from(format!("def-chg-{}", i)),
                            tr(lang, "更改", "變更", "Change"),
                            None,
                            cx,
                            cx.listener(move |this, _, _, cx| {
                                this.open_default_app_modal(
                                    lbl_for_modal.clone(),
                                    target_ext,
                                    prog_for_modal.clone(),
                                    cx,
                                );
                            }),
                        )),
                    i + 1 == len,
                    cx,
                ));
            }
            c
        }
        AppsTab::OptionalFeatures => {
            if app.optional_features_loading || !app.optional_features_loaded {
                loading_box(
                    tr(lang, "正在查询 Windows 可选功能", "正在查詢 Windows 選用功能", "Querying Windows Optional Features"),
                    tr(lang, "读取系统已安装与可添加的可选组件清单...", "正在讀取系統已安裝與可新增的選用元件清單...", "Reading installed and available Windows optional features..."),
                    cx,
                )
            } else {
                let ent_of = cx.entity().clone();
                let fmode = app.opt_feat_filter;
                let filtered: Vec<_> = app
                    .optional_features
                    .iter()
                    .filter(|f| {
                        let pass_tab = match fmode {
                            1 => f.installed,
                            2 => !f.installed,
                            _ => true,
                        };
                        let pass_q = filter.is_empty()
                            || f.display_name.to_lowercase().contains(&filter)
                            || f.name.to_lowercase().contains(&filter);
                        pass_tab && pass_q
                    })
                    .cloned()
                    .collect();
                let installed_cnt = app.optional_features.iter().filter(|f| f.installed).count();
                let avail_cnt = app.optional_features.len().saturating_sub(installed_cnt);
                let mut c = card(cx).child(setting_row(
                    tr_owned(
                        lang,
                        format!("Windows 可选功能（已安装 {} · 可添加 {}）", installed_cnt, avail_cnt),
                        format!("Windows 選用功能（已安裝 {} · 可新增 {}）", installed_cnt, avail_cnt),
                        format!("Windows Optional Features ({} installed · {} available)", installed_cnt, avail_cnt),
                    ),
                    tr(lang, "筛选并安装或卸载 OpenSSH、WMIC、无线显示器等系统可选组件", "篩選並安裝或解除安裝 OpenSSH、WMIC、無線顯示器等系統選用元件", "Filter, install, or uninstall optional Windows capabilities"),
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(segmented_options(
                            "optf-filter",
                            &[
                                ("0", tr(lang, "全部", "全部", "All")),
                                ("1", tr(lang, "已安装", "已安裝", "Installed")),
                                ("2", tr(lang, "可添加", "可新增", "Available")),
                            ],
                            match fmode {
                                1 => "1",
                                2 => "2",
                                _ => "0",
                            },
                            window,
                            cx,
                            move |val, _, app_cx| {
                                let m = match val {
                                    "1" => 1,
                                    "2" => 2,
                                    _ => 0,
                                };
                                ent_of.update(app_cx, |this, cx| {
                                    this.opt_feat_filter = m;
                                    cx.notify();
                                });
                            },
                        ))
                        .child(subtle_action_button(
                            "optf-refresh",
                            tr(lang, "刷新", "重新整理", "Refresh"),
                            Some(IconName::RefreshCw),
                            cx,
                            cx.listener(|this, _, _, cx| {
                                this.optional_features_loading = true;
                                cx.notify();
                                cx.spawn(async move |this, cx| {
                                    let list = cx
                                        .background_executor()
                                        .spawn(async { pers_apps_full::query_optional_features() })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        this.optional_features = list;
                                        this.optional_features_loaded = true;
                                        this.optional_features_loading = false;
                                        cx.notify();
                                    });
                                })
                                .detach();
                            }),
                        )),
                    filtered.is_empty(),
                    cx,
                ));
                let len = filtered.len();
                for (i, feat) in filtered.into_iter().enumerate() {
                    let fname = feat.name.clone();
                    let disp = feat.display_name.clone();
                    let inst = feat.installed;
                    c = c.child(setting_row(
                        feat.display_name,
                        feat.name,
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(status_pill(
                                if inst {
                                    tr(lang, "已安装", "已安裝", "Installed")
                                } else {
                                    tr(lang, "未安装", "未安裝", "Not installed")
                                },
                                inst,
                                cx,
                            ))
                            .child(if inst {
                                danger_action_button(
                                    SharedString::from(format!("optf-rm-{}", i)),
                                    tr(lang, "卸载", "解除安裝", "Uninstall"),
                                    None,
                                    cx,
                                    cx.listener(move |this, _, _, cx| {
                                        if this.optional_feature_busy.is_some() {
                                            return;
                                        }
                                        this.optional_feature_busy = Some(disp.clone());
                                        cx.notify();
                                        let fn_bg = fname.clone();
                                        let d_bg = disp.clone();
                                        cx.spawn(async move |this, cx| {
                                            let (res, list) = cx
                                                .background_executor()
                                                .spawn(async move {
                                                    let r = pers_apps_full::set_optional_feature(&fn_bg, false);
                                                    (r, pers_apps_full::query_optional_features())
                                                })
                                                .await;
                                            let _ = this.update(cx, |this, cx| {
                                                let l = this.lang();
                                                this.optional_feature_busy = None;
                                                this.optional_features = list;
                                                match res {
                                                    Ok(()) => this.toast_ok(
                                                        tr_owned(
                                                            l,
                                                            format!("已卸载可选功能「{}」", d_bg),
                                                            format!("已解除安裝選用功能「{}」", d_bg),
                                                            format!("Uninstalled feature \"{}\"", d_bg),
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
                            } else {
                                primary_action_button(
                                    SharedString::from(format!("optf-add-{}", i)),
                                    tr(lang, "安装", "安裝", "Install"),
                                    None,
                                    cx,
                                    cx.listener(move |this, _, _, cx| {
                                        if this.optional_feature_busy.is_some() {
                                            return;
                                        }
                                        this.optional_feature_busy = Some(disp.clone());
                                        cx.notify();
                                        let fn_bg = fname.clone();
                                        let d_bg = disp.clone();
                                        cx.spawn(async move |this, cx| {
                                            let (res, list) = cx
                                                .background_executor()
                                                .spawn(async move {
                                                    let r = pers_apps_full::set_optional_feature(&fn_bg, true);
                                                    (r, pers_apps_full::query_optional_features())
                                                })
                                                .await;
                                            let _ = this.update(cx, |this, cx| {
                                                let l = this.lang();
                                                this.optional_feature_busy = None;
                                                this.optional_features = list;
                                                match res {
                                                    Ok(()) => this.toast_ok(
                                                        tr_owned(
                                                            l,
                                                            format!("已安装可选功能「{}」", d_bg),
                                                            format!("已安裝選用功能「{}」", d_bg),
                                                            format!("Installed feature \"{}\"", d_bg),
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
                            }),
                        i + 1 == len,
                        cx,
                    ));
                }
                if len == 0 {
                    c = c.child(setting_row(
                        tr(lang, "当前筛选条件下暂无可选功能", "目前篩選條件下尚無選用功能", "No optional features match this filter"),
                        "",
                        div(),
                        true,
                        cx,
                    ));
                }
                c
            }
        }
        AppsTab::Aliases => {
            if !app.app_aliases_loaded {
                loading_box(
                    tr(lang, "正在读取命令行别名", "正在讀取命令列別名", "Loading App Execution Aliases"),
                    tr(lang, "扫描 WindowsApps 命令行快捷入口...", "正在掃描 WindowsApps 命令列捷徑...", "Scanning WindowsApps command aliases..."),
                    cx,
                )
            } else {
                let filtered: Vec<_> = app
                    .app_aliases
                    .iter()
                    .filter(|a| filter.is_empty() || a.exe_name.to_lowercase().contains(&filter))
                    .cloned()
                    .collect();
                let mut c = card(cx).child(setting_row(
                    tr(lang, "什么是命令行别名（应用执行别名）？", "什麼是命令列別名（應用程式執行別名）？", "What are App Execution Aliases?"),
                    tr(
                        lang,
                        "控制在终端（CMD / PowerShell）或 Win + R 中输入命令（如 python.exe、wt.exe、notepad.exe）时启动哪个应用。最常见用途：关闭微软商店占位的 python.exe / python3.exe，防止输入 python 时误打开微软商店。",
                        "控制在終端機（CMD / PowerShell）或 Win + R 輸入命令（如 python.exe、wt.exe、notepad.exe）時啟動哪個應用程式。最常見用途：關閉市集佔位的 python.exe，避免誤開 Microsoft Store。",
                        "Controls which app runs when typing commands like python.exe, wt.exe, or notepad.exe in Terminal or Win+R. Common tip: turn off the Microsoft Store python.exe stub if you installed Python manually.",
                    ),
                    status_pill(
                        tr_owned(
                            lang,
                            format!("共 {} 项", filtered.len()),
                            format!("共 {} 項", filtered.len()),
                            format!("{} total", filtered.len()),
                        ),
                        true,
                        cx,
                    ),
                    filtered.is_empty(),
                    cx,
                ));
                let len = filtered.len();
                for (i, al) in filtered.into_iter().enumerate() {
                    let exe = al.exe_name.clone();
                    c = c.child(switch_row(
                        SharedString::from(format!("alias-sw-{}", i)),
                        al.exe_name,
                        al.path,
                        al.enabled,
                        i + 1 == len,
                        cx,
                        cx.listener(move |_this, checked: &bool, _, cx| {
                            let en = *checked;
                            let nm = exe.clone();
                            cx.spawn(async move |this, cx| {
                                let nm_bg = nm.clone();
                                let (res, list) = cx
                                    .background_executor()
                                    .spawn(async move {
                                        let r = pers_apps_full::set_app_execution_alias(&nm_bg, en);
                                        (r, pers_apps_full::query_app_execution_aliases())
                                    })
                                    .await;
                                let _ = this.update(cx, |this, cx| {
                                    let l = this.lang();
                                    this.app_aliases = list;
                                    match res {
                                        Ok(()) => this.toast_ok(
                                            tr_owned(
                                                l,
                                                format!("命令行别名 {} 已{}", nm, if en { "启用" } else { "禁用" }),
                                                format!("命令列別名 {} 已{}", nm, if en { "啟用" } else { "停用" }),
                                                format!("Alias {} {}", nm, if en { "enabled" } else { "disabled" }),
                                            ),
                                            cx,
                                        ),
                                        Err(e) => this.toast_err(format!("{}", e), cx),
                                    }
                                });
                            })
                            .detach();
                        }),
                    ));
                }
                if len == 0 {
                    c = c.child(setting_row(
                        tr(lang, "未发现匹配的命令行别名", "找不到相符的命令列別名", "No matching app aliases"),
                        "",
                        div(),
                        true,
                        cx,
                    ));
                }
                c
            }
        }
    };

    let opt_banner = app.optional_feature_busy.as_ref().map(|nm| {
        progress_banner(
            tr_owned(
                lang,
                format!("正在配置 Windows 可选功能「{}」", nm),
                format!("正在設定 Windows 選用功能「{}」", nm),
                format!("Configuring optional feature \"{}\"", nm),
            ),
            tr(
                lang,
                "DISM 正在后台静默下载或移除组件，请耐心等待...",
                "DISM 正在背景靜默下載或移除元件，請耐心等候...",
                "DISM is silently configuring the capability in background...",
            ),
            55.0,
            cx,
        )
    });

    let uninstall_banner = app
        .uninstall_progress
        .as_ref()
        .map(|(title, desc, pct)| progress_banner(title.clone(), desc.clone(), *pct, cx));

    v_flex()
        .w_full()
        .child(page_header(
            NavPage::Apps.title_loc(lang),
            NavPage::Apps.subtitle_loc(lang),
            Some(
                styled_input(
                    &app.apps_filter_input,
                    Some(INPUT_W),
                    Some(IconName::Search),
                    false,
                    cx,
                )
                .into_any_element(),
            ),
            cx,
        ))
        .when_some(uninstall_banner, |el, b| el.child(b))
        .when_some(opt_banner, |el, b| el.child(b))
        .child(tabs)
        .child(list_card)
        .into_any_element()
}
