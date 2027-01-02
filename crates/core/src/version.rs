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
    date: "2027-01-02",
    title: "v0.1.6 极速瞬开重构：Win+I 10ms / Smooth 22ms 秒出与 5.5MB 托盘驻留",
    features: &[
        "新增「后台极速唤醒（关闭窗口时隐藏到系统托盘）」模式与原生 Win32 系统托盘图标（感谢 @stacer 反馈 Issue #10）：关闭窗口时自动调用 K32EmptyWorkingSet 将内存压缩至约 5.5 MB 且 0% 空闲 CPU，Win + I 实测均值 10.8 ms 瞬开，可在「软件设置 → 启动与接管」随时开关或从托盘右键彻底退出",
        "支持 --background 开机静默预热启动（登录 Windows 后静默进入托盘不弹窗）与 --quit 优雅退出指令，且已在安装包任务页（默认勾选）与首次引导「接管与联动」中全面接入开机默认预热，开机后首次按 Win + I 即可秒出",
        "新增轻量级非提权协议中继 rws-hotkey.exe --open：Smooth 任务栏、资源管理器与桌面右键触发 ms-settings: 时直接经由跨权限 Named Pipe 唤醒并精准切页，绕过 Windows AppInfo 提权代理，实测均值仅 22.4 ms",
    ],
    optimizations: &[
        "单实例唤醒 IPC 从本地 TCP 端口文件全面重构为 Win32 Named Pipe（双句柄零间隙服务 + 跨权限安全描述符 D:(A;;GRGW;;;AU)S:(ML;;NW;;;LW)），彻底消除残留端口文件导致的 220–450 ms 连接超时空等",
        "主程序内 IPC 路由接收由 120 ms 定时轮询改为事件驱动零延迟阻塞消费，路由响应延迟降至 <0.5 ms 且消除后台空闲定时唤醒",
        "彻底移除首帧渲染前的主线程同步阻塞（schtasks /Query 子进程、普通用户账号下的 WinRT KeyCredentialManager::IsSupportedAsync() 与 Smooth 全进程快照扫描），全部移至首帧后后台异步水合；rws-hotkey 冷启动优先使用 CreateProcessW 直启",
    ],
    fixes: &[
        "修复 Win + I、Smooth 或桌面右键进入设置页存在 0.5s–1s 延迟的问题（Closes #10）",
        "修复按窗口标题包含 \"RustWinSettings\" 匹配已有窗口时，会误将打开本仓库的浏览器标签页或同名文件夹当作设置主窗口激活的问题（改为严格按进程 PID / 镜像名 rustwinsettings.exe 匹配）",
    ],
};

pub const CURRENT_CHANGELOG_TW: ChangelogEntry = ChangelogEntry {
    version: APP_VERSION,
    date: "2027-01-02",
    title: "v0.1.6 極速瞬開重構：Win+I 10ms / Smooth 22ms 秒開與 5.5MB 系統匣駐留",
    features: &[
        "新增「背景極速喚醒（關閉視窗時隱藏至系統匣）」模式與原生 Win32 系統匣圖示（感謝 @stacer 回報 Issue #10）：關閉視窗時自動透過 K32EmptyWorkingSet 將記憶體壓縮至約 5.5 MB 且 0% 閒置 CPU，Win + I 實測均值 10.8 ms 瞬開，可於「軟體設定 → 啟動與接管」隨時切換或從系統匣右鍵徹底結束",
        "支援 --background 開機靜默預熱啟動與 --quit 優雅結束指令，並已於安裝程式任務頁（預設勾選）與首次引導「接管與聯動」全面接入開機預設預熱，登入 Windows 後首次按下 Win + I 即可秒開",
        "新增輕量級非提權通訊協定中繼 rws-hotkey.exe --open：從 Smooth 工作列與桌面右鍵觸發 ms-settings: 時直接透過跨權限 Named Pipe 喚醒並切換分頁，繞過 Windows AppInfo 提權代理，實測均值僅 22.4 ms",
    ],
    optimizations: &[
        "單實例喚醒 IPC 由本機 TCP 連接埠檔重構為 Win32 Named Pipe（雙控制碼零間隙服務 + 跨權限安全描述元），徹底消除殘留連接埠導致的 220–450 ms 逾時空等",
        "主程式內 IPC 路由接收由 120 ms 輪詢改為事件驅動零延遲阻塞消費，回應降至 <0.5 ms 且消除閒置定時喚醒",
        "移除首幀算繪前的主執行緒同步阻塞（schtasks /Query、WinRT KeyCredentialManager 與處理程序快照掃描），改於首幀後背景非同步載入；rws-hotkey 冷啟動改為優先使用 CreateProcessW 直啟",
    ],
    fixes: &[
        "修復 Win + I、Smooth 與桌面右鍵進入設定頁出現 0.5s–1s 延遲的問題（Closes #10）",
        "修復以視窗標題包含 \"RustWinSettings\" 搜尋主視窗時，誤將瀏覽器 GitHub 分頁或同名資料夾當作主程式喚起的問題（改為嚴格比對處理程序 PID / 映像名稱）",
    ],
};

pub const CURRENT_CHANGELOG_EN: ChangelogEntry = ChangelogEntry {
    version: APP_VERSION,
    date: "2027-01-02",
    title: "v0.1.6 Instant-Wake Overhaul: 10ms Win+I, 22ms Smooth Relay & 5.5MB Tray Mode",
    features: &[
        "Added Instant Wake (Keep Resident in System Tray) mode with a native Win32 system tray icon (thanks @stacer for reporting Issue #10): closing hides to tray and trims working-set RAM to ~5.5 MB via K32EmptyWorkingSet at 0% idle CPU, waking on Win + I in ~10.8 ms (toggleable anytime in App Settings → Startup & Takeover)",
        "Added --background silent startup pre-warming (logon task without popping a window) and --quit graceful shutdown CLI flag, now integrated into both the installer wizard (checked by default) and the first-run onboarding wizard",
        "Added lightweight non-elevated URI relay (rws-hotkey.exe --open): Smooth taskbar and Desktop right-click ms-settings: links wake and route the resident elevated app via cross-IL Named Pipe in ~22.4 ms, bypassing Windows AppInfo elevation broker overhead",
    ],
    optimizations: &[
        "Replaced the stale-port TCP single-instance IPC with a zero-gap Win32 Named Pipe (D:(A;;GRGW;;;AU)S:(ML;;NW;;;LW)), eliminating 220–450 ms loopback connect timeouts on cold starts",
        "Replaced the 120 ms polling loop for incoming IPC routes with an event-driven blocking receiver (<0.5 ms wake latency, 0 idle wakeups)",
        "Removed synchronous UI-thread blockers before first paint (schtasks /Query subprocess, WinRT KeyCredentialManager::IsSupportedAsync(), and Smooth process-snapshot scanning) into post-first-paint background hydration; rws-hotkey now prefers direct CreateProcessW over ShellExecuteW",
    ],
    fixes: &[
        "Fixed 0.5s–1s launch delay when opening Settings via Win + I, Smooth, or Desktop context menu (Closes #10)",
        "Fixed window-title substring matching mistakenly focusing browser tabs or folders containing \"RustWinSettings\" instead of launching/waking the app (now matches strictly by PID / rustwinsettings.exe image path)",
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
