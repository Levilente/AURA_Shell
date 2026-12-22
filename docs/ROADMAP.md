# Roadmap

Milestones follow the masterplan. A milestone starts only when the one before it passes.

| Milestone | Scope | Status |
|---|---|---|
| M0 | Feasibility audit, prototypes, docs | In progress |
| M1 | Rust shell host, config, logging, Standard Shell startup | In progress (dev build green; Surface check open) |
| M2 | Visual engine, materials, animation, DPI, profiles | Not started |
| M3 | Home, app grid, dock, app drawer | Not started |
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
- [ ] Test touch, pen, rotation on device
- [ ] Shell replacement tests in a test account (needs restore script first)
- [ ] UI framework benchmark on both machines
- [x] Masterplan revision: M5A navigation and presentation layer added to docs
- [ ] M0 exit review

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
