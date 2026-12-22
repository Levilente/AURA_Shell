//! Thin safe wrappers over the Win32 calls used by the AURA shell host.
//!
//! M1 scope: DPI awareness, single-instance mutex, and the per-user
//! Standard Shell Mode startup entry. Nothing here changes the Windows shell.

pub mod dpi;
pub mod single_instance;
pub mod startup;

use std::fmt;

/// A Win32 call failed. `code` is the Win32 error number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlatformError {
    context: &'static str,
    code: u32,
}

impl PlatformError {
    pub fn new(context: &'static str, code: u32) -> Self {
        Self { context, code }
    }

    pub fn code(&self) -> u32 {
        self.code
    }
}

impl fmt::Display for PlatformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} failed (Win32 error {})", self.context, self.code)
    }
}

impl std::error::Error for PlatformError {}

/// UTF-16 with a trailing NUL, for PCWSTR arguments.
pub(crate) fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}
