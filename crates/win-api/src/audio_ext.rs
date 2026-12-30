use crate::reg::to_wide;
use anyhow::{Result, anyhow};
use std::ffi::c_void;
use windows::Win32::Foundation::{CloseHandle, PROPERTYKEY};
use windows::Win32::Media::Audio::{
    DEVICE_STATE_ACTIVE, EDataFlow, ERole, IAudioSessionControl2, IAudioSessionManager2,
    IMMDeviceEnumerator, ISimpleAudioVolume, MMDeviceEnumerator, eCapture, eCommunications,
    eConsole, eMultimedia, eRender,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, STGM_READ,
};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW,
};
use windows::core::{GUID, HRESULT, Interface, PCWSTR, PWSTR};

/// PKEY_Device_FriendlyName = {a45c254e-df1c-4efd-8020-67d146a850e0}, 14
const PKEY_DEVICE_FRIENDLY_NAME: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0),
    pid: 14,
};

#[derive(Debug, Clone)]
pub struct AudioEndpointInfo {
    pub id: String,
    pub name: String,
    pub is_default: bool,
    pub is_input: bool,
}

#[derive(Debug, Clone)]
pub struct AppAudioSession {
    pub pid: u32,
    pub name: String,
    pub volume_percent: u32,
    pub muted: bool,
}

fn process_friendly_name(pid: u32) -> String {
    if pid == 0 {
        return "系统声音".into();
    }
    unsafe {
        if let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            let mut buf = [0u16; 512];
            let mut len = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(
                h,
                PROCESS_NAME_WIN32,
                PWSTR(buf.as_mut_ptr()),
                &mut len,
            )
            .is_ok();
            let _ = CloseHandle(h);
            if ok && len > 0 {
                let full = String::from_utf16_lossy(&buf[..len as usize]);
                if let Some(stem) = std::path::Path::new(&full)
                    .file_stem()
                    .and_then(|s| s.to_str())
                {
                    return stem.to_string();
                }
            }
        }
    }
    format!("进程 #{}", pid)
}

fn enumerate_flow(flow: EDataFlow, is_input: bool) -> Vec<AudioEndpointInfo> {
    let mut list = Vec::new();
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let Ok(enumerator): windows::core::Result<IMMDeviceEnumerator> =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
        else {
            return list;
        };
        let default_id = enumerator
            .GetDefaultAudioEndpoint(flow, eConsole)
            .and_then(|d| d.GetId())
            .ok()
            .and_then(|pw| pw.to_string().ok())
            .unwrap_or_default();

        let Ok(coll) = enumerator.EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE) else {
            return list;
        };
        let count = coll.GetCount().unwrap_or(0);
        for i in 0..count {
            let Ok(dev) = coll.Item(i) else { continue };
            let id = dev
                .GetId()
                .ok()
                .and_then(|pw| pw.to_string().ok())
                .unwrap_or_default();
            let name = dev
                .OpenPropertyStore(STGM_READ)
                .and_then(|store| store.GetValue(&PKEY_DEVICE_FRIENDLY_NAME))
                .map(|pv| pv.to_string())
                .unwrap_or_else(|_| id.clone());
            if !id.is_empty() {
                list.push(AudioEndpointInfo {
                    is_default: id == default_id,
                    id,
                    name,
                    is_input,
                });
            }
        }
    }
    list.sort_by_key(|e| !e.is_default);
    list
}

pub fn query_audio_endpoints() -> (Vec<AudioEndpointInfo>, Vec<AudioEndpointInfo>) {
    (
        enumerate_flow(eRender, false),
        enumerate_flow(eCapture, true),
    )
}

/// Switches Windows default playback/capture endpoint using `IPolicyConfig` (same COM interface used by EarTrumpet & WinRust).
#[repr(C)]
struct IPolicyConfigVtbl {
    query_interface: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    _pad: [*const c_void; 10],
    set_default_endpoint: unsafe extern "system" fn(*mut c_void, PCWSTR, ERole) -> HRESULT,
}

