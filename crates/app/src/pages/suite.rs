use crate::app::{SettingsApp, SuiteTab};
use crate::ui::{
    card, danger_action_button, page_header, primary_action_button, progress_banner, section_title,
    segmented_options, setting_row, status_pill, subtle_action_button, switch_row, tab_strip,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::{NavPage, tr, tr_owned};
use rws_shell_suite::{
    SuiteApp, argus, arke, backup_all_suite_configs, process::format_bytes, smooth,
};
use rws_win_api::{integration, open_folder};

pub fn render(
    app: &mut SettingsApp,
    window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let lang = app.lang();
    let entity = cx.entity().clone();
    let tabs = tab_strip(
        "suite-tab",
        &[
            (SuiteTab::Takeover, tr(lang, "系统接管与套件", "系統接管與套件", "System Takeover & Suite")),
            (SuiteTab::Smooth, tr(lang, "Smooth 任务栏", "Smooth 工作列", "Smooth Taskbar")),
            (SuiteTab::Argus, tr(lang, "Argus 任务管理器", "Argus 工作管理員", "Argus Task Manager")),
            (SuiteTab::Arke, tr(lang, "Arke 资源管理器", "Arke 檔案總管", "Arke File Explorer")),
        ],
        app.suite_tab,
        window,
        cx,
        move |tab, _, app_cx| {
            entity.update(app_cx, |this, cx| {
                this.suite_tab = tab;
                cx.notify();
            });
        },
    );

    let install_banner = app.suite_installing.as_ref().map(|prog| {
        progress_banner(
            tr_owned(
                lang,
                format!("正在安装 {}", prog.app.display_name()),
                format!("正在安裝 {}", prog.app.display_name()),
                format!("Installing {}", prog.app.display_name()),
            ),
            prog.label.clone(),
            prog.percent,
            cx,
        )
    });

    let body = match app.suite_tab {
        SuiteTab::Takeover => render_takeover(app, cx),
        SuiteTab::Smooth => render_smooth(app, window, cx),
        SuiteTab::Argus => render_argus(app, window, cx),
        SuiteTab::Arke => render_arke(app, window, cx),
    };

    v_flex()
        .w_full()
        .child(page_header(
            NavPage::ShellSuite.title_loc(lang),
            NavPage::ShellSuite.subtitle_loc(lang),
            Some(
                subtle_action_button(
                    "suite-refresh",
                    tr(lang, "重新检测", "重新偵測", "Re-detect"),
                    Some(IconName::RefreshCw),
                    cx,
                    cx.listener(|this, _, _, cx| {
                        let l = this.lang();
                        this.refresh_suite(cx);
                        this.toast_ok(
                            tr(l, "已重新检测接管与套件状态", "已重新偵測接管與套件狀態", "Re-checked takeover and suite status"),
                            cx,
                        );
                    }),
                )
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
    app: &SettingsApp,
    suite: SuiteApp,
    desc: &'static str,
    deploy_note: &'static str,
    busy: bool,
    cx: &mut Context<SettingsApp>,
) -> Div {
    let lang = app.lang();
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
                                .child(tr_owned(
                                    lang,
                                    format!("未检测到已安装的 {}", suite.display_name()),
                                    format!("未偵測到已安裝的 {}", suite.display_name()),
                                    format!("{} is not installed", suite.display_name()),
                                )),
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
                .child(primary_action_button(
                    btn_id,
                    if busy {
                        tr(lang, "安装中...", "安裝中...", "Installing...")
                    } else {
                        tr(lang, "一键下载安装", "一鍵下載安裝", "One-Click Install")
                    },
                    Some(IconName::Download),
                    cx,
                    cx.listener(move |this, _, _, cx| {
                        this.start_install_suite_app(suite, cx);
                    }),
                )),
        )
}

fn render_takeover(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
    let lang = app.lang();
    let smooth_bound = !app.smooth.config.tool_settings.trim().is_empty();
    let busy = app.suite_installing.is_some();

    v_flex()
        .w_full()
        .child(section_title(
            tr(
                lang,
                "替换系统默认设置（用户级可逆配置）",
                "取代系統預設設定（使用者級可逆設定）",
                "Replace Default Windows Settings (Reversible)",
            ),
            cx,
        ))
        .child(
            card(cx)
                .child(switch_row(
                    "tk-win-i",
                    tr(lang, "接管 Win + I 快捷键", "接管 Win + I 快速鍵", "Intercept Win + I shortcut"),
                    if app.integration.daemon_exe_exists {
                        tr(
                            lang,
                            "按下 Win + I 时直接打开 RustWinSettings，替代系统默认设置",
                            "按下 Win + I 時直接開啟 RustWinSettings，取代系統預設設定",
                            "Pressing Win + I launches RustWinSettings instead of Windows Settings",
                        )
                    } else {
                        tr(
                            lang,
                            "未找到同目录下的 rws-hotkey.exe，请使用完整安装包运行",
                            "找不到同目錄下的 rws-hotkey.exe，請使用完整安裝包執行",
                            "rws-hotkey.exe not found next to app; please run from full package",
                        )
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
                    tr(lang, "开机自动启动快捷键服务", "開機自動啟動快速鍵服務", "Auto-start hotkey daemon"),
                    tr(
                        lang,
                        "登录 Windows 后自动运行 Win + I 快捷键接管服务",
                        "登入 Windows 後自動執行 Win + I 快速鍵接管服務",
                        "Start Win + I hotkey daemon automatically when signing in",
                    ),
                    app.integration.hotkey_autostart,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let l = this.lang();
                        match integration::set_hotkey_autostart(*checked) {
                            Ok(()) => {
                                this.config.autostart_hotkey_daemon = *checked;
                                this.save_config_async(cx);
                                this.integration = integration::query_integration_state();
                                this.toast_ok(
                                    tr(l, "已更新快捷键服务开机自启", "已更新快速鍵服務開機自啟", "Hotkey daemon startup updated"),
                                    cx,
                                );
                            }
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        }
                    }),
                ))
                .child(switch_row(
                    "tk-ms-proto",
                    tr(lang, "接管 ms-settings: 协议", "接管 ms-settings: 通訊協定", "Intercept ms-settings: URI"),
                    tr(
                        lang,
                        "其他应用请求打开系统设置链接时自动导向本程序对应页面",
                        "其他應用程式請求開啟系統設定連結時自動導向本程式對應頁面",
                        "Route ms-settings: links from apps and system UI to this app",
                    ),
                    app.integration.ms_settings_intercepted,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let l = this.lang();
                        match integration::set_ms_settings_intercepted(*checked) {
                            Ok(()) => {
                                this.config.intercept_ms_settings = *checked;
                                this.save_config_async(cx);
                                this.integration = integration::query_integration_state();
                                this.toast_ok(
                                    if *checked {
                                        tr(l, "已接管 ms-settings: 协议", "已接管 ms-settings: 通訊協定", "ms-settings: protocol intercepted")
                                    } else {
                                        tr(l, "已恢复默认 ms-settings: 协议", "已還原預設 ms-settings: 通訊協定", "Default ms-settings: protocol restored")
                                    },
                                    cx,
                                );
                            }
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        }
                    }),
                ))
                .child(setting_row(
                    tr(lang, "关联 Smooth 任务栏设置入口", "關聯 Smooth 工作列設定入口", "Link Smooth taskbar Settings entry"),
                    if smooth_bound {
                        tr_owned(
                            lang,
                            format!("当前已关联：{}", app.smooth.config.tool_settings),
                            format!("目前已關聯：{}", app.smooth.config.tool_settings),
                            format!("Linked: {}", app.smooth.config.tool_settings),
                        )
                    } else {
                        tr(
                            lang,
                            "写入 Smooth 配置文件，从任务栏点击「设置」直接打开本软件",
                            "寫入 Smooth 設定檔，從工作列點擊「設定」直接開啟本軟體",
                            "Write Smooth config so clicking Settings on taskbar opens this app",
                        )
                        .into()
                    },
                    h_flex()
                        .gap_2()
                        .child(primary_action_button(
                            "bind-smooth-settings",
                            if smooth_bound {
                                tr(lang, "更新关联", "更新關聯", "Update link")
                            } else {
                                tr(lang, "一键关联", "一鍵關聯", "Link now")
                            },
                            None,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                let l = this.lang();
                                match smooth::bind_this_app_as_smooth_settings() {
                                    Ok(path) => {
                                        this.smooth.config.tool_settings = path.clone();
                                        this.toast_ok(
                                            tr(l, "已关联 Smooth 设置入口", "已關聯 Smooth 設定入口", "Linked Smooth Settings entry"),
                                            cx,
                                        );
                                    }
                                    Err(e) => this.toast_err(format!("{}", e), cx),
                                }
                            }),
                        ))
                        .when(smooth_bound, |row| {
                            row.child(subtle_action_button(
                                "unbind-smooth-settings",
                                tr(lang, "解除", "解除", "Unlink"),
                                None,
                                cx,
                                cx.listener(|this, _, _, cx| {
                                    let l = this.lang();
                                    match smooth::clear_smooth_settings_binding() {
                                        Ok(()) => {
                                            this.smooth.config.tool_settings.clear();
                                            this.toast_ok(
                                                tr(l, "已解除 Smooth 设置关联", "已解除 Smooth 設定關聯", "Unlinked Smooth Settings entry"),
                                                cx,
                                            );
                                        }
                                        Err(e) => this.toast_err(format!("{}", e), cx),
                                    }
                                }),
                            ))
                        }),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "还原系统默认设置入口", "還原系統預設設定入口", "Restore default Windows Settings"),
                    tr(
                        lang,
                        "停止快捷键接管服务、清除协议覆盖，随时完全恢复 Windows 默认行为",
                        "停止快速鍵接管服務、清除通訊協定覆寫，隨時完全恢復 Windows 預設行為",
                        "Stop hotkey daemon and remove URI overrides to restore stock Windows behavior",
                    ),
                    h_flex()
                        .gap_2()
                        .child(subtle_action_button(
                            "tk-open-orig",
                            tr(lang, "打开原版设置", "開啟原版設定", "Open stock Settings"),
                            None,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                if let Err(e) = integration::open_true_native_settings() {
                                    this.toast_err(format!("{}", e), cx);
                                }
                            }),
                        ))
                        .child(danger_action_button(
                            "tk-restore-all",
                            tr(lang, "一键还原", "一鍵還原", "Restore All"),
                            Some(IconName::RotateCcw),
                            cx,
                            cx.listener(|this, _, _, cx| {
                                let l = this.lang();
                                let _ = integration::restore_all_native_settings();
                                let _ = smooth::clear_smooth_settings_binding();
                                this.config.intercept_win_i = false;
                                this.config.intercept_ms_settings = false;
                                this.config.intercept_desktop_context = false;
                                this.config.autostart_hotkey_daemon = false;
                                this.config.autostart_app = false;
                                this.save_config_async(cx);
                                this.refresh_suite(cx);
                                this.toast_ok(
                                    tr(l, "已还原所有 Windows 默认设置入口", "已還原所有 Windows 預設設定入口", "All default Windows Settings entries restored"),
                                    cx,
                                );
                            }),
                        )),
                    true,
                    cx,
                )),
        )
        .child(section_title(
            tr(lang, "配套桌面组件管理与一键安装", "配套桌面元件管理與一鍵安裝", "Companion Shell Suite & One-Click Install"),
            cx,
        ))
        .child(
            card(cx)
                .child(setting_row(
                    tr(lang, "Argus 任务管理器", "Argus 工作管理員", "Argus Task Manager"),
                    if app.argus.installed {
                        tr_owned(
                            lang,
                            format!(
                                "已安装 · 内存占用 {:.1} MB · 历史缓存 {}",
                                app.argus.process.total_mem_mb,
                                format_bytes(app.argus.history_bytes)
                            ),
                            format!(
                                "已安裝 · 記憶體佔用 {:.1} MB · 歷程快取 {}",
                                app.argus.process.total_mem_mb,
                                format_bytes(app.argus.history_bytes)
                            ),
                            format!(
                                "Installed · RAM {:.1} MB · History cache {}",
                                app.argus.process.total_mem_mb,
                                format_bytes(app.argus.history_bytes)
                            ),
                        )
                    } else {
                        tr(
                            lang,
                            "未安装 · 自动下载官方安装程序并安装，完成后清理安装包",
                            "未安裝 · 自動下載官方安裝程式並安裝，完成後清理安裝包",
                            "Not installed · Downloads official installer, installs, and cleans up automatically",
                        )
                        .into()
                    },
                    h_flex()
                        .gap_2()
                        .child(status_pill(
                            if app.argus.process.running {
                                tr(lang, "运行中", "執行中", "Running")
                            } else if app.argus.installed {
                                tr(lang, "已安装", "已安裝", "Installed")
                            } else {
                                tr(lang, "未安装", "未安裝", "Not installed")
                            },
                            app.argus.process.running,
                            cx,
                        ))
                        .when(!app.argus.installed, |row| {
                            row.child(primary_action_button(
                                "ov-ag-install",
                                if busy {
                                    tr(lang, "安装中...", "安裝中...", "Installing...")
                                } else {
                                    tr(lang, "一键安装", "一鍵安裝", "Install")
                                },
                                Some(IconName::Download),
                                cx,
                                cx.listener(|this, _, _, cx| {
                                    this.start_install_suite_app(SuiteApp::Argus, cx);
                                }),
                            ))
                        })
                        .when(app.argus.installed, |row| {
                            row.child(subtle_action_button(
                                "ov-ag-go",
                                tr(lang, "配置", "設定", "Configure"),
                                None,
                                cx,
                                cx.listener(|this, _, _, cx| {
                                    this.suite_tab = SuiteTab::Argus;
                                    cx.notify();
                                }),
                            ))
                            .child(subtle_action_button(
                                "ov-ag-upd",
                                tr(lang, "更新", "更新", "Update"),
                                None,
                                cx,
                                cx.listener(|this, _, _, cx| {
                                    this.start_install_suite_app(SuiteApp::Argus, cx);
                                }),
                            ))
                        }),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "Arke 资源管理器", "Arke 檔案總管", "Arke File Explorer"),
                    if app.arke.installed {
                        tr_owned(
                            lang,
                            format!(
                                "已安装 · 内存占用 {:.1} MB · 索引缓存 {}",
                                app.arke.process.total_mem_mb,
                                format_bytes(app.arke.index_cache_bytes)
                            ),
                            format!(
                                "已安裝 · 記憶體佔用 {:.1} MB · 索引快取 {}",
                                app.arke.process.total_mem_mb,
                                format_bytes(app.arke.index_cache_bytes)
                            ),
                            format!(
                                "Installed · RAM {:.1} MB · Index cache {}",
                                app.arke.process.total_mem_mb,
                                format_bytes(app.arke.index_cache_bytes)
                            ),
                        )
                    } else {
                        tr(
                            lang,
                            "未安装 · 自动下载官方安装程序并安装，完成后清理安装包",
                            "未安裝 · 自動下載官方安裝程式並安裝，完成後清理安裝包",
                            "Not installed · Downloads official installer, installs, and cleans up automatically",
                        )
                        .into()
                    },
                    h_flex()
                        .gap_2()
                        .child(status_pill(
                            if app.arke.process.running {
                                tr(lang, "运行中", "執行中", "Running")
                            } else if app.arke.installed {
                                tr(lang, "已安装", "已安裝", "Installed")
                            } else {
                                tr(lang, "未安装", "未安裝", "Not installed")
                            },
                            app.arke.process.running,
                            cx,
                        ))
                        .when(!app.arke.installed, |row| {
                            row.child(primary_action_button(
                                "ov-ak-install",
                                if busy {
                                    tr(lang, "安装中...", "安裝中...", "Installing...")
                                } else {
                                    tr(lang, "一键安装", "一鍵安裝", "Install")
                                },
                                Some(IconName::Download),
                                cx,
                                cx.listener(|this, _, _, cx| {
                                    this.start_install_suite_app(SuiteApp::Arke, cx);
                                }),
                            ))
                        })
                        .when(app.arke.installed, |row| {
                            row.child(subtle_action_button(
                                "ov-ak-go",
                                tr(lang, "配置", "設定", "Configure"),
                                None,
                                cx,
                                cx.listener(|this, _, _, cx| {
                                    this.suite_tab = SuiteTab::Arke;
                                    cx.notify();
                                }),
                            ))
                            .child(subtle_action_button(
                                "ov-ak-upd",
                                tr(lang, "更新", "更新", "Update"),
                                None,
                                cx,
                                cx.listener(|this, _, _, cx| {
                                    this.start_install_suite_app(SuiteApp::Arke, cx);
                                }),
                            ))
                        }),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "Smooth 任务栏", "Smooth 工作列", "Smooth Taskbar"),
                    if app.smooth.installed {
                        tr_owned(
                            lang,
                            format!(
                                "已安装 · 内存占用 {:.1} MB · {} · 材质 {}",
                                app.smooth.process.total_mem_mb,
                                app.smooth.config.edge,
                                app.smooth.config.glass
                            ),
                            format!(
                                "已安裝 · 記憶體佔用 {:.1} MB · {} · 材質 {}",
                                app.smooth.process.total_mem_mb,
                                app.smooth.config.edge,
                                app.smooth.config.glass
                            ),
                            format!(
                                "Installed · RAM {:.1} MB · {} · Material {}",
                                app.smooth.process.total_mem_mb,
                                app.smooth.config.edge,
                                app.smooth.config.glass
                            ),
                        )
                    } else {
                        tr(
                            lang,
                            "未安装 · 自动部署绿色版至 C:\\Program Files\\Smooth\\ 并创建桌面与开始菜单快捷方式",
                            "未安裝 · 自動部署可攜版至 C:\\Program Files\\Smooth\\ 並建立桌面與開始功能表捷徑",
                            "Not installed · Deploys portable binary to C:\\Program Files\\Smooth\\ and creates shortcuts",
                        )
                        .into()
                    },
                    h_flex()
                        .gap_2()
                        .child(status_pill(
                            if app.smooth.process.running {
                                tr(lang, "运行中", "執行中", "Running")
                            } else if app.smooth.installed {
                                tr(lang, "已安装", "已安裝", "Installed")
                            } else {
                                tr(lang, "未安装", "未安裝", "Not installed")
                            },
                            app.smooth.process.running,
                            cx,
                        ))
                        .when(!app.smooth.installed, |row| {
                            row.child(primary_action_button(
                                "ov-sm-install",
                                if busy {
                                    tr(lang, "安装中...", "安裝中...", "Installing...")
                                } else {
                                    tr(lang, "一键安装", "一鍵安裝", "Install")
                                },
                                Some(IconName::Download),
                                cx,
                                cx.listener(|this, _, _, cx| {
                                    this.start_install_suite_app(SuiteApp::Smooth, cx);
                                }),
                            ))
                        })
                        .when(app.smooth.installed, |row| {
                            row.child(subtle_action_button(
                                "ov-sm-go",
                                tr(lang, "配置", "設定", "Configure"),
                                None,
                                cx,
                                cx.listener(|this, _, _, cx| {
                                    this.suite_tab = SuiteTab::Smooth;
                                    cx.notify();
                                }),
                            ))
                            .child(subtle_action_button(
                                "ov-sm-upd",
                                tr(lang, "更新", "更新", "Update"),
                                None,
                                cx,
                                cx.listener(|this, _, _, cx| {
                                    this.start_install_suite_app(SuiteApp::Smooth, cx);
                                }),
                            ))
                        }),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "备份套件配置文件", "備份套件設定檔", "Backup suite configurations"),
                    tr(
                        lang,
                        "将 Argus、Arke 与 Smooth 的全部配置文件归档备份",
                        "將 Argus、Arke 與 Smooth 的全部設定檔封存備份",
                        "Archive configuration files of Argus, Arke, and Smooth",
                    ),
                    primary_action_button(
                        "suite-backup-all",
                        tr(lang, "立即备份", "立即備份", "Backup Now"),
                        Some(IconName::Save),
                        cx,
                        cx.listener(|this, _, _, cx| {
                            let l = this.lang();
                            match backup_all_suite_configs() {
                                Ok(dest) => {
                                    let s = dest.display().to_string();
                                    let _ = open_folder(&s);
                                    this.toast_ok(
                                        tr_owned(
                                            l,
                                            format!("配置备份完成：{}", s),
                                            format!("設定備份完成：{}", s),
                                            format!("Backup saved to: {}", s),
                                        ),
                                        cx,
                                    );
                                }
                                Err(e) => this.toast_err(format!("{}", e), cx),
                            }
                        }),
                    ),
                    true,
                    cx,
                )),
        )
}

