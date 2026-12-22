//! DPI awareness for the shell host process.

use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};

/// Ask Windows for per-monitor DPI awareness v2.
///
/// Returns `true` when Windows accepted the mode. `false` means the call failed
/// (for example a manifest already set the mode, or the process changed it
/// earlier). The process then keeps its current mode.
pub fn enable_per_monitor_v2() -> bool {
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2).is_ok() }
}
