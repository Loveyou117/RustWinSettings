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
    date: "2026-12-30",
    title: "v0.1.1 全量设置补齐与 Win10 / Win11 深度适配",
    features: &[
        "补齐 Windows 10 & Windows 11 剩余 50 项原生设置：DPI 缩放与屏幕方向/多屏投影/HDR、麦克风与空间音效、电源模式与合盖操作、存储分类扫描、专注助手/就近共享/Miracast、重命名电脑与环境变量编辑器、蓝牙开关与原生配对、飞行模式/移动热点/静态 IPv4/流量统计",
        "个性化与应用增强：壁纸幻灯片放映、桌面/锁屏 Windows 聚焦、屏幕保护程序、任务栏自动隐藏/多屏/秒数/桌面系统图标、本地字体安装、Windows 可选功能 (DISM)、应用执行别名、应用列表按体积与安装日期排序",
        "账户、时间、游戏、辅助功能、安全与更新全覆盖：创建本地账户弹窗（可选标准/管理员）与改密换头像、原生微软账户登录弹窗、全部系统时区与 200+ 键盘布局、自动时区/夏令时/自定义 NTP、可视化日历与时钟选择器、自动 HDR/窗口化游戏优化/Xbox 网络、放大镜/讲述人/实时字幕/语音访问/指针色彩、Defender 排除项与永久开关、HVCI/UAC/BitLocker 恢复密钥、Windows 更新永久禁用、传递优化限速与 KB 补丁卸载",
        "新增独立「软件设置」分区；安装包新增安装前语言选择，并支持勾选仅接管 Win + I 或全面接管系统设置（含桌面右键显示设置/个性化）",
    ],
    optimizations: &[
        "自动识别 Windows 10 与 Windows 11 版本能力，自动隐藏不兼容的系统专属选项（如 Win10 隐藏经典右键/动态光效/自动 HDR，Win11 隐藏任务栏停靠/小图标/全屏开始）",
        "将非首屏耗时系统查询移入后台异步执行，进一步压缩冷启动与切页耗时；创建账户、应用卸载等操作改为静默后台执行并显示实时进度条",
        "侧边栏与内页选项卡加入平滑滑动指示器动效；所有输入框统一 36px 高度并内置 Windows 原生字符与长度校验；主窗口与弹窗圆角统一随设置实时联动",
        "全面规范中文文案与提示信息，全界面三语（简体中文 / 繁體中文 / English）实时切换 100% 覆盖；右下角提示支持自定义停留时长（默认 6 秒或常驻）",
    ],
    fixes: &[
        "修复侧边栏、选项卡、强调色色板及部分弹窗需要点击两次才能生效的问题，全面改为单次点击即时响应",
        "修复纯色桌面背景点击无法切换且引发界面卡顿的问题",
        "修复辅助功能界面全部 8 项 API 调用异常，使其均可正常读写系统设置",
        "修复部分中文系统下更新历史与命令输出出现 GBK 乱码的问题",
        "修复自定义 DPI（如 115%）误显为 500%、已安装 KB 补丁列表查询为空、回收站已空时误报 0x8000FFFF 错误、缺失卸载程序的应用无法清理以及 Wi-Fi 密码输入框提示文字截断等问题",
    ],
};