fn render_smooth(app: &SettingsApp, window: &mut Window, cx: &mut Context<SettingsApp>) -> Div {
    let lang = app.lang();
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
            app,
            SuiteApp::Smooth,
            tr(
                lang,
                "Smooth 是一款轻量级的 Windows 任务栏替代组件。",
                "Smooth 是一款輕量級的 Windows 工作列替代元件。",
                "Smooth is a lightweight modern replacement for the Windows taskbar.",
            ),
            tr(
                lang,
                "绿色单文件版：自动部署至 C:\\Program Files\\Smooth\\、清理临时文件并创建桌面与开始菜单快捷方式",
                "可攜單檔版：自動部署至 C:\\Program Files\\Smooth\\、清理暫存檔並建立桌面與開始功能表捷徑",
                "Portable binary: deploys to C:\\Program Files\\Smooth\\, cleans temp files, and creates shortcuts",
            ),
            busy,
            cx,
        )
    });

    let entity = cx.entity().clone();
    let smooth_bool = {
        let entity = entity.clone();
        move |sec: &'static str, key: &'static str, label: &'static str| {
            let entity = entity.clone();
            move |checked: &bool, _w: &mut Window, app_cx: &mut App| {
                let v = *checked;
                entity.update(app_cx, |_this, cx| {
                    cx.spawn(async move |this, cx| {
                        let res = cx
                            .background_executor()
                            .spawn(async move {
                                smooth::set_smooth_bool(sec, key, v)
                                    .map(|_| smooth::inspect_smooth())
                            })
                            .await;
                        let _ = this.update(cx, |this, cx| match res {
                            Ok(st) => {
                                let l = this.lang();
                                this.smooth = st;
                                this.toast_ok(
                                    tr_owned(
                                        l,
                                        format!("已保存 Smooth「{}」设置", label),
                                        format!("已儲存 Smooth「{}」設定", label),
                                        format!("Saved Smooth \"{}\" setting", label),
                                    ),
                                    cx,
                                );
                            }
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        });
                    })
                    .detach();
                });
            }
        }
    };

    let smooth_str = {
        let entity = entity.clone();
        move |sec: &'static str, key: &'static str| {
            let entity = entity.clone();
            move |val: &'static str, _w: &mut Window, app_cx: &mut App| {
                entity.update(app_cx, |_this, cx| {
                    cx.spawn(async move |this, cx| {
                        let res = cx
                            .background_executor()
                            .spawn(async move {
                                smooth::set_smooth_str(sec, key, val)
                                    .map(|_| smooth::inspect_smooth())
                            })
                            .await;
                        let _ = this.update(cx, |this, cx| match res {
                            Ok(st) => {
                                let l = this.lang();
                                this.smooth = st;
                                this.toast_ok(
                                    tr_owned(
                                        l,
                                        format!("已更新 Smooth 配置：{}", val),
                                        format!("已更新 Smooth 設定：{}", val),
                                        format!("Updated Smooth setting: {}", val),
                                    ),
                                    cx,
                                );
                            }
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        });
                    })
                    .detach();
                });
            }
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
                        tr_owned(
                            lang,
                            format!("Smooth 运行中 · {:.1} MB", app.smooth.process.total_mem_mb),
                            format!("Smooth 執行中 · {:.1} MB", app.smooth.process.total_mem_mb),
                            format!("Smooth Running · {:.1} MB", app.smooth.process.total_mem_mb),
                        )
                    } else if app.smooth.installed {
                        tr(lang, "Smooth 已安装（未运行）", "Smooth 已安裝（未執行）", "Smooth Installed (Stopped)").into()
                    } else {
                        tr(lang, "Smooth 未安装", "Smooth 未安裝", "Smooth Not Installed").into()
                    },
                    app.smooth.process.running,
                    cx,
                ))
                .child(
                    h_flex()
                        .gap_2()
                        .child(subtle_action_button(
                            "sm-open-dir",
                            tr(lang, "配置目录", "設定目錄", "Config Folder"),
                            Some(IconName::FolderOpen),
                            cx,
                            cx.listener(move |this, _, _, cx| {
                                if let Err(e) = open_folder(&cfg_dir) {
                                    this.toast_err(format!("{}", e), cx);
                                }
                            }),
                        ))
                        .child(subtle_action_button(
                            "sm-download-upd",
                            tr(lang, "获取最新版", "取得最新版", "Get Latest"),
                            Some(IconName::Download),
                            cx,
                            cx.listener(|this, _, _, cx| {
                                this.start_install_suite_app(SuiteApp::Smooth, cx);
                            }),
                        ))
                        .child(primary_action_button(
                            "sm-restart",
                            tr(lang, "重启生效", "重啟生效", "Restart"),
                            Some(IconName::RotateCcw),
                            cx,
                            cx.listener(|_this, _, _, cx| {
                                cx.spawn(async move |this, cx| {
                                    let res = cx
                                        .background_executor()
                                        .spawn(async { smooth::restart_smooth() })
                                        .await;
                                    let _ = this.update(cx, |this, cx| match res {
                                        Ok(()) => {
                                            let l = this.lang();
                                            this.refresh_suite(cx);
                                            this.toast_ok(
                                                tr(l, "Smooth 已重新启动", "Smooth 已重新啟動", "Smooth restarted"),
                                                cx,
                                            );
                                        }
                                        Err(e) => this.toast_err(format!("{}", e), cx),
                                    });
                                })
                                .detach();
                            }),
                        )),
                ),
        )
        .child(section_title(tr(lang, "常规与快捷键", "一般與快速鍵", "General & shortcuts"), cx))
        .child(
            card(cx)
                .child(switch_row(
                    "sm-replace",
                    tr(lang, "替换系统任务栏", "取代系統工作列", "Replace system taskbar"),
                    tr(
                        lang,
                        "隐藏 Windows 默认任务栏并由 Smooth 接管显示",
                        "隱藏 Windows 預設工作列並由 Smooth 接管顯示",
                        "Hide stock Windows taskbar and display Smooth instead",
                    ),
                    cfg.replace_taskbar,
                    false,
                    cx,
                    smooth_bool("general", "replace_taskbar", tr(lang, "替换任务栏", "取代工作列", "Replace Taskbar")),
                ))
                .child(switch_row(
                    "sm-winkey",
                    tr(lang, "接管 Win 键", "接管 Win 鍵", "Intercept Win key"),
                    tr(
                        lang,
                        "按下 Win 键打开 Smooth 启动与搜索面板",
                        "按下 Win 鍵開啟 Smooth 啟動與搜尋面板",
                        "Open Smooth launcher and search panel on Win key press",
                    ),
                    cfg.win_key,
                    false,
                    cx,
                    smooth_bool("general", "win_key", tr(lang, "Win 键", "Win 鍵", "Win Key")),
                ))
                .child(switch_row(
                    "sm-alttab",
                    tr(lang, "接管 Alt + Tab", "接管 Alt + Tab", "Intercept Alt + Tab"),
                    tr(
                        lang,
                        "使用 Smooth 窗口切换界面替代系统默认切换器",
                        "使用 Smooth 視窗切換介面取代系統預設切換器",
                        "Use Smooth window switcher instead of the default switcher",
                    ),
                    cfg.alt_tab,
                    false,
                    cx,
                    smooth_bool("general", "alt_tab", "Alt+Tab"),
                ))
                .child(setting_row(
                    tr(lang, "时钟制式", "時鐘格式", "Clock format"),
                    tr(
                        lang,
                        "选择任务栏时钟使用 24 小时制或 12 小时制",
                        "選擇工作列時鐘使用 24 小時制或 12 小時制",
                        "Display taskbar clock in 24-hour or 12-hour format",
                    ),
                    segmented_options(
                        "sm-clock",
                        &[
                            ("h24", tr(lang, "24 小时制", "24 小時制", "24-hour")),
                            ("h12", tr(lang, "12 小时制", "12 小時制", "12-hour")),
                        ],
                        &cfg.clock,
                        window,
                        cx,
                        smooth_str("general", "clock"),
                    ),
                    true,
                    cx,
                )),
        )
        .child(section_title(tr(lang, "外观与停靠位置", "外觀與停靠位置", "Appearance & dock position"), cx))
        .child(
            card(cx)
                .child(setting_row(
                    tr(lang, "颜色主题", "色彩主題", "Color theme"),
                    tr(lang, "跟随系统、深色或浅色外观", "跟隨系統、深色或淺色外觀", "Follow system, dark, or light theme"),
                    segmented_options(
                        "sm-theme",
                        &[
                            ("auto", tr(lang, "跟随系统", "跟隨系統", "System")),
                            ("dark", tr(lang, "深色", "深色", "Dark")),
                            ("light", tr(lang, "浅色", "淺色", "Light")),
                        ],
                        &cfg.theme,
                        window,
                        cx,
                        smooth_str("look", "theme"),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "背景材质", "背景材質", "Backdrop material"),
                    tr(
                        lang,
                        "选择实色、亚克力、云母或通透玻璃材质",
                        "選擇實色、壓克力、雲母或通透玻璃材質",
                        "Choose Solid, Acrylic, Mica, or Clear glass surface",
                    ),
                    segmented_options(
                        "sm-glass",
                        &[
                            ("solid", tr(lang, "实色", "實色", "Solid")),
                            ("acrylic", tr(lang, "亚克力", "壓克力", "Acrylic")),
                            ("mica", tr(lang, "云母", "雲母", "Mica")),
                            ("clear", tr(lang, "通透", "通透", "Clear")),
                        ],
                        &cfg.glass,
                        window,
                        cx,
                        smooth_str("look", "glass"),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "停靠位置", "停靠位置", "Dock edge"),
                    tr(
                        lang,
                        "设置任务栏停靠在屏幕底部、顶部、左侧或右侧",
                        "設定工作列停靠在螢幕底部、頂部、左側或右側",
                        "Dock taskbar on bottom, top, left, or right screen edge",
                    ),
                    segmented_options(
                        "sm-edge",
                        &[
                            ("bottom", tr(lang, "底部", "底部", "Bottom")),
                            ("top", tr(lang, "顶部", "頂部", "Top")),
                            ("left", tr(lang, "左侧", "左側", "Left")),
                            ("right", tr(lang, "右侧", "右側", "Right")),
                        ],
                        &cfg.edge,
                        window,
                        cx,
                        smooth_str("bar", "edge"),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "动画风格", "動畫風格", "Animation style"),
                    tr(
                        lang,
                        "调整任务栏与弹窗交互动画的过渡曲线",
                        "調整工作列與彈窗互動動畫的過渡曲線",
                        "Adjust transition curve for taskbar and flyout animations",
                    ),
                    segmented_options(
                        "sm-style",
                        &[
                            ("springy", tr(lang, "弹性", "彈性", "Springy")),
                            ("smooth", tr(lang, "顺滑", "順滑", "Smooth")),
                            ("snappy", tr(lang, "干脆", "俐落", "Snappy")),
                        ],
                        &cfg.style,
                        window,
                        cx,
                        smooth_str("look", "style"),
                    ),
                    false,
                    cx,
                ))
                .child(switch_row(
                    "sm-magnify",
                    tr(lang, "悬停图标放大", "懸停圖示放大", "Hover magnification"),
                    tr(
                        lang,
                        "鼠标移至任务栏图标上方时平滑放大",
                        "滑鼠移至工作列圖示上方時平滑放大",
                        "Smoothly magnify taskbar icons on mouse hover",
                    ),
                    cfg.magnify,
                    false,
                    cx,
                    smooth_bool("bar", "magnify", tr(lang, "悬停放大", "懸停放大", "Magnify")),
                ))
                .child(switch_row(
                    "sm-floating",
                    tr(lang, "悬浮面板模式", "懸浮面板模式", "Floating panels"),
                    tr(
                        lang,
                        "任务栏脱离屏幕边缘呈悬浮外观显示",
                        "工作列脫離螢幕邊緣呈懸浮外觀顯示",
                        "Detach taskbar from screen edges as floating panels",
                    ),
                    cfg.floating_panels,
                    false,
                    cx,
                    smooth_bool("bar", "floating_panels", tr(lang, "悬浮面板", "懸浮面板", "Floating Panels")),
                ))
                .child(switch_row(
                    "sm-dnd",
                    tr(lang, "通知勿扰模式", "通知勿擾模式", "Do Not Disturb"),
                    tr(
                        lang,
                        "静默任务栏通知提示弹窗",
                        "靜默工作列通知提示彈窗",
                        "Silence taskbar notification banners",
                    ),
                    cfg.do_not_disturb,
                    false,
                    cx,
                    smooth_bool("alerts", "do_not_disturb", tr(lang, "勿扰模式", "勿擾模式", "Do Not Disturb")),
                ))
                .child(switch_row(
                    "sm-games",
                    tr(lang, "全屏游戏自动隐藏", "全螢幕遊戲自動隱藏", "Auto-hide in fullscreen games"),
                    tr(
                        lang,
                        "检测到全屏游戏时自动退让以减少干扰",
                        "偵測到全螢幕遊戲時自動退讓以減少干擾",
                        "Step aside automatically when fullscreen games are detected",
                    ),
                    cfg.games_step_aside,
                    true,
                    cx,
                    smooth_bool("games", "step_aside", tr(lang, "游戏退让", "遊戲退讓", "Game Auto-Hide")),
                )),
        )
}

