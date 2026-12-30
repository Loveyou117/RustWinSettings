use crate::app::{SettingsApp, SuiteTab};
use crate::ui::{
    card, page_header, progress_bar, section_title, segmented_options, setting_row, status_pill,
    switch_row, tab_strip,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, Icon, Sizable as _, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_shell_suite::{
    SuiteApp, argus, arke, backup_all_suite_configs, process::format_bytes, smooth,
};
use rws_win_api::{integration, open_folder};

pub fn render(
    app: &mut SettingsApp,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let entity = cx.entity().clone();
    let tabs = tab_strip(
        "suite-tab",
        &[
            (SuiteTab::Takeover, "系统接管 & 一键安装"),
            (SuiteTab::Smooth, "Smooth 任务栏"),
            (SuiteTab::Argus, "Argus 任务管理器"),
            (SuiteTab::Arke, "Arke 资源管理器"),
        ],
        app.suite_tab,
        cx,
        move |tab, _, app_cx| {
            entity.update(app_cx, |this, cx| {
                this.suite_tab = tab;
                cx.notify();
            });
        },
    );

    let install_banner = app.suite_installing.as_ref().map(|prog| {
        v_flex()
            .w_full()
            .p_4()
            .mb_4()
            .rounded(cx.theme().radius_lg)
            .border_1()
            .border_color(cx.theme().primary.opacity(0.45))
            .bg(cx.theme().primary.opacity(0.08))
            .gap_2()
            .child(
                h_flex()
                    .items_center()
                    .justify_between()
                    .child(
                        h_flex()
                            .items_center()
                            .gap_2()
                            .child(
                                Icon::new(IconName::Download)
                                    .small()
                                    .text_color(cx.theme().primary),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .font_semibold()
                                    .text_color(cx.theme().foreground)
                                    .child(prog.label.clone()),
                            ),
                    )
                    .child(status_pill("下载并安装中...", true, cx)),
            )
            .child(progress_bar(prog.percent, cx))
    });

    let body = match app.suite_tab {
        SuiteTab::Takeover => render_takeover(app, cx),
        SuiteTab::Smooth => render_smooth(app, cx),
        SuiteTab::Argus => render_argus(app, cx),
        SuiteTab::Arke => render_arke(app, cx),
    };

    v_flex()
        .w_full()
        .child(page_header(
            "Rust 套件与系统接管",
            "接管 Win + I / ms-settings: 替代默认设置，一键下载安装并统一管理 Argus / Arke / Smooth",
            Some(
                Button::new("suite-refresh")
                    .secondary()
                    .small()
                    .icon(IconName::RefreshCw)
                    .label("重新扫描")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.refresh_suite(cx);
                        this.toast_ok("已重新扫描接管与套件状态", cx);
                    }))
                    .into_any_element(),
            ),
            cx,
        ))
        .child(tabs)
        .when_some(install_banner, |el, b| el.child(b))
        .child(body)
        .into_any_element()
}

fn not_installed_banner(
    suite: SuiteApp,
    desc: &'static str,
    deploy_note: &'static str,
    busy: bool,
    cx: &mut Context<SettingsApp>,
) -> Div {
    let btn_id = match suite {
        SuiteApp::Argus => "install-banner-argus",
        SuiteApp::Arke => "install-banner-arke",
        SuiteApp::Smooth => "install-banner-smooth",
    };
    v_flex()
        .w_full()
        .p_5()
        .mb_4()
        .rounded(cx.theme().radius_lg)
        .border_1()
        .border_color(cx.theme().primary.opacity(0.35))
        .bg(cx.theme().primary.opacity(0.06))
        .gap_3()
        .child(
            h_flex()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    v_flex()
                        .gap_1()
                        .child(
                            div()
                                .text_base()
                                .font_semibold()
                                .text_color(cx.theme().foreground)
                                .child(format!("未检测到本机安装 {}", suite.display_name())),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(desc),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().primary)
                                .child(deploy_note),
                        ),
                )
                .child(
                    Button::new(btn_id)
                        .primary()
                        .icon(IconName::Download)
                        .label(if busy {
                            "正在安装..."
                        } else {
                            "一键下载并安装"
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.start_install_suite_app(suite, cx);
                        })),
                ),
        )
}

