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
}

pub const CURRENT_CHANGELOG: ChangelogEntry = ChangelogEntry {
    version: APP_VERSION,
    date: "2026-12-30",
    title: "v0.1.1 全量功能补齐与 Win10 / Win11 深度适配版",
    features: &[
        "完整补齐 Windows 10 & Windows 11 全部 50 项核心设置：DPI 缩放与多屏拓扑/HDR、麦克风音量与空间音效、电源模式与合盖操作、存储分类扫描、专注助手/就近共享/Miracast、重命名电脑与环境变量编辑器、蓝牙总开关与原生配对、飞行模式/移动热点/静态 IPv4/流量统计",
        "个性化与系统维护全面增强：壁纸幻灯片放映、桌面/锁屏 Windows 聚焦、屏幕保护程序、任务栏自动隐藏/多屏/秒数/桌面系统图标、本地字体安装、Windows 可选功能 (DISM) 与应用执行别名、桌面应用按体积/日期排序",
        "安全、账户、游戏与更新全覆盖：本地账户改密与更换头像、Windows Hello/组织账户、自动时区/夏令时/自定义 NTP 与国家地区、自动 HDR/窗口化游戏优化/录屏码率/Xbox 网络诊断、放大镜/讲述人/实时字幕/语音访问/指针色彩与视觉闪烁、Defender 排除项与永久开关、内核隔离 HVCI、UAC 四档、BitLocker 恢复密钥、Windows 更新永久禁用、传递优化限速与 KB 补丁卸载",
        "新增独立「软件设置」分区、安装器前置三语选择与系统接管选项（Win + I / ms-settings: / 桌面右键菜单），以及日历日期选择器与时钟时间选择器",
    ],
    optimizations: &[
        "自动识别 Windows 10 与 Windows 11 版本能力，自动隐藏不兼容的系统专属选项（如 Win10 隐藏经典右键菜单/动态光效/自动 HDR，Win11 隐藏任务栏停靠/小图标/平板模式）",
        "全软件三语（简体中文 / 繁體中文 / English）实时切换 100% 覆盖；全部输入框统一 36px 高度并内置 Windows 原生字符与长度校验；侧边栏、选项卡、色板与弹窗全面单次点击即时响应",
        "修复纯色背景切换卡顿、全部 8 项辅助功能 API、自定义 DPI 比例误显、KB 补丁列表查询与热更新体验，并将非首屏查询移入后台使冷启动进一步提速",
    ],
};

pub const CURRENT_CHANGELOG_TW: ChangelogEntry = ChangelogEntry {
    version: APP_VERSION,
    date: "2026-12-30",
    title: "v0.1.1 全量功能補齊與 Win10 / Win11 深度適配版",
    features: &[
        "完整補齊 Windows 10 & Windows 11 全部 50 項核心設定：DPI 縮放與多螢幕拓撲/HDR、麥克風音量與空間音效、電源模式與闔蓋動作、儲存空間分類掃描、專注輔助/鄰近分享/Miracast、重新命名電腦與環境變數編輯器、藍牙總開關與原生配對、飛航模式/行動熱點/靜態 IPv4/流量統計",
        "個人化與系統維護全面增強：桌布投影片放映、桌面/鎖定畫面 Windows 焦點、螢幕保護程式、工作列自動隱藏/多螢幕/秒數/桌面系統圖示、本機字型安裝、Windows 選用功能 (DISM) 與應用程式執行別名、桌面應用依容量/日期排序",
        "安全性、帳戶、遊戲與更新全涵蓋：本機帳戶改密與更換頭像、Windows Hello/組織帳戶、自動時區/日光節約/自訂 NTP 與國家地區、自動 HDR/視窗化遊戲最佳化/錄影位元率/Xbox 網路診斷、放大鏡/朗讀程式/即時字幕/語音存取/指標色彩與視覺閃爍、Defender 排除項目與永久開關、核心隔離 HVCI、UAC 四檔、BitLocker 復原金鑰、Windows Update 永久停用、傳遞最佳化限速與 KB 修補程式解除安裝",
        "新增獨立「軟體設定」分區、安裝程式前置三語選擇與系統接管選項（Win + I / ms-settings: / 桌面右鍵選單），以及視覺化日曆與時鐘選擇器",
    ],
    optimizations: &[
        "自動偵測 Windows 10 與 Windows 11 版本能力，自動隱藏不相容的系統專屬項目",
        "全軟體三語（簡體中文 / 繁體中文 / English）即時切換 100% 覆蓋；全部輸入框統一 36px 高度並內建 Windows 原生字元驗證；側邊欄、分頁、色票與彈窗全面單次點擊即時反應",
        "修復純色背景切換卡頓、全部 8 項協助工具 API、自訂 DPI 比例顯示與 KB 修補清單查詢，並將非首屏查詢移入背景以進一步縮短冷啟動時間",
    ],
};

pub const CURRENT_CHANGELOG_EN: ChangelogEntry = ChangelogEntry {
    version: APP_VERSION,
    date: "2026-12-30",
    title: "v0.1.1 Complete 50-Feature Parity & Win10 / Win11 Release",
    features: &[
        "Added all 50 missing Windows 10 & Windows 11 Settings features: DPI scaling, orientation, multi-display topology & HDR; mic volume/mute & Windows Sonic; power mode & lid/button actions; storage breakdown; Focus Assist, Nearby Sharing & Miracast; Rename PC & Environment Variables editor; Bluetooth radio & pairing; Airplane Mode, Mobile Hotspot, Static IPv4 & Data Usage",
        "Enhanced Personalization & Apps: Wallpaper Slideshow, Desktop/Lockscreen Spotlight, Screen Saver, Taskbar auto-hide/multi-monitor/seconds & Desktop Icons, local font installer, DISM Optional Features, App Execution Aliases, and app sorting by Name/Size/Date",
        "Expanded Accounts, Time, Gaming, Accessibility, Privacy & Update: local password change & avatar, Windows Hello & Work/School, Auto Timezone/DST/Custom NTP & Region, Auto HDR/Windowed Game Opt/GameDVR bitrate/Xbox Networking, Magnifier/Narrator/Live Captions/Voice Access/Cursor color & Audio Flash, Defender exclusions & permanent toggle, HVCI, UAC levels, BitLocker recovery key, permanent Windows Update disable, Delivery Optimization limits & KB hotfix uninstaller",
        "Added dedicated App Settings page, pre-install language selector & takeover options (Win + I / ms-settings: / desktop context menu), plus visual Calendar Date and Clock Time pickers",
    ],
    optimizations: &[
        "Automatic Windows 10 / Windows 11 capability detection hides OS-exclusive controls on unsupported builds (e.g., hiding Win11 Dynamic Lighting & Auto HDR on Win10, hiding Win10 Taskbar Edge & Xbox Networking on Win11)",
        "100% live trilingual switching (Simplified Chinese / Traditional Chinese / English), uniform 36 px validated inputs following Windows rules, and capture-phase single-click response across all controls",
        "Fixed solid background switching, all 8 Accessibility APIs, custom DPI scaling readout, KB hotfix listing, and moved non-critical startup queries off the UI thread for faster cold launch",
    ],
};

pub fn changelog_for(lang: ResolvedLang) -> &'static ChangelogEntry {
    match lang {
        ResolvedLang::ZhCn => &CURRENT_CHANGELOG,
        ResolvedLang::ZhTw => &CURRENT_CHANGELOG_TW,
        ResolvedLang::EnUs => &CURRENT_CHANGELOG_EN,
    }
}

/// Parse `v0.1.2` or `0.1.2` into `(major, minor, patch)`.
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
