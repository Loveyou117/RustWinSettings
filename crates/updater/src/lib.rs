use anyhow::{Context, Result, anyhow};
use rws_core::version::{APP_VERSION, GITHUB_OWNER, GITHUB_REPO, is_newer_version};
use sha2::{Digest, Sha256};
use std::ffi::OsStr;
use std::io::{Read, Write};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn updater_log_path() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("RustWinSettings").join("updater.log")
}

fn log_updater(msg: &str) {
    let path = updater_log_path();
    if let Some(p) = path.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let _ = writeln!(f, "[{}] {}", ts, msg);
    }
}

fn dir_is_writable(dir: &Path) -> bool {
    let probe = dir.join(format!(".rws_write_probe_{}", std::process::id()));
    match std::fs::OpenOptions::new().write(true).create_new(true).open(&probe) {
        Ok(_) => {
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

fn is_hotkey_running_now() -> bool {
    Command::new("tasklist")
        .args(["/FI", "IMAGENAME eq rws-hotkey.exe", "/NH"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_lowercase().contains("rws-hotkey.exe"))
        .unwrap_or(false)
}

fn launch_cmd_script(script_path: &Path, elevate: bool) -> Result<()> {
    let args = format!("/C \"\"{}\"", script_path.display());
    if !elevate {
        Command::new("cmd.exe")
            .args(["/C", &script_path.to_string_lossy()])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()?;
        return Ok(());
    }
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
    use windows::core::PCWSTR;

    let to_wide = |s: &str| -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    };
    let verb = to_wide("runas");
    let file = to_wide("cmd.exe");
    let params = to_wide(&format!("/C \"{}\"", script_path.display()));
    let h = unsafe {
        ShellExecuteW(
            None,
            PCWSTR(verb.as_ptr()),
            PCWSTR(file.as_ptr()),
            PCWSTR(params.as_ptr()),
            PCWSTR::null(),
            SW_HIDE,
        )
    };
    if (h.0 as isize) > 32 {
        Ok(())
    } else {
        log_updater(&format!("ShellExecuteW runas failed: code={} args={}", h.0 as isize, args));
        Err(anyhow!(
            "{}",
            rws_core::t_cur(
                "需要管理员权限才能更新 Program Files 中的程序，已取消更新",
                "需要系統管理員權限才能更新 Program Files 中的程式，已取消更新",
                "Administrator permission is required to update files in Program Files",
            )
        ))
    }
}

#[derive(Debug, Clone)]
pub struct ReleaseAsset {
    pub name: String,
    pub download_url: String,
}

#[derive(Debug, Clone)]
pub struct ReleaseInfo {
    pub tag: String,
    pub html_url: String,
    pub assets: Vec<ReleaseAsset>,
    pub notes: String,
    pub is_newer: bool,
}

fn http_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(std::time::Duration::from_secs(10))
        .timeout_read(std::time::Duration::from_secs(30))
        .user_agent(&format!("RustWinSettings-Updater/{}", APP_VERSION))
        .build()
}

/// Parses download hrefs from GitHub's `releases/expanded_assets/<tag>` HTML fragment.
/// Works without touching `api.github.com`, completely avoiding 403 anonymous rate limits.
pub fn parse_expanded_assets_html(html: &str) -> Vec<ReleaseAsset> {
    let mut assets = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let needle = "href=\"/";
    let mut rest = html;
    while let Some(pos) = rest.find(needle) {
        rest = &rest[pos + 6..];
        let Some(end) = rest.find('"') else {
            break;
        };
        let href = &rest[..end];
        rest = &rest[end + 1..];
        if href.contains("/releases/download/") {
            let name = href.rsplit('/').next().unwrap_or("").to_string();
            if !name.is_empty() && seen.insert(name.clone()) {
                assets.push(ReleaseAsset {
                    name,
                    download_url: format!("https://github.com{}", href),
                });
            }
        }
    }
    assets
}

/// Fetch latest release info from any GitHub repo without hitting `api.github.com` rate limits.
pub fn fetch_latest_github_release(owner: &str, repo: &str, current_version: &str) -> Result<ReleaseInfo> {
    let agent = http_agent();
    let latest_url = format!("https://github.com/{}/{}/releases/latest", owner, repo);
    let resp = agent
        .get(&latest_url)
        .call()
        .with_context(|| {
            rws_core::t_cur_owned(
                format!("连接 GitHub 失败 ({})", latest_url),
                format!("連線 GitHub 失敗 ({})", latest_url),
                format!("Failed to connect to GitHub ({})", latest_url),
            )
        })?;
    let final_url = resp.get_url().to_string();

    let tag = if let Some(idx) = final_url.find("/releases/tag/") {
        final_url[idx + "/releases/tag/".len()..]
            .split(['?', '#'])
            .next()
            .unwrap_or("")
            .to_string()
    } else {
        return Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("仓库 {}/{} 尚未发布任何 Release", owner, repo),
                format!("儲存庫 {}/{} 尚未發佈任何 Release", owner, repo),
                format!("Repository {}/{} has no published releases yet", owner, repo),
            )
        ));
    };

    if tag.is_empty() {
        return Err(anyhow!(
            "{}",
            rws_core::t_cur(
                "未解析到有效 Release 版本标签",
                "未解析到有效 Release 版本標籤",
                "Could not parse a valid Release version tag",
            )
        ));
    }

    let expanded_url = format!(
        "https://github.com/{}/{}/releases/expanded_assets/{}",
        owner, repo, tag
    );
    let assets_html = agent
        .get(&expanded_url)
        .call()
        .with_context(|| {
            rws_core::t_cur_owned(
                format!("拉取 Release 资源列表失败 ({})", expanded_url),
                format!("拉取 Release 資源清單失敗 ({})", expanded_url),
                format!("Failed to fetch Release asset list ({})", expanded_url),
            )
        })?
        .into_string()
        .unwrap_or_default();

    let assets = parse_expanded_assets_html(&assets_html);

    // Try downloading localized release notes asset if present
    let mut notes = String::new();
    if let Some(note_asset) = assets.iter().find(|a| {
        let l = a.name.to_lowercase();
        l.contains("release-notes.zh-cn") || l.contains("changelog.zh-cn") || l == "release-notes.md"
    }) {
        if let Ok(r) = agent.get(&note_asset.download_url).call() {
            if let Ok(txt) = r.into_string() {
                notes = txt;
            }
        }
    }

    let is_newer = is_newer_version(&tag, current_version);

    Ok(ReleaseInfo {
        tag,
        html_url: final_url,
        assets,
        notes,
        is_newer,
    })
}

