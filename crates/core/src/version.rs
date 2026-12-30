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
    title: "v0.1.0 首个正式开源版本",
    features: &[
        "1:1 覆盖 Windows 11 全部 12 大原生设置分区，消除系统默认页面跳转，原生重构分辨率/刷新率/夜灯护眼、应用级音量合成器与切设备、蓝牙扫描与触控板、Wi-Fi 连接与 VPN、壁纸文件选择器与字体画廊、每应用 GPU 偏好、颜色滤镜与防火墙、WUA 更新检测与历史记录",
        "支持默认 16px 大 R 角（0–24px 自由微调）、Mica / Mica Alt / Acrylic 原生材质、4 档深色基调、强调色表面着色与自定义背景底图",
        "原生融合 Argus / Arke / Smooth 桌面套件管理，支持未安装组件一键从 GitHub 下载安装（绿色版自动部署至 C:\\Program Files\\<软件名> 并创建快捷方式，安装后自动清理安装包）",
        "内置「关于本软件」与 GitHub 免限流自动热更新器，支持手动/自动检查更新，升级后首次启动依次展示引导向导与更新日志",
        "配备 230 KB 超轻量 rws-hotkey 守护程序，支持安全接管 Win + I 与用户级 ms-settings: 协议并随时一键还原",
    ],
    optimizations: &[
        "切换至 gpui-fast 渲染与布局加速后端，重构增量 Theme::update 差分刷新，彻底根治切换深浅色、强调色与拖动滑块时的卡顿和 DWM 闪烁",
        "全部 Win32 注册表写入、WM_SETTINGCHANGE 广播、COM 音频调节与配置落盘移至异步后台线程并启用节流合并",
        "全面升级为 Arke / Smooth 同级同心圆角、凹槽分段控件与层次表面视觉语言，并配备专属多分辨率应用图标",
    ],
};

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
