use serde::{Deserialize, Serialize};

/// Exact Windows 11 Settings top-level navigation + Rust Suite + About App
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
        &[NavPage::ShellSuite, NavPage::AboutApp]
    }

    pub fn title(&self) -> &'static str {
        match self {
            NavPage::Home => "主页",
            NavPage::System => "系统",
            NavPage::BluetoothAndDevices => "蓝牙和其他设备",
            NavPage::NetworkAndInternet => "网络和 Internet",
            NavPage::Personalization => "个性化",
            NavPage::Apps => "应用",
            NavPage::Accounts => "账户",
            NavPage::TimeAndLanguage => "时间和语言",
            NavPage::Gaming => "游戏",
            NavPage::Accessibility => "辅助功能",
            NavPage::PrivacyAndSecurity => "隐私和安全性",
            NavPage::WindowsUpdate => "Windows 更新",
            NavPage::ShellSuite => "Rust 套件与接管",
            NavPage::AboutApp => "关于与自动更新",
        }
    }

    pub fn subtitle(&self) -> &'static str {
        match self {
            NavPage::Home => "设备概览、Rust 套件状态与常用快捷开关",
            NavPage::System => "显示、夜灯、亮度、声音合成器、电源睡眠、存储、多任务与关于",
            NavPage::BluetoothAndDevices => "蓝牙扫描与管理、鼠标、精确式触控板、打印机与自动播放",
            NavPage::NetworkAndInternet => "Wi-Fi 扫描与连接、以太网、VPN、代理与一键 DNS",
            NavPage::Personalization => "壁纸与锁屏、字体画廊、主题颜色、大 R 角与本软件界面自定义",
            NavPage::Apps => "Win32 与商店应用卸载、开机启动项、Windows 服务与默认应用",
            NavPage::Accounts => "当前账户、本地用户管理、动态锁与锁屏安全",
            NavPage::TimeAndLanguage => "日期时间、时区、NTP 同步、键盘输入法布局与键入设置",
            NavPage::Gaming => "Game Bar、游戏模式、HAGS、VRR 与每应用 GPU 高性能首选项",
            NavPage::Accessibility => "文本缩放、颜色滤镜、粘滞键/筛选键、动效与鼠标指针",
            NavPage::PrivacyAndSecurity => "防火墙开关、Defender 快速扫描、全部硬件权限与开发者模式",
            NavPage::WindowsUpdate => "WUA 原生检查更新、更新历史、暂停更新、使用时段与 P2P 传递优化",
            NavPage::ShellSuite => "Argus / Arke / Smooth 一键下载安装与联动 · Win+I / ms-settings: 接管",
            NavPage::AboutApp => "版本信息、GitHub 免限流热更新、更新日志与 MIT 开源项目",
        }
    }
}

