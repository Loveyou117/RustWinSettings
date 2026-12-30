use crate::app::{SettingsApp, SystemTab};
use crate::ui::{
    card, page_header, progress_bar, section_title, segmented_options, setting_row, status_pill,
    switch_row, tab_strip,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::slider::Slider;
use gpui_kit::component::{ActiveTheme, Icon, Sizable as _, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_shell_suite::process::format_bytes;
use rws_win_api::{accessibility, advanced, audio_ext, display_ext, power_ext, system};

pub fn render(
    app: &mut SettingsApp,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let entity = cx.entity().clone();
    let tabs = tab_strip(
        "sys-tab",
        &[
            (SystemTab::Display, "显示与夜灯"),
            (SystemTab::Sound, "声音与合成器"),
            (SystemTab::Power, "电源与睡眠"),
            (SystemTab::Storage, "存储与清理"),
            (SystemTab::Extras, "通知 · 多任务 · 剪贴板 · 远程"),
            (SystemTab::About, "关于 · 激活 · 恢复"),
        ],
        app.system_tab,
        cx,
        move |tab, _, app_cx| {
            entity.update(app_cx, |this, cx| {
                this.system_tab = tab;
                if tab == SystemTab::Sound {
                    this.refresh_audio_sessions(cx);
                }
                cx.notify();
            });
        },
    );

    let body = match app.system_tab {
        SystemTab::Display => render_display(app, cx),
        SystemTab::Sound => render_sound(app, cx),
        SystemTab::Power => render_power(app, cx),
        SystemTab::Storage => render_storage(app, cx),
        SystemTab::Extras => render_extras(app, cx),
        SystemTab::About => render_about(app, cx),
    };

    v_flex()
        .w_full()
        .child(page_header(
            "系统",
            "全原生控制分辨率/刷新率、夜间护眼、应用音量合成器与切设备、电源超时、存储与恢复",
            None,
            cx,
        ))
        .child(tabs)
        .child(body)
        .into_any_element()
}

fn render_display(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
    let mut displays_card = card(cx);
    let len = app.displays.len();
    for (i, d) in app.displays.iter().enumerate() {
        displays_card = displays_card.child(setting_row(
            format!(
                "{} {}",
                d.adapter_name,
                if d.is_primary { "（主显示器）" } else { "" }
            ),
            format!(
                "{} · {} × {} @ {} Hz",
                d.device_name, d.width, d.height, d.refresh_hz
            ),
            status_pill(format!("{} Hz", d.refresh_hz), d.is_primary, cx),
            i + 1 == len,
            cx,
        ));
    }
    if len == 0 {
        displays_card = displays_card.child(setting_row("正在读取显示器信息...", "", div(), true, cx));
    }

    let primary_dev = app
        .displays
        .first()
        .map(|d| d.device_name.clone())
        .unwrap_or_default();
    let cur_mode = app
        .displays
        .first()
        .map(|d| (d.width, d.height, d.refresh_hz));

    let mut modes_wrap = h_flex().gap_1p5().flex_wrap().p_4();
    for (idx, m) in app.display_modes.iter().take(12).enumerate() {
        let is_cur = cur_mode == Some((m.width, m.height, m.refresh_hz));
        let dev = primary_dev.clone();
        let w = m.width;
        let h = m.height;
        let hz = m.refresh_hz;
        let label = m.label();
        let b = Button::new(SharedString::from(format!("dmode-{}", idx)))
            .xsmall()
            .label(label.clone());
        let b = if is_cur { b.primary() } else { b.secondary() };
        modes_wrap = modes_wrap.child(b.on_click(cx.listener(move |this, _, _, cx| {
            let dev = dev.clone();
            let lbl = label.clone();
            cx.spawn(async move |this, cx| {
                let res = cx
                    .background_executor()
                    .spawn(async move { display_ext::apply_display_mode(&dev, w, h, hz) })
                    .await;
                let disps = system::query_displays();
                let _ = this.update(cx, |this, cx| {
                    this.displays = disps;
                    match res {
                        Ok(()) => this.toast_ok(format!("主显示器模式已切换为 {}", lbl), cx),
                        Err(e) => this.toast_err(format!("{}", e), cx),
                    }
                });
            })
            .detach();
        })));
    }

    v_flex()
        .w_full()
        .child(section_title("已连接的显示器", cx))
        .child(displays_card)
        .child(section_title("夜间护眼模式与亮度（原生硬件 Gamma 实时调节）", cx))
        .child(
            card(cx)
                .child(switch_row(
                    "sys-nl-sw",
                    "夜间模式（降低蓝光）",
                    "通过 GDI 硬件 Gamma Ramp 实时过渡暖色温，零延迟无闪烁",
                    app.night_light_on,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        this.toggle_night_light(*checked, cx);
                    }),
                ))
                .child(setting_row(
                    format!("暖色温滤蓝光强度：{}%", app.night_light_strength),
                    "拖动滑块实时调节暖黄护眼色温",
                    div().w(px(230.0)).child(Slider::new(&app.night_light_slider)),
                    false,
                    cx,
                ))
                .child(setting_row(
                    format!("笔记本内屏亮度：{}%", app.brightness_percent),
                    "通过 WMI 调节内置屏幕背光（松手生效）",
                    div().w(px(230.0)).child(Slider::new(&app.brightness_slider)),
                    true,
                    cx,
                )),
        )
        .child(section_title("分辨率与刷新率快捷切换 (ChangeDisplaySettingsExW)", cx))
        .child(card(cx).child(modes_wrap))
}

