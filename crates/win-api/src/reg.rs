use anyhow::{Context, Result, anyhow};
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, LPARAM, WPARAM};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_ENUMERATE_SUB_KEYS, KEY_QUERY_VALUE,
    KEY_READ, KEY_SET_VALUE, KEY_WRITE, REG_BINARY, REG_DWORD, REG_OPTION_NON_VOLATILE,
    REG_SZ, REG_VALUE_TYPE, RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegDeleteValueW,
    RegEnumKeyExW, RegEnumValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE,
};
use windows::core::{PCWSTR, PWSTR};

pub fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

pub fn from_wide_slice(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

#[derive(Clone, Copy)]
pub enum Hive {
    Hkcu,
    Hklm,
}

impl Hive {
    fn raw(self) -> HKEY {
        match self {
            Hive::Hkcu => HKEY_CURRENT_USER,
            Hive::Hklm => HKEY_LOCAL_MACHINE,
        }
    }
}

struct OwnedHKey(HKEY);

impl Drop for OwnedHKey {
    fn drop(&mut self) {
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

fn open_key_read(hive: Hive, subkey: &str) -> Result<Option<OwnedHKey>> {
    let wide = to_wide(subkey);
    let mut hkey = HKEY::default();
    let status = unsafe {
        RegOpenKeyExW(
            hive.raw(),
            PCWSTR(wide.as_ptr()),
            Some(0),
            KEY_READ | KEY_QUERY_VALUE | KEY_ENUMERATE_SUB_KEYS,
            &mut hkey,
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if status != ERROR_SUCCESS {
        return Err(anyhow!("RegOpenKeyExW failed for {}: {:?}", subkey, status));
    }
    Ok(Some(OwnedHKey(hkey)))
}

fn create_key_write(hive: Hive, subkey: &str) -> Result<OwnedHKey> {
    let wide = to_wide(subkey);
    let mut hkey = HKEY::default();
    let status = unsafe {
        RegCreateKeyExW(
            hive.raw(),
            PCWSTR(wide.as_ptr()),
            Some(0),
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE | KEY_SET_VALUE,
            None,
            &mut hkey,
            None,
        )
    };
    if status != ERROR_SUCCESS {
        return Err(anyhow!("RegCreateKeyExW failed for {}: {:?}", subkey, status));
    }
    Ok(OwnedHKey(hkey))
}

pub fn key_exists(hive: Hive, subkey: &str) -> bool {
    matches!(open_key_read(hive, subkey), Ok(Some(_)))
}

pub fn read_dword(hive: Hive, subkey: &str, name: &str) -> Option<u32> {
    let key = open_key_read(hive, subkey).ok()??;
    let name_w = to_wide(name);
    let mut val: u32 = 0;
    let mut size: u32 = std::mem::size_of::<u32>() as u32;
    let mut kind = REG_VALUE_TYPE::default();
    let status = unsafe {
        RegQueryValueExW(
            key.0,
            PCWSTR(name_w.as_ptr()),
            None,
            Some(&mut kind),
            Some(&mut val as *mut u32 as *mut u8),
            Some(&mut size),
        )
    };
    if status == ERROR_SUCCESS && kind == REG_DWORD {
        Some(val)
    } else {
        None
    }
}

pub fn write_dword(hive: Hive, subkey: &str, name: &str, value: u32) -> Result<()> {
    let key = create_key_write(hive, subkey)?;
    let name_w = to_wide(name);
    let bytes = value.to_le_bytes();
    let status = unsafe {
        RegSetValueExW(
            key.0,
            PCWSTR(name_w.as_ptr()),
            Some(0),
            REG_DWORD,
            Some(&bytes),
        )
    };
    if status != ERROR_SUCCESS {
        return Err(anyhow!("RegSetValueExW DWORD failed: {:?}", status));
    }
    Ok(())
}

pub fn read_string(hive: Hive, subkey: &str, name: &str) -> Option<String> {
    let key = open_key_read(hive, subkey).ok()??;
    let name_w = to_wide(name);
    let mut size: u32 = 0;
    let mut kind = REG_VALUE_TYPE::default();
    let status = unsafe {
        RegQueryValueExW(
            key.0,
            PCWSTR(name_w.as_ptr()),
            None,
            Some(&mut kind),
            None,
            Some(&mut size),
        )
    };
    if status != ERROR_SUCCESS || size == 0 {
        return None;
    }
    let mut buf = vec![0u8; size as usize];
    let status = unsafe {
        RegQueryValueExW(
            key.0,
            PCWSTR(name_w.as_ptr()),
            None,
            Some(&mut kind),
            Some(buf.as_mut_ptr()),
            Some(&mut size),
        )
    };
    if status != ERROR_SUCCESS {
        return None;
    }
    let u16s: Vec<u16> = buf
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    Some(from_wide_slice(&u16s))
}

pub fn write_string(hive: Hive, subkey: &str, name: &str, value: &str) -> Result<()> {
    let key = create_key_write(hive, subkey)?;
    let name_w = to_wide(name);
    let val_w = to_wide(value);
    let bytes: Vec<u8> = val_w.iter().flat_map(|u| u.to_le_bytes()).collect();
    let status = unsafe {
        RegSetValueExW(
            key.0,
            PCWSTR(name_w.as_ptr()),
            Some(0),
            REG_SZ,
            Some(&bytes),
        )
    };
    if status != ERROR_SUCCESS {
        return Err(anyhow!("RegSetValueExW SZ failed: {:?}", status));
    }
    Ok(())
}

pub fn read_binary(hive: Hive, subkey: &str, name: &str) -> Option<Vec<u8>> {
    let key = open_key_read(hive, subkey).ok()??;
    let name_w = to_wide(name);
    let mut size: u32 = 0;
    let mut kind = REG_VALUE_TYPE::default();
    let status = unsafe {
        RegQueryValueExW(
            key.0,
            PCWSTR(name_w.as_ptr()),
            None,
            Some(&mut kind),
            None,
            Some(&mut size),
        )
    };
    if status != ERROR_SUCCESS || size == 0 {
        return None;
    }
    let mut buf = vec![0u8; size as usize];
    let status = unsafe {
        RegQueryValueExW(
            key.0,
            PCWSTR(name_w.as_ptr()),
            None,
            Some(&mut kind),
            Some(buf.as_mut_ptr()),
            Some(&mut size),
        )
    };
    if status == ERROR_SUCCESS {
        Some(buf)
    } else {
        None
    }
}

pub fn write_binary(hive: Hive, subkey: &str, name: &str, data: &[u8]) -> Result<()> {
    let key = create_key_write(hive, subkey)?;
    let name_w = to_wide(name);
    let status = unsafe {
        RegSetValueExW(
            key.0,
            PCWSTR(name_w.as_ptr()),
            Some(0),
            REG_BINARY,
            Some(data),
        )
    };
    if status != ERROR_SUCCESS {
        return Err(anyhow!("RegSetValueExW BINARY failed: {:?}", status));
    }
    Ok(())
}

pub fn delete_value(hive: Hive, subkey: &str, name: &str) -> Result<()> {
    let wide = to_wide(subkey);
    let mut hkey = HKEY::default();
    let status = unsafe {
        RegOpenKeyExW(
            hive.raw(),
            PCWSTR(wide.as_ptr()),
            Some(0),
            KEY_SET_VALUE,
            &mut hkey,
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    if status != ERROR_SUCCESS {
        return Err(anyhow!("RegOpenKeyExW failed for delete_value: {:?}", status));
    }
    let _owned = OwnedHKey(hkey);
    let name_w = to_wide(name);
    let del = unsafe { RegDeleteValueW(hkey, PCWSTR(name_w.as_ptr())) };
    if del == ERROR_SUCCESS || del == ERROR_FILE_NOT_FOUND {
        Ok(())
    } else {
        Err(anyhow!("RegDeleteValueW failed: {:?}", del))
    }
}

pub fn delete_tree(hive: Hive, subkey: &str) -> Result<()> {
    let wide = to_wide(subkey);
    let status = unsafe { RegDeleteTreeW(hive.raw(), PCWSTR(wide.as_ptr())) };
    if status == ERROR_SUCCESS || status == ERROR_FILE_NOT_FOUND {
        Ok(())
    } else {
        Err(anyhow!("RegDeleteTreeW failed for {}: {:?}", subkey, status))
    }
}

pub fn enum_subkeys(hive: Hive, subkey: &str) -> Vec<String> {
    let Ok(Some(key)) = open_key_read(hive, subkey) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut idx = 0u32;
    loop {
        let mut buf = [0u16; 260];
        let mut len = buf.len() as u32;
        let status = unsafe {
            RegEnumKeyExW(
                key.0,
                idx,
                Some(PWSTR(buf.as_mut_ptr())),
                &mut len,
                None,
                None,
                None,
                None,
            )
        };
        if status != ERROR_SUCCESS {
            break;
        }
        out.push(String::from_utf16_lossy(&buf[..len as usize]));
        idx += 1;
    }
    out
}

pub fn enum_string_values(hive: Hive, subkey: &str) -> Vec<(String, String)> {
    let Ok(Some(key)) = open_key_read(hive, subkey) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut idx = 0u32;
    loop {
        let mut name_buf = [0u16; 260];
        let mut name_len = name_buf.len() as u32;
        let mut data_buf = [0u8; 2048];
        let mut data_len = data_buf.len() as u32;
        let mut kind = 0u32;
        let status = unsafe {
            RegEnumValueW(
                key.0,
                idx,
                Some(PWSTR(name_buf.as_mut_ptr())),
                &mut name_len,
                None,
                Some(&mut kind),
                Some(data_buf.as_mut_ptr()),
                Some(&mut data_len),
            )
        };
        if status != ERROR_SUCCESS {
            break;
        }
        let name = String::from_utf16_lossy(&name_buf[..name_len as usize]);
        if kind == REG_SZ.0 || kind == 2 {
            let u16s: Vec<u16> = data_buf[..data_len as usize]
                .chunks_exact(2)
                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                .collect();
            out.push((name, from_wide_slice(&u16s)));
        }
        idx += 1;
    }
    out
}

pub fn broadcast_setting_change(area: &str) {
    // Always broadcast on a detached thread so SendMessageTimeoutW(HWND_BROADCAST)
    // NEVER blocks or hitches the GPUI main render loop!
    let area_owned = area.to_string();
    std::thread::spawn(move || {
        let wide = to_wide(&area_owned);
        unsafe {
            let mut _res = 0usize;
            let _ = SendMessageTimeoutW(
                HWND_BROADCAST,
                WM_SETTINGCHANGE,
                WPARAM(0),
                LPARAM(wide.as_ptr() as isize),
                SMTO_ABORTIFHUNG,
                400,
                Some(&mut _res),
            );
        }
    });
}

pub fn require_ok<T>(r: Result<T>, ctx: &str) -> Result<T> {
    r.with_context(|| ctx.to_string())
}
