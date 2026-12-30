<div align="center">
  <img src="assets/icon-256.png" alt="RustWinSettings Logo" width="112" height="112" />
  <h1>RustWinSettings</h1>
  <p><strong>使用 Rust + GPUI (gpui-fast) + 原生 Win32/COM/DWM 重構的極速 Windows 11 系統設定中心</strong></p>

  <p>
    <a href="README.md">简体中文</a> ·
    <a href="README.zh-TW.md"><b>繁體中文</b></a> ·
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

## 這是什麼軟體？

**RustWinSettings** 是一款完全開源（MIT 授權）的 **Windows 11 原生「設定」現代替代工具**。

它完整延續 Windows 11 使用者最熟悉的 12 大設定分類結構（首頁、系統、藍牙與裝置、網路、個人化、應用程式、帳戶、時間與語言、遊戲、協助工具、隱私與安全性、Windows Update），但底層 100% 採用 **Rust**、GPU 硬體加速介面框架 **GPUI (`gpui-fast`)** 與 **Windows 原生 Win32 / COM / DWM API** 從零打造。您可以單純將它作為高速控制台使用，也能一鍵啟用完全可逆的 **`Win + I` / `ms-settings:` 接管**，徹底取代 Windows 內建設定。

同時，它也整合了 **Rust Windows 桌面三件套**——支援 [**Argus**](https://github.com/Ray-lea/Argus)（工作管理員）、[**Arke**](https://github.com/Koimsurai/Arke)（檔案總管）與 [**Smooth**](https://github.com/fursonek/smooth)（工作列殼層）的**一鍵下載安裝**與視覺化集中管理。

---

## 為什麼要這麼做？

Windows 11 內建的「設定」應用程式建立在龐大的 UWP / XAML / WinUI 執行環境之上，日常使用常見以下痛點：

1. **啟動緩慢、記憶體佔用高**：按下 `Win + I` 常需等待數秒載入，常駐記憶體動輒 150–300 MB 以上。
2. **功能散落、頻繁跳轉**：聲音混音器、防火牆、電源計畫與顯卡設定仍分散於舊版控制台與新版設定之間。
3. **無所不在的推廣橫幅**：首頁與帳戶頁面充斥 OneDrive 與 Microsoft 365 推銷卡片。
4. **外觀客製化空間受限**：無法自由調整卡片大圓角（R 角）、背景材質（Mica / Mica Alt / Acrylic）或版面密度。

**RustWinSettings 的設計初衷**：
- **毫秒級冷啟動、操作零卡頓**：導入 `gpui-fast` 與差分化主題熱更新，切換深色模式、強調色或拖動滑桿完全不阻塞介面。
- **全原生重構，不跳回系統內建設定**：顯示器解析度/更新率、原生 Gamma 護眼模式、各應用程式獨立音量混音器、Wi-Fi 密碼直連、VPN 撥號、MSIX 商店應用管理、單獨程式 GPU 顯卡偏好、色彩濾鏡、防火牆開關與 WUA 更新紀錄全數原生內建。
- **預設大圓角 (`16px`) 美學**：可透過滑桿即時在 `0–24px` 之間自由調整圓角大小，並自動維持同心圓視覺層次。

---

## 核心功能亮點

- **極致流暢與外觀客製化**：`gpui-fast` D3D11 硬體加速、原生 Windows 11 `Mica` / `Mica Alt` / `Acrylic` / 實色背景、4 種深色底色基底、3 級表面著色強度與連續可調的大圓角滑桿。
- **12 大系統分區完整覆蓋**：從硬體顯示、音訊裝置、藍牙掃描、觸控板、網路代理，到隱私權限（ConsentStore）、防火牆、遊戲模式、HAGS、VRR 與更新暫停，全部一站完成。
- **Rust 桌面三件套一鍵安裝**：
  - 官方安裝程式（Argus / Arke）：自動從 GitHub Release 下載執行安裝，**安裝完畢自動刪除安裝檔**。
  - 綠色可攜版（如 Smooth）：自動部署至 `C:\Program Files\Smooth\`、清除暫存檔，並**自動建立桌面與開始功能表捷徑**。
- **100% 可逆系統接管**：輕量熱鍵守護程式 `rws-hotkey.exe` 接管 `Win + I`，搭配使用者級 `HKCU` 的 `ms-settings:` 協議路由；隨時可一鍵還原，或執行 `RustWinSettings.exe --restore-settings` 恢復系統預設行為。
- **自動更新與升級引導**：內建 GitHub Release 檢查與一鍵熱更新重啟；每次更新後首次啟動會依序呈現「互動引導設定」與「本次更新內容」。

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

請前往 [**GitHub Releases**](https://github.com/Loveyou117/RustWinSettings/releases) 下載最新版本：

- `RustWinSettings-0.1.0-x64-setup.exe`（**推薦** — 標準 Windows 安裝程式，含主程式與 `rws-hotkey.exe` 熱鍵守護）
- `RustWinSettings-0.1.0-x64-portable.zip`（綠色可攜壓縮包，解壓縮即可使用）
- `RustWinSettings-0.1.0-x64.exe`（單檔體驗版）

---

## 自行建置

```powershell
git clone https://github.com/Loveyou117/RustWinSettings.git
cd RustWinSettings
cargo test --workspace
cargo build --release --workspace
```

---

## 授權條款

本專案採用 [**MIT License**](LICENSE) 開源授權。
