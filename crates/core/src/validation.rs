use crate::i18n::{t_cur, t_cur_owned};

/// Strict Windows-native input validation rules shared across UI & Win32 callers.

pub const MAX_USERNAME_LEN: usize = 20;
pub const MAX_PASSWORD_LEN: usize = 127;
pub const MAX_PROXY_LEN: usize = 255;
pub const MAX_PATH_LEN: usize = 260;
pub const MAX_SEARCH_LEN: usize = 128;
pub const MAX_COMPUTER_NAME_LEN: usize = 15;
pub const MAX_HOTSPOT_SSID_LEN: usize = 32;

const FORBIDDEN_USERNAME_CHARS: &[char] = &[
    '"', '/', '\\', '[', ']', ':', ';', '|', '=', ',', '+', '*', '?', '<', '>', '@',
];

const RESERVED_WINDOWS_NAMES: &[&str] = &[
    "con", "prn", "aux", "nul", "none", "com1", "com2", "com3", "com4", "com5", "com6", "com7",
    "com8", "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

pub fn validate_windows_username(raw: &str, existing_users: &[String]) -> Result<(), String> {
    let u = raw.trim();
    if u.is_empty() {
        return Err(t_cur("用户名不能为空", "使用者名稱不能為空", "Username cannot be empty").into());
    }
    let char_len = u.chars().count();
    if char_len > MAX_USERNAME_LEN {
        return Err(t_cur_owned(
            format!("Windows 本地用户名最多 {} 个字符（当前 {} 个）", MAX_USERNAME_LEN, char_len),
            format!("Windows 本機使用者名稱最多 {} 個字元（目前 {} 個）", MAX_USERNAME_LEN, char_len),
            format!("Windows local username allows at most {} chars (current: {})", MAX_USERNAME_LEN, char_len),
        ));
    }
    if u.chars().all(|c| c == '.' || c.is_whitespace()) {
        return Err(t_cur(
            "用户名不能仅包含空格或句点「.」",
            "使用者名稱不能僅包含空格或句點「.」",
            "Username cannot contain only spaces or periods (.)",
        ).into());
    }
    if u.ends_with('.') {
        return Err(t_cur(
            "用户名末尾不能包含句点「.」",
            "使用者名稱結尾不能包含句點「.」",
            "Username cannot end with a period (.)",
        ).into());
    }
    for ch in u.chars() {
        if ch.is_control() {
            return Err(t_cur(
                "用户名不能包含控制字符",
                "使用者名稱不能包含控制字元",
                "Username cannot contain control characters",
            ).into());
        }
        if FORBIDDEN_USERNAME_CHARS.contains(&ch) {
            return Err(t_cur_owned(
                format!("用户名不能包含特殊符号「{}」（禁止：\" / \\ [ ] : ; | = , + * ? < > @）", ch),
                format!("使用者名稱不能包含特殊符號「{}」（禁止：\" / \\ [ ] : ; | = , + * ? < > @）", ch),
                format!("Username cannot contain '{}' (disallowed: \" / \\ [ ] : ; | = , + * ? < > @)", ch),
            ));
        }
    }
    let lower = u.to_lowercase();
    if RESERVED_WINDOWS_NAMES.contains(&lower.as_str()) {
        return Err(t_cur_owned(
            format!("「{}」为 Windows 系统保留名称，请换用其他用户名", u),
            format!("「{}」為 Windows 系統保留名稱，請換用其他使用者名稱", u),
            format!("\"{}\" is a reserved Windows name; choose another username", u),
        ));
    }
    if existing_users.iter().any(|e| e.eq_ignore_ascii_case(u)) {
        return Err(t_cur_owned(
            format!("本地账户「{}」已存在，请使用其他名称", u),
            format!("本機帳戶「{}」已存在，請使用其他名稱", u),
            format!("Local account \"{}\" already exists", u),
        ));
    }
    Ok(())
}

pub fn validate_windows_password(pwd: &str) -> Result<(), String> {
    let len = pwd.chars().count();
    if len > MAX_PASSWORD_LEN {
        return Err(t_cur_owned(
            format!("Windows 账户密码最多 {} 个字符（当前 {} 个）", MAX_PASSWORD_LEN, len),
            format!("Windows 帳戶密碼最多 {} 個字元（目前 {} 個）", MAX_PASSWORD_LEN, len),
            format!("Windows password allows at most {} chars (current: {})", MAX_PASSWORD_LEN, len),
        ));
    }
    if pwd.chars().any(|c| c.is_control()) {
        return Err(t_cur(
            "密码不能包含控制字符",
            "密碼不能包含控制字元",
            "Password cannot contain control characters",
        ).into());
    }
    Ok(())
}

pub fn validate_proxy_server(raw: &str) -> Result<(), String> {
    let s = raw.trim();
    if s.is_empty() {
        return Err(t_cur(
            "请输入代理服务器地址，例如 127.0.0.1:10090",
            "請輸入 Proxy 伺服器位址，例如 127.0.0.1:10090",
            "Enter a proxy server address, e.g. 127.0.0.1:10090",
        ).into());
    }
    if s.chars().count() > MAX_PROXY_LEN {
        return Err(t_cur_owned(
            format!("代理地址不能超过 {} 个字符", MAX_PROXY_LEN),
            format!("Proxy 位址不能超過 {} 個字元", MAX_PROXY_LEN),
            format!("Proxy address cannot exceed {} characters", MAX_PROXY_LEN),
        ));
    }
    if s.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(t_cur(
            "代理地址不能包含空格或控制字符",
            "Proxy 位址不能包含空格或控制字元",
            "Proxy address cannot contain spaces or control characters",
        ).into());
    }
    let stripped = s
        .strip_prefix("http://")
        .or_else(|| s.strip_prefix("https://"))
        .or_else(|| s.strip_prefix("socks5://"))
        .unwrap_or(s);
    if let Some((host, port_s)) = stripped.rsplit_once(':') {
        if host.is_empty() {
            return Err(t_cur(
                "代理主机地址不能为空",
                "Proxy 主機位址不能為空",
                "Proxy host cannot be empty",
            ).into());
        }
        let port: u16 = port_s.parse().map_err(|_| {
            t_cur(
                "端口号无效，应为 1–65535 之间的数字",
                "連接埠號碼無效，應為 1–65535 之間的數字",
                "Invalid port number (must be between 1 and 65535)",
            )
            .to_string()
        })?;
        if port == 0 {
            return Err(t_cur(
                "端口号不能为 0，应为 1–65535",
                "連接埠號碼不能為 0，應為 1–65535",
                "Port cannot be 0 (must be 1–65535)",
            ).into());
        }
    } else if !stripped.contains('.') && !stripped.eq_ignore_ascii_case("localhost") {
        return Err(t_cur(
            "代理格式无效，示例：127.0.0.1:10090",
            "Proxy 格式無效，範例：127.0.0.1:10090",
            "Invalid proxy format, e.g. 127.0.0.1:10090",
        ).into());
    }
    Ok(())
}

