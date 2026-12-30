<div align="center">
  <img src="assets/icon-256.png" alt="RustWinSettings Logo" width="112" height="112" />
  <h1>RustWinSettings</h1>
  <p><strong>A blazing-fast, visually refined Windows 11 Settings replacement built with Rust, GPUI (<code>gpui-fast</code>), and native Win32/COM/DWM APIs.</strong></p>

  <p>
    <a href="README.md">简体中文</a> ·
    <a href="README.zh-TW.md">繁體中文</a> ·
    <a href="README.en.md"><b>English</b></a>
  </p>

  <p>
    <a href="https://github.com/Loveyou117/RustWinSettings/releases"><img src="https://img.shields.io/github/v/release/Loveyou117/RustWinSettings?color=3b82f6&label=Release" alt="Release" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-22c55e.svg" alt="MIT License" /></a>
    <img src="https://img.shields.io/badge/Platform-Windows%2011%20(x64)-0078D4?logo=windows11" alt="Windows 11" />
    <img src="https://img.shields.io/badge/Built%20with-Rust%20%2B%20GPUI%20Fast-f97316?logo=rust" alt="Rust + GPUI" />
  </p>
</div>

---

## What is RustWinSettings?

**RustWinSettings** is an open-source (MIT-licensed) native replacement for the stock Windows 11 Settings app.

It keeps Windows 11's familiar 12-category navigation layout (*Home, System, Bluetooth & Devices, Network & Internet, Personalization, Apps, Accounts, Time & Language, Gaming, Accessibility, Privacy & Security, Windows Update*) so there is zero learning curve — while rewriting every single panel from scratch in **Rust** with GPU-accelerated **GPUI (`gpui-fast`)** rendering and direct **Win32 / COM / DWM** system calls.

It also serves as a unified control hub and **one-click installer** for the popular Rust Windows desktop suite: [**Argus**](https://github.com/Ray-lea/Argus) (Task Manager), [**Arke**](https://github.com/Koimsurai/Arke) (File Explorer), and [**Smooth**](https://github.com/fursonek/smooth) (Taskbar Shell).

---

## Why Rebuild Windows 11 Settings in Rust?

Stock Windows 11 Settings relies on heavy UWP / XAML / WinUI runtimes, which leads to real everyday friction:

1. **Slow Cold Start & Heavy Memory Footprint**: Pressing `Win + I` routinely takes seconds to render and consumes 150–300+ MB of RAM.
2. **Fragmented Sub-Pages**: Audio mixers, power timeouts, per-app GPU preferences, and firewall toggles still bounce users across legacy dialogs and sluggish UWP views.
3. **Ad & Upsell Clutter**: Built-in Home and Account views push OneDrive, Microsoft 365, and Game Pass banners.
4. **Minimal Visual Customization**: No way to adjust corner radius, surface tint strength, or DWM backdrop appearance.

**RustWinSettings solves all four**:
- **Instant Startup & Zero-Lag Interaction**: Powered by `gpui-fast` (Direct3D 11), differential theme hot-reloads (no font-scan stutter when toggling dark mode or accent colors), coalesced slider worker threads, and asynchronous Win32/Registry writes.
- **100% Native Pages (Zero `ms-settings:` Fallbacks)**: Display modes & refresh rates, native GDI Gamma Night Light, default audio endpoint switcher + per-app volume mixer, Wi-Fi connect/forget, RAS VPN dialing, MSIX/UWP package management, per-app GPU preferences, color filters & StickyKeys/FilterKeys, per-profile Firewall toggles & Defender quick scan, WUA update history & Active Hours — all implemented natively in Rust.
- **Large Rounded-Corner Aesthetics (`16px` Default, `0–24px` Adjustable)**: Inspired by Arke, Smooth, and Argus, featuring concentric card/pill geometry, recessed segmented controls, surface tint levels, and real Windows 11 **Mica / Mica Alt / Acrylic / Solid** DWM backdrops.

---

## Key Features

- **Familiar 12-Section Windows 11 Layout + `Ctrl + K` Command Palette**: Jump to or toggle any system setting in milliseconds.
- **100% Reversible Default Settings Replacement**:
  - Ultra-lightweight `rws-hotkey.exe` daemon (~230 KB) intercepts `Win + I` to launch or focus RustWinSettings immediately.
  - Optional per-user (`HKCU`) `ms-settings:` protocol routing & Smooth `[tools].settings` integration — never modifies `System32`.
  - One-click restore inside the app, automatic restore on uninstall, or run `RustWinSettings.exe --restore-settings`.
- **One-Click Installer for Argus / Arke / Smooth**:
  - Official installers (Argus / Arke) download from GitHub Releases, execute, and **automatically delete the installer file afterward**.
  - Portable / green releases (such as Smooth) automatically deploy into `C:\Program Files\<AppName>\`, delete the temporary download, and **create Desktop & Start Menu `.lnk` shortcuts**.
- **Built-In Auto-Updater & Post-Upgrade Flow**:
  - Checks `Loveyou117/RustWinSettings` GitHub Releases automatically or manually, supports one-click **hot self-update & restart**.
  - On first launch after every upgrade, guides users through quick appearance setup followed by a **What's New** changelog modal.

---

## Screenshots

| Home — Dark Mode (`16px` Large Radius) | Home — Light Mode |
| :---: | :---: |
| ![Home Dark](docs/screenshots/home-dark.png) | ![Home Light](docs/screenshots/home-light.png) |

| First-Run & Upgrade Onboarding | Appearance & Corner Radius Customization |
| :---: | :---: |
| ![Onboarding](docs/screenshots/onboarding.png) | ![Personalization](docs/screenshots/personalization.png) |

---

## Download & Install

Grab the latest Windows x64 binaries from [**GitHub Releases**](https://github.com/Loveyou117/RustWinSettings/releases):

- **`RustWinSettings-0.1.0-x64-setup.exe`** *(Recommended)* — Full Windows installer including `RustWinSettings.exe`, `rws-hotkey.exe`, shortcuts, and clean uninstall restoration.
- **`RustWinSettings-0.1.0-x64-portable.zip`** — Portable archive ready to extract and run anywhere.
- **`RustWinSettings-0.1.0-x64.exe`** — Single standalone executable for instant trial.

---

## Building from Source

Requires Rust (`x86_64-pc-windows-msvc`), MSVC Build Tools, and Windows 11 SDK (`fxc.exe` on `PATH`):

```powershell
git clone https://github.com/Loveyou117/RustWinSettings.git
cd RustWinSettings
cargo test --workspace
cargo build --release --workspace
```

To package the Inno Setup installer, portable ZIP, standalone EXE, and `SHA256SUMS.txt`:

```powershell
.\packaging\build-release.ps1 -Version 0.1.0
```

---

## License

Released under the [**MIT License**](LICENSE).