fn render_takeover(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
    let smooth_bound = !app.smooth.config.tool_settings.trim().is_empty();
    let busy = app.suite_installing.is_some();

    v_flex()
        .w_full()
        .child(section_title("替换 Windows 默认设置（100% 用户态可逆，随时还原）", cx))
        .child(
            card(cx)
                .child(switch_row(
                    "tk-win-i",
                    "接管 Win + I 快捷键（rws-hotkey 守护）",
                    if app.integration.daemon_exe_exists {
                        "按 Win + I 瞬间唤起或秒开 RustWinSettings，拦截 Windows 原生慢速设置；后台仅占约 2 MB 内存"
                    } else {
                        "未发现同目录下的 rws-hotkey.exe，请使用安装包或完整发布版运行"
                    },
                    app.integration.hotkey_daemon_running,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        this.set_win_i_interception(*checked, cx);
                    }),
                ))
                .child(switch_row(
                    "tk-autostart",
                    "开机自启 Win + I 拦截守护",
                    "写入 HKCU\\...\\Run，开机后按 Win + I 即可直接唤起本软件",
                    app.integration.hotkey_autostart,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        match integration::set_hotkey_autostart(*checked) {
                            Ok(()) => {
                                this.config.autostart_hotkey_daemon = *checked;
                                this.save_config_async(cx);
                                this.integration = integration::query_integration_state();
                                this.toast_ok("已更新热键守护开机自启", cx);
                            }
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        }
                    }),
                ))
                .child(switch_row(
                    "tk-ms-proto",
                    "接管 ms-settings: 协议（HKCU 用户级）",
                    "其他应用打开 ms-settings:... 时自动路由至本软件对应分区，不改动 System32",
                    app.integration.ms_settings_intercepted,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        match integration::set_ms_settings_intercepted(*checked) {
                            Ok(()) => {
                                this.config.intercept_ms_settings = *checked;
                                this.save_config_async(cx);
                                this.integration = integration::query_integration_state();
                                this.toast_ok(
                                    if *checked {
                                        "已接管 ms-settings: 协议"
                                    } else {
                                        "已恢复默认 ms-settings: 协议"
                                    },
                                    cx,
                                );
                            }
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        }
                    }),
                ))
                .child(setting_row(
                    "绑定为 Smooth 默认「设置」程序 ([tools].settings)",
                    if smooth_bound {
                        format!("当前已绑定：{}", app.smooth.config.tool_settings)
                    } else {
                        "一键写入 Smooth config.toml，点击任务栏设置入口即启动本软件".into()
                    },
                    h_flex()
                        .gap_2()
                        .child(
                            Button::new("bind-smooth-settings")
                                .primary()
                                .small()
                                .label(if smooth_bound { "更新绑定" } else { "一键绑定" })
                                .on_click(cx.listener(|this, _, _, cx| {
                                    match smooth::bind_this_app_as_smooth_settings() {
                                        Ok(path) => {
                                            this.smooth.config.tool_settings = path.clone();
                                            this.toast_ok(
                                                format!("已写入 Smooth [tools].settings = {}", path),
                                                cx,
                                            );
                                        }
                                        Err(e) => this.toast_err(format!("{}", e), cx),
                                    }
                                })),
                        )
                        .when(smooth_bound, |row| {
                            row.child(
                                Button::new("unbind-smooth-settings")
                                    .ghost()
                                    .small()
                                    .label("解除")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        match smooth::clear_smooth_settings_binding() {
                                            Ok(()) => {
                                                this.smooth.config.tool_settings.clear();
                                                this.toast_ok("已解除 Smooth 设置绑定", cx);
                                            }
                                            Err(e) => this.toast_err(format!("{}", e), cx),
                                        }
                                    })),
                            )
                        }),
                    false,
                    cx,
                ))
                .child(setting_row(
                    "安全应急还原（命令行也支持 --restore-settings）",
                    "一键停止 Win + I 守护、清理自启项与 ms-settings: 接管，完全恢复 Windows 默认行为",
                    h_flex()
                        .gap_2()
                        .child(
                            Button::new("tk-open-orig")
                                .secondary()
                                .small()
                                .label("打开原版设置")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Err(e) = integration::open_true_native_settings() {
                                        this.toast_err(format!("{}", e), cx);
                                    }
                                })),
                        )
                        .child(
                            Button::new("tk-restore-all")
                                .danger()
                                .small()
                                .label("一键全部还原")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    let _ = integration::restore_all_native_settings();
                                    let _ = smooth::clear_smooth_settings_binding();
                                    this.config.intercept_win_i = false;
                                    this.config.intercept_ms_settings = false;
                                    this.config.autostart_hotkey_daemon = false;
                                    this.save_config_async(cx);
                                    this.refresh_suite(cx);
                                    this.toast_ok("已安全还原所有 Windows 默认设置入口", cx);
                                })),
                        ),
                    true,
                    cx,
                )),
        )
        .child(section_title(
            "Rust 桌面三件套：一键下载安装（自动清理安装包 / 绿色版自动部署与建快捷方式）",
            cx,
        ))
        .child(
            card(cx)
                .child(setting_row(
                    "Argus — 高性能任务管理器 (Ray-lea/Argus)",
                    if app.argus.installed {
                        format!(
                            "已安装 · 内存 {:.1} MB · 历史缓存 {}",
                            app.argus.process.total_mem_mb,
                            format_bytes(app.argus.history_bytes)
                        )
                    } else {
                        "未安装 · 点击一键下载官方 Setup 安装包，装完自动删除安装包".into()
                    },
                    h_flex()
                        .gap_2()
                        .child(status_pill(
                            if app.argus.process.running {
                                "运行中"
                            } else if app.argus.installed {
                                "已安装"
                            } else {
                                "未安装"
                            },
                            app.argus.process.running,
                            cx,
                        ))
                        .when(!app.argus.installed, |row| {
                            row.child(
                                Button::new("ov-ag-install")
                                    .primary()
                                    .xsmall()
                                    .icon(IconName::Download)
                                    .label(if busy { "安装中..." } else { "一键安装" })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.start_install_suite_app(SuiteApp::Argus, cx);
                                    })),
                            )
                        })
                        .when(app.argus.installed, |row| {
                            row.child(
                                Button::new("ov-ag-go")
                                    .secondary()
                                    .xsmall()
                                    .label("去配置")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.suite_tab = SuiteTab::Argus;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("ov-ag-upd")
                                    .ghost()
                                    .xsmall()
                                    .label("重装/更新")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.start_install_suite_app(SuiteApp::Argus, cx);
                                    })),
                            )
                        }),
                    false,
                    cx,
                ))
                .child(setting_row(
                    "Arke — GPUI 资源管理器 (Koimsurai/Arke)",
                    if app.arke.installed {
                        format!(
                            "已安装 · 内存 {:.1} MB · 索引缓存 {}",
                            app.arke.process.total_mem_mb,
                            format_bytes(app.arke.index_cache_bytes)
                        )
                    } else {
                        "未安装 · 点击一键下载官方 Setup 安装包，装完自动删除安装包".into()
                    },
                    h_flex()
                        .gap_2()
                        .child(status_pill(
                            if app.arke.process.running {
                                "运行中"
                            } else if app.arke.installed {
                                "已安装"
                            } else {
                                "未安装"
                            },
                            app.arke.process.running,
                            cx,
                        ))
                        .when(!app.arke.installed, |row| {
                            row.child(
                                Button::new("ov-ak-install")
                                    .primary()
                                    .xsmall()
                                    .icon(IconName::Download)
                                    .label(if busy { "安装中..." } else { "一键安装" })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.start_install_suite_app(SuiteApp::Arke, cx);
                                    })),
                            )
                        })
                        .when(app.arke.installed, |row| {
                            row.child(
                                Button::new("ov-ak-go")
                                    .secondary()
                                    .xsmall()
                                    .label("去配置")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.suite_tab = SuiteTab::Arke;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("ov-ak-upd")
                                    .ghost()
                                    .xsmall()
                                    .label("重装/更新")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.start_install_suite_app(SuiteApp::Arke, cx);
                                    })),
                            )
                        }),
                    false,
                    cx,
                ))
                .child(setting_row(
                    "Smooth — 原生任务栏壳层 (fursonek/smooth)",
                    if app.smooth.installed {
                        format!(
                            "已安装 · 内存 {:.1} MB · {} · 材质 {}",
                            app.smooth.process.total_mem_mb,
                            app.smooth.config.edge,
                            app.smooth.config.glass
                        )
                    } else {
                        "未安装 · 绿色版自动新建 C:\\Program Files\\Smooth\\ 部署并创建桌面+开始菜单快捷方式".into()
                    },
                    h_flex()
                        .gap_2()
                        .child(status_pill(
                            if app.smooth.process.running {
                                "运行中"
                            } else if app.smooth.installed {
                                "已安装"
                            } else {
                                "未安装"
                            },
                            app.smooth.process.running,
                            cx,
                        ))
                        .when(!app.smooth.installed, |row| {
                            row.child(
                                Button::new("ov-sm-install")
                                    .primary()
                                    .xsmall()
                                    .icon(IconName::Download)
                                    .label(if busy { "安装中..." } else { "一键部署" })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.start_install_suite_app(SuiteApp::Smooth, cx);
                                    })),
                            )
                        })
                        .when(app.smooth.installed, |row| {
                            row.child(
                                Button::new("ov-sm-go")
                                    .secondary()
                                    .xsmall()
                                    .label("去配置")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.suite_tab = SuiteTab::Smooth;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("ov-sm-upd")
                                    .ghost()
                                    .xsmall()
                                    .label("更新绿色版")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.start_install_suite_app(SuiteApp::Smooth, cx);
                                    })),
                            )
                        }),
                    false,
                    cx,
                ))
                .child(setting_row(
                    "一键备份全套 Rust 桌面配置快照",
                    "打包 Argus + Arke + Smooth 所有 JSON / TOML 配置文件",
                    Button::new("suite-backup-all")
                        .primary()
                        .small()
                        .icon(IconName::Save)
                        .label("立即备份")
                        .on_click(cx.listener(|this, _, _, cx| match backup_all_suite_configs() {
                            Ok(dest) => {
                                let s = dest.display().to_string();
                                let _ = open_folder(&s);
                                this.toast_ok(format!("备份完成：{}", s), cx);
                            }
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        })),
                    true,
                    cx,
                )),
        )
}

