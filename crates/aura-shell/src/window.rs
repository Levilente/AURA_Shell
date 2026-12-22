//! Fullscreen host window for the AURA shell (M1).
//!
//! This is a real top-level window that covers the primary monitor. It is a
//! normal application window: no shell registration, no topmost style, so
//! Explorer and other apps stay reachable as the fallback.
//! It paints a solid AURA background and status text. M2 replaces this paint
//! code with the visual engine.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{
    COLORREF, GetLastError, HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM, WIN32_ERROR,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint, FillRect, InvalidateRect,
    SetBkMode, SetTextColor, DT_LEFT, DT_NOPREFIX, DT_SINGLELINE, DT_TOP, HBRUSH, HGDIOBJ,
    PAINTSTRUCT, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect, GetMessageW,
    GetSystemMetrics, KillTimer, LoadCursorW, PostQuitMessage, RegisterClassExW, SetTimer,
    ShowWindow, TranslateMessage, CS_HREDRAW, CS_VREDRAW, IDC_ARROW, MSG,
    SM_CXSCREEN, SM_CYSCREEN, SW_SHOW, WINDOW_EX_STYLE, WM_CLOSE, WM_DESTROY, WM_DISPLAYCHANGE,
    WM_DPICHANGED, WM_KEYDOWN, WM_PAINT, WM_TIMER, WNDCLASSEXW, WS_POPUP, WS_VISIBLE,
};

const CLASS_NAME: &str = "AuraShellHostClass";
const WINDOW_TITLE: &str = "AURA";
const TIMER_SMOKE_TEST: usize = 1;
const VK_ESCAPE: usize = 0x1B;
const ERROR_CLASS_ALREADY_EXISTS: u32 = 1410;

// COLORREF is 0x00BBGGRR.
const BG_COLOR: COLORREF = COLORREF(0x00170F0B); // RGB(11, 15, 23)
const FG_COLOR: COLORREF = COLORREF(0x00F2ECE6); // RGB(230, 236, 242)

static PAINT_LINES: OnceLock<Vec<String>> = OnceLock::new();
static CLASS_W: OnceLock<Vec<u16>> = OnceLock::new();
static TITLE_W: OnceLock<Vec<u16>> = OnceLock::new();
static EXIT_ON_ESCAPE: AtomicBool = AtomicBool::new(true);

/// Text lines for the host window. Called before `create`.
pub fn set_paint_lines(lines: Vec<String>) {
    let _ = PAINT_LINES.set(lines);
}

/// Dev and test switch from config. Default is true.
pub fn set_exit_on_escape(enabled: bool) {
    EXIT_ON_ESCAPE.store(enabled, Ordering::Relaxed);
}

/// The host window. Destroy with `DestroyWindow` or by closing the window.
pub struct HostWindow {
    pub hwnd: HWND,
}

/// Register the window class and create the fullscreen host window.
pub fn create() -> Result<HostWindow, windows::core::Error> {
    unsafe {
        let module = GetModuleHandleW(None)?;
        let hinstance = HINSTANCE(module.0);
        let class_ptr = PCWSTR(wide_static(&CLASS_W, CLASS_NAME).as_ptr());
        let title_ptr = PCWSTR(wide_static(&TITLE_W, WINDOW_TITLE).as_ptr());
        let cursor = LoadCursorW(None, IDC_ARROW)?;

        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinstance,
            hCursor: cursor,
            lpszClassName: class_ptr,
            ..Default::default()
        };

        if RegisterClassExW(&wc) == 0 {
            let err = GetLastError();
            if err != WIN32_ERROR(ERROR_CLASS_ALREADY_EXISTS) {
                return Err(windows::core::Error::from_win32());
            }
        }

        let width = GetSystemMetrics(SM_CXSCREEN);
        let height = GetSystemMetrics(SM_CYSCREEN);

        // WS_POPUP fullscreen window, not topmost: Explorer stays reachable.
        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class_ptr,
            title_ptr,
            WS_POPUP | WS_VISIBLE,
            0,
            0,
            width,
            height,
            None,
            None,
            Some(hinstance),
            None,
        )?;
        let _ = ShowWindow(hwnd, SW_SHOW);

        tracing::info!(
            target: "window",
            hwnd = ?hwnd.0,
            title = WINDOW_TITLE,
            width,
            height,
            topmost = false,
            "host window created"
        );

        Ok(HostWindow { hwnd })
    }
}