pub fn check_self_update() -> Result<ReleaseInfo> {
    fetch_latest_github_release(GITHUB_OWNER, GITHUB_REPO, APP_VERSION)
}

/// Download a URL to `dest` with live progress callback `(downloaded_bytes, total_bytes)`.
pub fn download_file_with_progress<F>(url: &str, dest: &Path, mut on_progress: F) -> Result<String>
where
    F: FnMut(u64, Option<u64>),
{
    if let Some(p) = dest.parent() {
        std::fs::create_dir_all(p)?;
    }
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(std::time::Duration::from_secs(15))
        .timeout_read(std::time::Duration::from_secs(60))
        .user_agent(&format!("RustWinSettings-Updater/{}", APP_VERSION))
        .build();

    let resp = agent
        .get(url)
        .call()
        .with_context(|| {
            rws_core::t_cur_owned(
                format!("下载失败: {}", url),
                format!("下載失敗: {}", url),
                format!("Download failed: {}", url),
            )
        })?;

    let total: Option<u64> = resp
        .header("Content-Length")
        .and_then(|s| s.parse::<u64>().ok());

    let mut reader = resp.into_reader();
    let mut file = std::fs::File::create(dest)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 32 * 1024];
    let mut downloaded = 0u64;

    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        std::io::Write::write_all(&mut file, &buf[..n])?;
        hasher.update(&buf[..n]);
        downloaded += n as u64;
        on_progress(downloaded, total);
    }

    let hash_bytes = hasher.finalize();
    let hex: String = hash_bytes.iter().map(|b| format!("{:02x}", b)).collect();
    Ok(hex)
}

