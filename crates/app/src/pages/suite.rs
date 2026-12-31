use crate::app::SettingsApp;
use crate::ui::{
    card, page_header, primary_action_button, progress_banner, section_title, setting_row,
    status_pill, subtle_action_button,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::{NavPage, tr, tr_owned};
use rws_shell_suite::{SuiteApp, argus, arke, process::format_bytes, smooth};
use rws_win_api::open_folder;

/// Companion Rust Desktop Suite page (Issue 2):
/// Read-only status monitoring + one-click download/install/launch ONLY.
/// NEVER modifies or overwrites Argus, Arke, or Smooth configuration files!
pub fn render(
    app: &mut SettingsApp,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let lang = app.lang();
    let busy = app.suite_installing.is_some();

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

    let safe_notice = div()
        .w_full()
        .mb_4()
        .px_4()
        .py_3()
        .rounded(cx.theme().radius)
        .border_1()
        .border_color(cx.theme().primary.opacity(0.28))
        .bg(cx.theme().primary.opacity(0.06))
        .text_xs()
        .text_color(cx.theme().muted_foreground)
        .child(tr(
            lang,
            "安全模式：本页面仅提供组件安装状态监测、一键安装与快捷启动，绝不会修改或覆盖 Argus / Arke / Smooth 的本地配置文件，避免影响你已调整好的个性化配置。",
            "安全模式：本頁面僅提供元件安裝狀態偵測、一鍵安裝與快速啟動，絕不會修改或覆寫 Argus / Arke / Smooth 的本機設定檔。",
            "Safe mode: This page only monitors status, installs, and launches Argus / Arke / Smooth. It never edits or overwrites their config files.",
        ));

    let argus_dir: Option<String> = app
        .argus
        .installed
        .then(|| app.argus.exe_path.parent().map(|p| p.display().to_string()))
        .flatten();
    let arke_dir: Option<String> = app
        .arke
        .installed
        .then(|| app.arke.exe_path.parent().map(|p| p.display().to_string()))
        .flatten();
    let smooth_dir: Option<String> = app
        .smooth
        .installed
        .then(|| app.smooth.exe_path.parent().map(|p| p.display().to_string()))
        .flatten();

    v_flex()
        .w_full()
        .child(page_header(
            NavPage::ShellSuite.title_loc(lang),
            tr(
                lang,
                "检测 Argus / Arke / Smooth 安装状态并提供一键安装（只读监测，不触碰配置文件）",
                "偵測 Argus / Arke / Smooth 安裝狀態並提供一鍵安裝（唯讀監測，不改動設定檔）",
                "Monitor Argus / Arke / Smooth status and one-click install (read-only, never edits configs)",
            ),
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
                            tr(
                                l,
                                "已重新检测桌面组件安装与运行状态",
                                "已重新偵測桌面元件安裝與執行狀態",
                                "Refreshed desktop suite status",
                            ),
                            cx,
                        );
                    }),
                )
                .into_any_element(),
            ),
            cx,
        ))
        .when_some(install_banner, |el, b| el.child(b))
        .child(safe_notice)
        .child(section_title(
            tr(
                lang,
                "配套桌面组件（监测与一键安装）",
                "配套桌面元件（監測與一鍵安裝）",
                "Companion Rust Desktop Suite",
            ),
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
                            "未安装 · 点击一键下载官方安装包安装，完成后自动删除安装包",
                            "未安裝 · 點擊一鍵下載官方安裝程式安裝，完成後自動刪除安裝包",
                            "Not installed · Downloads official installer, installs, and cleans up automatically",
                        )
                        .into()
                    },
                    h_flex()
                        .gap_2()
                        .items_center()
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
                            let dir = argus_dir.clone();
                            row.child(subtle_action_button(
                                "ov-ag-launch",
                                tr(lang, "启动", "啟動", "Launch"),
                                Some(IconName::Play),
                                cx,
                                cx.listener(|this, _, _, cx| {
                                    if let Err(e) = argus::launch_argus() {
                                        this.toast_err(format!("{}", e), cx);
                                    }
                                }),
                            ))
                            .when_some(dir, |r, d| {
                                r.child(subtle_action_button(
                                    "ov-ag-dir",
                                    tr(lang, "打开目录", "開啟目錄", "Folder"),
                                    Some(IconName::FolderOpen),
                                    cx,
                                    cx.listener(move |this, _, _, cx| {
                                        if let Err(e) = open_folder(&d) {
                                            this.toast_err(format!("{}", e), cx);
                                        }
                                    }),
                                ))
                            })
                            .child(subtle_action_button(
                                "ov-ag-upd",
                                tr(lang, "更新安装", "更新安裝", "Update"),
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
                            "未安装 · 点击一键下载官方安装包安装，完成后自动删除安装包",
                            "未安裝 · 點擊一鍵下載官方安裝程式安裝，完成後自動刪除安裝包",
                            "Not installed · Downloads official installer, installs, and cleans up automatically",
                        )
                        .into()
                    },
                    h_flex()
                        .gap_2()
                        .items_center()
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
                            let dir = arke_dir.clone();
                            row.child(subtle_action_button(
                                "ov-ak-launch",
                                tr(lang, "启动", "啟動", "Launch"),
                                Some(IconName::Play),
                                cx,
                                cx.listener(|this, _, _, cx| {
                                    if let Err(e) = arke::launch_arke() {
                                        this.toast_err(format!("{}", e), cx);
                                    }
                                }),
                            ))
                            .when_some(dir, |r, d| {
                                r.child(subtle_action_button(
                                    "ov-ak-dir",
                                    tr(lang, "打开目录", "開啟目錄", "Folder"),
                                    Some(IconName::FolderOpen),
                                    cx,
                                    cx.listener(move |this, _, _, cx| {
                                        if let Err(e) = open_folder(&d) {
                                            this.toast_err(format!("{}", e), cx);
                                        }
                                    }),
                                ))
                            })
                            .child(subtle_action_button(
                                "ov-ak-upd",
                                tr(lang, "更新安装", "更新安裝", "Update"),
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
                            format!("已安装 · 内存占用 {:.1} MB", app.smooth.process.total_mem_mb),
                            format!("已安裝 · 記憶體佔用 {:.1} MB", app.smooth.process.total_mem_mb),
                            format!("Installed · RAM {:.1} MB", app.smooth.process.total_mem_mb),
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
                        .items_center()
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
                            let dir = smooth_dir.clone();
                            row.child(subtle_action_button(
                                "ov-sm-launch",
                                tr(lang, "启动", "啟動", "Launch"),
                                Some(IconName::Play),
                                cx,
                                cx.listener(|_this, _, _, cx| {
                                    cx.spawn(async move |this, cx| {
                                        let res = cx
                                            .background_executor()
                                            .spawn(async { smooth::restart_smooth() })
                                            .await;
                                        let _ = this.update(cx, |this, cx| {
                                            if let Err(e) = res {
                                                this.toast_err(format!("{}", e), cx);
                                            }
                                        });
                                    })
                                    .detach();
                                }),
                            ))
                            .when_some(dir, |r, d| {
                                r.child(subtle_action_button(
                                    "ov-sm-dir",
                                    tr(lang, "打开目录", "開啟目錄", "Folder"),
                                    Some(IconName::FolderOpen),
                                    cx,
                                    cx.listener(move |this, _, _, cx| {
                                        if let Err(e) = open_folder(&d) {
                                            this.toast_err(format!("{}", e), cx);
                                        }
                                    }),
                                ))
                            })
                            .child(subtle_action_button(
                                "ov-sm-upd",
                                tr(lang, "更新安装", "更新安裝", "Update"),
                                None,
                                cx,
                                cx.listener(|this, _, _, cx| {
                                    this.start_install_suite_app(SuiteApp::Smooth, cx);
                                }),
                            ))
                        }),
                    true,
                    cx,
                )),
        )
        .into_any_element()
}
