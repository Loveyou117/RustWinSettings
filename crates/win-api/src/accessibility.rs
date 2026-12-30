use crate::reg::{
    Hive, broadcast_setting_change, format_windows_err, read_dword, to_wide, write_dword,
    write_string,
};
use anyhow::{Result, anyhow};
use std::ffi::c_void;
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::UI::Shell::{
    SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI, SHERB_NOSOUND, SHEmptyRecycleBinW,
    SHQUERYRBINFO, SHQueryRecycleBinW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    ANIMATIONINFO, SPI_GETANIMATION, SPI_GETCLIENTAREAANIMATION, SPI_SETANIMATION,
    SPI_SETCLIENTAREAANIMATION, SPI_SETCURSORS, SPI_SETUIEFFECTS, SPIF_SENDCHANGE,
    SPIF_UPDATEINIFILE, SYSTEM_PARAMETERS_INFO_ACTION, SystemParametersInfoW,
};
use windows::core::{GUID, HRESULT, Interface, PCSTR, PCWSTR};

const A11Y_KEY: &str = r"Software\Microsoft\Accessibility";
const CURSORS_PANEL_KEY: &str = r"Control Panel\Cursors";
const SCROLLBAR_KEY: &str = r"Control Panel\Accessibility";
const MONO_AUDIO_KEY: &str = r"Software\Microsoft\Multimedia\Audio";
const WINDOW_METRICS_KEY: &str = r"Control Panel\Desktop\WindowMetrics";
const PUSH_NOTIF_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\PushNotifications";
const DESKTOP_KEY: &str = r"Control Panel\Desktop";
const RDP_KEY: &str = r"SYSTEM\CurrentControlSet\Control\Terminal Server";
const STORAGE_SENSE_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy";
const GAME_DVR_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\GameDVR";
const VRR_KEY: &str = r"Software\Microsoft\DirectX\UserGpuPreferences";

/// Windows 10/11 native SPI action to live-resize the mouse cursor (`CursorBaseSize` in px).
const SPI_SETCURSORSIZE: SYSTEM_PARAMETERS_INFO_ACTION = SYSTEM_PARAMETERS_INFO_ACTION(0x2029);

/// Well-known Windows Notification Facility (WNF) state names extracted from
/// `SettingsHandlers_Accessibility.dll` and `AudioSes.dll` for instant OS notifications.
const WNF_EOA_UISETTINGS_CHANGED: u64 = 0x4187_0128_A3BC_3875;
const WNF_SHEL_ACCESSIBILITY_CHANGED: u64 = 0x0D83_063E_A3BF_D075;
const WNF_AUDC_MONOMIX_CHANGED: u64 = 0x0282_1B2C_A3BC_8875;

/// Best-effort WNF state publish via `ntdll.dll!RtlPublishWnfStateData` (resolved dynamically).
pub(crate) fn publish_wnf_state(state_name: u64) {
    type RtlPublishWnfFn = unsafe extern "system" fn(
        state_name: u64,
        type_id: *const c_void,
        buffer: *const c_void,
        length: u32,
        explicit_scope: *const c_void,
    ) -> i32;
    unsafe {
        let ntdll_w = to_wide("ntdll.dll");
        if let Ok(hmod) = GetModuleHandleW(PCWSTR(ntdll_w.as_ptr())) {
            if let Some(proc_ptr) =
                GetProcAddress(hmod, PCSTR(b"RtlPublishWnfStateData\0".as_ptr()))
            {
                let func: RtlPublishWnfFn = std::mem::transmute(proc_ptr);
                let _ = func(state_name, std::ptr::null(), std::ptr::null(), 0, std::ptr::null());
            }
        }
    }
}

/// Official Windows 11 `AudioSes.dll` COM interface on `CLSID_PolicyConfigClient`
/// (`{870af99c-171d-4f9e-af0d-e63df40c2bc9}`, IID `{e8478600-a74b-4b3a-a96b-1fc3e796fc46}`)
/// used by `SettingsHandlers_Accessibility.dll` to live-toggle Mono Audio in `AudioSrv`.
const CLSID_POLICY_CONFIG: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
const IID_POLICY_CONFIG_MONO: GUID = GUID::from_u128(0xe8478600_a74b_4b3a_a96b_1fc3e796fc46);

