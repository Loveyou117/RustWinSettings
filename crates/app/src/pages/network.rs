use crate::app::SettingsApp;
use crate::ui::{card, page_header, section_title, setting_row, status_pill, switch_row};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::{ActiveTheme, Sizable as _, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_win_api::{DnsPreset, network, network_ext, wifi};

pub fn render(
    app: &mut SettingsApp,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let mut wifi_card = card(cx);
    let wlen = app.wifi_networks.len().min(10);
    for (i, net) in app.wifi_networks.iter().take(10).enumerate() {
        let ssid_c = net.ssid.clone();
        let ssid_f = net.ssid.clone();
        let is_conn = net.connected;
        wifi_card = wifi_card.child(setting_row(
            net.ssid.clone(),
            format!(
                "信号 {}% · {}",
                net.signal_quality,
                if net.secured { "WPA 加密" } else { "开放网络" }
            ),
            h_flex()
                .gap_1p5()
                .child(status_pill(
                    if is_conn {
                        "已连接".into()
                    } else {
                        format!("{}%", net.signal_quality)
                    },
                    is_conn,
                    cx,
                ))
                .child(if is_conn {
                    Button::new(SharedString::from(format!("wf-disc-{}", i)))
                        .secondary()
                        .xsmall()
                        .label("断开")
                        .on_click(cx.listener(|this, _, _, cx| {
                            cx.spawn(async move |this, cx| {
                                let res = cx
                                    .background_executor()
                                    .spawn(async { network_ext::disconnect_wifi() })
                                    .await;
                                let nets = wifi::query_wifi_networks();
                                let _ = this.update(cx, |this, cx| {
                                    this.wifi_networks = nets;
                                    match res {
                                        Ok(m) => this.toast_ok(m, cx),
                                        Err(e) => this.toast_err(format!("{}", e), cx),
                                    }
                                });
                            })
                            .detach();
                        }))
                } else {
                    Button::new(SharedString::from(format!("wf-conn-{}", i)))
                        .primary()
                        .xsmall()
                        .label("连接")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let pwd = this.wifi_pwd_input.read(cx).value().to_string();
                            let ssid = ssid_c.clone();
                            cx.spawn(async move |this, cx| {
                                let res = cx
                                    .background_executor()
                                    .spawn(async move {
                                        network_ext::connect_wifi_network(
                                            &ssid,
                                            if pwd.is_empty() { None } else { Some(&pwd) },
                                        )
                                    })
                                    .await;
                                let nets = wifi::query_wifi_networks();
                                let _ = this.update(cx, |this, cx| {
                                    this.wifi_networks = nets;
                                    match res {
                                        Ok(m) => this.toast_ok(m, cx),
                                        Err(e) => this.toast_err(format!("{}", e), cx),
                                    }
                                });
                            })
                            .detach();
                        }))
                })
                .child(
                    Button::new(SharedString::from(format!("wf-fgt-{}", i)))
                        .ghost()
                        .xsmall()
                        .label("忘记")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let ssid = ssid_f.clone();
                            cx.spawn(async move |this, cx| {
                                let res = cx
                                    .background_executor()
                                    .spawn(async move { network_ext::forget_wifi_profile(&ssid) })
                                    .await;
                                let _ = this.update(cx, |this, cx| match res {
                                    Ok(m) => this.toast_ok(m, cx),
                                    Err(e) => this.toast_err(format!("{}", e), cx),
                                });
                            })
                            .detach();
                        })),
                ),
            i + 1 == wlen,
            cx,
        ));
    }
    if wlen == 0 {
        wifi_card = wifi_card.child(setting_row(
            "未扫描到附近 Wi-Fi（有线以太网或无线网卡未启用）",
            "如使用无线网卡可点击右上角「扫描 Wi-Fi」刷新列表",
            div(),
            true,
            cx,
        ));
    }

    let mut vpn_card = card(cx);
    let vlen = app.vpn_entries.len();
    for (i, v) in app.vpn_entries.iter().enumerate() {
        let nc = v.name.clone();
        let nd = v.name.clone();
        vpn_card = vpn_card.child(setting_row(
            v.name.clone(),
            if v.server.is_empty() {
                "系统 RAS VPN 配置".into()
            } else {
                format!("服务器：{}", v.server)
            },
            h_flex()
                .gap_1p5()
                .child(
                    Button::new(SharedString::from(format!("vpn-c-{}", i)))
                        .primary()
                        .xsmall()
                        .label("连接")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let n = nc.clone();
                            cx.spawn(async move |this, cx| {
                                let res = cx
                                    .background_executor()
                                    .spawn(async move { network_ext::connect_vpn(&n) })
                                    .await;
                                let _ = this.update(cx, |this, cx| match res {
                                    Ok(m) => this.toast_ok(m, cx),
                                    Err(e) => this.toast_err(format!("{}", e), cx),
                                });
                            })
                            .detach();
                        })),
                )
                .child(
                    Button::new(SharedString::from(format!("vpn-d-{}", i)))
                        .secondary()
                        .xsmall()
                        .label("断开")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let n = nd.clone();
                            cx.spawn(async move |this, cx| {
                                let res = cx
                                    .background_executor()
                                    .spawn(async move { network_ext::disconnect_vpn(&n) })
                                    .await;
                                let _ = this.update(cx, |this, cx| match res {
                                    Ok(m) => this.toast_ok(m, cx),
                                    Err(e) => this.toast_err(format!("{}", e), cx),
                                });
                            })
                            .detach();
                        })),
                ),
            i + 1 == vlen,
            cx,
        ));
    }
    if vlen == 0 {
        vpn_card = vpn_card.child(setting_row(
            "暂无系统内置 RAS VPN 配置",
            "如使用代理客户端请通过上方「系统代理」进行一键开关",
            div(),
            true,
            cx,
        ));
    }

    let mut adapters_card = card(cx);
    let len = app.network.adapters.len();
    for (i, a) in app.network.adapters.iter().enumerate() {
        let name_for_dns = a.name.clone();
        let dns_btn = |preset: DnsPreset, id_suffix: &'static str, cx: &mut Context<SettingsApp>| {
            let n = name_for_dns.clone();
            Button::new(SharedString::from(format!("dns-{}-{}", i, id_suffix)))
                .ghost()
                .xsmall()
                .label(preset.label())
                .on_click(cx.listener(move |this, _, _, cx| {
                    let n = n.clone();
                    cx.spawn(async move |this, cx| {
                        let res = cx
                            .background_executor()
                            .spawn(async move { network::apply_dns_preset(&n, preset) })
                            .await;
                        let _ = this.update(cx, |this, cx| match res {
                            Ok(()) => this.toast_ok(format!("DNS 已切换为 {}", preset.label()), cx),
                            Err(e) => this.toast_err(format!("{}", e), cx),
                        });
                    })
                    .detach();
                }))
        };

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
                        v_flex()
                            .gap_0p5()
                            .child(
                                div()
                                    .text_sm()
                                    .font_medium()
                                    .text_color(cx.theme().foreground)
                                    .child(format!(
                                        "{} {}",
                                        a.name,
                                        if a.is_wifi { "(Wi-Fi)" } else { "(以太网/虚拟)" }
                                    )),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(format!("{} · IPv4: {} · MAC: {}", a.description, a.ipv4, a.mac)),
                            ),
                    )
                    .child(status_pill(
                        if a.connected { "已连接" } else { "未连接" },
                        a.connected,
                        cx,
                    )),
            )
            .when(a.connected, |el| {
                el.child(
                    h_flex()
                        .gap_1()
                        .items_center()
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .mr_1()
                                .child("一键 DNS："),
                        )
                        .child(dns_btn(DnsPreset::Dhcp, "dhcp", cx))
                        .child(dns_btn(DnsPreset::AliDns, "ali", cx))
                        .child(dns_btn(DnsPreset::Cloudflare, "cf", cx))
                        .child(dns_btn(DnsPreset::Google, "gg", cx)),
                )
            });

        adapters_card = adapters_card.child(row);
    }

    v_flex()
        .w_full()
        .child(page_header(
            "网络和 Internet",
            "全原生管理 Wi-Fi 扫描连接、VPN 拨号、WinINet 系统代理与网卡 DNS",
            Some(
                h_flex()
                    .gap_2()
                    .child(
                        Button::new("net-rescan-wifi")
                            .secondary()
                            .small()
                            .icon(IconName::Wifi)
                            .label("扫描 Wi-Fi")
                            .on_click(cx.listener(|this, _, _, cx| {
                                cx.spawn(async move |this, cx| {
                                    let nets = cx
                                        .background_executor()
                                        .spawn(async { wifi::query_wifi_networks() })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        let c = nets.len();
                                        this.wifi_networks = nets;
                                        this.toast_ok(format!("已刷新附近 {} 个 Wi-Fi 网络", c), cx);
                                    });
                                })
                                .detach();
                            })),
                    )
                    .child(
                        Button::new("net-flush-dns")
                            .secondary()
                            .small()
                            .icon(IconName::RefreshCw)
                            .label("刷新 DNS 缓存")
                            .on_click(cx.listener(|this, _, _, cx| match wifi::flush_dns_cache() {
                                Ok(msg) => this.toast_ok(msg, cx),
                                Err(e) => this.toast_err(format!("{}", e), cx),
                            })),
                    )
                    .into_any_element(),
            ),
            cx,
        ))
        .child(section_title("代理（WinINet 即时刷新）", cx))
        .child(
            card(cx)
                .child(switch_row(
                    "net-proxy-sw",
                    "使用系统代理服务器 (ProxyEnable)",
                    "立即切换 Windows 全局 HTTP/HTTPS 代理",
                    app.network.proxy_enabled,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let v = *checked;
                        let srv = this.proxy_input.read(cx).value().to_string();
                        this.network.proxy_enabled = v;
                        this.network.proxy_server = srv.clone();
                        cx.background_executor()
                            .spawn(async move {
                                let _ = network::set_system_proxy(
                                    v,
                                    if srv.is_empty() { None } else { Some(&srv) },
                                );
                            })
                            .detach();
                        this.toast_ok(if v { "已开启系统代理" } else { "已关闭系统代理" }, cx);
                    }),
                ))
                .child(setting_row(
                    "代理服务器地址",
                    "格式：IP:端口（例如 127.0.0.1:10090）",
                    h_flex()
                        .gap_2()
                        .child(div().w(px(230.0)).child(Input::new(&app.proxy_input).small()))
                        .child(
                            Button::new("net-proxy-save")
                                .primary()
                                .small()
                                .label("保存应用")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    let srv = this.proxy_input.read(cx).value().to_string();
                                    let en = this.network.proxy_enabled;
                                    this.network.proxy_server = srv.clone();
                                    cx.background_executor()
                                        .spawn(async move {
                                            let _ = network::set_system_proxy(en, Some(&srv));
                                        })
                                        .detach();
                                    this.toast_ok("已保存代理服务器地址", cx);
                                })),
                        ),
                    true,
                    cx,
                )),
        )
        .child(section_title("Wi-Fi（原生扫描、连接与忘记配置）", cx))
        .child(
            card(cx)
                .child(setting_row(
                    "新 Wi-Fi 连接密码（可选）",
                    "连接未保存的加密无线网前在此输入密码，再点击下方对应 Wi-Fi 的「连接」",
                    div().w(px(260.0)).child(Input::new(&app.wifi_pwd_input).small()),
                    true,
                    cx,
                )),
        )
        .child(div().mt_2().child(wifi_card))
        .child(section_title("VPN 连接 (RAS)", cx))
        .child(vpn_card)
        .child(section_title("网络适配器与一键 DNS", cx))
        .child(adapters_card)
        .into_any_element()
}
