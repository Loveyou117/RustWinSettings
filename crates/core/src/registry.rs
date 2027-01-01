use crate::i18n::{ResolvedLang, t_cur, tr};
use serde::{Deserialize, Serialize};

/// Exact Windows 11 Settings top-level navigation + Suite + Software Settings + About App
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NavPage {
    Home,
    System,
    BluetoothAndDevices,
    NetworkAndInternet,
    Personalization,
    Apps,
    Accounts,
    TimeAndLanguage,
    Gaming,
    Accessibility,
    PrivacyAndSecurity,
    WindowsUpdate,
    ShellSuite,
    AppSettings,
    AboutApp,
}

impl NavPage {
    pub fn windows_pages() -> &'static [NavPage] {
        &[
            NavPage::Home,
            NavPage::System,
            NavPage::BluetoothAndDevices,
            NavPage::NetworkAndInternet,
            NavPage::Personalization,
            NavPage::Apps,
            NavPage::Accounts,
            NavPage::TimeAndLanguage,
            NavPage::Gaming,
            NavPage::Accessibility,
            NavPage::PrivacyAndSecurity,
            NavPage::WindowsUpdate,
        ]
    }

    pub fn suite_and_app_pages() -> &'static [NavPage] {
        &[NavPage::ShellSuite, NavPage::AppSettings, NavPage::AboutApp]
    }

    pub fn title(&self) -> &'static str {
        self.title_loc(ResolvedLang::ZhCn)
    }

    pub fn title_loc(&self, lang: ResolvedLang) -> &'static str {
        match self {
            NavPage::Home => tr(lang, "主页", "首頁", "Home"),
            NavPage::System => tr(lang, "系统", "系統", "System"),
            NavPage::BluetoothAndDevices => tr(lang, "蓝牙和其他设备", "藍牙與裝置", "Bluetooth & devices"),
            NavPage::NetworkAndInternet => tr(lang, "网络和 Internet", "網路和網際網路", "Network & internet"),
            NavPage::Personalization => tr(lang, "个性化", "個人化", "Personalization"),
            NavPage::Apps => tr(lang, "应用", "應用程式", "Apps"),
            NavPage::Accounts => tr(lang, "账户", "帳戶", "Accounts"),
            NavPage::TimeAndLanguage => tr(lang, "时间和语言", "時間與語言", "Time & language"),
            NavPage::Gaming => tr(lang, "游戏", "遊戲", "Gaming"),
            NavPage::Accessibility => tr(lang, "辅助功能", "協助工具", "Accessibility"),
            NavPage::PrivacyAndSecurity => tr(lang, "隐私和安全性", "隱私權與安全性", "Privacy & security"),
            NavPage::WindowsUpdate => tr(lang, "Windows 更新", "Windows Update", "Windows Update"),
            NavPage::ShellSuite => tr(lang, "桌面套件", "桌面套件", "Desktop Suite"),
            NavPage::AppSettings => tr(lang, "软件设置", "軟體設定", "App Settings"),
            NavPage::AboutApp => tr(lang, "关于与更新", "關於與更新", "About & Updates"),
        }
    }

    pub fn subtitle(&self) -> &'static str {
        self.subtitle_loc(ResolvedLang::ZhCn)
    }

    pub fn subtitle_loc(&self, lang: ResolvedLang) -> &'static str {
        match self {
            NavPage::Home => tr(
                lang,
                "查看设备状态、常用快捷开关与桌面套件概览",
                "檢視裝置狀態、常用快捷開關與桌面套件概覽",
                "Device overview, quick toggles, and desktop suite status",
            ),
            NavPage::System => tr(
                lang,
                "显示、声音、电源与电池、存储、通知与设备信息",
                "顯示器、音效、電源與電池、儲存空間、通知與裝置資訊",
                "Display, sound, power & battery, storage, notifications, and device info",
            ),
            NavPage::BluetoothAndDevices => tr(
                lang,
                "蓝牙设备、鼠标、精确式触控板、打印机与自动播放",
                "藍牙裝置、滑鼠、精確式觸控板、印表機與自動播放",
                "Bluetooth devices, mouse, precision touchpad, printers, and AutoPlay",
            ),
            NavPage::NetworkAndInternet => tr(
                lang,
                "Wi-Fi、以太网、VPN、系统代理与 DNS 设置",
                "Wi-Fi、乙太網路、VPN、系統代理與 DNS 設定",
                "Wi-Fi, Ethernet, VPN, system proxy, and DNS servers",
            ),
            NavPage::Personalization => tr(
                lang,
                "背景、颜色、主题、锁屏界面、任务栏、开始菜单与字体",
                "背景、色彩、佈景主題、鎖定畫面、工作列、開始功能表與字型",
                "Background, colors, themes, lock screen, taskbar, Start, and fonts",
            ),
            NavPage::Apps => tr(
                lang,
                "启动项、桌面应用、商店应用、系统服务与默认应用",
                "啟動項目、桌面應用程式、市集應用程式、系統服務與預設應用程式",
                "Startup apps, installed apps, Store apps, services, and defaults",
            ),
            NavPage::Accounts => tr(
                lang,
                "Microsoft 账户、本机用户管理、登录选项与动态锁",
                "Microsoft 帳戶、本機使用者管理、登入選項與動態鎖定",
                "Microsoft account, local user management, sign-in options, and dynamic lock",
            ),
            NavPage::TimeAndLanguage => tr(
                lang,
                "日期与时间、全部系统时区、语言与键盘布局、语音识别",
                "日期與時間、完整系統時區、語言與鍵盤配置、語音辨識",
                "Date & time, all system time zones, language & keyboard layouts, and speech",
            ),
            NavPage::Gaming => tr(
                lang,
                "游戏模式、录屏帧率、硬件加速与图形性能首选项",
                "遊戲模式、錄影幀率、硬體加速與圖形效能喜好設定",
                "Game Mode, capture settings, HAGS, VRR, and per-app GPU preferences",
            ),
            NavPage::Accessibility => tr(
                lang,
                "文本缩放、颜色滤镜、光标大小、动效与键盘辅助",
                "文字縮放、色彩濾鏡、游標大小、視覺效果與鍵盤輔助",
                "Text scaling, color filters, cursor size, visual effects, and keyboard",
            ),
            NavPage::PrivacyAndSecurity => tr(
                lang,
                "Windows 安全中心与防护控制、防火墙、应用权限与开发者选项",
                "Windows 安全性與防護控制、防火牆、應用程式權限與開發人員選項",
                "Windows Security & Defender controls, firewall, app permissions, and developer options",
            ),
            NavPage::WindowsUpdate => tr(
                lang,
                "检查更新、暂停或禁用更新、更新历史记录与使用时段",
                "檢查更新、暫停或停用更新、更新記錄與使用時段",
                "Check updates, pause or disable updates, update history, and active hours",
            ),
            NavPage::ShellSuite => tr(
                lang,
                "一键安装、检测并配置 Argus、Arke 与 Smooth 桌面套件",
                "一鍵安裝、偵測並設定 Argus、Arke 與 Smooth 桌面套件",
                "Install, monitor, and configure Argus, Arke, and Smooth",
            ),
            NavPage::AppSettings => tr(
                lang,
                "配置软件外观与圆角、界面语言、提示停留时长、开机自启与系统入口接管",
                "設定軟體外觀與圓角、介面語言、提示停留時間、開機自動啟動與系統入口接管",
                "Customize app appearance, language, notification duration, startup, and system takeover",
            ),
            NavPage::AboutApp => tr(
                lang,
                "版本信息、在线更新、更新日志与开源许可",
                "版本資訊、線上更新、更新記錄與開源授權",
                "Version details, online updates, changelog, and open-source license",
            ),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingsRoute {
    pub page: NavPage,
    pub sub_tab: Option<&'static str>,
}

pub fn route_ms_settings_full(uri: &str) -> SettingsRoute {
    let u = uri.trim().to_lowercase();
    let rest = u.strip_prefix("ms-settings:").unwrap_or(&u);
    if rest.is_empty() || rest == "home" {
        SettingsRoute { page: NavPage::Home, sub_tab: None }
    } else if rest.starts_with("display") || rest.starts_with("nightlight") {
        SettingsRoute { page: NavPage::System, sub_tab: Some("display") }
    } else if rest.starts_with("sound") || rest.starts_with("apps-volume") {
        SettingsRoute { page: NavPage::System, sub_tab: Some("sound") }
    } else if rest.starts_with("powersleep") || rest.starts_with("batterysaver") {
        SettingsRoute { page: NavPage::System, sub_tab: Some("power") }
    } else if rest.starts_with("storagesense") {
        SettingsRoute { page: NavPage::System, sub_tab: Some("storage") }
    } else if rest.starts_with("notifications")
        || rest.starts_with("quiethours")
        || rest.starts_with("multitasking")
        || rest.starts_with("clipboard")
        || rest.starts_with("remotedesktop")
    {
        SettingsRoute { page: NavPage::System, sub_tab: Some("extras") }
    } else if rest.starts_with("about")
        || rest.starts_with("recovery")
        || rest.starts_with("activation")
    {
        SettingsRoute { page: NavPage::System, sub_tab: Some("about") }
    } else if rest.starts_with("bluetooth")
        || rest.starts_with("connecteddevices")
        || rest.starts_with("printers")
        || rest.starts_with("mousetouchpad")
        || rest.starts_with("devices-")
        || rest.starts_with("autoplay")
        || rest.starts_with("usb")
    {
        SettingsRoute { page: NavPage::BluetoothAndDevices, sub_tab: None }
    } else if rest.starts_with("network") || rest.starts_with("datausage") {
        SettingsRoute { page: NavPage::NetworkAndInternet, sub_tab: None }
    } else if rest.starts_with("colors") || rest.starts_with("personalization-colors") {
        SettingsRoute { page: NavPage::Personalization, sub_tab: Some("colors") }
    } else if rest.starts_with("themes") {
        SettingsRoute { page: NavPage::Personalization, sub_tab: Some("themes") }
    } else if rest.starts_with("lockscreen") {
        SettingsRoute { page: NavPage::Personalization, sub_tab: Some("lockscreen") }
    } else if rest.starts_with("taskbar") || rest.starts_with("personalization-start") {
        SettingsRoute { page: NavPage::Personalization, sub_tab: Some("taskbar") }
    } else if rest.starts_with("fonts") {
        SettingsRoute { page: NavPage::Personalization, sub_tab: Some("fonts") }
    } else if rest.starts_with("personalization") {
        SettingsRoute { page: NavPage::Personalization, sub_tab: Some("background") }
    } else if rest.starts_with("startupapps") {
        SettingsRoute { page: NavPage::Apps, sub_tab: Some("startup") }
    } else if rest.starts_with("defaultapps") {
        SettingsRoute { page: NavPage::Apps, sub_tab: Some("defaults") }
    } else if rest.starts_with("appsfeatures")
        || rest.starts_with("optionalfeatures")
        || rest.starts_with("maps")
    {
        SettingsRoute { page: NavPage::Apps, sub_tab: Some("installed") }
    } else if rest.starts_with("yourinfo")
        || rest.starts_with("emailandaccounts")
        || rest.starts_with("signinoptions")
        || rest.starts_with("otherusers")
        || rest.starts_with("workplace")
        || rest.starts_with("sync")
    {
        SettingsRoute { page: NavPage::Accounts, sub_tab: None }
    } else if rest.starts_with("dateandtime")
        || rest.starts_with("regionlanguage")
        || rest.starts_with("typing")
        || rest.starts_with("speech")
    {
        SettingsRoute { page: NavPage::TimeAndLanguage, sub_tab: None }
    } else if rest.starts_with("gaming") {
        SettingsRoute { page: NavPage::Gaming, sub_tab: None }
    } else if rest.starts_with("easeofaccess") {
        SettingsRoute { page: NavPage::Accessibility, sub_tab: None }
    } else if rest.starts_with("privacy")
        || rest.starts_with("windowsdefender")
        || rest.starts_with("developers")
        || rest.starts_with("findmydevice")
    {
        SettingsRoute { page: NavPage::PrivacyAndSecurity, sub_tab: None }
    } else if rest.starts_with("windowsupdate") || rest.starts_with("delivery-optimization") {
        SettingsRoute { page: NavPage::WindowsUpdate, sub_tab: None }
    } else if rest.starts_with("rws-appsettings") || rest.starts_with("app-settings") {
        SettingsRoute { page: NavPage::AppSettings, sub_tab: Some("appearance") }
    } else {
        SettingsRoute { page: NavPage::Home, sub_tab: None }
    }
}

pub fn route_ms_settings_uri(uri: &str) -> NavPage {
    route_ms_settings_full(uri).page
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuickActionKind {
    Navigate(NavPage),
    ToggleDarkMode,
    ToggleProxy,
    ToggleClassicContextMenu,
    ToggleMute,
    ToggleGameMode,
    ToggleNightLight,
    ToggleSmoothTaskbar,
    RestartSmooth,
    LaunchArgus,
    LaunchArke,
    OpenOnboarding,
    OpenWhatsNew,
    CheckUpdates,
}

#[derive(Debug, Clone)]
pub struct SettingItem {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub category: &'static str,
    pub keywords: &'static [&'static str],
    pub action: QuickActionKind,
}

#[derive(Debug, Clone)]
pub struct SearchResult {
    pub item: SettingItem,
    pub score: i32,
}

pub fn catalog() -> Vec<SettingItem> {
    let quick = t_cur("快捷开关", "快捷開關", "Quick Action");
    let about_cat = t_cur("关于与更新", "關於與更新", "About & Updates");
    let suite_cat = t_cur("桌面套件", "桌面套件", "Desktop Suite");
    vec![
        SettingItem {
            id: "act.dark",
            title: t_cur("切换深色 / 浅色模式", "切換深色 / 淺色模式", "Toggle Dark / Light Mode"),
            description: t_cur("立即切换 Windows 系统与应用的亮暗主题", "立即切換 Windows 系統與應用程式的明暗佈景主題", "Switch Windows and app color mode immediately"),
            category: quick,
            keywords: &["dark", "light", "theme", "深色", "浅色", "主题", "暗黑", "深淺", "淺色", "佈景主題"],
            action: QuickActionKind::ToggleDarkMode,
        },
        SettingItem {
            id: "act.proxy",
            title: t_cur("切换系统代理开关", "切換系統 Proxy 開關", "Toggle System Proxy"),
            description: t_cur("立即开启或关闭 Windows 系统网络代理", "立即開啟或關閉 Windows 系統網路 Proxy", "Enable or disable the Windows HTTP proxy immediately"),
            category: quick,
            keywords: &["proxy", "代理", "网络", "http", "代理伺服器", "網路"],
            action: QuickActionKind::ToggleProxy,
        },
        SettingItem {
            id: "act.mute",
            title: t_cur("切换系统静音", "切換系統靜音", "Toggle System Mute"),
            description: t_cur("立即静音或恢复系统主输出音量", "立即靜音或恢復系統主輸出音量", "Mute or unmute the master output volume"),
            category: quick,
            keywords: &["mute", "sound", "audio", "volume", "静音", "声音", "音量", "靜音", "聲音"],
            action: QuickActionKind::ToggleMute,
        },
        SettingItem {
            id: "act.nightlight",
            title: t_cur("切换夜间模式", "切換夜間光線", "Toggle Night Light"),
            description: t_cur("开启或关闭夜间模式色温过滤", "開啟或關閉夜間光線色溫過濾", "Turn blue-light color temperature filter on or off"),
            category: quick,
            keywords: &["night", "light", "blue", "gamma", "夜间", "护眼", "蓝光", "夜間", "護眼", "藍光"],
            action: QuickActionKind::ToggleNightLight,
        },
        SettingItem {
            id: "act.classic_menu",
            title: t_cur("切换经典完整右键菜单", "切換經典完整右鍵選單", "Toggle Classic Context Menu"),
            description: t_cur("恢复完整桌面右键菜单，无需二次展开", "還原完整桌面右鍵選單，無需二次展開", "Restore the full desktop right-click menu on Windows 11"),
            category: quick,
            keywords: &["context", "menu", "right", "右键", "经典", "菜单", "右鍵", "經典", "選單"],
            action: QuickActionKind::ToggleClassicContextMenu,
        },
        SettingItem {
            id: "act.game",
            title: t_cur("切换 Windows 游戏模式", "切換 Windows 遊戲模式", "Toggle Windows Game Mode"),
            description: t_cur("开启或关闭游戏优化调度", "開啟或關閉遊戲最佳化排程", "Optimize Windows scheduling for gaming"),
            category: quick,
            keywords: &["game", "gaming", "fps", "游戏", "遊戲"],
            action: QuickActionKind::ToggleGameMode,
        },
        SettingItem {
            id: "act.update",
            title: t_cur("检查新版本更新", "檢查新版本更新", "Check for App Updates"),
            description: t_cur("检测并获取软件最新版本更新", "偵測並取得軟體最新版本更新", "Check GitHub Releases for a newer version"),
            category: about_cat,
            keywords: &["update", "upgrade", "version", "github", "更新", "升级", "版本", "热更新", "升級", "熱更新"],
            action: QuickActionKind::CheckUpdates,
        },
        SettingItem {
            id: "act.whatsnew",
            title: t_cur("查看当前版本更新日志", "檢視目前版本更新記錄", "View Release Notes"),
            description: t_cur("展示当前版本的新增功能与优化改进", "顯示目前版本的新增功能與最佳化改進", "Show new features and improvements in this version"),
            category: about_cat,
            keywords: &["changelog", "whatsnew", "release", "更新日志", "更新内容", "更新日誌", "更新內容"],
            action: QuickActionKind::OpenWhatsNew,
        },
        SettingItem {
            id: "act.onboarding",
            title: t_cur("重新运行初始设置向导", "重新執行初始設定精靈", "Re-run Setup Wizard"),
            description: t_cur("重新配置软件外观、窗口材质与快捷键接管", "重新設定軟體外觀、視窗材質與快捷鍵接管", "Reconfigure app appearance, material, and shortcut takeover"),
            category: about_cat,
            keywords: &["onboarding", "wizard", "guide", "引导", "向导", "精靈", "引導"],
            action: QuickActionKind::OpenOnboarding,
        },
        SettingItem {
            id: "nav.home",
            title: t_cur("主页", "首頁", "Home"),
            description: t_cur("设备概览、桌面套件状态与常用快捷开关", "裝置概覽、桌面套件狀態與常用快捷開關", "Device overview, desktop suite status, and quick toggles"),
            category: t_cur("导航", "導覽", "Navigation"),
            keywords: &["home", "主页", "首页", "概览", "首頁", "概覽"],
            action: QuickActionKind::Navigate(NavPage::Home),
        },
        SettingItem {
            id: "nav.system",
            title: t_cur("系统（显示 · 声音 · 电源 · 存储 · 恢复）", "系統（顯示器 · 音效 · 電源 · 儲存空間 · 復原）", "System (Display · Sound · Power · Storage · Recovery)"),
            description: t_cur("管理显示器分辨率、刷新率、夜间模式、音量合成器、电源与存储", "管理顯示器解析度、更新率、夜間光線、音量混音器、電源與儲存空間", "Manage resolution, refresh rate, Night Light, volume mixer, power, and storage"),
            category: t_cur("系统", "系統", "System"),
            keywords: &["system",
                "display",
                "resolution",
                "refresh",
                "brightness",
                "nightlight",
                "sound",
                "mixer",
                "audio",
                "power",
                "sleep",
                "storage",
                "clipboard",
                "rdp",
                "about",
                "recovery",
                "dpi",
                "scale",
                "hdr",
                "orientation",
                "portrait",
                "mic",
                "microphone",
                "sonic",
                "lid",
                "battery",
                "focus",
                "dnd",
                "nearby",
                "miracast",
                "rename",
                "env",
                "environment",
                "reset",
                "显示",
                "分辨率",
                "缩放",
                "旋转",
                "多屏",
                "刷新率",
                "亮度",
                "声音",
                "麦克风",
                "空间音效",
                "音量合成器",
                "电源",
                "合盖",
                "节电模式",
                "睡眠",
                "存储",
                "分类",
                "专注助手",
                "免打扰",
                "就近共享",
                "投影",
                "重命名",
                "环境变量",
                "剪贴板",
                "远程桌面",
                "恢复",
                "重置此电脑",
                "激活",
                "顯示",
                "解析度",
                "縮放",
                "旋轉",
                "多螢幕",
                "更新率",
                "聲音",
                "麥克風",
                "空間音效",
                "電源",
                "闔蓋",
                "省電模式",
                "儲存體",
                "分類",
                "專注助手",
                "勿擾模式",
                "就近共用",
                "重新命名",
                "環境變數",
                "剪貼簿",
                "遠端桌面",
                "復原",
                "重設此電腦",
                "啟用"],
            action: QuickActionKind::Navigate(NavPage::System),
        },
        SettingItem {
            id: "nav.bluetooth",
            title: t_cur("蓝牙和其他设备（蓝牙 · 鼠标 · 触控板 · 打印机）", "藍牙與裝置（藍牙 · 滑鼠 · 觸控板 · 印表機）", "Bluetooth & devices (Bluetooth · Mouse · Touchpad · Printers)"),
            description: t_cur("蓝牙设备扫描与管理、鼠标指针、精确触控板与打印机", "藍牙裝置掃描與管理、滑鼠指標、精確式觸控板與印表機", "Bluetooth discovery, mouse pointer, precision touchpad, and printers"),
            category: t_cur("设备", "裝置", "Devices"),
            keywords: &["bluetooth",
                "mouse",
                "touchpad",
                "printer",
                "autoplay",
                "usb",
                "camera",
                "scanner",
                "pen",
                "ink",
                "pair",
                "蓝牙",
                "配对",
                "开关",
                "鼠标",
                "触控板",
                "打印机",
                "自动播放",
                "摄像头",
                "扫描仪",
                "手写笔",
                "设备",
                "藍牙",
                "配對",
                "開關",
                "滑鼠",
                "觸控板",
                "印表機",
                "自動播放",
                "攝影機",
                "掃描器",
                "手寫筆",
                "裝置"],
            action: QuickActionKind::Navigate(NavPage::BluetoothAndDevices),
        },
        SettingItem {
            id: "nav.network",
            title: t_cur("网络和 Internet（WLAN · 以太网 · 代理 · DNS · VPN）", "網路和網際網路（Wi-Fi · 乙太網路 · Proxy · DNS · VPN）", "Network & internet (Wi-Fi · Ethernet · Proxy · DNS · VPN)"),
            description: t_cur("扫描并连接无线网络、管理 VPN、系统代理与 DNS 服务器", "掃描並連線無線網路、管理 VPN、系統 Proxy 與 DNS 伺服器", "Scan and connect to Wi-Fi, manage VPNs, proxy, and DNS servers"),
            category: t_cur("网络", "網路", "Network"),
            keywords: &["network",
                "wifi",
                "wlan",
                "ethernet",
                "proxy",
                "dns",
                "vpn",
                "airplane",
                "hotspot",
                "static",
                "ipv4",
                "dhcp",
                "metered",
                "data",
                "usage",
                "reset",
                "网络",
                "无线",
                "飞行模式",
                "移动热点",
                "静态ip",
                "按流量计费",
                "数据使用量",
                "网络重置",
                "代理",
                "网卡",
                "網路",
                "無線",
                "飛航模式",
                "行動熱點",
                "靜態 IP",
                "依流量計費",
                "資料使用量",
                "網路重設",
                "代理伺服器",
                "網路卡"],
            action: QuickActionKind::Navigate(NavPage::NetworkAndInternet),
        },
        SettingItem {
            id: "nav.personalization",
            title: t_cur("个性化（背景 · 颜色 · 主题 · 锁屏 · 任务栏 · 字体）", "個人化（背景 · 色彩 · 佈景主題 · 鎖定畫面 · 工作列 · 字型）", "Personalization (Background · Colors · Themes · Lock screen · Taskbar · Fonts)"),
            description: t_cur("设置桌面壁纸与纯色背景、Windows 颜色与强调色、锁屏界面、任务栏与字体", "設定桌面桌布與純色背景、Windows 色彩與強調色、鎖定畫面、工作列與字型", "Configure wallpaper & solid colors, Windows colors, lock screen, taskbar, and fonts"),
            category: t_cur("个性化", "個人化", "Personalization"),
            keywords: &["personalization",
                "wallpaper",
                "lockscreen",
                "fonts",
                "color",
                "theme",
                "taskbar",
                "slideshow",
                "spotlight",
                "screensaver",
                "autohide",
                "seconds",
                "desktop",
                "icons",
                "lighting",
                "rgb",
                "个性化",
                "壁纸",
                "幻灯片",
                "聚焦",
                "屏保",
                "锁屏",
                "字体",
                "安装字体",
                "主题",
                "任务栏",
                "自动隐藏",
                "秒数",
                "桌面图标",
                "动态光效",
                "强调色",
                "右键菜单",
                "個人化",
                "桌布",
                "投影片",
                "聚光燈",
                "螢幕保護程式",
                "鎖定畫面",
                "字型",
                "安裝字型",
                "佈景主題",
                "工作列",
                "自動隱藏",
                "秒數",
                "桌面圖示",
                "動態光效",
                "強調色",
                "右鍵選單"],
            action: QuickActionKind::Navigate(NavPage::Personalization),
        },
        SettingItem {
            id: "nav.app_settings",
            title: t_cur("软件设置（外观与圆角 · 语言 · 提示时长 · 开机自启 · 接管）", "軟體設定（外觀與圓角 · 語言 · 提示時間 · 開機自啟 · 接管）", "App Settings (Appearance · Radius · Language · Toast · Startup · Takeover)"),
            description: t_cur("自定义本软件主题、窗口材质、0–24px 主页面圆角、界面语言、提示时长与系统接管", "自訂本軟體佈景主題、視窗材質、0–24px 圓角、介面語言、提示時間與系統接管", "Customize theme, backdrop material, 0–24 px radius, language, toast duration, and takeover"),
            category: t_cur("软件设置", "軟體設定", "App Settings"),
            keywords: &["app",
                "settings",
                "appearance",
                "mica",
                "acrylic",
                "radius",
                "language",
                "toast",
                "autostart",
                "win+i",
                "软件设置",
                "软件外观",
                "圆角",
                "r角",
                "云母",
                "亚克力",
                "语言",
                "提示时间",
                "开机自启",
                "接管",
                "軟體設定",
                "軟體外觀",
                "圓角",
                "雲母",
                "壓克力",
                "語言",
                "提示時間",
                "開機自動啟動"],
            action: QuickActionKind::Navigate(NavPage::AppSettings),
        },
        SettingItem {
            id: "nav.apps",
            title: t_cur("应用（启动项 · 已安装应用 · 商店应用 · 系统服务）", "應用程式（啟動項目 · 已安裝應用 · 市集應用 · 系統服務）", "Apps (Startup · Installed Apps · Store Apps · Services)"),
            description: t_cur("管理已安装软件卸载、开机自启项、系统服务与默认应用", "管理已安裝軟體解除安裝、開機啟動項目、系統服務與預設應用程式", "Uninstall installed apps, manage startup items, services, and defaults"),
            category: t_cur("应用", "應用程式", "Apps"),
            keywords: &["apps",
                "uwp",
                "msix",
                "uninstall",
                "startup",
                "services",
                "default",
                "optional",
                "dism",
                "alias",
                "aliases",
                "sort",
                "size",
                "应用",
                "商店",
                "卸载",
                "启动",
                "服务",
                "默认应用",
                "可选功能",
                "执行别名",
                "排序",
                "應用程式",
                "市集",
                "解除安裝",
                "啟動",
                "服務",
                "預設應用程式",
                "選用功能",
                "執行別名"],
            action: QuickActionKind::Navigate(NavPage::Apps),
        },
        SettingItem {
            id: "nav.accounts",
            title: t_cur("账户（本地用户 · 登录选项 · 动态锁）", "帳戶（本機使用者 · 登入選項 · 動態鎖定）", "Accounts (Local Users · Sign-in Options · Dynamic Lock)"),
            description: t_cur("查看与创建本地账户、登录 Microsoft 账户、动态锁、锁屏与注销", "檢視與建立本機帳戶、登入 Microsoft 帳戶、動態鎖定、鎖定畫面與登出", "Manage local users, sign in with Microsoft account, dynamic lock, and sign out"),
            category: t_cur("账户", "帳戶", "Accounts"),
            keywords: &["accounts",
                "user",
                "lock",
                "login",
                "microsoft",
                "password",
                "avatar",
                "picture",
                "hello",
                "pin",
                "netplwiz",
                "work",
                "school",
                "账户",
                "用户",
                "改密",
                "密码",
                "头像",
                "锁屏",
                "登录",
                "工作账户",
                "帳戶",
                "使用者",
                "變更密碼",
                "密碼",
                "頭像",
                "鎖定畫面",
                "登入",
                "工作帳戶"],
            action: QuickActionKind::Navigate(NavPage::Accounts),
        },
        SettingItem {
            id: "nav.time",
            title: t_cur("时间和语言（时区 · 时间同步 · 键盘输入法 · 语音）", "時間與語言（時區 · 時間同步 · 鍵盤輸入法 · 語音）", "Time & language (Time Zone · NTP Sync · Keyboards · Speech)"),
            description: t_cur("切换系统时区、同步网络时间、管理输入法布局与键入选项", "切換系統時區、同步網路時間、管理輸入法配置與輸入選項", "Change time zones, sync NTP time, manage keyboard layouts and typing"),
            category: t_cur("时间和语言", "時間與語言", "Time & Language"),
            keywords: &["time",
                "date",
                "timezone",
                "dst",
                "ntp",
                "country",
                "region",
                "format",
                "language",
                "keyboard",
                "ime",
                "speech",
                "时间",
                "时区",
                "夏令时",
                "国家",
                "地区",
                "区域格式",
                "语言",
                "键盘",
                "输入法",
                "语音",
                "時間",
                "時區",
                "日光節約時間",
                "國家",
                "地區",
                "區域格式",
                "語言",
                "鍵盤",
                "輸入法",
                "語音"],
            action: QuickActionKind::Navigate(NavPage::TimeAndLanguage),
        },
        SettingItem {
            id: "nav.gaming",
            title: t_cur("游戏（游戏模式 · Game Bar · 显卡性能偏好）", "遊戲（遊戲模式 · Game Bar · 顯示卡效能偏好）", "Gaming (Game Mode · Game Bar · GPU Preferences)"),
            description: t_cur("配置游戏调度、录屏与各应用程序图形性能偏好", "設定遊戲排程、錄影與各應用程式圖形效能喜好設定", "Configure Game Mode, capture settings, HAGS, VRR, and per-app GPU preferences"),
            category: t_cur("游戏", "遊戲", "Gaming"),
            keywords: &["gaming",
                "gpu",
                "hags",
                "vrr",
                "gamebar",
                "dvr",
                "autohdr",
                "hdr",
                "windowed",
                "captures",
                "bitrate",
                "xbox",
                "teredo",
                "游戏",
                "显卡",
                "独显",
                "硬件加速",
                "自动hdr",
                "窗口化",
                "录屏",
                "码率",
                "网络",
                "遊戲",
                "顯示卡",
                "獨立顯示卡",
                "硬體加速",
                "自動hdr",
                "視窗化",
                "錄影",
                "位元率",
                "網路"],
            action: QuickActionKind::Navigate(NavPage::Gaming),
        },
        SettingItem {
            id: "nav.accessibility",
            title: t_cur("辅助功能（文本缩放 · 颜色滤镜 · 键盘辅助 · 视觉效果）", "協助工具（文字縮放 · 色彩濾鏡 · 鍵盤輔助 · 視覺效果）", "Accessibility (Text Size · Color Filters · Keyboard · Effects)"),
            description: t_cur("调整文本大小、鼠标指针尺寸、颜色滤镜、单声道音频、粘滞键与动画", "調整文字大小、滑鼠指標大小、色彩濾鏡、單聲道音訊、相黏鍵與動畫", "Adjust text size, cursor size, color filters, mono audio, sticky keys, and animations"),
            category: t_cur("辅助功能", "協助工具", "Accessibility"),
            keywords: &["accessibility",
                "filter",
                "sticky",
                "contrast",
                "scale",
                "animation",
                "mono",
                "cursor",
                "magnifier",
                "narrator",
                "captions",
                "voice",
                "flash",
                "辅助",
                "滤镜",
                "色盲",
                "粘滞键",
                "高对比度",
                "字体缩放",
                "动画",
                "单声道",
                "指针",
                "放大镜",
                "讲述人",
                "实时字幕",
                "语音访问",
                "闪烁",
                "協助工具",
                "濾鏡",
                "黏滯鍵",
                "高對比",
                "字型縮放",
                "動畫",
                "單聲道",
                "指標",
                "放大鏡",
                "朗讀程式",
                "即時字幕",
                "語音存取",
                "閃爍"],
            action: QuickActionKind::Navigate(NavPage::Accessibility),
        },
        SettingItem {
            id: "nav.privacy",
            title: t_cur("隐私和安全性（防火墙 · 安全扫描 · 应用权限 · 开发者）", "隱私權與安全性（防火牆 · 安全掃描 · 應用權限 · 開發人員）", "Privacy & security (Firewall · Defender · Permissions · Developer)"),
            description: t_cur("管理 Defender 防护、防火墙配置、应用权限与开发者模式", "管理 Defender 防護、防火牆設定、應用程式權限與開發人員模式", "Manage Windows Defender, firewall profiles, app permissions, and Developer Mode"),
            category: t_cur("隐私和安全", "隱私與安全", "Privacy & Security"),
            keywords: &["privacy",
                "security",
                "defender",
                "exclusion",
                "hvci",
                "core",
                "isolation",
                "uac",
                "bitlocker",
                "recovery",
                "find",
                "firewall",
                "developer",
                "camera",
                "microphone",
                "location",
                "隐私",
                "安全",
                "排除项",
                "白名单",
                "内核隔离",
                "内存完整性",
                "加密",
                "恢复密钥",
                "查找我的设备",
                "防火墙",
                "扫描",
                "开发者",
                "相机",
                "麦克风",
                "定位",
                "隱私權",
                "安全性",
                "排除項目",
                "白名單",
                "核心隔離",
                "記憶體完整性",
                "修復金鑰",
                "尋找我的裝置",
                "防火牆",
                "掃描",
                "開發者",
                "相機",
                "麥克風"],
            action: QuickActionKind::Navigate(NavPage::PrivacyAndSecurity),
        },
        SettingItem {
            id: "nav.update",
            title: t_cur("Windows 更新（检查更新 · 更新历史 · 暂停更新 · 使用时段）", "Windows Update（檢查更新 · 更新記錄 · 暫停更新 · 使用時段）", "Windows Update (Check Updates · History · Pause · Active Hours)"),
            description: t_cur("检查系统更新、浏览更新历史记录、暂停或禁用更新与设置使用时段", "檢查系統更新、瀏覽更新記錄、暫停或停用更新與設定使用時段", "Check updates, inspect update history, pause/disable updates, and set active hours"),
            category: t_cur("Windows 更新", "Windows Update", "Windows Update"),
            keywords: &["update",
                "wua",
                "history",
                "pause",
                "delivery",
                "p2p",
                "active",
                "kb",
                "hotfix",
                "uninstall",
                "metered",
                "bandwidth",
                "insider",
                "更新",
                "历史",
                "补丁",
                "卸载补丁",
                "限速",
                "按流量计费",
                "预览体验",
                "暂停更新",
                "使用时段",
                "传递优化",
                "歷程記錄",
                "修補程式",
                "解除安裝修補程式",
                "依流量計費",
                "預覽體驗",
                "暫停更新",
                "使用時段",
                "傳遞最佳化"],
            action: QuickActionKind::Navigate(NavPage::WindowsUpdate),
        },
        SettingItem {
            id: "nav.suite",
            title: t_cur("桌面套件（Argus · Arke · Smooth 一键安装与配置）", "桌面套件（Argus · Arke · Smooth 一鍵安裝與設定）", "Desktop Suite (Argus · Arke · Smooth Install & Config)"),
            description: t_cur("检测、一键下载安装并调优 Argus、Arke 与 Smooth 桌面组件", "偵測、一鍵下載安裝並調校 Argus、Arke 與 Smooth 桌面元件", "Detect, install, and tune Argus, Arke, and Smooth desktop utilities"),
            category: suite_cat,
            keywords: &["rust",
                "suite",
                "argus",
                "arke",
                "smooth",
                "install",
                "套件",
                "安装",
                "备份",
                "安裝",
                "備份"],
            action: QuickActionKind::Navigate(NavPage::ShellSuite),
        },
        SettingItem {
            id: "nav.about",
            title: t_cur("关于与更新", "關於與更新", "About & Updates"),
            description: t_cur("查看软件版本信息、检查在线更新与浏览版本更新日志", "檢視軟體版本資訊、檢查線上更新與瀏覽版本更新記錄", "Inspect version info, check online updates, and view changelog"),
            category: about_cat,
            keywords: &["about", "version", "mit", "github", "update", "关于", "版本", "热更新", "關於", "熱更新"],
            action: QuickActionKind::Navigate(NavPage::AboutApp),
        },
        SettingItem {
            id: "suite.smooth_restart",
            title: t_cur("重启 Smooth 任务栏", "重新啟動 Smooth 工作列", "Restart Smooth Taskbar"),
            description: t_cur("重新加载配置并启动 Smooth 任务栏", "重新載入設定並啟動 Smooth 工作列", "Reload configuration and restart Smooth taskbar"),
            category: suite_cat,
            keywords: &["smooth", "restart", "重启", "重载", "重新啟動", "重新載入"],
            action: QuickActionKind::RestartSmooth,
        },
        SettingItem {
            id: "suite.argus",
            title: t_cur("启动 Argus 任务管理器", "啟動 Argus 工作管理員", "Launch Argus Task Manager"),
            description: t_cur("立即打开 Argus 任务管理器", "立即開啟 Argus 工作管理員", "Open Argus Task Manager immediately"),
            category: suite_cat,
            keywords: &["argus", "taskmgr", "任务管理器", "工作管理員"],
            action: QuickActionKind::LaunchArgus,
        },
        SettingItem {
            id: "suite.arke",
            title: t_cur("启动 Arke 资源管理器", "啟動 Arke 檔案總管", "Launch Arke File Explorer"),
            description: t_cur("立即打开 Arke 文件资源管理器", "立即開啟 Arke 檔案總管", "Open Arke File Explorer immediately"),
            category: suite_cat,
            keywords: &["arke", "explorer", "资源管理器", "檔案總管"],
            action: QuickActionKind::LaunchArke,
        },
    ]
}

pub fn search_catalog(query: &str) -> Vec<SearchResult> {
    let q = query.trim().to_lowercase();
    let items = catalog();
    if q.is_empty() {
        return items
            .into_iter()
            .map(|item| SearchResult { item, score: 100 })
            .collect();
    }

    let mut results = Vec::new();
    for item in items {
        let mut score = 0;
        let title_l = item.title.to_lowercase();
        let desc_l = item.description.to_lowercase();
        let cat_l = item.category.to_lowercase();

        if title_l == q {
            score += 1000;
        } else if title_l.starts_with(&q) {
            score += 500;
        } else if title_l.contains(&q) {
            score += 300;
        }
        if desc_l.contains(&q) {
            score += 120;
        }
        if cat_l.contains(&q) {
            score += 80;
        }
        for kw in item.keywords {
            let kw_l = kw.to_lowercase();
            if kw_l == q {
                score += 450;
            } else if kw_l.starts_with(&q) {
                score += 250;
            } else if kw_l.contains(&q) {
                score += 150;
            }
        }
        if score > 0 {
            results.push(SearchResult { item, score });
        }
    }
    results.sort_by(|a, b| b.score.cmp(&a.score));
    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ms_settings_routing_maps_pages() {
        assert_eq!(route_ms_settings_uri("ms-settings:network-wifi"), NavPage::NetworkAndInternet);
        assert_eq!(route_ms_settings_uri("ms-settings:apps-volume"), NavPage::System);
        assert_eq!(route_ms_settings_uri("ms-settings:windowsupdate"), NavPage::WindowsUpdate);
        assert_eq!(route_ms_settings_uri("ms-settings:bluetooth"), NavPage::BluetoothAndDevices);

        let r_disp = route_ms_settings_full("ms-settings:display");
        assert_eq!(r_disp.page, NavPage::System);
        assert_eq!(r_disp.sub_tab, Some("display"));

        let r_pers = route_ms_settings_full("ms-settings:personalization");
        assert_eq!(r_pers.page, NavPage::Personalization);
        assert_eq!(r_pers.sub_tab, Some("background"));

        let r_colors = route_ms_settings_full("ms-settings:colors");
        assert_eq!(r_colors.page, NavPage::Personalization);
        assert_eq!(r_colors.sub_tab, Some("colors"));
    }

    #[test]
    fn search_finds_radius_and_update() {
        let r1 = search_catalog("r角");
        assert!(!r1.is_empty());
        let r2 = search_catalog("热更新");
        assert!(!r2.is_empty());
    }

    /// Every catalog entry must be reachable via a Traditional Chinese query,
    /// so `Ctrl + K` search works when the UI language is set to zh-TW.
    #[test]
    fn search_covers_traditional_english_and_simplified_queries() {
        let cases = [
            ("act.dark", "佈景主題"),
            ("act.proxy", "網路"),
            ("act.mute", "聲音"),
            ("act.nightlight", "藍光"),
            ("act.classic_menu", "選單"),
            ("act.game", "遊戲"),
            ("act.update", "熱更新"),
            ("act.whatsnew", "更新內容"),
            ("act.onboarding", "引導"),
            ("nav.home", "概覽"),
            ("nav.system", "啟用"),
            ("nav.bluetooth", "裝置"),
            ("nav.network", "網路卡"),
            ("nav.personalization", "右鍵選單"),
            ("nav.app_settings", "開機自動啟動"),
            ("nav.apps", "執行別名"),
            ("nav.accounts", "工作帳戶"),
            ("nav.time", "語音"),
            ("nav.gaming", "網路"),
            ("nav.accessibility", "閃爍"),
            ("nav.privacy", "麥克風"),
            ("nav.update", "傳遞最佳化"),
            ("nav.suite", "備份"),
            ("nav.about", "熱更新"),
            ("suite.smooth_restart", "重新載入"),
            ("suite.argus", "工作管理員"),
            ("suite.arke", "檔案總管"),
            ("nav.bluetooth", "藍牙"),
            ("nav.bluetooth", "滑鼠"),
            ("nav.bluetooth", "印表機"),
            ("nav.network", "飛航模式"),
            ("nav.privacy", "隱私權"),
            ("nav.privacy", "防火牆"),
            ("nav.apps", "應用程式"),
            ("nav.apps", "解除安裝"),
            ("nav.personalization", "個人化"),
            ("nav.personalization", "桌布"),
            ("nav.personalization", "工作列"),
            ("nav.system", "螢幕"),
            ("nav.system", "解析度"),
            ("nav.system", "儲存體"),
            ("nav.accessibility", "協助工具"),
            ("nav.bluetooth", "bluetooth"),
            ("nav.network", "network"),
            ("nav.privacy", "privacy"),
            ("nav.apps", "apps"),
            ("nav.system", "显示"),
            ("nav.bluetooth", "蓝牙"),
        ];
        for (expected_id, query) in cases {
            let hits = search_catalog(query);
            assert!(
                hits.iter().any(|h| h.item.id == expected_id),
                "query {:?} did not match {}",
                query,
                expected_id
            );
        }
    }
}