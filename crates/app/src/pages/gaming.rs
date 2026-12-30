use crate::app::SettingsApp;
use crate::ui::{
    INPUT_W, card, danger_action_button, page_header, primary_action_button, section_title,
    segmented_options, setting_row, styled_input, subtle_action_button, switch_row,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::*;
use rws_core::{NavPage, tr, tr_owned};
use rws_win_api::{accessibility, advanced, native_pages, user_media_full};
use std::path::Path;

pub fn render(
    app: &mut SettingsApp,
    window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let lang = app.lang();
    let mut gpu_card = card(cx);
    if app.gpu_app_prefs.is_empty() {
        gpu_card = gpu_card.child(setting_row(
            tr(lang, "尚未配置应用图形性能首选项", "尚未設定應用程式圖形效能喜好設定", "No per-app GPU rules configured"),
            tr(
                lang,
                "可为指定程序单独指定使用集成显卡节能模式或独立显卡高性能模式",
                "可為指定程式單獨指定使用內建顯示卡節能模式或獨立顯示卡高效能模式",
                "Assign Power Saving or High Performance GPU per application",
            ),
            primary_action_button(
                "gm-add-gpu-empty",
                tr(lang, "添加应用", "新增應用程式", "Add App"),
                Some(IconName::Plus),
                cx,
                cx.listener(|this, _, _, cx| {
                    pick_and_add_gpu_app(this, cx);
                }),
            ),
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
                        &[
                            ("0", tr(lang, "系统决定", "系統決定", "Auto")),
                            ("1", tr(lang, "节能", "節能", "Power save")),
                            ("2", tr(lang, "高性能", "高效能", "High perf")),
                        ],
                        cur_mode,
                        window,
                        cx,
                        move |val, _, app_cx| {
                            let mode: u32 = val.parse().unwrap_or(0);
                            let p = exe_full.clone();
                            entity.update(app_cx, |this, cx| {
                                let l = this.lang();
                                if let Err(e) = native_pages::set_gpu_app_pref(&p, mode) {
                                    this.toast_err(format!("{}", e), cx);
                                } else {
                                    this.gpu_app_prefs = native_pages::query_gpu_app_prefs();
                                    this.toast_ok(
                                        tr(l, "已更新该应用的图形性能首选项", "已更新該應用程式的圖形效能喜好設定", "GPU preference updated"),
                                        cx,
                                    );
                                }
                            });
                        },
                    ))
                    .child(danger_action_button(
                        SharedString::from(format!("gm-gpu-del-{}", i)),
                        tr(lang, "移除", "移除", "Remove"),
                        Some(IconName::Trash),
                        cx,
                        cx.listener(move |this, _, _, cx| {
                            let l = this.lang();
                            match native_pages::remove_gpu_app_pref(&exe_for_del) {
                                Ok(()) => {
                                    this.gpu_app_prefs = native_pages::query_gpu_app_prefs();
                                    this.toast_ok(
                                        tr(l, "已移除该应用的图形规则", "已移除該應用程式的圖形規則", "App GPU rule removed"),
                                        cx,
                                    );
                                }
                                Err(e) => this.toast_err(format!("{}", e), cx),
                            }
                        }),
                    )),
                i + 1 == len,
                cx,
            ));
        }
    }

    v_flex()
        .w_full()
        .child(page_header(
            NavPage::Gaming.title_loc(lang),
            NavPage::Gaming.subtitle_loc(lang),
            Some(
                primary_action_button(
                    "gm-add-gpu-btn",
                    tr(lang, "添加应用规则", "新增應用規則", "Add App Rule"),
                    Some(IconName::Plus),
                    cx,
                    cx.listener(|this, _, _, cx| {
                        pick_and_add_gpu_app(this, cx);
                    }),
                )
                .into_any_element(),
            ),
            cx,
        ))
        .child(section_title(
            tr(lang, "游戏性能与录制", "遊戲效能與錄製", "Gaming Performance & Captures"),
            cx,
        ))
        .child({
            let mut perf_card = card(cx)
                .child(switch_row(
                    "gm-mode",
                    tr(lang, "游戏模式", "遊戲模式", "Game Mode"),
                    tr(
                        lang,
                        "运行游戏时减少后台更新与通知干扰，保持更稳定的帧率",
                        "執行遊戲時減少背景更新與通知干擾，維持更穩定的影格率",
                        "Reduce background activity and notifications for steadier FPS",
                    ),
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
                        let l = this.lang();
                        this.toast_ok(tr(l, "已更新游戏模式", "已更新遊戲模式", "Game Mode updated"), cx);
                    }),
                ))
                .child(switch_row(
                    "gm-bar",
                    "Xbox Game Bar",
                    tr(
                        lang,
                        "控制 Win + G 游戏覆盖层及后台捕获功能",
                        "控制 Win + G 遊戲覆蓋層與背景擷取功能",
                        "Control Win + G overlay and background game capture",
                    ),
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
                        let l = this.lang();
                        this.toast_ok(
                            tr(l, "已更新 Xbox Game Bar 设置", "已更新 Xbox Game Bar 設定", "Xbox Game Bar updated"),
                            cx,
                        );
                    }),
                ))
                .child(switch_row(
                    "gm-dvr-60",
                    tr(lang, "游戏录制 60 FPS 模式", "遊戲錄影 60 FPS 模式", "60 FPS Game Capture"),
                    tr(
                        lang,
                        "开启后以 60 帧录制屏幕视频，关闭则为 30 帧",
                        "開啟後以 60 幀錄製螢幕影片，關閉則為 30 幀",
                        "Record gameplay clips at 60 FPS when enabled (30 FPS when off)",
                    ),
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
                        let l = this.lang();
                        this.toast_ok(
                            if v {
                                tr(l, "游戏录制已设为 60 FPS", "遊戲錄影已設為 60 FPS", "Capture frame rate set to 60 FPS")
                            } else {
                                tr(l, "游戏录制已设为 30 FPS", "遊戲錄影已設為 30 FPS", "Capture frame rate set to 30 FPS")
                            },
                            cx,
                        );
                    }),
                ))
                .child(switch_row(
                    "gm-hags",
                    tr(lang, "硬件加速 GPU 计划", "硬體加速 GPU 排程", "Hardware-accelerated GPU scheduling"),
                    tr(
                        lang,
                        "由显卡硬件直接管理显存调度以降低延迟（重启电脑后生效）",
                        "由顯示卡硬體直接管理視訊記憶體排程以降低延遲（重新啟動後生效）",
                        "Reduce latency by letting the GPU manage scheduling (reboot required)",
                    ),
                    app.advanced.hags_enabled,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let l = this.lang();
                        match advanced::set_hags(*checked) {
                            Ok(()) => {
                                this.advanced.hags_enabled = *checked;
                                this.toast_ok(
                                    tr(l, "已更新硬件加速 GPU 计划（重启后生效）", "已更新硬體加速 GPU 排程（重新啟動後生效）", "HAGS updated (takes effect after restart)"),
                                    cx,
                                );
                            }
                            Err(e) => this.toast_err(
                                tr_owned(
                                    l,
                                    format!("写入失败（需要管理员权限）：{}", e),
                                    format!("寫入失敗（需要系統管理員權限）：{}", e),
                                    format!("Failed (Administrator required): {}", e),
                                ),
                                cx,
                            ),
                        }
                    }),
                ))
                .child(switch_row(
                    "gm-vrr",
                    tr(lang, "可变刷新率优化", "可變更新率最佳化", "Variable refresh rate optimization"),
                    tr(
                        lang,
                        "为窗口化游戏启用可变刷新率与低延迟交换链优化",
                        "為視窗化遊戲啟用可變更新率與低延遲交換鏈最佳化",
                        "Enable VRR and low-latency optimizations for windowed games",
                    ),
                    app.system_extras.vrr_enabled,
                    !app.win_caps.supports_win11_gaming,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.system_extras.vrr_enabled = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = accessibility::set_vrr_enabled(v);
                            })
                            .detach();
                        let l = this.lang();
                        this.toast_ok(
                            tr(l, "已更新可变刷新率优化", "已更新可變更新率最佳化", "VRR optimization updated"),
                            cx,
                        );
                    }),
                ));
        if app.win_caps.supports_win11_gaming {
            perf_card = perf_card
                .child(switch_row(
                    "gm-win-opt",
                    tr(lang, "窗口化游戏优化（Windows 11）", "視窗化遊戲最佳化（Windows 11）", "Optimizations for windowed games (Windows 11)"),
                    tr(
                        lang,
                        "在 DX10/DX11 窗口与无边框模式下启用独立翻转模型以显著降低输入延迟",
                        "在 DX10/DX11 視窗與無邊框模式下啟用獨立翻轉模型以顯著降低輸入延遲",
                        "Reduce latency and unlock modern presentation in windowed DX10/DX11 games",
                    ),
                    app.gaming_extras.windowed_game_opt,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.gaming_extras.windowed_game_opt = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = user_media_full::set_windowed_game_opt(v);
                            })
                            .detach();
                        let l = this.lang();
                        this.toast_ok(
                            tr(l, "已更新窗口化游戏优化设置", "已更新視窗化遊戲最佳化設定", "Windowed game optimization updated"),
                            cx,
                        );
                    }),
                ))
                .child(switch_row(
                    "gm-auto-hdr",
                    tr(lang, "自动 HDR（Windows 11）", "自動 HDR（Windows 11）", "Auto HDR (Windows 11)"),
                    tr(
                        lang,
                        "在支持 HDR 的显示器上自动将兼容 SDR 游戏增强至高动态范围画质",
                        "在支援 HDR 的顯示器上自動將相容 SDR 遊戲增強至高動態範圍畫質",
                        "Automatically upgrade supported SDR games to HDR on HDR displays",
                    ),
                    app.gaming_extras.auto_hdr,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.gaming_extras.auto_hdr = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = user_media_full::set_auto_hdr(v);
                            })
                            .detach();
                        let l = this.lang();
                        this.toast_ok(
                            tr(l, "已更新自动 HDR 设置", "已更新自動 HDR 設定", "Auto HDR setting updated"),
                            cx,
                        );
                    }),
                ));
        }
        perf_card
    })
        .child(section_title(
            tr(lang, "屏幕录制与音频捕获（GameDVR）", "螢幕錄製與音訊擷取（GameDVR）", "Captures & Audio Recording (GameDVR)"),
            cx,
        ))
        .child({
            let e_dur = cx.entity().clone();
            let e_bit = cx.entity().clone();
            let dur_cur = match app.gaming_extras.max_record_mins {
                30 => "30",
                60 => "60",
                120 => "120",
                240 => "240",
                _ => "120",
            };
            let bit_cur = match app.gaming_extras.audio_bitrate_kbps {
                96 => "96",
                128 => "128",
                160 => "160",
                192 => "192",
                _ => "128",
            };
            let mut cap_card = card(cx)
                .child(setting_row(
                    tr(lang, "录屏与截图保存位置", "錄影與擷圖儲存位置", "Captures save folder"),
                    tr(lang, "指定 Win + Alt + R 游戏录制视频与截图的输出目录", "指定 Win + Alt + R 遊戲錄影與擷圖的輸出目錄", "Destination folder for Win + Alt + R gameplay clips and screenshots"),
                    h_flex()
                        .items_center()
                        .gap_2()
                        .child(styled_input(&app.capture_folder_input, Some(INPUT_W), None, false, cx))
                        .child(primary_action_button(
                            "gm-cap-save",
                            tr(lang, "保存目录", "儲存目錄", "Save"),
                            None,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                let dir = this.capture_folder_input.read(cx).value().to_string();
                                let l = this.lang();
                                match user_media_full::set_gamedvr_capture_folder(&dir) {
                                    Ok(()) => {
                                        this.gaming_extras.capture_folder = dir.trim().to_string();
                                        this.toast_ok(
                                            tr(l, "已更新录屏保存目录", "已更新錄影儲存目錄", "Captures folder updated"),
                                            cx,
                                        );
                                    }
                                    Err(e) => this.toast_err(format!("{}", e), cx),
                                }
                            }),
                        )),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "单次最长录制时长", "單次最長錄製時間", "Max recording length"),
                    tr(lang, "达到上限后自动分段结束本次游戏录屏", "達到上限後自動停止本次遊戲錄影", "Maximum continuous duration per clip"),
                    segmented_options(
                        "gm-cap-dur",
                        &[
                            ("30", tr(lang, "30 分钟", "30 分鐘", "30 min")),
                            ("60", tr(lang, "1 小时", "1 小時", "1 hr")),
                            ("120", tr(lang, "2 小时", "2 小時", "2 hr")),
                            ("240", tr(lang, "4 小时", "4 小時", "4 hr")),
                        ],
                        dur_cur,
                        window,
                        cx,
                        move |val, _, app_cx| {
                            let mins: u32 = val.parse().unwrap_or(120);
                            e_dur.update(app_cx, |this, cx| {
                                this.gaming_extras.max_record_mins = mins;
                                cx.background_executor()
                                    .spawn(async move {
                                        let _ = user_media_full::set_gamedvr_max_duration(mins);
                                    })
                                    .detach();
                                let l = this.lang();
                                this.toast_ok(
                                    tr_owned(
                                        l,
                                        format!("最长录制时长已设为 {} 分钟", mins),
                                        format!("最長錄製時間已設為 {} 分鐘", mins),
                                        format!("Max recording length set to {} min", mins),
                                    ),
                                    cx,
                                );
                            });
                        },
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr(lang, "录屏音频码率", "錄影音訊位元率", "Recorded audio quality"),
                    tr(lang, "码率越高音频保真度越好，文件体积略增", "位元率越高音質越佳，檔案體積略增", "Higher bitrate improves recorded audio fidelity"),
                    segmented_options(
                        "gm-cap-bit",
                        &[("96", "96 kbps"), ("128", "128 kbps"), ("160", "160 kbps"), ("192", "192 kbps")],
                        bit_cur,
                        window,
                        cx,
                        move |val, _, app_cx| {
                            let kbps: u32 = val.parse().unwrap_or(128);
                            e_bit.update(app_cx, |this, cx| {
                                this.gaming_extras.audio_bitrate_kbps = kbps;
                                cx.background_executor()
                                    .spawn(async move {
                                        let _ = user_media_full::set_gamedvr_audio_bitrate(kbps);
                                    })
                                    .detach();
                                let l = this.lang();
                                this.toast_ok(
                                    tr_owned(
                                        l,
                                        format!("录屏音频码率已设为 {} kbps", kbps),
                                        format!("錄影音訊位元率已設為 {} kbps", kbps),
                                        format!("Audio bitrate set to {} kbps", kbps),
                                    ),
                                    cx,
                                );
                            });
                        },
                    ),
                    !app.win_caps.supports_xbox_network,
                    cx,
                ));
            if app.win_caps.supports_xbox_network {
                cap_card = cap_card.child(setting_row(
                    tr(lang, "Xbox 网络与 Teredo NAT 诊断（Windows 10）", "Xbox 網路與 Teredo NAT 診斷（Windows 10）", "Xbox Networking & Teredo NAT (Windows 10)"),
                    app.xbox_net_result.clone().unwrap_or_else(|| {
                        tr(
                            lang,
                            "检测 Xbox Live 多人联机服务器连通性与 Teredo NAT 隧道状态",
                            "偵測 Xbox Live 多人連線伺服器連通性與 Teredo NAT 通道狀態",
                            "Check Xbox Live multiplayer connectivity and Teredo NAT status",
                        )
                        .to_string()
                    }),
                    subtle_action_button(
                        "gm-xbox-net-test",
                        tr(lang, "立即检测", "立即偵測", "Check now"),
                        Some(IconName::RefreshCw),
                        cx,
                        cx.listener(|_this, _, _, cx| {
                            cx.spawn(async move |this, cx| {
                                let msg = cx
                                    .background_executor()
                                    .spawn(async { user_media_full::test_xbox_network() })
                                    .await;
                                let _ = this.update(cx, |this, cx| {
                                    this.xbox_net_result = Some(msg.clone());
                                    this.toast_ok(msg, cx);
                                });
                            })
                            .detach();
                        }),
                    ),
                    true,
                    cx,
                ));
            }
            cap_card
        })
        .child(section_title(
            tr_owned(
                lang,
                format!("图形性能首选项（{} 项）", app.gpu_app_prefs.len()),
                format!("圖形效能喜好設定（{} 項）", app.gpu_app_prefs.len()),
                format!("Graphics Performance Preferences ({})", app.gpu_app_prefs.len()),
            ),
            cx,
        ))
        .child(gpu_card)
        .into_any_element()
}

