use crate::app::SettingsApp;
use crate::ui::{
    SLIDER_W, card, danger_action_button, loading_box, page_header, primary_action_button,
    progress_banner, section_title, segmented_options, setting_row, status_pill, switch_row,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::slider::Slider;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::{NavPage, tr, tr_owned};
use rws_win_api::{devices, devices_ext, net_dev_full};

pub fn render(
    app: &mut SettingsApp,
    window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let lang = app.lang();
    let bt_len = app.bt_devices.len();
    let bt_section = if !app.devices_loaded {
        loading_box(
            tr(
                lang,
                "正在加载蓝牙与外设列表",
                "正在載入藍牙與周邊裝置清單",
                "Loading Bluetooth & Devices",
            ),
            tr(
                lang,
                "读取已配对设备与打印机信息...",
                "正在讀取已配對裝置與印表機資訊...",
                "Reading paired devices and printers...",
            ),
            cx,
        )
        .into_any_element()
    } else {
        let mut bt_conn_card = card(cx);
        let mut bt_other_card = card(cx);
        let mut conn_cnt = 0usize;
        for (i, d) in app.bt_devices.iter().enumerate() {
            let raw_addr = d.raw_address;
            let name = d.name.clone();
            let name_pair = d.name.clone();
            let is_remembered = d.remembered;
            let battery = d.battery_percent;
            let connected = d.connected;
            let row = setting_row(
                d.name.clone(),
                tr_owned(
                    lang,
                    format!("设备地址：{}", d.address),
                    format!("裝置位址：{}", d.address),
                    format!("Device address: {}", d.address),
                ),
                h_flex()
                    .gap_2()
                    .child(status_pill(
                        if d.connected {
                            tr(lang, "已连接", "已連線", "Connected")
                        } else if d.remembered {
                            tr(lang, "已配对", "已配對", "Paired")
                        } else {
                            tr(lang, "附近设备", "附近裝置", "Nearby")
                        },
                        d.connected,
                        cx,
                    ))
                    .when(d.connected, |el| {
                        // Battery pill only when the device actually reports a
                        // level; never display a misleading 0%.
                        match battery {
                            Some(p) => el.child(status_pill(
                                SharedString::from(format!("{}%", p)),
                                false,
                                cx,
                            )),
                            None => el,
                        }
                    })
                    .when(!is_remembered, |el| {
                        el.child(primary_action_button(
                            SharedString::from(format!("bt-pair-{}", i)),
                            tr(lang, "配对", "配對", "Pair"),
                            None,
                            cx,
                            cx.listener(move |_this, _, _, cx| {
                                let nm = name_pair.clone();
                                cx.spawn(async move |this, cx| {
                                    let (res, list) = cx
                                        .background_executor()
                                        .spawn(async move {
                                            let r = net_dev_full::pair_bluetooth_device(raw_addr);
                                            (r, devices_ext::scan_bluetooth_devices(false))
                                        })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        let l = this.lang();
                                        this.bt_devices = list;
                                        match res {
                                            Ok(()) => this.toast_ok(
                                                tr_owned(
                                                    l,
                                                    format!("已发起蓝牙设备「{}」配对", nm),
                                                    format!("已發起藍牙裝置「{}」配對", nm),
                                                    format!("Initiated pairing with \"{}\"", nm),
                                                ),
                                                cx,
                                            ),
                                            Err(e) => this.toast_err(format!("{}", e), cx),
                                        }
                                    });
                                })
                                .detach();
                            }),
                        ))
                    })
                    .child(danger_action_button(
                        SharedString::from(format!("bt-rm-{}", i)),
                        tr(lang, "移除", "移除", "Remove"),
                        None,
                        cx,
                        cx.listener(move |_this, _, _, cx| {
                            let nm = name.clone();
                            cx.spawn(async move |this, cx| {
                                let (res, list) = cx
                                    .background_executor()
                                    .spawn(async move {
                                        let r = devices_ext::remove_bluetooth_device(raw_addr);
                                        (r, devices_ext::scan_bluetooth_devices(false))
                                    })
                                    .await;
                                let _ = this.update(cx, |this, cx| {
                                    let l = this.lang();
                                    this.bt_devices = list;
                                    match res {
                                        Ok(()) => this.toast_ok(
                                            tr_owned(
                                                l,
                                                format!("已移除蓝牙设备「{}」", nm),
                                                format!("已移除藍牙裝置「{}」", nm),
                                                format!("Removed Bluetooth device \"{}\"", nm),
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
                i + 1 == bt_len,
                cx,
            );
            if connected {
                conn_cnt += 1;
                bt_conn_card = bt_conn_card.child(row);
            } else {
                bt_other_card = bt_other_card.child(row);
            }
        }
        if conn_cnt == 0 {
            bt_conn_card = bt_conn_card.child(setting_row(
                tr(
                    lang,
                    "当前没有已连接的蓝牙设备",
                    "目前沒有已連線的藍牙裝置",
                    "No Bluetooth devices currently connected",
                ),
                tr(
                    lang,
                    "已配对但未连接的设备不会出现在此处",
                    "已配對但未連線的裝置不會出現在此處",
                    "Paired but disconnected devices are not listed here",
                ),
                div(),
                true,
                cx,
            ));
        }
        let other_cnt = bt_len - conn_cnt;
        if bt_len == 0 {
            bt_other_card = bt_other_card.child(setting_row(
                tr(
                    lang,
                    "未检测到蓝牙设备",
                    "未偵測到藍牙裝置",
                    "No Bluetooth devices found",
                ),
                tr(
                    lang,
                    "点击右上角「扫描蓝牙设备」可主动搜索附近可用设备",
                    "點擊右上角「掃描藍牙裝置」可主動搜尋附近可用裝置",
                    "Click \"Scan Bluetooth\" in the top right to discover nearby devices",
                ),
                div(),
                true,
                cx,
            ));
        }
        let mut bt_section = v_flex()
            .child(section_title(
                tr_owned(
                    lang,
                    format!("已连接设备（{}）", conn_cnt),
                    format!("已連線裝置（{}）", conn_cnt),
                    format!("Connected Devices ({})", conn_cnt),
                ),
                cx,
            ))
            .child(bt_conn_card);
        if other_cnt > 0 {
            bt_section = bt_section
                .child(section_title(
                    tr_owned(
                        lang,
                        format!("已配对与附近设备（{}）", other_cnt),
                        format!("已配對與附近裝置（{}）", other_cnt),
                        format!("Paired & Nearby Devices ({})", other_cnt),
                    ),
                    cx,
                ))
                .child(bt_other_card);
        }
        bt_section.into_any_element()
    };

    let mut prn_card = card(cx);
    let prn_len = app.devices.printers.len();
    for (i, p) in app.devices.printers.iter().enumerate() {
        prn_card = prn_card.child(setting_row(
            p.clone(),
            tr(
                lang,
                "已安装的本地或虚拟打印机",
                "已安裝的本機或虛擬印表機",
                "Installed local or virtual printer",
            ),
            div(),
            i + 1 == prn_len,
            cx,
        ));
    }
    if prn_len == 0 {
        prn_card = prn_card.child(setting_row(
            tr(
                lang,
                "未发现已安装的打印机",
                "找不到已安裝的印表機",
                "No installed printers found",
            ),
            "",
            div(),
            true,
            cx,
        ));
    }

    let wheel_cur = match app.devices.mouse.wheel_lines {
        1 => "1",
        3 => "3",
        5 => "5",
        8 => "8",
        _ => "3",
    };
    let entity_w = cx.entity().clone();
    let tp = &app.touchpad;

    let tp_switch = |id: &'static str,
                     key: &'static str,
                     title: &'static str,
                     desc: &'static str,
                     val: bool,
                     last: bool,
                     cx: &mut Context<SettingsApp>| {
        switch_row(
            id,
            title,
            desc,
            val,
            last,
            cx,
            cx.listener(move |this, checked: &bool, _, cx| {
                let b = *checked;
                match key {
                    "TapsEnabled" => this.touchpad.tap_to_click = b,
                    "TwoFingerTapEnabled" => this.touchpad.two_finger_right_click = b,
                    "ZoomEnabled" => this.touchpad.pinch_zoom = b,
                    "LeaveOnWithMouse" => this.touchpad.leave_on_with_mouse = b,
                    _ => {}
                }
                cx.background_executor()
                    .spawn(async move {
                        let _ = devices_ext::set_touchpad_bool(key, b);
                    })
                    .detach();
                let l = this.lang();
                this.toast_ok(
                    tr_owned(
                        l,
                        format!("已更新触控板设置「{}」", title),
                        format!("已更新觸控板設定「{}」", title),
                        format!("Touchpad setting \"{}\" updated", title),
                    ),
                    cx,
                );
            }),
        )
    };

    v_flex()
        .w_full()
        .child(page_header(
            NavPage::BluetoothAndDevices.title_loc(lang),
            NavPage::BluetoothAndDevices.subtitle_loc(lang),
            Some(
                primary_action_button(
                    "dev-scan-bt",
                    if app.bt_scanning {
                        tr(lang, "扫描中...", "掃描中...", "Scanning...")
                    } else {
                        tr(lang, "扫描蓝牙设备", "掃描藍牙裝置", "Scan Bluetooth")
                    },
                    Some(IconName::Bluetooth),
                    cx,
                    cx.listener(|this, _, _, cx| {
                        this.bt_scanning = true;
                        cx.notify();
                        cx.spawn(async move |this, cx| {
                            let list = cx
                                .background_executor()
                                .spawn(async { devices_ext::scan_bluetooth_devices(true) })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                this.bt_scanning = false;
                                let cnt = list.len();
                                this.bt_devices = list;
                                this.toast_ok(
                                    tr_owned(
                                        l,
                                        format!("蓝牙扫描完成，共发现 {} 台设备", cnt),
                                        format!("藍牙掃描完成，共發現 {} 部裝置", cnt),
                                        format!("Bluetooth scan finished: {} device(s) found", cnt),
                                    ),
                                    cx,
                                );
                            });
                        })
                        .detach();
                    }),
                )
                .into_any_element(),
            ),
            cx,
        ))
        .when(app.bt_scanning, |el| {
            el.child(progress_banner(
                tr(lang, "正在扫描附近蓝牙设备", "正在掃描附近藍牙裝置", "Scanning for Bluetooth Devices"),
                tr(
                    lang,
                    "请确保目标蓝牙设备已处于可发现或配对模式...",
                    "請確保目標藍牙裝置已處於可探索或配對模式...",
                    "Make sure your Bluetooth device is discoverable or in pairing mode...",
                ),
                58.0,
                cx,
            ))
        })
        .child(section_title(tr(lang, "鼠标", "滑鼠", "Mouse"), cx))
        .child(
            card(cx)
                .child(setting_row(
                    tr_owned(
                        lang,
                        format!("指针速度（{} / 20）", app.devices.mouse.speed),
                        format!("指標速度（{} / 20）", app.devices.mouse.speed),
                        format!("Pointer speed ({} / 20)", app.devices.mouse.speed),
                    ),
                    tr(
                        lang,
                        "拖动滑块调节鼠标指针移动灵敏度（默认为 10）",
                        "拖曳滑桿調整滑鼠指標移動靈敏度（預設為 10）",
                        "Drag to adjust mouse pointer sensitivity (default: 10)",
                    ),
                    div().w(px(SLIDER_W)).child(Slider::new(&app.mouse_speed_slider)),
                    false,
                    cx,
                ))
                .child(setting_row(
                    tr_owned(
                        lang,
                        format!("滚轮滚动行数（{} 行）", app.devices.mouse.wheel_lines),
                        format!("滾輪捲動行數（{} 行）", app.devices.mouse.wheel_lines),
                        format!("Lines to scroll per notch ({})", app.devices.mouse.wheel_lines),
                    ),
                    tr(lang, "设置鼠标滚轮每次滚动的行数", "設定滑鼠滾輪每次捲動的行數", "Choose how many lines to scroll each time"),
                    segmented_options(
                        "dev-wheel",
                        &[
                            ("1", tr(lang, "1 行", "1 行", "1")),
                            ("3", tr(lang, "3 行", "3 行", "3")),
                            ("5", tr(lang, "5 行", "5 行", "5")),
                            ("8", tr(lang, "8 行", "8 行", "8")),
                        ],
                        wheel_cur,
                        window,
                        cx,
                        move |val, _, app_cx| {
                            let n: u32 = val.parse().unwrap_or(3);
                            entity_w.update(app_cx, |this, cx| {
                                this.devices.mouse.wheel_lines = n;
                                cx.background_executor()
                                    .spawn(async move {
                                        let _ = devices::set_wheel_scroll_lines(n);
                                    })
                                    .detach();
                                let l = this.lang();
                                this.toast_ok(
                                    tr_owned(
                                        l,
                                        format!("滚轮滚动行数已设为 {}", n),
                                        format!("滾輪捲動行數已設為 {}", n),
                                        format!("Wheel scroll lines set to {}", n),
                                    ),
                                    cx,
                                );
                            });
                        },
                    ),
                    false,
                    cx,
                ))
                .child(switch_row(
                    "dev-swap-btn",
                    tr(lang, "切换鼠标主按键", "切換滑鼠主按鍵", "Swap primary mouse button"),
                    tr(lang, "将右键设为主要点击按钮，适合左手使用习惯", "將右鍵設為主要點擊按鈕，適合左手使用習慣", "Use the right button as primary (ideal for left-handed users)"),
                    app.devices.mouse.swap_buttons,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.devices.mouse.swap_buttons = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = devices::set_swap_mouse_buttons(v);
                            })
                            .detach();
                        let l = this.lang();
                        this.toast_ok(tr(l, "已切换鼠标主按键", "已切換滑鼠主按鍵", "Primary mouse button swapped"), cx);
                    }),
                )),
        )
        .child(section_title(tr(lang, "触控板", "觸控板", "Touchpad"), cx))
        .child(
            card(cx)
                .child(tp_switch(
                    "tp-tap",
                    "TapsEnabled",
                    tr(lang, "单指点击", "單指輕觸", "Tap with a single finger"),
                    tr(lang, "单指轻触触控板触发左键点击", "單指輕觸觸控板觸發左鍵點擊", "Single-tap touchpad to left-click"),
                    tp.tap_to_click,
                    false,
                    cx,
                ))
                .child(tp_switch(
                    "tp-2tap",
                    "TwoFingerTapEnabled",
                    tr(lang, "双指右键", "雙指右鍵", "Tap with two fingers to right-click"),
                    tr(lang, "双指轻触触控板打开右键菜单", "雙指輕觸觸控板開啟右鍵選單", "Two-finger tap to open context menu"),
                    tp.two_finger_right_click,
                    false,
                    cx,
                ))
                .child(switch_row(
                    "tp-nat",
                    tr(lang, "自然滚动方向", "自然捲動方向", "Natural scroll direction"),
                    tr(lang, "向下滑动手指时向上滚动内容", "向下滑動手指時向上捲動內容", "Down motion scrolls up"),
                    tp.natural_scroll,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.touchpad.natural_scroll = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = devices_ext::set_touchpad_scroll_direction(v);
                            })
                            .detach();
                        let l = this.lang();
                        this.toast_ok(
                            tr(l, "已更新触控板滚动方向", "已更新觸控板捲動方向", "Touchpad scroll direction updated"),
                            cx,
                        );
                    }),
                ))
                .child(tp_switch(
                    "tp-zoom",
                    "ZoomEnabled",
                    tr(lang, "双指捏合缩放", "雙指捏合縮放", "Pinch to zoom"),
                    tr(lang, "通过双指张合手势缩放文档与图片", "透過雙指張合手勢縮放文件與圖片", "Pinch two fingers together or apart to zoom"),
                    tp.pinch_zoom,
                    false,
                    cx,
                ))
                .child(tp_switch(
                    "tp-mouse",
                    "LeaveOnWithMouse",
                    tr(lang, "连接鼠标时保持触控板开启", "連線滑鼠時保持觸控板開啟", "Leave touchpad on when a mouse is connected"),
                    tr(lang, "关闭后插入外接鼠标时将自动禁用触控板", "關閉後插入外接滑鼠時將自動停用觸控板", "Turn off to auto-disable touchpad when an external mouse is plugged in"),
                    tp.leave_on_with_mouse,
                    true,
                    cx,
                )),
        )
        .child(section_title(
            tr_owned(
                lang,
                format!("蓝牙设备（{}）", bt_len),
                format!("藍牙裝置（{}）", bt_len),
                format!("Bluetooth Devices ({})", bt_len),
            ),
            cx,
        ))
        .child(
            card(cx).child(switch_row(
                "dev-bt-radio",
                tr(lang, "蓝牙无线电总开关", "藍牙無線電總開關", "Bluetooth radio"),
                if app.devices_extras.bluetooth_radio_available {
                    tr(
                        lang,
                        "开启或关闭本机蓝牙适配器，关闭后将断开所有蓝牙外设",
                        "開啟或關閉本機藍牙介面卡，關閉後將中斷所有藍牙周邊裝置",
                        "Turn the Bluetooth adapter on or off for this PC",
                    )
                } else {
                    tr(
                        lang,
                        "当前未检测到可用蓝牙无线电硬件（仍可尝试切换或刷新）",
                        "目前未偵測到可用藍牙無線電硬體（仍可嘗試切換或重新整理）",
                        "No Bluetooth radio hardware detected on this PC",
                    )
                },
                app.devices_extras.bluetooth_radio_on,
                true,
                cx,
                cx.listener(|this, checked: &bool, _, cx| {
                    let en = *checked;
                    this.devices_extras.bluetooth_radio_on = en;
                    cx.spawn(async move |this, cx| {
                        let res = cx
                            .background_executor()
                            .spawn(async move { net_dev_full::set_bluetooth_radio_enabled(en) })
                            .await;
                        let _ = this.update(cx, |this, cx| {
                            let l = this.lang();
                            match res {
                                Ok(()) => {
                                    this.devices_extras.bluetooth_radio_available = true;
                                    this.toast_ok(
                                        if en {
                                            tr(l, "已开启蓝牙", "已開啟藍牙", "Bluetooth turned on")
                                        } else {
                                            tr(l, "已关闭蓝牙", "已關閉藍牙", "Bluetooth turned off")
                                        },
                                        cx,
                                    );
                                }
                                Err(e) => {
                                    this.devices_extras.bluetooth_radio_on = !en;
                                    this.toast_err(format!("{}", e), cx);
                                }
                            }
                        });
                    })
                    .detach();
                }),
            )),
        )
        .child(div().mt_2().child(bt_section))
        .child(section_title(
            tr(lang, "笔和 Windows Ink", "畫筆與 Windows Ink", "Pen & Windows Ink"),
            cx,
        ))
        .child(
            card(cx)
                .child(switch_row(
                    "dev-pen-hand",
                    tr(lang, "右手书写模式", "右手書寫模式", "Right-handed writing"),
                    tr(
                        lang,
                        "开启时菜单向左侧展开，避免遮挡右手执笔区域；关闭则切换为左手模式",
                        "開啟時選單向左側展開，避免遮擋右手執筆區域；關閉則切換為左手模式",
                        "Open menus to the left for right-handed pen use (turn off for left-handed)",
                    ),
                    app.devices_extras.pen_right_handed,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.devices_extras.pen_right_handed = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = net_dev_full::set_pen_ink_setting("right_handed", v);
                            })
                            .detach();
                        let l = this.lang();
                        this.toast_ok(
                            tr(l, "已更新手写习惯设置", "已更新手寫習慣設定", "Handedness setting updated"),
                            cx,
                        );
                    }),
                ))
                .child(switch_row(
                    "dev-pen-fx",
                    tr(lang, "显示触控与笔迹视觉效果", "顯示觸控與筆跡視覺效果", "Show visual effects"),
                    tr(
                        lang,
                        "触控或使用手写笔点击屏幕时显示接触反馈光圈",
                        "觸控或使用手寫筆點擊螢幕時顯示接觸回饋光圈",
                        "Show contact feedback ripples when touching or using a pen",
                    ),
                    app.devices_extras.pen_show_visual_effects,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.devices_extras.pen_show_visual_effects = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = net_dev_full::set_pen_ink_setting("visual_effects", v);
                            })
                            .detach();
                        let l = this.lang();
                        this.toast_ok(
                            tr(l, "已更新视觉反馈设置", "已更新視覺回饋設定", "Pen visual effects updated"),
                            cx,
                        );
                    }),
                ))
                .child(switch_row(
                    "dev-pen-cur",
                    tr(lang, "悬停时显示笔光标", "懸停時顯示筆游標", "Show pen cursor"),
                    tr(
                        lang,
                        "手写笔悬停在屏幕上方时显示定位光标",
                        "手寫筆懸停在螢幕上方時顯示定位游標",
                        "Show the pointer cursor when hovering a pen above the screen",
                    ),
                    app.devices_extras.pen_show_cursor,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.devices_extras.pen_show_cursor = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = net_dev_full::set_pen_ink_setting("cursor", v);
                            })
                            .detach();
                        let l = this.lang();
                        this.toast_ok(
                            tr(l, "已更新笔光标设置", "已更新筆游標設定", "Pen cursor setting updated"),
                            cx,
                        );
                    }),
                )),
        )
        .child(section_title(
            tr(lang, "摄像头与扫描仪", "攝影機與掃描器", "Cameras & Scanners"),
            cx,
        ))
        .child({
            let mut cam_card = card(cx);
            let clen = app.devices_extras.cameras_scanners.len();
            for (i, c) in app.devices_extras.cameras_scanners.iter().enumerate() {
                let ok_status = c.status.eq_ignore_ascii_case("OK");
                cam_card = cam_card.child(setting_row(
                    c.name.clone(),
                    tr_owned(
                        lang,
                        format!("设备类型：{}", c.class_name),
                        format!("裝置類型：{}", c.class_name),
                        format!("Device class: {}", c.class_name),
                    ),
                    status_pill(
                        if ok_status {
                            tr(lang, "就绪", "就緒", "Ready").to_string()
                        } else {
                            c.status.clone()
                        },
                        ok_status,
                        cx,
                    ),
                    i + 1 == clen,
                    cx,
                ));
            }
            if clen == 0 {
                cam_card = cam_card.child(setting_row(
                    tr(lang, "未检测到已连接的摄像头或扫描仪", "未偵測到已連線的攝影機或掃描器", "No cameras or scanners detected"),
                    tr(
                        lang,
                        "接入 USB 摄像头或影像扫描设备后可在此查看其状态",
                        "接入 USB 攝影機或影像掃描裝置後可在此檢視狀態",
                        "Connected USB cameras and imaging scanners will appear here",
                    ),
                    div(),
                    true,
                    cx,
                ));
            }
            cam_card
        })
        .child(section_title(tr(lang, "USB、自动播放与打印机", "USB、自動播放與印表機", "USB, AutoPlay & Printers"), cx))
        .child(
            card(cx)
                .child(switch_row(
                    "dev-usb-err",
                    tr(lang, "USB 连接异常通知", "USB 連線異常通知", "USB connection error notifications"),
                    tr(
                        lang,
                        "当 USB 设备连接或供电出现问题时在通知中心提醒我",
                        "當 USB 裝置連線或供電發生問題時於通知中心提醒我",
                        "Notify me if there are issues connecting to USB devices",
                    ),
                    app.devices_extras.usb_notify_errors,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.devices_extras.usb_notify_errors = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = net_dev_full::set_usb_notifications(v);
                            })
                            .detach();
                        let l = this.lang();
                        this.toast_ok(
                            tr(l, "已更新 USB 连接通知设置", "已更新 USB 連線通知設定", "USB notification setting updated"),
                            cx,
                        );
                    }),
                ))
                .child(switch_row(
                    "dev-autoplay",
                    tr(lang, "为所有媒体和设备启用自动播放", "為所有媒體與裝置啟用自動播放", "Use AutoPlay for all media and devices"),
                    tr(lang, "插入移动存储或媒体设备时自动触发默认操作", "插入卸除式儲存裝置或媒體時自動觸發預設動作", "Automatically run default actions when removable media is connected"),
                    app.devices.autoplay_enabled,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.devices.autoplay_enabled = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = devices::set_autoplay_enabled(v);
                            })
                            .detach();
                        let l = this.lang();
                        this.toast_ok(tr(l, "已更新自动播放设置", "已更新自動播放設定", "AutoPlay setting updated"), cx);
                    }),
                )),
        )
        .child(div().mt_3().child(prn_card))
        .into_any_element()
}
