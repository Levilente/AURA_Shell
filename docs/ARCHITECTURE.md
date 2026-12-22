# AURA Architecture

Status: draft for M0. It will change when the Surface tests give real data.

## Shape

AURA is one Rust process tree, not a pile of services:

```text
aura-shell.exe
  Mode Manager          Tablet UI | Desktop UI | transition | input monitor
  UI & Rendering        design system, glass renderer, animation, DPI
  Navigation            gestures, app switcher, search, dock / taskbar
  Apps & Windows        discovery, launch, HWND tracker, layout, focus
  System UI             notifications, quick settings, status, settings
  AURA Files            file operations, navigation, preview, shell bridge
  Platform              windows-rs, WinRT, shell APIs, power, input, watchdog
```

## Rules from the masterplan

- Real application windows only. No screenshots of windows, no fake app content.
- One environment, two interfaces. A mode switch keeps running apps and state.
- Event-driven. No polling loops and no extra background services.
- Every shell registry change is backed up and must have a tested restore.

## Crates (planned)

| Crate | Job | Milestone |
|---|---|---|
| `aura-shell` | shell host, window, lifecycle | M1 |
| `aura-platform` | thin safe wrappers over Win32 and WinRT | M1 |
| `aura-windows` | HWND tracker, focus, layout | M5 |
| `aura-config` | versioned config + migration | M1 |
| `aura-ui` | design system, renderer, animation | M2 |
| `aura-input` | gesture engine, arbitration, edge Back | M4 / M5A |
| `aura-present` | launch presentation and per-app profiles | M5A |
| `aura-files` | file manager core | M9 |

M0 has only `prototypes/aura-probe`. It gives evidence for the tracker design.

M1 adds the workspace at the repo root with three crates under `crates/`: `aura-config` (versioned config and migration), `aura-platform` (Win32 wrappers: DPI, single instance, per-user startup entry), and `aura-shell` (host window, logging, crash diagnostics, lifecycle). All M1 code runs in Standard Shell Mode next to `explorer.exe`. No shell registry value is changed.

## Window tracker design (from M0 evidence)

The probe showed two things:

1. `EnumWindows` + `SetWinEventHook` finds and follows real windows.
2. Events arrive in bursts from hidden helper windows, with no title.

So the tracker has two stages:

1. **Filter**: top-level, visible, has a title, not a tool window, not owned by AURA. Keep the process ID and class.
2. **Coalesce**: group events per window over a short window (about 100 ms). Drop windows that are gone before the timer fires. Publish one "window opened / closed / focused" event per real change.

## Tablet navigation and presentation layer (M5A)

Tablet UI adds four parts on top of the core shell (see `TABLET_NAVIGATION_AND_BACK_COMPATIBILITY.md` and `APP_PRESENTATION_COMPATIBILITY.md`):

- **Presentation controller**: maximizes the real HWND for Tablet UI launch and hides AURA chrome. It never restyles an app. It skips games, full screen, remote desktop, and apps that refuse resize, and logs why.
- **Gesture pill**: a narrow bottom activation zone plus a small drawn pill. It stays over apps and is not a large strip.
- **Edge Back**: left and right edge swipes with preview, cancel, and commit threshold.
- **Gesture arbitration**: one service decides who owns a touch, by priority: secure desktop, system dialogs and full screen apps, pen and app pointer capture, app profiles, then AURA edges. Back routes only through a capability profile (`NativeBack`, `VerifiedAdapter`, `UserConfigured`, `NoSafeBack`). Never send Escape or Alt+Left blindly.

The tracker from M0 is the base for this layer: presentation changes and Back profiles key on the foreground HWND and process.

## Open decisions (need Surface data)

- UI framework: Slint with wgpu, iced, or a custom wgpu renderer. Decide by benchmark.
- How the shell host gets keyboard focus and global hotkeys when it is not the shell.
- How AURA Files shows shell extensions or falls back when a shell extension fails.
- How to show tray icons (many apps expect `Shell_NotifyIcon` to reach the taskbar).
