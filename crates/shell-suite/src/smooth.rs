use crate::process::{
    ProcessSummary, find_processes_by_names, kill_process_by_name, localappdata_dir, spawn_exe,
};
use anyhow::{Context, Result};
use std::path::PathBuf;
use toml_edit::{DocumentMut, Item, value};

#[derive(Debug, Clone)]
pub struct SmoothConfig {
    // [general]
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    pub clips_key: bool,
    pub search_key: bool,
    pub clock: String,
    pub updates: bool,
    // [look]
    pub theme: String,
    pub glass: String,
    pub tint: f64,
    pub style: String,
    pub speed: String,
    pub accent: String,
    // [bar]
    pub edge: String,
    pub hide: String,
    pub magnify: bool,
    pub hop: bool,
    pub floating_panels: bool,
    pub all_screens: bool,
    pub reserve_space: bool,
    pub icon_size: f64,
    // [alerts] & [games]
    pub do_not_disturb: bool,
    pub games_step_aside: bool,
    // [tools]
    pub tool_task_manager: String,
    pub tool_file_manager: String,
    pub tool_settings: String,
}

#[derive(Debug, Clone)]
pub struct SmoothStatus {
    pub installed: bool,
    pub exe_path: PathBuf,
    pub config_path: PathBuf,
    pub process: ProcessSummary,
    pub config: SmoothConfig,
}

pub fn smooth_dir() -> PathBuf {
    localappdata_dir().join("Smooth")
}

pub fn smooth_exe_path() -> PathBuf {
    let local = localappdata_dir()
        .join("Programs")
        .join("Smooth")
        .join("smooth.exe");
    if local.exists() {
        return local;
    }
    let pf = PathBuf::from(r"C:\Program Files\Smooth\smooth.exe");
    if pf.exists() {
        return pf;
    }
    local
}

pub fn smooth_config_path() -> PathBuf {
    smooth_dir().join("config.toml")
}

fn read_doc() -> DocumentMut {
    std::fs::read_to_string(smooth_config_path())
        .ok()
        .and_then(|s| s.parse::<DocumentMut>().ok())
        .unwrap_or_default()
}

fn get_b(doc: &DocumentMut, sec: &str, key: &str, def: bool) -> bool {
    doc.get(sec)
        .and_then(|t| t.get(key))
        .and_then(|v| v.as_bool())
        .unwrap_or(def)
}

fn get_s(doc: &DocumentMut, sec: &str, key: &str, def: &str) -> String {
    doc.get(sec)
        .and_then(|t| t.get(key))
        .and_then(|v| v.as_str())
        .unwrap_or(def)
        .to_string()
}

fn get_f(doc: &DocumentMut, sec: &str, key: &str, def: f64) -> f64 {
    doc.get(sec)
        .and_then(|t| t.get(key))
        .and_then(|v| v.as_float().or_else(|| v.as_integer().map(|i| i as f64)))
        .unwrap_or(def)
}

/// Instant placeholder for zero-block cold start; full Smooth inspection runs asynchronously right after first paint.
pub fn default_smooth_status() -> SmoothStatus {
    SmoothStatus {
        installed: false,
        exe_path: smooth_exe_path(),
        config_path: smooth_config_path(),
        process: Default::default(),
        config: SmoothConfig {
            replace_taskbar: true,
            win_key: true,
            alt_tab: true,
            media_keys: true,
            clips_key: true,
            search_key: true,
            clock: "h24".into(),
            updates: true,
            theme: "auto".into(),
            glass: "solid".into(),
            tint: 0.3,
            style: "springy".into(),
            speed: "normal".into(),
            accent: "windows".into(),
            edge: "bottom".into(),
            hide: "never".into(),
            magnify: true,
            hop: true,
            floating_panels: false,
            all_screens: true,
            reserve_space: true,
            icon_size: 26.0,
            do_not_disturb: false,
            games_step_aside: true,
            tool_task_manager: String::new(),
            tool_file_manager: String::new(),
            tool_settings: String::new(),
        },
    }
}

