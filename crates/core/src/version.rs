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
    title: "v0.1.2 原生交互重构、权限提权与 18 项稳定性修复",
    features: &[
        "显示设置新增 Windows 11 风格可视化多显示器排列画布：支持按真实相对位置展示编号 1/2/…、点击选中单台显示器独立调整分辨率/刷新率/DPI/方向/HDR、方向微调与应用排列、原生屏幕编号「标识」浮窗、设为主显示器与断开显示器",
        "网络适配器重构为统一「配置」弹窗，支持「编辑 IP 设置」与「编辑 DNS 设置」双页签，完整支持自动 (DHCP)/手动切换、IPv4 与 IPv6 独立开关、首选/备用 DNS 以及 DNS over HTTPS (DoH) 加密查询",
        "个性化 → 主题新增 Windows 系统内置与自定义 .theme 视觉缩略图卡片、一键「保存当前主题」以及「鼠标光标方案」下拉切换（兼容系统内置与第三方自定义光标包）",
        "应用 → 默认应用新增原生应用内候选程序选择器弹窗，显示友好应用名称，告别老旧蓝框跳转提示",
        "账户页完善 Windows 原生「登录选项与安全策略」：新增当前账户快捷改密、仅允许 Windows Hello 无密码登录策略、睡眠唤醒重新登录下拉选择",
        "Windows 更新点击「检查更新」新增实时分段进度条与 WUA 扫描结果卡片，清晰展示检查时间及待下载更新清单",
        "安装包升级为安装阶段即授予管理员权限（PrivilegesRequired=admin），主程序内嵌完整 requireAdministrator + PerMonitorV2 清单，并通过计划任务免 UAC 弹窗提权接管 Win + I",
    ],
    optimizations: &[
        "桌面套件页改为「只读安全模式」：仅提供 Argus / Arke / Smooth 安装状态监测、一键安装、启动与打开目录，绝不修改或覆盖第三方套件的本地配置文件",
        "优化网络页面布局：移除常驻 Wi-Fi 密码栏，将「扫描 Wi-Fi」移入 Wi-Fi 分区标题栏、将「刷新 DNS 缓存」移入网络适配器分区标题栏，点击未保存的加密 Wi-Fi 连接按钮时弹出专用密码输入框",
        "应用 → 执行别名更名为「命令行别名」，并在顶部新增通俗用途说明卡片；可选功能新增「全部 / 已安装 / 可添加」筛选与快速注册表兜底",
        "辅助功能自动检测第三方自定义鼠标光标方案（如自定义光标包），展示醒目提示横幅与一键「恢复默认光标」按钮，不再静默覆盖用户的个性化光标",
        "受限注册表权限错误与系统报错信息全面本地化，不再展示原始 WIN32_ERROR(5) 报错码",
    ],
    fixes: &[
        "修复左侧侧边栏在窗口高度较小时底部项（桌面套件 / 软件设置 / 关于与更新）文字图标与选中高亮框垂直错位的问题",
        "修复断网网卡的 APIPA (169.254.x.x) 地址被误判为手动静态 IP、以及注册表空分号导致 DNS 显示异常的问题",
        "修复应用 → 可选功能列表查询为空无法安装或卸载组件的问题",
        "修复账户页「高级账户登录设置 (netplwiz)」以及辅助功能「放大镜 / 讲述人 / 语音访问」点击后报 os error 740 权限提升失败的问题",
        "修复实时字幕、放大镜、讲述人、语音访问被用户手动关闭后，软件内开关状态不会自动回落关闭的问题（新增轻量级实时进程状态同步）",
        "修复隐私与安全性中「查找我的设备」「内核隔离 (HVCI)」「开发人员模式」以及防火墙操作因权限不足报错的问题",
        "修复热更新在 Program Files 目录下因权限不足静默失败及未重启热键守护进程的问题：改为优先下载 portable.zip（体积缩小 3 倍，同步更新主程序与 rws-hotkey.exe）、无写权限时自动 UAC 提权替换并记录更新日志",
        "修复管理员窗口获焦（UIPI 拦截）、系统卡顿/休眠唤醒（Windows 静默摘钩）或窗口标题不匹配导致 Win + I 偶尔唤醒默认 Windows 设置的问题：重构 <1µs 零阻塞钩子、30 秒无缝自愈、IPC/窗口标题模糊唤醒与启动自动提权自愈",
    ],
};

