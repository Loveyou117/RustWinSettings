use crate::argus::argus_config_dir;
use crate::arke::arke_config_dir;
use crate::process::localappdata_dir;
use crate::smooth::smooth_config_path;
use anyhow::Result;
use chrono::Local;
use std::path::PathBuf;

pub fn backup_all_suite_configs() -> Result<PathBuf> {
    let ts = Local::now().format("%Y%m%d_%H%M%S");
    let dest = localappdata_dir()
        .join("RustWinSettings")
        .join("backups")
        .join(format!("suite-backup-{}", ts));
    std::fs::create_dir_all(&dest)?;

    // Argus
    let argus_dst = dest.join("argus");
    std::fs::create_dir_all(&argus_dst)?;
    for f in ["settings.json", "preferences.json"] {
        let src = argus_config_dir().join(f);
        if src.exists() {
            let _ = std::fs::copy(&src, argus_dst.join(f));
        }
    }

    // Arke
    let arke_dst = dest.join("arke");
    std::fs::create_dir_all(&arke_dst)?;
    for f in ["settings.json", "folder-handler-backup.json"] {
        let src = arke_config_dir().join(f);
        if src.exists() {
            let _ = std::fs::copy(&src, arke_dst.join(f));
        }
    }

    // Smooth
    let smooth_dst = dest.join("smooth");
    std::fs::create_dir_all(&smooth_dst)?;
    let smooth_cfg = smooth_config_path();
    if smooth_cfg.exists() {
        let _ = std::fs::copy(&smooth_cfg, smooth_dst.join("config.toml"));
    }

    Ok(dest)
}
