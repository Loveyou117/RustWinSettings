use crate::process::{
    ProcessSummary, appdata_dir, dir_size_bytes, find_processes_by_names, kill_process_by_name,
    localappdata_dir, spawn_exe,
};
use anyhow::{Context, Result};
use serde_json::Value;
use std::path::PathBuf;

const DEFAULT_ARKE_EXE: &str = r"C:\Program Files\Arke\arke.exe";

#[derive(Debug, Clone)]
pub struct ArkeConfig {
    pub theme: String,
    pub material: String,
    pub tab_layout: String,
    pub density: String,
    pub default_view: String,
    pub open_folders_in_arke: bool,
    pub win_e_opens_arke: bool,
    pub show_hidden: bool,
    pub show_extensions: bool,
    pub show_thumbnails: bool,
    pub folder_sizes: bool,
    pub global_search: bool,
    pub fast_copy: bool,
    pub fast_recycle: bool,
    pub keep_running: bool,
    pub autostart: bool,
    pub tray_icon: bool,
}

#[derive(Debug, Clone)]
pub struct ArkeStatus {
    pub installed: bool,
    pub exe_path: PathBuf,
    pub config_dir: PathBuf,
    pub local_dir: PathBuf,
    pub index_cache_bytes: u64,
    pub process: ProcessSummary,
    pub config: ArkeConfig,
}

pub fn arke_config_dir() -> PathBuf {
    appdata_dir().join("Arke")
}

pub fn arke_local_dir() -> PathBuf {
    localappdata_dir().join("Arke")
}

pub fn inspect_arke() -> ArkeStatus {
    inspect_arke_opts(true)
}

pub fn inspect_arke_fast() -> ArkeStatus {
    inspect_arke_opts(false)
}

fn inspect_arke_opts(calc_sizes: bool) -> ArkeStatus {
    let exe_path = PathBuf::from(DEFAULT_ARKE_EXE);
    let config_dir = arke_config_dir();
    let local_dir = arke_local_dir();
    let process = find_processes_by_names(&["arke.exe"]);

    let v: Value = std::fs::read_to_string(config_dir.join("settings.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| serde_json::json!({}));

    let get_s = |k: &str, def: &str| {
        v.get(k)
            .and_then(|x| x.as_str())
            .unwrap_or(def)
            .to_string()
    };
    let get_b = |k: &str, def: bool| v.get(k).and_then(|x| x.as_bool()).unwrap_or(def);

    let config = ArkeConfig {
        theme: get_s("theme", "system"),
        material: get_s("material", "mica"),
        tab_layout: get_s("tab_layout", "horizontal"),
        density: get_s("density", "standard"),
        default_view: get_s("default_view", "details"),
        open_folders_in_arke: get_b("open_folders_in_arke", false),
        win_e_opens_arke: get_b("win_e_opens_arke", false),
        show_hidden: get_b("show_hidden", false),
        show_extensions: get_b("show_extensions", true),
        show_thumbnails: get_b("show_thumbnails", true),
        folder_sizes: get_b("folder_sizes", true),
        global_search: get_b("global_search", true),
        fast_copy: get_b("fast_copy", true),
        fast_recycle: get_b("fast_recycle", true),
        keep_running: get_b("keep_running", true),
        autostart: get_b("autostart", true),
        tray_icon: get_b("tray_icon", true),
    };

    let index_cache_bytes = if calc_sizes {
        dir_size_bytes(&local_dir)
    } else {
        0
    };

    ArkeStatus {
        installed: exe_path.exists() || config_dir.exists(),
        exe_path,
        config_dir,
        local_dir,
        index_cache_bytes,
        process,
        config,
    }
}

pub fn set_arke_bool(key: &str, value: bool) -> Result<()> {
    let path = arke_config_dir().join("settings.json");
    let mut v: Value = std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| serde_json::json!({}));
    if let Some(obj) = v.as_object_mut() {
        obj.insert(key.into(), Value::Bool(value));
    }
    std::fs::write(&path, serde_json::to_string_pretty(&v)?).with_context(|| {
        rws_core::t_cur_owned(
            format!("写入 {} 失败", path.display()),
            format!("寫入 {} 失敗", path.display()),
            format!("Failed to write {}", path.display()),
        )
    })?;
    Ok(())
}

pub fn set_arke_string(key: &str, value: &str) -> Result<()> {
    let path = arke_config_dir().join("settings.json");
    let mut v: Value = std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| serde_json::json!({}));
    if let Some(obj) = v.as_object_mut() {
        obj.insert(key.into(), Value::String(value.into()));
    }
    std::fs::write(&path, serde_json::to_string_pretty(&v)?).with_context(|| {
        rws_core::t_cur_owned(
            format!("写入 {} 失败", path.display()),
            format!("寫入 {} 失敗", path.display()),
            format!("Failed to write {}", path.display()),
        )
    })?;
    Ok(())
}

pub fn launch_arke() -> Result<()> {
    spawn_exe(&PathBuf::from(DEFAULT_ARKE_EXE), &[])
}

pub fn restart_arke() -> Result<()> {
    let _ = kill_process_by_name("arke.exe");
    std::thread::sleep(std::time::Duration::from_millis(250));
    launch_arke()
}

pub fn restore_windows_explorer() -> Result<()> {
    spawn_exe(&PathBuf::from(DEFAULT_ARKE_EXE), &["--restore-explorer"])
}
