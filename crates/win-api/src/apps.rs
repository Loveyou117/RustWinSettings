use crate::reg::{
    Hive, decode_cmd_output, delete_tree, enum_string_values, enum_subkeys, format_windows_err,
    hidden_cmd, read_binary, read_dword, read_string, to_wide, write_binary,
};
use anyhow::{Result, anyhow};
use std::path::Path;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Services::{
    CloseServiceHandle, ControlService, ENUM_SERVICE_STATUS_PROCESSW, EnumServicesStatusExW,
    OpenSCManagerW, OpenServiceW, SC_ENUM_PROCESS_INFO, SC_MANAGER_ENUMERATE_SERVICE,
    SERVICE_CONTROL_STOP, SERVICE_RUNNING, SERVICE_START, SERVICE_STATE_ALL, SERVICE_STATUS,
    SERVICE_STOP, SERVICE_WIN32, StartServiceW,
};
use windows::Win32::System::Threading::{INFINITE, WaitForSingleObject};
use windows::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::PCWSTR;

#[derive(Debug, Clone)]
pub struct InstalledApp {
    pub name: String,
    pub publisher: String,
    pub version: String,
    pub size_kb: u64,
    pub install_date: String,
    pub uninstall_cmd: String,
    pub quiet_uninstall_cmd: String,
    pub windows_installer: bool,
    pub reg_hive_hkcu: bool,
    pub reg_subkey: String,
}

#[derive(Debug, Clone)]
pub enum UninstallOutcome {
    Launched,
    MissingUninstaller { expected_path: String },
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
            let quiet_uninstall_cmd =
                read_string(hive, &full, "QuietUninstallString").unwrap_or_default();
            let windows_installer = read_dword(hive, &full, "WindowsInstaller").unwrap_or(0) == 1;
            if uninstall_cmd.is_empty() && quiet_uninstall_cmd.is_empty() {
                continue;
            }
            let publisher = read_string(hive, &full, "Publisher").unwrap_or_default();
            let version = read_string(hive, &full, "DisplayVersion").unwrap_or_default();
            let size_kb = read_dword(hive, &full, "EstimatedSize").unwrap_or(0) as u64;
            let install_date = read_string(hive, &full, "InstallDate").unwrap_or_default();
            apps.push(InstalledApp {
                name,
                publisher,
                version,
                size_kb,
                install_date,
                uninstall_cmd,
                quiet_uninstall_cmd,
                windows_installer,
                reg_hive_hkcu: matches!(hive, Hive::Hkcu),
                reg_subkey: full,
            });
        }
    }

    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    apps
}