fn render_smooth(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
    let cfg = &app.smooth.config;
    let cfg_dir = app
        .smooth
        .config_path
        .parent()
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    let busy = app.suite_installing.is_some();
    let missing_banner = (!app.smooth.installed).then(|| {
        not_installed_banner(
            SuiteApp::Smooth,
            "Smooth 是极轻量的 Rust 原生 Windows 任务栏与灵动岛弹窗替代方案。",
            "绿色单文件版：自动在 C:\\Program Files\\Smooth\\ 创建目录部署、清理临时下载并生成桌面/开始菜单快捷方式",
            busy,
            cx,
        )
    });

    let smooth_bool = |sec: &'static str, key: &'static str, label: &'static str| {
        cx.listener(move |_this, checked: &bool, _, cx| {
            let v = *checked;
            cx.spawn(async move |this, cx| {
                let res = cx
                    .background_executor()
                    .spawn(async move {
                        smooth::set_smooth_bool(sec, key, v).map(|_| smooth::inspect_smooth())
                    })
                    .await;
                let _ = this.update(cx, |this, cx| match res {
                    Ok(st) => {
                        this.smooth = st;
                        this.toast_ok(format!("Smooth [{}].{} ({}) 已保存", sec, key, label), cx);
                    }
                    Err(e) => this.toast_err(format!("{}", e), cx),
                });
            })
            .detach();
        })
    };

    let smooth_str = |sec: &'static str, key: &'static str| {
        let entity = cx.entity().clone();
        move |val: &'static str, _w: &mut Window, app_cx: &mut App| {
            entity.update(app_cx, |this, cx| {
                cx.spawn(async move |this, cx| {
                    let res = cx
                        .background_executor()
                        .spawn(async move {
                            smooth::set_smooth_str(sec, key, val).map(|_| smooth::inspect_smooth())
                        })
                        .await;
                    let _ = this.update(cx, |this, cx| match res {
                        Ok(st) => {
                            this.smooth = st;
                            this.toast_ok(format!("Smooth [{}].{} 已改为 {}", sec, key, val), cx);
                        }
                        Err(e) => this.toast_err(format!("{}", e), cx),
                    });
                })
                .detach();
            });
        }
    };

    v_flex()
        .w_full()
        .when_some(missing_banner, |el, b| el.child(b))
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .mb_3()
                .child(status_pill(
                    if app.smooth.process.running {
                        format!("Smooth 运行中 · {:.1} MB", app.smooth.process.total_mem_mb)
                    } else if app.smooth.installed {
                        "Smooth 已安装（未运行）".into()
                    } else {
                        "Smooth 未安装".into()
                    },
                    app.smooth.process.running,
                    cx,
                ))
                .child(
                    h_flex()
                        .gap_2()
                        .child(
                            Button::new("sm-open-dir")
                                .ghost()
                                .small()
                                .icon(IconName::FolderOpen)
                                .label("打开目录")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let Err(e) = open_folder(&cfg_dir) {
                                        this.toast_err(format!("{}", e), cx);
                                    }
                                })),
                        )
                        .child(
                            Button::new("sm-download-upd")
                                .secondary()
                                .small()
                                .icon(IconName::Download)
                                .label("获取最新版")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.start_install_suite_app(SuiteApp::Smooth, cx);
                                })),
                        )
                        .child(
                            Button::new("sm-restart")
                                .primary()
                                .small()
                                .icon(IconName::RotateCcw)
                                .label("重启 Smooth 生效")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    cx.spawn(async move |this, cx| {
                                        let res = cx
                                            .background_executor()
                                            .spawn(async { smooth::restart_smooth() })
                                            .await;
                                        let _ = this.update(cx, |this, cx| match res {
                                            Ok(()) => {
                                                this.refresh_suite(cx);
                                                this.toast_ok("Smooth 已重新启动", cx);
                                            }
                                            Err(e) => this.toast_err(format!("{}", e), cx),
                                        });
                                    })
                                    .detach();
                                })),
                        ),
                ),
        )
        .child(section_title("[general] 接管与全局热键", cx))
        .child(
            card(cx)
                .child(switch_row(
                    "sm-replace",
                    "替换原生任务栏 (replace_taskbar)",
                    "隐藏 Windows 原生任务栏并由 Smooth 接管",
                    cfg.replace_taskbar,
                    false,
                    cx,
                    smooth_bool("general", "replace_taskbar", "替换任务栏"),
                ))
                .child(switch_row(
                    "sm-winkey",
                    "接管 Win 键 (win_key)",
                    "按下 Win 键唤出 Smooth 开始与搜索面板",
                    cfg.win_key,
                    false,
                    cx,
                    smooth_bool("general", "win_key", "Win 键"),
                ))
                .child(switch_row(
                    "sm-alttab",
                    "接管 Alt+Tab (alt_tab)",
                    "使用 Smooth 流畅窗口切换器",
                    cfg.alt_tab,
                    false,
                    cx,
                    smooth_bool("general", "alt_tab", "Alt+Tab"),
                ))
                .child(setting_row(
                    "时钟制式 (clock)",
                    "切换 24 小时制或 12 小时制",
                    segmented_options(
                        "sm-clock",
                        &[("h24", "24 小时制"), ("h12", "12 小时制")],
                        &cfg.clock,
                        cx,
                        smooth_str("general", "clock"),
                    ),
                    true,
                    cx,
                )),
        )
        .child(section_title("[look] & [bar] 视觉材质与停靠", cx))
        .child(
            card(cx)
                .child(setting_row(
                    "颜色主题 (theme)",
                    "跟随系统、深色或浅色",
                    segmented_options(
                        "sm-theme",
                        &[("auto", "跟随系统"), ("dark", "深色"), ("light", "浅色")],
                        &cfg.theme,
                        cx,
                        smooth_str("look", "theme"),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    "背景材质 (glass)",
                    "实色、亚克力、云母或通透玻璃",
                    segmented_options(
                        "sm-glass",
                        &[
                            ("solid", "实色"),
                            ("acrylic", "亚克力"),
                            ("mica", "云母"),
                            ("clear", "通透"),
                        ],
                        &cfg.glass,
                        cx,
                        smooth_str("look", "glass"),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    "停靠边缘 (edge)",
                    "屏幕底部、顶部、左侧或右侧",
                    segmented_options(
                        "sm-edge",
                        &[
                            ("bottom", "底部"),
                            ("top", "顶部"),
                            ("left", "左侧"),
                            ("right", "右侧"),
                        ],
                        &cfg.edge,
                        cx,
                        smooth_str("bar", "edge"),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    "动画风格 (style)",
                    "调整任务栏与灵动岛弹窗阻尼手感",
                    segmented_options(
                        "sm-style",
                        &[
                            ("springy", "弹性"),
                            ("smooth", "顺滑"),
                            ("snappy", "干脆"),
                        ],
                        &cfg.style,
                        cx,
                        smooth_str("look", "style"),
                    ),
                    false,
                    cx,
                ))
                .child(switch_row(
                    "sm-magnify",
                    "悬停图标放大 (magnify)",
                    "鼠标划过图标时平滑放大",
                    cfg.magnify,
                    false,
                    cx,
                    smooth_bool("bar", "magnify", "悬停放大"),
                ))
                .child(switch_row(
                    "sm-floating",
                    "悬浮岛模式 (floating_panels)",
                    "任务栏脱离屏幕边缘呈悬浮态",
                    cfg.floating_panels,
                    false,
                    cx,
                    smooth_bool("bar", "floating_panels", "悬浮面板"),
                ))
                .child(switch_row(
                    "sm-dnd",
                    "通知勿扰模式 ([alerts].do_not_disturb)",
                    "静默灵动岛弹窗提示",
                    cfg.do_not_disturb,
                    false,
                    cx,
                    smooth_bool("alerts", "do_not_disturb", "勿扰模式"),
                ))
                .child(switch_row(
                    "sm-games",
                    "全屏游戏自动退让 ([games].step_aside)",
                    "检测到全屏游戏时自动隐藏降干扰",
                    cfg.games_step_aside,
                    true,
                    cx,
                    smooth_bool("games", "step_aside", "游戏退让"),
                )),
        )
}

fn render_argus(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
    let cfg = &app.argus.config;
    let cfg_dir = app.argus.config_dir.display().to_string();
    let local_dir = app.argus.local_dir.display().to_string();
    let busy = app.suite_installing.is_some();
    let missing_banner = (!app.argus.installed).then(|| {
        not_installed_banner(
            SuiteApp::Argus,
            "Argus 是 Rust + GPUI 构建的现代任务管理器，支持实时硬件传感器与 IFEO 无缝替换 TaskMgr。",
            "官方安装包模式：从 Ray-lea/Argus 自动下载安装程序执行，安装完成后自动删除安装包",
            busy,
            cx,
        )
    });

    let set_pref = |key: &'static str| {
        let entity = cx.entity().clone();
        move |val: &'static str, _w: &mut Window, app_cx: &mut App| {
            entity.update(app_cx, |this, cx| {
                cx.spawn(async move |this, cx| {
                    let res = cx
                        .background_executor()
                        .spawn(async move {
                            argus::set_argus_pref_string(key, val)
                                .map(|_| argus::inspect_argus_fast())
                        })
                        .await;
                    let _ = this.update(cx, |this, cx| match res {
                        Ok(st) => {
                            this.argus = st;
                            this.toast_ok(format!("Argus {} 已设为 {}", key, val), cx);
                        }
                        Err(e) => this.toast_err(format!("{}", e), cx),
                    });
                })
                .detach();
            });
        }
    };

    v_flex()
        .w_full()
        .when_some(missing_banner, |el, b| el.child(b))
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .mb_3()
                .child(status_pill(
                    if app.argus.process.running {
                        format!(
                            "Argus 运行中 · {} 个进程 · {:.1} MB",
                            app.argus.process.pids.len(),
                            app.argus.process.total_mem_mb
                        )
                    } else if app.argus.installed {
                        "Argus 已安装（未运行）".into()
                    } else {
                        "Argus 未安装".into()
                    },
                    app.argus.process.running,
                    cx,
                ))
                .child(
                    h_flex()
                        .gap_2()
                        .child(
                            Button::new("ag-open-cfg")
                                .ghost()
                                .small()
                                .icon(IconName::FolderOpen)
                                .label("配置目录")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let Err(e) = open_folder(&cfg_dir) {
                                        this.toast_err(format!("{}", e), cx);
                                    }
                                })),
                        )
                        .child(
                            Button::new("ag-download-upd")
                                .secondary()
                                .small()
                                .icon(IconName::Download)
                                .label("获取最新版")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.start_install_suite_app(SuiteApp::Argus, cx);
                                })),
                        )
                        .child(
                            Button::new("ag-launch")
                                .primary()
                                .small()
                                .icon(IconName::Play)
                                .label("打开 Argus")
                                .on_click(cx.listener(|this, _, _, cx| match argus::launch_argus() {
                                    Ok(()) => this.toast_ok("已打开 Argus", cx),
                                    Err(e) => this.toast_err(format!("{}", e), cx),
                                })),
                        ),
                ),
        )
        .child(
            card(cx)
                .child(switch_row(
                    "ag-ifeo",
                    "接管原生任务管理器 (Ctrl+Shift+Esc / IFEO)",
                    app.argus
                        .ifeo_debugger
                        .clone()
                        .unwrap_or_else(|| "关闭后恢复 Windows 原生 taskmgr.exe".into()),
                    app.argus.replaces_taskmgr,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        match argus::set_argus_replace_taskmgr(*checked) {
                            Ok(()) => {
                                this.argus = argus::inspect_argus_fast();
                                this.toast_ok("已更新 Argus IFEO 任务管理器接管", cx);
                            }
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        }
                    }),
                ))
                .child(switch_row(
                    "ag-kernel-sensors",
                    "内核硬件传感器 (kernelSensors)",
                    "采集 CPU 温度与功耗传感器指标",
                    cfg.kernel_sensors,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        match argus::set_argus_kernel_sensors(*checked) {
                            Ok(()) => {
                                this.argus.config.kernel_sensors = *checked;
                                this.toast_ok("已更新 kernelSensors", cx);
                            }
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        }
                    }),
                ))
                .child(setting_row(
                    "导航栏位置 (navPosition)",
                    "顶部导航或侧边导航",
                    segmented_options(
                        "ag-nav",
                        &[("top", "顶部"), ("left", "左侧")],
                        &cfg.nav_position,
                        cx,
                        set_pref("navPosition"),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    "GPU 视图布局 (gpuLayout)",
                    "网格卡片或紧凑列表",
                    segmented_options(
                        "ag-gpu",
                        &[("grid", "网格"), ("list", "列表")],
                        &cfg.gpu_layout,
                        cx,
                        set_pref("gpuLayout"),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    "30 天性能历史数据",
                    format!(
                        "目录：{}（当前占用 {}）",
                        local_dir,
                        format_bytes(app.argus.history_bytes)
                    ),
                    Button::new("ag-open-local")
                        .secondary()
                        .small()
                        .icon(IconName::FolderOpen)
                        .label("打开目录")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Err(e) = open_folder(&local_dir) {
                                this.toast_err(format!("{}", e), cx);
                            }
                        })),
                    true,
                    cx,
                )),
        )
}

