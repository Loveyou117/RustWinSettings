# RustWinSettings v0.1.7 更新日志

> 相比 `v0.1.6` 的完整更新说明（系统托盘交互加固 · 优化改进 · 修复的 Bug · 社区致谢）

## 🙏 特别致谢

非常感谢社区贡献者 **@kindragos** 在 `v0.1.6` 发布后第一时间定位并提交 **PR #12（Closes #11）**，彻底修复了原生 Win32 系统托盘的三处交互细节与并发边界问题，并补充了完整的单元测试覆盖！

## ⚡ 优化改进

- **系统托盘线程生命周期加固（PR #12 — by @kindragos）**：
  - 使用 `JoinHandle` 与启动阶段停止标志 (`TRAY_STOP_REQUESTED`) 同步管理托盘消息循环线程，调用 `stop_tray_icon()` 时可靠等待旧线程完全退出，确保后续重建托盘图标无竞态。
- **托盘点击事件纯函数化与 400ms 防抖**：
  - 将托盘回调事件抽离为纯函数 `tray_mouse_action()` 与 `should_emit_show()`，并补充 4 项覆盖点击映射、双击防抖与「停止后立即重启托盘」的单元测试。

## 🐛 修复的 Bug

- **修复系统托盘右键菜单偶发残留前台焦点 / 下次点击失效的问题（PR #12，Closes #11）**：
  - 按照微软官方 **KB135788** 规范，在 `TrackPopupMenu` 返回后立即向托盘隐藏窗口补发 `PostMessageW(hwnd, WM_NULL, 0, 0)`，确保菜单关闭后前台焦点完整释放、点击其他窗口不被吃掉且菜单可稳定再次弹出。
- **修复快速开关「后台极速唤醒」导致系统托盘图标丢失的问题（PR #12，Closes #11）**：
  - 解决此前 `stop_tray_icon()` 异步投递 `WM_TRAY_STOP` 后，紧接着 `start_tray_icon()` 误判旧 `TRAY_HWND != 0` 直接跳过、随后旧线程销毁删掉图标的竞态 Bug。
- **修复双击系统托盘图标触发两次窗口唤醒的问题（PR #12，Closes #11）**：
  - 通过 400ms 防抖合并同一双击产生的 `WM_LBUTTONUP` + `WM_LBUTTONDBLCLK` 事件对，一次双击只执行一次显示与前置唤醒。

## 📦 下载文件说明

| 文件名 | 适用场景 |
| :--- | :--- |
| `RustWinSettings-0.1.7-x64-setup.exe` | **推荐** — 标准 Windows 10 / 11 安装包（默认勾选开机静默预热、安装时授予管理员权限、支持选语言与接管方式，卸载自动还原） |
| `RustWinSettings-0.1.7-x64-portable.zip` | 绿色便携压缩包（解压即用，含热键守护程序与 MIT 协议文件，同时用于从 `v0.1.2` – `v0.1.6` 热更新） |
| `RustWinSettings-0.1.7-x64.exe` | 单文件极速体验版（无需安装，直接运行） |
| `SHA256SUMS.txt` | 全部发布产物的 SHA-256 校验值（UTF-8 无 BOM） |

> 开源协议：**MIT License** · 项目主页：https://github.com/Loveyou117/RustWinSettings
