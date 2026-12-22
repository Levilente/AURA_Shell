# M0 Exit Review

Date: 2026-12-22. Scope: feasibility audit, docs, probes, scripts, UI framework decision.

## Done (evidence)

| Item | Evidence |
|---|---|
| OS edition and build (dev PC) | Windows 11 Pro 10.0.26300, 64-bit. Shell Launcher not available on Pro. `docs/M0_AUDIT.md` |
| Shell replacement path | Only `HKLM\...\Winlogon\Shell` on Pro. No shell value changed. `docs/WINDOWS_COMPATIBILITY.md` |
| Rust toolchain + Win32 prototype | `prototypes/aura-probe` builds and runs; window list and event trace recorded. |
| Surface Pro 6 touch/pen/tablet metrics | `SM_DIGITIZER = 0xc5`, 10 touch points, pen present, `SM_TABLETPC = 1`. `docs/M0_AUDIT.md` |
| Type Cover signal | `SM_CONVERTIBLESLATEMODE` 1 attached / 0 detached; PnP signature `VID_045E&PID_09C0` (10 HID + 1 USB node). `docs/TYPE_COVER_DETECTION.md` |
| Window tracking prototype | `EnumWindows` + `SetWinEventHook` finds real windows; bursts need filter + debounce. `docs/ARCHITECTURE.md` |
| Architecture docs | `docs/ARCHITECTURE.md`, `docs/SURFACE_PRO_6_PROFILE.md`, `docs/TABLET_NAVIGATION_AND_BACK_COMPATIBILITY.md`, `docs/APP_PRESENTATION_COMPATIBILITY.md` |
| UI framework benchmark (dev PC) | Custom wgpu renderer chosen. Dev PC: 129.4 fps, avg 7.73 ms, p95 15.19 ms at 1920x1080 Balanced. `docs/PERFORMANCE_BUDGET.md`, `docs/ARCHITECTURE.md` |
| Shell backup and restore scripts | `scripts/shell_backup.ps1 -DryRun` read `explorer.exe` / 1; `scripts/shell_restore.ps1 -SelfTest` round trip passed on a scratch HKCU key and removed it. `docs/SHELL_RECOVERY.md` |
| Surface Pro 6 M1 host check | `aura-shell --smoke-test 3` on the Surface: window 2736x1824, exit 0, startup entry round trip, entry removed. `docs/SURFACE_PRO_6_PROFILE.md` |

## Open items that need the Surface Pro 6 (only the device can close these)

1. Touch, pen, and rotation tests (steps in `docs/TEST_PLAN.md`, "M0 close-out on the Surface Pro 6").
2. Shell switch + restore test in a separate test user account. Scripts are ready and self-tested on the dev PC; the real HKLM switch is not done.
3. UI framework benchmark on the Surface: run `aura-shell.exe --bench 5` and copy the result line into `docs/PERFORMANCE_BUDGET.md`.
4. M0 exit sign-off after items 1-3.

## Decision for M1/M2

M1 (shell host, config, logging, Standard Shell Mode startup) and the first M2 slice (visual engine, design system, profiles) are built on the dev PC in Standard Shell Mode next to `explorer.exe`. No shell registry value was changed anywhere.
