use crate::reg::hidden_cmd;
use anyhow::{Result, anyhow};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct VpnEntry {
    pub name: String,
    pub server: String,
}

/// Connects to an existing saved Wi-Fi profile or creates a WPA2 profile if password is provided.
pub fn connect_wifi_network(ssid: &str, password: Option<&str>) -> Result<String> {
    if let Some(pwd) = password {
        if !pwd.is_empty() {
            let escaped_ssid = xml_escape(ssid);
            let escaped_pwd = xml_escape(pwd);
            let xml = format!(
                r#"<?xml version="1.0"?>
<WLANProfile xmlns="http://www.microsoft.com/networking/WLAN/profile/v1">
  <name>{ssid}</name>
  <SSIDConfig><SSID><name>{ssid}</name></SSID></SSIDConfig>
  <connectionType>ESS</connectionType>
  <connectionMode>auto</connectionMode>
  <MSM><security>
    <authEncryption><authentication>WPA2PSK</authentication><encryption>AES</encryption><useOneX>false</useOneX></authEncryption>
    <sharedKey><keyType>passPhrase</keyType><protected>false</protected><keyMaterial>{pwd}</keyMaterial></sharedKey>
  </security></MSM>
</WLANProfile>"#,
                ssid = escaped_ssid,
                pwd = escaped_pwd
            );
            let tmp = std::env::temp_dir().join("rws_wifi_profile.xml");
            std::fs::write(&tmp, xml)?;
            let add_out = hidden_cmd("netsh")
                .args([
                    "wlan",
                    "add",
                    "profile",
                    &format!("filename={}", tmp.display()),
                ])
                .output()?;
            let _ = std::fs::remove_file(&tmp);
            if !add_out.status.success() {
                return Err(anyhow!(
                    "{}",
                    rws_core::t_cur("写入 Wi-Fi 配置失败", "寫入 Wi-Fi 設定失敗", "Failed to save Wi-Fi profile")
                ));
            }
        }
    }

    let out = hidden_cmd("netsh")
        .args(["wlan", "connect", &format!("name={}", ssid)])
        .output()?;
    if out.status.success() {
        Ok(rws_core::t_cur_owned(
            format!("正在连接 Wi-Fi「{}」", ssid),
            format!("正在連線 Wi-Fi「{}」", ssid),
            format!("Connecting to Wi-Fi \"{}\"", ssid),
        ))
    } else {
        Err(anyhow!(
            "{}",
            rws_core::t_cur(
                "连接 Wi-Fi 失败（若是新网络请填写密码后重试）",
                "連線 Wi-Fi 失敗（若為新網路請填寫密碼後重試）",
                "Failed to connect to Wi-Fi (enter password if this is a new network)",
            )
        ))
    }
}

pub fn disconnect_wifi() -> Result<String> {
    let out = hidden_cmd("netsh").args(["wlan", "disconnect"]).output()?;
    if out.status.success() {
        Ok(rws_core::t_cur("已断开当前 Wi-Fi 连接", "已中斷目前 Wi-Fi 連線", "Disconnected from Wi-Fi").into())
    } else {
        Err(anyhow!(
            "{}",
            rws_core::t_cur("断开 Wi-Fi 失败", "中斷 Wi-Fi 失敗", "Failed to disconnect Wi-Fi")
        ))
    }
}

pub fn forget_wifi_profile(ssid: &str) -> Result<String> {
    let out = hidden_cmd("netsh")
        .args(["wlan", "delete", "profile", &format!("name={}", ssid)])
        .output()?;
    if out.status.success() {
        Ok(rws_core::t_cur_owned(
            format!("已忘记 Wi-Fi 配置「{}」", ssid),
            format!("已忘記 Wi-Fi 設定「{}」", ssid),
            format!("Forgot Wi-Fi profile \"{}\"", ssid),
        ))
    } else {
        Err(anyhow!(
            "{}",
            rws_core::t_cur("删除 Wi-Fi 配置失败", "刪除 Wi-Fi 設定失敗", "Failed to remove Wi-Fi profile")
        ))
    }
}

/// Parses Windows native RAS phonebook (`rasphone.pbk`) to list configured VPNs.
pub fn query_vpn_connections() -> Vec<VpnEntry> {
    let mut out = Vec::new();
    let appdata = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_default();
    let pbk = appdata.join(r"Microsoft\Network\Connections\Pbk\rasphone.pbk");
    let Ok(content) = std::fs::read_to_string(&pbk) else {
        return out;
    };
    let mut cur_name: Option<String> = None;
    let mut cur_server = String::new();
    for line in content.lines() {
        let l = line.trim();
        if l.starts_with('[') && l.ends_with(']') {
            if let Some(name) = cur_name.take() {
                out.push(VpnEntry {
                    name,
                    server: std::mem::take(&mut cur_server),
                });
            }
            cur_name = Some(l[1..l.len() - 1].to_string());
        } else if let Some(rest) = l.strip_prefix("PhoneNumber=") {
            if cur_server.is_empty() && !rest.is_empty() {
                cur_server = rest.to_string();
            }
        }
    }
    if let Some(name) = cur_name {
        out.push(VpnEntry {
            name,
            server: cur_server,
        });
    }
    out
}

pub fn connect_vpn(name: &str) -> Result<String> {
    let out = hidden_cmd("rasdial").arg(name).output()?;
    if out.status.success() {
        Ok(rws_core::t_cur_owned(
            format!("VPN「{}」已连接", name),
            format!("VPN「{}」已連線", name),
            format!("VPN \"{}\" connected", name),
        ))
    } else {
        Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("连接 VPN「{}」失败（请检查凭据或网络）", name),
                format!("連線 VPN「{}」失敗（請檢查認證或網路）", name),
                format!("Failed to connect VPN \"{}\" (check credentials or network)", name),
            )
        ))
    }
}

pub fn disconnect_vpn(name: &str) -> Result<String> {
    let out = hidden_cmd("rasdial").args([name, "/disconnect"]).output()?;
    if out.status.success() {
        Ok(rws_core::t_cur_owned(
            format!("VPN「{}」已断开", name),
            format!("VPN「{}」已中斷", name),
            format!("VPN \"{}\" disconnected", name),
        ))
    } else {
        Err(anyhow!(
            "{}",
            rws_core::t_cur("断开 VPN 失败", "中斷 VPN 失敗", "Failed to disconnect VPN")
        ))
    }
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
