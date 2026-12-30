<div align="center">
  <img src="assets/icon-256.png" alt="RustWinSettings Logo" width="112" height="112" />
  <h1>RustWinSettings</h1>
  <p><strong>使用 Rust + GPUI (gpui-fast) + 原生 Win32/COM/DWM 重構的極速 Windows 10 / 11 系統設定中心</strong></p>

  <p>
    <a href="README.md">简体中文</a> ·
    <a href="README.zh-TW.md"><b>繁體中文</b></a> ·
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

## 這是什麼軟體？

**RustWinSettings** 是一款完全開源（MIT 授權）的 **Windows 10 / Windows 11 原生「設定」現代替代工具**。

它沿用 Windows 使用者最熟悉的 12 大系統設定分類（首頁、系統、藍牙與裝置、網路與網際網路、個人化、應用程式、帳戶、時間與語言、遊戲、協助工具、隱私與安全性、Windows Update），並提供獨立的 **軟體設定** 與 **關於** 分區；底層 100% 採用 **Rust**、GPU 硬體加速框架 **GPUI (`gpui-fast`)** 與 **Windows 原生 Win32 / COM / WinRT / DWM API** 從零打造。您可以單純將其作為輕量高速的控制台使用，也能按需求啟用完全可逆的 **`Win + I` 快速鍵接管**或**全面系統設定接管**（含 `ms-settings:` 協定與桌面右鍵「顯示設定 / 個人化」）。