pub fn validate_wifi_password(raw: &str) -> Result<(), String> {
    if raw.is_empty() {
        return Ok(());
    }
    if raw.len() == 64 && raw.chars().all(|c| c.is_ascii_hexdigit()) {
        return Ok(());
    }
    if !raw.chars().all(|c| matches!(c as u32, 0x20..=0x7E)) {
        return Err(t_cur(
            "Wi-Fi 密码只能包含标准 ASCII 可打印字符",
            "Wi-Fi 密碼只能包含標準 ASCII 可列印字元",
            "Wi-Fi password must contain only printable ASCII characters",
        ).into());
    }
    if raw.len() < 8 || raw.len() > 63 {
        return Err(t_cur_owned(
            format!("WPA2/WPA3 Wi-Fi 密码长度需为 8–63 个字符（当前 {} 个，留空则使用已保存配置）", raw.len()),
            format!("WPA2/WPA3 Wi-Fi 密碼長度需為 8–63 個字元（目前 {} 個，留空則使用已儲存設定）", raw.len()),
            format!("WPA2/WPA3 Wi-Fi password must be 8–63 characters (current: {}; leave blank for saved profile)", raw.len()),
        ));
    }
    Ok(())
}

pub fn validate_image_path(raw: &str) -> Result<(), String> {
    let s = raw.trim();
    if s.is_empty() {
        return Err(t_cur(
            "请先选择或输入本地图片路径",
            "請先選擇或輸入本機圖片路徑",
            "Please select or enter a local image path",
        ).into());
    }
    if s.chars().count() > MAX_PATH_LEN {
        return Err(t_cur_owned(
            format!("文件路径长度不能超过 {} 个字符", MAX_PATH_LEN),
            format!("檔案路徑長度不能超過 {} 個字元", MAX_PATH_LEN),
            format!("File path cannot exceed {} characters", MAX_PATH_LEN),
        ));
    }
    let bad = ['<', '>', '"', '|', '?', '*'];
    if let Some(ch) = s.chars().find(|c| bad.contains(c) || c.is_control()) {
        return Err(t_cur_owned(
            format!("路径包含非法字符「{}」", ch),
            format!("路徑包含非法字元「{}」", ch),
            format!("Path contains invalid character '{}'", ch),
        ));
    }
    let lower = s.to_lowercase();
    let ok_ext = [".jpg", ".jpeg", ".png", ".bmp", ".webp"]
        .iter()
        .any(|ext| lower.ends_with(ext));
    if !ok_ext {
        return Err(t_cur(
            "仅支持 JPG、PNG、BMP、WebP 格式图片文件",
            "僅支援 JPG、PNG、BMP、WebP 格式圖片檔案",
            "Only JPG, PNG, BMP, and WebP image files are supported",
        ).into());
    }
    if !std::path::Path::new(s).exists() {
        return Err(t_cur(
            "指定的图片文件不存在，请重新选择",
            "指定的圖片檔案不存在，請重新選擇",
            "The specified image file does not exist",
        ).into());
    }
    Ok(())
}

