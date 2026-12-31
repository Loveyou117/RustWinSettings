use crate::i18n::ResolvedLang;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const GITHUB_OWNER: &str = "Loveyou117";
pub const GITHUB_REPO: &str = "RustWinSettings";

#[derive(Debug, Clone)]
pub struct ChangelogEntry {
    pub version: &'static str,
    pub date: &'static str,
    pub title: &'static str,
    pub features: &'static [&'static str],
    pub optimizations: &'static [&'static str],
    pub fixes: &'static [&'static str],
}

pub const CURRENT_CHANGELOG: ChangelogEntry = ChangelogEntry {
    version: APP_VERSION,
    date: "2027-01-01",
    title: "v0.1.4 应用内默认应用管理与 Windows Hello「登录方式」原生重构",
    features: &[
        "应用 → 默认应用升级为三层合规应用内管理引擎：未锁定扩展名直接写入 HKCU\\Software\\Classes 即时生效；受保护扩展名与浏览器协议在 Win 10/11 Pro/Enterprise 上直接写入微软官方 DISM + DefaultAssociationsConfiguration 策略 XML（支持随时一键清除策略托管），全程不自动跳转 Windows 默认设置",
        "应用 → 默认应用顶部新增「管理任意自定义扩展名（如 .md / .json / .mkv）」查找入口，并在默认应用选择弹窗底部新增「立即生效（文件属性）」按钮，通过官方 SHObjectProperties 直接弹出轻量级文件属性页完成当场持久化",
        "账户页 1:1 复刻 Windows 11 原生「登录方式」四项可折叠手风琴卡片（面部识别 / 指纹识别 / PIN / 安全密钥），彻底移除此前跳转至 Windows 默认设置的单一按钮",
        "集成官方 WinBio (winbio.dll) 与 WebAuthn/FIDO2 (webauthn.dll) 硬件能力：支持枚举面部与指纹识别器、应用内原生交互式指纹录入向导与模板删除、实时扫描 USB FIDO2 安全密钥并直接唤起 Windows 安全中心独立 FIDO2 验证弹窗",
    ],
    optimizations: &[
        "Windows Hello 硬件、TPM 2.0、账户类型与生物识别探测拆分为启动阶段独立并行任务，进入账户页即可即时展示完整状态，不阻塞界面渲染",
        "账户 → 登录方式中每一项手风琴展开后均展示真实前置检查徽章（TPM 2.0、常规/内置管理员账户、密码状态、WebAuthn 版本）并提供对应的应用内一键修复按钮（创建常规本地账户、添加密码、启用生物识别服务/便捷 PIN 策略）",
    ],
    fixes: &[
        "修复「应用 → 默认应用」点击候选应用后被动跳转到 Windows 默认设置的问题",
        "修复「账户 → 管理 PIN / Hello」点击后错误跳转到 Windows 默认设置，以及此前仅检查 Ngc 目录导致内置 Administrator 账户误报“已配置 PIN”的检测缺陷（改为真实校验进程令牌 SID RID-500 与 WinRT KeyCredentialManager 状态）",
    ],
};

pub const CURRENT_CHANGELOG_TW: ChangelogEntry = ChangelogEntry {
    version: APP_VERSION,
    date: "2027-01-01",
    title: "v0.1.4 應用內預設應用程式管理與 Windows Hello「登入方式」原生重構",
    features: &[
        "應用程式 → 預設應用程式升級為三層合規應用內管理引擎：未鎖定副檔名直接寫入 HKCU\\Software\\Classes 即時生效；受保護關聯於 Win 10/11 Pro/Enterprise 直接寫入官方 DISM + DefaultAssociationsConfiguration 原則 XML（支援一鍵清除託管），全程不自動跳轉 Windows 預設設定",
        "應用程式 → 預設應用程式頂部新增「管理任意自訂副檔名（如 .md / .json / .mkv）」入口，彈窗底部新增「立即生效（檔案屬性）」按鈕，透過官方 SHObjectProperties 開啟輕量級檔案屬性頁當場持久化",
        "帳戶頁 1:1 復刻 Windows 11 原生「登入方式」四項可展開手風琴卡片（臉部辨識 / 指紋辨識 / PIN / 安全性金鑰），移除原本跳轉至 Windows 預設設定的單一按鈕",
        "整合官方 WinBio (winbio.dll) 與 WebAuthn/FIDO2 (webauthn.dll) 硬體介面：支援列舉臉部與指紋辨識器、應用內互動式指紋登錄精靈與範本刪除、掃描 USB FIDO2 金鑰並直接喚起 Windows 安全性獨立 FIDO2 驗證視窗",
    ],
    optimizations: &[
        "Windows Hello 硬體、TPM 2.0、帳戶類型與生物辨識偵測改為啟動階段獨立平行預熱，開啟帳戶頁即刻顯示狀態",
        "展開各項登入方式卡片後即時顯示真實前置檢核徽章，並提供應用內一鍵修復按鈕（建立一般本機帳戶、新增密碼、啟用生物辨識服務或便捷 PIN 原則）",
    ],
    fixes: &[
        "修復「應用程式 → 預設應用程式」點擊候選程式後自動跳轉至 Windows 預設設定的問題",
        "修復「帳戶 → 管理 PIN / Hello」點擊後跳轉至 Windows 預設設定，以及內建 Administrator 帳戶誤報「已設定 PIN」的偵測缺陷",
    ],
};