/// Select the best hot-update asset for `RustWinSettings`:
/// Prefer `portable.zip` (~3x smaller AND updates BOTH `RustWinSettings.exe` and `rws-hotkey.exe`!),
/// then fallback to standalone `.exe`, then `setup.exe`.
pub fn pick_self_update_asset(release: &ReleaseInfo) -> Option<&ReleaseAsset> {
    let is_arm = cfg!(target_arch = "aarch64");
    let arch_filter = |name: &str| {
        let l = name.to_lowercase();
        if is_arm {
            l.contains("arm64")
        } else {
            !l.contains("arm64")
        }
    };

    release
        .assets
        .iter()
        .find(|a| {
            let l = a.name.to_lowercase();
            arch_filter(&l) && l.ends_with(".zip")
        })
        .or_else(|| {
            release.assets.iter().find(|a| {
                let l = a.name.to_lowercase();
                arch_filter(&l) && l.ends_with(".exe") && !l.contains("setup")
            })
        })
        .or_else(|| {
            release.assets.iter().find(|a| {
                let l = a.name.to_lowercase();
                arch_filter(&l) && l.ends_with(".exe")
            })
        })
}

/// Performs hot self-update:
/// - Downloads the new binary/package into `%TEMP%\rws-update\`
/// - Verifies SHA256 if `SHA256SUMS.txt` is published
/// - Spawns a detached swapper batch script that closes running `RustWinSettings.exe` & `rws-hotkey.exe`,
///   swaps in the new binary (or runs setup silently), cleans up temp files, and relaunches the app!
pub fn download_and_apply_hot_update<F>(release: &ReleaseInfo, mut on_progress: F) -> Result<()>
where
    F: FnMut(u64, Option<u64>),
{
    let asset = pick_self_update_asset(release).ok_or_else(|| {
        anyhow!(
            "{}",
            rws_core::t_cur(
                "该 Release 未包含适用于当前架构的 Windows 更新包",
                "此 Release 未包含適用於目前架構的 Windows 更新包",
                "This Release has no compatible Windows update package for this architecture",
            )
        )
    })?;

    let temp_dir = std::env::temp_dir().join("rws-update");
    std::fs::create_dir_all(&temp_dir)?;
    let downloaded_path = temp_dir.join(&asset.name);
    log_updater(&format!("Starting hot update to {} using asset {}", release.tag, asset.name));
    let actual_sha = download_file_with_progress(&asset.download_url, &downloaded_path, &mut on_progress)?;
    log_updater(&format!("Downloaded {} sha256={}", asset.name, actual_sha));

    // Optional SHA256 verification if SHA256SUMS.txt exists
    if let Some(sums) = release
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case("SHA256SUMS.txt"))
    {
        if let Ok(resp) = http_agent().get(&sums.download_url).call() {
            if let Ok(txt) = resp.into_string() {
                for line in txt.lines() {
                    let mut parts = line.trim_start_matches('\u{feff}').split_whitespace();
                    if let (Some(expected), Some(fname)) = (parts.next(), parts.next()) {
                        let expected = expected.trim_start_matches('\u{feff}');
                        let fname = fname.trim_start_matches('*');
                        if fname.eq_ignore_ascii_case(&asset.name)
                            && !expected.eq_ignore_ascii_case(&actual_sha)
                        {
                            let _ = std::fs::remove_file(&downloaded_path);
                            return Err(anyhow!(
                                "{}",
                                rws_core::t_cur(
                                    "更新包 SHA256 校验不匹配，已中止更新！",
                                    "更新包 SHA256 校驗不符，已中止更新！",
                                    "Update package SHA256 checksum mismatch — update aborted!",
                                )
                            ));
                        }
                    }
                }
            }
        }
    }

    let current_exe = std::env::current_exe().with_context(|| {
        rws_core::t_cur("无法获取当前程序路径", "無法取得目前程式路徑", "Failed to locate current executable")
    })?;
    let install_dir = current_exe
        .parent()
        .ok_or_else(|| {
            anyhow!(
                "{}",
                rws_core::t_cur("无法定位安装目录", "無法定位安裝目錄", "Failed to locate installation folder")
            )
        })?
        .to_path_buf();

    let needs_elevation = !dir_is_writable(&install_dir);
    let was_hotkey_running = is_hotkey_running_now();
    let log_file = updater_log_path();
    log_updater(&format!(
        "install_dir={} needs_elevation={} was_hotkey_running={}",
        install_dir.display(),
        needs_elevation,
        was_hotkey_running
    ));

    let name_l = asset.name.to_lowercase();
    if name_l.contains("setup") && name_l.ends_with(".exe") {
        let script_path = temp_dir.join("apply_setup.cmd");
        let script = format!(
            "@echo off\r\n\
             chcp 65001 >nul\r\n\
             echo [setup] Starting silent installer >> \"{}\"\r\n\
             timeout /t 1 /nobreak >nul\r\n\
             taskkill /F /IM RustWinSettings.exe >nul 2>&1\r\n\
             taskkill /F /IM rws-hotkey.exe >nul 2>&1\r\n\
             \"{}\" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART >> \"{}\" 2>&1\r\n\
             del /F /Q \"{}\"\r\n\
             start \"\" \"{}\"\r\n\
             del /F /Q \"%~f0\"\r\n",
            log_file.display(),
            downloaded_path.display(),
            log_file.display(),
            downloaded_path.display(),
            current_exe.display()
        );
        std::fs::write(&script_path, script)?;
        launch_cmd_script(&script_path, needs_elevation)?;
        return Ok(());
    }

    // Prepare extracted new binary path
    let new_exe_path: PathBuf = if name_l.ends_with(".zip") {
        let extract_dir = temp_dir.join("extracted");
        let _ = std::fs::remove_dir_all(&extract_dir);
        std::fs::create_dir_all(&extract_dir)?;
        let f = std::fs::File::open(&downloaded_path)?;
        let mut archive = zip::ZipArchive::new(f)?;
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i)?;
            let out_p = extract_dir.join(entry.mangled_name());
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
        let _ = std::fs::remove_file(&downloaded_path);
        find_exe_in_dir(&extract_dir, "rustwinsettings.exe").ok_or_else(|| {
            anyhow!(
                "{}",
                rws_core::t_cur(
                    "便携更新包内未找到 RustWinSettings.exe",
                    "可攜更新包內找不到 RustWinSettings.exe",
                    "RustWinSettings.exe not found inside portable update archive",
                )
            )
        })?
    } else {
        downloaded_path
    };

    let hotkey_new = new_exe_path
        .parent()
        .map(|p| p.join("rws-hotkey.exe"))
        .filter(|p| p.exists());
    let hotkey_dst = install_dir.join("rws-hotkey.exe");

    let script_path = temp_dir.join("hot_swap.cmd");
    let mut script = format!(
        "@echo off\r\n\
         chcp 65001 >nul\r\n\
         set \"LOG={}\"\r\n\
         echo [swap] Starting hot_swap for {} >> \"%LOG%\"\r\n\
         timeout /t 1 /nobreak >nul\r\n\
         taskkill /F /IM RustWinSettings.exe >nul 2>&1\r\n\
         taskkill /F /IM rws-hotkey.exe >nul 2>&1\r\n\
         set \"OK=0\"\r\n\
         for /L %%i in (1,1,15) do (\r\n\
           move /Y \"{}\" \"{}\" >> \"%LOG%\" 2>&1 && (set \"OK=1\" & goto :main_done)\r\n\
           timeout /t 1 /nobreak >nul\r\n\
         )\r\n\
         :main_done\r\n\
         echo [swap] Main binary swap OK=%OK% >> \"%LOG%\"\r\n",
        log_file.display(),
        release.tag,
        new_exe_path.display(),
        current_exe.display()
    );
    if let Some(hk) = hotkey_new {
        script.push_str(&format!(
            "set \"HK_OK=0\"\r\n\
             for /L %%i in (1,1,10) do (\r\n\
               move /Y \"{}\" \"{}\" >> \"%LOG%\" 2>&1 && (set \"HK_OK=1\" & goto :hk_done)\r\n\
               timeout /t 1 /nobreak >nul\r\n\
             )\r\n\
             :hk_done\r\n\
             echo [swap] Hotkey daemon swap HK_OK=%HK_OK% >> \"%LOG%\"\r\n",
            hk.display(),
            hotkey_dst.display()
        ));
    }
    if was_hotkey_running && hotkey_dst.exists() {
        script.push_str(&format!(
            "echo [swap] Restarting rws-hotkey.exe >> \"%LOG%\"\r\n\
             start \"\" \"{}\"\r\n",
            hotkey_dst.display()
        ));
    }
    script.push_str(&format!(
        "echo [swap] Relaunching RustWinSettings.exe >> \"%LOG%\"\r\n\
         start \"\" \"{}\"\r\n\
         rmdir /S /Q \"{}\" >nul 2>&1\r\n\
         del /F /Q \"%~f0\"\r\n",
        current_exe.display(),
        temp_dir.join("extracted").display()
    ));

    std::fs::write(&script_path, script)?;
    launch_cmd_script(&script_path, needs_elevation)?;
    log_updater("Swapper script launched successfully");
    Ok(())
}

