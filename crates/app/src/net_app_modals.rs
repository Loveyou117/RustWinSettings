use crate::app::{NetConfigTab, SettingsApp};
use crate::ui::{
    primary_action_button, segmented_options, status_pill, styled_input, subtle_action_button,
    switch_row,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::component::{ActiveTheme, Icon, Sizable as _, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::{tr, tr_owned, validate_wifi_password};
use rws_win_api::{
    AdapterDnsEditConfig, AdapterIpEditConfig, DohMode, native_pages, net_dev_full, network,
    network_ext, pers_apps_full, wifi,
};

/// Modal: Connect to an encrypted Wi-Fi network (Item 4)
pub fn render_wifi_connect_modal(
    app: &mut SettingsApp,
    ssid: &str,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let lang = app.lang();
    let modal_r = px(app.config.modal_radius_px());
    let ssid_owned = ssid.to_string();
    let cur_pwd = app.wifi_pwd_input.read(cx).value().to_string();
    let pwd_bad = !cur_pwd.is_empty() && validate_wifi_password(&cur_pwd).is_err();

    div()
        .id("wifi-pwd-backdrop")
        .absolute()
        .inset_0()
        .bg(gpui_kit::black().opacity(0.52))
        .occlude()
        .flex()
        .items_center()
        .justify_center()
        .p_6()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.wifi_connect_ssid = None;
                cx.notify();
            }),
        )
        .child(
            v_flex()
                .id("wifi-pwd-modal")
                .w(px(440.0))
                .rounded(modal_r)
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().popover)
                .shadow_2xl()
                .overflow_hidden()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    v_flex()
                        .px_5()
                        .py_4()
                        .border_b_1()
                        .border_color(cx.theme().border)
                        .gap_0p5()
                        .child(
                            div()
                                .text_base()
                                .font_semibold()
                                .text_color(cx.theme().foreground)
                                .child(tr_owned(
                                    lang,
                                    format!("连接到 Wi-Fi · {}", ssid),
                                    format!("連線至 Wi-Fi · {}", ssid),
                                    format!("Connect to Wi-Fi · {}", ssid),
                                )),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(tr(
                                    lang,
                                    "输入网络安全密钥（8–63 位字符）以连接此加密无线网络",
                                    "輸入網路安全性金鑰（8–63 位字元）以連線至此加密無線網路",
                                    "Enter the 8–63 character network security key to connect",
                                )),
                        ),
                )
                .child(
                    v_flex()
                        .p_5()
                        .gap_2()
                        .child(
                            div()
                                .text_xs()
                                .font_medium()
                                .text_color(cx.theme().foreground)
                                .child(tr(lang, "网络安全密钥", "網路安全性金鑰", "Network security key")),
                        )
                        .child(styled_input(
                            &app.wifi_pwd_input,
                            None,
                            Some(IconName::Lock),
                            pwd_bad,
                            cx,
                        )),
                )
                .child(
                    h_flex()
                        .px_5()
                        .py_3p5()
                        .border_t_1()
                        .border_color(cx.theme().border)
                        .justify_end()
                        .gap_2()
                        .child(subtle_action_button(
                            "wifi-pwd-cancel",
                            tr(lang, "取消", "取消", "Cancel"),
                            None,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                this.wifi_connect_ssid = None;
                                cx.notify();
                            }),
                        ))
                        .child(primary_action_button(
                            "wifi-pwd-ok",
                            tr(lang, "连接", "連線", "Connect"),
                            Some(IconName::Wifi),
                            cx,
                            cx.listener(move |this, _, window, cx| {
                                let pwd = this.wifi_pwd_input.read(cx).value().to_string();
                                if pwd.trim().is_empty() {
                                    let l = this.lang();
                                    this.toast_err(
                                        tr(l, "请输入 Wi-Fi 密码", "請輸入 Wi-Fi 密碼", "Please enter the Wi-Fi password"),
                                        cx,
                                    );
                                    return;
                                }
                                if let Err(msg) = validate_wifi_password(&pwd) {
                                    this.toast_err(msg, cx);
                                    return;
                                }
                                let target = ssid_owned.clone();
                                this.wifi_connect_ssid = None;
                                this.wifi_pwd_input
                                    .update(cx, |i, cx| i.set_value("", window, cx));
                                cx.notify();
                                cx.spawn(async move |this, cx| {
                                    let (res, nets) = cx
                                        .background_executor()
                                        .spawn(async move {
                                            let r = network_ext::connect_wifi_network(&target, Some(&pwd));
                                            (r, wifi::query_wifi_networks())
                                        })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        this.wifi_networks = nets;
                                        match res {
                                            Ok(m) => this.toast_ok(m, cx),
                                            Err(e) => this.toast_err(format!("{}", e), cx),
                                        }
                                    });
                                })
                                .detach();
                            }),
                        )),
                ),
        )
        .into_any_element()
}

