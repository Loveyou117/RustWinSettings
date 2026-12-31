# RustWinSettings v0.1.4 更新日志

> 相比 `v0.1.3` 的完整更新说明（新增功能 · 优化改进 · 修复的 Bug）

## ✨ 新增功能

- **应用 → 默认应用升级为三层合规应用内管理引擎（不再自动跳转 Windows 设置）**：
  - **未锁定 / 自定义扩展名**：直接写入 `HKCU\Software\Classes` 并调用 `SHChangeNotify`，应用内立即生效。
  - **受保护扩展名与浏览器协议（`http` / `https` / `.pdf` 等）**：在 Windows 10/11 Pro/Enterprise/Education 下，通过微软官方 `DISM` + `DefaultAssociationsConfiguration` 策略 XML 在应用内直接保存关联（支持随时一键「清除策略托管」），全程不跳转 Windows 默认设置。
  - **自定义扩展名入口与文件属性即时生效**：顶部新增任意扩展名（如 `.md` / `.json` / `.mkv`）查找与管理栏；文件扩展名选择弹窗底部新增「立即生效（文件属性）」按钮，调用官方 `SHObjectProperties` 轻量弹窗当场完成持久化。
- **账户 → 「登录方式」1:1 复刻 Windows 11 原生四项手风琴卡片**：
  - 完整呈现 **面部识别 (Windows Hello)**、**指纹识别 (Windows Hello)**、**PIN (Windows Hello)**、**安全密钥** 四张可点击展开/收起卡片，不再跳往 Windows 默认设置。
- **原生 WinBio 生物识别与 WebAuthn (FIDO2) 硬件能力集成**：
  - 动态接入官方文档化 `winbio.dll`，支持真实枚举红外摄像头与指纹识别器、提供**应用内交互式指纹录入向导**（`WinBioEnrollBegin/Capture/Commit`）与模板删除（`WinBioDeleteTemplate`）。
  - 动态接入官方文档化 `webauthn.dll`，实时展示 WebAuthn API 版本与 USB FIDO2 安全密钥，点击「管理 / 验证物理安全密钥」直接唤起 Windows 安全中心独立的 FIDO2 验证弹窗。

## ⚡ 优化改进

- **Windows Hello 硬件与安全模块探测独立并行化**：在软件启动时独立后台预热，进入账户页即可直观展示每项可用性、真实不可用原因及前置状态徽章（TPM 2.0、账户类型、登录密码、WebAuthn 版本）。
- **应用内一键前提修复**：针对不同缺失前提提供就地操作——内置 `Administrator` 一键打开「创建常规本地账户」弹窗、未设密码一键打开「添加账户密码」弹窗、策略/服务关闭一键启用 `WbioSrvc` 与便捷 PIN 策略。

## 🐛 修复的 Bug

- **修复「应用 → 默认应用」点击候选应用后自动跳转到 Windows 默认设置的问题**。
- **修复「账户 → 管理 PIN / Hello」点击后错误跳转到 Windows 默认设置的问题**。
- **修复内置 `Administrator`（RID-500）账户误报“已配置 PIN”的检测缺陷**：改为基于当前进程令牌 SID 与 WinRT `KeyCredentialManager::IsSupportedAsync()` 真实判定，与 Windows 原生状态完全一致。

## 📦 下载文件说明

| 文件名 | 适用场景 |
| :--- | :--- |
| `RustWinSettings-0.1.4-x64-setup.exe` | **推荐** — 标准 Windows 10 / 11 安装包（安装时授予管理员权限、支持选语言与接管方式，卸载自动还原） |
| `RustWinSettings-0.1.4-x64-portable.zip` | 绿色便携压缩包（解压即用，含热键守护程序与 MIT 协议文件，同时用于 v0.1.2 / v0.1.3 热更新） |
| `RustWinSettings-0.1.4-x64.exe` | 单文件极速体验版（无需安装，直接运行） |
| `SHA256SUMS.txt` | 全部发布产物的 SHA-256 校验值（UTF-8 无 BOM） |

> 开源协议：**MIT License** · 项目主页：https://github.com/Loveyou117/RustWinSettings
