use crate::app::{SettingsApp, UpdateStatus};
use crate::assets::APP_LOGO_PATH;
use crate::ui::{
    card, loading_box, page_header, primary_action_button, progress_banner, section_title,
    setting_row, status_pill, subtle_action_button, switch_row,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::version::{APP_VERSION, GITHUB_OWNER, GITHUB_REPO, changelog_for};
use rws_core::{AppConfig, NavPage, tr, tr_owned};
use rws_win_api::{integration, open_folder, run_shell_open};

pub fn render(
    app: &mut SettingsApp,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let lang = app.lang();
    let cl = changelog_for(lang);
    let repo_url = format!("https://github.com/{}/{}", GITHUB_OWNER, GITHUB_REPO);
    let cfg_dir = AppConfig::config_path()
        .parent()
        .map(|p| p.display().to_string())
        .unwrap_or_default();

    let (status_title, status_desc, is_ok_pill, pill_txt) = match &app.update_status {
        UpdateStatus::Idle => (
            tr(lang, "软件更新就绪", "軟體更新就緒", "Ready to check for updates").to_string(),
            tr_owned(
                lang,
                format!("当前版本 v{} · 仓库 {}/{}", APP_VERSION, GITHUB_OWNER, GITHUB_REPO),
                format!("目前版本 v{} · 儲存庫 {}/{}", APP_VERSION, GITHUB_OWNER, GITHUB_REPO),
                format!("Current v{} · Repo {}/{}", APP_VERSION, GITHUB_OWNER, GITHUB_REPO),
            ),
            true,
            format!("v{}", APP_VERSION),
        ),
        UpdateStatus::Checking => (
            tr(lang, "正在检查更新...", "正在檢查更新...", "Checking for updates...").to_string(),
            tr(
                lang,
                "正在连接 GitHub 发布渠道获取最新正式版本信息",
                "正在連線 GitHub 發佈頻道取得最新正式版本資訊",
                "Connecting to GitHub Releases to check the latest version",
            ).to_string(),
            false,
            tr(lang, "检查中", "檢查中", "Checking").to_string(),
        ),
        UpdateStatus::UpToDate(tag) => (
            tr_owned(
                lang,
                format!("当前已是最新版本（{}）", tag),
                format!("目前已是最新版本（{}）", tag),
                format!("You're up to date ({})", tag),
            ),
            tr_owned(
                lang,
                format!("正在运行 v{}，与最新正式版本保持一致", APP_VERSION),
                format!("正在執行 v{}，與最新正式版本保持一致", APP_VERSION),
                format!("Running v{}, matching the latest official release", APP_VERSION),
            ),
            true,
            tr(lang, "最新", "最新", "Up to date").to_string(),
        ),
        UpdateStatus::Available(rel) => (
            tr_owned(
                lang,
                format!("发现新版本 {}", rel.tag),
                format!("發現新版本 {}", rel.tag),
                format!("Update available: {}", rel.tag),
            ),
            tr(
                lang,
                "支持在线下载更新包并自动完成替换重启",
                "支援線上下載更新套件並自動完成取代與重新啟動",
                "Download and hot-apply the update automatically",
            ).to_string(),
            false,
            tr(lang, "可更新", "可更新", "Available").to_string(),
        ),
        UpdateStatus::Downloading { label, percent } => (
            label.clone(),
            tr_owned(
                lang,
                format!("下载进度 {:.0}% · 完成后将自动校验并重启", percent),
                format!("下載進度 {:.0}% · 完成後將自動校驗並重新啟動", percent),
                format!("Downloading {:.0}% · Will verify and restart automatically", percent),
            ),
            false,
            format!("{:.0}%", percent),
        ),
        UpdateStatus::Error(err) => (
            tr(lang, "检查更新未完成", "檢查更新未完成", "Update check failed").to_string(),
            err.clone(),
            false,
            tr(lang, "重试", "重試", "Retry").to_string(),
        ),
    };

    let available_release = match &app.update_status {
        UpdateStatus::Available(r) => Some(r.clone()),
        _ => None,
    };
    let is_checking = matches!(app.update_status, UpdateStatus::Checking);
    let dl_info = match &app.update_status {
        UpdateStatus::Downloading { label, percent } => Some((label.clone(), *percent)),
        _ => None,
    };

    let hero = h_flex()
        .w_full()
        .p_5()
        .mb_4()
        .rounded(cx.theme().radius_lg)
        .border_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().group_box)
        .shadow_xs()
        .items_center()
        .justify_between()
        .gap_4()
        .child(
            h_flex()
                .items_center()
                .gap_4()
                .child(img(APP_LOGO_PATH).size(px(58.0)))
                .child(
                    v_flex()
                        .gap_1()
                        .child(
                            h_flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .text_xl()
                                        .font_semibold()
                                        .text_color(cx.theme().foreground)
                                        .child("RustWinSettings"),
                                )
                                .child(status_pill(format!("v{}", APP_VERSION), true, cx))
                                .child(status_pill(
                                    tr(lang, "MIT 开源协议", "MIT 開源授權", "MIT License"),
                                    true,
                                    cx,
                                )),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(tr(
                                    lang,
                                    "基于 Rust 与硬件加速图形框架构建的 Windows 10 / 11 系统设置中心",
                                    "基於 Rust 與硬體加速圖形框架建置的 Windows 10 / 11 系統設定中心",
                                    "GPU-accelerated native Windows 10 / 11 Settings built in Rust",
                                )),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(tr_owned(
                                    lang,
                                    format!("项目主页：{}", repo_url),
                                    format!("專案首頁：{}", repo_url),
                                    format!("Repository: {}", repo_url),
                                )),
                        ),
                ),
        )
        .child(
            h_flex()
                .gap_2()
                .child(subtle_action_button(
                    "ab-open-gh",
                    tr(lang, "项目主页", "專案首頁", "GitHub"),
                    Some(IconName::ExternalLink),
                    cx,
                    cx.listener(move |_, _, _, _| {
                        let _ = run_shell_open(&repo_url);
                    }),
                ))
                .child(primary_action_button(
                    "ab-check-now",
                    if is_checking {
                        tr(lang, "检查中...", "檢查中...", "Checking...")
                    } else {
                        tr(lang, "检查更新", "檢查更新", "Check Updates")
                    },
                    Some(IconName::RefreshCw),
                    cx,
                    cx.listener(|this, _, _, cx| {
                        this.start_check_update(false, cx);
                    }),
                )),
        );

    let update_section = if is_checking {
        loading_box(
            tr(lang, "正在检查新版本", "正在檢查新版本", "Checking for Updates"),
            tr(lang, "正在查询 GitHub Releases 最新版本信息...", "正在查詢 GitHub Releases 最新版本資訊...", "Querying latest release from GitHub..."),
            cx,
        )
    } else if let Some((lbl, pct)) = dl_info {
        progress_banner(
            tr(lang, "正在下载并安装更新", "正在下載並安裝更新", "Downloading & Installing Update"),
            lbl,
            pct,
            cx,
        )
    } else {
        card(cx).child(setting_row(
            status_title,
            status_desc,
            h_flex()
                .gap_2()
                .child(status_pill(pill_txt, is_ok_pill, cx))
                .when_some(available_release, |row, rel| {
                    row.child(primary_action_button(
                        "ab-hot-update",
                        tr(lang, "立即更新", "立即更新", "Update Now"),
                        Some(IconName::Download),
                        cx,
                        cx.listener(move |this, _, _, cx| {
                            this.start_hot_update(rel.clone(), cx);
                        }),
                    ))
                }),
            true,
            cx,
        ))
    };

    v_flex()
        .w_full()
        .child(page_header(
            NavPage::AboutApp.title_loc(lang),
            NavPage::AboutApp.subtitle_loc(lang),
            None,
            cx,
        ))
        .child(hero)
        .child(section_title(tr(lang, "软件更新", "軟體更新", "Software Updates"), cx))
        .child(update_section)
        .child(section_title(tr(lang, "常规选项", "一般選項", "General"), cx))
        .child(
            card(cx)
                .child(switch_row(
                    "ab-auto-upd",
                    tr(lang, "启动时自动检查更新", "啟動時自動檢查更新", "Check for updates on startup"),
                    tr(lang, "在后台静默检查是否有新版本发布", "在背景靜默檢查是否有新版本發佈", "Silently check GitHub Releases in the background"),
                    app.config.auto_check_updates,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        this.config.auto_check_updates = *checked;
                        this.save_config_async(cx);
                        cx.notify();
                    }),
                ))
                .child(setting_row(
                    tr_owned(
                        lang,
                        format!("版本更新日志（v{} · {}）", cl.version, cl.date),
                        format!("版本更新記錄（v{} · {}）", cl.version, cl.date),
                        format!("Release Notes (v{} · {})", cl.version, cl.date),
                    ),
                    tr(
                        lang,
                        "查看当前版本的新增功能、优化改进与 Bug 修复记录",
                        "檢視目前版本的新增功能、最佳化改進與 Bug 修復記錄",
                        "View new features, optimizations, and bug fixes in this release",
                    ),
                    subtle_action_button(
                        "ab-whats-new",
                        tr(lang, "查看更新内容", "檢視更新內容", "What's New"),
                        Some(IconName::Sparkles),
                        cx,
                        cx.listener(|this, _, _, cx| {
                            this.show_whats_new = true;
                            cx.notify();
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "引导向导与配置文件", "引導精靈與設定檔", "Setup Wizard & Configuration"),
                    tr_owned(
                        lang,
                        format!("配置目录：{}", cfg_dir),
                        format!("設定目錄：{}", cfg_dir),
                        format!("Config folder: {}", cfg_dir),
                    ),
                    h_flex()
                        .gap_2()
                        .child(subtle_action_button(
                            "ab-re-ob",
                            tr(lang, "重新运行引导", "重新執行引導", "Run Wizard"),
                            None,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                this.onboarding_step = 0;
                                this.show_onboarding = true;
                                cx.notify();
                            }),
                        ))
                        .child(subtle_action_button(
                            "ab-open-cfg",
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
                            "ab-orig-win",
                            tr(lang, "打开原版设置", "開啟原版設定", "Stock Settings"),
                            None,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                if let Err(e) = integration::open_true_native_settings() {
                                    this.toast_err(format!("{}", e), cx);
                                }
                            }),
                        )),
                    true,
                    cx,
                )),
        )
        .into_any_element()
}