#[repr(C)]
struct IPolicyConfigMonoVtbl {
    query_interface: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    _pad: [*const c_void; 18],
    set_mono_mix: unsafe extern "system" fn(*mut c_void, u32) -> HRESULT, // vtbl[21] (0xA8)
    get_mono_mix: unsafe extern "system" fn(*mut c_void, *mut u32) -> HRESULT, // vtbl[22] (0xB0)
}

fn com_get_mono_audio() -> Option<bool> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let unk: windows::core::IUnknown =
            CoCreateInstance(&CLSID_POLICY_CONFIG, None, CLSCTX_ALL).ok()?;
        let mut raw_ptr: *mut c_void = std::ptr::null_mut();
        if unk.query(&IID_POLICY_CONFIG_MONO, &mut raw_ptr).is_err() || raw_ptr.is_null() {
            return None;
        }
        let vtbl = *(raw_ptr as *const *const IPolicyConfigMonoVtbl);
        let mut state: u32 = 0;
        let hr = ((*vtbl).get_mono_mix)(raw_ptr, &mut state);
        ((*vtbl).release)(raw_ptr);
        if hr.is_ok() { Some(state != 0) } else { None }
    }
}

fn com_set_mono_audio(enabled: bool) -> bool {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let Ok(unk): windows::core::Result<windows::core::IUnknown> =
            CoCreateInstance(&CLSID_POLICY_CONFIG, None, CLSCTX_ALL)
        else {
            return false;
        };
        let mut raw_ptr: *mut c_void = std::ptr::null_mut();
        if unk.query(&IID_POLICY_CONFIG_MONO, &mut raw_ptr).is_err() || raw_ptr.is_null() {
            return false;
        }
        let vtbl = *(raw_ptr as *const *const IPolicyConfigMonoVtbl);
        let hr = ((*vtbl).set_mono_mix)(raw_ptr, if enabled { 1 } else { 0 });
        ((*vtbl).release)(raw_ptr);
        hr.is_ok()
    }
}

#[derive(Debug, Clone)]
pub struct AccessibilityState {
    pub text_scale_percent: u32, // 100..=175
    pub animations_enabled: bool,
    pub always_show_scrollbars: bool,
    pub cursor_size: u32, // 1..=5
    pub mono_audio: bool,
}

#[derive(Debug, Clone)]
pub struct SystemExtrasState {
    pub notifications_enabled: bool,
    pub snap_windows_enabled: bool,
    pub remote_desktop_enabled: bool,
    pub storage_sense_enabled: bool,
    pub game_bar_enabled: bool,
    pub vrr_enabled: bool,
}

pub fn query_accessibility() -> AccessibilityState {
    let text_scale_percent =
        read_dword(Hive::Hkcu, A11Y_KEY, "TextScaleFactor").unwrap_or(100);
    let mut anim: i32 = 1;
    let mut anim_info = ANIMATIONINFO {
        cbSize: std::mem::size_of::<ANIMATIONINFO>() as u32,
        iMinAnimate: 1,
    };
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some(&mut anim as *mut i32 as *mut _),
            Default::default(),
        );
        let _ = SystemParametersInfoW(
            SPI_GETANIMATION,
            anim_info.cbSize,
            Some(&mut anim_info as *mut ANIMATIONINFO as *mut _),
            Default::default(),
        );
    }
    let dyn_scroll = read_dword(Hive::Hkcu, SCROLLBAR_KEY, "DynamicScrollbars").unwrap_or(1);
    let cursor_size = read_dword(Hive::Hkcu, CURSORS_PANEL_KEY, "CursorBaseSize")
        .map(|px| (px.saturating_sub(32) / 16) + 1)
        .or_else(|| read_dword(Hive::Hkcu, A11Y_KEY, "CursorSize"))
        .unwrap_or(1);
    let mono = com_get_mono_audio().unwrap_or_else(|| {
        read_dword(Hive::Hkcu, MONO_AUDIO_KEY, "AccessibilityMonoMixState").unwrap_or(0) != 0
    });

    AccessibilityState {
        text_scale_percent: text_scale_percent.clamp(100, 225),
        animations_enabled: anim != 0 && anim_info.iMinAnimate != 0,
        always_show_scrollbars: dyn_scroll == 0,
        cursor_size: cursor_size.clamp(1, 5),
        mono_audio: mono,
    }
}

