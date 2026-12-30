use crate::app::SettingsApp;
use crate::ui::{
    card, page_header, section_title, segmented_options, setting_row, status_pill, switch_row,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::slider::Slider;
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::*;
use rws_win_api::{devices, devices_ext};

pub fn render(
    app: &mut SettingsApp,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let mut bt_card = card(cx);
    let bt_len = app.bt_devices.len();
    for (i, d) in app.bt_devices.iter().enumerate() {
        let raw_addr = d.raw_address;
        let name = d.name.clone();
        bt_card = bt_card.child(setting_row(
            d.name.clone(),
            format!("蓝牙地址：{}", d.address),
            h_flex()
                .gap_2()
                .child(status_pill(
                    if d.connected {
                        "已连接"
                    } else if d.remembered {
                        "已配对"
                    } else {
                        "附近发现"
                    },
                    d.connected,
                    cx,
                ))
                .child(
                    Button::new(SharedString::from(format!("bt-rm-{}", i)))
                        .ghost()
                        .xsmall()
                        .label("移除")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let nm = name.clone();
                            cx.spawn(async move |this, cx| {
                                let res = cx
                                    .background_executor()
                                    .spawn(async move {
                                        devices_ext::remove_bluetooth_device(raw_addr)
                                    })
                                    .await;
                                let list = devices_ext::scan_bluetooth_devices(false);
                                let _ = this.update(cx, |this, cx| {
                                    this.bt_devices = list;
                                    match res {
                                        Ok(()) => this.toast_ok(format!("已移除蓝牙设备「{}」", nm), cx),
                                        Err(e) => this.toast_err(format!("{}", e), cx),
                                    }
                                });
                            })
                            .detach();
                        })),
                ),
            i + 1 == bt_len,
            cx,
        ));
    }
    if bt_len == 0 {
        bt_card = bt_card.child(setting_row(
            if app.bt_scanning {
                "正在主动扫描附近蓝牙设备..."
            } else {
                "未检测到已配对或附近蓝牙设备"
            },
            "点击右上角「扫描附近蓝牙」可主动发起蓝牙搜寻",
            div(),
            true,
            cx,
        ));
    }

    let mut prn_card = card(cx);
    let prn_len = app.devices.printers.len();
    for (i, p) in app.devices.printers.iter().enumerate() {
        prn_card = prn_card.child(setting_row(
            p.clone(),
            "已安装的本地 / 虚拟打印机",
            div(),
            i + 1 == prn_len,
            cx,
        ));
    }
    if prn_len == 0 {
        prn_card = prn_card.child(setting_row("未发现已安装打印机", "", div(), true, cx));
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

    let tp_switch = |id: &'static str, key: &'static str, title: &'static str, desc: &'static str, val: bool, last: bool, cx: &mut Context<SettingsApp>| {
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
                this.toast_ok(format!("已更新精确触控板「{}」", title), cx);
            }),
        )
    };

    v_flex()
        .w_full()
        .child(page_header(
            "蓝牙和其他设备",
            "原生蓝牙扫描与移除、实时鼠标调节、精确式触控板手势、打印机与自动播放",
            Some(
                Button::new("dev-scan-bt")
                    .primary()
                    .small()
                    .icon(IconName::Bluetooth)
                    .label(if app.bt_scanning { "扫描中..." } else { "扫描附近蓝牙" })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.bt_scanning = true;
                        cx.notify();
                        cx.spawn(async move |this, cx| {
                            let list = cx
                                .background_executor()
                                .spawn(async { devices_ext::scan_bluetooth_devices(true) })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                this.bt_scanning = false;
                                let cnt = list.len();
                                this.bt_devices = list;
                                this.toast_ok(format!("蓝牙扫描完成，共发现 {} 台设备", cnt), cx);
                            });
                        })
                        .detach();
                    }))
                    .into_any_element(),
            ),
            cx,
        ))
        .child(section_title("鼠标（独立后台线程实时生效）", cx))
        .child(
            card(cx)
                .child(setting_row(
                    format!("鼠标指针速度：{} / 20", app.devices.mouse.speed),
                    "拖动滑块平滑调整指针灵敏度（默认 10）",
                    div().w(px(240.0)).child(Slider::new(&app.mouse_speed_slider)),
                    false,
                    cx,
                ))
                .child(setting_row(
                    format!("滚轮每次滚动行数：{} 行", app.devices.mouse.wheel_lines),
                    "调整鼠标滚轮垂直滚动步长",
                    segmented_options(
                        "dev-wheel",
                        &[("1", "1 行"), ("3", "3 行"), ("5", "5 行"), ("8", "8 行")],
                        wheel_cur,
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
                                this.toast_ok(format!("滚轮行数已设为 {}", n), cx);
                            });
                        },
                    ),
                    false,
                    cx,
                ))
                .child(switch_row(
                    "dev-swap-btn",
                    "切换左右手鼠标主按键",
                    "将右键设为主点击键",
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
                        this.toast_ok("已切换鼠标主按键", cx);
                    }),
                )),
        )
        .child(section_title("精确式触控板（原生 PrecisionTouchPad 配置）", cx))
        .child(
            card(cx)
                .child(tp_switch("tp-tap", "TapsEnabled", "单指轻击进行点击", "轻触触控板触发鼠标左键", tp.tap_to_click, false, cx))
                .child(tp_switch("tp-2tap", "TwoFingerTapEnabled", "双指轻击触发右键", "两根手指轻点打开右键菜单", tp.two_finger_right_click, false, cx))
                .child(switch_row(
                    "tp-nat",
                    "自然滚动方向（向上滑下滚）",
                    "模拟触屏 / macOS 滚动方向",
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
                        this.toast_ok("已更新触控板滚动方向", cx);
                    }),
                ))
                .child(tp_switch("tp-zoom", "ZoomEnabled", "双指捏合缩放", "两指张合缩放页面与图片", tp.pinch_zoom, false, cx))
                .child(tp_switch("tp-mouse", "LeaveOnWithMouse", "连接鼠标时保持触控板开启", "关闭则在插入外接鼠标时自动禁用触控板防误触", tp.leave_on_with_mouse, true, cx)),
        )
        .child(section_title(format!("蓝牙设备 ({})", bt_len), cx))
        .child(bt_card)
        .child(section_title("自动播放与打印机", cx))
        .child(
            card(cx).child(switch_row(
                "dev-autoplay",
                "为所有媒体和 U 盘启用自动播放",
                "插入移动存储设备时自动弹窗提示",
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
                    this.toast_ok("已更新自动播放设置", cx);
                }),
            )),
        )
        .child(div().mt_3().child(prn_card))
        .into_any_element()
}
