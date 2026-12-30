# RustWinSettings v0.1.0 — 首个公开测试版 🚀

使用 **Rust + GPUI (gpui-fast) + Windows 原生 Win32 / COM / DWM API** 从零重构的 Windows 11 系统设置中心，彻底告别原生 UWP/XAML 设置启动慢、切换卡顿与广告推荐，同时深度联动 Rust Windows 桌面三件套（**Argus / Arke / Smooth**）。

## ✨ 核心亮点

- **零卡顿极速体验**：全面接入 `gpui-fast` 渲染管线；差分化主题热更新（切换深色模式、强调色、圆角与材质不再阻塞 DirectWrite 字体扫描）；所有滑块与 Win32 注册表/广播写入均异步合并执行。
- **默认大 R 角现代美学（支持自由调节）**：默认 `16px` 卡片大圆角与同心圆内嵌分段胶囊控件，支持在引导页或「个性化 → 本软件外观」中实时拖动 `0–24px` 调节，支持 **Mica / Mica Alt / Acrylic / 纯色实底** 与 **无/柔和/鲜明** 表面着色强度。
- **全原生重构，告别跳转系统默认设置**：
  - **系统**：原生切换显示器分辨率与刷新率、原生 Gamma 夜间护眼色温、笔记本屏幕亮度、默认音频播放设备切换、每应用独立音量合成器、AC/DC 电源超时与快速启动、Windows 激活状态与一键进入 WinRE。
  - **蓝牙与设备**：主动蓝牙设备扫描与删除配对、精确式触摸板手势开关、鼠标速度与打印机管理。
  - **网络与 Internet**：Wi-Fi 密码直连/断开/忘记网络、RAS VPN 列表与一键拨号、系统代理秒开。
  - **个性化**：原生文件选择器浏览桌面/锁屏壁纸、已安装字体库实时搜索、大 R 角与主题定制。
  - **应用**：Win32 软件、Microsoft Store (MSIX/UWP) 应用卸载、开机启动项、系统服务与默认程序关联查询。
  - **账户 / 时间与语言 / 游戏 / 辅助功能 / 隐私安全 / Windows 更新**：本地账户新建与锁屏注销、12/24 小时制与键盘布局、每应用 GPU 独显首选项与 GameDVR 60fps、颜色滤镜/粘滞键/筛选键、防火墙三网络独立开关与 Defender 快速扫描、WUA 更新历史与防打扰使用时段。
- **完全可逆的系统设置替代方案**：可选开启轻量级 `rws-hotkey.exe` 守护进程接管 `Win + I`、`HKCU` 用户态 `ms-settings:` 协议路由及 Smooth `[tools].settings` 绑定；随时可在软件内或运行 `RustWinSettings.exe --restore-settings` 100% 还原。
- **Rust 桌面三件套一键安装与统一配置**：未安装 **Argus / Arke / Smooth** 时支持一键从 GitHub 官方 Release 下载安装；安装包装完自动删除，绿色单文件版（如 Smooth）自动部署至 `C:\Program Files\<软件名>\` 并创建桌面与开始菜单快捷方式。
- **内置在线检查更新与热更新**：支持自动/手动检测 `Loveyou117/RustWinSettings` 新版本，一键下载、校验并热替换重启；每次升级首次打开依次展示引导设置与本次更新内容。

## 📦 下载文件说明

| 文件名 | 适用场景 |
| :--- | :--- |
| `RustWinSettings-0.1.0-x64-setup.exe` | **推荐** — 标准 Windows 安装包（含 `RustWinSettings.exe`、`rws-hotkey.exe`、桌面与开始菜单快捷方式，卸载自动还原系统设置） |
| `RustWinSettings-0.1.0-x64-portable.zip` | 绿色便携压缩包（解压即用，含热键守护程序与 MIT 协议文件） |
| `RustWinSettings-0.1.0-x64.exe` | 单文件极速体验版（无需安装，直接双击运行） |
| `SHA256SUMS.txt` | 以上全部发布产物的 SHA-256 校验值 |

> 开源协议：**MIT License** · 项目主页：https://github.com/Loveyou117/RustWinSettings
