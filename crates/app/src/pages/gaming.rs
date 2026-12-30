use crate::app::SettingsApp;
use crate::ui::{
    card, page_header, section_title, segmented_options, setting_row, switch_row,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::*;
use rws_win_api::{accessibility, advanced, native_pages};
use std::path::Path;

pub fn render(
    app: &mut SettingsApp,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let mut gpu_card = card(cx);
    if app.gpu_app_prefs.is_empty() {
        gpu_card = gpu_card.child(setting_row(
            "尚未自定义应用 GPU 首选项",
            "点击右侧「添加应用 (.exe)」直接为任意游戏或专业软件锁定高性能独立显卡",
            Button::new("gm-add-gpu-empty")
                .primary()
                .small()
                .icon(IconName::Plus)
                .label("添加 .exe")
                .on_click(cx.listener(|this, _, _, cx| {
                    pick_and_add_gpu_app(this, cx);
                })),
            true,
            cx,
        ));
    } else {
        let len = app.gpu_app_prefs.len();
        for (i, pref) in app.gpu_app_prefs.iter().enumerate() {
            let exe_full = pref.exe_path.clone();
            let exe_for_del = pref.exe_path.clone();
            let fname = Path::new(&pref.exe_path)
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| pref.exe_path.clone());
            let cur_mode = match pref.mode {
                1 => "1",
                2 => "2",
                _ => "0",
            };
            let entity = cx.entity().clone();
            let id_pref = format!("gm-gpu-{}", i);

            gpu_card = gpu_card.child(setting_row(
                fname,
                pref.exe_path.clone(),
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(segmented_options(
                        &id_pref,
                        &[("0", "系统自动"), ("1", "节能核显"), ("2", "高性能独显")],
                        cur_mode,
                        cx,
                        move |val, _, app_cx| {
                            let mode: u32 = val.parse().unwrap_or(0);
                            let p = exe_full.clone();
                            entity.update(app_cx, |this, cx| {
                                if let Err(e) = native_pages::set_gpu_app_pref(&p, mode) {
                                    this.toast_err(format!("{}", e), cx);
                                } else {
                                    this.gpu_app_prefs = native_pages::query_gpu_app_prefs();
                                    this.toast_ok("已更新该应用 GPU 渲染策略", cx);
                                }
                            });
                        },
                    ))
                    .child(
                        Button::new(SharedString::from(format!("gm-gpu-del-{}", i)))
                            .ghost()
                            .xsmall()
                            .icon(IconName::Trash)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                match native_pages::remove_gpu_app_pref(&exe_for_del) {
                                    Ok(()) => {
                                        this.gpu_app_prefs = native_pages::query_gpu_app_prefs();
                                        this.toast_ok("已移除该应用 GPU 自定义规则", cx);
                                    }
                                    Err(e) => this.toast_err(format!("{}", e), cx),
                                }
                            })),
                    ),
                i + 1 == len,
                cx,
            ));
        }
    }

    v_flex()
        .w_full()
        .child(page_header(
            "游戏与显卡调度",
            "原生管理游戏模式、Game Bar、HAGS、VRR、GameDVR 帧率与每应用独立显卡首选项",
            Some(
                Button::new("gm-add-gpu-btn")
                    .primary()
                    .small()
                    .icon(IconName::Plus)
                    .label("添加应用 GPU 规则")
                    .on_click(cx.listener(|this, _, _, cx| {
                        pick_and_add_gpu_app(this, cx);
                    }))
                    .into_any_element(),
            ),
            cx,
        ))
        .child(section_title("核心游戏性能开关", cx))
        .child(
            card(cx)
                .child(switch_row(
                    "gm-mode",
                    "Windows 游戏模式 (AutoGameModeEnabled)",
                    "游戏运行时抑制 Windows 更新与后台通知干扰，稳定帧时间",
                    app.advanced.game_mode,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.advanced.game_mode = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = advanced::set_game_mode(v);
                            })
                            .detach();
                        this.toast_ok("已更新游戏模式", cx);
                    }),
                ))
                .child(switch_row(
                    "gm-bar",
                    "Xbox Game Bar 与后台游戏捕获",
                    "关闭可避免 Win+G 浮层与后台录制占用显卡编码器资源",
                    app.system_extras.game_bar_enabled,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.system_extras.game_bar_enabled = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = accessibility::set_game_bar(v);
                            })
                            .detach();
                        this.toast_ok("已更新 Xbox Game Bar 开关", cx);
                    }),
                ))
                .child(switch_row(
                    "gm-dvr-60",
                    "GameDVR 60 FPS 高帧率录屏模式",
                    "直接写入 GameDVR\\VideoEncodingFrameRateMode（关闭则为 30 FPS）",
                    app.gamedvr_fps60,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.gamedvr_fps60 = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = native_pages::set_gamedvr_fps_60(v);
                            })
                            .detach();
                        this.toast_ok(
                            if v {
                                "GameDVR 录制已设为 60 FPS"
                            } else {
                                "GameDVR 录制已设为 30 FPS"
                            },
                            cx,
                        );
                    }),
                ))
                .child(switch_row(
                    "gm-hags",
                    "硬件加速 GPU 计划 (HAGS)",
                    "将显存调度交由显卡硬件处理以降低延迟（重启系统后生效）",
                    app.advanced.hags_enabled,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| match advanced::set_hags(*checked) {
                        Ok(()) => {
                            this.advanced.hags_enabled = *checked;
                            this.toast_ok("已更新 HAGS（重启电脑后生效）", cx);
                        }
                        Err(e) => this.toast_err(format!("写入失败（需管理员权限）: {}", e), cx),
                    }),
                ))
                .child(switch_row(
                    "gm-vrr",
                    "可变刷新率优化 (VRR / G-Sync / FreeSync)",
                    "为窗口化游戏启用 DirectX 可变刷新率与低延迟交换链优化",
                    app.system_extras.vrr_enabled,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.system_extras.vrr_enabled = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = accessibility::set_vrr_enabled(v);
                            })
                            .detach();
                        this.toast_ok("已更新 VRR 图形优化设置", cx);
                    }),
                )),
        )
        .child(section_title(
            format!("每应用 GPU 显卡首选项（UserGpuPreferences · {} 项）", app.gpu_app_prefs.len()),
            cx,
        ))
        .child(gpu_card)
        .into_any_element()
}

fn pick_and_add_gpu_app(_app: &mut SettingsApp, cx: &mut Context<SettingsApp>) {
    cx.spawn(async move |this, cx| {
        let picked = cx
            .background_executor()
            .spawn(async {
                native_pages::pick_file_dialog("选择要指定显卡的应用程序", "可执行程序", "*.exe")
            })
            .await;
        if let Some(path) = picked {
            let res = cx
                .background_executor()
                .spawn(async move {
                    native_pages::set_gpu_app_pref(&path, 2).map(|_| path)
                })
                .await;
            let _ = this.update(cx, |this, cx| match res {
                Ok(p) => {
                    this.gpu_app_prefs = native_pages::query_gpu_app_prefs();
                    this.toast_ok(format!("已为 {} 启用高性能独显首选项", p), cx);
                }
                Err(e) => this.toast_err(format!("{}", e), cx),
            });
        }
    })
    .detach();
}
