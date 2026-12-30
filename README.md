<div align="center">
  <img src="assets/icon-256.png" alt="RustWinSettings Logo" width="112" height="112" />
  <h1>RustWinSettings</h1>
  <p><strong>用 Rust + GPUI (gpui-fast) + 原生 Win32/COM/DWM 重构的极速 Windows 11 系统设置中心</strong></p>

  <p>
    <a href="README.md"><b>简体中文</b></a> ·
    <a href="README.zh-TW.md">繁體中文</a> ·
    <a href="README.en.md">English</a>
  </p>

  <p>
    <a href="https://github.com/Loveyou117/RustWinSettings/releases"><img src="https://img.shields.io/github/v/release/Loveyou117/RustWinSettings?color=3b82f6&label=Release" alt="Release" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-22c55e.svg" alt="MIT License" /></a>
    <img src="https://img.shields.io/badge/Platform-Windows%2011%20(x64)-0078D4?logo=windows11" alt="Windows 11" />
    <img src="https://img.shields.io/badge/Built%20with-Rust%20%2B%20GPUI%20Fast-f97316?logo=rust" alt="Rust + GPUI" />
  </p>
</div>

---

## 这是什么软件？

**RustWinSettings** 是一款完全开源（MIT 协议）的 **Windows 11 原生「设置」现代替代程序**。

它沿用了 Windows 11 用户最熟悉的 12 大设置分类结构（主页、系统、蓝牙与设备、网络、个性化、应用、账户、时间与语言、游戏、辅助功能、隐私与安全、Windows 更新），但底层 100% 使用 **Rust**、GPU 硬件加速界面框架 **GPUI (`gpui-fast`)** 与 **Windows 原生 Win32 / COM / DWM API** 从零编写。你可以只把它当作一款超快的控制面板使用，也可以一键开启完全可逆的 **`Win + I` / `ms-settings:` 接管**，彻底替代 Windows 自带设置。

