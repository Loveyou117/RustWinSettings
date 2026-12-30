use crate::app::SettingsApp;
use crate::ui::{
    card, page_header, section_title, segmented_options, setting_row, status_pill, switch_row,
};
use chrono::Local;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, Sizable as _, StyledExt, v_flex};
use gpui_kit::*;
use rws_win_api::{accounts_time, advanced, native_pages};

pub fn render(
    app: &mut SettingsApp,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let tl = &app.time_lang;
    let now_str = Local::now().format("%Y年%m月%d日  %H:%M:%S").to_string();
    let is_24h = tl.short_time_format.contains('H');
    let entity_tz = cx.entity().clone();
    let entity_fmt = cx.entity().clone();

    let mut kbd_card = card(cx);
    if app.keyboard_layouts.is_empty() {
        kbd_card = kbd_card.child(setting_row(
            "当前系统区域语言",
            format!("{} · 短时间格式 {}", tl.locale_name, tl.short_time_format),
            status_pill("默认布局", true, cx),
            true,
            cx,
        ));
    } else {
        let len = app.keyboard_layouts.len();
        for (i, (ord, name)) in app.keyboard_layouts.iter().enumerate() {
            kbd_card = kbd_card.child(setting_row(
                name.clone(),
                format!("系统输入法顺位 #{} · 当前区域 {}", ord, tl.locale_name),
                status_pill(if i == 0 { "首选" } else { "已启用" }, i == 0, cx),
                i + 1 == len,
                cx,
            ));
        }
    }

    v_flex()
        .w_full()
        .child(page_header(
            "时间和语言",
            "日期和时间校准、常用时区与 12/24 小时制切换、键盘布局、拼写预测与在线语音识别",
            Some(
                Button::new("tl-ntp-sync")
                    .primary()
                    .small()
                    .icon(IconName::RefreshCw)
                    .label("立即同步网络时间 (NTP)")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.toast_ok("正在后台同步网络时间...", cx);
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async { advanced::sync_ntp_time() })
                                .await;
                            let _ = this.update(cx, |this, cx| match res {
                                Ok(msg) => this.toast_ok(msg, cx),
                                Err(e) => this.toast_err(format!("{}", e), cx),
                            });
                        })
                        .detach();
                    }))
                    .into_any_element(),
            ),
            cx,
        ))
        .child(section_title("日期、时区与时间制式", cx))
        .child(
            card(cx)
                .child(setting_row(
                    "当前系统时间",
                    format!("当前时区：{} ({})", tl.timezone_display, tl.timezone_key),
                    div()
                        .text_sm()
                        .font_semibold()
                        .text_color(cx.theme().primary)
                        .child(now_str),
                    false,
                    cx,
                ))
                .child(setting_row(
                    "时间显示格式 (12 / 24 小时制)",
                    format!("当前注册表短时间格式：{}", tl.short_time_format),
                    segmented_options(
                        "tl-timefmt",
                        &[("24", "24 小时制 (HH:mm)"), ("12", "12 小时制 (h:mm tt)")],
                        if is_24h { "24" } else { "12" },
                        cx,
                        move |val, _, app_cx| {
                            let h24 = val == "24";
                            entity_fmt.update(app_cx, |this, cx| {
                                this.time_lang.short_time_format =
                                    if h24 { "HH:mm".into() } else { "h:mm tt".into() };
                                cx.background_executor()
                                    .spawn(async move {
                                        let _ = native_pages::set_24h_time_format(h24);
                                    })
                                    .detach();
                                this.toast_ok(
                                    if h24 {
                                        "已切换为 24 小时制"
                                    } else {
                                        "已切换为 12 小时制"
                                    },
                                    cx,
                                );
                            });
                        },
                    ),
                    false,
                    cx,
                ))
                .child(setting_row(
                    "快捷切换常用时区 (tzutil)",
                    "一键切换系统时区并立即生效",
                    segmented_options(
                        "tl-tz",
                        &[
                            ("China Standard Time", "北京 UTC+8"),
                            ("Tokyo Standard Time", "东京 UTC+9"),
                            ("UTC", "UTC+0"),
                            ("Pacific Standard Time", "美西 PST"),
                        ],
                        &tl.timezone_key,
                        cx,
                        move |val, _, app_cx| {
                            entity_tz.update(app_cx, |this, cx| {
                                cx.spawn(async move |this, cx| {
                                    let res = cx
                                        .background_executor()
                                        .spawn(async move {
                                            accounts_time::set_timezone(val)
                                                .map(|_| accounts_time::query_time_language())
                                        })
                                        .await;
                                    let _ = this.update(cx, |this, cx| match res {
                                        Ok(fresh) => {
                                            this.time_lang = fresh;
                                            this.toast_ok(format!("时区已切换为 {}", val), cx);
                                        }
                                        Err(e) => this.toast_err(format!("{}", e), cx),
                                    });
                                })
                                .detach();
                            });
                        },
                    ),
                    true,
                    cx,
                )),
        )
        .child(section_title("已启用的语言与键盘布局", cx))
        .child(kbd_card)
        .child(section_title("键入、拼写与语音识别", cx))
        .child(
            card(cx)
                .child(switch_row(
                    "tl-spell",
                    "拼写检查（突出显示拼写错误的单词）",
                    "系统级输入拼写纠错提示",
                    tl.auto_spellcheck,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.time_lang.auto_spellcheck = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = accounts_time::set_typing_spellcheck(v);
                            })
                            .detach();
                        this.toast_ok("已更新拼写检查设置", cx);
                    }),
                ))
                .child(switch_row(
                    "tl-predict",
                    "物理键盘文本建议",
                    "使用硬件键盘打字时弹出自动联想候选词",
                    tl.text_suggestions,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.time_lang.text_suggestions = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = accounts_time::set_typing_suggestions(v);
                            })
                            .detach();
                        this.toast_ok("已更新硬件键盘文本建议", cx);
                    }),
                ))
                .child(switch_row(
                    "tl-speech",
                    "联机语音识别（Online Speech Recognition）",
                    "允许应用与听写功能使用云端语音转文字服务",
                    app.online_speech,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.online_speech = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = native_pages::set_online_speech(v);
                            })
                            .detach();
                        this.toast_ok(
                            if v {
                                "已开启联机语音识别"
                            } else {
                                "已关闭联机语音识别"
                            },
                            cx,
                        );
                    }),
                )),
        )
        .into_any_element()
}