pub const CURRENT_CHANGELOG_TW: ChangelogEntry = ChangelogEntry {
    version: APP_VERSION,
    date: "2026-12-31",
    title: "v0.1.2 原生互動重構、權限提權與 18 項穩定性修復",
    features: &[
        "顯示設定新增 Windows 11 風格視覺化多顯示器排列畫布：支援編號 1/2/… 選取、單獨調整解析度/更新率/DPI/方向/HDR、位置微調與套用、原生螢幕編號「識別」浮窗、設為主顯示器與中斷連線",
        "網路介面卡重構為統一「設定」彈窗，支援「編輯 IP 設定」與「編輯 DNS 設定」雙分頁，完整支援自動 (DHCP)/手動切換、IPv4/IPv6 獨立開關與 DNS over HTTPS (DoH)",
        "個人化 → 佈景主題新增 Windows 內建與自訂 .theme 縮圖卡片、一鍵儲存目前主題與「滑鼠游標方案」切換（相容系統與第三方游標包）",
        "應用程式 → 預設應用程式新增原生應用內候選選擇器彈窗，顯示友善名稱，告別舊版藍框跳轉提示",
        "帳戶頁完善 Windows 原生「登入選項與安全性原則」：新增目前帳戶變更密碼、僅允許 Windows Hello 登入開關、睡眠喚醒重新登入下拉選單",
        "Windows Update 點擊「檢查更新」新增即時分段進度條與 WUA 掃描結果卡片，清楚顯示檢查時間與可用更新清單",
        "安裝程式升級為安裝時即授予系統管理員權限，主程式內嵌 requireAdministrator + PerMonitorV2 清單，並以排程工作免 UAC 彈窗提權接管 Win + I",
    ],
    optimizations: &[
        "桌面套件頁改為「唯讀安全模式」：僅提供 Argus / Arke / Smooth 狀態監測、一鍵安裝、啟動與開啟目錄，絕不改寫第三方套件設定檔",
        "最佳化網路頁面配置：移除常駐 Wi-Fi 密碼欄，將「掃描 Wi-Fi」移至 Wi-Fi 標題列、「重新整理 DNS 快取」移至網路介面卡標題列，點擊未儲存加密 Wi-Fi 時彈出密碼視窗",
        "應用程式 → 執行別名更名為「命令列別名」並新增白話說明卡片；選用功能新增「全部 / 已安裝 / 可新增」篩選與快速登錄檔備援",
        "協助工具自動偵測自訂滑鼠游標方案並顯示提醒橫幅與一鍵「還原預設游標」，絕不靜默覆寫使用者游標",
        "全面最佳化權限不足等系統錯誤提示，不再顯示原始 WIN32_ERROR(5) 代碼",
    ],
    fixes: &[
        "修復左側側邊欄在視窗較矮時底部項目文字圖示與選取高亮框垂直錯位的問題",
        "修復斷網介面卡的 APIPA (169.254.x.x) 誤判為手動靜態 IP 以及空分號導致 DNS 顯示異常的問題",
        "修復應用程式 → 選用功能清單為空無法安裝或解除安裝的問題",
        "修復帳戶頁「進階帳戶登入設定 (netplwiz)」與協助工具「放大鏡 / 朗讀程式 / 語音存取」點擊報 os error 740 的問題",
        "修復即時字幕、放大鏡、朗讀程式、語音存取被手動關閉後，軟體內開關不會自動關閉的問題",
        "修復隱私權與安全性中「尋找我的裝置」「核心隔離 (HVCI)」「開發人員模式」及防火牆操作因權限不足報錯的問題",
        "修復熱更新在 Program Files 目錄下因權限不足靜默失敗與未重啟快速鍵背景程式的問題：改為優先下載 portable.zip 同步更新主程式與 rws-hotkey.exe、無寫入權限時自動 UAC 提權替換並記錄更新日誌",
        "修復管理員視窗獲焦（UIPI 攔截）、系統卡頓/休眠喚醒或視窗標題不符導致 Win + I 偶爾喚醒預設 Windows 設定的問題：重構 <1µs 零阻塞鉤子、30 秒無縫自癒與啟動自動提權自癒",
    ],
};