除此之外，它还是 **Rust Windows 桌面生态套件** 的统一中枢——内置了对 [**Argus**](https://github.com/Ray-lea/Argus)（任务管理器）、[**Arke**](https://github.com/Koimsurai/Arke)（文件资源管理器）和 [**Smooth**](https://github.com/fursonek/smooth)（任务栏壳层）的**一键下载安装**与深度可视化配置。

---

## 为什么要这么做？

Windows 11 原生「设置（Settings）」基于重量级 UWP / XAML / WinUI 运行时构建，在实际高频使用中存在许多痛点：

1. **冷启动慢、内存臃肿**：按一次 `Win + I` 往往要等待数秒白屏加载，常驻内存轻易突破 150–300 MB。
2. **界面与交互割裂**：深色模式、壁纸、电源、声音合成器、防火墙和显卡设置散落在旧控制面板与新设置之间，反复跳转。
3. **满屏推荐与广告干扰**：主页和账户页充斥着 OneDrive、Microsoft 365、Xbox Game Pass 推送横幅。
4. **审美与自定义空间极小**：无法自由调整卡片大 R 角、背景材质强度（Mica / Mica Alt / Acrylic）或信息密度。

**RustWinSettings 的诞生目标非常纯粹**：
- **毫秒级秒开**：GPU 渲染 + 异步水合架构，窗口瞬间弹出、切页零卡顿、滑动音量和主题选项如丝般顺滑。
- **全原生重构，拒绝跳回默认设置**：分辨率与刷新率、原生 Gamma 护眼、每应用音量合成器、Wi-Fi 密码直连、RAS VPN、MSIX 商店应用卸载、每应用 GPU 独显首选项、颜色滤镜、防火墙开关、WUA 更新历史……全部在软件内一站式原生完成。
- **高颜值默认大 R 角设计**：参考 Arke / Smooth / Argus 等一线 Rust 桌面应用的审美语言，默认采用 `16px` 卡片大圆角与同心圆内嵌胶囊控件，且支持实时拖动 `0–24px` 自由调节。

---

## 核心特性

### 1. 零卡顿渲染与高度可定制美学
- **GPUI Fast GPU 加速**：Direct3D 11 硬件渲染，无 WebView / Electron 内存负担。
- **差分化主题热切换**：切换深色/浅色模式、系统强调色、材质与大 R 角时绕过系统字体全盘扫描，后台异步写入注册表与合并滑块事件，彻底消除点击卡顿。
- **默认大 R 角 (`16px`) + 连续可调 (`0–24px`)**：卡片、分段选择器、按钮与弹窗自动保持同心圆角比例。
- **原生 Windows 11 DWM 材质**：实时切换 `Mica 云母`、`Mica Alt`、`Acrylic 亚克力`、`纯色实底`，支持 4 种深色基底（午夜灰 / 炭灰 / 黑曜石 / 纯黑 OLED）与 3 级表面着色强度。

### 2. 全量 Windows 11 原生设置（告别跳转系统自带设置）
| 模块 | 原生实现能力 |
| :--- | :--- |
| **主页** | 无广告设备仪表盘、CPU/内存/系统盘状态、夜间护眼/深色模式/代理/静音/经典右键一键开关、`Ctrl + K` 全局秒搜 |
| **系统** | 显示器分辨率与刷新率切换、原生 Gamma 夜间护眼、笔记本屏幕亮度、默认播放设备切换、每应用独立音量合成器、AC/DC 电源超时与快速启动、存储清理、Windows 激活状态与 WinRE |
| **蓝牙与设备** | 蓝牙主动扫描与取消配对、精确式触摸板手势、鼠标速度与滚轮、打印机队列、自动播放 |
| **网络与 Internet** | Wi-Fi 扫描/输入密码直连/断开/忘记网络、RAS VPN 列表与一键拨号、网卡详情、系统代理、一键刷新 DNS |
| **个性化** | 桌面与锁屏壁纸（原生文件选择器）、已安装字体库实时搜索、任务栏布局、大 R 角与主题定制、经典右键菜单 |
| **应用** | Win32 已安装程序卸载、Microsoft Store (MSIX/UWP) 应用管理、开机启动项、Windows 服务启停、默认程序关联查询 |
| **账户 / 时间语言** | 本地账户管理与新建、动态锁、一键锁屏/注销；NTP 时间同步、12/24 小时制、时区一键切换、键盘布局与联机语音 |
| **游戏 / 辅助功能** | 游戏模式、Game Bar、HAGS、VRR、GameDVR 60 FPS、每应用 GPU 独显首选项；文本缩放、颜色滤镜、粘滞键/筛选键 |
| **隐私安全 / 更新** | Defender 快速扫描、域/专用/公用防火墙独立开关、8 项 ConsentStore 硬件权限；暂停更新 7/14/35 天、防打扰使用时段、WUA 更新历史 |

### 3. Rust 桌面三件套一键安装与深度联动
- 自动检测本机是否已安装 **Argus**（任务管理器）、**Arke**（资源管理器）与 **Smooth**（任务栏）。
- **未安装？点击「一键安装」即可自动完成**：
  - 官方安装包（Argus / Arke）：自动从 GitHub Releases 下载并运行安装程序，**安装完成后自动删除安装包**。
  - 绿色便携版（如 Smooth）：自动在 `C:\Program Files\Smooth\` 新建文件夹部署程序、清理临时文件，并**自动创建桌面与开始菜单快捷方式**。
- 可视化读写三件套全部 JSON / TOML 配置，并支持一键配置快照备份。

### 4. 完全可逆替换 Windows 默认设置
- **轻量热键守护 (`rws-hotkey.exe`)**：仅约 200 KB，低级键盘钩子精准接管 `Win + I`，按下瞬间秒开或聚焦 RustWinSettings。
- **用户态 `ms-settings:` 协议路由**：仅写入 `HKCU` 当前用户注册表，绝不触碰 `System32` 系统文件。
- **随时 100% 还原**：软件内一键还原、卸载器自动还原，或命令行执行 `RustWinSettings.exe --restore-settings` 立即恢复。

### 5. 自动更新、热更新与升级引导
- 内置 GitHub Releases 更新检查器，支持启动自动检查与手动检查更新。
- 发现新版本后支持**一键下载并热更新重启**。
- 每次升级后首次启动，先展示**交互式个性化引导**，随后展示**本次更新内容（新增功能与性能优化）**。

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

前往 [**GitHub Releases**](https://github.com/Loveyou117/RustWinSettings/releases) 下载最新版本：

1. **标准安装版（推荐）**：下载 `RustWinSettings-0.1.0-x64-setup.exe`，一路下一步即可，自动安装主程序与 `Win + I` 热键守护。
2. **绿色便携版**：下载 `RustWinSettings-0.1.0-x64-portable.zip`，解压至任意文件夹直接运行。
3. **单文件体验版**：下载 `RustWinSettings-0.1.0-x64.exe`，双击即用。

### 常用快捷键与命令行参数
- `Ctrl + K`：打开全局秒搜命令面板
- `F5`：刷新全部系统与套件状态
- `RustWinSettings.exe --onboarding`：重新打开首次配置引导
- `RustWinSettings.exe --whats-new`：查看当前版本更新日志
- `RustWinSettings.exe --restore-settings`：一键还原 Windows 默认设置入口

---

## 从源码编译

需要 Rust 工具链（`x86_64-pc-windows-msvc`）、Visual Studio Build Tools（MSVC + Windows 11 SDK，`fxc.exe` 在 `PATH` 中）：

```powershell
git clone https://github.com/Loveyou117/RustWinSettings.git
cd RustWinSettings
cargo test --workspace
cargo build --release --workspace
```

如需打包安装包与便携 ZIP（需安装 Inno Setup 6）：

```powershell
.\packaging\build-release.ps1 -Version 0.1.0
```

---

## 开源协议

本项目基于 [**MIT License**](LICENSE) 开源，欢迎 Star、Issue 与 Pull Request。
