<div align="center">
  <img src="assets/icon-256.png" alt="RustWinSettings Logo" width="112" height="112" />
  <h1>RustWinSettings</h1>
  <p><strong>用 Rust + GPUI (gpui-fast) + 原生 Win32/COM/DWM 重构的极速 Windows 10 / 11 系统设置中心</strong></p>

  <p>
    <a href="README.md"><b>简体中文</b></a> ·
    <a href="README.zh-TW.md">繁體中文</a> ·
    <a href="README.en.md">English</a>
  </p>

  <p>
    <a href="https://github.com/Loveyou117/RustWinSettings/releases"><img src="https://img.shields.io/github/v/release/Loveyou117/RustWinSettings?color=3b82f6&label=Release" alt="Release" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-22c55e.svg" alt="MIT License" /></a>
    <img src="https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011%20(x64)-0078D4?logo=windows11" alt="Windows 10 / 11" />
    <img src="https://img.shields.io/badge/Built%20with-Rust%20%2B%20GPUI%20Fast-f97316?logo=rust" alt="Rust + GPUI" />
  </p>
</div>

---

## 这是什么软件？

**RustWinSettings** 是一款完全开源（MIT 协议）的 **Windows 10 / Windows 11 原生「设置」现代替代程序**。

它沿用了 Windows 用户最熟悉的 12 大系统设置分类（主页、系统、蓝牙与设备、网络与 Internet、个性化、应用、账户、时间与语言、游戏、辅助功能、隐私和安全性、Windows 更新），并配有独立的 **软件设置** 与 **关于** 分区；底层 100% 使用 **Rust**、GPU 硬件加速界面框架 **GPUI (`gpui-fast`)** 与 **Windows 原生 Win32 / COM / WinRT / DWM API** 从零编写。你可以将其作为轻量高速的系统控制面板独立使用，也可以按需开启完全可逆的 **`Win + I` 快捷键接管**或**全面系统设置接管**（含 `ms-settings:` 协议与桌面右键「显示设置 / 个性化」）。

