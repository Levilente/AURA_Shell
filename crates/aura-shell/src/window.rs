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
use aura_ui::home::{self, AppEntry, HitKind, HomeState};
use aura_ui::profile::PerformanceProfile;
use aura_ui::renderer::{Renderer, RendererInfo, SceneState};
use aura_ui::theme::Theme;
use aura_ui::ui::Frame;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{
    COLORREF, GetLastError, HINSTANCE, HWND, LPARAM, LRESULT, RECT, SYSTEMTIME, WPARAM,
    WIN32_ERROR,
};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::SystemInformation::GetLocalTime;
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
    SM_CYSCREEN, SW_SHOW, WINDOW_EX_STYLE, WM_CHAR, WM_CLOSE, WM_DESTROY, WM_DISPLAYCHANGE,
    WM_DPICHANGED, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_PAINT, WM_SIZE, WM_TIMER,
    WNDCLASSEXW, WS_POPUP, WS_VISIBLE,
};

const CLASS_NAME: &str = "AuraShellHostClass";
const WINDOW_TITLE: &str = "AURA";
const TIMER_SMOKE_TEST: usize = 1;
const TIMER_ANIMATION: usize = 2;
const ANIMATION_FRAME_MS: u32 = 16;
const REVEAL_SECONDS: f32 = 0.45;
const VK_ESCAPE: usize = 0x1B;
const VK_TAB: usize = 0x09;
const VK_LEFT: usize = 0x25;
const VK_RIGHT: usize = 0x27;
/// Horizontal drag distance (logical px) that counts as a page swipe.
const SWIPE_DISTANCE: f32 = 60.0;
/// Max movement (logical px) for a press to count as a tap.
const TAP_SLOP: f32 = 12.0;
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

/// M3 UI state: app list, app drawer, search query, hit areas (logical px).
static UI: OnceLock<Mutex<UiState>> = OnceLock::new();

struct UiState {
    apps: Vec<AppEntry>,
    drawer_open: bool,
    query: String,
    page: usize,
    pages: usize,
    hits: Vec<aura_ui::home::HitArea>,
}

fn ui_cell() -> &'static Mutex<UiState> {
    UI.get_or_init(|| {
        Mutex::new(UiState {
            apps: Vec::new(),
            drawer_open: false,
            query: String::new(),
            page: 0,
            pages: 1,
            hits: Vec::new(),
        })
    })
}

/// Press position (logical px) between WM_LBUTTONDOWN and WM_LBUTTONUP.
static PRESS: OnceLock<Mutex<Option<(f32, f32)>>> = OnceLock::new();

fn press_cell() -> &'static Mutex<Option<(f32, f32)>> {
    PRESS.get_or_init(|| Mutex::new(None))
}

/// Set the app list for the Home grid and App Drawer. Called before `create`.
pub fn set_apps(apps: Vec<AppEntry>) {
    if let Ok(mut ui) = ui_cell().lock() {
        ui.apps = apps;
    }
}

