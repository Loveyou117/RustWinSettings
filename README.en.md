<div align="center">
  <img src="assets/icon-256.png" alt="RustWinSettings Logo" width="112" height="112" />
  <h1>RustWinSettings</h1>
  <p><strong>A blazing-fast, native Windows 10 / 11 Settings replacement built with Rust, GPUI (<code>gpui-fast</code>), and native Win32/COM/WinRT/DWM APIs.</strong></p>

  <p>
    <a href="README.md">简体中文</a> ·
    <a href="README.zh-TW.md">繁體中文</a> ·
    <a href="README.en.md"><b>English</b></a>
  </p>

  <p>
    <a href="https://github.com/Loveyou117/RustWinSettings/releases"><img src="https://img.shields.io/github/v/release/Loveyou117/RustWinSettings?color=3b82f6&label=Release" alt="Release" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-22c55e.svg" alt="MIT License" /></a>
    <img src="https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011%20(x64)-0078D4?logo=windows11" alt="Windows 10 / 11" />
    <img src="https://img.shields.io/badge/Built%20with-Rust%20%2B%20GPUI%20Fast-f97316?logo=rust" alt="Rust + GPUI" />
  </p>
</div>

---

## What is RustWinSettings?

**RustWinSettings** is an open-source (MIT-licensed) native replacement for the built-in **Windows 10 and Windows 11 Settings** app.

It keeps Windows' familiar 12-section navigation (*Home, System, Bluetooth & Devices, Network & Internet, Personalization, Apps, Accounts, Time & Language, Gaming, Accessibility, Privacy & Security, Windows Update*) alongside dedicated **App Settings** and **About** pages — while rewriting the entire UI and backend from scratch in **Rust** with GPU-accelerated **GPUI (`gpui-fast`)** rendering and direct **Win32 / COM / WinRT / DWM** system APIs. Use it standalone as a fast control hub, or enable completely reversible **`Win + I` interception** or **full Settings takeover** (including `ms-settings:` URI routing and Desktop right-click *Display settings / Personalize*).

