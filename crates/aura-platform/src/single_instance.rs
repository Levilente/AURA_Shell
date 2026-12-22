//! Single-instance guard: one shell host per user session.

use windows::core::PCWSTR;
use windows::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE};
use windows::Win32::System::Threading::CreateMutexW;

use crate::{wide, PlatformError};

/// A named kernel mutex held for the life of the process.
/// The handle closes when this value is dropped.
pub struct SingleInstance {
    handle: HANDLE,
}

impl SingleInstance {
    /// Returns `Ok(None)` when another process already holds the mutex.
    pub fn acquire(name: &str) -> Result<Option<Self>, PlatformError> {
        let wname = wide(name);
        let handle = unsafe { CreateMutexW(None, false, PCWSTR(wname.as_ptr())) }
            .map_err(|err| PlatformError::new("CreateMutexW", err.code().0 as u32))?;

        let last = unsafe { GetLastError() };
        if last == ERROR_ALREADY_EXISTS {
            unsafe {
                let _ = CloseHandle(handle);
            }
            return Ok(None);
        }
        Ok(Some(Self { handle }))
    }
}

impl Drop for SingleInstance {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.handle);
        }
    }
}