pub fn set_default_audio_endpoint(device_id: &str) -> Result<()> {
    const CLSID_POLICY_CONFIG: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
    const IID_POLICY_CONFIG: GUID = GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8);

    let wide = to_wide(device_id);
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let unk: windows::core::IUnknown =
            CoCreateInstance(&CLSID_POLICY_CONFIG, None, CLSCTX_ALL).map_err(|e| {
                anyhow!(
                    "{}",
                    rws_core::t_cur_owned(
                        format!("无法创建 IPolicyConfig COM 实例: {}", e),
                        format!("無法建立 IPolicyConfig COM 執行個體: {}", e),
                        format!("Failed to create IPolicyConfig COM instance: {}", e),
                    )
                )
            })?;
        let mut raw_ptr: *mut c_void = std::ptr::null_mut();
        let hr = unk.query(&IID_POLICY_CONFIG, &mut raw_ptr);
        if hr.is_err() || raw_ptr.is_null() {
            return Err(anyhow!(
                "{}",
                rws_core::t_cur_owned(
                    format!("当前系统不支持 IPolicyConfig 接口: {:?}", hr),
                    format!("目前系統不支援 IPolicyConfig 介面: {:?}", hr),
                    format!("IPolicyConfig interface not supported on this OS: {:?}", hr),
                )
            ));
        }
        let vtbl = *(raw_ptr as *const *const IPolicyConfigVtbl);
        for role in [eConsole, eMultimedia, eCommunications] {
            let _ = ((*vtbl).set_default_endpoint)(raw_ptr, PCWSTR(wide.as_ptr()), role);
        }
        ((*vtbl).release)(raw_ptr);
    }
    Ok(())
}

/// Native Windows Per-App Volume Mixer enumeration via `IAudioSessionManager2`.
pub fn query_app_audio_sessions() -> Vec<AppAudioSession> {
    let mut sessions = Vec::new();
    let mut seen_pids = std::collections::HashSet::new();
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let Ok(enumerator): windows::core::Result<IMMDeviceEnumerator> =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
        else {
            return sessions;
        };
        let Ok(dev) = enumerator.GetDefaultAudioEndpoint(eRender, eConsole) else {
            return sessions;
        };
        let Ok(mgr): windows::core::Result<IAudioSessionManager2> =
            dev.Activate(CLSCTX_ALL, None)
        else {
            return sessions;
        };
        let Ok(seq) = mgr.GetSessionEnumerator() else {
            return sessions;
        };
        let count = seq.GetCount().unwrap_or(0);
        for i in 0..count {
            let Ok(ctrl) = seq.GetSession(i) else { continue };
            let Ok(ctrl2): windows::core::Result<IAudioSessionControl2> = ctrl.cast() else {
                continue;
            };
            let pid = ctrl2.GetProcessId().unwrap_or(0);
            if !seen_pids.insert(pid) {
                continue;
            }
            let Ok(vol): windows::core::Result<ISimpleAudioVolume> = ctrl.cast() else {
                continue;
            };
            let scalar = vol.GetMasterVolume().unwrap_or(1.0);
            let muted = vol.GetMute().map(|b| b.as_bool()).unwrap_or(false);
            let display = ctrl2
                .GetDisplayName()
                .ok()
                .and_then(|p| p.to_string().ok())
                .filter(|s| !s.is_empty() && !s.starts_with('@'))
                .unwrap_or_else(|| process_friendly_name(pid));
            sessions.push(AppAudioSession {
                pid,
                name: display,
                volume_percent: (scalar * 100.0).round().clamp(0.0, 100.0) as u32,
                muted,
            });
        }
    }
    sessions.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    sessions
}

pub fn set_app_audio_session(pid: u32, volume_percent: Option<u32>, muted: Option<bool>) -> Result<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let dev = enumerator.GetDefaultAudioEndpoint(eRender, eConsole)?;
        let mgr: IAudioSessionManager2 = dev.Activate(CLSCTX_ALL, None)?;
        let seq = mgr.GetSessionEnumerator()?;
        let count = seq.GetCount().unwrap_or(0);
        for i in 0..count {
            let Ok(ctrl) = seq.GetSession(i) else { continue };
            let Ok(ctrl2): windows::core::Result<IAudioSessionControl2> = ctrl.cast() else {
                continue;
            };
            if ctrl2.GetProcessId().unwrap_or(u32::MAX) == pid {
                let vol: ISimpleAudioVolume = ctrl.cast()?;
                if let Some(p) = volume_percent {
                    vol.SetMasterVolume((p.min(100) as f32) / 100.0, std::ptr::null())?;
                }
                if let Some(m) = muted {
                    vol.SetMute(m, std::ptr::null())?;
                }
            }
        }
    }
    Ok(())
}