fn render_argus(app: &SettingsApp, window: &mut Window, cx: &mut Context<SettingsApp>) -> Div {
    let lang = app.lang();
    let cfg = &app.argus.config;
    let cfg_dir = app.argus.config_dir.display().to_string();
    let local_dir = app.argus.local_dir.display().to_string();
    let busy = app.suite_installing.is_some();
    let missing_banner = (!app.argus.installed).then(|| {
        not_installed_banner(
            app,
            SuiteApp::Argus,
            tr(
                lang,
                "Argus 是一款高性能任务管理器，支持硬件传感器监测与替代系统任务管理器。",
                "Argus 是一款高效能工作管理員，支援硬體感測器監測與取代系統工作管理員。",
                "Argus is a high-performance task manager with hardware sensor telemetry.",
            ),
            tr(
                lang,
                "官方安装程序：自动下载并执行安装，安装完成后自动清理临时安装包",
                "官方安裝程式：自動下載並執行安裝，安裝完成後自動清理暫存安裝包",
                "Official installer: downloads, installs, and cleans up temporary installer automatically",
            ),
            busy,
            cx,
        )
    });

    let entity = cx.entity().clone();
    let set_pref = move |key: &'static str| {
        let entity = entity.clone();
        move |val: &'static str, _w: &mut Window, app_cx: &mut App| {
            entity.update(app_cx, |_this, cx| {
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
                            let l = this.lang();
                            this.argus = st;
                            this.toast_ok(
                                tr_owned(
                                    l,
                                    format!("已更新 Argus 配置：{}", val),
                                    format!("已更新 Argus 設定：{}", val),
                                    format!("Updated Argus setting: {}", val),
                                ),
                                cx,
                            );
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
                        tr_owned(
                            lang,
                            format!(
                                "Argus 运行中 · {} 个进程 · {:.1} MB",
                                app.argus.process.pids.len(),
                                app.argus.process.total_mem_mb
                            ),
                            format!(
                                "Argus 執行中 · {} 個處理程序 · {:.1} MB",
                                app.argus.process.pids.len(),
                                app.argus.process.total_mem_mb
                            ),
                            format!(
                                "Argus Running · {} proc · {:.1} MB",
                                app.argus.process.pids.len(),
                                app.argus.process.total_mem_mb
                            ),
                        )
                    } else if app.argus.installed {
                        tr(lang, "Argus 已安装（未运行）", "Argus 已安裝（未執行）", "Argus Installed (Stopped)").into()
                    } else {
                        tr(lang, "Argus 未安装", "Argus 未安裝", "Argus Not Installed").into()
                    },
                    app.argus.process.running,
                    cx,
                ))
                .child(
                    h_flex()
                        .gap_2()
                        .child(subtle_action_button(
                            "ag-open-cfg",
                            tr(lang, "配置目录", "設定目錄", "Config Folder"),
                            Some(IconName::FolderOpen),
                            cx,
                            cx.listener(move |this, _, _, cx| {
                                if let Err(e) = open_folder(&cfg_dir) {
                                    this.toast_err(format!("{}", e), cx);
                                }
                            }),
                        ))
                        .child(subtle_action_button(
                            "ag-download-upd",
                            tr(lang, "获取最新版", "取得最新版", "Get Latest"),
                            Some(IconName::Download),
                            cx,
                            cx.listener(|this, _, _, cx| {
                                this.start_install_suite_app(SuiteApp::Argus, cx);
                            }),
                        ))
                        .child(primary_action_button(
                            "ag-launch",
                            tr(lang, "打开 Argus", "開啟 Argus", "Launch Argus"),
                            Some(IconName::Play),
                            cx,
                            cx.listener(|this, _, _, cx| {
                                let l = this.lang();
                                match argus::launch_argus() {
                                    Ok(()) => this.toast_ok(
                                        tr(l, "已启动 Argus", "已啟動 Argus", "Argus launched"),
                                        cx,
                                    ),
                                    Err(e) => this.toast_err(format!("{}", e), cx),
                                }
                            }),
                        )),
                ),
        )
        .child(
            card(cx)
                .child(switch_row(
                    "ag-ifeo",
                    tr(lang, "替换系统任务管理器", "取代系統工作管理員", "Replace Windows Task Manager"),
                    app.argus.ifeo_debugger.clone().unwrap_or_else(|| {
                        tr(
                            lang,
                            "关闭后恢复使用 Windows 默认任务管理器",
                            "關閉後恢復使用 Windows 預設工作管理員",
                            "Turn off to restore the default Windows Task Manager",
                        )
                        .into()
                    }),
                    app.argus.replaces_taskmgr,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let l = this.lang();
                        match argus::set_argus_replace_taskmgr(*checked) {
                            Ok(()) => {
                                this.argus = argus::inspect_argus_fast();
                                this.toast_ok(
                                    tr(l, "已更新任务管理器接管设置", "已更新工作管理員接管設定", "Task Manager replacement updated"),
                                    cx,
                                );
                            }
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        }
                    }),
                ))
                .child(switch_row(
                    "ag-kernel-sensors",
                    tr(lang, "硬件温度与功耗传感器", "硬體溫度與功耗感測器", "Hardware temperature & power sensors"),
                    tr(
                        lang,
                        "采集处理器温度与实时功耗监测数据",
                        "採集處理器溫度與即時功耗監測資料",
                        "Read real-time CPU temperature and power telemetry",
                    ),
                    cfg.kernel_sensors,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let l = this.lang();
                        match argus::set_argus_kernel_sensors(*checked) {
                            Ok(()) => {
                                this.argus.config.kernel_sensors = *checked;
                                this.toast_ok(
                                    tr(l, "已更新传感器设置", "已更新感測器設定", "Sensor setting updated"),
                                    cx,
                                );
                            }
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        }
                    }),
                ))
                .child(setting_row(
                    tr(lang, "导航栏位置", "導覽列位置", "Navigation position"),
                    tr(lang, "选择顶部或左侧导航栏布局", "選擇頂部或左側導覽列版面配置", "Place navigation bar at top or left"),
                    segmented_options(
                        "ag-nav",
                        &[
                            ("top", tr(lang, "顶部", "頂部", "Top")),
                            ("left", tr(lang, "左侧", "左側", "Left")),
                        ],
                        &cfg.nav_position,
                        window,
                        cx,
                        set_pref("navPosition"),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "显卡视图布局", "顯示卡檢視配置", "GPU view layout"),
                    tr(lang, "切换网格卡片或紧凑列表视图", "切換格線卡片或精簡清單檢視", "Switch between card grid and compact list"),
                    segmented_options(
                        "ag-gpu",
                        &[
                            ("grid", tr(lang, "网格", "格線", "Grid")),
                            ("list", tr(lang, "列表", "清單", "List")),
                        ],
                        &cfg.gpu_layout,
                        window,
                        cx,
                        set_pref("gpuLayout"),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "性能历史记录数据", "效能歷程記錄資料", "Performance history data"),
                    tr_owned(
                        lang,
                        format!(
                            "存储目录：{}（当前占用 {}）",
                            local_dir,
                            format_bytes(app.argus.history_bytes)
                        ),
                        format!(
                            "儲存目錄：{}（目前佔用 {}）",
                            local_dir,
                            format_bytes(app.argus.history_bytes)
                        ),
                        format!(
                            "Storage: {} ({} used)",
                            local_dir,
                            format_bytes(app.argus.history_bytes)
                        ),
                    ),
                    subtle_action_button(
                        "ag-open-local",
                        tr(lang, "打开目录", "開啟目錄", "Open Folder"),
                        Some(IconName::FolderOpen),
                        cx,
                        cx.listener(move |this, _, _, cx| {
                            if let Err(e) = open_folder(&local_dir) {
                                this.toast_err(format!("{}", e), cx);
                            }
                        }),
                    ),
                    true,
                    cx,
                )),
        )
}

