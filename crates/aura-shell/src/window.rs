//! Fullscreen host window for the AURA shell (M1 + M2).
//!
//! Real top-level window covering the primary monitor. It is a normal
//! application window (no shell registration, no topmost style), so Explorer
//! and other apps stay reachable as the fallback.
//!
//! M2: frames are drawn by the wgpu glass renderer in `aura-ui`. If GPU init
//! fails, the window falls back to the M1 GDI paint path. The reveal animation
//! runs on a 16 ms timer only while it is active, so an idle host draws no
//! frames.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use aura_ui::animation::{Easing, Tween};
use aura_ui::profile::PerformanceProfile;
use aura_ui::renderer::{Renderer, RendererInfo, SceneState};
use aura_ui::theme::Theme;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{
    COLORREF, GetLastError, HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM, WIN32_ERROR,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint, FillRect, InvalidateRect,
    SetBkMode, SetTextColor, DT_LEFT, DT_NOPREFIX, DT_SINGLELINE, DT_TOP, HBRUSH, HDC, HGDIOBJ,
    PAINTSTRUCT, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect, GetMessageW,
    GetSystemMetrics, KillTimer, LoadCursorW, PostQuitMessage, RegisterClassExW, SetTimer,
    ShowWindow, TranslateMessage, CS_HREDRAW, CS_VREDRAW, IDC_ARROW, MSG, SM_CXSCREEN,
    SM_CYSCREEN, SW_SHOW, WINDOW_EX_STYLE, WM_CLOSE, WM_DESTROY, WM_DISPLAYCHANGE, WM_DPICHANGED,
    WM_KEYDOWN, WM_PAINT, WM_SIZE, WM_TIMER, WNDCLASSEXW, WS_POPUP, WS_VISIBLE,
};

const CLASS_NAME: &str = "AuraShellHostClass";
const WINDOW_TITLE: &str = "AURA";
const TIMER_SMOKE_TEST: usize = 1;
const TIMER_ANIMATION: usize = 2;
const ANIMATION_FRAME_MS: u32 = 16;
const REVEAL_SECONDS: f32 = 0.45;
const VK_ESCAPE: usize = 0x1B;
const ERROR_CLASS_ALREADY_EXISTS: u32 = 1410;

// COLORREF is 0x00BBGGRR.
const BG_COLOR: COLORREF = COLORREF(0x00170F0B); // RGB(11, 15, 23)
const FG_COLOR: COLORREF = COLORREF(0x00F2ECE6); // RGB(230, 236, 242)

static PAINT_LINES: OnceLock<Vec<String>> = OnceLock::new();
static CLASS_W: OnceLock<Vec<u16>> = OnceLock::new();
static TITLE_W: OnceLock<Vec<u16>> = OnceLock::new();
static EXIT_ON_ESCAPE: AtomicBool = AtomicBool::new(true);

/// GPU state lives on the UI thread only (created and used inside the message loop).
static GPU: OnceLock<Mutex<Option<GpuState>>> = OnceLock::new();

struct GpuState {
    renderer: Renderer,
    theme: Theme,
    profile: PerformanceProfile,
    reduced_transparency: bool,
    scale: f32,
    reveal: Tween,
    started: Instant,
}

/// Text lines for the GDI fallback. Called before `create`.
pub fn set_paint_lines(lines: Vec<String>) {
    let _ = PAINT_LINES.set(lines);
}

/// Dev and test switch from config. Default is true.
pub fn set_exit_on_escape(enabled: bool) {
    EXIT_ON_ESCAPE.store(enabled, Ordering::Relaxed);
}

/// The host window. Close with `close` or by closing the window.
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
                return Err(windows::core::Error::from_thread());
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

fn gpu_cell() -> &'static Mutex<Option<GpuState>> {
    GPU.get_or_init(|| Mutex::new(None))
}

/// Attach the wgpu renderer to the host window. Returns `false` when GPU init
/// fails; the caller then uses the GDI fallback.
pub fn enable_gpu(
    hwnd: HWND,
    theme: Theme,
    profile: PerformanceProfile,
    reduced_transparency: bool,
    vsync: bool,
) -> bool {
    unsafe {
        let mut rect = RECT::default();
        if GetClientRect(hwnd, &mut rect).is_err() {
            return false;
        }
        let width = (rect.right - rect.left).max(1) as u32;
        let height = (rect.bottom - rect.top).max(1) as u32;
        let mut dpi = GetDpiForWindow(hwnd);
        if dpi == 0 {
            dpi = 96;
        }
        let scale = dpi as f32 / 96.0;

        match Renderer::new(hwnd.0 as isize, width, height, vsync) {
            Ok(renderer) => {
                let info: RendererInfo = renderer.info().clone();
                tracing::info!(
                    target: "render",
                    adapter = %info.adapter_name,
                    backend = %info.backend,
                    format = %info.format,
                    width,
                    height,
                    vsync,
                    scale,
                    profile = profile.name(),
                    "gpu renderer ready"
                );
                let duration = (REVEAL_SECONDS * profile.budget().animation_scale).max(0.05);
                let reveal = Tween::new(0.0, 1.0, duration, Easing::EaseOutCubic);
                if let Ok(mut guard) = gpu_cell().lock() {
                    *guard = Some(GpuState {
                        renderer,
                        theme,
                        profile,
                        reduced_transparency,
                        scale,
                        reveal,
                        started: Instant::now(),
                    });
                }
                true
            }
            Err(err) => {
                tracing::warn!(target: "render", error = %err, "gpu renderer init failed");
                false
            }
        }
    }
}

