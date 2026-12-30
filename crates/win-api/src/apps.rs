use crate::reg::{
    Hive, enum_string_values, enum_subkeys, read_binary, read_string, write_binary,
};
use anyhow::{Result, anyhow};
use std::process::Command;
use windows::Win32::System::Services::{
    CloseServiceHandle, ControlService, ENUM_SERVICE_STATUS_PROCESSW, EnumServicesStatusExW,
    OpenSCManagerW, OpenServiceW, SC_ENUM_PROCESS_INFO, SC_MANAGER_ENUMERATE_SERVICE,
    SERVICE_CONTROL_STOP, SERVICE_RUNNING, SERVICE_START, SERVICE_STATE_ALL, SERVICE_STATUS,
    SERVICE_STOP, SERVICE_WIN32, StartServiceW,
};
use windows::core::PCWSTR;

#[derive(Debug, Clone)]
pub struct InstalledApp {
    pub name: String,
    pub publisher: String,
    pub version: String,
    pub uninstall_cmd: String,
}

#[derive(Debug, Clone)]
pub struct StartupItem {
    pub name: String,
    pub command: String,
    pub scope: &'static str,
    pub enabled: bool,
}

#[derive(Debug, Clone)]
pub struct ServiceInfo {
    pub name: String,
    pub display_name: String,
    pub running: bool,
}

pub fn query_installed_apps() -> Vec<InstalledApp> {
    let sources = [
        (
            Hive::Hklm,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
        ),
        (
            Hive::Hklm,
            r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
        ),
        (
            Hive::Hkcu,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
        ),
    ];

    let mut apps = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for (hive, root) in sources {
        for sub in enum_subkeys(hive, root) {
            let full = format!("{}\\{}", root, sub);
            let Some(name) = read_string(hive, &full, "DisplayName") else {
                continue;
            };
            let name = name.trim().to_string();
            if name.is_empty() || !seen.insert(name.to_lowercase()) {
                continue;
            }
            let uninstall_cmd = read_string(hive, &full, "UninstallString").unwrap_or_default();
            if uninstall_cmd.is_empty() {
                continue;
            }
            let publisher = read_string(hive, &full, "Publisher").unwrap_or_default();
            let version = read_string(hive, &full, "DisplayVersion").unwrap_or_default();
            apps.push(InstalledApp {
                name,
                publisher,
                version,
                uninstall_cmd,
            });
        }
    }

    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    apps
}

pub fn launch_uninstaller(cmd: &str) -> Result<()> {
    Command::new("cmd")
        .args(["/C", "start", "", cmd])
        .spawn()
        .map_err(|e| anyhow!("启动卸载程序失败: {}", e))?;
    Ok(())
}

pub fn query_startup_items() -> Vec<StartupItem> {
    let mut items = Vec::new();
    let sources = [
        (
            Hive::Hkcu,
            r"Software\Microsoft\Windows\CurrentVersion\Run",
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
            "当前用户",
        ),
        (
            Hive::Hklm,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run",
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
            "系统全局",
        ),
    ];

    for (hive, run_key, approved_key, scope) in sources {
        for (name, command) in enum_string_values(hive, run_key) {
            let enabled = match read_binary(hive, approved_key, &name) {
                Some(bytes) if !bytes.is_empty() => bytes[0] == 2 || bytes[0] == 6,
                _ => true,
            };
            items.push(StartupItem {
                name,
                command,
                scope,
                enabled,
            });
        }
    }

    items.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    items
}

pub fn set_startup_item_enabled(item: &StartupItem, enabled: bool) -> Result<()> {
    let (hive, approved_key) = if item.scope == "当前用户" {
        (
            Hive::Hkcu,
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
        )
    } else {
        (
            Hive::Hklm,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
        )
    };
    let mut bytes = [0u8; 12];
    bytes[0] = if enabled { 2 } else { 3 };
    write_binary(hive, approved_key, &item.name, &bytes)
}

pub fn query_services() -> Vec<ServiceInfo> {
    let mut out = Vec::new();
    unsafe {
        let Ok(scm) = OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_ENUMERATE_SERVICE)
        else {
            return out;
        };
        let mut bytes_needed = 0u32;
        let mut count = 0u32;
        let mut resume = 0u32;
        let _ = EnumServicesStatusExW(
            scm,
            SC_ENUM_PROCESS_INFO,
            SERVICE_WIN32,
            SERVICE_STATE_ALL,
            None,
            &mut bytes_needed,
            &mut count,
            Some(&mut resume),
            PCWSTR::null(),
        );
        if bytes_needed > 0 {
            let mut buf = vec![0u8; bytes_needed as usize];
            resume = 0;
            if EnumServicesStatusExW(
                scm,
                SC_ENUM_PROCESS_INFO,
                SERVICE_WIN32,
                SERVICE_STATE_ALL,
                Some(&mut buf),
                &mut bytes_needed,
                &mut count,
                Some(&mut resume),
                PCWSTR::null(),
            )
            .is_ok()
            {
                let slice = std::slice::from_raw_parts(
                    buf.as_ptr() as *const ENUM_SERVICE_STATUS_PROCESSW,
                    count as usize,
                );
                for s in slice {
                    let name = s.lpServiceName.to_string().unwrap_or_default();
                    let display_name = s.lpDisplayName.to_string().unwrap_or_default();
                    let running = s.ServiceStatusProcess.dwCurrentState == SERVICE_RUNNING;
                    out.push(ServiceInfo {
                        name,
                        display_name,
                        running,
                    });
                }
            }
        }
        let _ = CloseServiceHandle(scm);
    }
    out.sort_by(|a, b| {
        b.running
            .cmp(&a.running)
            .then_with(|| a.display_name.to_lowercase().cmp(&b.display_name.to_lowercase()))
    });
    out
}

pub fn set_service_running(service_name: &str, start: bool) -> Result<()> {
    let wide = crate::reg::to_wide(service_name);
    unsafe {
        let scm = OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_ENUMERATE_SERVICE)
            .map_err(|e| anyhow!("打开服务管理器失败: {}", e))?;
        let access = if start { SERVICE_START } else { SERVICE_STOP };
        let svc = OpenServiceW(scm, PCWSTR(wide.as_ptr()), access);
        let res = match svc {
            Ok(h) => {
                let r = if start {
                    StartServiceW(h, None).map_err(|e| anyhow!("启动服务失败: {}", e))
                } else {
                    let mut st = SERVICE_STATUS::default();
                    ControlService(h, SERVICE_CONTROL_STOP, &mut st)
                        .map_err(|e| anyhow!("停止服务失败: {}", e))
                };
                let _ = CloseServiceHandle(h);
                r
            }
            Err(e) => Err(anyhow!("打开服务失败（需管理员权限）: {}", e)),
        };
        let _ = CloseServiceHandle(scm);
        res
    }
}