fn render_sound(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
    let mut outputs_card = card(cx);
    let olen = app.audio_outputs.len();
    for (i, ep) in app.audio_outputs.iter().enumerate() {
        let id = ep.id.clone();
        let name = ep.name.clone();
        outputs_card = outputs_card.child(setting_row(
            ep.name.clone(),
            if ep.is_default {
                "当前默认播放设备"
            } else {
                "可用音频输出端点"
            },
            if ep.is_default {
                status_pill("默认输出", true, cx).into_any_element()
            } else {
                Button::new(SharedString::from(format!("aud-out-{}", i)))
                    .secondary()
                    .xsmall()
                    .label("设为默认")
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let id = id.clone();
                        let nm = name.clone();
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move { audio_ext::set_default_audio_endpoint(&id) })
                                .await;
                            let _ = this.update(cx, |this, cx| match res {
                                Ok(()) => {
                                    this.refresh_audio_sessions(cx);
                                    this.toast_ok(format!("默认音频输出已切换至「{}」", nm), cx);
                                }
                                Err(e) => this.toast_err(format!("{}", e), cx),
                            });
                        })
                        .detach();
                    }))
                    .into_any_element()
            },
            i + 1 == olen,
            cx,
        ));
    }
    if olen == 0 {
        outputs_card = outputs_card.child(setting_row("未检测到音频输出设备", "", div(), true, cx));
    }

    let mut mixer_card = card(cx);
    let slen = app.audio_sessions.len();
    for (i, s) in app.audio_sessions.iter().enumerate() {
        let pid = s.pid;
        let cur_vol = s.volume_percent;
        let cur_mute = s.muted;
        let name = s.name.clone();
        mixer_card = mixer_card.child(setting_row(
            format!("{} (PID {})", s.name, s.pid),
            format!("当前应用音量：{}%{}", cur_vol, if cur_mute { " · 已静音" } else { "" }),
            h_flex()
                .gap_1()
                .child(
                    Button::new(SharedString::from(format!("mix-dn-{}", i)))
                        .secondary()
                        .xsmall()
                        .label("-10%")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let nv = cur_vol.saturating_sub(10);
                            cx.background_executor()
                                .spawn(async move {
                                    let _ = audio_ext::set_app_audio_session(pid, Some(nv), None);
                                })
                                .detach();
                            this.refresh_audio_sessions(cx);
                        })),
                )
                .child(
                    Button::new(SharedString::from(format!("mix-up-{}", i)))
                        .secondary()
                        .xsmall()
                        .label("+10%")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let nv = (cur_vol + 10).min(100);
                            cx.background_executor()
                                .spawn(async move {
                                    let _ = audio_ext::set_app_audio_session(pid, Some(nv), None);
                                })
                                .detach();
                            this.refresh_audio_sessions(cx);
                        })),
                )
                .child(
                    Button::new(SharedString::from(format!("mix-mt-{}", i)))
                        .ghost()
                        .xsmall()
                        .label(if cur_mute { "取消静音" } else { "静音" })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let nm = name.clone();
                            cx.background_executor()
                                .spawn(async move {
                                    let _ = audio_ext::set_app_audio_session(pid, None, Some(!cur_mute));
                                })
                                .detach();
                            this.refresh_audio_sessions(cx);
                            this.toast_ok(format!("已切换「{}」静音状态", nm), cx);
                        })),
                ),
            i + 1 == slen,
            cx,
        ));
    }
    if slen == 0 {
        mixer_card = mixer_card.child(setting_row(
            "当前没有正在发声的应用程序会话",
            "播放音乐或视频后点击右侧刷新即可单独调节每个应用音量",
            Button::new("mix-ref")
                .secondary()
                .xsmall()
                .label("刷新会话")
                .on_click(cx.listener(|this, _, _, cx| this.refresh_audio_sessions(cx))),
            true,
            cx,
        ));
    }

    v_flex()
        .w_full()
        .child(section_title("主音量控制（独立音频后台线程 · 拖动零卡顿）", cx))
        .child(
            card(cx)
                .child(setting_row(
                    format!("主音量：{}%", app.audio.volume_percent),
                    format!("共检测到 {} 个输出设备、{} 个麦克风输入设备", app.audio_outputs.len(), app.audio_inputs.len()),
                    div().w(px(260.0)).child(Slider::new(&app.volume_slider)),
                    false,
                    cx,
                ))
                .child(switch_row(
                    "sys-mute",
                    "全局静音",
                    "立即静音默认音频输出端点",
                    app.audio.muted,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.audio.muted = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = system::set_master_mute(v);
                            })
                            .detach();
                        this.toast_ok(if v { "已静音" } else { "已取消静音" }, cx);
                    }),
                )),
        )
        .child(section_title("音频输出设备一键切换 (Core Audio + IPolicyConfig)", cx))
        .child(outputs_card)
        .child(section_title("原生应用级音量合成器 (IAudioSessionManager2)", cx))
        .child(mixer_card)
}