fn expand_simple_env(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '%' {
            if let Some(end) = chars[i + 1..].iter().position(|&c| c == '%') {
                let var: String = chars[i + 1..i + 1 + end].iter().collect();
                if !var.is_empty() {
                    if let Ok(val) = std::env::var(&var) {
                        out.push_str(&val);
                        i = i + 2 + end;
                        continue;
                    }
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// Parses a Windows Registry `UninstallString` into `(executable, arguments)`:
/// - Handles quoted paths with spaces (`"C:\Program Files\App\unins000.exe" /SILENT`)
/// - Handles unquoted paths with spaces (`C:\Program Files\App\uninstall.exe /uninstall`)
/// - Automatically rewrites `MsiExec.exe /I{GUID}` to `/X{GUID}` so it uninstalls cleanly
pub fn parse_uninstall_command(raw: &str) -> Option<(String, String)> {
    let expanded = expand_simple_env(raw.trim());
    let s = expanded.trim();
    if s.is_empty() {
        return None;
    }

    let (exe, mut args) = if let Some(rest) = s.strip_prefix('"') {
        if let Some(close) = rest.find('"') {
            (
                rest[..close].trim().to_string(),
                rest[close + 1..].trim().to_string(),
            )
        } else {
            (rest.trim().to_string(), String::new())
        }
    } else {
        // Look for executable extension boundaries even if the unquoted path contains spaces
        let lower = s.to_lowercase();
        let exts = [".exe", ".msi", ".bat", ".cmd", ".com", ".msc"];
        let mut found: Option<(String, String)> = None;
        for ext in exts {
            if let Some(pos) = lower.find(ext) {
                let end = pos + ext.len();
                let next_ok = end == s.len()
                    || matches!(s.as_bytes()[end], b' ' | b'\t' | b'"');
                if next_ok {
                    found = Some((
                        s[..end].trim().trim_matches('"').to_string(),
                        s[end..].trim().to_string(),
                    ));
                    break;
                }
            }
        }
        if let Some(pair) = found {
            pair
        } else if let Some(sp) = s.find(char::is_whitespace) {
            (s[..sp].trim().to_string(), s[sp..].trim().to_string())
        } else {
            (s.to_string(), String::new())
        }
    };

    if exe.is_empty() {
        return None;
    }

    // Rewrite MsiExec /I{GUID} -> /X{GUID} so clicking Uninstall actually uninstalls
    if exe.to_lowercase().ends_with("msiexec.exe") || exe.eq_ignore_ascii_case("msiexec") {
        let lower_args = args.to_lowercase();
        if let Some(pos) = lower_args.find("/i") {
            let after = pos + 2;
            if after < args.len()
                && (args.as_bytes()[after] == b'{' || args.as_bytes()[after] == b' ')
            {
                args.replace_range(pos..pos + 2, "/X");
            }
        }
    }

    Some((exe, args))
}

fn is_system_tool_or_exists(exe: &str) -> bool {
    let p = Path::new(exe);
    if p.exists() {
        return true;
    }
    let lower = exe.to_lowercase();
    if matches!(
        lower.as_str(),
        "msiexec" | "msiexec.exe" | "rundll32" | "rundll32.exe" | "control" | "control.exe"
    ) {
        return true;
    }
    if !exe.contains('\\') && !exe.contains('/') {
        if let Ok(windir) = std::env::var("SystemRoot") {
            if Path::new(&windir).join("System32").join(exe).exists()
                || Path::new(&windir).join(exe).exists()
            {
                return true;
            }
        }
    }
    false
}

fn shell_execute_exe(exe: &str, args: &str, wait_for_exit: bool) -> Result<()> {
    let op = to_wide("open");
    let file = to_wide(exe);
    let params = to_wide(args);
    let mut sei = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: PCWSTR(op.as_ptr()),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: if args.is_empty() {
            PCWSTR::null()
        } else {
            PCWSTR(params.as_ptr())
        },
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    unsafe {
        ShellExecuteExW(&mut sei).map_err(|e| {
            anyhow!(
                "{}",
                format_windows_err(
                    rws_core::t_cur("启动卸载程序", "啟動解除安裝程式", "Launch uninstaller"),
                    &e
                )
            )
        })?;
        if !sei.hProcess.is_invalid() {
            if wait_for_exit {
                let _ = WaitForSingleObject(sei.hProcess, INFINITE);
            }
            let _ = CloseHandle(sei.hProcess);
        }
    }
    Ok(())
}

fn extract_guid_braced(s: &str) -> Option<String> {
    let start = s.find('{')?;
    let end = s[start..].find('}')? + start + 1;
    let cand = &s[start..end];
    if cand.len() == 38 {
        Some(cand.to_string())
    } else {
        None
    }
}

pub fn launch_uninstaller_for_app(app: &InstalledApp) -> Result<UninstallOutcome> {
    launch_uninstaller_for_app_inner(app, false)
}

/// Launches the uninstaller and waits until the uninstaller process finishes so the UI can show
/// real progress and automatically refresh the installed apps list upon completion.
pub fn launch_uninstaller_for_app_and_wait(app: &InstalledApp) -> Result<UninstallOutcome> {
    launch_uninstaller_for_app_inner(app, true)
}

fn launch_uninstaller_for_app_inner(app: &InstalledApp, wait: bool) -> Result<UninstallOutcome> {
    let mut missing_path = String::new();

    for raw in [&app.uninstall_cmd, &app.quiet_uninstall_cmd] {
        if let Some((exe, args)) = parse_uninstall_command(raw) {
            if is_system_tool_or_exists(&exe) {
                shell_execute_exe(&exe, &args, wait)?;
                return Ok(UninstallOutcome::Launched);
            } else if missing_path.is_empty() {
                missing_path = exe;
            }
        }
    }

    // Fallback: MSI ProductCode from registry subkey name or uninstall string
    if app.windows_installer {
        if let Some(guid) = extract_guid_braced(&app.reg_subkey)
            .or_else(|| extract_guid_braced(&app.uninstall_cmd))
        {
            shell_execute_exe("msiexec.exe", &format!("/X {}", guid), wait)?;
            return Ok(UninstallOutcome::Launched);
        }
    }

    Ok(UninstallOutcome::MissingUninstaller {
        expected_path: if missing_path.is_empty() {
            app.uninstall_cmd.clone()
        } else {
            missing_path
        },
    })
}

pub fn winget_uninstall_app(app_name: &str) -> Result<String> {
    let out = hidden_cmd("winget")
        .args([
            "uninstall",
            "--exact",
            "--name",
            app_name,
            "--accept-source-agreements",
            "--disable-interactivity",
        ])
        .output();
    match out {
        Ok(o) if o.status.success() => Ok(rws_core::t_cur_owned(
            format!("已通过 Winget 卸载「{}」", app_name),
            format!("已透過 Winget 解除安裝「{}」", app_name),
            format!("Uninstalled \"{}\" via Winget", app_name),
        )),
        Ok(o) => {
            let txt = decode_cmd_output(&o.stdout);
            let err = decode_cmd_output(&o.stderr);
            let code = o.status.code().unwrap_or(-1) as u32;
            let detail = if !err.trim().is_empty() { err } else { txt };
            if detail.to_lowercase().contains("no installed package found")
                || detail.contains("找不到")
            {
                Err(anyhow!(
                    "{}",
                    rws_core::t_cur_owned(
                        format!("Winget 软件库中未匹配到「{}」，可改用「清理无效卸载残留项」移除列表记录", app_name),
                        format!("Winget 軟體庫中未比對到「{}」，可改用「清理無效解除安裝殘留項」移除清單記錄", app_name),
                        format!("\"{}\" not found in Winget; use 'Remove Stale Entry' to clean up the list", app_name),
                    )
                ))
            } else {
                Err(anyhow!(
                    "{}",
                    rws_core::t_cur_owned(
                        format!("Winget 卸载未能完成（错误代码：0x{:08X}），请重试或联系管理员处理", code),
                        format!("Winget 解除安裝未能完成（錯誤代碼：0x{:08X}），請重試或聯絡管理員處理", code),
                        format!("Winget uninstall did not complete (0x{:08X}). Please retry", code),
                    )
                ))
            }
        }
        Err(_) => Err(anyhow!(
            "{}",
            rws_core::t_cur(
                "当前系统未安装 Winget，无法通过软件源卸载",
                "目前系統未安裝 Winget，無法透過軟體來源解除安裝",
                "Winget is not installed on this system",
            )
        )),
    }
}

pub fn remove_stale_uninstall_entry(hkcu: bool, subkey: &str) -> Result<()> {
    let hive = if hkcu { Hive::Hkcu } else { Hive::Hklm };
    delete_tree(hive, subkey).map_err(|_| {
        anyhow!(
            "{}",
            rws_core::t_cur(
                "清理注册表残留项失败（错误代码：0x80070005），请以管理员身份运行或联系管理员处理",
                "清理登錄檔殘留項失敗（錯誤代碼：0x80070005），請以系統管理員身分執行或聯絡管理員處理",
                "Failed to remove stale registry entry (0x80070005). Please run as Administrator",
            )
        )
    })
}

pub fn launch_uninstaller(cmd: &str) -> Result<()> {
    let (exe, args) = parse_uninstall_command(cmd).ok_or_else(|| {
        anyhow!(
            "{}",
            rws_core::t_cur(
                "卸载命令无效，请联系管理员处理",
                "解除安裝命令無效，請聯絡管理員處理",
                "Invalid uninstall command",
            )
        )
    })?;
    if !is_system_tool_or_exists(&exe) {
        return Err(anyhow!(
            "{}",
            rws_core::t_cur_owned(
                format!("找不到卸载程序文件：{}", exe),
                format!("找不到解除安裝程式檔案：{}", exe),
                format!("Uninstaller file not found: {}", exe),
            )
        ));
    }
    shell_execute_exe(&exe, &args, false)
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
            .map_err(|e| {
                anyhow!(
                    "{}",
                    format_windows_err(
                        rws_core::t_cur("打开服务管理器", "開啟服務管理員", "Open Service Control Manager"),
                        &e
                    )
                )
            })?;
        let access = if start { SERVICE_START } else { SERVICE_STOP };
        let svc = OpenServiceW(scm, PCWSTR(wide.as_ptr()), access);
        let res = match svc {
            Ok(h) => {
                let r = if start {
                    StartServiceW(h, None).map_err(|e| {
                        anyhow!(
                            "{}",
                            format_windows_err(rws_core::t_cur("启动服务", "啟動服務", "Start service"), &e)
                        )
                    })
                } else {
                    let mut st = SERVICE_STATUS::default();
                    ControlService(h, SERVICE_CONTROL_STOP, &mut st).map_err(|e| {
                        anyhow!(
                            "{}",
                            format_windows_err(rws_core::t_cur("停止服务", "停止服務", "Stop service"), &e)
                        )
                    })
                };
                let _ = CloseServiceHandle(h);
                r
            }
            Err(e) => Err(anyhow!(
                "{}",
                format_windows_err(rws_core::t_cur("打开服务", "開啟服務", "Open service"), &e)
            )),
        };
        let _ = CloseServiceHandle(scm);
        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_quoted_path_with_spaces_and_args() {
        let (exe, args) =
            parse_uninstall_command(r#""C:\Program Files\Demo App\unins000.exe" /SILENT"#).unwrap();
        assert_eq!(exe, r"C:\Program Files\Demo App\unins000.exe");
        assert_eq!(args, "/SILENT");
    }

    #[test]
    fn parses_unquoted_onedrive_path_with_uninstall_flag() {
        let (exe, args) = parse_uninstall_command(
            r"C:\Users\Administrator\AppData\Local\Microsoft\OneDrive\26.228\OneDriveSetup.exe /uninstall",
        )
        .unwrap();
        assert_eq!(
            exe,
            r"C:\Users\Administrator\AppData\Local\Microsoft\OneDrive\26.228\OneDriveSetup.exe"
        );
        assert_eq!(args, "/uninstall");
    }

    #[test]
    fn rewrites_msiexec_install_flag_to_uninstall() {
        let (exe, args) =
            parse_uninstall_command(r"MsiExec.exe /I{12345678-1234-1234-1234-1234567890AB}")
                .unwrap();
        assert_eq!(exe, "MsiExec.exe");
        assert_eq!(args, "/X{12345678-1234-1234-1234-1234567890AB}");
    }
}