It also acts as a unified configuration hub and **one-click installer** for the Rust Windows desktop suite: [**Argus**](https://github.com/Ray-lea/Argus) (Task Manager), [**Arke**](https://github.com/Koimsurai/Arke) (File Explorer), and [**Smooth**](https://github.com/fursonek/smooth) (Taskbar Shell).

---

## Why Rebuild Windows Settings in Rust?

Stock Windows Settings is built on heavy UWP / XAML / WinUI runtimes that introduce real everyday friction:

1. **Slow Cold Start & Heavy Memory Footprint**: Pressing `Win + I` regularly waits on runtime startup and easily uses 250+ MB of RAM across its host processes.
2. **Fragmented Controls**: Volume mixers, environment variables, lid/button actions, per-app GPU preferences, firewall profiles, BitLocker keys, and optional features remain scattered across legacy dialogs and UWP views.
3. **Ad & Upsell Banners**: Home and Account views push OneDrive, Microsoft 365, and Game Pass promos.
4. **Minimal Customization**: No control over window/card corner radius, DWM backdrop materials, toast duration, or live multi-language switching.

**RustWinSettings is designed to fix all four**:
- **Lighter & Faster**: Direct3D 11 hardware rendering and asynchronous hydration deliver ~0.8 s cold starts, ~57% lower working-set memory than stock Windows Settings, and `0%` idle CPU — with zero WebView or Electron overhead.
- **Comprehensive Native Coverage for Windows 10 & 11**: Automatically detects the host OS build to present the right OS-specific controls and hides unsupported options cleanly.
- **Refined Customizable Aesthetics**: Default `16px` concentric rounded corners (`0–24px` live adjustable), smooth sliding navigation indicators, real DWM materials (`Mica`, `Mica Alt`, `Acrylic`, `Solid`), and live trilingual UI switching.

---

## Key Features

### 1. GPU-Accelerated UI & Deep Visual Customization
- **GPUI Fast (Direct3D 11)**: Instant page navigation, single-click controls, differential theme hot-reloads, and background silent execution with live progress bars for heavy operations.
- **Automatic Windows 10 / 11 Capability Adaptation**: Adapts panels automatically to the running Windows version (e.g., showing Classic Context Menu, Dynamic Lighting, and Auto HDR on Windows 11 while showing Taskbar Edge, Full-Screen Start, and Xbox Networking on Windows 10).
- **Large Radius (`0–24px`) & DWM Materials**: Synchronized window, card, tab, and modal corner radii; 4 dark base palettes, 3 surface tint strengths, and customizable toast notification durations.
- **Live Trilingual Support & Native Input UX**: Instant switching between **Simplified Chinese**, **Traditional Chinese**, and **English** without restarting; uniform input sizing with Windows-compliant validation plus visual Calendar Date and Clock Time pickers.

### 2. Complete Native Windows 10 / 11 Settings Coverage
| Section | Native Capabilities |
| :--- | :--- |
| **Home** | Ad-free system overview, live CPU/RAM/disk status, quick toggles (Night Light, Dark Mode, Proxy, Mute, etc.), and `Ctrl + K` global command palette |
| **System** | Resolution & refresh rate dropdown, DPI scaling & orientation, multi-display topology & HDR, native GDI Gamma Night Light, brightness; output/mic volume, default audio endpoints, per-app volume mixer & Windows Sonic; power mode, lid/button actions, AC/DC timeouts & Fast Startup; storage breakdown & default save drives; Focus Assist, per-app notifications, Nearby Sharing, Miracast, Rename PC, Environment Variables editor, activation & recovery |
| **Bluetooth & Devices** | WinRT Bluetooth radio toggle, device scanning, native pairing & unpairing; Precision Touchpad gestures, mouse speed/scroll, printer queues, AutoPlay, USB notifications, camera/scanner status & Pen/Windows Ink |
| **Network & Internet** | Wi-Fi scan/connect/disconnect/forget, Airplane Mode, Mobile Hotspot (toggle, SSID & password), static IPv4/DHCP configuration, metered connection, data usage stats, RAS VPN dialing, system proxy, DNS flush & network reset |
| **Personalization** | Desktop backgrounds (Picture, Solid Color, Slideshow, Windows Spotlight), Lock Screen & Screen Saver; taskbar layout, auto-hide, multi-monitor, clock seconds (Win11) & full-screen Start (Win10); Desktop Icons, local font browser & installer, Dynamic Lighting (Win11) & Classic Context Menu (Win11) |
| **Apps** | Win32 & Microsoft Store (MSIX/UWP) apps with size/date sorting, progress-tracked silent uninstallation & broken-uninstaller cleanup; Default Apps picker, Startup apps, Windows Optional Features (DISM), App Execution Aliases & Services |
| **Accounts** | Local account management with creation modal (Standard/Admin), password change, enable/disable/delete & avatar picker; native Microsoft account sign-in dialog, Windows Hello, Work/School accounts, Dynamic Lock & Lock/Sign-out |
| **Time & Language** | Full system timezone list, auto timezone/DST, custom NTP server sync, visual Calendar & Clock pickers, 12/24h format, region & country, 200+ keyboard layout search, Windows language packs & online speech |
| **Gaming** | Game Mode, Game Bar, HAGS, VRR, Windowed Game Optimizations & Auto HDR (Win11), GameDVR capture directory/FPS/duration/audio bitrate, per-app GPU preferences & Xbox Networking diagnostics (Win10) |
| **Accessibility** | Text scaling, Color Filters, Magnifier, Narrator, pointer styles & color highlights, StickyKeys/FilterKeys, audio flash alerts, Live Captions & Voice Access (Win11) |
| **Privacy & Security** | Windows Defender real-time protection, quick scan, exclusions & permanent toggle/restore; Memory Integrity (HVCI), 4-level UAC, BitLocker status & recovery key viewer, per-profile Firewall toggles, Find My Device & 8 ConsentStore permissions |
| **Windows Update** | Pause updates (7/14/35 days), permanent Windows Update disable/restore, visual Active Hours picker, metered updates, Delivery Optimization bandwidth limits, Insider channel status, WUA update history & installed KB hotfix uninstaller |
| **App Settings** | Dedicated page for theme, corner radius, DWM material, UI language, toast duration, auto-start & Settings takeover mode |

### 3. One-Click Rust Desktop Suite Installer
- Automatically detects **Argus**, **Arke**, and **Smooth**.
- Downloads official installers from GitHub Releases and **deletes the installer automatically** after completion; deploys portable releases (like Smooth) to `C:\Program Files\<AppName>\` with **Desktop & Start Menu shortcuts**.
- Visual configuration editor and one-click config backup snapshots.

### 4. 100% Reversible Takeover & Built-In Auto-Updater
- **Pre-Install Setup Choices**: Choose language before installing and pick your takeover mode (*Standalone*, *`Win + I` hotkey only* via the lightweight ~0.8 MB RAM `rws-hotkey.exe` daemon, or *Full takeover* including `HKCU` `ms-settings:` URI routing and Desktop *Display / Personalize* context menu).
- Never touches `System32`; restore stock Windows Settings anytime from the app, via uninstall, or by running `RustWinSettings.exe --restore-settings`.
- Built-in GitHub Releases updater with `SHA-256` verification, hot self-update & restart, and post-upgrade Onboarding + What's New dialog.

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

Download the latest Windows x64 binaries from [**GitHub Releases**](https://github.com/Loveyou117/RustWinSettings/releases) (all previous versions remain archived):

- **`RustWinSettings-0.1.1-x64-setup.exe`** *(Recommended)* — Full Windows 10 / 11 installer with pre-install language selection, takeover mode options, and clean restoration on uninstall.
- **`RustWinSettings-0.1.1-x64-portable.zip`** — Portable archive ready to extract and run anywhere.
- **`RustWinSettings-0.1.1-x64.exe`** — Single standalone executable for instant trial.

---

## Building from Source

Requires Rust (`x86_64-pc-windows-msvc`), MSVC Build Tools, and Windows SDK (`fxc.exe` available):

```powershell
git clone https://github.com/Loveyou117/RustWinSettings.git
cd RustWinSettings
cargo test --workspace
cargo build --release --workspace
```

To package the installer, portable ZIP, standalone EXE, and `SHA256SUMS.txt` (archived per version under `dist\v<version>\`):

```powershell
.\packaging\build-release.ps1 -Version 0.1.1
```

---

## License

Released under the [**MIT License**](LICENSE).