fn render_power(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
    let mut power_card = card(cx);
    let len = app.power.plans.len();
    for (i, plan) in app.power.plans.iter().enumerate() {
        let guid = plan.guid;
        let name = plan.name.clone();
        power_card = power_card.child(setting_row(
            plan.name.clone(),
            plan.guid_str.clone(),
            if plan.active {
                status_pill("当前激活", true, cx).into_any_element()
            } else {
                Button::new(SharedString::from(format!("pwr-{}", plan.guid_str)))
                    .secondary()
                    .xsmall()
                    .label("立即切换")
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let nm = name.clone();
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move { system::set_active_power_plan(guid) })
                                .await;
                            let pwr = system::query_power_state();
                            let to = power_ext::query_power_timeouts();
                            let _ = this.update(cx, |this, cx| {
                                this.power = pwr;
                                this.power_timeouts = to;
                                match res {
                                    Ok(()) => this.toast_ok(format!("电源计划已切换为「{}」", nm), cx),
                                    Err(e) => this.toast_err(format!("{}", e), cx),
                                }
                            });
                        })
                        .detach();
                    }))
                    .into_any_element()
            },
            i + 1 == len,
            cx,
        ));
    }

    let disp_cur = match app.power_timeouts.ac_display_mins {
        0 => "0",
        5 => "5",
        10 => "10",
        15 => "15",
        30 => "30",
        _ => "15",
    };
    let slp_cur = match app.power_timeouts.ac_sleep_mins {
        0 => "0",
        15 => "15",
        30 => "30",
        60 => "60",
        _ => "30",
    };
    let ed = cx.entity().clone();
    let es = cx.entity().clone();

    v_flex()
        .w_full()
        .child(section_title(
            format!(
                "电源计划（{}）",
                if app.power.has_battery {
                    format!(
                        "{} · 剩余 {}%",
                        if app.power.on_ac_power { "接通交流电" } else { "电池供电" },
                        app.power.battery_percent.unwrap_or(0)
                    )
                } else {
                    "交流电源供电".into()
                }
            ),
            cx,
        ))
        .child(power_card)
        .child(section_title("屏幕关闭、睡眠超时与快速启动 (PowrProf 原生写入)", cx))
        .child(
            card(cx)
                .child(setting_row(
                    format!("关闭屏幕时间（当前：{} 分钟，0 表示永不）", app.power_timeouts.ac_display_mins),
                    "同步写入当前电源计划的 AC/DC 息屏策略",
                    segmented_options(
                        "pwr-disp",
                        &[("5", "5 分"), ("10", "10 分"), ("15", "15 分"), ("30", "30 分"), ("0", "从不")],
                        disp_cur,
                        cx,
                        move |val, _, app_cx| {
                            let mins: u32 = val.parse().unwrap_or(15);
                            ed.update(app_cx, |this, cx| {
                                this.power_timeouts.ac_display_mins = mins;
                                cx.background_executor()
                                    .spawn(async move {
                                        let _ = power_ext::set_display_timeout_mins(mins, mins);
                                    })
                                    .detach();
                                this.toast_ok(format!("息屏时间已设为 {} 分钟", mins), cx);
                            });
                        },
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    format!("自动睡眠时间（当前：{} 分钟，0 表示永不）", app.power_timeouts.ac_sleep_mins),
                    "控制无操作后进入低功耗睡眠的等待时长",
                    segmented_options(
                        "pwr-slp",
                        &[("15", "15 分"), ("30", "30 分"), ("60", "60 分"), ("0", "从不")],
                        slp_cur,
                        cx,
                        move |val, _, app_cx| {
                            let mins: u32 = val.parse().unwrap_or(30);
                            es.update(app_cx, |this, cx| {
                                this.power_timeouts.ac_sleep_mins = mins;
                                cx.background_executor()
                                    .spawn(async move {
                                        let _ = power_ext::set_sleep_timeout_mins(mins, mins);
                                    })
                                    .detach();
                                this.toast_ok(format!("睡眠时间已设为 {} 分钟", mins), cx);
                            });
                        },
                    ),
                    false,
                    cx,
                ))
                .child(switch_row(
                    "pwr-fastboot",
                    "快速启动 (HiberbootEnabled)",
                    "关机时保存内核会话以显著缩短冷开机时间",
                    app.power_timeouts.fast_startup,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.power_timeouts.fast_startup = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = power_ext::set_fast_startup(v);
                            })
                            .detach();
                        this.toast_ok("已更新快速启动设置", cx);
                    }),
                ))
                .child(switch_row(
                    "pwr-hiber",
                    "休眠功能 (powercfg /hibernate)",
                    "关闭休眠可立刻释放数 GB 的 C:\\hiberfil.sys 空间",
                    app.power_timeouts.hibernate_enabled,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.power_timeouts.hibernate_enabled = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = power_ext::set_hibernate_enabled(v);
                            })
                            .detach();
                        this.toast_ok(if v { "已开启休眠" } else { "已关闭休眠并释放空间" }, cx);
                    }),
                )),
        )
}