/// Modal: Windows 11-style Edit IP & Edit DNS Configuration (Item 6, Images 6–11)
pub fn render_net_config_modal(
    app: &mut SettingsApp,
    window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let Some(st) = app.net_config_modal.clone() else {
        return div().into_any_element();
    };
    let lang = app.lang();
    let modal_r = px(app.config.modal_radius_px());
    let entity = cx.entity().clone();

    #[derive(Clone, Copy)]
    enum DohField {
        V4Primary,
        V4Secondary,
        V6Primary,
        V6Secondary,
    }

    let doh_row = |id: &'static str, cur: DohMode, field: DohField, window: &mut Window, cx: &mut Context<SettingsApp>| {
        let ent = cx.entity().clone();
        v_flex().gap_1().child(
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child("DNS over HTTPS"),
        ).child(segmented_options(
            id,
            &[
                ("off", tr(lang, "关", "關", "Off")),
                ("manual", tr(lang, "仅手动 (开)", "僅手動 (開)", "On (manual)")),
                ("auto", tr(lang, "自动模板", "自動範本", "On (auto)")),
            ],
            cur.as_key(),
            window,
            cx,
            move |v, _, app_cx| {
                let m = DohMode::from_key(v);
                ent.update(app_cx, |this, cx| {
                    if let Some(cfg) = this.net_config_modal.as_mut() {
                        match field {
                            DohField::V4Primary => cfg.doh4_primary = m,
                            DohField::V4Secondary => cfg.doh4_secondary = m,
                            DohField::V6Primary => cfg.doh6_primary = m,
                            DohField::V6Secondary => cfg.doh6_secondary = m,
                        }
                    }
                    cx.notify();
                });
            },
        ))
    };

    let tab_bar = {
        let ent = entity.clone();
        segmented_options(
            "ncfg-tab",
            &[
                ("ip", tr(lang, "编辑 IP 设置", "編輯 IP 設定", "Edit IP settings")),
                ("dns", tr(lang, "编辑 DNS 设置", "編輯 DNS 設定", "Edit DNS settings")),
            ],
            match st.tab {
                NetConfigTab::Ip => "ip",
                NetConfigTab::Dns => "dns",
            },
            window,
            cx,
            move |v, _, app_cx| {
                ent.update(app_cx, |this, cx| {
                    if let Some(m) = this.net_config_modal.as_mut() {
                        m.tab = if v == "dns" { NetConfigTab::Dns } else { NetConfigTab::Ip };
                    }
                    cx.notify();
                });
            },
        )
    };

    let body = match st.tab {
        NetConfigTab::Ip => {
            let ent = entity.clone();
            let mode_seg = segmented_options(
                "ncfg-ip-mode",
                &[
                    ("dhcp", tr(lang, "自动 (DHCP)", "自動 (DHCP)", "Automatic (DHCP)")),
                    ("manual", tr(lang, "手动", "手動", "Manual")),
                ],
                if st.ip_manual { "manual" } else { "dhcp" },
                window,
                cx,
                move |v, _, app_cx| {
                    ent.update(app_cx, |this, cx| {
                        if let Some(m) = this.net_config_modal.as_mut() {
                            m.ip_manual = v == "manual";
                        }
                        cx.notify();
                    });
                },
            );

            let mut form = v_flex()
                .w_full()
                .gap_3()
                .child(
                    v_flex()
                        .gap_1p5()
                        .child(
                            div()
                                .text_xs()
                                .font_medium()
                                .text_color(cx.theme().foreground)
                                .child(tr(lang, "IP 分配方式", "IP 指派方式", "IP assignment")),
                        )
                        .child(mode_seg),
                );

            if !st.ip_manual {
                form = form.child(
                    div()
                        .p_3()
                        .rounded(cx.theme().radius)
                        .border_1()
                        .border_color(cx.theme().border)
                        .bg(cx.theme().group_box)
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(tr(
                            lang,
                            "当前模式为「自动 (DHCP)」，由路由器或网络自动分配 IPv4 / IPv6 地址与网关。如需手动指定静态地址，请上方切换为「手动」。",
                            "目前模式為「自動 (DHCP)」，由路由器或網路自動指派 IPv4 / IPv6 位址與閘道。如需手動指定靜態位址，請於上方切換為「手動」。",
                            "Automatic (DHCP) obtains IPv4/IPv6 addresses automatically. Switch to Manual above to specify static addresses.",
                        )),
                );
            } else {
                // IPv4 section
                form = form.child(
                    v_flex()
                        .w_full()
                        .p_3p5()
                        .rounded(cx.theme().radius)
                        .border_1()
                        .border_color(cx.theme().border)
                        .bg(cx.theme().group_box)
                        .gap_2p5()
                        .child(switch_row(
                            "ncfg-ipv4-on",
                            "IPv4",
                            tr(lang, "手动配置 IPv4 地址、子网掩码、网关与 DNS", "手動設定 IPv4 位址、子網路遮罩、閘道與 DNS", "Configure manual IPv4 address, mask, gateway & DNS"),
                            st.ipv4_enabled,
                            !st.ipv4_enabled,
                            cx,
                            cx.listener(|this, checked: &bool, _, cx| {
                                if let Some(m) = this.net_config_modal.as_mut() {
                                    m.ipv4_enabled = *checked;
                                }
                                cx.notify();
                            }),
                        ))
                        .when(st.ipv4_enabled, |sec| {
                            sec.child(v_flex().gap_1().child(div().text_xs().child(tr(lang, "IP 地址", "IP 位址", "IP address"))).child(styled_input(&app.static_ip_input, None, None, false, cx)))
                                .child(v_flex().gap_1().child(div().text_xs().child(tr(lang, "子网掩码", "子網路遮罩", "Subnet mask"))).child(styled_input(&app.static_mask_input, None, None, false, cx)))
                                .child(v_flex().gap_1().child(div().text_xs().child(tr(lang, "网关", "閘道", "Gateway"))).child(styled_input(&app.static_gw_input, None, None, false, cx)))
                                .child(v_flex().gap_1().child(div().text_xs().child(tr(lang, "首选 DNS", "慣用 DNS", "Preferred DNS"))).child(styled_input(&app.net_dns4_primary_input, None, None, false, cx)))
                                .child(doh_row("ncfg-ip-doh4-p", st.doh4_primary, DohField::V4Primary, window, cx))
                                .child(v_flex().gap_1().child(div().text_xs().child(tr(lang, "备用 DNS", "其他 DNS", "Alternate DNS"))).child(styled_input(&app.net_dns4_secondary_input, None, None, false, cx)))
                                .child(doh_row("ncfg-ip-doh4-s", st.doh4_secondary, DohField::V4Secondary, window, cx))
                        }),
                );

                // IPv6 section
                form = form.child(
                    v_flex()
                        .w_full()
                        .p_3p5()
                        .rounded(cx.theme().radius)
                        .border_1()
                        .border_color(cx.theme().border)
                        .bg(cx.theme().group_box)
                        .gap_2p5()
                        .child(switch_row(
                            "ncfg-ipv6-on",
                            "IPv6",
                            tr(lang, "手动配置 IPv6 地址、子网前缀长度、网关与 DNS", "手動設定 IPv6 位址、子網路首碼長度、閘道與 DNS", "Configure manual IPv6 address, prefix length, gateway & DNS"),
                            st.ipv6_enabled,
                            !st.ipv6_enabled,
                            cx,
                            cx.listener(|this, checked: &bool, _, cx| {
                                if let Some(m) = this.net_config_modal.as_mut() {
                                    m.ipv6_enabled = *checked;
                                }
                                cx.notify();
                            }),
                        ))
                        .when(st.ipv6_enabled, |sec| {
                            sec.child(v_flex().gap_1().child(div().text_xs().child(tr(lang, "IP 地址", "IP 位址", "IP address"))).child(styled_input(&app.net_ipv6_input, None, None, false, cx)))
                                .child(v_flex().gap_1().child(div().text_xs().child(tr(lang, "子网前缀长度", "子網路首碼長度", "Subnet prefix length"))).child(styled_input(&app.net_ipv6_prefix_input, None, None, false, cx)))
                                .child(v_flex().gap_1().child(div().text_xs().child(tr(lang, "网关", "閘道", "Gateway"))).child(styled_input(&app.net_ipv6_gw_input, None, None, false, cx)))
                                .child(v_flex().gap_1().child(div().text_xs().child(tr(lang, "首选 DNS", "慣用 DNS", "Preferred DNS"))).child(styled_input(&app.net_dns6_primary_input, None, None, false, cx)))
                                .child(doh_row("ncfg-ip-doh6-p", st.doh6_primary, DohField::V6Primary, window, cx))
                                .child(v_flex().gap_1().child(div().text_xs().child(tr(lang, "备用 DNS", "其他 DNS", "Alternate DNS"))).child(styled_input(&app.net_dns6_secondary_input, None, None, false, cx)))
                                .child(doh_row("ncfg-ip-doh6-s", st.doh6_secondary, DohField::V6Secondary, window, cx))
                        }),
                );
            }
            form
        }
        NetConfigTab::Dns => {
            let ent = entity.clone();
            let mode_seg = segmented_options(
                "ncfg-dns-mode",
                &[
                    ("dhcp", tr(lang, "自动 (DHCP)", "自動 (DHCP)", "Automatic (DHCP)")),
                    ("manual", tr(lang, "手动", "手動", "Manual")),
                ],
                if st.dns_manual { "manual" } else { "dhcp" },
                window,
                cx,
                move |v, _, app_cx| {
                    ent.update(app_cx, |this, cx| {
                        if let Some(m) = this.net_config_modal.as_mut() {
                            m.dns_manual = v == "manual";
                        }
                        cx.notify();
                    });
                },
            );

            let mut form = v_flex()
                .w_full()
                .gap_3()
                .child(
                    v_flex()
                        .gap_1p5()
                        .child(
                            div()
                                .text_xs()
                                .font_medium()
                                .text_color(cx.theme().foreground)
                                .child(tr(lang, "DNS 服务器分配", "DNS 伺服器指派", "DNS server assignment")),
                        )
                        .child(mode_seg),
                );

            if !st.dns_manual {
                form = form.child(
                    div()
                        .p_3()
                        .rounded(cx.theme().radius)
                        .border_1()
                        .border_color(cx.theme().border)
                        .bg(cx.theme().group_box)
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(tr(
                            lang,
                            "当前模式为「自动 (DHCP)」，自动使用路由器分配的 DNS 服务器。切换为「手动」可分别配置 IPv4 / IPv6 DNS 与 DNS over HTTPS。",
                            "目前模式為「自動 (DHCP)」，自動使用路由器指派的 DNS 伺服器。切換為「手動」可分別設定 IPv4 / IPv6 DNS 與 DNS over HTTPS。",
                            "Automatic (DHCP) uses DNS servers assigned by your router. Switch to Manual to configure IPv4/IPv6 DNS and DoH.",
                        )),
                );
            } else {
                // Quick DNS fill presets
                form = form.child(
                    h_flex()
                        .gap_1p5()
                        .flex_wrap()
                        .items_center()
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(tr(lang, "快捷填充：", "快速填入：", "Quick fill:")),
                        )
                        .child(subtle_action_button(
                            "ncfg-pre-ali",
                            tr(lang, "阿里 DNS", "阿里 DNS", "AliDNS"),
                            None,
                            cx,
                            cx.listener(|this, _, window, cx| {
                                if let Some(m) = this.net_config_modal.as_mut() {
                                    m.dns_ipv4_enabled = true;
                                }
                                this.net_dns4_primary_input.update(cx, |i, cx| i.set_value("223.5.5.5", window, cx));
                                this.net_dns4_secondary_input.update(cx, |i, cx| i.set_value("223.6.6.6", window, cx));
                                cx.notify();
                            }),
                        ))
                        .child(subtle_action_button(
                            "ncfg-pre-cf",
                            "Cloudflare",
                            None,
                            cx,
                            cx.listener(|this, _, window, cx| {
                                if let Some(m) = this.net_config_modal.as_mut() {
                                    m.dns_ipv4_enabled = true;
                                }
                                this.net_dns4_primary_input.update(cx, |i, cx| i.set_value("1.1.1.1", window, cx));
                                this.net_dns4_secondary_input.update(cx, |i, cx| i.set_value("1.0.0.1", window, cx));
                                cx.notify();
                            }),
                        ))
                        .child(subtle_action_button(
                            "ncfg-pre-gg",
                            "Google DNS",
                            None,
                            cx,
                            cx.listener(|this, _, window, cx| {
                                if let Some(m) = this.net_config_modal.as_mut() {
                                    m.dns_ipv4_enabled = true;
                                }
                                this.net_dns4_primary_input.update(cx, |i, cx| i.set_value("8.8.8.8", window, cx));
                                this.net_dns4_secondary_input.update(cx, |i, cx| i.set_value("8.8.4.4", window, cx));
                                cx.notify();
                            }),
                        )),
                );

                form = form.child(
                    v_flex()
                        .w_full()
                        .p_3p5()
                        .rounded(cx.theme().radius)
                        .border_1()
                        .border_color(cx.theme().border)
                        .bg(cx.theme().group_box)
                        .gap_2p5()
                        .child(switch_row(
                            "ncfg-dns4-on",
                            "IPv4",
                            tr(lang, "启用自定义 IPv4 DNS 与加密查询", "啟用自訂 IPv4 DNS 與加密查詢", "Enable custom IPv4 DNS & DoH"),
                            st.dns_ipv4_enabled,
                            !st.dns_ipv4_enabled,
                            cx,
                            cx.listener(|this, checked: &bool, _, cx| {
                                if let Some(m) = this.net_config_modal.as_mut() {
                                    m.dns_ipv4_enabled = *checked;
                                }
                                cx.notify();
                            }),
                        ))
                        .when(st.dns_ipv4_enabled, |sec| {
                            sec.child(v_flex().gap_1().child(div().text_xs().child(tr(lang, "首选 DNS", "慣用 DNS", "Preferred DNS"))).child(styled_input(&app.net_dns4_primary_input, None, None, false, cx)))
                                .child(doh_row("ncfg-dns-doh4-p", st.doh4_primary, DohField::V4Primary, window, cx))
                                .child(v_flex().gap_1().child(div().text_xs().child(tr(lang, "备用 DNS", "其他 DNS", "Alternate DNS"))).child(styled_input(&app.net_dns4_secondary_input, None, None, false, cx)))
                                .child(doh_row("ncfg-dns-doh4-s", st.doh4_secondary, DohField::V4Secondary, window, cx))
                        }),
                );

                form = form.child(
                    v_flex()
                        .w_full()
                        .p_3p5()
                        .rounded(cx.theme().radius)
                        .border_1()
                        .border_color(cx.theme().border)
                        .bg(cx.theme().group_box)
                        .gap_2p5()
                        .child(switch_row(
                            "ncfg-dns6-on",
                            "IPv6",
                            tr(lang, "启用自定义 IPv6 DNS 与加密查询", "啟用自訂 IPv6 DNS 與加密查詢", "Enable custom IPv6 DNS & DoH"),
                            st.dns_ipv6_enabled,
                            !st.dns_ipv6_enabled,
                            cx,
                            cx.listener(|this, checked: &bool, _, cx| {
                                if let Some(m) = this.net_config_modal.as_mut() {
                                    m.dns_ipv6_enabled = *checked;
                                }
                                cx.notify();
                            }),
                        ))
                        .when(st.dns_ipv6_enabled, |sec| {
                            sec.child(v_flex().gap_1().child(div().text_xs().child(tr(lang, "首选 DNS", "慣用 DNS", "Preferred DNS"))).child(styled_input(&app.net_dns6_primary_input, None, None, false, cx)))
                                .child(doh_row("ncfg-dns-doh6-p", st.doh6_primary, DohField::V6Primary, window, cx))
                                .child(v_flex().gap_1().child(div().text_xs().child(tr(lang, "备用 DNS", "其他 DNS", "Alternate DNS"))).child(styled_input(&app.net_dns6_secondary_input, None, None, false, cx)))
                                .child(doh_row("ncfg-dns-doh6-s", st.doh6_secondary, DohField::V6Secondary, window, cx))
                        }),
                );
            }
            form
        }
    };

    let adapter_name = st.adapter_name.clone();

    div()
        .id("net-cfg-backdrop")
        .absolute()
        .inset_0()
        .bg(gpui_kit::black().opacity(0.55))
        .occlude()
        .flex()
        .items_center()
        .justify_center()
        .p_6()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.net_config_modal = None;
                cx.notify();
            }),
        )
        .child(
            v_flex()
                .id("net-cfg-modal")
                .w(px(540.0))
                .max_h(px(680.0))
                .rounded(modal_r)
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().popover)
                .shadow_2xl()
                .overflow_hidden()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    v_flex()
                        .px_5()
                        .py_4()
                        .border_b_1()
                        .border_color(cx.theme().border)
                        .gap_2p5()
                        .child(
                            h_flex()
                                .justify_between()
                                .items_center()
                                .child(
                                    div()
                                        .text_base()
                                        .font_semibold()
                                        .text_color(cx.theme().foreground)
                                        .child(tr_owned(
                                            lang,
                                            format!("网络适配器配置 · {}", adapter_name),
                                            format!("網路介面卡設定 · {}", adapter_name),
                                            format!("Adapter Configuration · {}", adapter_name),
                                        )),
                                )
                                .child(
                                    h_flex()
                                        .id("ncfg-x")
                                        .size(px(26.0))
                                        .rounded(cx.theme().radius)
                                        .items_center()
                                        .justify_center()
                                        .cursor_pointer()
                                        .hover(|h| h.bg(cx.theme().muted))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _, _, cx| {
                                                cx.stop_propagation();
                                                this.net_config_modal = None;
                                                cx.notify();
                                            }),
                                        )
                                        .child(Icon::new(IconName::X).xsmall()),
                                ),
                        )
                        .child(tab_bar),
                )
                .child(
                    div()
                        .relative()
                        .h(px(450.0))
                        .w_full()
                        .overflow_hidden()
                        .child(
                            v_flex()
                                .id("ncfg-scroll")
                                .size_full()
                                .p_5()
                                .overflow_y_scroll()
                                .track_scroll(&app.net_config_scroll)
                                .child(body),
                        )
                        .child(Scrollbar::vertical(&app.net_config_scroll)),
                )
                .child(
                    h_flex()
                        .px_5()
                        .py_3p5()
                        .border_t_1()
                        .border_color(cx.theme().border)
                        .justify_end()
                        .gap_2()
                        .child(subtle_action_button(
                            "ncfg-cancel",
                            tr(lang, "取消", "取消", "Cancel"),
                            None,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                this.net_config_modal = None;
                                cx.notify();
                            }),
                        ))
                        .child(primary_action_button(
                            "ncfg-save",
                            tr(lang, "保存", "儲存", "Save"),
                            Some(IconName::Save),
                            cx,
                            cx.listener(move |this, _, _, cx| {
                                let Some(cur) = this.net_config_modal.clone() else {
                                    return;
                                };
                                let ad = cur.adapter_name.clone();
                                let ip4 = this.static_ip_input.read(cx).value().to_string();
                                let mask4 = this.static_mask_input.read(cx).value().to_string();
                                let gw4 = this.static_gw_input.read(cx).value().to_string();
                                let dns4_p = this.net_dns4_primary_input.read(cx).value().to_string();
                                let dns4_s = this.net_dns4_secondary_input.read(cx).value().to_string();
                                let ip6 = this.net_ipv6_input.read(cx).value().to_string();
                                let pre6 = this.net_ipv6_prefix_input.read(cx).value().to_string();
                                let gw6 = this.net_ipv6_gw_input.read(cx).value().to_string();
                                let dns6_p = this.net_dns6_primary_input.read(cx).value().to_string();
                                let dns6_s = this.net_dns6_secondary_input.read(cx).value().to_string();

                                this.net_config_modal = None;
                                cx.notify();

                                cx.spawn(async move |this, cx| {
                                    let (res, net) = cx
                                        .background_executor()
                                        .spawn(async move {
                                            let r = match cur.tab {
                                                NetConfigTab::Ip => {
                                                    let cfg = AdapterIpEditConfig {
                                                        manual: cur.ip_manual,
                                                        ipv4_enabled: cur.ipv4_enabled,
                                                        ipv4_addr: ip4,
                                                        ipv4_mask: mask4,
                                                        ipv4_gateway: gw4,
                                                        ipv4_dns_primary: dns4_p,
                                                        ipv4_dns_secondary: dns4_s,
                                                        ipv4_doh_primary: cur.doh4_primary,
                                                        ipv4_doh_secondary: cur.doh4_secondary,
                                                        ipv6_enabled: cur.ipv6_enabled,
                                                        ipv6_addr: ip6,
                                                        ipv6_prefix_len: pre6,
                                                        ipv6_gateway: gw6,
                                                        ipv6_dns_primary: dns6_p,
                                                        ipv6_dns_secondary: dns6_s,
                                                        ipv6_doh_primary: cur.doh6_primary,
                                                        ipv6_doh_secondary: cur.doh6_secondary,
                                                    };
                                                    net_dev_full::apply_adapter_ip_config(&ad, &cfg)
                                                }
                                                NetConfigTab::Dns => {
                                                    let cfg = AdapterDnsEditConfig {
                                                        manual: cur.dns_manual,
                                                        ipv4_enabled: cur.dns_ipv4_enabled,
                                                        ipv4_dns_primary: dns4_p,
                                                        ipv4_dns_secondary: dns4_s,
                                                        ipv4_doh_primary: cur.doh4_primary,
                                                        ipv4_doh_secondary: cur.doh4_secondary,
                                                        ipv6_enabled: cur.dns_ipv6_enabled,
                                                        ipv6_dns_primary: dns6_p,
                                                        ipv6_dns_secondary: dns6_s,
                                                        ipv6_doh_primary: cur.doh6_primary,
                                                        ipv6_doh_secondary: cur.doh6_secondary,
                                                    };
                                                    net_dev_full::apply_adapter_dns_config(&ad, &cfg)
                                                }
                                            };
                                            (r, network::query_network_state())
                                        })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        let l = this.lang();
                                        this.network = net;
                                        match res {
                                            Ok(()) => this.toast_ok(
                                                tr(l, "网络适配器配置已保存并生效", "網路介面卡設定已儲存並生效", "Network adapter configuration saved"),
                                                cx,
                                            ),
                                            Err(e) => this.toast_err(format!("{}", e), cx),
                                        }
                                    });
                                })
                                .detach();
                            }),
                        )),
                ),
        )
        .into_any_element()
}