同时，它还集成了 **Rust Windows 桌面三件套** 的统一配置与一键安装能力——内置对 [**Argus**](https://github.com/Ray-lea/Argus)（任务管理器）、[**Arke**](https://github.com/Koimsurai/Arke)（文件资源管理器）与 [**Smooth**](https://github.com/fursonek/smooth)（任务栏壳层）的自动检测、下载安装与可视化管理。

---

## 为什么要这么做？

Windows 原生「设置（Settings）」建立在重量级 UWP / XAML / WinUI 运行时之上，日常高频使用时存在明显痛点：

1. **冷启动慢、内存占用高**：按一次 `Win + I` 常需等待加载，结合宿主进程常驻内存轻易超过 250 MB。
2. **功能割裂、来回跳转**：声音合成器、环境变量、电源选项、显卡首选项、防火墙、BitLocker 与可选功能分散在新设置与旧控制面板之间。
3. **推荐与广告干扰**：首页和账户页夹杂 OneDrive、Microsoft 365、Xbox Game Pass 等推广卡片。
4. **外观与交互自定义空间有限**：无法调节窗口与卡片圆角、背景材质强度、提示停留时长或原生多语言即时切换。

**RustWinSettings 的设计目标非常纯粹**：
- **更轻更快**：Direct3D 11 硬件加速渲染与异步后台水合架构，冷启动约 0.8 秒、运行内存占用相比系统原生设置降低约 57%、静置 CPU 占用 `0%`，无任何 WebView / Electron 负担。
- **全原生覆盖，告别反复跳转**：覆盖 Windows 10 与 Windows 11 完整核心设置并自动按系统版本适配显示，绝大部分高频及进阶系统操作均可一站式原生完成。
- **现代美学与高度可定制**：默认 `16px` 大圆角与同心圆嵌套层次，支持 `0–24px` 实时连续调节、滑动指示动效、DWM 原生材质与全界面三语实时切换。

---

## 核心特性

### 1. 流畅渲染与高颜值外观自定义
- **GPUI Fast GPU 加速**：基于 Direct3D 11 原生渲染，所有重型系统查询与注册表/广播写入均异步执行，切换页面、深色模式与强调色即时响应。
- **Windows 10 / 11 智能版本适配**：自动识别当前系统 Build 版本，精准呈现对应系统的专属设置项，自动隐藏不兼容控件（如在 Windows 10 上隐藏经典右键菜单/动态光效/自动 HDR，在 Windows 11 上隐藏任务栏停靠方向/全屏开始/Xbox 网络）。
- **大圆角 (`0–24px`) 与 DWM 材质**：默认 `16px` 大 R 角，窗口、卡片、选项卡与弹窗实时联动；支持 `Mica 云母`、`Mica Alt`、`Acrylic 亚克力` 与 `纯色实底`，内置 4 种深色基底与 3 级表面着色强度。
- **三语实时切换与规范交互**：完整支持 **简体中文 / 繁體中文 / English** 无重启即时切换；全软件统一输入框高度与 Windows 原生输入校验规则，内置可视化日历日期选择器与时钟时间选择器，支持自定义右下角提示停留时长。

### 2. 全量 Windows 10 / 11 原生设置矩阵
| 分区 | 原生实现能力 |
| :--- | :--- |
| **主页** | 无广告设备状态总览、CPU/内存/系统盘实时监控、夜间护眼/深色模式/代理/静音等快捷开关、`Ctrl + K` 全局秒搜 |
| **系统** | 显示分辨率与刷新率下拉选择、DPI 缩放与屏幕方向、多显示器投影与 HDR、原生 Gamma 夜间护眼、亮度调节；输出/麦克风音量、默认音频设备、每应用独立音量合成器与 Windows Sonic 空间音效；电源模式、合盖与电源按钮动作、AC/DC 超时与快速启动；存储分类扫描与默认保存驱动器、回收站清理；专注助手、按应用通知、就近共享、Miracast、重命名电脑、环境变量编辑器、激活状态与恢复入口 |
| **蓝牙与设备** | 蓝牙总开关（WinRT）、设备扫描、原生配对与取消配对；精确式触摸板手势、鼠标速度与滚轮、打印机队列、自动播放、USB 异常通知、摄像头/扫描仪状态与笔和 Windows Ink |
| **网络与 Internet** | Wi-Fi 扫描/连接/断开/忘记网络、飞行模式、移动热点开关与 SSID/密码配置、网卡静态 IPv4/DHCP 配置、按流量计费、开机流量统计、RAS VPN 拨号、系统代理、一键刷新 DNS 与网络重置 |
| **个性化** | 桌面壁纸（图片/纯色/幻灯片放映/Windows 聚焦）、锁屏界面与屏幕保护程序；任务栏布局、自动隐藏、多显示器、时钟秒数（Win11）与全屏开始（Win10）；桌面系统图标、本地字体库搜索与安装、动态光效（Win11）与经典右键菜单（Win11） |
| **应用** | Win32 软件与 Microsoft Store (MSIX/UWP) 应用管理（支持体积/安装日期排序、带进度条静默卸载与缺失卸载器清理）、默认应用原生选择器、开机启动项、Windows 可选功能 (DISM)、应用执行别名与系统服务启停 |
| **账户** | 本地账户列表、创建本地账户弹窗（标准用户/管理员）、修改密码、停用/删除账户与更换头像；原生微软账户登录弹窗、Windows Hello、工作和学校账户、动态锁与一键锁屏/注销 |
| **时间和语言** | 完整系统时区列表、自动时区、自动夏令时、自定义 NTP 服务器同步、可视化日历与时钟选择器、12/24 小时制、国家/地区与区域格式、200+ 键盘布局搜索、Windows 语言包与联机语音 |
| **游戏** | 游戏模式、Game Bar、硬件加速 GPU 计划 (HAGS)、可变刷新率 (VRR)、窗口化游戏优化与自动 HDR（Win11）、GameDVR 录屏参数（目录/帧率/时长/音频码率）、每应用 GPU 独显首选项、Xbox 网络诊断（Win10） |
| **辅助功能** | 文本缩放、颜色滤镜、放大镜、讲述人、鼠标指针样式与彩色高亮、粘滞键/筛选键、音频视觉闪烁提醒、实时字幕与语音访问（Win11） |
| **隐私和安全性** | Windows Defender 实时防护/快速扫描/排除项管理及永久关闭与恢复、内核隔离内存完整性 (HVCI)、UAC 四档调节、BitLocker 状态与恢复密钥查看、域/专用/公用防火墙独立开关、查找我的设备与 8 项硬件权限管理 |
| **Windows 更新** | 暂停更新（7/14/35 天）、永久禁用与恢复 Windows 更新、可视化防打扰使用时段、按流量计费更新、传递优化限速、预览体验通道状态、WUA 更新历史与已安装 KB 补丁列表及卸载 |
| **软件设置** | 集中管理本软件外观主题、圆角尺寸、DWM 材质、界面语言、提示停留时长、开机自启动与系统设置接管模式 |

### 3. Rust 桌面三件套一键安装与统一配置
- 自动检测本机是否安装 **Argus**（任务管理器）、**Arke**（文件资源管理器）与 **Smooth**（任务栏）。
- **一键自动安装**：
  - 官方安装包（Argus / Arke）：自动从 GitHub Releases 下载并安装，**安装完成后自动清理安装包**。
  - 绿色便携版（如 Smooth）：自动在 `C:\Program Files\<软件名>\` 建立目录部署程序、清理临时文件，并**自动创建桌面与开始菜单快捷方式**。
- 可视化读写三件套配置并支持一键备份快照。

### 4. 完全可逆的系统设置接管
- **安装即选接管策略**：安装向导支持安装前选择界面语言，并可自由勾选：
  - 暂不接管（作为独立程序使用）
  - 仅接管 `Win + I` 快捷键（由约 0.8 MB 内存占用的轻量守护进程 `rws-hotkey.exe` 监听）
  - 全面接管系统设置（`Win + I` + 用户态 `HKCU` `ms-settings:` 协议路由 + 桌面右键「显示设置 / 个性化」直达对应页面）
- **绝不修改系统文件，100% 可逆**：支持在软件内一键还原、卸载时自动还原，或命令行运行 `RustWinSettings.exe --restore-settings` 立即恢复 Windows 原生设置。

### 5. 自动更新与升级体验
- 内置 GitHub Releases 更新检查器，支持启动后台检查与手动检查更新。
- 支持一键下载最新单文件并经 `SHA-256` 校验后自动热替换重启。
- 每次升级后首次打开自动展示交互式配置引导与当前版本的更新内容弹窗。

---

## 界面预览

| 首页深色模式（默认 16px 大 R 角） | 首页浅色模式 |
| :---: | :---: |
| ![Home Dark](docs/screenshots/home-dark.png) | ![Home Light](docs/screenshots/home-light.png) |

| 首次引导与实时圆角/材质预览 | 外观自定义与大 R 角调节 |
| :---: | :---: |
| ![Onboarding](docs/screenshots/onboarding.png) | ![Personalization](docs/screenshots/personalization.png) |

---

## 安装与使用

前往 [**GitHub Releases**](https://github.com/Loveyou117/RustWinSettings/releases) 下载最新版本（所有历史版本均持续保留）：

1. **标准安装版（推荐）**：下载 `RustWinSettings-0.1.1-x64-setup.exe`（约 10.8 MB），安装前可选择语言并勾选接管模式，卸载时自动完整还原系统设置。
2. **绿色便携版**：下载 `RustWinSettings-0.1.1-x64-portable.zip`，解压至任意目录即可运行（内含主程序与热键守护程序）。
3. **单文件体验版**：下载 `RustWinSettings-0.1.1-x64.exe`，无需安装双击即用。

### 常用快捷键与命令行参数
- `Ctrl + K`：打开全局秒搜命令面板
- `F5`：刷新全部系统与套件状态
- `RustWinSettings.exe --onboarding`：重新打开首次配置引导
- `RustWinSettings.exe --whats-new`：查看当前版本更新内容
- `RustWinSettings.exe --restore-settings`：一键还原 Windows 默认设置入口

---

## 从源码编译

需要 Rust 工具链（`x86_64-pc-windows-msvc`）、Visual Studio Build Tools（MSVC + Windows SDK，确保 `fxc.exe` 可用）：

```powershell
git clone https://github.com/Loveyou117/RustWinSettings.git
cd RustWinSettings
cargo test --workspace
cargo build --release --workspace
```

如需打包安装包、便携压缩包与单文件（需安装 Inno Setup 6，产物将按版本归档至 `dist\v<版本号>\`）：

```powershell
.\packaging\build-release.ps1 -Version 0.1.1
```

---

## 开源协议

本项目基于 [**MIT License**](LICENSE) 开源，欢迎 Star、Issue 与 Pull Request。