struct GpuState {
    renderer: Renderer,
    theme: Theme,
    profile: PerformanceProfile,
    reduced_transparency: bool,
    scale: f32,
    width: u32,
    height: u32,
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
                        width,
                        height,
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

fn system_strings() -> (String, String, String) {
    unsafe {
        let st: SYSTEMTIME = GetLocalTime();
        let clock = format!("{:02}:{:02}", st.wHour, st.wMinute);
        const DAYS: [&str; 7] = [
            "Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday",
        ];
        const MONTHS: [&str; 12] = [
            "January", "February", "March", "April", "May", "June", "July", "August",
            "September", "October", "November", "December",
        ];
        let day = DAYS.get(st.wDayOfWeek as usize).copied().unwrap_or("");
        let month = MONTHS
            .get(st.wMonth.saturating_sub(1) as usize)
            .copied()
            .unwrap_or("");
        let date = format!("{day}, {} {month}", st.wDay);
        let mut ps = SYSTEM_POWER_STATUS::default();
        let battery = if GetSystemPowerStatus(&mut ps).is_ok() {
            if ps.BatteryLifePercent == 255 {
                "Unknown".to_string()
            } else if ps.ACLineStatus == 1 {
                format!("{}% (AC)", ps.BatteryLifePercent)
            } else {
                format!("{}%", ps.BatteryLifePercent)
            }
        } else {
            "Unknown".to_string()
        };
        (clock, date, battery)
    }
}

/// Build the Home frame from the current UI state and store its hit areas.
fn build_frame(state: &GpuState) -> Frame {
    let (clock, date, battery) = system_strings();
    let scale = state.scale.max(0.5);
    let logical_w = state.width as f32 / scale;
    let logical_h = state.height as f32 / scale;
    let mut frame = Frame::default();
    if let Ok(mut ui) = ui_cell().lock() {
        let hits = {
            let home_state = HomeState {
                theme: &state.theme,
                apps: &ui.apps,
                drawer_open: ui.drawer_open,
                query: &ui.query,
                page: ui.page,
                clock: &clock,
                date: &date,
                battery: &battery,
            };
            home::build(&mut frame, &home_state, logical_w, logical_h)
        };
        let pages = hits
            .iter()
            .filter_map(|h| match h.kind {
                HitKind::Page(p) => Some(p + 1),
                _ => None,
            })
            .max()
            .unwrap_or(1);
        ui.pages = pages;
        ui.hits = hits;
    }
    frame
}

fn render_locked(state: &mut GpuState) -> bool {
    let frame = build_frame(state);
    let scene = SceneState {
        theme: &state.theme,
        profile: state.profile,
        time: state.started.elapsed().as_secs_f32(),
        reveal: state.reveal.value(),
        reduced_transparency: state.reduced_transparency,
        scale: state.scale,
        frame: Some(&frame),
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
        let frame = build_frame(state);
        let scene = SceneState {
            theme: &state.theme,
            profile: state.profile,
            time: start.elapsed().as_secs_f32(),
            reveal: 1.0,
            reduced_transparency: state.reduced_transparency,
            scale: state.scale,
            frame: Some(&frame),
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
            if wparam.0 == VK_ESCAPE {
                if close_drawer_if_open() {
                    render_now();
                    LRESULT(0)
                } else if EXIT_ON_ESCAPE.load(Ordering::Relaxed) {
                    tracing::info!(target: "window", "Esc pressed; closing host window");
                    let _ = DestroyWindow(hwnd);
                    LRESULT(0)
                } else {
                    DefWindowProcW(hwnd, msg, wparam, lparam)
                }
            } else if wparam.0 == VK_TAB {
                if toggle_drawer() {
                    render_now();
                }
                LRESULT(0)
            } else if wparam.0 == VK_LEFT || wparam.0 == VK_RIGHT {
                let step = if wparam.0 == VK_RIGHT { 1 } else { -1 };
                if change_page(step) {
                    render_now();
                }
                LRESULT(0)
            } else {
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
        }
        WM_CHAR => {
            if edit_query(wparam.0 as u32) {
                render_now();
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let px = (lparam.0 & 0xFFFF) as u16 as i16 as f32;
            let py = ((lparam.0 >> 16) & 0xFFFF) as u16 as i16 as f32;
            let scale = current_scale(hwnd).max(0.5);
            if let Ok(mut press) = press_cell().lock() {
                *press = Some((px / scale, py / scale));
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let px = (lparam.0 & 0xFFFF) as u16 as i16 as f32;
            let py = ((lparam.0 >> 16) & 0xFFFF) as u16 as i16 as f32;
            let scale = current_scale(hwnd).max(0.5);
            let x = px / scale;
            let y = py / scale;
            let start = press_cell().lock().ok().and_then(|mut p| p.take());
            if let Some((sx, sy)) = start {
                let dx = x - sx;
                let dy = y - sy;
                if dx.abs() >= SWIPE_DISTANCE && dx.abs() > dy.abs() {
                    // Swipe left = next page, swipe right = previous page.
                    let step = if dx < 0.0 { 1 } else { -1 };
                    if change_page(step) {
                        render_now();
                    }
                } else if dx.abs() <= TAP_SLOP && dy.abs() <= TAP_SLOP && handle_click(x, y) {
                    render_now();
                }
            }
            LRESULT(0)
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
                        state.width = width;
                        state.height = height;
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

fn current_scale(hwnd: HWND) -> f32 {
    if let Ok(guard) = gpu_cell().lock() {
        if let Some(state) = guard.as_ref() {
            return state.scale;
        }
    }
    unsafe {
        let dpi = GetDpiForWindow(hwnd);
        if dpi == 0 {
            1.0
        } else {
            dpi as f32 / 96.0
        }
    }
}

fn toggle_drawer() -> bool {
    if let Ok(mut ui) = ui_cell().lock() {
        ui.drawer_open = !ui.drawer_open;
        ui.page = 0;
        if !ui.drawer_open {
            ui.query.clear();
        }
        tracing::info!(target: "home", drawer_open = ui.drawer_open, "app drawer toggled");
        return true;
    }
    false
}

fn close_drawer_if_open() -> bool {
    if let Ok(mut ui) = ui_cell().lock() {
        if ui.drawer_open {
            ui.drawer_open = false;
            ui.query.clear();
            ui.page = 0;
            tracing::info!(target: "home", "app drawer closed");
            return true;
        }
    }
    false
}

fn change_page(step: i32) -> bool {
    if let Ok(mut ui) = ui_cell().lock() {
        let pages = ui.pages.max(1) as i32;
        let next = (ui.page as i32 + step).clamp(0, pages - 1) as usize;
        if next != ui.page {
            ui.page = next;
            tracing::info!(target: "home", page = next + 1, pages, "page changed");
            return true;
        }
    }
    false
}

fn edit_query(ch: u32) -> bool {
    if let Ok(mut ui) = ui_cell().lock() {
        if !ui.drawer_open {
            return false;
        }
        match ch {
            8 => {
                ui.query.pop();
                ui.page = 0;
                true
            }
            32..=126 => {
                if ui.query.chars().count() < 24 {
                    if let Some(c) = char::from_u32(ch) {
                        ui.query.push(c);
                    }
                }
                ui.page = 0;
                true
            }
            _ => false,
        }
    } else {
        false
    }
}

fn log_app_click(apps: &[AppEntry], index: usize) {
    if let Some(app) = apps.get(index) {
        tracing::info!(
            target: "home",
            app = %app.name,
            "app tile tapped; launch arrives in M5"
        );
    }
}

/// Handle a tap/click in logical pixel coordinates. Returns true when the UI
/// state changed and the frame must be redrawn.
fn handle_click(x: f32, y: f32) -> bool {
    let Ok(mut ui) = ui_cell().lock() else {
        return false;
    };
    let mut clicked: Option<HitKind> = None;
    for hit in ui.hits.iter().rev() {
        if hit.contains(x, y) {
            clicked = Some(hit.kind);
            break;
        }
    }
    if ui.drawer_open {
        match clicked {
            Some(HitKind::ToggleDrawer) => {
                ui.drawer_open = false;
                ui.query.clear();
                tracing::info!(target: "home", "app drawer closed");
                true
            }
            Some(HitKind::App(index)) => {
                log_app_click(&ui.apps, index);
                false
            }
            Some(HitKind::Page(p)) => {
                if ui.page != p {
                    ui.page = p;
                    true
                } else {
                    false
                }
            }
            Some(HitKind::DrawerPanel) | Some(HitKind::SearchBox) => false,
            None => {
                ui.drawer_open = false;
                ui.query.clear();
                ui.page = 0;
                tracing::info!(target: "home", "app drawer closed by outside tap");
                true
            }
        }
    } else {
        match clicked {
            Some(HitKind::ToggleDrawer) => {
                ui.drawer_open = true;
                ui.page = 0;
                tracing::info!(target: "home", "app drawer opened");
                true
            }
            Some(HitKind::Page(p)) => {
                if ui.page != p {
                    ui.page = p;
                    true
                } else {
                    false
                }
            }
            Some(HitKind::App(index)) => {
                log_app_click(&ui.apps, index);
                false
            }
            _ => false,
        }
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