pub const CURRENT_CHANGELOG_TW: ChangelogEntry = ChangelogEntry {
    version: APP_VERSION,
    date: "2026-12-30",
    title: "v0.1.1 全量設定補齊與 Win10 / Win11 深度適配",
    features: &[
        "補齊 Windows 10 & Windows 11 剩餘 50 項原生設定：DPI 縮放與螢幕方向/多螢幕投影/HDR、麥克風與空間音效、電源模式與闔蓋動作、儲存空間分類掃描、專注輔助/鄰近分享/Miracast、重新命名電腦與環境變數編輯器、藍牙開關與原生配對、飛航模式/行動熱點/靜態 IPv4/流量統計",
        "個人化與應用程式增強：桌布投影片放映、桌面/鎖定畫面 Windows 焦點、螢幕保護程式、工作列自動隱藏/多螢幕/秒數/桌面系統圖示、本機字型安裝、Windows 選用功能 (DISM)、應用程式執行別名、依容量與安裝日期排序",
        "帳戶、時間、遊戲、協助工具、安全性與更新全涵蓋：建立本機帳戶彈窗（可選標準/管理員）與變更密碼/頭像、原生 Microsoft 帳戶登入視窗、全部系統時區與 200+ 鍵盤配置、自動時區/日光節約/自訂 NTP、視覺化日曆與時鐘選擇器、自動 HDR/視窗化遊戲最佳化/Xbox 網路、放大鏡/朗讀程式/即時字幕/語音存取/指標色彩、Defender 排除與永久開關、HVCI/UAC/BitLocker 復原金鑰、Windows Update 永久停用、傳遞最佳化限速與 KB 解除安裝",
        "新增獨立「軟體設定」分區；安裝程式新增安裝前語言選擇，並支援勾選僅接管 Win + I 或全面接管系統設定（含桌面右鍵顯示設定/個人化）",
    ],
    optimizations: &[
        "自動偵測 Windows 10 與 Windows 11 版本能力，自動隱藏不相容的系統專屬項目",
        "將非首屏耗時系統查詢移入背景非同步執行，進一步縮短冷啟動與切換分頁耗時；建立帳戶與解除安裝改為靜默背景執行並顯示即時進度條",
        "側邊欄與分頁加入平滑滑動指示動畫；所有輸入框統一 36px 高度並內建 Windows 原生字元與長度驗證；主視窗與彈窗圓角統一隨設定即時連動",
        "全面規範介面用語與錯誤提示，全軟體三語（簡體中文 / 繁體中文 / English）即時切換 100% 覆蓋；右下角提示支援自訂停留秒數（預設 6 秒或常駐）",
    ],
    fixes: &[
        "修復側邊欄、分頁、強調色色票及部分彈窗需要點擊兩次才能生效的問題，全面改為單次點擊即時反應",
        "修復純色桌面背景點擊無法切換且導致介面卡頓的問題",
        "修復協助工具頁面全部 8 項 API 呼叫異常，確保各項輔助功能正常讀寫系統設定",
        "修復部分中文系統下更新記錄與命令輸出出現亂碼的問題",
        "修復自訂 DPI（如 115%）誤顯為 500%、已安裝 KB 修補清單為空、資源回收筒已空時誤報 0x8000FFFF、缺少解除安裝程式的軟體無法清理及 Wi-Fi 密碼提示截斷等問題",
    ],
};

pub const CURRENT_CHANGELOG_EN: ChangelogEntry = ChangelogEntry {
    version: APP_VERSION,
    date: "2026-12-30",
    title: "v0.1.1 Complete 50-Feature Parity & Win10 / Win11 Support",
    features: &[
        "Added all 50 remaining native Windows 10 & 11 settings: DPI scaling, orientation, multi-display topology & HDR; mic volume/mute & Windows Sonic; power mode & lid/button actions; storage breakdown; Focus Assist, Nearby Sharing & Miracast; Rename PC & Environment Variables editor; Bluetooth radio & pairing; Airplane Mode, Mobile Hotspot, Static IPv4 & Data Usage",
        "Expanded Personalization & Apps: Wallpaper Slideshow, Desktop/Lockscreen Spotlight, Screen Saver, Taskbar auto-hide/multi-monitor/seconds & Desktop Icons, local font installer, DISM Optional Features, App Execution Aliases, and app sorting by Size & Install Date",
        "Expanded Accounts, Time, Gaming, Accessibility, Security & Update: local account creation modal (Standard/Admin), password/avatar management, native Microsoft account sign-in, complete timezone & 200+ keyboard layout lists, Auto Timezone/DST/Custom NTP, visual Calendar & Clock pickers, Auto HDR/Windowed Game Opt/Xbox Networking, Magnifier/Narrator/Live Captions/Voice Access/Cursor color, Defender exclusions & permanent toggle, HVCI/UAC/BitLocker recovery key, permanent Windows Update disable, Delivery Optimization limits & KB uninstaller",
        "Added dedicated App Settings page, pre-install language selector, and installer takeover modes (Win + I only or full takeover including desktop Display/Personalize context menu)",
    ],
    optimizations: &[
        "Automatic Windows 10 / 11 build capability detection hides OS-exclusive controls on unsupported builds",
        "Moved non-critical startup queries off the UI thread for faster cold launch and tab switching; account creation and app uninstallation run silently in the background with live progress bars",
        "Added smooth sliding active indicators on sidebar and tab bars; standardized all inputs to 36 px with native Windows validation rules; synchronized main window and modal corner radii",
        "100% live trilingual switching (Simplified Chinese / Traditional Chinese / English), customizable toast notification duration (default 6 s or persistent), and clearer user-facing messages",
    ],
    fixes: &[
        "Fixed double-click requirement on sidebar items, tab bars, accent color swatches, and popups so every control responds on a single click",
        "Fixed solid-color desktop background switching failing and causing UI stutter",
        "Fixed all 8 Accessibility page APIs so toggles and sliders properly read and write Windows settings",
        "Fixed GBK/UTF-8 mojibake in Windows Update history and command outputs on Chinese locales",
        "Fixed custom DPI readout (e.g. 115% showing as 500%), empty installed KB hotfix list, false 0x8000FFFF error when Recycle Bin is already empty, uninstalling apps with missing uninstallers, and truncated Wi-Fi password placeholder text",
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
