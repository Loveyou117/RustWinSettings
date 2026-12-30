use crate::process::{
    ProcessSummary, appdata_dir, dir_size_bytes, find_processes_by_names, kill_process_by_name,
    localappdata_dir, spawn_exe,
};
use anyhow::{Context, Result};
use rws_win_api::reg::{Hive, delete_value, read_string, write_string};
use serde_json::Value;
use std::path::PathBuf;

const IFEO_TASKMGR_KEY: &str =
    r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\taskmgr.exe";
const DEFAULT_ARGUS_EXE: &str = r"C:\Program Files\Argus\argus.exe";
const DEFAULT_ARGUS_LAUNCHER: &str =
    r#""C:\Program Files\Argus Privileged\argus-taskmgr-launcher.exe" --task-manager"#;

#[derive(Debug, Clone)]
pub struct ArgusConfig {
    pub kernel_sensors: bool,
    pub nav_position: String,
    pub gpu_layout: String,
    pub default_page: String,
    pub tray_rate_notice: bool,
}

#[derive(Debug, Clone)]
pub struct ArgusStatus {
    pub installed: bool,
    pub exe_path: PathBuf,
    pub config_dir: PathBuf,
    pub local_dir: PathBuf,
    pub history_bytes: u64,
    pub process: ProcessSummary,
    pub replaces_taskmgr: bool,
    pub ifeo_debugger: Option<String>,
    pub config: ArgusConfig,
}

pub fn argus_config_dir() -> PathBuf {
    appdata_dir().join("dev.argus.taskmanager")
}

pub fn argus_local_dir() -> PathBuf {
    localappdata_dir().join("dev.argus.taskmanager")
}

pub fn inspect_argus() -> ArgusStatus {
    inspect_argus_opts(true)
}

pub fn inspect_argus_fast() -> ArgusStatus {
    inspect_argus_opts(false)
}

fn inspect_argus_opts(calc_sizes: bool) -> ArgusStatus {
    let exe_path = PathBuf::from(DEFAULT_ARGUS_EXE);
    let config_dir = argus_config_dir();
    let local_dir = argus_local_dir();
    let process =
        find_processes_by_names(&["argus.exe", "argus-admin.exe", "argus-service.exe"]);

    let ifeo_debugger = read_string(Hive::Hklm, IFEO_TASKMGR_KEY, "Debugger");
    let replaces_taskmgr = ifeo_debugger
        .as_deref()
        .map(|s| s.to_lowercase().contains("argus"))
        .unwrap_or(false);

    let settings_val: Value = std::fs::read_to_string(config_dir.join("settings.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| serde_json::json!({}));

    let prefs_val: Value = std::fs::read_to_string(config_dir.join("preferences.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| serde_json::json!({}));

    let vals = prefs_val.get("values");
    let config = ArgusConfig {
        kernel_sensors: settings_val
            .get("kernelSensors")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        nav_position: vals
            .and_then(|v| v.get("navPosition"))
            .and_then(|v| v.as_str())
            .unwrap_or("top")
            .to_string(),
        gpu_layout: vals
            .and_then(|v| v.get("gpuLayout"))
            .and_then(|v| v.as_str())
            .unwrap_or("grid")
            .to_string(),
        default_page: vals
            .and_then(|v| v.get("page"))
            .and_then(|v| v.as_str())
            .unwrap_or("processes")
            .to_string(),
        tray_rate_notice: vals
            .and_then(|v| v.get("notice.trayRate"))
            .and_then(|v| v.as_bool())
            .unwrap_or(true),
    };

    let history_bytes = if calc_sizes {
        dir_size_bytes(&local_dir)
    } else {
        0
    };

    ArgusStatus {
        installed: exe_path.exists() || config_dir.exists(),
        exe_path,
        config_dir,
        local_dir,
        history_bytes,
        process,
        replaces_taskmgr,
        ifeo_debugger,
        config,
    }
}

pub fn set_argus_kernel_sensors(enabled: bool) -> Result<()> {
    let path = argus_config_dir().join("settings.json");
    let mut val: Value = std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| serde_json::json!({}));
    if let Some(obj) = val.as_object_mut() {
        obj.insert("kernelSensors".into(), Value::Bool(enabled));
    }
    std::fs::write(&path, serde_json::to_string_pretty(&val)?).with_context(|| {
        rws_core::t_cur_owned(
            format!("写入 {} 失败", path.display()),
            format!("寫入 {} 失敗", path.display()),
            format!("Failed to write {}", path.display()),
        )
    })?;
    Ok(())
}

pub fn set_argus_pref_string(key: &str, new_val: &str) -> Result<()> {
    let path = argus_config_dir().join("preferences.json");
    let mut val: Value = std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| serde_json::json!({ "values": {} }));
    if val.get("values").is_none() {
        val["values"] = serde_json::json!({});
    }
    if let Some(obj) = val.get_mut("values").and_then(|v| v.as_object_mut()) {
        obj.insert(key.into(), Value::String(new_val.into()));
    }
    std::fs::write(&path, serde_json::to_string_pretty(&val)?).with_context(|| {
        rws_core::t_cur_owned(
            format!("写入 {} 失败", path.display()),
            format!("寫入 {} 失敗", path.display()),
            format!("Failed to write {}", path.display()),
        )
    })?;
    Ok(())
}

pub fn set_argus_pref_bool(key: &str, new_val: bool) -> Result<()> {
    let path = argus_config_dir().join("preferences.json");
    let mut val: Value = std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| serde_json::json!({ "values": {} }));
    if val.get("values").is_none() {
        val["values"] = serde_json::json!({});
    }
    if let Some(obj) = val.get_mut("values").and_then(|v| v.as_object_mut()) {
        obj.insert(key.into(), Value::Bool(new_val));
    }
    std::fs::write(&path, serde_json::to_string_pretty(&val)?).with_context(|| {
        rws_core::t_cur_owned(
            format!("写入 {} 失败", path.display()),
            format!("寫入 {} 失敗", path.display()),
            format!("Failed to write {}", path.display()),
        )
    })?;
    Ok(())
}

pub fn set_argus_replace_taskmgr(enable: bool) -> Result<()> {
    if enable {
        let launcher = PathBuf::from(r"C:\Program Files\Argus Privileged\argus-taskmgr-launcher.exe");
        let cmd = if launcher.exists() {
            DEFAULT_ARGUS_LAUNCHER.to_string()
        } else {
            format!("\"{}\"", DEFAULT_ARGUS_EXE)
        };
        write_string(Hive::Hklm, IFEO_TASKMGR_KEY, "Debugger", &cmd)
    } else {
        delete_value(Hive::Hklm, IFEO_TASKMGR_KEY, "Debugger")
    }
}

pub fn launch_argus() -> Result<()> {
    spawn_exe(&PathBuf::from(DEFAULT_ARGUS_EXE), &[])
}

pub fn restart_argus() -> Result<()> {
    let _ = kill_process_by_name("argus.exe");
    std::thread::sleep(std::time::Duration::from_millis(250));
    launch_argus()
}
