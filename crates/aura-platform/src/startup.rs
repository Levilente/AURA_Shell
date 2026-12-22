//! Standard Shell Mode startup: launch AURA as a normal app at sign-in.
//!
//! This uses the per-user Run key:
//!   HKCU\Software\Microsoft\Windows\CurrentVersion\Run   value `AURAShell`
//! It needs no admin rights, and it does not touch `Winlogon\Shell` or
//! `explorer.exe`. Explorer still starts at sign-in. Uninstall removes the value.

use std::path::Path;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SAM_FLAGS, REG_SZ,
};

use crate::{wide, PlatformError};

pub const RUN_KEY_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
pub const RUN_VALUE_NAME: &str = "AURAShell";
/// Flag added to the Run command. The host logs that it came from sign-in.
pub const STARTUP_ARG: &str = "--startup";

struct Key(HKEY);

impl Drop for Key {
    fn drop(&mut self) {
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

fn open_run_key(sam: REG_SAM_FLAGS) -> Result<Option<Key>, PlatformError> {
    let sub = wide(RUN_KEY_PATH);
    let mut hkey = HKEY::default();
    let rc = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, PCWSTR(sub.as_ptr()), None, sam, &mut hkey) };
    if rc == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if rc != ERROR_SUCCESS {
        return Err(PlatformError::new("RegOpenKeyExW", rc.0));
    }
    Ok(Some(Key(hkey)))
}

/// The Run command for an exe path, for example `"C:\AURA\aura-shell.exe" --startup`.
pub fn startup_command(exe: &Path) -> String {
    format!("\"{}\" {}", exe.display(), STARTUP_ARG)
}

/// Add or replace the `AURAShell` value in the current user's Run key.
/// Returns the command line that was written.
pub fn install(exe: &Path) -> Result<String, PlatformError> {
    let command = startup_command(exe);
    let sub = wide(RUN_KEY_PATH);
    let name = wide(RUN_VALUE_NAME);
    let mut hkey = HKEY::default();
    let rc = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(sub.as_ptr()),
            None,
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut hkey,
            None,
        )
    };
    if rc != ERROR_SUCCESS {
        return Err(PlatformError::new("RegCreateKeyExW", rc.0));
    }
    let key = Key(hkey);

    let data: Vec<u16> = command.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes = unsafe {
        std::slice::from_raw_parts(data.as_ptr() as *const u8, std::mem::size_of_val(data.as_slice()))
    };
    let rc = unsafe { RegSetValueExW(key.0, PCWSTR(name.as_ptr()), None, REG_SZ, Some(bytes)) };
    if rc != ERROR_SUCCESS {
        return Err(PlatformError::new("RegSetValueExW", rc.0));
    }
    Ok(command)
}

/// Read the current `AURAShell` Run value. `None` means no entry exists.
pub fn status() -> Result<Option<String>, PlatformError> {
    let Some(key) = open_run_key(KEY_READ)? else {
        return Ok(None);
    };
    let name = wide(RUN_VALUE_NAME);

    let mut size = 0u32;
    let rc = unsafe {
        RegQueryValueExW(
            key.0,
            PCWSTR(name.as_ptr()),
            None,
            None,
            None,
            Some(&mut size),
        )
    };
    if rc == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if rc != ERROR_SUCCESS {
        return Err(PlatformError::new("RegQueryValueExW", rc.0));
    }
    if size == 0 {
        return Ok(Some(String::new()));
    }

    let mut buf = vec![0u8; size as usize];
    let rc = unsafe {
        RegQueryValueExW(
            key.0,
            PCWSTR(name.as_ptr()),
            None,
            None,
            Some(buf.as_mut_ptr()),
            Some(&mut size),
        )
    };
    if rc != ERROR_SUCCESS {
        return Err(PlatformError::new("RegQueryValueExW", rc.0));
    }

    let units: Vec<u16> = buf
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    let end = units.iter().position(|&c| c == 0).unwrap_or(units.len());
    Ok(Some(String::from_utf16_lossy(&units[..end])))
}

/// Remove the `AURAShell` Run value. Returns `true` if a value was removed.
pub fn uninstall() -> Result<bool, PlatformError> {
    let Some(key) = open_run_key(KEY_WRITE)? else {
        return Ok(false);
    };
    let name = wide(RUN_VALUE_NAME);
    let rc = unsafe { RegDeleteValueW(key.0, PCWSTR(name.as_ptr())) };
    if rc == ERROR_FILE_NOT_FOUND {
        return Ok(false);
    }
    if rc != ERROR_SUCCESS {
        return Err(PlatformError::new("RegDeleteValueW", rc.0));
    }
    Ok(true)
}