fn render_storage(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
    let (_, temp_bytes, temp_files) = &app.temp_stats;
    let temp_bytes = *temp_bytes;
    let temp_files = *temp_files;

    let mut drives_card = card(cx);
    let len = app.drives.len();
    for (i, d) in app.drives.iter().enumerate() {
        let row = v_flex()
            .w_full()
            .px_4()
            .py_3()
            .gap_2()
            .when(i + 1 < len, |el| el.border_b_1().border_color(cx.theme().border))
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(
                        h_flex()
                            .items_center()
                            .gap_2()
                            .child(Icon::new(IconName::HardDrive).small().text_color(cx.theme().primary))
                            .child(
                                div()
                                    .text_sm()
                                    .font_medium()
                                    .text_color(cx.theme().foreground)
                                    .child(format!("本地磁盘 ({})", d.letter)),
                            ),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(format!(
                                "可用 {:.1} GB / 总计 {:.1} GB ({:.0}%)",
                                d.free_gb, d.total_gb, d.used_percent
                            )),
                    ),
            )
            .child(progress_bar(d.used_percent, cx));
        drives_card = drives_card.child(row);
    }

    v_flex()
        .w_full()
        .child(section_title("磁盘空间分布", cx))
        .child(drives_card)
        .child(section_title("清理与存储感知", cx))
        .child(
            card(cx)
                .child(switch_row(
                    "sys-storage-sense",
                    "存储感知（自动释放临时缓存）",
                    "磁盘空间不足时由系统自动清理过期临时文件",
                    app.system_extras.storage_sense_enabled,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.system_extras.storage_sense_enabled = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = accessibility::set_storage_sense(v);
                            })
                            .detach();
                        this.toast_ok("已更新存储感知", cx);
                    }),
                ))
                .child(setting_row(
                    "用户临时文件 (%TEMP%)",
                    format!("当前 {} 个文件，占用 {}", temp_files, format_bytes(temp_bytes)),
                    Button::new("sys-clean-temp")
                        .secondary()
                        .small()
                        .icon(IconName::Trash)
                        .label("清理临时文件")
                        .on_click(cx.listener(|this, _, _, cx| {
                            cx.spawn(async move |this, cx| {
                                let ((removed, freed), stats, drvs) = cx
                                    .background_executor()
                                    .spawn(async {
                                        let r = system::clean_user_temp();
                                        (r, system::temp_folder_stats(), system::query_drives())
                                    })
                                    .await;
                                let _ = this.update(cx, |this, cx| {
                                    this.temp_stats = stats;
                                    this.drives = drvs;
                                    this.toast_ok(
                                        format!("已清理 {} 项，释放 {}", removed, format_bytes(freed)),
                                        cx,
                                    );
                                });
                            })
                            .detach();
                        })),
                    false,
                    cx,
                ))
                .child(setting_row(
                    "系统回收站",
                    "一键静默清空所有驱动器的回收站",
                    Button::new("sys-empty-bin")
                        .danger()
                        .small()
                        .icon(IconName::Trash)
                        .label("清空回收站")
                        .on_click(cx.listener(|this, _, _, cx| {
                            cx.spawn(async move |this, cx| {
                                let res = cx
                                    .background_executor()
                                    .spawn(async { accessibility::empty_recycle_bin() })
                                    .await;
                                let drvs = system::query_drives();
                                let _ = this.update(cx, |this, cx| {
                                    this.drives = drvs;
                                    match res {
                                        Ok(()) => this.toast_ok("已清空系统回收站", cx),
                                        Err(e) => this.toast_err(format!("{}", e), cx),
                                    }
                                });
                            })
                            .detach();
                        })),
                    true,
                    cx,
                )),
        )
}