fn find_exe_in_dir(dir: &Path, target_lower: &str) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?;
    for e in entries.flatten() {
        let p = e.path();
        if p.is_file() {
            if let Some(n) = p.file_name().and_then(|s| s.to_str()) {
                if n.eq_ignore_ascii_case(target_lower) {
                    return Some(p);
                }
            }
        } else if p.is_dir() {
            if let Some(found) = find_exe_in_dir(&p, target_lower) {
                return Some(found);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_expanded_assets_links() {
        let sample = r#"
            <a href="/Loveyou117/RustWinSettings/releases/download/v0.1.0/RustWinSettings-0.1.0-x64-setup.exe">setup</a>
            <a href="/Loveyou117/RustWinSettings/releases/download/v0.1.0/RustWinSettings-0.1.0-x64.exe">exe</a>
            <a href="/Loveyou117/RustWinSettings/releases/download/v0.1.0/RustWinSettings-0.1.0-x64-portable.zip">zip</a>
        "#;
        let assets = parse_expanded_assets_html(sample);
        assert_eq!(assets.len(), 3);
        let rel = ReleaseInfo {
            tag: "v0.1.0".into(),
            html_url: String::new(),
            assets,
            notes: String::new(),
            is_newer: true,
        };
        let best = pick_self_update_asset(&rel).unwrap();
        assert_eq!(best.name, "RustWinSettings-0.1.0-x64-portable.zip");
    }

    #[test]
    fn strips_utf8_bom_when_parsing_sha256sums() {
        let bom_line = "\u{feff}8df4a11a8e3f9f970d4f55a11ae3916cfdbb91897ac85faa65324556ba9d9219  RustWinSettings-0.1.1-x64.exe";
        let mut parts = bom_line.trim_start_matches('\u{feff}').split_whitespace();
        let expected = parts.next().unwrap();
        let fname = parts.next().unwrap();
        assert_eq!(expected, "8df4a11a8e3f9f970d4f55a11ae3916cfdbb91897ac85faa65324556ba9d9219");
        assert_eq!(fname, "RustWinSettings-0.1.1-x64.exe");
    }
}
