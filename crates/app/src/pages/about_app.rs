use crate::app::{SettingsApp, UpdateStatus};
use crate::assets::APP_LOGO_PATH;
use crate::ui::{card, page_header, progress_bar, section_title, setting_row, status_pill, switch_row};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, Sizable as _, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::version::{APP_VERSION, CURRENT_CHANGELOG, GITHUB_OWNER, GITHUB_REPO};
use rws_core::AppConfig;
use rws_win_api::{integration, open_folder, run_shell_open};

pub fn render(
    app: &mut SettingsApp,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let repo_url = format!("https://github.com/{}/{}", GITHUB_OWNER, GITHUB_REPO);
    let cfg_dir = AppConfig::config_path()
        .parent()
        .map(|p| p.display().to_string())
        .unwrap_or_default();

    let (status_title, status_desc, is_ok_pill, pill_txt) = match &app.update_status {
        UpdateStatus::Idle => (
            "准备检查更新".to_string(),
            format!("当前版本 v{} · 仓库 {}/{}", APP_VERSION, GITHUB_OWNER, GITHUB_REPO),
            true,
            "v0.1.0".to_string(),
        ),
        UpdateStatus::Checking => (
            "正在从 GitHub 免限流通道检查最新版本...".to_string(),
            "直连 releases/latest，不消耗 API 配额".to_string(),
            false,
            "检查中".to_string(),
        ),
        UpdateStatus::UpToDate(tag) => (
            format!("已是最新版本 ({})", tag),
            format!("当前运行 v{}，与 GitHub 最新正式版一致", APP_VERSION),
            true,
            "最新".to_string(),
        ),
        UpdateStatus::Available(rel) => (
            format!("发现新版本 {}！", rel.tag),
            "支持一键原地热更新，下载完成后自动替换并重启新版本".to_string(),
            false,
            "可更新".to_string(),
        ),
        UpdateStatus::Downloading { label, percent } => (
            label.clone(),
            format!("下载进度 {:.0}% · 完成后自动校验 SHA256 并重启", percent),
            false,
            format!("{:.0}%", percent),
        ),
        UpdateStatus::Error(err) => (
            "检查更新未完成".to_string(),
            err.clone(),
            false,
            "重试".to_string(),
        ),
    };

    let available_release = match &app.update_status {
        UpdateStatus::Available(r) => Some(r.clone()),
        _ => None,
    };
    let dl_progress = match &app.update_status {
        UpdateStatus::Downloading { percent, .. } => Some(*percent),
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
                                .child(status_pill("MIT 开源", true, cx)),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child("纯 Rust + gpui-fast 硬件加速重构的 Windows 11 全原生现代设置中心"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(format!("仓库：{}", repo_url)),
                        ),
                ),
        )
        .child(
            h_flex()
                .gap_2()
                .child(
                    Button::new("ab-open-gh")
                        .secondary()
                        .small()
                        .icon(IconName::ExternalLink)
                        .label("GitHub 仓库")
                        .on_click(cx.listener(move |_, _, _, _| {
                            let _ = run_shell_open(&repo_url);
                        })),
                )
                .child(
                    Button::new("ab-check-now")
                        .primary()
                        .small()
                        .icon(IconName::RefreshCw)
                        .label("检查更新")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.start_check_update(false, cx);
                        })),
                ),
        );

    v_flex()
        .w_full()
        .child(page_header(
            "关于与自动更新",
            "自动监测 GitHub Releases 并支持一键热更新，升级后自动展示引导与更新日志",
            None,
            cx,
        ))
        .child(hero)
        .child(section_title("自动更新与热升级", cx))
        .child(
            card(cx)
                .child(setting_row(
                    status_title,
                    status_desc,
                    h_flex()
                        .gap_2()
                        .child(status_pill(pill_txt, is_ok_pill, cx))
                        .when_some(available_release, |row, rel| {
                            row.child(
                                Button::new("ab-hot-update")
                                    .primary()
                                    .small()
                                    .icon(IconName::Download)
                                    .label("立即热更新")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.start_hot_update(rel.clone(), cx);
                                    })),
                            )
                        }),
                    dl_progress.is_none(),
                    cx,
                ))
                .when_some(dl_progress, |c, pct| {
                    c.child(div().px_4().pb_3().child(progress_bar(pct, cx)))
                }),
        )
        .child(div().mt_3().child(
            card(cx)
                .child(switch_row(
                    "ab-auto-upd",
                    "启动时自动检查新版本",
                    "后台静默检查 Loveyou117/RustWinSettings 是否有新 Release 发布",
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
                    format!("当前版本更新日志 (v{} · {})", CURRENT_CHANGELOG.version, CURRENT_CHANGELOG.date),
                    "查看本版本新增功能与全部性能优化亮点",
                    Button::new("ab-whats-new")
                        .secondary()
                        .small()
                        .icon(IconName::Sparkles)
                        .label("查看更新内容")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.show_whats_new = true;
                            cx.notify();
                        })),
                    false,
                    cx,
                ))
                .child(setting_row(
                    "首次使用引导与配置文件",
                    format!("配置目录：{}", cfg_dir),
                    h_flex()
                        .gap_2()
                        .child(
                            Button::new("ab-re-ob")
                                .secondary()
                                .small()
                                .label("重新打开引导向导")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.onboarding_step = 0;
                                    this.show_onboarding = true;
                                    cx.notify();
                                })),
                        )
                        .child(
                            Button::new("ab-open-cfg")
                                .ghost()
                                .small()
                                .icon(IconName::FolderOpen)
                                .label("打开配置目录")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let Err(e) = open_folder(&cfg_dir) {
                                        this.toast_err(format!("{}", e), cx);
                                    }
                                })),
                        )
                        .child(
                            Button::new("ab-orig-win")
                                .ghost()
                                .small()
                                .label("应急打开原版设置")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Err(e) = integration::open_true_native_settings() {
                                        this.toast_err(format!("{}", e), cx);
                                    }
                                })),
                        ),
                    true,
                    cx,
                )),
        ))
        .into_any_element()
}