fn render_extras(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
    let ex = &app.system_extras;
    v_flex()
        .w_full()
        .child(section_title("通知、多任务、剪贴板与远程桌面", cx))
        .child(
            card(cx)
                .child(switch_row(
                    "sys-notif",
                    "系统与应用通知横幅 (ToastEnabled)",
                    "关闭后彻底静默右下角通知弹窗",
                    ex.notifications_enabled,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.system_extras.notifications_enabled = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = accessibility::set_notifications_enabled(v);
                            })
                            .detach();
                        this.toast_ok("已更新通知总开关", cx);
                    }),
                ))
                .child(switch_row(
                    "sys-snap",
                    "多任务：贴靠窗口 (Snap Windows)",
                    "拖动窗口至边缘或悬停最大化按钮时自动分屏",
                    ex.snap_windows_enabled,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.system_extras.snap_windows_enabled = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = accessibility::set_snap_windows(v);
                            })
                            .detach();
                        this.toast_ok("已更新贴靠窗口", cx);
                    }),
                ))
                .child(switch_row(
                    "sys-clip-hist",
                    "剪贴板历史记录 (Win + V)",
                    "保存多条复制的文本与截图历史",
                    app.advanced.clipboard_history,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.advanced.clipboard_history = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = advanced::set_clipboard_history(v);
                            })
                            .detach();
                        this.toast_ok("已更新剪贴板历史", cx);
                    }),
                ))
                .child(setting_row(
                    "清空系统剪贴板",
                    "立刻清除当前剪贴板中的文本与图片",
                    Button::new("sys-clear-clip")
                        .secondary()
                        .small()
                        .label("立即清空")
                        .on_click(cx.listener(|this, _, _, cx| {
                            match accessibility::empty_system_clipboard() {
                                Ok(()) => this.toast_ok("系统剪贴板已清空", cx),
                                Err(e) => this.toast_err(format!("{}", e), cx),
                            }
                        })),
                    false,
                    cx,
                ))
                .child(switch_row(
                    "sys-rdp",
                    "远程桌面 (RDP)",
                    "允许远程桌面客户端连接本机",
                    ex.remote_desktop_enabled,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.system_extras.remote_desktop_enabled = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = accessibility::set_remote_desktop(v);
                            })
                            .detach();
                        this.toast_ok("已更新远程桌面开关", cx);
                    }),
                )),
        )
}

