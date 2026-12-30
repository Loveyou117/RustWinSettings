use crate::app::SettingsApp;
use crate::ui::{card, page_header, section_title, setting_row, status_pill, switch_row};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Sizable as _, v_flex};
use gpui_kit::*;
use rws_win_api::{advanced, native_pages, privacy_update};

pub fn render(
    app: &mut SettingsApp,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let sec = &app.privacy;
    let adv = &app.advanced;

    let mut perm_card = card(cx);
    let plen = sec.permissions.len();
    for (i, perm) in sec.permissions.iter().enumerate() {
        let key = perm.key;
        let label = perm.label;
        perm_card = perm_card.child(switch_row(
            SharedString::from(format!("perm-{}", key)),
            perm.label,
            perm.desc,
            perm.allowed,
            i + 1 == plen,
            cx,
            cx.listener(move |this, checked: &bool, _, cx| {
                let v = *checked;
                if let Some(p) = this.privacy.permissions.iter_mut().find(|p| p.key == key) {
                    p.allowed = v;
                }
                cx.background_executor()
                    .spawn(async move {
                        let _ = privacy_update::set_consent_permission(key, v);
                    })
                    .detach();
                this.toast_ok(
                    format!("「{}」已设为{}", label, if v { "允许" } else { "禁止" }),
                    cx,
                );
            }),
        ));
    }

    let fw_toggle = |profile: &'static str, label: &'static str| {
        cx.listener(move |this, checked: &bool, _, cx| {
            let v = *checked;
            cx.spawn(async move |this, cx| {
                let res = cx
                    .background_executor()
                    .spawn(async move { native_pages::set_firewall_profile(profile, v) })
                    .await;
                let _ = this.update(cx, |this, cx| match res {
                    Ok(()) => {
                        this.privacy = privacy_update::query_privacy_security();
                        this.toast_ok(
                            format!("{}防火墙已{}", label, if v { "开启" } else { "关闭" }),
                            cx,
                        );
                    }
                    Err(e) => this.toast_err(format!("{}", e), cx),
                });
            })
            .detach();
        })
    };

    v_flex()
        .w_full()
        .child(page_header(
            "隐私和安全性",
            "原生管理 Defender 快速扫描、防火墙三网络开关、8 项应用硬件权限与隐私追踪开关",
            Some(
                Button::new("priv-defender-scan")
                    .primary()
                    .small()
                    .icon(IconName::Shield)
                    .label("启动 Defender 快速扫描")
                    .on_click(cx.listener(|this, _, _, cx| {
                        match native_pages::run_defender_quick_scan() {
                            Ok(msg) => this.toast_ok(msg, cx),
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        }
                    }))
                    .into_any_element(),
            ),
            cx,
        ))
        .child(section_title("Windows Defender 防护与防火墙控制（原生）", cx))
        .child(
            card(cx)
                .child(setting_row(
                    "Windows Defender 实时防护引擎",
                    "读取系统防病毒实时监控策略状态，点击右上角可随时执行快速病毒扫描",
                    status_pill(
                        if sec.defender_realtime { "实时保护运行中" } else { "已停用" },
                        sec.defender_realtime,
                        cx,
                    ),
                    false,
                    cx,
                ))
                .child(switch_row(
                    "fw-domain",
                    "域网络防火墙 (Domain Profile)",
                    "企业域网络环境下的入站/出站流量防护",
                    sec.firewall_domain,
                    false,
                    cx,
                    fw_toggle("domainprofile", "域网络"),
                ))
                .child(switch_row(
                    "fw-private",
                    "专用网络防火墙 (Private Profile)",
                    "家庭或可信办公局域网的端口防护",
                    sec.firewall_private,
                    false,
                    cx,
                    fw_toggle("privateprofile", "专用网络"),
                ))
                .child(switch_row(
                    "fw-public",
                    "公用网络防火墙 (Public Profile)",
                    "咖啡厅、机场等公共 Wi-Fi 的严格防护（建议始终开启）",
                    sec.firewall_public,
                    true,
                    cx,
                    fw_toggle("publicprofile", "公用网络"),
                )),
        )
        .child(section_title("应用硬件与系统权限（ConsentStore 实时读写）", cx))
        .child(perm_card)
        .child(section_title("常规隐私与开发者选项", cx))
        .child(
            card(cx)
                .child(switch_row(
                    "priv-ad-id",
                    "关闭微软广告 ID 追踪",
                    "禁止应用使用系统广告标识符推送定向广告",
                    adv.advertising_id_off,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.advanced.advertising_id_off = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = advanced::set_advertising_id_off(v);
                            })
                            .detach();
                        this.toast_ok("已更新广告 ID 隐私设置", cx);
                    }),
                ))
                .child(switch_row(
                    "priv-tailored",
                    "关闭诊断数据定制体验",
                    "禁止微软使用诊断数据推送个性化建议",
                    adv.tailored_exp_off,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        this.advanced.tailored_exp_off = v;
                        cx.background_executor()
                            .spawn(async move {
                                let _ = advanced::set_tailored_exp_off(v);
                            })
                            .detach();
                        this.toast_ok("已更新诊断定制策略", cx);
                    }),
                ))
                .child(switch_row(
                    "priv-dev",
                    "Windows 开发者模式",
                    "允许创建符号链接、侧载本地应用与高级系统调试",
                    adv.developer_mode,
                    true,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        match advanced::set_developer_mode(*checked) {
                            Ok(()) => {
                                this.advanced.developer_mode = *checked;
                                this.toast_ok("已更新开发者模式", cx);
                            }
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        }
                    }),
                )),
        )
        .into_any_element()
}