pub fn inspect_smooth() -> SmoothStatus {
    let exe_path = smooth_exe_path();
    let config_path = smooth_config_path();
    let process = find_processes_by_names(&["smooth.exe"]);
    let doc = read_doc();

    let config = SmoothConfig {
        replace_taskbar: get_b(&doc, "general", "replace_taskbar", true),
        win_key: get_b(&doc, "general", "win_key", true),
        alt_tab: get_b(&doc, "general", "alt_tab", true),
        media_keys: get_b(&doc, "general", "media_keys", true),
        clips_key: get_b(&doc, "general", "clips_key", true),
        search_key: get_b(&doc, "general", "search_key", true),
        clock: get_s(&doc, "general", "clock", "h24"),
        updates: get_b(&doc, "general", "updates", true),
        theme: get_s(&doc, "look", "theme", "auto"),
        glass: get_s(&doc, "look", "glass", "solid"),
        tint: get_f(&doc, "look", "tint", 0.3),
        style: get_s(&doc, "look", "style", "springy"),
        speed: get_s(&doc, "look", "speed", "normal"),
        accent: get_s(&doc, "look", "accent", "windows"),
        edge: get_s(&doc, "bar", "edge", "bottom"),
        hide: get_s(&doc, "bar", "hide", "never"),
        magnify: get_b(&doc, "bar", "magnify", true),
        hop: get_b(&doc, "bar", "hop", true),
        floating_panels: get_b(&doc, "bar", "floating_panels", false),
        all_screens: get_b(&doc, "bar", "all_screens", true),
        reserve_space: get_b(&doc, "bar", "reserve_space", true),
        icon_size: get_f(&doc, "bar", "icon_size", 26.0),
        do_not_disturb: get_b(&doc, "alerts", "do_not_disturb", false),
        games_step_aside: get_b(&doc, "games", "step_aside", true),
        tool_task_manager: get_s(&doc, "tools", "task_manager", ""),
        tool_file_manager: get_s(&doc, "tools", "file_manager", ""),
        tool_settings: get_s(&doc, "tools", "settings", ""),
    };

    SmoothStatus {
        installed: exe_path.exists() || config_path.exists(),
        exe_path,
        config_path,
        process,
        config,
    }
}

fn write_toml_item(sec: &str, key: &str, item: Item) -> Result<()> {
    let _ = std::fs::create_dir_all(smooth_dir());
    let path = smooth_config_path();
    let mut doc = read_doc();
    if doc.get(sec).is_none() {
        doc[sec] = toml_edit::table();
    }
    doc[sec][key] = item;
    std::fs::write(&path, doc.to_string()).with_context(|| {
        rws_core::t_cur_owned(
            format!("写入 {} 失败", path.display()),
            format!("寫入 {} 失敗", path.display()),
            format!("Failed to write {}", path.display()),
        )
    })?;
    Ok(())
}

pub fn set_smooth_bool(sec: &str, key: &str, v: bool) -> Result<()> {
    write_toml_item(sec, key, value(v))
}

pub fn set_smooth_str(sec: &str, key: &str, v: &str) -> Result<()> {
    write_toml_item(sec, key, value(v))
}

pub fn set_smooth_float(sec: &str, key: &str, v: f64) -> Result<()> {
    write_toml_item(sec, key, value(v))
}

pub fn bind_this_app_as_smooth_settings() -> Result<String> {
    let current = std::env::current_exe()
        .with_context(|| {
            rws_core::t_cur("无法获取当前程序路径", "無法取得目前程式路徑", "Failed to locate current executable")
        })?
        .to_string_lossy()
        .to_string();
    set_smooth_str("tools", "settings", &current)?;
    Ok(current)
}

pub fn clear_smooth_settings_binding() -> Result<()> {
    set_smooth_str("tools", "settings", "")
}

pub fn launch_smooth() -> Result<()> {
    spawn_exe(&smooth_exe_path(), &[])
}

pub fn restart_smooth() -> Result<()> {
    let _ = kill_process_by_name("smooth.exe");
    std::thread::sleep(std::time::Duration::from_millis(300));
    launch_smooth()
}