pub fn set_text_scale(percent: u32) -> Result<()> {
    let clamped = percent.clamp(100, 225);
    write_dword(Hive::Hkcu, A11Y_KEY, "TextScaleFactor", clamped)?;
    publish_wnf_state(WNF_EOA_UISETTINGS_CHANGED);
    publish_wnf_state(WNF_SHEL_ACCESSIBILITY_CHANGED);
    broadcast_setting_change(r"Software\Microsoft\Accessibility");
    broadcast_setting_change("Accessibility");
    broadcast_setting_change("WindowMetrics");
    Ok(())
}

pub fn set_animations_enabled(enabled: bool) -> Result<()> {
    let flag_ptr = (if enabled { 1usize } else { 0usize }) as *mut c_void;
    let mut anim_info = ANIMATIONINFO {
        cbSize: std::mem::size_of::<ANIMATIONINFO>() as u32,
        iMinAnimate: if enabled { 1 } else { 0 },
    };
    unsafe {
        SystemParametersInfoW(
            SPI_SETCLIENTAREAANIMATION,
            0,
            Some(flag_ptr),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
        .map_err(|e| {
            anyhow!(
                "{}",
                format_windows_err(rws_core::t_cur("设置窗口动画", "設定視窗動畫", "Set window animations"), &e)
            )
        })?;

        let _ = SystemParametersInfoW(
            SPI_SETANIMATION,
            anim_info.cbSize,
            Some(&mut anim_info as *mut ANIMATIONINFO as *mut c_void),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        );
        let _ = SystemParametersInfoW(
            SPI_SETUIEFFECTS,
            0,
            Some(flag_ptr),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        );
    }
    let _ = write_string(
        Hive::Hkcu,
        WINDOW_METRICS_KEY,
        "MinAnimate",
        if enabled { "1" } else { "0" },
    );
    publish_wnf_state(WNF_EOA_UISETTINGS_CHANGED);
    broadcast_setting_change("WindowMetrics");
    Ok(())
}

pub fn set_always_show_scrollbars(always: bool) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        SCROLLBAR_KEY,
        "DynamicScrollbars",
        if always { 0 } else { 1 },
    )?;
    publish_wnf_state(WNF_EOA_UISETTINGS_CHANGED);
    broadcast_setting_change(r"Control Panel\Accessibility");
    broadcast_setting_change("Accessibility");
    Ok(())
}

pub fn set_cursor_size(size: u32) -> Result<()> {
    let level = size.clamp(1, 5);
    let base_px: u32 = 32 + (level - 1) * 16; // 1=32px, 2=48px, 3=64px, 4=80px, 5=96px
    write_dword(Hive::Hkcu, A11Y_KEY, "CursorSize", level)?;
    write_dword(Hive::Hkcu, CURSORS_PANEL_KEY, "CursorBaseSize", base_px)?;

    let live_res = unsafe {
        SystemParametersInfoW(
            SPI_SETCURSORSIZE,
            0,
            Some(base_px as usize as *mut c_void),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    };
    if live_res.is_err() {
        // Fallback for older Windows 10 builds without SPI_SETCURSORSIZE
        unsafe {
            let _ = SystemParametersInfoW(
                SPI_SETCURSORS,
                0,
                None,
                SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
            );
        }
    }
    broadcast_setting_change("Accessibility");
    Ok(())
}

pub fn set_mono_audio(enabled: bool) -> Result<()> {
    // Primary path: live COM call into AudioSrv (instant effect without restarting audio service).
    let com_ok = com_set_mono_audio(enabled);
    // Always sync registry key (and serve as fallback on older Windows 10 builds).
    let reg_res = write_dword(
        Hive::Hkcu,
        MONO_AUDIO_KEY,
        "AccessibilityMonoMixState",
        if enabled { 1 } else { 0 },
    );
    publish_wnf_state(WNF_AUDC_MONOMIX_CHANGED);
    publish_wnf_state(WNF_EOA_UISETTINGS_CHANGED);
    if com_ok {
        Ok(())
    } else {
        reg_res
    }
}

pub fn query_system_extras() -> SystemExtrasState {
    let notifications_enabled =
        read_dword(Hive::Hkcu, PUSH_NOTIF_KEY, "ToastEnabled").unwrap_or(1) != 0;
    let snap_windows_enabled = crate::reg::read_string(Hive::Hkcu, DESKTOP_KEY, "WindowArrangementActive")
        .map(|s| s.trim() != "0")
        .unwrap_or(true);
    let deny_rdp = read_dword(Hive::Hklm, RDP_KEY, "fDenyTSConnections").unwrap_or(1);
    let storage_sense = read_dword(Hive::Hkcu, STORAGE_SENSE_KEY, "01").unwrap_or(0);
    let game_bar = read_dword(Hive::Hkcu, GAME_DVR_KEY, "AppCaptureEnabled").unwrap_or(1) != 0;
    let vrr_str = crate::reg::read_string(Hive::Hkcu, VRR_KEY, "DirectXUserGlobalSettings")
        .unwrap_or_default();
    let vrr_enabled = vrr_str.contains("VRROptimizeEnable=1");

    SystemExtrasState {
        notifications_enabled,
        snap_windows_enabled,
        remote_desktop_enabled: deny_rdp == 0,
        storage_sense_enabled: storage_sense != 0,
        game_bar_enabled: game_bar,
        vrr_enabled,
    }
}

pub fn set_notifications_enabled(enabled: bool) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        PUSH_NOTIF_KEY,
        "ToastEnabled",
        if enabled { 1 } else { 0 },
    )
}

