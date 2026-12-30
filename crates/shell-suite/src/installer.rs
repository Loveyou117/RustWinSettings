use anyhow::{Context, Result, anyhow};
use rws_updater::{download_file_with_progress, fetch_latest_github_release};
use rws_win_api::reg::to_wide;
use std::path::{Path, PathBuf};
use std::process::Command;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, IPersistFile,
};
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
use windows::core::{Interface, PCWSTR};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuiteApp {
    Argus,
    Arke,
    Smooth,
}

impl SuiteApp {
    pub fn display_name(self) -> &'static str {
        match self {
            SuiteApp::Argus => "Argus",
            SuiteApp::Arke => "Arke",
            SuiteApp::Smooth => "Smooth",
        }
    }

    pub fn github_repo(self) -> (&'static str, &'static str) {
        match self {
            SuiteApp::Argus => ("Ray-lea", "Argus"),
            SuiteApp::Arke => ("Koimsurai", "Arke"),
            SuiteApp::Smooth => ("fursonek", "smooth"),
        }
    }

    pub fn default_exe_name(self) -> &'static str {
        match self {
            SuiteApp::Argus => "argus.exe",
            SuiteApp::Arke => "arke.exe",
            SuiteApp::Smooth => "smooth.exe",
        }
    }
}

/// Creates a standard Windows `.lnk` shortcut via COM `IShellLinkW` + `IPersistFile`.
pub fn create_windows_shortcut(target_exe: &Path, shortcut_path: &Path, desc: &str) -> Result<()> {
    if let Some(p) = shortcut_path.parent() {
        std::fs::create_dir_all(p)?;
    }
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)
            .map_err(|e| {
                anyhow!(
                    "{}",
                    rws_core::t_cur_owned(
                        format!("创建 ShellLink COM 对象失败: {}", e),
                        format!("建立 ShellLink COM 物件失敗: {}", e),
                        format!("Failed to create ShellLink COM object: {}", e),
                    )
                )
            })?;

        let target_w = to_wide(&target_exe.to_string_lossy());
        link.SetPath(PCWSTR(target_w.as_ptr()))?;

        if let Some(workdir) = target_exe.parent() {
            let wd_w = to_wide(&workdir.to_string_lossy());
            link.SetWorkingDirectory(PCWSTR(wd_w.as_ptr()))?;
        }

        let desc_w = to_wide(desc);
        link.SetDescription(PCWSTR(desc_w.as_ptr()))?;

        let persist: IPersistFile = link.cast()?;
        let lnk_w = to_wide(&shortcut_path.to_string_lossy());
        persist.Save(PCWSTR(lnk_w.as_ptr()), true)?;
    }
    Ok(())
}

fn create_desktop_and_start_menu_shortcuts(app: SuiteApp, exe_path: &Path) {
    let name = format!("{}.lnk", app.display_name());
    if let Some(profile) = std::env::var_os("USERPROFILE") {
        let desktop = PathBuf::from(profile).join("Desktop").join(&name);
        let _ = create_windows_shortcut(exe_path, &desktop, app.display_name());
    }
    if let Some(appdata) = std::env::var_os("APPDATA") {
        let start_menu = PathBuf::from(appdata)
            .join(r"Microsoft\Windows\Start Menu\Programs")
            .join(&name);
        let _ = create_windows_shortcut(exe_path, &start_menu, app.display_name());
    }
}

