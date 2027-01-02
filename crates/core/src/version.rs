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
    title: "v0.1.7 系统托盘交互加固与生命周期稳定性修复",
    features: &[
        "系统托盘模块新增鼠标事件归类、双击防抖与「停止后立即重启托盘」完整单元测试覆盖（感谢社区贡献者 @kindragos 提交 PR #12 / Closes #11）",
    ],
    optimizations: &[
        "重构系统托盘后台线程生命周期管理：stop_tray_icon() 同步等待托盘消息循环安全退出并加入启动竞态保护，确保快速反复切换「后台极速唤醒」时托盘图标始终可靠重建",
        "为托盘左键唤醒增加 400ms 防抖机制，并将鼠标回调映射抽离为纯函数，显著提升系统托盘交互手感与可维护性",
    ],
    fixes: &[
        "修复托盘右键菜单关闭后偶发残留前台焦点、导致下次点击被吞掉或无法再次弹出菜单的问题（按微软 KB135788 在 TrackPopupMenu 返回后补发 WM_NULL，PR #12）",
        "修复在「软件设置 → 启动与接管」中快速关闭再开启「后台极速唤醒」时，因旧托盘线程异步销毁导致托盘图标丢失的问题（PR #12）",
        "修复双击系统托盘图标时 WM_LBUTTONUP 与 WM_LBUTTONDBLCLK 连续触发两次窗口唤醒的问题（PR #12）",
    ],
};

pub const CURRENT_CHANGELOG_TW: ChangelogEntry = ChangelogEntry {
    version: APP_VERSION,
    date: "2027-01-02",
    title: "v0.1.7 系統匣互動加固與生命週期穩定性修復",
    features: &[
        "系統匣模組新增滑鼠事件歸類、雙擊防抖與「停止後立即重啟系統匣」完整單元測試覆蓋（感謝社群貢獻者 @kindragos 提交 PR #12 / Closes #11）",
    ],
    optimizations: &[
        "重構系統匣背景執行緒生命週期管理：stop_tray_icon() 同步等待訊息迴圈安全退出並加入啟動競態保護，確保快速切換「背景極速喚醒」時圖示始終可靠重建",
        "為系統匣左鍵喚醒加入 400ms 防抖機制，並將滑鼠回呼映射抽離為純函式，提升系統匣互動手感與可維護性",
    ],
    fixes: &[
        "修復系統匣右鍵選單關閉後偶發殘留前景焦點、導致下次點擊失效或無法再次彈出選單的問題（依微軟 KB135788 於 TrackPopupMenu 後補發 WM_NULL，PR #12）",
        "修復於「軟體設定 → 啟動與接管」快速關閉再開啟「背景極速喚醒」時，因舊執行緒非同步銷毀導致系統匣圖示遺失的問題（PR #12）",
        "修復雙擊系統匣圖示時 WM_LBUTTONUP 與 WM_LBUTTONDBLCLK 連續觸發兩次視窗喚醒的問題（PR #12）",
    ],
};

pub const CURRENT_CHANGELOG_EN: ChangelogEntry = ChangelogEntry {
    version: APP_VERSION,
    date: "2027-01-02",
    title: "v0.1.7 System Tray Interaction Hardening & Lifecycle Fixes",
    features: &[
        "Added unit test coverage for tray mouse event mapping, double-click debounce, and immediate stop-then-restart tray recreation (thanks to contributor @kindragos in PR #12 / Closes #11)",
    ],
    optimizations: &[
        "Hardened the Win32 tray thread lifecycle: stop_tray_icon() now synchronizes teardown via JoinHandle with a startup stop-flag guard so rapid toggles of Instant Wake reliably recreate the tray icon",
        "Added 400ms debounce for tray left-click wake events and extracted pure mouse-event classification helpers for cleaner tray interaction handling",
    ],
    fixes: &[
        "Fixed tray context menu occasionally retaining foreground focus and swallowing the next click or failing to reopen (posted WM_NULL after TrackPopupMenu per Microsoft KB135788, PR #12)",
        "Fixed tray icon disappearing when rapidly toggling Instant Wake off and back on due to async teardown racing with start_tray_icon() (PR #12)",
        "Fixed double-clicking the tray icon triggering two consecutive window wake cycles from WM_LBUTTONUP + WM_LBUTTONDBLCLK (PR #12)",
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
