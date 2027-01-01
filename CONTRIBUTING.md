# 贡献指南（CONTRIBUTING）

感谢你关注 RustWinSettings！本文档介绍如何搭建本地开发环境、运行测试与检查，以及提交 PR 的流程约定。

## 1. 本地环境要求

| 依赖 | 说明 |
| --- | --- |
| Windows 10 / 11 (x64) | 项目仅支持 Windows 平台 |
| Rust stable (MSVC 工具链) | `rustup` 默认安装的 `x86_64-pc-windows-msvc` 目标 |
| Visual Studio Build Tools + Windows 10/11 SDK | C/C++ 生成工具与 SDK；SDK 中的 `fxc.exe` 用于编译着色器资源 |
| Git | 提交与分支管理 |

安装 Build Tools 时请至少勾选「使用 C++ 的桌面开发」工作负载；若 `fxc.exe` 不在 PATH 中，可参考 `.github/workflows/release.yml` 中「Add Windows SDK (fxc.exe) to PATH」的做法，把 `C:\Program Files (x86)\Windows Kits\10\bin\<版本>\x64` 加入 PATH。

## 2. 获取代码与构建

```powershell
git clone https://github.com/Loveyou117/RustWinSettings.git
cd RustWinSettings

# 一键构建 Release（推荐，见 build.ps1）
.\build.ps1

# 或手动构建
cargo build --release --workspace
```

构建产物：

- 主程序：`target\release\RustWinSettings.exe`
- 快捷键守护进程：`target\release\rws-hotkey.exe`

日常调试可直接 `cargo run -p rust-win-settings`（注意：主程序清单要求管理员权限运行）。

## 3. 提交前检查

所有 PR 在提交前请确保以下命令全部通过（CI 会在 Windows 上自动运行 `cargo check` 与 `cargo test`）：

```powershell
cargo fmt --all                 # 代码格式化
cargo clippy --workspace        # 静态检查，新增代码不要引入新告警
cargo test --workspace          # 单元测试
cargo check --workspace --all-targets
```

涉及 UI 改动时，请在 PR 描述中附上改动前后的对比截图。

## 4. PR 流程与协作约定

1. **认领**：在对应 Issue 下评论认领后再动工；没有 Issue 的新功能建议先开 Issue 讨论方案，达成一致后再实现；
2. **分支**：基于最新的 `main` 拉取特性分支，**每个 PR 聚焦一个小目标**，方便快速 Review 和合并；
3. **提交信息**：遵循 [Conventional Commits](https://www.conventionalcommits.org/zh-hans/)（`feat:` / `fix:` / `docs:` / `chore:` 等）；
4. **PR 描述**：写清根因（或功能背景）、改动点、验证结果；修复类 PR 使用 `Closes #<issue号>` 关联 Issue；
5. **i18n 规范**：所有用户可见文案统一使用 `rws_core::tr` / `tr_owned`，并同步补齐 简体中文 / 繁體中文 / English 三语；
6. **版本号与发布**：版本号与 `packaging/` 发布脚本由维护者统一在发版时维护，日常 PR 无需改动；
7. **平台 API**：Win32 / COM / WinRT 调用请放在 `crates/win-api`，保持后台线程执行、失败时优雅降级，并尽量补充单元测试。

## 5. 仓库结构速览

```
crates/
├── app/             # 主程序：12 个设置页面、主题引擎、模态框等 UI 层
├── core/            # 配置、注册表读写、i18n、校验
├── win-api/         # Win32 / COM / WinRT 系统接口封装
├── hotkey-daemon/   # Win+I 快捷键接管守护进程
├── shell-suite/     # Argus / Arke 等套件集成与安装器
└── updater/         # 应用内更新
```

有任何问题欢迎在 Issue 中 @ 维护者讨论。再次感谢你的贡献！