同時，它也是 **Rust Windows 桌面三件套** 的統一管理與一鍵安裝中樞——內建對 [**Argus**](https://github.com/Ray-lea/Argus)（工作管理員）、[**Arke**](https://github.com/Koimsurai/Arke)（檔案總管）與 [**Smooth**](https://github.com/fursonek/smooth)（工作列殼層）的自動偵測、下載安裝與視覺化設定。

---

## 為什麼要這麼做？

Windows 內建「設定」應用程式建立在龐大的 UWP / XAML / WinUI 執行環境之上，日常高頻使用常見以下痛點：

1. **啟動緩慢、記憶體佔用高**：按下 `Win + I` 常需等待載入，搭配宿主程序常駐記憶體動輒超過 250 MB。
2. **功能割裂、頻繁跳轉**：音量混音器、環境變數、電源動作、顯卡偏好、防火牆、BitLocker 與選用功能仍分散於新設定與傳統控制台之間。
3. **推廣卡片與廣告干擾**：首頁與帳戶頁面充斥 OneDrive、Microsoft 365 與 Xbox Game Pass 推銷橫幅。
4. **外觀與操作客製化受限**：無法自由調整視窗與卡片圓角、背景材質強度、提示停留時間或即時切換三語介面。

**RustWinSettings 的設計初衷**：
- **更輕更快**：Direct3D 11 硬體加速與背景非同步載入架構，冷啟動約 0.8 秒、執行記憶體佔用較原生設定降低約 57%、閒置 CPU 佔用 `0%`，無 WebView / Electron 額外負擔。
- **全原生覆蓋，告別跳回系統內建設定**：完整涵蓋 Windows 10 與 Windows 11 核心與進階設定，並依據系統版本自動適配，絕大多數操作皆可在軟體內一站完成。
- **現代美學與高度客製化**：預設 `16px` 大圓角與同心圓視覺層次，支援 `0–24px` 連續拖動調節、滑動指示動效、原生 DWM 材質與三語即時切換。

---

## 核心功能

### 1. 極致流暢與外觀客製化
- **GPUI Fast GPU 加速**：Direct3D 11 原生繪製，耗時查詢與註冊表寫入均於背景非同步執行，切換深色模式、強調色與分頁即時反應。
- **Windows 10 / 11 自動版本適配**：依系統版本自動顯示對應系統的專屬設定並隱藏不相容項目（例如在 Windows 10 隱藏經典右鍵選單/動態光效/自動 HDR，在 Windows 11 隱藏工作列停靠方向/全螢幕開始/Xbox 網路）。
- **大圓角 (`0–24px`) 與原生 DWM 材質**：支援 `Mica`、`Mica Alt`、`Acrylic` 與 `純色實底`，提供 4 種深色基底、3 級表面著色強度與自訂提示停留秒數。
- **三語即時切換與原生輸入體驗**：完整支援 **简体中文 / 繁體中文 / English** 無需重啟即時切換；統一輸入框高度並遵循 Windows 原生字元與長度規則，內建視覺化日曆與時鐘選擇器。

### 2. 全量 Windows 10 / 11 原生設定
| 分區 | 原生功能涵蓋 |
| :--- | :--- |
| **首頁** | 無廣告裝置總覽、CPU/記憶體/系統磁碟即時狀態、護眼/深色/代理/靜音等快速開關、`Ctrl + K` 全域搜尋 |
| **系統** | 解析度與更新率下拉選擇、DPI 縮放與螢幕方向、多螢幕投影與 HDR、原生 Gamma 護眼與亮度；輸出/麥克風音量、預設音訊裝置、各程式獨立混音器與 Windows Sonic；電源模式、闔蓋與按鈕動作、AC/DC 逾時與快速啟動；儲存空間分類掃描與預設磁碟、專注輔助、鄰近分享、Miracast、重新命名電腦與環境變數編輯器 |
| **藍牙與裝置** | 藍牙總開關（WinRT）、裝置掃描、原生配對與取消配對；精確式觸控板、滑鼠與滾輪、印表機佇列、自動播放、USB 通知、相機/掃描器與 Windows Ink |
| **網路與網際網路** | Wi-Fi 掃描/連線/中斷/忘記網路、飛航模式、行動熱點設定、靜態 IPv4/DHCP、計量付費、開機流量統計、RAS VPN 撥號、系統代理、刷新 DNS 與網路重設 |
| **個人化** | 桌布（圖片/純色/投影片放映/Windows 焦點）、鎖定畫面與螢幕保護程式；工作列配置、自動隱藏、多螢幕、時鐘秒數（Win11）與全螢幕開始（Win10）；桌面系統圖示、本機字型搜尋與安裝、動態光效（Win11）與經典右鍵選單（Win11） |
| **應用程式** | Win32 與 Microsoft Store (MSIX/UWP) 程式管理（依名稱/容量/安裝日期排序、帶進度條靜默解除安裝）、預設應用程式選擇器、開機啟動項、Windows 選用功能 (DISM)、應用程式執行別名與系統服務 |
| **帳戶 / 時間與語言** | 本機帳戶建立彈窗（標準/管理員）、改密、停用/刪除與更換頭像、原生 Microsoft 帳戶登入、Windows Hello 與工作學校帳戶；完整系統時區、自動時區/日光節約、自訂 NTP、視覺化日曆與時鐘、地區格式、200+ 鍵盤配置與語言套件 |
| **遊戲 / 協助工具** | 遊戲模式、Game Bar、HAGS、VRR、視窗化遊戲最佳化與自動 HDR（Win11）、GameDVR 錄影設定、單獨程式 GPU 偏好、Xbox 網路（Win10）；文字縮放、色彩濾鏡、放大鏡、朗讀程式、指標色彩、相黏鍵/篩選鍵、視覺閃爍提醒、即時字幕與語音存取（Win11） |
| **隱私安全 / 更新** | Defender 即時防護/快速掃描/排除項目與永久停用恢復、核心隔離 (HVCI)、UAC 四檔、BitLocker 復原金鑰、防火牆三網路開關與 8 項硬體權限；暫停更新、永久停用與恢復 Windows Update、使用時段、傳遞最佳化限速、WUA 更新記錄與已安裝 KB 解除安裝 |
| **軟體設定** | 集中調整本軟體外觀、圓角大小、DWM 材質、介面語言、提示停留秒數、開機自啟與系統接管模式 |

### 3. Rust 桌面三件套一鍵安裝與聯動
- 自動偵測本機是否已安裝 **Argus**、**Arke** 與 **Smooth**。
- **一鍵安裝**：官方安裝程式下載安裝完成後**自動刪除安裝檔**；綠色可攜版（如 Smooth）自動部署至 `C:\Program Files\<軟體名>\` 並**自動建立桌面與開始功能表捷徑**。
- 視覺化讀寫三件套設定檔並支援一鍵備份快照。

### 4. 100% 可逆的系統接管與自動更新
- 安裝程式前置支援語言選擇與接管模式勾選（不接管 / 僅接管 `Win + I` / 全面接管含 `ms-settings:` 與桌面右鍵「顯示設定 / 個人化」）。
- 絕不改動系統檔，隨時可於軟體內一鍵還原、解除安裝時自動還原，或執行 `RustWinSettings.exe --restore-settings`。
- 內建 GitHub Releases 檢查與 `SHA-256` 校驗熱更新重啟；每次升級首次啟動依序呈現互動引導與本次更新內容。

---

## 介面預覽

| 首頁深色模式（預設 16px 大圓角） | 首頁淺色模式 |
| :---: | :---: |
| ![Home Dark](docs/screenshots/home-dark.png) | ![Home Light](docs/screenshots/home-light.png) |

| 首次引導與即時圓角預覽 | 外觀客製化設定 |
| :---: | :---: |
| ![Onboarding](docs/screenshots/onboarding.png) | ![Personalization](docs/screenshots/personalization.png) |

---

## 下載與安裝

請前往 [**GitHub Releases**](https://github.com/Loveyou117/RustWinSettings/releases) 下載最新版本（所有歷史版本皆持續保留）：

- `RustWinSettings-0.1.1-x64-setup.exe`（**推薦** — 標準 Windows 10 / 11 安裝程式，支援安裝前選語言與接管模式，解除安裝自動還原）
- `RustWinSettings-0.1.1-x64-portable.zip`（綠色可攜壓縮包，解壓縮即可使用）
- `RustWinSettings-0.1.1-x64.exe`（單檔體驗版）

---

## 自行建置

```powershell
git clone https://github.com/Loveyou117/RustWinSettings.git
cd RustWinSettings
cargo test --workspace
cargo build --release --workspace
```

打包發行檔（產物將按版本歸檔於 `dist\v<版本號>\`）：

```powershell
.\packaging\build-release.ps1 -Version 0.1.1
```

---

## 授權條款

本專案採用 [**MIT License**](LICENSE) 開源授權。
