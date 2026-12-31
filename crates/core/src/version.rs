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
    date: "2026-12-31",
    title: "v0.1.3 多屏控制与缩放完善、主题四项补全及 11 项体验修复",
    features: &[
        "显示缩放比例同时支持「默认预设 (100%–250%)」与「自定义缩放比例 (100%–500%)」：支持自由输入如 115%、135% 等任意百分比并一键启用或清除自定义缩放",
        "个性化 → 主题完整补齐 Windows 原生四大核心项（背景 / 颜色 / 声音 / 鼠标光标）：新增系统声音方案切换与声音事件自定义入口，新增本地 .cur / .ani 自定义鼠标光标一键上传安装与实时应用",
        "隐私和安全性 → BitLocker 驱动器加密拆分为独立分组，支持按磁盘分区直接开启或关闭 BitLocker 加密（附执行进度提示）及查看恢复密钥",
        "账户页拆分为独立的「Windows Hello (PIN / 人脸 / 指纹)」与「高级用户账户与自动登录 (netplwiz)」入口，点击管理 PIN / Hello 通过官方 COM 接口直达系统原生登录选项页",
    ],
    optimizations: &[
        "多显示器模式自动识别并记忆当前活动投影布局（扩展 / 复制 / 仅屏幕 1 / 仅屏幕 2），打开页面即准确回显当前模式，三屏外接组合亦不再误判",
        "应用 → 默认应用通过官方 COM 接口 IApplicationActivationManager 直达系统原生默认应用页（即使已接管 ms-settings: 协议也不会循环跳回），彻底告别只能“仅一次”的 .html 弹窗",
        "优化从自定义 DPI 缩放切回预设档位时的状态同步，选择预设比例时自动清除 Win8DpiScaling 全局覆盖标记",
    ],
    fixes: &[
        "修复安装包完成安装并勾选立即启动时报「权限提升失败 (code 740)」的问题（为安装后启动项添加 runascurrentuser 标志）",
        "修复多显示器场景下点击「断开此显示器」误报「无法断开唯一的主显示器」的问题，改用 Windows CCD SetDisplayConfig 精准断开任意副屏",
        "修复在多显示器/竖屏环境下切换分辨率、刷新率与屏幕方向时频繁报 DISP_CHANGE(-1) 的问题（改为基于 ENUM_CURRENT_SETTINGS 匹配驱动模式并以 CDS_NORESET 原子生效）",
        "修复网络配置、下拉选择器、默认应用、更新日志与引导页等所有弹窗内容溢出时无法滚轮滚动的问题",
        "修复左侧侧边栏在 115% 等非整数自定义 DPI 下选中高亮胶囊与左侧蓝条垂直偏移的问题（动画结束后直接在选中项内部渲染，任何 DPI 下 100% 居中）",
    ],
};

pub const CURRENT_CHANGELOG_TW: ChangelogEntry = ChangelogEntry {
    version: APP_VERSION,
    date: "2026-12-31",
    title: "v0.1.3 多螢幕與縮放完善、佈景主題四項補齊及 11 項修復",
    features: &[
        "顯示縮放比例同時支援「預設檔位 (100%–250%)」與「自訂縮放比例 (100%–500%)」，可自由輸入如 115%、135% 並一鍵套用或關閉自訂縮放",
        "個人化 → 佈景主題完整補齊 Windows 原生四大核心項（背景 / 色彩 / 音效 / 滑鼠游標）：新增音效配置切換與自訂提示音入口，並支援上傳本地 .cur / .ani 游標檔即時套用",
        "隱私權與安全性 → BitLocker 磁碟機加密拆分為獨立分組，支援依磁碟機直接開啟或關閉 BitLocker 加密（附進度提示）及檢視復原金鑰",
        "帳戶頁拆分為獨立的「Windows Hello (PIN / 臉部 / 指紋)」與「進階使用者帳戶與自動登入 (netplwiz)」，點擊管理 PIN / Hello 透過官方 COM 介面直達系統原生登入選項",
    ],
    optimizations: &[
        "多顯示器模式自動識別並記憶目前作用中投影版面（延伸 / 同步顯示 / 僅螢幕 1 / 僅螢幕 2），開啟頁面即正確回顯目前模式",
        "應用程式 → 預設應用程式透過官方 COM 介面 IApplicationActivationManager 直達原生預設應用程式頁（已接管 ms-settings: 時亦不循環跳回），告別僅能「僅一次」的 .html 視窗",
        "最佳化由自訂 DPI 縮放切換回預設比例時的狀態同步，選取預設比例時自動清除 Win8DpiScaling 全域覆寫",
    ],
    fixes: &[
        "修復安裝程式完成後勾選立即啟動時報「權限提升失敗 (code 740)」的問題",
        "修復多顯示器環境下點擊「中斷此顯示器」誤報「無法中斷唯一的主顯示器」的問題，改用 Windows CCD SetDisplayConfig 精準中斷副螢幕",
        "修復多顯示器與直向螢幕切換解析度、更新率及螢幕方向時報 DISP_CHANGE(-1) 的問題",
        "修復網路設定、下拉選單、預設應用程式、更新日誌與引導視窗等彈窗內容過長時無法滾動的問題",
        "修復左側側邊欄在 115% 等非整數 DPI 下選取高亮膠囊與藍色指示條垂直偏移的問題，任意 DPI 下皆完全置中",
    ],
};