pub const CURRENT_CHANGELOG_EN: ChangelogEntry = ChangelogEntry {
    version: APP_VERSION,
    date: "2026-12-31",
    title: "v0.1.2 Native UX Overhaul, Admin Elevation & 18 Bug Fixes",
    features: &[
        "Added Windows 11-style visual multi-monitor arrangement canvas in Display settings: numbered monitor tiles (1/2/...), per-display Resolution/Refresh/DPI/Orientation/HDR, position nudging & Apply, native Win32 Identify overlays, Make Primary, and Disconnect",
        "Replaced adapter inline buttons with a unified Windows 11-style Configure modal featuring Edit IP and Edit DNS tabs, Auto (DHCP) vs Manual, independent IPv4 & IPv6 toggles, Preferred/Alternate DNS, and DNS over HTTPS (DoH)",
        "Added Windows built-in & custom .theme visual thumbnail cards, Save Current Theme, and Mouse Cursor Scheme switcher (including third-party cursor packs) under Personalization → Themes",
        "Added a native in-app Default App Picker modal with friendly app names (via AssocQueryStringW) and modern OpenWith.exe fallback for UCPD-protected associations",
        "Expanded Accounts Sign-in Options to match native Windows logic: current account Change Password, passwordless Windows Hello-only toggle, and Wake-up Require Sign-in selector",
        "Added staged live progress bar and WUA scan results card (timestamp + pending updates list) when clicking Check for Updates in Windows Update",
        "Upgraded installer to PrivilegesRequired=admin, embedded merged requireAdministrator + PerMonitorV2 manifest in RustWinSettings.exe, and added elevated logon scheduled task for seamless UAC-free Win + I takeover",
    ],
    optimizations: &[
        "Switched Desktop Suite page to read-only safe mode: monitors Argus / Arke / Smooth status, one-click installs, launches, and opens folders without ever modifying their config files",
        "Refined Network page layout: moved Scan Wi-Fi into the Wi-Fi header, moved Flush DNS Cache into the Adapters header, and replaced the permanent password row with a clean on-demand Wi-Fi password modal",
        "Renamed App Execution Aliases to Command-line Aliases with a plain-language explanation card, and added All / Installed / Available filters to Optional Features",
        "Added automatic custom mouse cursor scheme detection on the Accessibility page with a clear warning banner and one-click Restore Default Cursors button",
        "Replaced raw WIN32_ERROR(5) registry access messages with clear, localized user guidance",
    ],
    fixes: &[
        "Fixed sidebar active highlight pill misaligning vertically with bottom items (Desktop Suite / App Settings / About) on shorter window heights",
        "Fixed disconnected adapters with APIPA (169.254.x.x) addresses being misreported as manual static IPs and empty semicolon DNS entries",
        "Fixed Optional Features list appearing empty and unable to install/uninstall components",
        "Fixed os error 740 elevation failures when opening Advanced Sign-in (netplwiz), Magnifier, Narrator, and Voice Access",
        "Fixed Accessibility tool switches (Live Captions, Magnifier, Narrator, Voice Access) not turning off automatically when closed manually by the user",
        "Fixed permission errors when toggling Find My Device, Core Isolation (HVCI), Developer Mode, and Firewall settings",
        "Fixed hot-update silently failing in write-protected Program Files folders and leaving rws-hotkey.exe stopped: now prefers portable.zip (3x smaller, updates both RustWinSettings.exe and rws-hotkey.exe), auto-elevates swap script via UAC when needed, retries locks, and logs to updater.log",
        "Fixed Win + I occasionally opening stock Windows Settings when elevated windows are focused (UIPI) or after sleep/lag hook eviction: refactored to a <1µs non-blocking hook, 30s seamless hook self-healing, IPC + substring window focus, ShellExecute launch, and startup elevated daemon auto-heal",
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