pub const CURRENT_CHANGELOG_EN: ChangelogEntry = ChangelogEntry {
    version: APP_VERSION,
    date: "2027-01-01",
    title: "v0.1.4 In-App Default Apps Manager & Native Windows Hello Sign-in Options",
    features: &[
        "Upgraded Apps → Default Apps to a 3-layer compliant in-app engine: unlocked extensions bind immediately via HKCU\\Software\\Classes; protected extensions & browser protocols save via official DISM + DefaultAssociationsConfiguration XML policy on Win 10/11 Pro/Enterprise (with one-click Clear Policy) without automatically redirecting to Windows Settings",
        "Added a 'Manage Any Custom Extension' bar (.md, .json, .mkv, etc.) to Default Apps and an 'Apply Now (Properties)' button in the picker modal using official SHObjectProperties for immediate file-extension persistence without opening Windows Settings",
        "Rebuilt Accounts → Ways to sign in as a 1:1 Windows 11-style 4-card expandable accordion (Facial recognition / Fingerprint recognition / PIN / Security key), replacing the single redirect button",
        "Integrated documented WinBio (winbio.dll) and WebAuthn/FIDO2 (webauthn.dll) APIs: real biometric sensor enumeration, in-app interactive fingerprint enrollment wizard & template removal, USB FIDO2 device detection, and standalone Windows Security FIDO2 prompt",
    ],
    optimizations: &[
        "Moved Windows Hello hardware, TPM 2.0, SID, and biometric probing into an independent parallel startup task for fast Accounts page load",
        "Each expanded sign-in accordion displays live prerequisite badges (TPM 2.0, Built-in vs Regular Account, Password status, WebAuthn version) alongside one-click in-app remediation actions",
    ],
    fixes: &[
        "Fixed Apps → Default Apps automatically redirecting to stock Windows Settings when selecting a candidate handler",
        "Fixed Accounts → Manage PIN / Hello redirecting to stock Windows Settings and fixed false-positive 'PIN configured' detection on the built-in Administrator (RID-500) account",
    ],
};

pub fn changelog_for(lang: ResolvedLang) -> &'static ChangelogEntry {
    match lang {
        ResolvedLang::ZhCn => &CURRENT_CHANGELOG,
        ResolvedLang::ZhTw => &CURRENT_CHANGELOG_TW,
        ResolvedLang::EnUs => &CURRENT_CHANGELOG_EN,
    }
}

/// Parse `v0.1.4` or `0.1.4` into `(major, minor, patch)`.
pub fn parse_semver(v: &str) -> Option<(u32, u32, u32)> {
    let clean = v.trim().trim_start_matches(['v', 'V']);
    let core = clean.split('-').next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer_version(remote: &str, current: &str) -> bool {
    match (parse_semver(remote), parse_semver(current)) {
        (Some(r), Some(c)) => r > c,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison_works() {
        assert!(is_newer_version("v0.1.1", "0.1.0"));
        assert!(is_newer_version("0.2.0", "0.1.9"));
        assert!(!is_newer_version("v0.1.0", "0.1.0"));
        assert!(!is_newer_version("0.0.9", "0.1.0"));
    }
}