pub const CURRENT_CHANGELOG_EN: ChangelogEntry = ChangelogEntry {
    version: APP_VERSION,
    date: "2026-12-31",
    title: "v0.1.3 Multi-Display & Scaling Overhaul, Full Themes & 11 Fixes",
    features: &[
        "Added Custom DPI Scaling (100%–500%, e.g., 115%, 135%) alongside Preset DPI Scaling (100%–250%) with one-click Apply and Turn Off Custom controls",
        "Completed all 4 native Windows Theme components under Personalization → Themes (Background, Colors, Sounds, Mouse Cursor): added Windows Sound Scheme switcher, Sound Events launcher, and local .cur / .ani custom cursor uploader",
        "Promoted BitLocker Drive Encryption to its own dedicated section under Privacy & Security with per-volume Enable / Disable BitLocker controls, live progress indicator, and Recovery Key viewer",
        "Split Accounts sign-in controls into dedicated Windows Hello (PIN / Face / Fingerprint) and Advanced User Accounts (netplwiz) rows, opening native Sign-in Options directly via official COM IApplicationActivationManager",
    ],
    optimizations: &[
        "Multi-display topology dropdown now detects and remembers the real active projection mode (Extend / Duplicate / PC screen only / Second screen only) across multi-monitor setups",
        "Default Apps now opens native Windows SettingsPageAppsDefaults directly via COM IApplicationActivationManager (bypassing ms-settings: interception without looping) so default app changes persist permanently instead of showing a 'Just once' .html dialog",
        "Selecting a preset DPI scale automatically clears any active Win8DpiScaling custom override cleanly",
    ],
    fixes: &[
        "Fixed installer post-install launch failing with elevation error (ShellExecuteEx code 740) by adding runascurrentuser to the Inno Setup [Run] entry",
        "Fixed Disconnect Display erroneously reporting 'Cannot disconnect the only primary display' on secondary monitors by rewriting detachment with Windows CCD SetDisplayConfig",
        "Fixed DISP_CHANGE(-1) failures when changing resolution, refresh rate, or screen orientation on multi-monitor and portrait displays",
        "Fixed vertical mouse-wheel scrolling failing inside overflowing modals (Network Adapter Config, Pickers, Default Apps, What's New, Onboarding)",
        "Fixed left sidebar active highlight pill and accent indicator drifting vertically off-center at fractional DPI scales (such as 115% DPI)",
    ],
};

pub fn changelog_for(lang: ResolvedLang) -> &'static ChangelogEntry {
    match lang {
        ResolvedLang::ZhCn => &CURRENT_CHANGELOG,
        ResolvedLang::ZhTw => &CURRENT_CHANGELOG_TW,
        ResolvedLang::EnUs => &CURRENT_CHANGELOG_EN,
    }
}

/// Parse `v0.1.3` or `0.1.3` into `(major, minor, patch)`.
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
