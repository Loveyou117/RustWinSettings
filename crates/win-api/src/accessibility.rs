use crate::reg::{Hive, broadcast_setting_change, read_dword, write_dword};
use anyhow::{Result, anyhow};
use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard};
use windows::Win32::UI::Shell::{
    SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI, SHERB_NOSOUND, SHEmptyRecycleBinW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_GETCLIENTAREAANIMATION, SPI_SETCLIENTAREAANIMATION, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE,
    SystemParametersInfoW,
};
use windows::core::PCWSTR;

const A11Y_KEY: &str = r"Software\Microsoft\Accessibility";
const CURSORS_KEY: &str = r"Software\Microsoft\Accessibility";
const SCROLLBAR_KEY: &str = r"Control Panel\Accessibility";
const MONO_AUDIO_KEY: &str = r"Software\Microsoft\Multimedia\Audio";
const PUSH_NOTIF_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\PushNotifications";
const DESKTOP_KEY: &str = r"Control Panel\Desktop";
const RDP_KEY: &str = r"SYSTEM\CurrentControlSet\Control\Terminal Server";
const STORAGE_SENSE_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy";
const GAME_DVR_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\GameDVR";
const VRR_KEY: &str = r"Software\Microsoft\DirectX\UserGpuPreferences";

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
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some(&mut anim as *mut i32 as *mut _),
            Default::default(),
        );
    }
    let dyn_scroll = read_dword(Hive::Hkcu, SCROLLBAR_KEY, "DynamicScrollbars").unwrap_or(1);
    let cursor_size = read_dword(Hive::Hkcu, CURSORS_KEY, "CursorSize").unwrap_or(1);
    let mono = read_dword(Hive::Hkcu, MONO_AUDIO_KEY, "AccessibilityMonoMixState").unwrap_or(0);

    AccessibilityState {
        text_scale_percent: text_scale_percent.clamp(100, 225),
        animations_enabled: anim != 0,
        always_show_scrollbars: dyn_scroll == 0,
        cursor_size: cursor_size.clamp(1, 5),
        mono_audio: mono != 0,
    }
}

pub fn set_text_scale(percent: u32) -> Result<()> {
    write_dword(Hive::Hkcu, A11Y_KEY, "TextScaleFactor", percent.clamp(100, 200))?;
    broadcast_setting_change("Accessibility");
    Ok(())
}

pub fn set_animations_enabled(enabled: bool) -> Result<()> {
    unsafe {
        SystemParametersInfoW(
            SPI_SETCLIENTAREAANIMATION,
            0,
            Some(if enabled { 1usize } else { 0usize } as *mut _),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
        .map_err(|e| anyhow!("设置窗口动画失败: {}", e))
    }
}

pub fn set_always_show_scrollbars(always: bool) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        SCROLLBAR_KEY,
        "DynamicScrollbars",
        if always { 0 } else { 1 },
    )?;
    broadcast_setting_change("Accessibility");
    Ok(())
}

pub fn set_cursor_size(size: u32) -> Result<()> {
    write_dword(Hive::Hkcu, CURSORS_KEY, "CursorSize", size.clamp(1, 5))?;
    broadcast_setting_change("Accessibility");
    Ok(())
}

pub fn set_mono_audio(enabled: bool) -> Result<()> {
    write_dword(
        Hive::Hkcu,
        MONO_AUDIO_KEY,
        "AccessibilityMonoMixState",
        if enabled { 1 } else { 0 },
    )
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
        OpenClipboard(None).map_err(|e| anyhow!("打开剪贴板失败: {}", e))?;
        let res = EmptyClipboard().map_err(|e| anyhow!("清空剪贴板失败: {}", e));
        let _ = CloseClipboard();
        res
    }
}

pub fn empty_recycle_bin() -> Result<()> {
    unsafe {
        SHEmptyRecycleBinW(
            None,
            PCWSTR::null(),
            SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND,
        )
        .map_err(|e| anyhow!("清空回收站失败（可能已是空的）: {}", e))
    }
}
