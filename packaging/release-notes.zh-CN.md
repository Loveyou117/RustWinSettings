# RustWinSettings v0.1.5 更新日志

> 相比 `v0.1.4` 的完整更新说明（新增功能 · 优化改进 · 修复的 Bug · 社区致谢）

## 🙏 特别致谢

非常感谢社区贡献者 **@kindragos** 在本版本中的连续高质量贡献（PR #4、PR #7、PR #9 以及 Issue #3 的精准根因排查与方案设计），让 RustWinSettings 在蓝牙外设体验、繁体中文检索与工程规范上迈出了重要一步！

## ✨ 新增功能

- **蓝牙已连接设备独立分区与电池电量显示（PR #4，Closes #2 — by @kindragos）**：
  - 在「蓝牙和其他设备」中拆分出独立的 **「已连接的蓝牙设备」** 与 **「已配对与附近设备」** 分区。
  - 通过 Windows PnP 属性（`SetupDiGetDevicePropertyW` + `DEVPKEY_Bluetooth_Battery`）批量读取蓝牙栈缓存的 BLE GATT / HFP 电量百分比，在已连接设备右侧显示电量胶囊（无额外射频通信开销；不支持电量上报的设备不会误显示 `0%`）。
- **`Ctrl + K` 全局搜索繁體中文关键词全面补齐（PR #9，Closes #8 — by @kindragos）**：
  - 为 `catalog()` 全部 27 个设置项补齐与 Windows 11 繁體中文一致的搜索关键词（如 `藍牙 / 滑鼠 / 印表機 / 網路 / 無線 / 飛航模式 / 隱私權 / 應用程式 / 解除安裝 / 螢幕 / 解析度 / 縮放 / 儲存體 / 剪貼簿 / 個人化 / 桌布 / 鎖定畫面 / 工作列`），并补充全量单元测试保障。
- **社区贡献指南与 Windows 自动化 CI（PR #7，Closes #1 — by @kindragos）**：
  - 新增 `CONTRIBUTING.md` 本地构建与 PR 协作指南，以及 `.github/workflows/ci.yml`（兼容 SHA-256 仓库格式，自动运行 Windows `cargo check` 与 `cargo test`）。

## ⚡ 优化改进

- **后台任务进度条升级为悬浮覆盖浮层（方案 B）**：
  - 将应用卸载进度条与可选功能 DISM 后台配置进度条统一改为不透明悬浮卡片，固定锚定在主内容区左下角（与右下角 `toast-banner` 完全错开），即使在长列表滚动到底部操作也能始终清晰看到实时进度。

## 🐛 修复的 Bug

- **修复「应用」页点击卸载及卸载结束时应用列表与滚动条跳动的问题（Fixes #3 — thanks @kindragos）**：
  - 将卸载与可选功能进度横幅移出正常文档流改为悬浮覆盖浮层，彻底消除列表布局位移与滚动跳动。

## 📦 下载文件说明

| 文件名 | 适用场景 |
| :--- | :--- |
| `RustWinSettings-0.1.5-x64-setup.exe` | **推荐** — 标准 Windows 10 / 11 安装包（安装时授予管理员权限、支持选语言与接管方式，卸载自动还原） |
| `RustWinSettings-0.1.5-x64-portable.zip` | 绿色便携压缩包（解压即用，含热键守护程序与 MIT 协议文件，同时用于从 `v0.1.2` / `v0.1.3` / `v0.1.4` 热更新） |
| `RustWinSettings-0.1.5-x64.exe` | 单文件极速体验版（无需安装，直接运行） |
| `SHA256SUMS.txt` | 全部发布产物的 SHA-256 校验值（UTF-8 无 BOM） |

> 开源协议：**MIT License** · 项目主页：https://github.com/Loveyou117/RustWinSettings
