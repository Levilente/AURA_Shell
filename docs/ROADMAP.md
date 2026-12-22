# Roadmap

Milestones follow the masterplan. A milestone starts only when the one before it passes.

| Milestone | Scope | Status |
|---|---|---|
| M0 | Feasibility audit, prototypes, docs | In progress |
| M1 | Rust shell host, config, logging, Standard Shell startup | In progress (dev build green; Surface check open) |
| M2 | Visual engine, materials, animation, DPI, profiles | In progress (dev build green; Surface visual check passed 2026-12-22; Surface `--bench 5` and exit review open) |
| M3 | Home, app grid, dock, app drawer | In progress (text, Home, app grid, pages with swipe, dock, app drawer, search filter; favorites/folders, real icons and launch open) |
| M4 | Gesture engine | Not started |
| M5 | App discovery, launch, HWND tracker, previews | Not started |
| M5A | Immersive app presentation and Android-style navigation (pill, edge Back, arbitration) | Not started |
| M6 | Multitasking: recent apps, split screen, floating, workspaces | Not started |
| M7 | Desktop UI and mode manager with Type Cover automation | Not started |
| M8 | Notification center, quick settings, search, system status | Not started |
| M9 | AURA Files | Not started |
| M10 | Full Shell Mode, watchdog, recovery, installer | Not started |
| M11 | Surface optimization, accessibility, soak tests | Not started |

## M0 checklist

- [x] Inspect dev OS edition and build
- [x] Check shell registry values (read only)
- [x] Verify Rust toolchain and build a Win32 prototype
- [x] Prototype HWND discovery and tracking
- [x] Capture Surface Pro 6 hardware and Type Cover signals (touch/pen metrics, posture, Type Cover IDs `VID_045E&PID_09C0`)
- [ ] Test touch, pen, rotation on device (steps in docs/TEST_PLAN.md)
- [ ] Shell replacement tests in a test account (backup/restore scripts ready; self-test passed on dev PC; device test open)
- [ ] UI framework benchmark on both machines (framework chosen: custom wgpu renderer; dev PC measured: 129.4 fps at 1080p Balanced; Surface run open)
- [x] Masterplan revision: M5A navigation and presentation layer added to docs
- [ ] M0 exit review (see docs/M0_EXIT.md for the open device items: touch/pen/rotation, test-account shell restore, Surface benchmark)

## M2 checklist

- [x] Glass/material renderer (wgpu DX12 on the real HWND; backdrop blur, rounded glass, rim highlight, soft shadow)
- [x] Blur and shadow system (taps and shadow strength driven by material and profile)
- [x] Animation engine (easings, interruptible tweens, 16 ms timer that stops when idle)
- [x] Themes (dark and light; WCAG contrast tests)
- [x] Scaling and DPI (per-monitor v2; DPI scale in the renderer; resize on WM_SIZE)
- [x] Accessibility foundations (contrast checks, reduced-transparency option in config)
- [x] Performance profiles (High, Balanced, BatterySaver budgets; selectable in config v2)
- [x] Dev PC check: build, 28 tests, GPU smoke test, render benchmark (129.4 fps, 1920x1080, Intel UHD)
- [x] Surface Pro 6 visual check: user report 2026-12-22: "it looks good on the sp6" (wallpaper, glass panel reveal, dock)
- [ ] Surface Pro 6 check: DPI 2.0 layout numbers from the log, `--bench 5` numbers
- [ ] M2 exit review

## M3 checklist

- [x] Text rendering (Segoe UI via fontdue, glyph atlas, wgpu text pipeline; shapes pipeline for rounded UI)
- [x] Home screen: clock and date (local time), battery status (real power API), app grid, page dots
- [x] App grid with real app names from Start Menu shortcuts (128 shortcuts on the dev PC); monogram tiles
- [x] Dock with app tiles inside the soft-acrylic dock
- [x] App drawer: `All apps` button or Tab opens it; tap outside or Esc closes it
- [x] Search filter: typing in the drawer filters apps by name (case-insensitive); Backspace edits
- [x] Tap/keyboard input on the host window (WM_LBUTTONDOWN, WM_KEYDOWN, WM_CHAR), rendered on demand
- [x] Tests: 35 workspace tests (9 config, 24 ui incl. home layout/filter, 2 shell app listing)
- [x] Dev PC check: release GPU smoke test exit 0; `--bench 3` with Home UI (no sample panel): 178.8 fps, avg 5.59 ms, p95 11.57 ms
- [x] App grid pages: swipe left/right (tap-drag), Left/Right arrow keys, or tap a page dot; the App Drawer grid pages the same way
- [x] Retire the M2 sample glass panel from the Home screen (it showed behind the app grid). Glass dock stays; drawer panel uses a solid rounded surface.
- [x] Surface Pro 6 check (first look, screenshot 2026-12-22): clock, date, battery, tile grid, text, dots, dock all drawn correctly; drawer not yet checked on device
- [ ] Favorites and folders (config storage, add/remove, folder open)
- [ ] Real app icons and naming cleanup (M5 discovery gives icons and launch)
- [ ] App launch from a tile (M5)
- [ ] Surface Pro 6 re-check after the sample panel removal: Home look, swipe pages, drawer open/close, search with touch keyboard
- [ ] M3 exit review

## M1 checklist

- [x] Rust shell host (`crates/aura-shell`)
- [x] Fullscreen host window (real top-level window, Standard Shell Mode, not topmost)
- [x] Application lifecycle (single instance, clean shutdown, Esc exit, `--smoke-test`)
- [x] Configuration and migration system (`crates/aura-config`, schema v1, backup before migrate)
- [x] Structured logging (`%LOCALAPPDATA%\AURA\logs\aura-shell.log`, 2 MiB rotation)
- [x] Startup integration in Standard Shell Mode (HKCU Run value `AURAShell`; no admin; no shell registry change)
- [x] Crash handling and diagnostics (panic hook writes `crash-*.log`)
- [x] Dev PC check: build, config unit tests, host smoke test, startup entry round trip
- [x] Surface Pro 6 check: `--smoke-test 3` host window (2736x1824, exit 0), startup entry round trip (entry removed after test). Interactive Esc close and log file on device still to check.
- [ ] M1 exit review

## Working rules

- Keep the build green after every task.
- No registry or shell changes until the restore script is tested.
- No placeholders marked complete. No fake windows.
- Measure and log performance on the Surface.