pub fn route_ms_settings_uri(uri: &str) -> NavPage {
    let u = uri.trim().to_lowercase();
    let rest = u.strip_prefix("ms-settings:").unwrap_or(&u);
    if rest.is_empty() || rest == "home" {
        NavPage::Home
    } else if rest.starts_with("display")
        || rest.starts_with("nightlight")
        || rest.starts_with("sound")
        || rest.starts_with("apps-volume")
        || rest.starts_with("notifications")
        || rest.starts_with("quiethours")
        || rest.starts_with("powersleep")
        || rest.starts_with("batterysaver")
        || rest.starts_with("storagesense")
        || rest.starts_with("multitasking")
        || rest.starts_with("clipboard")
        || rest.starts_with("remotedesktop")
        || rest.starts_with("about")
        || rest.starts_with("recovery")
        || rest.starts_with("activation")
    {
        NavPage::System
    } else if rest.starts_with("bluetooth")
        || rest.starts_with("connecteddevices")
        || rest.starts_with("printers")
        || rest.starts_with("mousetouchpad")
        || rest.starts_with("devices-")
        || rest.starts_with("autoplay")
        || rest.starts_with("usb")
    {
        NavPage::BluetoothAndDevices
    } else if rest.starts_with("network") || rest.starts_with("datausage") {
        NavPage::NetworkAndInternet
    } else if rest.starts_with("personalization")
        || rest.starts_with("colors")
        || rest.starts_with("themes")
        || rest.starts_with("lockscreen")
        || rest.starts_with("taskbar")
        || rest.starts_with("fonts")
    {
        NavPage::Personalization
    } else if rest.starts_with("appsfeatures")
        || rest.starts_with("defaultapps")
        || rest.starts_with("startupapps")
        || rest.starts_with("optionalfeatures")
        || rest.starts_with("maps")
    {
        NavPage::Apps
    } else if rest.starts_with("yourinfo")
        || rest.starts_with("emailandaccounts")
        || rest.starts_with("signinoptions")
        || rest.starts_with("otherusers")
        || rest.starts_with("workplace")
        || rest.starts_with("sync")
    {
        NavPage::Accounts
    } else if rest.starts_with("dateandtime")
        || rest.starts_with("regionlanguage")
        || rest.starts_with("typing")
        || rest.starts_with("speech")
    {
        NavPage::TimeAndLanguage
    } else if rest.starts_with("gaming") {
        NavPage::Gaming
    } else if rest.starts_with("easeofaccess") {
        NavPage::Accessibility
    } else if rest.starts_with("privacy")
        || rest.starts_with("windowsdefender")
        || rest.starts_with("developers")
        || rest.starts_with("findmydevice")
    {
        NavPage::PrivacyAndSecurity
    } else if rest.starts_with("windowsupdate") || rest.starts_with("delivery-optimization") {
        NavPage::WindowsUpdate
    } else {
        NavPage::Home
    }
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
    vec![
        SettingItem {
            id: "act.dark",
            title: "切换深色 / 浅色模式",
            description: "立即切换 Windows 系统与应用的亮暗主题",
            category: "快捷开关",
            keywords: &["dark", "light", "theme", "深色", "浅色", "主题", "暗黑"],
            action: QuickActionKind::ToggleDarkMode,
        },
        SettingItem {
            id: "act.proxy",
            title: "切换系统代理开关",
            description: "通过 WinINet 立即开启或关闭系统代理",
            category: "快捷开关",
            keywords: &["proxy", "代理", "网络", "http"],
            action: QuickActionKind::ToggleProxy,
        },
        SettingItem {
            id: "act.mute",
            title: "切换系统静音",
            description: "通过 Core Audio 立即静音或取消静音",
            category: "快捷开关",
            keywords: &["mute", "sound", "audio", "volume", "静音", "声音", "音量"],
            action: QuickActionKind::ToggleMute,
        },
        SettingItem {
            id: "act.nightlight",
            title: "切换夜间护眼滤蓝光",
            description: "原生调节显示色温 Gamma 护眼模式",
            category: "快捷开关",
            keywords: &["night", "light", "blue", "gamma", "夜间", "护眼", "蓝光"],
            action: QuickActionKind::ToggleNightLight,
        },
        SettingItem {
            id: "act.classic_menu",
            title: "切换 Win11 经典完整右键菜单",
            description: "恢复完整右键菜单，不再二次折叠",
            category: "快捷开关",
            keywords: &["context", "menu", "right", "右键", "经典", "菜单"],
            action: QuickActionKind::ToggleClassicContextMenu,
        },
        SettingItem {
            id: "act.game",
            title: "切换 Windows 游戏模式",
            description: "开启或关闭游戏优化调度",
            category: "快捷开关",
            keywords: &["game", "gaming", "fps", "游戏"],
            action: QuickActionKind::ToggleGameMode,
        },
        SettingItem {
            id: "act.update",
            title: "检查 RustWinSettings 新版本更新",
            description: "从 GitHub Loveyou117/RustWinSettings 检测并热更新",
            category: "关于本软件",
            keywords: &["update", "upgrade", "version", "github", "更新", "升级", "版本"],
            action: QuickActionKind::CheckUpdates,
        },
        SettingItem {
            id: "act.whatsnew",
            title: "查看当前版本更新内容 (What's New)",
            description: "展示本版本新增功能与性能优化清单",
            category: "关于本软件",
            keywords: &["changelog", "whatsnew", "release", "更新日志", "更新内容"],
            action: QuickActionKind::OpenWhatsNew,
        },
        SettingItem {
            id: "act.onboarding",
            title: "重新运行初始设置引导向导",
            description: "重新配置大 R 角、Mica 材质与 Win+I 接管选项",
            category: "关于本软件",
            keywords: &["onboarding", "wizard", "guide", "引导", "向导"],
            action: QuickActionKind::OpenOnboarding,
        },
        SettingItem {
            id: "nav.home",
            title: "主页",
            description: "设备概览、Rust 套件状态与常用快捷开关",
            category: "导航",
            keywords: &["home", "主页", "首页", "概览"],
            action: QuickActionKind::Navigate(NavPage::Home),
        },
        SettingItem {
            id: "nav.system",
            title: "系统（显示 · 分辨率 · 音量合成器 · 电源睡眠 · 存储 · 恢复）",
            description: "全原生控制分辨率/刷新率/夜灯、应用音量与切设备、电源超时、磁盘与恢复",
            category: "系统",
            keywords: &[
                "system", "display", "resolution", "refresh", "brightness", "nightlight", "sound",
                "mixer", "audio", "power", "sleep", "storage", "clipboard", "rdp", "about",
                "recovery", "显示", "分辨率", "刷新率", "亮度", "声音", "音量合成器", "电源",
                "睡眠", "存储", "剪贴板", "远程桌面", "恢复", "激活",
            ],
            action: QuickActionKind::Navigate(NavPage::System),
        },
        SettingItem {
            id: "nav.bluetooth",
            title: "蓝牙和其他设备（蓝牙扫描 · 鼠标 · 精确触控板 · 打印机）",
            description: "蓝牙设备扫描与移除、鼠标速度/滚轮、触控板手势、打印机与自动播放",
            category: "设备",
            keywords: &[
                "bluetooth", "mouse", "touchpad", "printer", "autoplay", "蓝牙", "鼠标",
                "触控板", "打印机", "自动播放", "设备",
            ],
            action: QuickActionKind::Navigate(NavPage::BluetoothAndDevices),
        },
        SettingItem {
            id: "nav.network",
            title: "网络和 Internet（Wi-Fi 连接 · 以太网 · 代理 · DNS · VPN）",
            description: "扫描并连接 Wi-Fi、管理 VPN、系统代理与网卡一键 DNS",
            category: "网络",
            keywords: &[
                "network", "wifi", "wlan", "ethernet", "proxy", "dns", "vpn", "网络", "无线",
                "代理", "网卡",
            ],
            action: QuickActionKind::Navigate(NavPage::NetworkAndInternet),
        },
        SettingItem {
            id: "nav.personalization",
            title: "个性化（壁纸 · 锁屏 · 字体画廊 · 大 R 角 · Mica / 强调色）",
            description: "浏览更换壁纸/锁屏、字体预览画廊、0–24px 大 R 角与界面深度定制",
            category: "个性化",
            keywords: &[
                "personalization", "wallpaper", "lockscreen", "fonts", "color", "theme", "mica",
                "acrylic", "radius", "tint", "个性化", "壁纸", "锁屏", "字体", "圆角", "r角",
                "云母", "亚克力", "强调色", "去广告",
            ],
            action: QuickActionKind::Navigate(NavPage::Personalization),
        },
        SettingItem {
            id: "nav.apps",
            title: "应用（Win32 & 商店应用 · 开机启动 · Windows 服务 · 默认应用）",
            description: "全量应用搜索卸载、开机自启开关、Windows 服务与可选功能",
            category: "应用",
            keywords: &[
                "apps", "uwp", "msix", "uninstall", "startup", "services", "default", "optional",
                "应用", "商店", "卸载", "启动", "服务", "默认应用", "可选功能",
            ],
            action: QuickActionKind::Navigate(NavPage::Apps),
        },
        SettingItem {
            id: "nav.accounts",
            title: "账户（本地用户管理 · 管理员权限 · 动态锁 · 锁屏）",
            description: "查看与创建本地账户、动态锁开关、一键锁屏与注销",
            category: "账户",
            keywords: &["accounts", "user", "lock", "login", "账户", "用户", "锁屏", "登录"],
            action: QuickActionKind::Navigate(NavPage::Accounts),
        },
        SettingItem {
            id: "nav.time",
            title: "时间和语言（时区 · NTP 同步 · 12/24h · 键盘输入法 · 语音）",
            description: "切换时区、同步网络时间、管理输入法布局与键入联想",
            category: "时间和语言",
            keywords: &[
                "time", "date", "timezone", "ntp", "language", "keyboard", "ime", "speech",
                "时间", "时区", "语言", "键盘", "输入法", "语音",
            ],
            action: QuickActionKind::Navigate(NavPage::TimeAndLanguage),
        },
        SettingItem {
            id: "nav.gaming",
            title: "游戏（游戏模式 · Game Bar · HAGS · VRR · 每应用 GPU 偏好）",
            description: "为任意程序分配独显/核显性能偏好，配置录屏与游戏调度",
            category: "游戏",
            keywords: &[
                "gaming", "gpu", "hags", "vrr", "gamebar", "dvr", "游戏", "显卡", "独显",
                "硬件加速", "录屏",
            ],
            action: QuickActionKind::Navigate(NavPage::Gaming),
        },
        SettingItem {
            id: "nav.accessibility",
            title: "辅助功能（文本缩放 · 颜色滤镜 · 粘滞键/筛选键 · 动效）",
            description: "原生开关灰度/色盲颜色滤镜、粘滞键、高对比度与窗口动画",
            category: "辅助功能",
            keywords: &[
                "accessibility", "filter", "sticky", "contrast", "scale", "animation", "辅助",
                "滤镜", "色盲", "粘滞键", "高对比度", "字体缩放", "动画",
            ],
            action: QuickActionKind::Navigate(NavPage::Accessibility),
        },
        SettingItem {
            id: "nav.privacy",
            title: "隐私和安全性（防火墙开关 · Defender 扫描 · 全硬件权限 · 开发者）",
            description: "三域防火墙一键开关、触发 Defender 快速扫描与完整应用权限管控",
            category: "隐私和安全",
            keywords: &[
                "privacy", "security", "defender", "firewall", "developer", "camera", "microphone",
                "location", "隐私", "安全", "防火墙", "扫描", "开发者", "相机", "麦克风", "定位",
            ],
            action: QuickActionKind::Navigate(NavPage::PrivacyAndSecurity),
        },
        SettingItem {
            id: "nav.update",
            title: "Windows 更新（WUA 原生检查 · 更新历史 · 暂停更新 · 使用时段）",
            description: "原生检索更新与历史补丁列表、暂停 7/14/35 天、关闭 P2P 传递优化",
            category: "Windows 更新",
            keywords: &[
                "update", "wua", "history", "pause", "delivery", "p2p", "active", "更新",
                "历史", "暂停更新", "使用时段", "传递优化",
            ],
            action: QuickActionKind::Navigate(NavPage::WindowsUpdate),
        },
        SettingItem {
            id: "nav.suite",
            title: "Rust 套件与接管（Argus / Arke / Smooth 一键安装与配置 · Win+I）",
            description: "已安装可精细调参，未安装支持一键下载部署，并管理 Win+I 接管",
            category: "Rust 套件",
            keywords: &[
                "rust", "suite", "argus", "arke", "smooth", "install", "win+i", "套件", "安装",
                "接管", "备份",
            ],
            action: QuickActionKind::Navigate(NavPage::ShellSuite),
        },
        SettingItem {
            id: "nav.about",
            title: "关于 RustWinSettings 与自动热更新",
            description: "查看版本号、MIT 开源信息、GitHub 检查更新与更新日志",
            category: "关于本软件",
            keywords: &["about", "version", "mit", "github", "update", "关于", "版本", "热更新"],
            action: QuickActionKind::Navigate(NavPage::AboutApp),
        },
        SettingItem {
            id: "suite.smooth_restart",
            title: "重启 Smooth 任务栏",
            description: "重新加载 config.toml 并重启 Smooth",
            category: "Rust 套件",
            keywords: &["smooth", "restart", "重启", "重载"],
            action: QuickActionKind::RestartSmooth,
        },
        SettingItem {
            id: "suite.argus",
            title: "启动 Argus 任务管理器",
            description: "立即打开 Argus 窗口",
            category: "Rust 套件",
            keywords: &["argus", "taskmgr", "任务管理器"],
            action: QuickActionKind::LaunchArgus,
        },
        SettingItem {
            id: "suite.arke",
            title: "启动 Arke 资源管理器",
            description: "立即打开 Arke 窗口",
            category: "Rust 套件",
            keywords: &["arke", "explorer", "资源管理器"],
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
    }

    #[test]
    fn search_finds_radius_and_update() {
        let r1 = search_catalog("r角");
        assert!(!r1.is_empty());
        let r2 = search_catalog("热更新");
        assert!(!r2.is_empty());
    }
}
