use crate::app::SettingsApp;
use crate::ui::{
    INPUT_W, card, danger_action_button, loading_box, page_header, primary_action_button,
    section_title, setting_row, status_pill, styled_input, subtle_action_button, switch_row,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rws_core::{
    NavPage, tr, tr_owned, validate_hotspot_ssid, validate_proxy_server, validate_wifi_password,
};
use rws_shell_suite::process::format_bytes;
use rws_win_api::{DnsPreset, net_dev_full, network, network_ext, wifi};

pub fn render(
    app: &mut SettingsApp,
    _window: &mut Window,
    cx: &mut Context<SettingsApp>,
) -> AnyElement {
    let lang = app.lang();
    let wifi_section = if !app.wifi_loaded {
        loading_box(
            tr(lang, "正在扫描可用 Wi-Fi 网络", "正在掃描可用 Wi-Fi 網路", "Scanning Wi-Fi Networks"),
            tr(lang, "读取无线网络与 VPN 配置...", "正在讀取無線網路與 VPN 設定...", "Reading wireless networks and VPN profiles..."),
            cx,
        )
    } else {
        let mut wifi_card = card(cx);
        let wlen = app.wifi_networks.len().min(10);
        for (i, net) in app.wifi_networks.iter().take(10).enumerate() {
            let ssid_c = net.ssid.clone();
            let ssid_f = net.ssid.clone();
            let is_conn = net.connected;
            wifi_card = wifi_card.child(setting_row(
                net.ssid.clone(),
                tr_owned(
                    lang,
                    format!("信号强度 {}% · {}", net.signal_quality, if net.secured { "已加密" } else { "开放网络" }),
                    format!("訊號強度 {}% · {}", net.signal_quality, if net.secured { "已加密" } else { "開放網路" }),
                    format!("Signal {}% · {}", net.signal_quality, if net.secured { "Secured" } else { "Open" }),
                ),
                h_flex()
                    .gap_1p5()
                    .child(status_pill(
                        if is_conn {
                            tr(lang, "已连接", "已連線", "Connected").into()
                        } else {
                            format!("{}%", net.signal_quality)
                        },
                        is_conn,
                        cx,
                    ))
                    .child(if is_conn {
                        subtle_action_button(
                            SharedString::from(format!("wf-disc-{}", i)),
                            tr(lang, "断开", "中斷", "Disconnect"),
                            None,
                            cx,
                            cx.listener(|_this, _, _, cx| {
                                cx.spawn(async move |this, cx| {
                                    let (res, nets) = cx
                                        .background_executor()
                                        .spawn(async {
                                            let r = network_ext::disconnect_wifi();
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
                        )
                    } else {
                        primary_action_button(
                            SharedString::from(format!("wf-conn-{}", i)),
                            tr(lang, "连接", "連線", "Connect"),
                            None,
                            cx,
                            cx.listener(move |this, _, _, cx| {
                                let pwd = this.wifi_pwd_input.read(cx).value().to_string();
                                if let Err(msg) = validate_wifi_password(&pwd) {
                                    this.toast_err(msg, cx);
                                    return;
                                }
                                let ssid = ssid_c.clone();
                                cx.spawn(async move |this, cx| {
                                    let (res, nets) = cx
                                        .background_executor()
                                        .spawn(async move {
                                            let r = network_ext::connect_wifi_network(
                                                &ssid,
                                                if pwd.is_empty() { None } else { Some(&pwd) },
                                            );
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
                        )
                    })
                    .child(danger_action_button(
                        SharedString::from(format!("wf-fgt-{}", i)),
                        tr(lang, "忘记", "忘記", "Forget"),
                        None,
                        cx,
                        cx.listener(move |_this, _, _, cx| {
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
                        }),
                    )),
                i + 1 == wlen,
                cx,
            ));
        }
        if wlen == 0 {
            wifi_card = wifi_card.child(setting_row(
                tr(lang, "未发现可用 Wi-Fi 网络", "找不到可用的 Wi-Fi 網路", "No Wi-Fi networks found"),
                tr(lang, "当前可能正在使用有线连接，或无线网卡尚未启用", "目前可能正使用有線連線，或無線網卡尚未啟用", "You may be using Ethernet, or the Wi-Fi adapter is off"),
                div(),
                true,
                cx,
            ));
        }
        wifi_card
    };

    let mut vpn_card = card(cx);
    let vlen = app.vpn_entries.len();
    for (i, v) in app.vpn_entries.iter().enumerate() {
        let nc = v.name.clone();
        let nd = v.name.clone();
        vpn_card = vpn_card.child(setting_row(
            v.name.clone(),
            if v.server.is_empty() {
                tr(lang, "系统 VPN 配置", "系統 VPN 設定", "Windows VPN profile").into()
            } else {
                tr_owned(
                    lang,
                    format!("服务器：{}", v.server),
                    format!("伺服器：{}", v.server),
                    format!("Server: {}", v.server),
                )
            },
            h_flex()
                .gap_1p5()
                .child(primary_action_button(
                    SharedString::from(format!("vpn-c-{}", i)),
                    tr(lang, "连接", "連線", "Connect"),
                    None,
                    cx,
                    cx.listener(move |_this, _, _, cx| {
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
                    }),
                ))
                .child(subtle_action_button(
                    SharedString::from(format!("vpn-d-{}", i)),
                    tr(lang, "断开", "中斷", "Disconnect"),
                    None,
                    cx,
                    cx.listener(move |_this, _, _, cx| {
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
                    }),
                )),
            i + 1 == vlen,
            cx,
        ));
    }
    if vlen == 0 {
        vpn_card = vpn_card.child(setting_row(
            tr(lang, "暂无已配置的 VPN 连接", "尚無已設定的 VPN 連線", "No VPN connections configured"),
            tr(lang, "若使用第三方代理客户端，可通过上方系统代理进行开关控制", "若使用第三方 Proxy 用戶端，可透過上方系統 Proxy 開關控制", "If using a third-party proxy client, toggle System Proxy above"),
            div(),
            true,
            cx,
        ));
    }

    let mut adapters_card = card(cx);
    let len = app.network.adapters.len();
    for (i, a) in app.network.adapters.iter().enumerate() {
        let name_for_dns = a.name.clone();
        let name_for_ip = a.name.clone();
        let cur_ipv4 = a.ipv4.clone();
        let dns_btn = |preset: DnsPreset, id_suffix: &'static str, cx: &mut Context<SettingsApp>| {
            let n = name_for_dns.clone();
            let lbl = match preset {
                DnsPreset::Dhcp => tr(lang, "自动 (DHCP)", "自動 (DHCP)", "Auto (DHCP)"),
                DnsPreset::AliDns => tr(lang, "阿里 DNS", "阿里 DNS", "AliDNS"),
                DnsPreset::Cloudflare => "Cloudflare",
                DnsPreset::Google => "Google DNS",
            };
            subtle_action_button(
                SharedString::from(format!("dns-{}-{}", i, id_suffix)),
                lbl,
                None,
                cx,
                cx.listener(move |_this, _, _, cx| {
                    let n = n.clone();
                    cx.spawn(async move |this, cx| {
                        let res = cx
                            .background_executor()
                            .spawn(async move { network::apply_dns_preset(&n, preset) })
                            .await;
                        let _ = this.update(cx, |this, cx| {
                            let l = this.lang();
                            match res {
                                Ok(()) => this.toast_ok(
                                    tr_owned(
                                        l,
                                        format!("DNS 已切换为 {}", lbl),
                                        format!("DNS 已切換為 {}", lbl),
                                        format!("DNS switched to {}", lbl),
                                    ),
                                    cx,
                                ),
                                Err(e) => this.toast_err(format!("{}", e), cx),
                            }
                        });
                    })
                    .detach();
                }),
            )
        };

        let kind_lbl = if a.is_wifi {
            "Wi-Fi"
        } else {
            tr(lang, "以太网", "乙太網路", "Ethernet")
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
                                    .child(format!("{} ({})", a.name, kind_lbl)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(format!(
                                        "{} · IPv4: {} · MAC: {}",
                                        a.description,
                                        if a.ipv4 == "未分配 IPv4" || a.ipv4.is_empty() {
                                            tr(lang, "未分配 IPv4", "未指派 IPv4", "No IPv4 assigned")
                                        } else {
                                            a.ipv4.as_str()
                                        },
                                        a.mac
                                    )),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(subtle_action_button(
                                SharedString::from(format!("net-ip-cfg-{}", i)),
                                tr(lang, "配置 IPv4", "設定 IPv4", "Configure IPv4"),
                                None,
                                cx,
                                cx.listener(move |this, _, window, cx| {
                                    this.static_ip_adapter = Some(name_for_ip.clone());
                                    let ip_prefill = if cur_ipv4.contains('.') && !cur_ipv4.contains(' ') {
                                        cur_ipv4.clone()
                                    } else {
                                        String::new()
                                    };
                                    this.static_ip_input.update(cx, |inp, cx| {
                                        inp.set_value(ip_prefill, window, cx);
                                    });
                                    this.static_mask_input.update(cx, |inp, cx| {
                                        inp.set_value("255.255.255.0".to_string(), window, cx);
                                    });
                                    this.static_gw_input.update(cx, |inp, cx| {
                                        inp.set_value(String::new(), window, cx);
                                    });
                                    cx.notify();
                                }),
                            ))
                            .child(status_pill(
                                if a.connected {
                                    tr(lang, "已连接", "已連線", "Connected")
                                } else {
                                    tr(lang, "未连接", "未連線", "Disconnected")
                                },
                                a.connected,
                                cx,
                            )),
                    ),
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
                                .child(tr(lang, "DNS 设置：", "DNS 設定：", "DNS:")),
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
            NavPage::NetworkAndInternet.title_loc(lang),
            NavPage::NetworkAndInternet.subtitle_loc(lang),
            Some(
                h_flex()
                    .gap_2()
                    .child(subtle_action_button(
                        "net-rescan-wifi",
                        tr(lang, "扫描 Wi-Fi", "掃描 Wi-Fi", "Scan Wi-Fi"),
                        Some(IconName::Wifi),
                        cx,
                        cx.listener(|_this, _, _, cx| {
                            cx.spawn(async move |this, cx| {
                                let nets = cx
                                    .background_executor()
                                    .spawn(async { wifi::query_wifi_networks() })
                                    .await;
                                let _ = this.update(cx, |this, cx| {
                                    let l = this.lang();
                                    let c = nets.len();
                                    this.wifi_networks = nets;
                                    this.toast_ok(
                                        tr_owned(
                                            l,
                                            format!("已刷新 {} 个可用 Wi-Fi 网络", c),
                                            format!("已重新整理 {} 個可用 Wi-Fi 網路", c),
                                            format!("Found {} available Wi-Fi network(s)", c),
                                        ),
                                        cx,
                                    );
                                });
                            })
                            .detach();
                        }),
                    ))
                    .child(subtle_action_button(
                        "net-flush-dns",
                        tr(lang, "刷新 DNS 缓存", "清除 DNS 快取", "Flush DNS"),
                        Some(IconName::RefreshCw),
                        cx,
                        cx.listener(|_this, _, _, cx| {
                            cx.spawn(async move |this, cx| {
                                let res = cx
                                    .background_executor()
                                    .spawn(async { wifi::flush_dns_cache() })
                                    .await;
                                let _ = this.update(cx, |this, cx| match res {
                                    Ok(msg) => this.toast_ok(msg, cx),
                                    Err(e) => this.toast_err(format!("{}", e), cx),
                                });
                            })
                            .detach();
                        }),
                    ))
                    .into_any_element(),
            ),
            cx,
        ))
        .child(section_title(tr(lang, "飞行模式与移动热点", "飛航模式與行動熱點", "Airplane Mode & Mobile Hotspot"), cx))
        .child(
            card(cx)
                .child(switch_row(
                    "net-airplane-sw",
                    tr(lang, "飞行模式", "飛航模式", "Airplane mode"),
                    tr(
                        lang,
                        "一键停止或恢复所有无线通信（Wi-Fi、蓝牙与移动宽带）",
                        "一鍵停用或恢復所有無線通訊（Wi-Fi、藍牙與行動寬頻）",
                        "Stop or restore all wireless communications (Wi-Fi, Bluetooth, cellular)",
                    ),
                    app.network_extras.airplane_mode,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let en = *checked;
                        this.network_extras.airplane_mode = en;
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move { net_dev_full::set_airplane_mode(en) })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                match res {
                                    Ok(()) => this.toast_ok(
                                        if en {
                                            tr(l, "已开启飞行模式", "已開啟飛航模式", "Airplane mode turned on")
                                        } else {
                                            tr(l, "已关闭飞行模式", "已關閉飛航模式", "Airplane mode turned off")
                                        },
                                        cx,
                                    ),
                                    Err(e) => {
                                        this.network_extras.airplane_mode = !en;
                                        this.toast_err(format!("{}", e), cx);
                                    }
                                }
                            });
                        })
                        .detach();
                    }),
                ))
                .child(switch_row(
                    "net-hotspot-sw",
                    tr(lang, "移动热点", "行動熱點", "Mobile hotspot"),
                    tr(
                        lang,
                        "将当前计算机的互联网连接通过无线热点共享给其他设备",
                        "將目前電腦的網際網路連線透過無線熱點分享給其他裝置",
                        "Share this PC's internet connection with other devices over Wi-Fi",
                    ),
                    app.network_extras.hotspot_enabled,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let en = *checked;
                        let ssid = this.hotspot_ssid_input.read(cx).value().to_string();
                        let pwd = this.hotspot_pwd_input.read(cx).value().to_string();
                        if en && !ssid.trim().is_empty() {
                            if let Err(msg) = validate_hotspot_ssid(&ssid) {
                                this.toast_err(msg, cx);
                                return;
                            }
                        }
                        if en && !pwd.is_empty() {
                            if let Err(msg) = validate_wifi_password(&pwd) {
                                this.toast_err(msg, cx);
                                return;
                            }
                        }
                        this.network_extras.hotspot_enabled = en;
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move {
                                    net_dev_full::set_mobile_hotspot(
                                        en,
                                        if ssid.trim().is_empty() { None } else { Some(&ssid) },
                                        if pwd.is_empty() { None } else { Some(&pwd) },
                                    )
                                })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                match res {
                                    Ok(()) => this.toast_ok(
                                        if en {
                                            tr(l, "移动热点已开启", "行動熱點已開啟", "Mobile hotspot enabled")
                                        } else {
                                            tr(l, "移动热点已关闭", "行動熱點已關閉", "Mobile hotspot disabled")
                                        },
                                        cx,
                                    ),
                                    Err(e) => {
                                        this.network_extras.hotspot_enabled = !en;
                                        this.toast_err(format!("{}", e), cx);
                                    }
                                }
                            });
                        })
                        .detach();
                    }),
                ))
                .child(setting_row(
                    tr(lang, "热点名称与密码", "熱點名稱與密碼", "Hotspot network name & password"),
                    tr(
                        lang,
                        "设置 SSID（最多 32 字符）与 8–63 位共享密码后点击保存并生效",
                        "設定 SSID（最多 32 字元）與 8–63 位共用密碼後點擊儲存並生效",
                        "Set SSID (max 32 chars) and 8–63 char password, then apply",
                    ),
                    {
                        let s_val = app.hotspot_ssid_input.read(cx).value().to_string();
                        let p_val = app.hotspot_pwd_input.read(cx).value().to_string();
                        let s_bad = !s_val.trim().is_empty() && validate_hotspot_ssid(&s_val).is_err();
                        let p_bad = !p_val.is_empty() && validate_wifi_password(&p_val).is_err();
                        h_flex()
                            .items_center()
                            .gap_2()
                            .child(styled_input(&app.hotspot_ssid_input, Some(150.0), None, s_bad, cx))
                            .child(styled_input(&app.hotspot_pwd_input, Some(150.0), Some(IconName::Lock), p_bad, cx))
                            .child(primary_action_button(
                                "net-hotspot-save",
                                tr(lang, "保存配置", "儲存設定", "Save"),
                                None,
                                cx,
                                cx.listener(|this, _, _, cx| {
                                    let ssid = this.hotspot_ssid_input.read(cx).value().to_string();
                                    let pwd = this.hotspot_pwd_input.read(cx).value().to_string();
                                    if let Err(msg) = validate_hotspot_ssid(&ssid) {
                                        this.toast_err(msg, cx);
                                        return;
                                    }
                                    if pwd.len() < 8 {
                                        let l = this.lang();
                                        this.toast_err(
                                            tr(l, "热点密码至少需要 8 位字符", "熱點密碼至少需要 8 個字元", "Hotspot password must be at least 8 characters"),
                                            cx,
                                        );
                                        return;
                                    }
                                    if let Err(msg) = validate_wifi_password(&pwd) {
                                        this.toast_err(msg, cx);
                                        return;
                                    }
                                    let en = this.network_extras.hotspot_enabled;
                                    cx.spawn(async move |this, cx| {
                                        let res = cx
                                            .background_executor()
                                            .spawn(async move {
                                                net_dev_full::set_mobile_hotspot(en, Some(&ssid), Some(&pwd))
                                            })
                                            .await;
                                        let _ = this.update(cx, |this, cx| {
                                            let l = this.lang();
                                            match res {
                                                Ok(()) => this.toast_ok(
                                                    tr(l, "移动热点配置已保存", "行動熱點設定已儲存", "Mobile hotspot settings saved"),
                                                    cx,
                                                ),
                                                Err(e) => this.toast_err(format!("{}", e), cx),
                                            }
                                        });
                                    })
                                    .detach();
                                }),
                            ))
                    },
                    true,
                    cx,
                )),
        )
        .child(section_title(tr(lang, "代理", "Proxy", "Proxy"), cx))
        .child(
            card(cx)
                .child(switch_row(
                    "net-proxy-sw",
                    tr(lang, "使用代理服务器", "使用 Proxy 伺服器", "Use a proxy server"),
                    tr(lang, "启用或停用 Windows 全局 HTTP / HTTPS 代理", "啟用或停用 Windows 全域 HTTP / HTTPS Proxy", "Enable or disable the Windows global HTTP/HTTPS proxy"),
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
                        let l = this.lang();
                        this.toast_ok(
                            if v {
                                tr(l, "已开启系统代理", "已開啟系統 Proxy", "System proxy enabled")
                            } else {
                                tr(l, "已关闭系统代理", "已關閉系統 Proxy", "System proxy disabled")
                            },
                            cx,
                        );
                    }),
                ))
                .child(setting_row(
                    tr(lang, "代理服务器地址", "Proxy 伺服器位址", "Proxy server address"),
                    tr(lang, "格式为 IP:端口（例如 127.0.0.1:10090，端口范围 1–65535）", "格式為 IP:連接埠（例如 127.0.0.1:10090，連接埠 1–65535）", "Format: IP:Port (e.g. 127.0.0.1:10090, port 1–65535)"),
                    {
                        let p_val = app.proxy_input.read(cx).value().to_string();
                        let p_bad = !p_val.trim().is_empty() && validate_proxy_server(&p_val).is_err();
                        h_flex()
                            .items_center()
                            .gap_2()
                            .child(styled_input(&app.proxy_input, Some(INPUT_W), None, p_bad, cx))
                            .child(primary_action_button(
                                "net-proxy-save",
                                tr(lang, "保存", "儲存", "Save"),
                                None,
                                cx,
                                cx.listener(|this, _, _, cx| {
                                    let srv = this.proxy_input.read(cx).value().to_string();
                                    if let Err(msg) = validate_proxy_server(&srv) {
                                        this.toast_err(msg, cx);
                                        return;
                                    }
                                    let en = this.network.proxy_enabled;
                                    let trimmed = srv.trim().to_string();
                                    this.network.proxy_server = trimmed.clone();
                                    cx.background_executor()
                                        .spawn(async move {
                                            let _ = network::set_system_proxy(en, Some(&trimmed));
                                        })
                                        .detach();
                                    let l = this.lang();
                                    this.toast_ok(
                                        tr(l, "已保存代理服务器地址", "已儲存 Proxy 伺服器位址", "Proxy server address saved"),
                                        cx,
                                    );
                                }),
                            ))
                    },
                    true,
                    cx,
                )),
        )
        .child(section_title(tr(lang, "Wi-Fi 网络", "Wi-Fi 網路", "Wi-Fi Networks"), cx))
        .child(
            card(cx).child(setting_row(
                tr(lang, "网络连接密码", "網路連線密碼", "Wi-Fi network password"),
                tr(lang, "连接未保存的加密无线网络前可先填写 8–63 位密码，已保存网络可留空", "連線未儲存的加密無線網路前可先填寫 8–63 位密碼，已儲存網路可留空", "Enter 8–63 char password for new secured networks (blank for saved)"),
                {
                    let wp = app.wifi_pwd_input.read(cx).value().to_string();
                    let wp_bad = !wp.is_empty() && validate_wifi_password(&wp).is_err();
                    styled_input(&app.wifi_pwd_input, Some(INPUT_W), Some(IconName::Lock), wp_bad, cx)
                },
                true,
                cx,
            )),
        )
        .child(div().mt_2().child(wifi_section))
        .child(section_title(tr(lang, "VPN 连接", "VPN 連線", "VPN Connections"), cx))
        .child(vpn_card)
        .child(section_title(tr(lang, "网络适配器与 DNS", "網路介面卡與 DNS", "Network Adapters & DNS"), cx))
        .child(adapters_card)
        .child(section_title(tr(lang, "数据使用量与高级网络设置", "資料使用量與進階網路設定", "Data Usage & Advanced Network"), cx))
        .child(
            card(cx)
                .child(setting_row(
                    tr(lang, "本次开机网络数据统计", "本次開機網路資料統計", "Session network data usage"),
                    tr_owned(
                        lang,
                        format!(
                            "已接收：{} · 已发送：{}",
                            format_bytes(app.network_extras.total_rx_bytes),
                            format_bytes(app.network_extras.total_tx_bytes)
                        ),
                        format!(
                            "已接收：{} · 已傳送：{}",
                            format_bytes(app.network_extras.total_rx_bytes),
                            format_bytes(app.network_extras.total_tx_bytes)
                        ),
                        format!(
                            "Received: {} · Sent: {}",
                            format_bytes(app.network_extras.total_rx_bytes),
                            format_bytes(app.network_extras.total_tx_bytes)
                        ),
                    ),
                    subtle_action_button(
                        "net-refresh-usage",
                        tr(lang, "刷新流量", "重新整理流量", "Refresh"),
                        Some(IconName::RefreshCw),
                        cx,
                        cx.listener(|_this, _, _, cx| {
                            cx.spawn(async move |this, cx| {
                                let (rx, tx) = cx
                                    .background_executor()
                                    .spawn(async { net_dev_full::query_network_data_usage() })
                                    .await;
                                let _ = this.update(cx, |this, cx| {
                                    this.network_extras.total_rx_bytes = rx;
                                    this.network_extras.total_tx_bytes = tx;
                                    cx.notify();
                                });
                            })
                            .detach();
                        }),
                    ),
                    false,
                    cx,
                ))
                .child(switch_row(
                    "net-metered-sw",
                    tr(lang, "设为按流量计费的连接", "設為計量付費連線", "Metered connection"),
                    tr(
                        lang,
                        "开启后将限制 Windows 更新和部分后台应用的流量消耗",
                        "開啟後將限制 Windows Update 與部分背景應用程式的流量消耗",
                        "Limit background data usage for Windows Update and apps",
                    ),
                    app.network_extras.metered_enabled,
                    false,
                    cx,
                    cx.listener(|this, checked: &bool, _, cx| {
                        let en = *checked;
                        this.network_extras.metered_enabled = en;
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move { net_dev_full::set_metered_connection(en) })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                let l = this.lang();
                                match res {
                                    Ok(()) => this.toast_ok(
                                        if en {
                                            tr(l, "已设为按流量计费连接", "已設為計量付費連線", "Metered connection enabled")
                                        } else {
                                            tr(l, "已关闭按流量计费限制", "已關閉計量付費限制", "Metered connection disabled")
                                        },
                                        cx,
                                    ),
                                    Err(e) => {
                                        this.network_extras.metered_enabled = !en;
                                        this.toast_err(format!("{}", e), cx);
                                    }
                                }
                            });
                        })
                        .detach();
                    }),
                ))
                .child(setting_row(
                    tr(lang, "网络重置", "網路重設", "Network reset"),
                    tr(
                        lang,
                        "重置 Winsock 目录与 TCP/IP 协议栈并清空 DNS 缓存，排查无法联网故障",
                        "重設 Winsock 目錄與 TCP/IP 通訊協定堆疊並清除 DNS 快取，排查斷網問題",
                        "Reset Winsock catalog & TCP/IP stack and flush DNS cache",
                    ),
                    danger_action_button(
                        "net-stack-reset",
                        tr(lang, "立即重置", "立即重設", "Reset now"),
                        Some(IconName::RefreshCw),
                        cx,
                        cx.listener(|_this, _, _, cx| {
                            cx.spawn(async move |this, cx| {
                                let res = cx
                                    .background_executor()
                                    .spawn(async { net_dev_full::reset_network_stack() })
                                    .await;
                                let _ = this.update(cx, |this, cx| match res {
                                    Ok(msg) => this.toast_ok(msg, cx),
                                    Err(e) => this.toast_err(format!("{}", e), cx),
                                });
                            })
                            .detach();
                        }),
                    ),
                    true,
                    cx,
                )),
        )
        .into_any_element()
}
