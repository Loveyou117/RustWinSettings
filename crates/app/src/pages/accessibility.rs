use crate::app::SettingsApp;
use crate::ui::{
    card, page_header, section_title, segmented_options, setting_row, status_pill, switch_row,
};
use gpui_kit::component::v_flex;
use gpui_kit::*;
use rws_win_api::{accessibility, native_pages};

pub fn render(
    app: &mut SettingsApp,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let a = &app.accessibility;
    let cf = &app.color_filter;
    let scale_cur = match a.text_scale_percent {
        100 => "100",
        115 => "115",
        125 => "125",
        150 => "150",
        175 => "175",
        _ => "100",
    };
    let cursor_cur = match a.cursor_size {
        1 => "1",
        2 => "2",
        3 => "3",
        4 => "4",
        _ => "1",
    };
    let filter_cur = match cf.filter_type {
        1 => "1",
        3 => "3",
        4 => "4",
        5 => "5",
        _ => "0",
    };

    let es = cx.entity().clone();
    let ec = cx.entity().clone();
    let ef = cx.entity().clone();

    v_flex()
        .w_full()
        .child(page_header(
            "辅助功能",
            "全局文本缩放、颜色滤镜、光标大小、系统动效、单声道音频与键盘辅助",
            None,
            cx,
        ))
        .child(section_title("视觉与动效辅助", cx))
        .child(
            card(cx)
                .child(setting_row(
                    format!("全局文本大小 ({}%)", a.text_scale_percent),
                    "放大 Windows 界面与应用的文字字号（无需改变屏幕分辨率）",
                    segmented_options(
                        "a11y-scale",
                        &[
                            ("100", "100%"),
                            ("115", "115%"),
                            ("125", "125%"),
                            ("150", "150%"),
                            ("175", "175%"),
                        ],
                        scale_cur,
                        cx,
                        move |val, _, app_cx| {
                            let pct: u32 = val.parse().unwrap_or(100);
                            es.update(app_cx, |this, cx| {
                                this.accessibility.text_scale_percent = pct;
                                cx.background_executor()
                                    .spawn(async move {
                                        let _ = accessibility::set_text_scale(pct);
                                    })
                                    .detach();
                                this.toast_ok(format!("全局文本大小已设为 {}%", pct), cx);
                            });
                        },
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    format!("鼠标指针大小 (级别 {})", a.cursor_size),
                    "增大高分屏上的鼠标光标可见度",
                    segmented_options(
                        "a11y-cursor",
                        &[("1", "标准"), ("2", "中"), ("3", "大"), ("4", "超大")],
                        cursor_cur,
                        cx,
                        move |val, _, app_cx| {
                            let sz: u32 = val.parse().unwrap_or(1);
                            ec.update(app_cx, |this, cx| {
                                this.accessibility.cursor_size = sz;
                                cx.background_executor()
                                    .spawn(async move {
                                        let _ = accessibility::set_cursor_size(sz);
                                    })
                                    .detach();
                                this.toast_ok(format!("鼠标指针大小已设为级别 {}", sz), cx);
                            });
                        },
                    ),
                    false,
                    cx,
                ))
                .child(switch_row(
                    "a11y-anim",
                    "窗口与系统动画效果",
                    "关闭可进一步减少过渡延迟并节省 GPU 开销",
                    a.animations_enabled,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.accessibility.animations_enabled = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = accessibility::set_animations_enabled(v);
                            })
                            .detach();
                        this.toast_ok("已更新系统动画效果", cx);
                    }),
                ))
                .child(switch_row(
                    "a11y-scroll",
                    "始终显示滚动条",
                    "防止 Windows 自动隐藏滚动条造成误判",
                    a.always_show_scrollbars,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.accessibility.always_show_scrollbars = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = accessibility::set_always_show_scrollbars(v);
                            })
                            .detach();
                        this.toast_ok("已更新滚动条显示策略", cx);
                    }),
                ))
                .child(switch_row(
                    "a11y-mono",
                    "单声道音频",
                    "将左右声道合并为单一通道输出",
                    a.mono_audio,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.accessibility.mono_audio = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = accessibility::set_mono_audio(v);
                            })
                            .detach();
                        this.toast_ok("已更新单声道音频设置", cx);
                    }),
                )),
        )
        .child(section_title("颜色滤镜与高对比度（原生重构）", cx))
        .child(
            card(cx)
                .child(switch_row(
                    "a11y-cf-en",
                    "启用系统颜色滤镜（ColorFiltering）",
                    "支持灰度护眼、反色与色盲校正（快捷热键 Win + Ctrl + C）",
                    cf.enabled,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let en = *checked;
                        let ft = this.color_filter.filter_type;
                        this.color_filter.enabled = en;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = native_pages::set_color_filter(en, ft);
                            })
                            .detach();
                        this.toast_ok(
                            if en {
                                "已启用系统颜色滤镜"
                            } else {
                                "已关闭系统颜色滤镜"
                            },
                            cx,
                        );
                    }),
                ))
                .child(setting_row(
                    "滤镜预设模式",
                    "选择灰度、反色或红绿/蓝黄色觉补偿",
                    segmented_options(
                        "a11y-cf-mode",
                        &[
                            ("0", "灰度"),
                            ("1", "反色"),
                            ("3", "绿弱"),
                            ("4", "红弱"),
                            ("5", "蓝黄"),
                        ],
                        filter_cur,
                        cx,
                        move |val, _, app_cx| {
                            let ft: u32 = val.parse().unwrap_or(0);
                            ef.update(app_cx, |this, cx| {
                                this.color_filter.filter_type = ft;
                                let en = this.color_filter.enabled;
                                cx.background_executor()
                                    .spawn(async move {
                                        let _ = native_pages::set_color_filter(en, ft);
                                    })
                                    .detach();
                                this.toast_ok("已切换颜色滤镜类型", cx);
                            });
                        },
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    "高对比度主题状态",
                    "按下 左 Alt + 左 Shift + PrintScreen 可随时开关 Windows 高对比度",
                    status_pill(
                        if cf.high_contrast { "已开启" } else { "标准主题" },
                        cf.high_contrast,
                        cx,
                    ),
                    true,
                    cx,
                )),
        )
        .child(section_title("键盘交互辅助（Win32 SPI 原生控制）", cx))
        .child(
            card(cx)
                .child(switch_row(
                    "a11y-sticky",
                    "粘滞键 (StickyKeys)",
                    "允许单指依次按下 Ctrl / Alt / Shift 组合快捷键",
                    cf.sticky_keys,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.color_filter.sticky_keys = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = native_pages::set_sticky_keys(v);
                            })
                            .detach();
                        this.toast_ok("已更新粘滞键设置", cx);
                    }),
                ))
                .child(switch_row(
                    "a11y-filter",
                    "筛选键 (FilterKeys)",
                    "自动忽略短时间或重复误触的按键输入",
                    cf.filter_keys,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.color_filter.filter_keys = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = native_pages::set_filter_keys(v);
                            })
                            .detach();
                        this.toast_ok("已更新筛选键设置", cx);
                    }),
                )),
        )
        .into_any_element()
}