/// Modal: Native In-App Default App Picker (Zero automatic Windows Settings redirect!)
pub fn render_default_app_modal(
    app: &mut SettingsApp,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let Some(st) = app.default_app_modal.clone() else {
        return div().into_any_element();
    };
    let lang = app.lang();
    let modal_r = px(app.config.modal_radius_px());
    let target_open = st.target.clone();
    let target_props = st.target.clone();
    let is_file_ext = st.target.starts_with('.');
    let is_locked = st.has_user_choice_lock;

    div()
        .id("defapp-backdrop")
        .absolute()
        .inset_0()
        .bg(gpui_kit::black().opacity(0.52))
        .occlude()
        .flex()
        .items_center()
        .justify_center()
        .p_6()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.default_app_modal = None;
                cx.notify();
            }),
        )
        .child(
            v_flex()
                .id("defapp-modal")
                .w(px(540.0))
                .max_h(px(600.0))
                .rounded(modal_r)
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().popover)
                .shadow_2xl()
                .overflow_hidden()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    v_flex()
                        .px_5()
                        .py_4()
                        .border_b_1()
                        .border_color(cx.theme().border)
                        .gap_0p5()
                        .child(
                            div()
                                .text_base()
                                .font_semibold()
                                .text_color(cx.theme().foreground)
                                .child(tr_owned(
                                    lang,
                                    format!("更改默认应用 · {}", st.label),
                                    format!("變更預設應用程式 · {}", st.label),
                                    format!("Change Default App · {}", st.label),
                                )),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(tr_owned(
                                    lang,
                                    format!("当前默认：{}", st.current_friendly),
                                    format!("目前預設：{}", st.current_friendly),
                                    format!("Current default: {}", st.current_friendly),
                                )),
                        ),
                )
                .child(
                    div()
                        .mx_5()
                        .mt_3()
                        .px_3()
                        .py_2()
                        .rounded(cx.theme().radius)
                        .bg(cx.theme().primary.opacity(0.08))
                        .border_1()
                        .border_color(cx.theme().primary.opacity(0.28))
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(if !is_locked && is_file_ext {
                            tr(
                                lang,
                                "此扩展名未受系统 UserChoice 锁定，点击下方任意应用将直接在本软件内写入关联并立即生效。",
                                "此副檔名未受系統 UserChoice 鎖定，點擊下方任意應用程式將直接在本軟體內寫入關聯並立即生效。",
                                "This extension is unlocked — clicking any app below applies immediately inside RustWinSettings.",
                            )
                        } else if is_file_ext {
                            tr(
                                lang,
                                "点击下方应用将在本软件内写入微软官方 DefaultAssociations 策略（下次登录生效，不跳转系统设置）；如需当场生效可点击左下角「立即生效（文件属性）」。",
                                "點擊下方應用程式將在本軟體內寫入微軟官方 DefaultAssociations 原則（下次登入生效，不跳轉系統設定）；如需當場生效可點擊左下角「立即生效（檔案屬性）」。",
                                "Clicking an app saves an official DefaultAssociations policy in-app (applies at next sign-in, no Settings redirect); or use File Properties below for instant effect.",
                            )
                        } else {
                            tr(
                                lang,
                                "点击下方浏览器将在本软件内直接写入微软官方 DefaultAssociations 策略（下次登录生效，全程不跳转 Windows 默认设置）。",
                                "點擊下方瀏覽器將在本軟體內直接寫入微軟官方 DefaultAssociations 原則（下次登入生效，全程不跳轉 Windows 預設設定）。",
                                "Clicking a browser saves the official DefaultAssociations policy directly in-app (applies at next sign-in without opening Windows Settings).",
                            )
                        }),
                )
                .child(
                    div()
                        .relative()
                        .h(px(300.0))
                        .w_full()
                        .overflow_hidden()
                        .child(
                            v_flex()
                                .id("defapp-scroll")
                                .size_full()
                                .p_4()
                                .gap_1p5()
                                .overflow_y_scroll()
                                .track_scroll(&app.default_app_scroll)
                                .children(st.candidates.iter().enumerate().map(|(i, cand)| {
                                    let target = st.target.clone();
                                    let pid = cand.prog_id.clone();
                                    let is_cur = cand.display_name == st.current_friendly;
                                    h_flex()
                                        .id(SharedString::from(format!("defapp-cand-{}", i)))
                                        .w_full()
                                        .px_3p5()
                                        .py_2p5()
                                        .rounded(cx.theme().radius)
                                        .border_1()
                                        .border_color(if is_cur {
                                            cx.theme().primary
                                        } else {
                                            cx.theme().border
                                        })
                                        .bg(if is_cur {
                                            cx.theme().primary.opacity(0.10)
                                        } else {
                                            cx.theme().group_box
                                        })
                                        .items_center()
                                        .justify_between()
                                        .gap_2()
                                        .cursor_pointer()
                                        .hover(|h| h.border_color(cx.theme().primary))
                                        .capture_any_mouse_down(cx.listener(
                                            move |this, ev: &MouseDownEvent, window, cx| {
                                                if ev.button != MouseButton::Left {
                                                    return;
                                                }
                                                window.prevent_default();
                                                cx.stop_propagation();
                                                let t = target.clone();
                                                let p = pid.clone();
                                                this.default_app_modal = None;
                                                cx.notify();
                                                cx.spawn(async move |this, cx| {
                                                    let (res, assocs, managed) = cx
                                                        .background_executor()
                                                        .spawn(async move {
                                                            let r = pers_apps_full::apply_default_app_choice(&t, &p);
                                                            (
                                                                r,
                                                                native_pages::query_default_associations(),
                                                                pers_apps_full::query_managed_default_assocs(),
                                                            )
                                                        })
                                                        .await;
                                                    let _ = this.update(cx, |this, cx| {
                                                        this.default_assocs = assocs;
                                                        this.managed_default_assocs = managed;
                                                        match res {
                                                            Ok(m) => this.toast_ok(m, cx),
                                                            Err(e) => this.toast_err(format!("{}", e), cx),
                                                        }
                                                    });
                                                })
                                                .detach();
                                            },
                                        ))
                                        .child(
                                            v_flex()
                                                .flex_1()
                                                .min_w_0()
                                                .gap_0p5()
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .font_medium()
                                                        .text_color(cx.theme().foreground)
                                                        .truncate()
                                                        .child(cand.display_name.clone()),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(cx.theme().muted_foreground)
                                                        .truncate()
                                                        .child(cand.prog_id.clone()),
                                                ),
                                        )
                                        .when(is_cur, |r| {
                                            r.child(status_pill(
                                                tr(lang, "当前默认", "目前預設", "Current"),
                                                true,
                                                cx,
                                            ))
                                        })
                                }))
                                .when(st.candidates.is_empty(), |v| {
                                    v.child(
                                        div()
                                            .p_4()
                                            .text_xs()
                                            .text_color(cx.theme().muted_foreground)
                                            .child(tr(
                                                lang,
                                                "未枚举到已注册候选程序，可点击下方按钮通过文件属性设置关联。",
                                                "未列舉到已註冊候選程式，可點擊下方按鈕透過檔案屬性設定關聯。",
                                                "No registered handlers found; use File Properties below to set an association.",
                                            )),
                                    )
                                }),
                        )
                        .child(Scrollbar::vertical(&app.default_app_scroll)),
                )
                .child(
                    h_flex()
                        .px_5()
                        .py_3p5()
                        .border_t_1()
                        .border_color(cx.theme().border)
                        .justify_between()
                        .gap_2()
                        .child(
                            h_flex()
                                .gap_2()
                                .when(is_file_ext, |row| {
                                    let tp = target_props.clone();
                                    row.child(subtle_action_button(
                                        "defapp-file-props",
                                        tr(lang, "立即生效（文件属性）", "立即生效（檔案屬性）", "Apply Now (Properties)"),
                                        Some(IconName::Settings),
                                        cx,
                                        cx.listener(move |this, _, _, cx| {
                                            let ext = tp.clone();
                                            this.default_app_modal = None;
                                            cx.notify();
                                            if let Err(e) = pers_apps_full::open_file_properties_for_ext(&ext) {
                                                this.toast_err(format!("{}", e), cx);
                                            }
                                        }),
                                    ))
                                })
                                .child(subtle_action_button(
                                    "defapp-sys-openwith",
                                    tr(lang, "系统默认应用（可选）", "系統預設應用程式（選用）", "System Defaults (Optional)"),
                                    Some(IconName::ExternalLink),
                                    cx,
                                    cx.listener(move |this, _, _, cx| {
                                        let t = target_open.clone();
                                        this.default_app_modal = None;
                                        cx.notify();
                                        cx.spawn(async move |this, cx| {
                                            let (res, assocs) = cx
                                                .background_executor()
                                                .spawn(async move {
                                                    let r = pers_apps_full::open_default_app_chooser(&t);
                                                    (r, native_pages::query_default_associations())
                                                })
                                                .await;
                                            let _ = this.update(cx, |this, cx| {
                                                this.default_assocs = assocs;
                                                if let Err(e) = res {
                                                    this.toast_err(format!("{}", e), cx);
                                                } else {
                                                    cx.notify();
                                                }
                                            });
                                        })
                                        .detach();
                                    }),
                                )),
                        )
                        .child(subtle_action_button(
                            "defapp-close",
                            tr(lang, "关闭", "關閉", "Close"),
                            None,
                            cx,
                            cx.listener(|this, _, _, cx| {
                                this.default_app_modal = None;
                                cx.notify();
                            }),
                        )),
                ),
        )
        .into_any_element()
}