pub fn validate_computer_name(raw: &str) -> Result<(), String> {
    let s = raw.trim();
    if s.is_empty() {
        return Err(t_cur("设备名称不能为空", "裝置名稱不能為空", "Device name cannot be empty").into());
    }
    let len = s.chars().count();
    if len > MAX_COMPUTER_NAME_LEN {
        return Err(t_cur_owned(
            format!("Windows 计算机名（NetBIOS）最多 {} 个字符（当前 {} 个）", MAX_COMPUTER_NAME_LEN, len),
            format!("Windows 電腦名稱（NetBIOS）最多 {} 個字元（目前 {} 個）", MAX_COMPUTER_NAME_LEN, len),
            format!("Windows NetBIOS computer name allows at most {} chars (current: {})", MAX_COMPUTER_NAME_LEN, len),
        ));
    }
    if s.starts_with('-') || s.ends_with('-') {
        return Err(t_cur(
            "设备名称不能以连字符「-」开头或结尾",
            "裝置名稱不能以連字號「-」開頭或結尾",
            "Device name cannot start or end with a hyphen (-)",
        ).into());
    }
    if s.chars().all(|c| c.is_ascii_digit()) {
        return Err(t_cur(
            "设备名称不能全为纯数字",
            "裝置名稱不能全為純數字",
            "Device name cannot consist solely of digits",
        ).into());
    }
    if !s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err(t_cur(
            "设备名称只能包含英文字母、数字和连字符（-），不能含空格或特殊符号",
            "裝置名稱只能包含英文字母、數字與連字號（-），不能含空格或特殊符號",
            "Device name may contain only ASCII letters, digits, and hyphens (-)",
        ).into());
    }
    Ok(())
}

pub fn validate_ipv4(raw: &str, field_cn: &'static str, field_tw: &'static str, field_en: &'static str) -> Result<(), String> {
    let s = raw.trim();
    if s.parse::<std::net::Ipv4Addr>().is_err() {
        return Err(t_cur_owned(
            format!("{}格式无效，请输入合法 IPv4（例如 192.168.1.100）", field_cn),
            format!("{}格式無效，請輸入合法 IPv4（例如 192.168.1.100）", field_tw),
            format!("Invalid {} format, enter a valid IPv4 (e.g. 192.168.1.100)", field_en),
        ));
    }
    Ok(())
}

