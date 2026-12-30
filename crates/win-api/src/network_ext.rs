use anyhow::{Result, anyhow};
use std::path::PathBuf;
use std::process::Command;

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
            let add_out = Command::new("netsh")
                .args([
                    "wlan",
                    "add",
                    "profile",
                    &format!("filename={}", tmp.display()),
                ])
                .output()?;
            let _ = std::fs::remove_file(&tmp);
            if !add_out.status.success() {
                return Err(anyhow!("写入 Wi-Fi 配置失败"));
            }
        }
    }

    let out = Command::new("netsh")
        .args(["wlan", "connect", &format!("name={}", ssid)])
        .output()?;
    if out.status.success() {
        Ok(format!("正在连接 Wi-Fi「{}」", ssid))
    } else {
        Err(anyhow!("连接 Wi-Fi 失败（若是新网络请填写密码后重试）"))
    }
}

pub fn disconnect_wifi() -> Result<String> {
    let out = Command::new("netsh").args(["wlan", "disconnect"]).output()?;
    if out.status.success() {
        Ok("已断开当前 Wi-Fi 连接".into())
    } else {
        Err(anyhow!("断开 Wi-Fi 失败"))
    }
}

pub fn forget_wifi_profile(ssid: &str) -> Result<String> {
    let out = Command::new("netsh")
        .args(["wlan", "delete", "profile", &format!("name={}", ssid)])
        .output()?;
    if out.status.success() {
        Ok(format!("已忘记 Wi-Fi 配置「{}」", ssid))
    } else {
        Err(anyhow!("删除 Wi-Fi 配置失败"))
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
    let out = Command::new("rasdial").arg(name).output()?;
    if out.status.success() {
        Ok(format!("VPN「{}」已连接", name))
    } else {
        Err(anyhow!("连接 VPN「{}」失败（请检查凭据或网络）", name))
    }
}

pub fn disconnect_vpn(name: &str) -> Result<String> {
    let out = Command::new("rasdial").args([name, "/disconnect"]).output()?;
    if out.status.success() {
        Ok(format!("VPN「{}」已断开", name))
    } else {
        Err(anyhow!("断开 VPN 失败"))
    }
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