/// One-click download & install Argus / Arke / Smooth directly from official GitHub Releases:
/// - Installer assets (`*-setup.exe` / `.msi`): run installer, wait for exit, auto-delete installer.
/// - Portable / Green assets (`.zip` or standalone `.exe` such as Smooth):
///   create folder `C:\Program Files\<AppName>\`, deploy files there, delete temp download,
///   and automatically create Desktop + Start Menu `.lnk` shortcuts!
pub fn install_suite_app<F>(app: SuiteApp, mut on_progress: F) -> Result<String>
where
    F: FnMut(&str, u64, Option<u64>),
{
    let (owner, repo) = app.github_repo();
    on_progress(
        rws_core::t_cur("正在获取官方最新版本...", "正在取得官方最新版本...", "Fetching latest official release..."),
        0,
        None,
    );
    let release = fetch_latest_github_release(owner, repo, "0.0.0")?;

    let is_arm = cfg!(target_arch = "aarch64");
    let arch_ok = |name: &str| {
        let l = name.to_lowercase();
        if is_arm {
            l.contains("arm64")
        } else {
            !l.contains("arm64")
        }
    };

    // Prefer official installer (-setup.exe / .msi); fallback to standalone green .exe or .zip
    let setup_asset = release.assets.iter().find(|a| {
        let l = a.name.to_lowercase();
        arch_ok(&l) && ((l.contains("setup") && l.ends_with(".exe")) || l.ends_with(".msi"))
    });

    let portable_asset = release.assets.iter().find(|a| {
        let l = a.name.to_lowercase();
        arch_ok(&l)
            && !l.contains("setup")
            && (l.ends_with(".exe") || l.ends_with(".zip"))
            && !l.contains("sha256")
            && !l.contains("minisig")
    });

    let temp_dir = std::env::temp_dir().join("rws-suite-installers");
    std::fs::create_dir_all(&temp_dir)?;

    if let Some(asset) = setup_asset {
        let installer_path = temp_dir.join(&asset.name);
        on_progress(
            &rws_core::t_cur_owned(
                format!("正在下载安装包 {}...", asset.name),
                format!("正在下載安裝包 {}...", asset.name),
                format!("Downloading installer {}...", asset.name),
            ),
            0,
            None,
        );
        download_file_with_progress(&asset.download_url, &installer_path, |dl, tot| {
            on_progress(
                &rws_core::t_cur_owned(
                    format!("正在下载 {}...", asset.name),
                    format!("正在下載 {}...", asset.name),
                    format!("Downloading {}...", asset.name),
                ),
                dl,
                tot,
            );
        })?;

        on_progress(
            &rws_core::t_cur_owned(
                format!("正在运行安装程序 {}...", asset.name),
                format!("正在執行安裝程式 {}...", asset.name),
                format!("Running installer {}...", asset.name),
            ),
            100,
            Some(100),
        );
        let status = if asset.name.to_lowercase().ends_with(".msi") {
            Command::new("msiexec")
                .args(["/i", &installer_path.to_string_lossy()])
                .status()
                .with_context(|| {
                    rws_core::t_cur("启动 MSI 安装器失败", "啟動 MSI 安裝程式失敗", "Failed to launch MSI installer")
                })?
        } else {
            Command::new(&installer_path)
                .status()
                .with_context(|| {
                    rws_core::t_cur("启动 EXE 安装器失败", "啟動 EXE 安裝程式失敗", "Failed to launch EXE installer")
                })?
        };

        // Always delete downloaded installer after installation completes
        let _ = std::fs::remove_file(&installer_path);

        if status.success() {
            Ok(rws_core::t_cur_owned(
                format!("{} {} 安装完成，已自动清理临时安装包", app.display_name(), release.tag),
                format!("{} {} 安裝完成，已自動清理暫存安裝包", app.display_name(), release.tag),
                format!("{} {} installed; temporary installer cleaned up", app.display_name(), release.tag),
            ))
        } else {
            Err(anyhow!(
                "{}",
                rws_core::t_cur_owned(
                    format!("{} 安装程序退出码 {:?}（已清理临时安装包）", app.display_name(), status.code()),
                    format!("{} 安裝程式結束代碼 {:?}（已清理暫存安裝包）", app.display_name(), status.code()),
                    format!("{} installer exited with code {:?} (temp installer cleaned up)", app.display_name(), status.code()),
                )
            ))
        }
    } else if let Some(asset) = portable_asset {
        let dl_path = temp_dir.join(&asset.name);
        on_progress(
            &rws_core::t_cur_owned(
                format!("正在下载绿色版 {}...", asset.name),
                format!("正在下載可攜版 {}...", asset.name),
                format!("Downloading portable build {}...", asset.name),
            ),
            0,
            None,
        );
        download_file_with_progress(&asset.download_url, &dl_path, |dl, tot| {
            on_progress(
                &rws_core::t_cur_owned(
                    format!("正在下载 {}...", asset.name),
                    format!("正在下載 {}...", asset.name),
                    format!("Downloading {}...", asset.name),
                ),
                dl,
                tot,
            );
        })?;

        // Deploy portable / green version into C:\Program Files\<AppName>\
        let install_dir = PathBuf::from(r"C:\Program Files").join(app.display_name());
        std::fs::create_dir_all(&install_dir).with_context(|| {
            rws_core::t_cur_owned(
                format!("创建安装目录 {} 失败（请以管理员权限运行）", install_dir.display()),
                format!("建立安裝目錄 {} 失敗（請以系統管理員權限執行）", install_dir.display()),
                format!("Failed to create install folder {} (run as Administrator)", install_dir.display()),
            )
        })?;

        let target_exe = install_dir.join(app.default_exe_name());
        on_progress(
            &rws_core::t_cur_owned(
                format!("正在部署至 {}...", install_dir.display()),
                format!("正在部署至 {}...", install_dir.display()),
                format!("Deploying to {}...", install_dir.display()),
            ),
            100,
            Some(100),
        );

        if asset.name.to_lowercase().ends_with(".zip") {
            let f = std::fs::File::open(&dl_path)?;
            let mut archive = zip::ZipArchive::new(f)?;
            for i in 0..archive.len() {
                let mut entry = archive.by_index(i)?;
                let out_p = install_dir.join(entry.mangled_name());
                if entry.is_dir() {
                    std::fs::create_dir_all(&out_p)?;
                } else {
                    if let Some(par) = out_p.parent() {
                        std::fs::create_dir_all(par)?;
                    }
                    let mut out_f = std::fs::File::create(&out_p)?;
                    std::io::copy(&mut entry, &mut out_f)?;
                }
            }
            let _ = std::fs::remove_file(&dl_path);
        } else {
            std::fs::copy(&dl_path, &target_exe)?;
            let _ = std::fs::remove_file(&dl_path);
        }

        // Create Desktop & Start Menu shortcuts automatically
        if target_exe.exists() {
            create_desktop_and_start_menu_shortcuts(app, &target_exe);
        }

        Ok(rws_core::t_cur_owned(
            format!(
                "{} {} 已部署至 {}，创建桌面与开始菜单快捷方式并清理下载包",
                app.display_name(),
                release.tag,
                install_dir.display()
            ),
            format!(
                "{} {} 已部署至 {}，建立桌面與開始功能表捷徑並清理下載包",
                app.display_name(),
                release.tag,
                install_dir.display()
            ),
            format!(
                "{} {} deployed to {} with Desktop & Start Menu shortcuts",
                app.display_name(),
                release.tag,
                install_dir.display()
            ),
        ))
    } else {
        Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("未在 {}/{} {} 中找到可用的 Windows 安装包或绿色版程序", owner, repo, release.tag),
                format!("未在 {}/{} {} 中找到可用的 Windows 安裝包或可攜版程式", owner, repo, release.tag),
                format!("No compatible Windows installer or portable binary found in {}/{} {}", owner, repo, release.tag),
            )
        ))
    }
}