pub fn set_snap_windows(enabled: bool) -> Result<()> {
    crate::reg::write_string(
        Hive::Hkcu,
        DESKTOP_KEY,
        "WindowArrangementActive",
        if enabled { "1" } else { "0" },
    )?;
    broadcast_setting_change("Desktop");
    Ok(())
}

pub fn set_remote_desktop(enabled: bool) -> Result<()> {
    write_dword(
        Hive::Hklm,
        RDP_KEY,
        "fDenyTSConnections",
        if enabled { 0 } else { 1 },
    )
}

pub fn set_storage_sense(enabled: bool) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        STORAGE_SENSE_KEY,
        "01",
        if enabled { 1 } else { 0 },
    )
}

pub fn set_game_bar(enabled: bool) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        GAME_DVR_KEY,
        "AppCaptureEnabled",
        if enabled { 1 } else { 0 },
    )
}

pub fn set_vrr_enabled(enabled: bool) -> Result<()> {
    let val = if enabled {
        "VRROptimizeEnable=1;SwapEffectUpgradeEnable=1;"
    } else {
        "VRROptimizeEnable=0;SwapEffectUpgradeEnable=1;"
    };
    crate::reg::write_string(Hive::Hkcu, VRR_KEY, "DirectXUserGlobalSettings", val)
}

pub fn empty_system_clipboard() -> Result<()> {
    unsafe {
        OpenClipboard(None).map_err(|e| {
            anyhow!(
                "{}",
                format_windows_err(rws_core::t_cur("打开剪贴板", "開啟剪貼簿", "Open clipboard"), &e)
            )
        })?;
        let res = EmptyClipboard().map_err(|e| {
            anyhow!(
                "{}",
                format_windows_err(rws_core::t_cur("清空剪贴板", "清空剪貼簿", "Empty clipboard"), &e)
            )
        });
        let _ = CloseClipboard();
        res
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecycleBinOutcome {
    Emptied,
    AlreadyEmpty,
}

pub fn empty_recycle_bin() -> Result<RecycleBinOutcome> {
    unsafe {
        let mut info = SHQUERYRBINFO {
            cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32,
            ..Default::default()
        };
        if SHQueryRecycleBinW(PCWSTR::null(), &mut info).is_ok() && info.i64NumItems == 0 {
            return Ok(RecycleBinOutcome::AlreadyEmpty);
        }

        match SHEmptyRecycleBinW(
            None,
            PCWSTR::null(),
            SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND,
        ) {
            Ok(()) => Ok(RecycleBinOutcome::Emptied),
            Err(e) => {
                // Windows returns E_UNEXPECTED (0x8000FFFF) when the Recycle Bin is already empty.
                let code = e.code().0 as u32;
                if code == 0x8000_FFFF {
                    Ok(RecycleBinOutcome::AlreadyEmpty)
                } else {
                    Err(anyhow!(
                        "{}",
                        format_windows_err(rws_core::t_cur("清空回收站", "清空資源回收筒", "Empty Recycle Bin"), &e)
                    ))
                }
            }
        }
    }
}
