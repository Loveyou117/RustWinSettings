use crate::app::{AppsTab, SettingsApp};
use crate::ui::{card, page_header, setting_row, status_pill, switch_row, tab_strip};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::{ActiveTheme, Icon, Sizable as _, h_flex, v_flex};
use gpui_kit::*;
use rws_core::NavPage;
use rws_win_api::{apps, native_pages};

pub fn render(
    app: &mut SettingsApp,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let filter = app.apps_filter_input.read(cx).value().to_string().to_lowercase();
    let entity = cx.entity().clone();

    let tabs = tab_strip(
        "apps-tab",
        &[
            (AppsTab::Startup, "开机启动"),
            (AppsTab::Installed, "桌面应用"),
            (AppsTab::StoreApps, "商店应用 (MSIX)"),
            (AppsTab::Services, "Windows 服务"),
            (AppsTab::Defaults, "默认关联"),
        ],
        app.apps_tab,
        cx,
        move |tab, _, app_cx| {
            entity.update(app_cx, |this, cx| {
                this.apps_tab = tab;
                this.hydrate_page_if_needed(NavPage::Apps, cx);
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
            let mut c = card(cx);
            let len = filtered.len();
            for (i, item) in filtered.into_iter().enumerate() {
                let item_clone = item.clone();
                c = c.child(switch_row(
                    SharedString::from(format!("st-item-{}-{}", i, item.name)),
                    format!("{} [{}]", item.name, item.scope),
                    item.command.clone(),
                    item.enabled,
                    i + 1 == len,
                    cx,
                    cx.listener(move |this, checked: &bool, _, cx| {
                        let b = *checked;
                        let it = item_clone.clone();
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move { apps::set_startup_item_enabled(&it, b) })
                                .await;
                            let items = apps::query_startup_items();
                            let _ = this.update(cx, |this, cx| {
                                this.startup_items = items;
                                match res {
                                    Ok(()) => this.toast_ok("已更新开机启动项状态", cx),
                                    Err(e) => this.toast_err(format!("{}", e), cx),
                                }
                            });
                        })
                        .detach();
                    }),
                ));
            }
            if len == 0 {
                c = c.child(setting_row("没有匹配的开机启动项", "", div(), true, cx));
            }
            c
        }
        AppsTab::Installed => {
            let filtered: Vec<_> = app
                .installed_apps
                .iter()
                .filter(|a| {
                    filter.is_empty()
                        || a.name.to_lowercase().contains(&filter)
                        || a.publisher.to_lowercase().contains(&filter)
                })
                .take(80)
                .cloned()
                .collect();
            let mut c = card(cx);
            let len = filtered.len();
            for (i, item) in filtered.into_iter().enumerate() {
                let cmd = item.uninstall_cmd.clone();
                let app_name = item.name.clone();
                let meta = match (item.publisher.is_empty(), item.version.is_empty()) {
                    (false, false) => format!("{} · v{}", item.publisher, item.version),
                    (false, true) => item.publisher.clone(),
                    (true, false) => format!("v{}", item.version),
                    (true, true) => "Win32 桌面应用".into(),
                };
                c = c.child(setting_row(
                    item.name,
                    meta,
                    Button::new(SharedString::from(format!("uninst-{}", i)))
                        .danger()
                        .xsmall()
                        .label("卸载")
                        .on_click(cx.listener(move |this, _, _, cx| match apps::launch_uninstaller(&cmd) {
                            Ok(()) => this.toast_ok(format!("已启动「{}」卸载程序", app_name), cx),
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        })),
                    i + 1 == len,
                    cx,
                ));
            }
            if len == 0 {
                c = c.child(setting_row(
                    if app.installed_apps.is_empty() {
                        "正在后台扫描已安装桌面应用..."
                    } else {
                        "没有匹配应用"
                    },
                    "",
                    div(),
                    true,
                    cx,
                ));
            }
            c
        }
        AppsTab::StoreApps => {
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
                    Button::new(SharedString::from(format!("msix-rm-{}", i)))
                        .danger()
                        .xsmall()
                        .label("移除包")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let f = full.clone();
                            let d = disp.clone();
                            cx.spawn(async move |this, cx| {
                                let res = cx
                                    .background_executor()
                                    .spawn(async move { native_pages::remove_msix_app(&f) })
                                    .await;
                                let list = native_pages::query_msix_apps();
                                let _ = this.update(cx, |this, cx| {
                                    this.msix_apps = list;
                                    match res {
                                        Ok(()) => this.toast_ok(format!("已移除商店应用「{}」", d), cx),
                                        Err(e) => this.toast_err(format!("{}", e), cx),
                                    }
                                });
                            })
                            .detach();
                        })),
                    i + 1 == len,
                    cx,
                ));
            }
            if len == 0 {
                c = c.child(setting_row(
                    if app.msix_apps.is_empty() {
                        "正在后台读取 MSIX / 商店应用列表..."
                    } else {
                        "没有匹配的商店应用"
                    },
                    "",
                    div(),
                    true,
                    cx,
                ));
            }
            c
        }
        AppsTab::Services => {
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
                            if running { "运行中" } else { "已停止" },
                            running,
                            cx,
                        ))
                        .child(
                            Button::new(SharedString::from(format!("svc-act-{}", i)))
                                .secondary()
                                .xsmall()
                                .label(if running { "停止" } else { "启动" })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let sn = svc_name.clone();
                                    let sd = svc_disp.clone();
                                    cx.spawn(async move |this, cx| {
                                        let res = cx
                                            .background_executor()
                                            .spawn(async move {
                                                apps::set_service_running(&sn, !running)
                                            })
                                            .await;
                                        let svcs = apps::query_services();
                                        let _ = this.update(cx, |this, cx| {
                                            this.services = svcs;
                                            match res {
                                                Ok(()) => this.toast_ok(
                                                    format!(
                                                        "服务「{}」已{}",
                                                        sd,
                                                        if !running { "启动" } else { "停止" }
                                                    ),
                                                    cx,
                                                ),
                                                Err(e) => this.toast_err(format!("{}", e), cx),
                                            }
                                        });
                                    })
                                    .detach();
                                })),
                        ),
                    i + 1 == len,
                    cx,
                ));
            }
            if len == 0 {
                c = c.child(setting_row("正在加载 Windows 服务...", "", div(), true, cx));
            }
            c
        }
        AppsTab::Defaults => {
            let mut c = card(cx);
            let len = app.default_assocs.len();
            for (i, (label, prog_id)) in app.default_assocs.iter().enumerate() {
                c = c.child(setting_row(
                    *label,
                    "当前系统 UserChoice 关联程序",
                    status_pill(prog_id.clone(), true, cx),
                    i + 1 == len,
                    cx,
                ));
            }
            c
        }
    };

    v_flex()
        .w_full()
        .child(page_header(
            "应用",
            "全原生管理开机启动、Win32 与 MSIX 商店应用卸载、Windows 服务与默认协议关联",
            Some(
                div().w(px(260.0)).child(
                    Input::new(&app.apps_filter_input).small().prefix(
                        Icon::new(IconName::Search)
                            .xsmall()
                            .text_color(cx.theme().muted_foreground),
                    ),
                )
                .into_any_element(),
            ),
            cx,
        ))
        .child(tabs)
        .child(list_card)
        .into_any_element()
}