fn render_arke(app: &SettingsApp, window: &mut Window, cx: &mut Context<SettingsApp>) -> Div {
    let lang = app.lang();
    let cfg = &app.arke.config;
    let cfg_dir = app.arke.config_dir.display().to_string();
    let busy = app.suite_installing.is_some();
    let missing_banner = (!app.arke.installed).then(|| {
        not_installed_banner(
            app,
            SuiteApp::Arke,
            tr(
                lang,
                "Arke 是一款现代文件资源管理器，支持快速文件索引搜索与并行复制。",
                "Arke 是一款現代檔案總管，支援快速檔案索引搜尋與平行複製。",
                "Arke is a modern file explorer with fast indexed search and parallel copy.",
            ),
            tr(
                lang,
                "官方安装程序：自动下载并执行安装，安装完成后自动清理临时安装包",
                "官方安裝程式：自動下載並執行安裝，安裝完成後自動清理暫存安裝包",
                "Official installer: downloads, installs, and cleans up temporary installer automatically",
            ),
            busy,
            cx,
        )
    });

    let entity = cx.entity().clone();
    let arke_bool = {
        let entity = entity.clone();
        move |key: &'static str, label: &'static str| {
            let entity = entity.clone();
            move |checked: &bool, _w: &mut Window, app_cx: &mut App| {
                let v = *checked;
                entity.update(app_cx, |_this, cx| {
                    cx.spawn(async move |this, cx| {
                        let res = cx
                            .background_executor()
                            .spawn(async move {
                                arke::set_arke_bool(key, v).map(|_| arke::inspect_arke_fast())
                            })
                            .await;
                        let _ = this.update(cx, |this, cx| match res {
                            Ok(st) => {
                                let l = this.lang();
                                this.arke = st;
                                this.toast_ok(
                                    tr_owned(
                                        l,
                                        format!("已更新 Arke「{}」设置", label),
                                        format!("已更新 Arke「{}」設定", label),
                                        format!("Updated Arke \"{}\" setting", label),
                                    ),
                                    cx,
                                );
                            }
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        });
                    })
                    .detach();
                });
            }
        }
    };

    let arke_str = {
        let entity = entity.clone();
        move |key: &'static str| {
            let entity = entity.clone();
            move |val: &'static str, _w: &mut Window, app_cx: &mut App| {
                entity.update(app_cx, |_this, cx| {
                    cx.spawn(async move |this, cx| {
                        let res = cx
                            .background_executor()
                            .spawn(async move {
                                arke::set_arke_string(key, val).map(|_| arke::inspect_arke_fast())
                            })
                            .await;
                        let _ = this.update(cx, |this, cx| match res {
                            Ok(st) => {
                                let l = this.lang();
                                this.arke = st;
                                this.toast_ok(
                                    tr_owned(
                                        l,
                                        format!("已更新 Arke 配置：{}", val),
                                        format!("已更新 Arke 設定：{}", val),
                                        format!("Updated Arke setting: {}", val),
                                    ),
                                    cx,
                                );
                            }
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        });
                    })
                    .detach();
                });
            }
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
                        tr_owned(
                            lang,
                            format!(
                                "Arke 运行中 · {:.1} MB · 索引 {}",
                                app.arke.process.total_mem_mb,
                                format_bytes(app.arke.index_cache_bytes)
                            ),
                            format!(
                                "Arke 執行中 · {:.1} MB · 索引 {}",
                                app.arke.process.total_mem_mb,
                                format_bytes(app.arke.index_cache_bytes)
                            ),
                            format!(
                                "Arke Running · {:.1} MB · Index {}",
                                app.arke.process.total_mem_mb,
                                format_bytes(app.arke.index_cache_bytes)
                            ),
                        )
                    } else if app.arke.installed {
                        tr(lang, "Arke 已安装（未运行）", "Arke 已安裝（未執行）", "Arke Installed (Stopped)").into()
                    } else {
                        tr(lang, "Arke 未安装", "Arke 未安裝", "Arke Not Installed").into()
                    },
                    app.arke.process.running,
                    cx,
                ))
                .child(
                    h_flex()
                        .gap_2()
                        .child(subtle_action_button(
                            "ak-open-cfg",
                            tr(lang, "配置目录", "設定目錄", "Config Folder"),
                            Some(IconName::FolderOpen),
                            cx,
                            cx.listener(move |this, _, _, cx| {
                                if let Err(e) = open_folder(&cfg_dir) {
                                    this.toast_err(format!("{}", e), cx);
                                }
                            }),
                        ))
                        .child(subtle_action_button(
                            "ak-download-upd",
                            tr(lang, "获取最新版", "取得最新版", "Get Latest"),
                            Some(IconName::Download),
                            cx,
                            cx.listener(|this, _, _, cx| {
                                this.start_install_suite_app(SuiteApp::Arke, cx);
                            }),
                        ))
                        .child(danger_action_button(
                            "ak-restore-exp",
                            tr(lang, "还原默认资源管理器", "還原預設檔案總管", "Restore Explorer"),
                            Some(IconName::RotateCcw),
                            cx,
                            cx.listener(|this, _, _, cx| {
                                let l = this.lang();
                                match arke::restore_windows_explorer() {
                                    Ok(()) => this.toast_ok(
                                        tr(l, "已还原默认资源管理器", "已還原預設檔案總管", "Default File Explorer restored"),
                                        cx,
                                    ),
                                    Err(e) => this.toast_err(format!("{}", e), cx),
                                }
                            }),
                        ))
                        .child(primary_action_button(
                            "ak-restart",
                            tr(lang, "重启 Arke", "重啟 Arke", "Restart Arke"),
                            Some(IconName::RotateCcw),
                            cx,
                            cx.listener(|_this, _, _, cx| {
                                cx.spawn(async move |this, cx| {
                                    let res = cx
                                        .background_executor()
                                        .spawn(async { arke::restart_arke() })
                                        .await;
                                    let _ = this.update(cx, |this, cx| match res {
                                        Ok(()) => {
                                            let l = this.lang();
                                            this.refresh_suite(cx);
                                            this.toast_ok(
                                                tr(l, "已重新启动 Arke", "已重新啟動 Arke", "Arke restarted"),
                                                cx,
                                            );
                                        }
                                        Err(e) => this.toast_err(format!("{}", e), cx),
                                    });
                                })
                                .detach();
                            }),
                        )),
                ),
        )
        .child(
            card(cx)
                .child(switch_row(
                    "ak-open-folders",
                    tr(lang, "使用 Arke 打开文件夹", "使用 Arke 開啟資料夾", "Open folders with Arke"),
                    tr(
                        lang,
                        "外部程序打开目录时自动通过 Arke 浏览",
                        "外部程式開啟目錄時自動透過 Arke 瀏覽",
                        "Browse directories in Arke when opened from external apps",
                    ),
                    cfg.open_folders_in_arke,
                    false,
                    cx,
                    arke_bool("open_folders_in_arke", tr(lang, "接管文件夹", "接管資料夾", "Open Folders")),
                ))
                .child(switch_row(
                    "ak-win-e",
                    tr(lang, "Win + E 启动 Arke", "Win + E 啟動 Arke", "Open Arke with Win + E"),
                    tr(
                        lang,
                        "替换系统默认资源管理器快捷键",
                        "取代系統預設檔案總管快速鍵",
                        "Replace the default File Explorer hotkey",
                    ),
                    cfg.win_e_opens_arke,
                    false,
                    cx,
                    arke_bool("win_e_opens_arke", "Win+E"),
                ))
                .child(setting_row(
                    tr(lang, "窗口材质", "視窗材質", "Window material"),
                    tr(
                        lang,
                        "选择 Mica 云母、Acrylic 亚克力或关闭透明材质",
                        "選擇 Mica 雲母、Acrylic 壓克力或關閉透明材質",
                        "Choose Mica, Acrylic, or disable transparency",
                    ),
                    segmented_options(
                        "ak-mat",
                        &[
                            ("mica", "Mica"),
                            ("acrylic", "Acrylic"),
                            ("none", tr(lang, "关闭", "關閉", "Off")),
                        ],
                        &cfg.material,
                        window,
                        cx,
                        arke_str("material"),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "标签栏布局", "分頁列配置", "Tab bar layout"),
                    tr(
                        lang,
                        "选择水平顶部标签或垂直侧边标签",
                        "選擇水平頂部分頁或垂直側邊分頁",
                        "Choose horizontal top tabs or vertical side tabs",
                    ),
                    segmented_options(
                        "ak-tab",
                        &[
                            ("horizontal", tr(lang, "水平", "水平", "Horizontal")),
                            ("vertical", tr(lang, "垂直", "垂直", "Vertical")),
                        ],
                        &cfg.tab_layout,
                        window,
                        cx,
                        arke_str("tab_layout"),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "界面密度", "介面密度", "UI density"),
                    tr(
                        lang,
                        "选择紧凑、标准或宽松的文件列表间距",
                        "選擇精簡、標準或寬鬆的檔案清單間距",
                        "Choose Compact, Standard, or Comfortable list spacing",
                    ),
                    segmented_options(
                        "ak-den",
                        &[
                            ("compact", tr(lang, "紧凑", "精簡", "Compact")),
                            ("standard", tr(lang, "标准", "標準", "Standard")),
                            ("comfortable", tr(lang, "宽松", "寬鬆", "Comfortable")),
                        ],
                        &cfg.density,
                        window,
                        cx,
                        arke_str("density"),
                    ),
                    false,
                    cx,
                ))
                .child(switch_row(
                    "ak-hidden",
                    tr(lang, "显示隐藏文件", "顯示隱藏檔案", "Show hidden files"),
                    tr(
                        lang,
                        "在目录列表中展示具有隐藏属性的文件",
                        "在目錄清單中顯示具有隱藏屬性的檔案",
                        "Show files with the hidden attribute in folder views",
                    ),
                    cfg.show_hidden,
                    false,
                    cx,
                    arke_bool("show_hidden", tr(lang, "隐藏文件", "隱藏檔案", "Hidden Files")),
                ))
                .child(switch_row(
                    "ak-folder-sizes",
                    tr(lang, "计算文件夹大小", "計算資料夾大小", "Calculate folder sizes"),
                    tr(
                        lang,
                        "在详细信息视图中统计并显示子目录体积",
                        "在詳細資料檢視中統計並顯示子目錄大小",
                        "Compute and display subfolder sizes in details view",
                    ),
                    cfg.folder_sizes,
                    false,
                    cx,
                    arke_bool("folder_sizes", tr(lang, "文件夹体积", "資料夾大小", "Folder Sizes")),
                ))
                .child(switch_row(
                    "ak-fast-copy",
                    tr(lang, "高速并行复制", "高速平行複製", "Fast parallel copy"),
                    tr(
                        lang,
                        "启用多线程高速文件复制引擎",
                        "啟用多執行緒高速檔案複製引擎",
                        "Enable multi-threaded high-speed file copy engine",
                    ),
                    cfg.fast_copy,
                    true,
                    cx,
                    arke_bool("fast_copy", tr(lang, "高速复制", "高速複製", "Fast Copy")),
                )),
        )
}