fn pick_and_add_gpu_app(app: &mut SettingsApp, cx: &mut Context<SettingsApp>) {
    let lang = app.lang();
    let title = tr(lang, "选择应用程序", "選擇應用程式", "Select Application");
    let filter_lbl = tr(lang, "可执行文件 (*.exe)", "執行檔 (*.exe)", "Executable (*.exe)");
    cx.spawn(async move |this, cx| {
        let picked = cx
            .background_executor()
            .spawn(async move { native_pages::pick_file_dialog(title, filter_lbl, "*.exe") })
            .await;
        if let Some(path) = picked {
            let res = cx
                .background_executor()
                .spawn(async move {
                    native_pages::set_gpu_app_pref(&path, 2)
                        .map(|_| (path, native_pages::query_gpu_app_prefs()))
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                let l = this.lang();
                match res {
                    Ok((p, list)) => {
                        this.gpu_app_prefs = list;
                        this.toast_ok(
                            tr_owned(
                                l,
                                format!("已为 {} 启用高性能显卡选项", p),
                                format!("已為 {} 啟用高效能顯示卡選項", p),
                                format!("Set High Performance GPU for {}", p),
                            ),
                            cx,
                        );
                    }
                    Err(e) => this.toast_err(format!("{}", e), cx),
                }
            });
        }
    })
    .detach();
}
