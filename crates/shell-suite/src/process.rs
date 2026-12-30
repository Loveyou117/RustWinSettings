use anyhow::{Result, anyhow};
use std::path::{Path, PathBuf};
use std::process::Command;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_VM_READ,
};

#[derive(Debug, Clone, Default)]
pub struct ProcessSummary {
    pub running: bool,
    pub pids: Vec<u32>,
    pub total_mem_mb: f64,
}

pub fn find_processes_by_names(names_lower: &[&str]) -> ProcessSummary {
    let mut summary = ProcessSummary::default();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return summary;
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        if Process32FirstW(snap, &mut entry).is_ok() {
            loop {
                let end = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let exe = String::from_utf16_lossy(&entry.szExeFile[..end]).to_lowercase();
                if names_lower.iter().any(|n| exe == *n) {
                    summary.running = true;
                    summary.pids.push(entry.th32ProcessID);
                    if let Ok(h) = OpenProcess(
                        PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ,
                        false,
                        entry.th32ProcessID,
                    ) {
                        let mut pmc = PROCESS_MEMORY_COUNTERS::default();
                        if GetProcessMemoryInfo(
                            h,
                            &mut pmc,
                            std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
                        )
                        .is_ok()
                        {
                            summary.total_mem_mb +=
                                pmc.WorkingSetSize as f64 / (1024.0 * 1024.0);
                        }
                        let _ = CloseHandle(h);
                    }
                }
                if Process32NextW(snap, &mut entry).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
    }
    summary
}

pub fn dir_size_bytes(path: &Path) -> u64 {
    let mut total = 0u64;
    let Ok(entries) = std::fs::read_dir(path) else {
        return 0;
    };
    for e in entries.flatten() {
        let p = e.path();
        if let Ok(meta) = e.metadata() {
            if meta.is_file() {
                total += meta.len();
            } else if meta.is_dir() {
                total += dir_size_bytes(&p);
            }
        }
    }
    total
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{} B", bytes)
    }
}

pub fn spawn_exe(exe: &Path, args: &[&str]) -> Result<()> {
    if !exe.exists() {
        return Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("未找到可执行文件: {}", exe.display()),
                format!("找不到執行檔: {}", exe.display()),
                format!("Executable not found: {}", exe.display()),
            )
        ));
    }
    Command::new(exe).args(args).spawn().map_err(|e| {
        anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("启动 {} 失败: {}", exe.display(), e),
                format!("啟動 {} 失敗: {}", exe.display(), e),
                format!("Failed to launch {}: {}", exe.display(), e),
            )
        )
    })?;
    Ok(())
}

pub fn kill_process_by_name(image_name: &str) -> Result<()> {
    use std::os::windows::process::CommandExt;
    let _ = Command::new("taskkill")
        .creation_flags(0x0800_0000)
        .args(["/F", "/IM", image_name])
        .output()?;
    Ok(())
}

pub fn appdata_dir() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Users\Administrator\AppData\Roaming"))
}

pub fn localappdata_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Users\Administrator\AppData\Local"))
}
