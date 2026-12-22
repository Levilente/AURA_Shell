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
| `aura-ui` | design system, renderer, animation, text, Home layout | M2 / M3 |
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

## UI framework decision (M0/M2)

Decision: AURA uses its own renderer on wgpu (DX12 on Windows) in `crates/aura-ui`. Slint and iced are not used.

Reasons:

- The AURA Glass system needs direct control of backdrop blur taps, shadow, tint and per-profile effect budgets in one shader pass. A general UI toolkit would need custom hooks for each material.
- One renderer owns DPI scaling, animation timing and event-driven redraws (no frames when idle).
- Measured on the dev PC (Intel UHD Graphics, DX12, 1920x1080, Balanced): 129.4 fps, avg 7.73 ms, p95 15.19 ms with two glass layers and 8 blur taps.
- Cost: text layout, real controls and accessibility controls must be built in `aura-ui` in later milestones. Contrast checks and the reduced-transparency switch are in place now.

Surface visual check passed (user report 2026-12-22). Still to check: Surface Pro 6 benchmark (`aura-shell.exe --bench 5`).

## UI layer (M3)

- `aura-ui::ui`: draw list of rounded shapes and text items in logical pixels.
- `aura-ui::text`: Segoe UI loading (`C:/Windows/Fonts/segoeui.ttf`, fallback Arial) and glyph rasterization with `fontdue`.
- `aura-ui::renderer`: second render stage in the same pass. `ui.wgsl` draws rounded shapes (SDF corners, alpha blend) and text quads from an R8 glyph atlas (1024x1024, shelf packed, uploaded per glyph).
- `aura-ui::home`: pure layout function. Inputs: theme, apps, drawer state, query, clock, date, battery. Output: shapes, text and hit areas.
- `aura-shell::apps`: app list for M3 = names of Start Menu `.lnk` shortcuts (all users and per user), noise filtered. Icons, launch and UWP/MSIX discovery belong to M5.
- Input in `aura-shell::window`: tap/click hit test in logical pixels, Tab toggles the drawer, Esc closes the drawer or the host window, typed characters filter the app list. Frames render on demand, no idle loop.

## Open decisions (need Surface data)

- [resolved] UI framework: custom wgpu renderer (`crates/aura-ui`).
- How the shell host gets keyboard focus and global hotkeys when it is not the shell.
- How AURA Files shows shell extensions or falls back when a shell extension fails.
- How to show tray icons (many apps expect `Shell_NotifyIcon` to reach the taskbar).