fn render_arke(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
    let cfg = &app.arke.config;
    let cfg_dir = app.arke.config_dir.display().to_string();
    let busy = app.suite_installing.is_some();
    let missing_banner = (!app.arke.installed).then(|| {
        not_installed_banner(
            SuiteApp::Arke,
            "Arke 是基于 Rust + GPUI 的超快文件资源管理器，内置高速索引搜索、并行复制与 Win + E 替换。",
            "官方安装包模式：从 Koimsurai/Arke 自动下载 Setup 安装包执行，安装完成后自动删除安装包",
            busy,
            cx,
        )
    });

    let arke_bool = |key: &'static str, label: &'static str| {
        cx.listener(move |_this, checked: &bool, _, cx| {
            let v = *checked;
            cx.spawn(async move |this, cx| {
                let res = cx
                    .background_executor()
                    .spawn(async move {
                        arke::set_arke_bool(key, v).map(|_| arke::inspect_arke_fast())
                    })
                    .await;
                let _ = this.update(cx, |this, cx| match res {
                    Ok(st) => {
                        this.arke = st;
                        this.toast_ok(format!("Arke {} 已更新", label), cx);
                    }
                    Err(e) => this.toast_err(format!("{}", e), cx),
                });
            })
            .detach();
        })
    };

    let arke_str = |key: &'static str| {
        let entity = cx.entity().clone();
        move |val: &'static str, _w: &mut Window, app_cx: &mut App| {
            entity.update(app_cx, |this, cx| {
                cx.spawn(async move |this, cx| {
                    let res = cx
                        .background_executor()
                        .spawn(async move {
                            arke::set_arke_string(key, val).map(|_| arke::inspect_arke_fast())
                        })
                        .await;
                    let _ = this.update(cx, |this, cx| match res {
                        Ok(st) => {
                            this.arke = st;
                            this.toast_ok(format!("Arke {} 已设为 {}", key, val), cx);
                        }
                        Err(e) => this.toast_err(format!("{}", e), cx),
                    });
                })
                .detach();
            });
        }
    };

    v_flex()
        .w_full()
        .when_some(missing_banner, |el, b| el.child(b))
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .mb_3()
                .child(status_pill(
                    if app.arke.process.running {
                        format!(
                            "Arke 运行中 · {:.1} MB · 索引 {}",
                            app.arke.process.total_mem_mb,
                            format_bytes(app.arke.index_cache_bytes)
                        )
                    } else if app.arke.installed {
                        "Arke 已安装（未运行）".into()
                    } else {
                        "Arke 未安装".into()
                    },
                    app.arke.process.running,
                    cx,
                ))
                .child(
                    h_flex()
                        .gap_2()
                        .child(
                            Button::new("ak-open-cfg")
                                .ghost()
                                .small()
                                .icon(IconName::FolderOpen)
                                .label("配置目录")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let Err(e) = open_folder(&cfg_dir) {
                                        this.toast_err(format!("{}", e), cx);
                                    }
                                })),
                        )
                        .child(
                            Button::new("ak-download-upd")
                                .secondary()
                                .small()
                                .icon(IconName::Download)
                                .label("获取最新版")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.start_install_suite_app(SuiteApp::Arke, cx);
                                })),
                        )
                        .child(
                            Button::new("ak-restore-exp")
                                .danger()
                                .small()
                                .label("恢复原生资源管理器")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    match arke::restore_windows_explorer() {
                                        Ok(()) => this.toast_ok("已调用 --restore-explorer", cx),
                                        Err(e) => this.toast_err(format!("{}", e), cx),
                                    }
                                })),
                        )
                        .child(
                            Button::new("ak-restart")
                                .primary()
                                .small()
                                .icon(IconName::RotateCcw)
                                .label("重启 Arke")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    cx.spawn(async move |this, cx| {
                                        let res = cx
                                            .background_executor()
                                            .spawn(async { arke::restart_arke() })
                                            .await;
                                        let _ = this.update(cx, |this, cx| match res {
                                            Ok(()) => {
                                                this.refresh_suite(cx);
                                                this.toast_ok("已重启 Arke", cx);
                                            }
                                            Err(e) => this.toast_err(format!("{}", e), cx),
                                        });
                                    })
                                    .detach();
                                })),
                        ),
                ),
        )
        .child(
            card(cx)
                .child(switch_row(
                    "ak-open-folders",
                    "使用 Arke 打开文件夹 (open_folders_in_arke)",
                    "外部程序打开文件夹时路由到 Arke",
                    cfg.open_folders_in_arke,
                    false,
                    cx,
                    arke_bool("open_folders_in_arke", "接管文件夹"),
                ))
                .child(switch_row(
                    "ak-win-e",
                    "Win + E 启动 Arke (win_e_opens_arke)",
                    "替换默认资源管理器快捷键",
                    cfg.win_e_opens_arke,
                    false,
                    cx,
                    arke_bool("win_e_opens_arke", "Win+E"),
                ))
                .child(setting_row(
                    "窗口材质 (material)",
                    "Mica 云母、Acrylic 亚克力或无",
                    segmented_options(
                        "ak-mat",
                        &[("mica", "Mica"), ("acrylic", "Acrylic"), ("none", "无")],
                        &cfg.material,
                        cx,
                        arke_str("material"),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    "标签栏布局 (tab_layout)",
                    "水平或垂直侧边标签",
                    segmented_options(
                        "ak-tab",
                        &[("horizontal", "水平"), ("vertical", "垂直")],
                        &cfg.tab_layout,
                        cx,
                        arke_str("tab_layout"),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    "界面密度 (density)",
                    "紧凑、标准或宽松",
                    segmented_options(
                        "ak-den",
                        &[("compact", "紧凑"), ("standard", "标准"), ("comfortable", "宽松")],
                        &cfg.density,
                        cx,
                        arke_str("density"),
                    ),
                    false,
                    cx,
                ))
                .child(switch_row(
                    "ak-hidden",
                    "显示隐藏文件 (show_hidden)",
                    "展示隐藏属性文件",
                    cfg.show_hidden,
                    false,
                    cx,
                    arke_bool("show_hidden", "隐藏文件"),
                ))
                .child(switch_row(
                    "ak-folder-sizes",
                    "计算文件夹体积 (folder_sizes)",
                    "在详情视图显示子目录大小",
                    cfg.folder_sizes,
                    false,
                    cx,
                    arke_bool("folder_sizes", "文件夹体积"),
                ))
                .child(switch_row(
                    "ak-fast-copy",
                    "高速并行复制 (fast_copy)",
                    "启用 Arke 原生高速复制管线",
                    cfg.fast_copy,
                    true,
                    cx,
                    arke_bool("fast_copy", "高速复制"),
                )),
        )
}