/// Run the message loop until the window closes. `smoke_test_seconds` sets a
/// timer that closes the window for a self-test.
pub fn run_message_loop(hwnd: HWND, smoke_test_seconds: Option<u64>) -> i32 {
    unsafe {
        if let Some(seconds) = smoke_test_seconds {
            let timer = SetTimer(
                Some(hwnd),
                TIMER_SMOKE_TEST,
                (seconds * 1000) as u32,
                None,
            );
            tracing::info!(
                target: "window",
                seconds,
                timer = timer,
                "smoke-test timer set"
            );
        }

        let mut msg = MSG::default();
        loop {
            let result = GetMessageW(&mut msg, None, 0, 0);
            if !result.as_bool() {
                break;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        msg.wParam.0 as i32
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_PAINT => {
            paint(hwnd);
            LRESULT(0)
        }
        WM_CLOSE => {
            tracing::info!(target: "window", hwnd = ?hwnd.0, "close requested");
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            tracing::info!(target: "window", "window destroyed; quitting message loop");
            PostQuitMessage(0);
            LRESULT(0)
        }
        WM_KEYDOWN => {
            if wparam.0 == VK_ESCAPE && EXIT_ON_ESCAPE.load(Ordering::Relaxed) {
                tracing::info!(target: "window", "Esc pressed; closing host window");
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            } else {
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
        }
        WM_TIMER => {
            if wparam.0 == TIMER_SMOKE_TEST {
                tracing::info!(target: "window", "smoke-test timer fired; closing host window");
                let _ = KillTimer(Some(hwnd), TIMER_SMOKE_TEST);
                let _ = DestroyWindow(hwnd);
            }
            LRESULT(0)
        }
        WM_DISPLAYCHANGE => {
            let width = lparam.0 & 0xFFFF;
            let height = (lparam.0 >> 16) & 0xFFFF;
            tracing::info!(target: "window", width, height, "display change");
            let _ = InvalidateRect(Some(hwnd), None, true);
            LRESULT(0)
        }
        WM_DPICHANGED => {
            let dpi_x = (wparam.0 & 0xFFFF) as u32;
            let dpi_y = ((wparam.0 >> 16) & 0xFFFF) as u32;
            tracing::info!(target: "window", dpi_x, dpi_y, "dpi change");
            let _ = InvalidateRect(Some(hwnd), None, true);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn paint(hwnd: HWND) {
    let mut ps = PAINTSTRUCT::default();
    let hdc = BeginPaint(hwnd, &mut ps);

    let mut rect = RECT::default();
    if GetClientRect(hwnd, &mut rect).is_ok() {
        let brush: HBRUSH = CreateSolidBrush(BG_COLOR);
        if !brush.0.is_null() {
            let _ = FillRect(hdc, &rect, brush);
            let _ = DeleteObject(HGDIOBJ(brush.0));
        }
    }

    SetBkMode(hdc, TRANSPARENT);
    SetTextColor(hdc, FG_COLOR);

    let lines = PAINT_LINES.get().map(Vec::as_slice).unwrap_or(&[]);
    let mut y = 64i32;
    for line in lines {
        let mut text: Vec<u16> = line.encode_utf16().collect();
        if !text.is_empty() {
            let mut line_rect = RECT {
                left: 64,
                top: y,
                right: (rect.right - 64).max(64),
                bottom: y + 36,
            };
            DrawTextW(
                hdc,
                &mut text,
                &mut line_rect,
                DT_LEFT | DT_TOP | DT_SINGLELINE | DT_NOPREFIX,
            );
        }
        y += 34;
    }
    let _ = EndPaint(hwnd, &ps);
}

fn wide_static(cell: &'static OnceLock<Vec<u16>>, text: &str) -> &'static Vec<u16> {
    cell.get_or_init(|| text.encode_utf16().chain(std::iter::once(0)).collect())
}