fn render_about(app: &SettingsApp, cx: &mut Context<SettingsApp>) -> Div {
    let sys = &app.sys_info;
    let act = &app.activation;
    v_flex()
        .w_full()
        .child(section_title("设备规格、激活状态与高级恢复", cx))
        .child(
            card(cx)
                .child(setting_row(
                    "设备名称",
                    &sys.computer_name,
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(format!("登录用户：{}", sys.user_name)),
                    false,
                    cx,
                ))
                .child(setting_row("处理器", &sys.cpu_name, div(), false, cx))
                .child(setting_row(
                    "机带 RAM",
                    format!("{:.1} GB（当前已用 {:.1} GB · {}%）", sys.total_ram_gb, sys.used_ram_gb, sys.ram_load_percent),
                    div(),
                    false,
                    cx,
                ))
                .child(setting_row(
                    "Windows 版本与激活状态",
                    format!("{} · {} · {}", sys.os_name, sys.os_build, act.channel),
                    status_pill(act.edition.clone(), true, cx),
                    false,
                    cx,
                ))
                .child(setting_row(
                    "系统高级启动恢复 (WinRE / UEFI)",
                    "5 秒后重启进入 Windows 恢复环境以进行安全模式或固件设置",
                    Button::new("sys-reboot-rec")
                        .danger()
                        .small()
                        .label("重启进入高级恢复")
                        .on_click(cx.listener(|this, _, _, cx| {
                            match power_ext::reboot_to_advanced_recovery() {
                                Ok(()) => this.toast_ok("系统将在 5 秒后重启进入高级启动恢复模式", cx),
                                Err(e) => this.toast_err(format!("{}", e), cx),
                            }
                        })),
                    true,
                    cx,
                )),
        )
}