/// Start the reveal animation timer. The timer stops itself when the animation ends.
pub fn start_reveal_timer(hwnd: HWND) {
    unsafe {
        let timer = SetTimer(Some(hwnd), TIMER_ANIMATION, ANIMATION_FRAME_MS, None);
        tracing::info!(target: "window", timer, frame_ms = ANIMATION_FRAME_MS, "reveal animation timer set");
    }
}

pub fn close(hwnd: HWND) {
    unsafe {
        let _ = DestroyWindow(hwnd);
    }
}

/// Run the message loop until the window closes. `smoke_test_seconds` sets a
/// timer that closes the window for a self-test.
pub fn run_message_loop(hwnd: HWND, smoke_test_seconds: Option<u64>) -> i32 {
    unsafe {
        if let Some(seconds) = smoke_test_seconds {
            let timer = SetTimer(Some(hwnd), TIMER_SMOKE_TEST, (seconds * 1000) as u32, None);
            tracing::info!(target: "window", seconds, timer, "smoke-test timer set");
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

fn render_locked(state: &mut GpuState) -> bool {
    let scene = SceneState {
        theme: &state.theme,
        profile: state.profile,
        time: state.started.elapsed().as_secs_f32(),
        reveal: state.reveal.value(),
        reduced_transparency: state.reduced_transparency,
        scale: state.scale,
    };
    match state.renderer.render(&scene) {
        Ok(_) => true,
        Err(err) => {
            tracing::warn!(target: "render", error = %err, "frame skipped");
            false
        }
    }
}

fn render_now() -> bool {
    let Ok(mut guard) = gpu_cell().lock() else {
        return false;
    };
    let Some(state) = guard.as_mut() else {
        return false;
    };
    render_locked(state)
}

/// Advance the reveal animation one frame and render it. Returns true while
/// more frames are needed.
fn tick_animation() -> bool {
    let Ok(mut guard) = gpu_cell().lock() else {
        return false;
    };
    let Some(state) = guard.as_mut() else {
        return false;
    };
    state.reveal.tick(ANIMATION_FRAME_MS as f32 / 1000.0);
    let _ = render_locked(state);
    state.reveal.is_running()
}

#[derive(Debug, Clone, Copy)]
pub struct BenchStats {
    pub frames: u64,
    pub seconds: f32,
    pub avg_frame_ms: f32,
    pub p95_frame_ms: f32,
    pub max_frame_ms: f32,
    pub fps: f32,
}

/// Render frames in a tight loop for `seconds` and measure frame times.
/// Call after `enable_gpu(..., vsync = false)`.
pub fn run_benchmark(seconds: u64) -> Option<BenchStats> {
    let start = Instant::now();
    let limit = seconds as f32;
    let mut samples: Vec<f32> = Vec::new();

    while start.elapsed().as_secs_f32() < limit {
        let frame_start = Instant::now();
        let Ok(mut guard) = gpu_cell().lock() else {
            break;
        };
        let Some(state) = guard.as_mut() else {
            return None;
        };
        let scene = SceneState {
            theme: &state.theme,
            profile: state.profile,
            time: start.elapsed().as_secs_f32(),
            reveal: 1.0,
            reduced_transparency: state.reduced_transparency,
            scale: state.scale,
        };
        let presented = match state.renderer.render(&scene) {
            Ok(presented) => presented,
            Err(_) => break,
        };
        drop(guard);
        if presented {
            samples.push(frame_start.elapsed().as_secs_f32() * 1000.0);
        }
    }

    if samples.is_empty() {
        return None;
    }
    let total = start.elapsed().as_secs_f32().max(0.001);
    let frames = samples.len() as u64;
    let avg = samples.iter().sum::<f32>() / frames as f32;
    let max = samples.iter().copied().fold(0.0f32, f32::max);
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let p95_index = (((frames as f32 - 1.0) * 0.95).round() as usize).min(samples.len() - 1);
    Some(BenchStats {
        frames,
        seconds: total,
        avg_frame_ms: avg,
        p95_frame_ms: samples[p95_index],
        max_frame_ms: max,
        fps: frames as f32 / total,
    })
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            let rendered = render_now();
            if !rendered {
                paint_gdi(hwnd, hdc);
            }
            let _ = EndPaint(hwnd, &ps);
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
            } else if wparam.0 == TIMER_ANIMATION && !tick_animation() {
                let _ = KillTimer(Some(hwnd), TIMER_ANIMATION);
                tracing::info!(target: "window", "reveal animation finished; render timer stopped");
            }
            LRESULT(0)
        }
        WM_SIZE => {
            let width = (lparam.0 & 0xFFFF) as u32;
            let height = ((lparam.0 >> 16) & 0xFFFF) as u32;
            if width > 0 && height > 0 {
                if let Ok(mut guard) = gpu_cell().lock() {
                    if let Some(state) = guard.as_mut() {
                        state.renderer.resize(width, height);
                        let _ = render_locked(state);
                    }
                }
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

/// M1 GDI fallback: solid background plus status text.
unsafe fn paint_gdi(hwnd: HWND, hdc: HDC) {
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
}

fn wide_static(cell: &'static OnceLock<Vec<u16>>, text: &str) -> &'static Vec<u16> {
    cell.get_or_init(|| text.encode_utf16().chain(std::iter::once(0)).collect())
}