pub fn validate_hotspot_ssid(raw: &str) -> Result<(), String> {
    let s = raw.trim();
    if s.is_empty() {
        return Err(t_cur("热点名称不能为空", "熱點名稱不能為空", "Hotspot name cannot be empty").into());
    }
    if s.len() > MAX_HOTSPOT_SSID_LEN {
        return Err(t_cur_owned(
            format!("热点名称最多 {} 字节", MAX_HOTSPOT_SSID_LEN),
            format!("熱點名稱最多 {} 位元組", MAX_HOTSPOT_SSID_LEN),
            format!("Hotspot name cannot exceed {} bytes", MAX_HOTSPOT_SSID_LEN),
        ));
    }
    if s.chars().any(|c| c.is_control()) {
        return Err(t_cur("热点名称不能包含控制字符", "熱點名稱不能包含控制字元", "Hotspot name cannot contain control characters").into());
    }
    Ok(())
}

pub fn validate_ntp_server(raw: &str) -> Result<(), String> {
    let s = raw.trim();
    if s.is_empty() || s.len() > 128 || s.chars().any(|c| c.is_whitespace() || c.is_control() || c == ';') {
        return Err(t_cur(
            "请输入有效的 NTP 服务器域名或 IP（例如 time.windows.com）",
            "請輸入有效的 NTP 伺服器網域或 IP（例如 time.windows.com）",
            "Enter a valid NTP server hostname or IP (e.g. time.windows.com)",
        ).into());
    }
    Ok(())
}

pub fn validate_env_var_name(raw: &str) -> Result<(), String> {
    let s = raw.trim();
    if s.is_empty() || s.len() > 128 || s.contains('=') || s.chars().any(|c| c.is_control()) {
        return Err(t_cur(
            "环境变量名不能为空，且不能包含「=」或控制字符",
            "環境變數名稱不能為空，且不能包含「=」或控制字元",
            "Environment variable name cannot be empty or contain '=' or control chars",
        ).into());
    }
    Ok(())
}

pub fn clamp_input_len(s: &str, max_chars: usize) -> Option<String> {
    let filtered: String = s
        .chars()
        .filter(|c| !c.is_control())
        .take(max_chars)
        .collect();
    if filtered != s {
        Some(filtered)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn username_validation_enforces_windows_rules() {
        let existing = vec!["Administrator".to_string(), "Alice".to_string()];
        assert!(validate_windows_username("Bob_2026", &existing).is_ok());
        assert!(validate_windows_username("", &existing).is_err());
        assert!(validate_windows_username("123456789012345678901", &existing).is_err()); // 21 chars
        assert!(validate_windows_username("bad/name", &existing).is_err());
        assert!(validate_windows_username("bad@name", &existing).is_err());
        assert!(validate_windows_username("trail.", &existing).is_err());
        assert!(validate_windows_username("CON", &existing).is_err());
        assert!(validate_windows_username("alice", &existing).is_err());
    }

    #[test]
    fn password_and_wifi_validation_enforces_limits() {
        assert!(validate_windows_password("").is_ok());
        assert!(validate_windows_password(&"a".repeat(127)).is_ok());
        assert!(validate_windows_password(&"a".repeat(128)).is_err());

        assert!(validate_wifi_password("").is_ok());
        assert!(validate_wifi_password("1234567").is_err());
        assert!(validate_wifi_password("12345678").is_ok());
        assert!(validate_wifi_password(&"x".repeat(64)).is_err());
        assert!(validate_wifi_password(&"a".repeat(64)).is_ok()); // 64 hex chars
    }

    #[test]
    fn proxy_validation_checks_host_and_port() {
        assert!(validate_proxy_server("127.0.0.1:10090").is_ok());
        assert!(validate_proxy_server("http://127.0.0.1:7890").is_ok());
        assert!(validate_proxy_server("127.0.0.1:0").is_err());
        assert!(validate_proxy_server("127.0.0.1:99999").is_err());
        assert!(validate_proxy_server("bad host:8080").is_err());
    }
}
