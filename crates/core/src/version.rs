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
    title: "v0.1.5 蓝牙电量显示、繁体全局搜索补全与社区协作升级",
    features: &[
        "蓝牙和其他设备新增独立的「已连接的蓝牙设备」分区与实时电池电量百分比胶囊（感谢社区贡献者 @kindragos 提交 PR #4 / Closes #2）：通过 Windows PnP 属性批量读取 BLE GATT / HFP 缓存电量，无额外射频通信开销",
        "Ctrl + K 全局搜索完整补齐全部 27 个设置项的繁體中文关键词与单元测试（感谢 @kindragos 提交 PR #9 / Closes #8）：繁体界面下搜索「藍牙 / 網路 / 螢幕 / 印表機 / 隱私權 / 解除安裝 / 工作列」等原生术语均可精准命中",
        "新增 CONTRIBUTING.md 贡献指南与 Windows GitHub Actions 自动化编译测试 CI（感谢 @kindragos 提交 PR #7 / Closes #1），助力社区高效协作",
    ],
    optimizations: &[
        "应用页卸载进度条与可选功能后台 DISM 进度条统一升级为悬浮覆盖浮层（方案 B），固定显示于主内容区左下角（与右下角 Toast 提示完全错开），在长列表滚动到底部操作时依然全程可见",
    ],
    fixes: &[
        "修复「应用」页点击卸载及卸载结束时，因进度横幅条件插入/移除文档流导致应用列表与滚动条上下跳动的问题（感谢 @kindragos 反馈 Issue #3 并提供方案分析，Fixes #3）",
    ],
};

pub const CURRENT_CHANGELOG_TW: ChangelogEntry = ChangelogEntry {
    version: APP_VERSION,
    date: "2027-01-01",
    title: "v0.1.5 藍牙電量顯示、繁體全域搜尋補齊與社群協作升級",
    features: &[
        "藍牙與其他裝置新增獨立的「已連線的藍牙裝置」分區與電池電量百分比顯示（感謝社群貢獻者 @kindragos 提交 PR #4 / Closes #2）：透過 Windows PnP 屬性批次讀取系統快取電量，無額外射頻開銷",
        "Ctrl + K 全域搜尋完整補齊全部 27 個設定項的繁體中文關鍵詞與單元測試（感謝 @kindragos 提交 PR #9 / Closes #8）：支援直接搜尋「藍牙 / 網路 / 螢幕 / 印表機 / 隱私權 / 解除安裝 / 工作列」等原生術語",
        "新增 CONTRIBUTING.md 貢獻指南與 Windows GitHub Actions 自動化編譯測試 CI（感謝 @kindragos 提交 PR #7 / Closes #1）",
    ],
    optimizations: &[
        "應用程式解除安裝與選用功能背景 DISM 進度列統一改為懸浮覆蓋層（方案 B），固定顯示於主內容區左下角且與右下角 Toast 錯開，捲動長清單時亦可即時檢視進度",
    ],
    fixes: &[
        "修復「應用程式」頁點擊解除安裝及結束時，因進度橫幅插入/移除文件流造成清單與捲軸跳動的問題（感謝 @kindragos 回報 Issue #3，Fixes #3）",
    ],
};

pub const CURRENT_CHANGELOG_EN: ChangelogEntry = ChangelogEntry {
    version: APP_VERSION,
    date: "2027-01-01",
    title: "v0.1.5 Bluetooth Battery Level, zh-TW Search Coverage & Community CI",
    features: &[
        "Added a dedicated Connected Bluetooth Devices section with live battery percentage pills under Bluetooth & devices (thanks to contributor @kindragos in PR #4 / Closes #2): reads cached BLE GATT / HFP battery levels from Windows PnP properties with zero RF traffic",
        "Completed Traditional Chinese (zh-TW) keyword coverage and unit tests across all 27 Ctrl+K global search catalog items (thanks to @kindragos in PR #9 / Closes #8)",
        "Added CONTRIBUTING.md contributor guide and Windows GitHub Actions check/test CI workflow (thanks to @kindragos in PR #7 / Closes #1)",
    ],
    optimizations: &[
        "Moved app uninstall and optional-feature DISM progress banners into a non-layout-shifting floating overlay anchored at the bottom-left of the main content viewport (clear of bottom-right toasts), staying visible even when scrolled deep inside long app lists",
    ],
    fixes: &[
        "Fixed the Apps list and scrollbar jumping vertically when starting or finishing an app uninstall caused by conditional inline banner insertion/removal (thanks to @kindragos for reporting Issue #3, Fixes #3)",
    ],
};

pub fn changelog_for(lang: ResolvedLang) -> &'static ChangelogEntry {
    match lang {
        ResolvedLang::ZhCn => &CURRENT_CHANGELOG,
        ResolvedLang::ZhTw => &CURRENT_CHANGELOG_TW,
        ResolvedLang::EnUs => &CURRENT_CHANGELOG_EN,
    }
}

/// Parse `v0.1.5` or `0.1.5` into `(major, minor, patch)`.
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
