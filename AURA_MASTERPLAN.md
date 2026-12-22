# AURA — Rust-native, Touch-first Windows Shell Replacement
## Master Development Plan

**Working title:** Project AURA  
**Primary target device:** Microsoft Surface Pro 6  
**Implementation language:** Rust (stable)  
**Platform:** Windows 10/11, with edition- and version-aware capability detection  
**Product goal:** A complete alternative Windows user experience with a tablet-first interface, a full desktop interface, and seamless switching between the two.

---

# 1. Vision and product definition

AURA is not a launcher, theme, or replacement file manager. It is a modular, Rust-native Windows shell replacement intended to provide a complete touch-first tablet experience while retaining native Windows application compatibility.

The product combines:

- Android-like tablet navigation and home-screen ergonomics.
- Fluid, gesture-driven interactions inspired by modern tablet operating systems.
- A polished translucent/glass visual design.
- Real Windows application execution and window management.
- A full file manager and system-control experience.
- A genuine desktop mode with conventional windows, taskbar/dock, keyboard and mouse workflows.
- A single, reliable mode switch between Tablet UI and Desktop UI.
- Automatic mode switching when the Surface Type Cover is attached or detached, with user-configurable behavior.

The key principle is **one operating environment, two adaptive interfaces**. Tablet Mode and Desktop Mode must share the same application discovery, system integration, files, settings, notifications, and user data. Switching modes must not log the user out, restart Windows, or unnecessarily restart applications.

## Core principles

1. **Touch first, not touch only.** Every primary workflow must be comfortable with fingers, while keyboard, mouse, and pen remain first-class inputs.
2. **Native Windows compatibility.** Existing Win32, UWP, MSIX, and Store applications should continue to run as native Windows processes.
3. **Real multitasking.** Window previews and split-screen layouts must operate on actual application windows, not screenshots or simulated app content.
4. **Two complete modes.** Tablet UI and Desktop UI must each be coherent and fully usable, not one mode being a reduced version of the other.
5. **One-click switching.** A visible, accessible mode control must allow immediate manual switching.
6. **Hardware-aware automation.** Type Cover attach/detach events can trigger automatic mode changes, subject to user preferences.
7. **Recoverability.** AURA must never leave the device without a reliable way to restore the original Windows shell.
8. **Surface-first optimization.** The Surface Pro 6 is the reference device, but the architecture must not be hardcoded to one model.

---

# 2. System architecture

AURA should be divided into independently testable Rust modules. Avoid a monolithic application and avoid unnecessary background services.

```text
AURA Shell Host (Rust)
|
+-- Mode Manager
|   +-- Tablet UI
|   +-- Desktop UI
|   +-- Mode Transition Controller
|   +-- Type Cover / Input Hardware Monitor
|
+-- UI & Rendering
|   +-- Design System
|   +-- Glass / Material Renderer
|   +-- Animation Engine
|   +-- Layout & Scaling
|
+-- Navigation
|   +-- Gesture Engine
|   +-- App Switcher
|   +-- Global Search
|   +-- Dock / Taskbar
|
+-- Application & Window Management
|   +-- Application Discovery
|   +-- Application Launcher
|   +-- HWND Tracker
|   +-- Window Layout Manager
|   +-- Focus / Activation Manager
|
+-- System Experience
|   +-- Notification Center
|   +-- Quick Settings
|   +-- System Status
|   +-- Settings
|   +-- Lock / Power Actions (delegated to Windows)
|
+-- AURA Files
|   +-- File Operations
|   +-- Navigation & Search
|   +-- Preview & Metadata
|   +-- Windows Shell Integration
|
+-- Platform Integration
    +-- windows-rs / Win32
    +-- WinRT / Windows App SDK where appropriate
    +-- Shell APIs
    +-- Display & Orientation
    +-- Battery / Power
    +-- Input Devices
    +-- Recovery & Watchdog
```

## Recommended technology choices

| Area | Candidate technology | Notes |
|---|---|---|
| Core | Rust stable | Primary implementation language |
| Windows APIs | `windows-rs` | Win32, COM, WinRT bindings |
| UI framework | Slint or a custom renderer | Must be benchmarked on the target GPU |
| GPU rendering | wgpu and/or Windows composition APIs | Choose based on measured performance and integration needs |
| Window management | Win32 HWND APIs | Required for real external application windows |
| Configuration | TOML or JSON | Versioned schema and safe migration |
| Local database | SQLite | Recent items, layouts, preferences, metadata |
| Logging | `tracing` | Structured logs and diagnostics |
| Installer | Windows-native installer | Must support rollback and clean uninstall |

The UI framework decision is an **M0 benchmark task**, not a foregone conclusion. Test text rendering, accessibility, touch input, animation smoothness, GPU use, memory use, DPI scaling, and Windows integration before locking it in.

---

# 3. Tablet UI — AURA Home

The default touch-first experience should feel like a modern tablet operating system.

## Home screen

- Full-screen home screen.
- Adaptive layouts for portrait and landscape.
- Support for the Surface Pro 6 3:2 display and other aspect ratios.
- Configurable icon grid and icon sizes.
- Multiple home-screen pages.
- Wallpaper support, including static and carefully optimized animated options.
- App folders.
- Drag-and-drop icon organization.
- Resizable widgets.
- Favorites and recent applications.
- Context menus designed for touch.
- Optional home-screen search field.
- Smooth, interruptible transitions.

## Floating Dock

- Persistent or auto-hiding bottom dock.
- Favorites and running applications.
- Running-app indicators.
- Touch-friendly hit targets.
- Drag-and-drop app launching.
- Optional recent-app section.
- Configurable size, position, and visibility.
- Keyboard and mouse interaction in Desktop UI.

## App Drawer

- Full-screen application list.
- Automatic discovery of installed applications.
- Search and alphabetical sorting.
- Categories and favorites.
- Recently used apps.
- Support for Win32, UWP, MSIX, and Store apps where discoverable.
- Hide/unhide controls without uninstalling applications.

## Widgets

Create a documented widget API/SDK after the core shell is stable.

Potential built-in widgets:

- Clock and calendar.
- Weather (optional online provider).
- Battery and device status.
- Storage overview.
- Media controls.
- Recent files.
- Quick notes.

Widgets must be sandboxed as far as practical, resource-limited, and unable to destabilize the shell.

---

# 4. Desktop UI — a complete conventional desktop

Desktop UI is a first-class mode, not merely Tablet UI with a keyboard attached.

## Desktop workspace

- Traditional desktop canvas.
- Desktop shortcuts and folders.
- Resizable, movable, overlapping application windows.
- Conventional title bars and window controls where appropriate.
- Snap layouts and edge snapping.
- Taskbar or configurable dock.
- System tray/status area.
- Start-style application menu or launcher.
- Keyboard-first navigation.
- Right-click context menus.
- Multi-monitor awareness.
- Per-display DPI and scaling support.
- Desktop wallpaper and personalization.
- Alt+Tab-compatible app switching.
- Support for existing Windows keyboard shortcuts.

## Desktop taskbar

- Running application buttons.
- Pinned applications.
- Active-window indication.
- System tray/status icons where integration is supported.
- Clock and date.
- Notification access.
- Quick Settings access.
- Optional auto-hide.
- Configurable alignment, size, and display placement.

## Desktop window management

- Move, resize, minimize, maximize, restore, and close real windows.
- Snap left/right/top/corners.
- User-configurable snap zones.
- Window grouping and saved layouts.
- Multi-monitor placement.
- Focus and activation management.
- Correct z-order behavior.
- Respect application-owned dialogs and modal windows.
- Avoid stealing focus unexpectedly.
- Preserve normal Windows behavior for elevated and protected windows.

AURA must not pretend it can control every application identically. Some applications impose restrictions on resizing, fullscreen behavior, multiple windows, or activation. Maintain a compatibility matrix and provide graceful fallbacks.

---

# 5. Unified Tablet/Desktop Mode Manager

This is a central product feature.

AURA must provide a **single, obvious mode switch** that changes the active interface between Tablet UI and Desktop UI.

## Manual mode switch

Provide a prominent toggle in Quick Settings and AURA Settings:

- `Tablet UI`
- `Desktop UI`

The switch should also be accessible through an optional keyboard shortcut and a command/API for automation.

The transition must:

- Preserve running applications.
- Preserve window state and open documents.
- Avoid logging out or restarting Windows.
- Avoid restarting the shell process where possible.
- Save the current mode's layout and restore the target mode's layout.
- Reconfigure navigation, dock/taskbar, window chrome, spacing, and interaction affordances.
- Animate the transition without blocking input for an excessive period.
- Be reversible at any time.

The mode switch changes AURA's presentation and interaction model. It must not arbitrarily change Windows display resolution, power settings, or application compatibility settings.

## Mode-specific behavior

| Feature | Tablet UI | Desktop UI |
|---|---|---|
| Primary navigation | Gestures and touch | Pointer, keyboard, touch |
| Home | Full-screen home screen | Desktop workspace |
| App launcher | Full-screen app drawer | Start-style menu / launcher |
| App navigation | Recent Apps cards | Taskbar and Alt+Tab |
| App windows | Tablet-friendly layouts | Conventional resizable windows |
| Multitasking | Split screen and floating windows | Overlapping windows and snap layouts |
| Dock | Floating touch dock | Taskbar / desktop dock |
| Context menus | Large touch targets | Conventional compact menus |
| File manager | Full-screen touch layout | Resizable desktop window |
| Settings | Touch-first panels | Resizable settings window |
| Gestures | Full navigation gesture set | Optional gestures; no interference with desktop work |

## Automatic Type Cover detection

AURA should detect Type Cover attachment and detachment using the most reliable supported Windows device/input signals available on the target Surface Pro 6.

Do not assume there is one universal, stable API that reports every keyboard attachment state on every Windows edition and device. M0 must investigate and test the available signals on the actual Surface hardware.

Potential signals to evaluate:

- Windows device and input-device notifications.
- Keyboard device arrival/removal events.
- Relevant HID and PnP device state.
- Convertible/tablet posture signals exposed by Windows, if available.
- Surface-specific hardware signals only if documented and maintainable.

The implementation must distinguish, as far as possible, a Type Cover from an external USB/Bluetooth keyboard. A generic keyboard being connected should not necessarily force Desktop UI.

### Default automatic behavior

Recommended default:

- **Type Cover detached:** switch to Tablet UI.
- **Type Cover attached:** switch to Desktop UI.

However, this behavior must be configurable.

### Automation settings

Provide these options:

1. **Automatic (recommended):** switch based on Type Cover attach/detach.
2. **Tablet preferred:** remain in Tablet UI unless manually changed.
3. **Desktop preferred:** remain in Desktop UI unless manually changed.
4. **Manual only:** never switch modes automatically.

Additional options:

- Switch only when the device is idle.
- Ask before switching.
- Show a brief mode-change notification.
- Delay switching by a configurable number of seconds.
- Do not switch while a full-screen application or game is active.
- Do not switch during a presentation or screen sharing session.
- Allow a temporary manual override until the next hardware state change, or until the next sign-in (user-configurable).

### Debounce and reliability

Hardware events can arrive in bursts or report transient states. Implement:

- Event debouncing.
- State confirmation before switching.
- A short configurable delay.
- Duplicate event suppression.
- Recovery after missed notifications.
- Periodic low-cost reconciliation as a fallback, not aggressive polling.
- Clear diagnostic logs explaining why a mode switch happened.

### Important edge cases

- External keyboard connected while Type Cover is detached.
- Type Cover connected while a Bluetooth keyboard is already paired.
- Keyboard temporarily disconnects due to contact or power issues.
- Device wakes from sleep with a different keyboard state.
- User manually switches mode immediately before a hardware event.
- Full-screen video, game, or presentation is active.
- Multiple displays are connected.
- Device is rotated while the Type Cover remains attached.

The user must always be able to override automation immediately.

---

# 6. Gesture Engine

Build a consistent global gesture system while preserving application-owned touch gestures.

## Required gestures

| Gesture | Action |
|---|---|
| Swipe up from bottom edge | Home |
| Swipe up and hold from bottom edge | Recent Apps |
| Horizontal swipe along bottom edge | Switch between recent apps |
| Swipe inward from configured edge | Back / configurable action |
| Swipe down from top edge | Notification Center |
| Swipe down from top-right area | Quick Settings |
| Two-finger gesture | Configurable multitasking action |
| Pinch on home screen | Home-screen overview |
| Long press | Context menu |
| Drag and hold | Drag-and-drop / multitasking target |

## Gesture engine requirements

- Global touch input tracking.
- Multi-pointer tracking with stable pointer IDs.
- Velocity and direction estimation.
- Gesture priority and conflict resolution.
- Edge-zone configuration.
- Interruptible, finger-following animations.
- Gesture cancellation and clean handoff to applications.
- Per-mode gesture profiles.
- Pen and touch input separation.
- Mouse/keyboard alternatives.
- Accessibility options and reduced-motion behavior.

Do not globally consume gestures that belong to an application. Use explicit edge zones, shell-owned surfaces, and carefully designed gesture arbitration.

## Android-style navigation and immersive application layer

This is a core Tablet UI feature, not a cosmetic optional extra. The intended experience should feel like a modern Android/iPad-style tablet while continuing to run genuine Windows applications.

### Full-screen-by-default application presentation

When the user launches an application from Tablet UI:

- AURA should make the application occupy the available tablet workspace by default.
- Prefer maximizing the real application window (the actual HWND) and presenting it without AURA's desktop taskbar, desktop chrome, or unnecessary shell decoration.
- The AURA system navigation layer remains available through deliberate edge gestures and its bottom gesture area; it must not permanently consume a large strip of application content.
- Preserve the application's real window, process, input, accessibility tree, focus behavior, and native rendering. Do not replace it with a screenshot, streamed imitation, or reimplemented UI.
- Remember each application's previous window state and restore it sensibly when switching between Tablet UI and Desktop UI.
- If an application opens multiple windows, show the primary window first and expose secondary windows through Recent Apps/window selection rather than silently discarding them.
- Respect application-owned full-screen modes, games, video playback, presentations, remote-desktop sessions, and exclusive display modes. Never forcibly resize or restyle an application when doing so would break its own full-screen behavior.
- Provide per-application presentation preferences: `Immersive`, `Maximized`, `Windowed`, and `Use application default`. The default should be `Immersive` where it is safe and supported.
- Distinguish clearly between a maximized HWND, a borderless/immersive presentation managed by AURA, and an application's own exclusive or borderless full-screen mode. Do not claim that every classic Win32 application supports identical true full-screen behavior.
- When an application refuses safe resizing/maximization or uses unusual window styles, fall back gracefully to the best supported presentation and record a compatibility diagnostic.
- Do not use undocumented window manipulation, destructive style changes, or aggressive foreground/focus stealing as a shortcut.

### Persistent bottom gesture bar

Tablet UI must include a clean, Android-inspired bottom gesture pill:

- A small centered pill with adaptive contrast, subtle translucency, and a restrained animation.
- It should be visible on Home, App Drawer, Recent Apps, and AURA-owned system surfaces.
- In application presentation it may auto-hide after a configurable idle delay, but its activation zone must remain reliably reachable.
- A short upward swipe from the bottom navigation zone returns to Home.
- An upward swipe followed by a hold opens Recent Apps.
- A horizontal swipe along the bottom navigation zone switches between recent applications, where the active app/window history makes this unambiguous.
- A short tap on the pill may optionally map to Home; this behavior must be configurable because it can conflict with application interaction.
- A long press may open the multitasking overview or a user-configured action.
- The gesture bar must support left/right-handed use, adjustable sensitivity, optional always-visible mode, and accessibility settings.
- It must adapt to portrait/landscape orientation, display cutouts/safe areas if present, scaling, and multiple displays.
- It must not overlap important app controls or steal ordinary touches near the screen edge. Use a narrow, measured activation zone and a clear gesture threshold.
- Provide a visible onboarding hint the first time, then allow it to be disabled.

### Android-style edge Back swipe

Support inward swipes from either the left or right screen edge as a Back navigation gesture:

- Left-edge inward swipe: Back.
- Right-edge inward swipe: Back.
- Allow users to disable either edge, change edge-zone width, adjust sensitivity, and choose a handedness preset.
- Show a subtle finger-following visual cue during the gesture.
- Before the commit threshold, moving the finger back to the edge or releasing early cancels the gesture without changing application state.
- Commit only after direction, distance, velocity, and gesture-confidence checks pass.
- The gesture recognizer must avoid conflicts with app-owned edge gestures, horizontal carousels, drawing/canvas tools, games, remote desktop, and system dialogs. Use per-app policies and a user-accessible temporary gesture suppression mechanism.
- Do not blindly send `Escape`, `Alt+Left`, or synthetic keyboard input to every application. These keys can close dialogs, cancel work, navigate browser history unexpectedly, or trigger unrelated commands.
- Implement a capability-based Back routing system:
  1. Prefer a documented, application-native navigation integration when one exists and is safe.
  2. Use a narrowly scoped, verified compatibility adapter for known application families only when its behavior is documented and tested.
  3. If no safe Back action is available, show a non-destructive fallback affordance (for example, a small “Back unavailable in this app” hint) or allow the user to configure a per-app action. Do not guess.
  4. Never close an application, terminate a process, dismiss an unknown dialog, or discard unsaved work as an assumed Back behavior.
- Maintain an application capability profile with states such as `NativeBack`, `VerifiedAdapter`, `NoSafeBack`, and `UserConfigured`. The profile must include confidence, source, and compatibility notes.
- Start with a conservative default policy. Expand compatibility only with reproducible tests; do not advertise universal Back support for all Win32 software.
- AURA-owned surfaces (Home, App Drawer, Settings, Files navigation, notification panels, and Recent Apps) must have fully defined Back behavior and consistent navigation history.

### Gesture arbitration and input safety

- Use a central gesture-arbitration service that can identify the foreground HWND/process, current AURA surface, pointer type, display edge, active modal state, and current gesture ownership.
- Give active pen/drawing input, explicit app-owned pointer capture, and known incompatible app profiles priority over global Back gestures.
- Support temporary suppression per application, per session, and by a quick user action.
- Never intercept secure desktop, credential UI, UAC secure prompts, or other protected system surfaces.
- Do not interfere with keyboard shortcuts or ordinary mouse navigation.
- Record diagnostic traces (without capturing typed content or sensitive app data) when a gesture is rejected, cancelled, or routed to an adapter.

### Immersive system overlays

Tablet UI should provide a coherent system layer over applications:

- Gesture pill and edge-gesture feedback.
- Brief status indicators for time, connectivity, battery, and relevant system state, subject to available Windows APIs.
- AURA notifications and quick controls that appear as overlays and dismiss predictably.
- Volume and brightness overlays that do not permanently cover app content.
- A consistent animation language, adaptive contrast, and high-DPI scaling.
- Overlay stacking rules: modal Windows dialogs and security-critical UI must not be obscured; AURA overlays must not steal focus unless the user explicitly opens an interactive panel.
- Notifications must not cause accidental clicks on the application beneath them.
- Full-screen games and presentations may use a quiet mode that suppresses nonessential overlays while preserving critical system feedback.

### Tablet UI versus Desktop UI

- Tablet UI enables full-screen-by-default presentation, the bottom gesture pill, edge Back gestures, immersive overlays, and touch-first Recent Apps.
- Desktop UI uses conventional resizable windows, title bars, taskbar, and familiar keyboard/mouse window management.
- Desktop UI must not force Android-style Back gestures or hide conventional window controls. Users may optionally enable selected gestures, but the default desktop experience remains conventional.
- Switching modes must preserve running application processes and restore each window to the appropriate mode-specific state.

### Acceptance criteria for this layer

- A normal supported application launched in Tablet UI opens maximized/immersive without AURA desktop chrome around it.
- Home and Recent Apps can always be reached through the bottom gesture zone.
- The gesture pill can auto-hide and reliably reappear without accidental activation.
- Left and right Back gestures show a reversible preview and commit only after the configured threshold.
- Unsupported applications never receive a guessed destructive Back keystroke.
- Known app-specific Back adapters pass repeatable compatibility tests.
- Pen input, games, full-screen apps, dialogs, and app-owned edge gestures are not unconditionally intercepted.
- Desktop UI retains conventional window management.
- App state survives Tablet/Desktop mode transitions.

---

# 7. Multitasking and app switching

## Tablet split screen

- 50/50 layout.
- 60/40 and 70/30 layouts.
- Adjustable divider.
- Drag an app into a split-screen target.
- Two-app split view.
- Three-app layout only when screen size and application constraints make it practical.
- Portrait and landscape adaptation.
- Save and restore app pairs/layouts.

## Floating windows

- Movable and resizable real application windows.
- Snap-to-edge.
- Minimize to a compact floating state where feasible.
- Maximize and restore.
- Window layering and focus management.
- Touch-friendly resize handles and title areas.

## Recent Apps

- Card-based overview.
- Window thumbnails or previews, clearly distinguished from live windows.
- Switch to an app.
- Close an app only through a safe, explicit action.
- Create split-screen layouts.
- Restore recent workspace state.

## Workspaces

Example workspaces:

- Work.
- Entertainment.
- Gaming.
- Personal.
- Custom.

Each workspace can store:

- App/window layout.
- Pinned applications.
- Wallpaper or theme preference.
- Optional widget arrangement.
- Display arrangement where applicable.

Workspace switching must not terminate applications.

---

# 8. AURA Glass — visual design system

Create a cohesive material system rather than applying blur independently to every control.

## Materials

| Material | Intended use |
|---|---|
| Ultra Glass | Floating panels |
| Frosted Glass | Notification Center |
| Dark Glass | Quick Settings |
| Soft Acrylic | Dock and taskbar surfaces |
| Clear Glass | Modal surfaces |
| Solid Surface | Dense, highly readable content |

## Visual effects

- Frosted glass and background blur.
- Layered translucency.
- Subtle highlights and edge lighting.
- Depth-aware shadows.
- Adaptive opacity and wallpaper-aware tinting.
- Light and dark themes.
- Smooth material transitions.
- Consistent corner radii and spacing.
- Reduced-transparency accessibility option.

## Performance rules

- Cache blur regions where safe.
- Share backdrop sampling.
- Avoid redundant full-screen blur passes.
- Reuse GPU resources.
- Use dirty-region rendering where practical.
- Schedule animations intelligently.
- Reduce effects on battery saver or under GPU pressure.
- Never sacrifice text readability for visual effects.

---

# 9. Notification Center and Quick Settings

## Notification Center

- Group notifications by application.
- Chronological sorting.
- Dismiss individual or grouped notifications.
- Notification history where supported.
- Do Not Disturb.
- Priority controls.
- Integrate Windows toast notifications through supported APIs.
- Display AURA-native notifications.

## Quick Settings

Potential controls:

- Wi-Fi.
- Bluetooth.
- Airplane mode.
- Brightness.
- Volume.
- Night Light.
- Battery Saver.
- Rotation Lock.
- Dark Mode.
- Touch Keyboard.
- Screen projection.
- Screenshot.
- Screen recording.
- Tablet/Desktop mode toggle.
- Settings shortcut.

Only expose a control as functional when the corresponding Windows API or supported integration actually works. Unsupported operations must be clearly marked or omitted; never show fake toggles.

---

# 10. AURA Files — complete touch-first file manager

AURA Files should replace everyday Explorer usage while retaining Windows filesystem and shell compatibility.

## Core functionality

- Full-screen tablet layout and resizable desktop layout.
- Grid and list views.
- Touch-friendly file and folder targets.
- Thumbnails and previews.
- Multi-select.
- Copy, cut, paste, rename, delete, share.
- ZIP and unzip.
- Properties and metadata.
- Search, sort, and filter.
- Tabs.
- Recent files and favorites.
- Breadcrumb navigation.
- Progress and conflict dialogs.
- Recycle Bin integration.
- External drives and network locations.
- File associations and default app launching.

## Navigation locations

- Home.
- Recent.
- Downloads.
- Documents.
- Pictures.
- Videos.
- Music.
- Desktop.
- This PC.
- External drives.
- Network locations.
- OneDrive, when installed and available.

## Advanced features

- Dual-pane mode.
- Drag files between panes.
- Batch operations.
- Windows context-menu integration.
- Shell extension compatibility where possible.
- File picker integration with Windows applications.
- Safe handling of permissions and locked files.

Prefer existing Windows filesystem and Shell APIs where appropriate instead of reimplementing Windows behavior unnecessarily.

---

# 11. Application Manager and Windows compatibility

## Application discovery

- Win32 applications.
- UWP applications.
- MSIX packages.
- Microsoft Store applications.
- Portable applications.
- Start Menu shortcuts.
- Installed application registry entries where appropriate.
- Application icons, names, and metadata.

## Application management

- Categories and favorites.
- Search and sorting.
- Launch and activation.
- Default application associations where supported.
- Protocol handlers.
- Startup application visibility and management.
- Per-app display/touch preferences.

## Compatibility layer

Handle and test:

- Window activation and focus.
- Window tracking.
- Application lifecycle.
- Window resizing and positioning.
- Fullscreen applications.
- Multiple-window applications.
- Modal dialogs.
- Elevated applications.
- Unexpected application exits.
- File associations.
- High-DPI and mixed-DPI displays.

Applications must remain native Windows processes. Do not use screenshot-based fake windows or attempt to reimplement applications inside AURA.

---

# 12. Windows system integration

AURA should provide a coherent interface for common system tasks.

| Windows experience | AURA equivalent |
|---|---|
| Start Menu | AURA Home / App Drawer |
| Taskbar | Tablet Dock / Desktop Taskbar |
| Task View | Recent Apps / Workspace Overview |
| Explorer | AURA Files |
| Action Center | Notification Center |
| Quick Settings | AURA Control Center |
| Desktop | Tablet Home / Desktop Workspace |
| Search | Global Search |
| System tray | System Status Area |
| Alt+Tab | App Switcher |
| Desktop shortcuts | Home Screen / Desktop Icons |
| Settings | AURA Settings |

## System functions to integrate

- Volume.
- Brightness.
- Battery telemetry.
- Power state.
- Wi-Fi and Bluetooth status.
- Display orientation.
- Touch keyboard invocation.
- Windows file picker.
- Windows share UI.
- Sleep, shutdown, and restart.
- Lock screen handoff.
- UAC and secure desktop compatibility.

The Windows kernel, Desktop Window Manager, sign-in infrastructure, UAC secure desktop, and other protected OS components remain Windows responsibilities. AURA replaces the user-facing shell experience; it does not replace the operating system.

---

# 13. Surface Pro 6 hardware optimization

## Reference hardware profile

| Component | Target |
|---|---|
| CPU | 8th-generation Intel Core configurations |
| GPU | Intel UHD Graphics 620 |
| Display | 12.3-inch PixelSense |
| Resolution | 2736 × 1824 |
| Aspect ratio | 3:2 |
| Input | Multitouch |
| Pen | Surface Pen |
| Form factor | Detachable Type Cover |
| Orientation | Portrait and landscape |

Detect the actual hardware configuration at runtime. Do not assume every Surface Pro 6 has the same CPU, memory, or firmware.

## Performance targets

These are engineering goals to validate, not guaranteed performance claims.

| Metric | Target |
|---|---:|
| UI frame rate | 60 FPS where achievable |
| Gesture response | Aim for under 16 ms input-to-feedback |
| Home transition | 250–350 ms |
| Cold shell startup | Aim for under 3 seconds |
| Idle CPU/GPU | As close to idle as practical |
| Background activity | Event-driven and minimal |
| Memory use | Measured and budgeted per module |

## Adaptive graphics profiles

**High**
- Full blur and layered glass.
- Dynamic shadows.
- Full animations.

**Balanced**
- Simplified blur.
- Fewer backdrop layers.
- Optimized shadows.
- Retain essential transitions.

**Battery Saver**
- Reduced effects and animation.
- Minimal background refresh.
- Event-driven updates.
- Lower GPU activity.

Allow automatic and manual profile selection.

## Touch and pen

- Touch-friendly target sizes.
- Surface Pen hover and pressure support where exposed.
- Pen-specific right-click/context interaction.
- Palm-rejection compatibility with Windows input stack.
- Separate touch, pen, and mouse gesture profiles.
- No custom low-level pen driver unless a documented requirement makes it unavoidable.

## Keyboard attach/detach behavior

- Detect Type Cover state using verified device/input signals.
- Reconcile state after sleep/resume.
- Avoid rapid repeated mode switching.
- Provide an on-screen mode indicator.
- Allow manual override.
- Do not mistake every external keyboard for the Surface Type Cover.

---

# 14. Full Windows shell replacement

Shell replacement must be implemented as a staged, reversible feature.

## Standard Shell Mode

- AURA launches as a normal application after sign-in.
- Full-screen home experience.
- Own dock, navigation, and panels.
- Original Explorer shell remains available as the safety baseline.
- Suitable for development and broad compatibility testing.

## Full Shell Mode

- AURA becomes the configured user shell where supported by the Windows edition and configuration.
- AURA provides the primary user-facing shell experience.
- Native Windows applications continue to run.
- AURA watchdog monitors shell health.
- Automatic recovery is available.

Investigate Windows Shell Launcher and other supported configuration mechanisms in M0. Do not assume Shell Launcher is available on every Windows edition. Keep edition-specific implementation paths separate and documented.

## Recovery system — mandatory

- Back up original shell configuration before activation.
- Validate configuration before applying it.
- Provide a tested restore-to-Explorer procedure.
- Provide recovery mode and safe startup.
- Watchdog and crash detection.
- Automatic shell restart where safe.
- Emergency keyboard shortcut or documented recovery path.
- Structured recovery logs.
- Uninstaller restores the original shell configuration.
- Never make an irreversible shell change.

The installer must clearly explain edition limitations and require explicit confirmation before enabling Full Shell Mode.

---

# 15. Additional premium features

Potential post-core features:

- Picture-in-Picture for supported apps and media workflows.
- Interactive widget SDK.
- Ambient mode while charging.
- Hybrid desktop mode.
- Windows Share integration.
- Dynamic system status indicator.
- Volume and brightness overlays.
- Global screenshot and screen recording UI.
- Per-app gesture shortcuts.
- Notification bubbles where supported.
- Clipboard history.
- Media control center.
- Wallpaper engine.
- Automatic theme adaptation.
- Per-app touch scaling.
- Edge panels.
- Floating calculator.
- Multiple user profiles.
- Optional offline-first behavior.

Prioritize reliability and performance over feature count.

---

# 16. Development roadmap

Each phase must have a written acceptance checklist, automated tests where practical, and a working build before the next phase begins.

## M0 — Architecture and feasibility audit

- Inspect target Windows edition/build.
- Inspect Surface Pro 6 hardware and available device signals.
- Verify shell replacement options and edition requirements.
- Investigate Type Cover detection.
- Benchmark candidate UI frameworks.
- Prototype external HWND discovery and tracking.
- Test touch, pen, orientation, and display APIs.
- Establish CPU, memory, GPU, and battery baselines.
- Write architecture and risk documents.

**Exit criteria:** architecture approved; major Windows API constraints documented; UI and window-management prototypes validated.

## M1 — Core shell foundation

- Rust shell host.
- Fullscreen host window.
- Application lifecycle.
- Configuration and migration system.
- Structured logging.
- Startup integration in Standard Shell Mode.
- Crash handling and diagnostics.

## M2 — Visual engine and design system

- Glass/material renderer.
- Blur and shadow system.
- Animation engine.
- Themes.
- Scaling and DPI.
- Accessibility foundations.
- Performance profiles.

## M3 — AURA Home and App Drawer

- Home screen.
- App grid.
- Dock.
- App Drawer.
- Favorites and folders.
- Wallpaper.
- Search foundation.

## M4 — Gesture Engine

- Multitouch tracking.
- Global navigation.
- Edge gestures.
- Gesture arbitration.
- Finger-following transitions.
- Pen and mouse compatibility.

## M5 — Application integration

- Win32 discovery and launch.
- UWP/MSIX discovery where available.
- HWND tracking.
- Focus and activation.
- External window previews.
- Compatibility diagnostics.

## M5A — Immersive application presentation and Android-style navigation

- Full-screen-by-default Tablet UI launch policy using real application HWNDs.
- Safe maximize/immersive presentation controller with per-app overrides.
- Bottom gesture pill, Home, Recent Apps, and bottom-edge app switching.
- Bidirectional edge Back gesture with reversible preview and cancellation.
- Capability-based Back routing and conservative per-app compatibility profiles.
- Gesture arbitration for pen, games, dialogs, full-screen apps, and app-owned gestures.
- Immersive status, notification, volume, and brightness overlays.
- Tablet/Desktop state preservation and transition tests.

## M6 — Multitasking engine

- Integrate the Tablet UI Recent Apps overview with the bottom gesture navigation flow.
- Ensure split-screen and floating-window transitions cooperate with immersive app presentation.
- Preserve per-app presentation preferences and window states.
- Recent Apps.
- Split screen.
- Floating windows.
- Workspace management.
- Drag-and-drop targets.
- Saved layouts.

## M7 — Desktop UI and unified mode manager

- Desktop workspace.
- Taskbar.
- Window controls and snap layouts.
- Keyboard-first navigation.
- Single manual Tablet/Desktop toggle.
- Mode-specific layout persistence.
- Seamless transition without app termination.
- Type Cover detection and automatic switching.
- User preferences, debounce, override, and diagnostics.

## M8 — System UI

- Notification Center.
- Quick Settings.
- System status.
- Volume and brightness.
- Global search.
- Supported system actions.

## M9 — AURA Files

- Full file manager.
- Touch and desktop layouts.
- File operations.
- Preview.
- Context menus.
- Shell integration.

## M10 — Full Shell Mode and recovery

- Edition-aware shell configuration.
- Original shell backup.
- Full Shell Mode activation.
- Watchdog.
- Recovery and rollback.
- Installer/uninstaller validation.

## M11 — Surface optimization and final polish

- Intel UHD 620 performance.
- Battery behavior.
- Touch latency.
- Pen testing.
- Type Cover attach/detach testing.
- Rotation and posture testing.
- Multi-monitor testing.
- Accessibility.
- Localization.
- Regression and soak testing.
- Release documentation.

---

# 17. Testing strategy and definition of done

AURA is not complete because a screenshot looks good. It is complete when the complete daily workflow is reliable.

## Functional acceptance checklist

- [ ] AURA starts reliably after sign-in in Standard Shell Mode.
- [ ] Full Shell Mode works on explicitly supported Windows editions.
- [ ] Original Windows shell can always be restored through a tested procedure.
- [ ] Tablet Home, App Drawer, and Dock work.
- [ ] Desktop workspace and taskbar work.
- [ ] Manual Tablet/Desktop switch works from one obvious control.
- [ ] Mode switching does not log out, restart Windows, or terminate running applications.
- [ ] Window state and workspace layout are preserved appropriately.
- [ ] Type Cover detach can automatically switch to Tablet UI when enabled.
- [ ] Type Cover attach can automatically switch to Desktop UI when enabled.
- [ ] Manual-only and preferred-mode settings work.
- [ ] External keyboards do not incorrectly trigger Type Cover automation.
- [ ] Sleep/resume and transient device events do not cause mode-switch loops.
- [ ] Gestures work without breaking app-owned touch interaction.
- [ ] Supported applications launch maximized/immersive by default in Tablet UI.
- [ ] AURA distinguishes maximized, AURA-managed immersive, and application-native full-screen modes.
- [ ] Per-application presentation preferences are saved and respected.
- [ ] Bottom gesture pill is available on AURA surfaces and auto-hides/reappears reliably in apps.
- [ ] Bottom swipe returns Home; swipe-and-hold opens Recent Apps; bottom horizontal swipe switches apps.
- [ ] Left- and right-edge Back gestures support preview, cancellation, and configurable thresholds.
- [ ] Back routing uses native integration or verified app adapters only; no blind Escape/Alt+Left injection.
- [ ] Apps without safe Back support receive a non-destructive fallback rather than a guessed action.
- [ ] Pen, games, full-screen applications, modal dialogs, and app-owned edge gestures have tested arbitration rules.
- [ ] Immersive overlays do not obscure security-critical UI or cause accidental clicks through to apps.
- [ ] Desktop UI retains conventional title bars, taskbar, and window management by default.
- [ ] Real Win32 applications can be launched and tracked.
- [ ] Split screen and floating layouts use real application windows.
- [ ] Desktop window management works with supported applications.
- [ ] AURA Files handles common file workflows.
- [ ] Notifications and Quick Settings use real supported integrations.
- [ ] GPU, CPU, memory, and battery usage are measured.
- [ ] Crash recovery and uninstall restore a usable Windows environment.

## Required test matrix

Test at minimum:

- Type Cover attached and detached.
- External USB keyboard.
- Bluetooth keyboard.
- Mouse and touchpad.
- Surface Pen.
- Portrait and landscape.
- Sleep and resume.
- Battery saver and plugged-in operation.
- Fullscreen application (native full-screen, borderless, and ordinary maximized window).
- App with known native Back navigation.
- App with verified compatibility adapter.
- App with no safe Back capability.
- Horizontal carousel and app-owned edge gesture.
- Pen/drawing application and active pointer capture.
- Game or remote-desktop app that must suppress global edge gestures.
- Elevated application.
- Modal dialogs.
- Multiple windows from one application.
- Multiple displays.
- Mixed DPI where available.
- Network unavailable.
- Shell crash and recovery.
- Installer interruption and rollback.

Maintain a compatibility matrix for Windows editions/builds and application classes.

---

# 18. Development-agent rules

The development agent must work incrementally and report evidence.

1. Audit the existing repository before changing architecture.
2. Produce an implementation plan with small, testable tasks.
3. Keep the project buildable after each task.
4. Build and run tests after every meaningful change.
5. Measure CPU, RAM, GPU, startup, and battery impact.
6. Document Windows API limitations and edition-specific behavior.
7. Do not mark placeholders as complete.
8. Do not simulate application windows or multitasking.
9. Do not use screenshot-based fake window rendering.
10. Do not introduce unnecessary background services.
11. Do not make untested registry or shell configuration changes.
12. Back up configuration before shell activation.
13. Test rollback before enabling Full Shell Mode.
14. Keep all user data and application state outside disposable shell state.
15. Maintain clear logs and reproducible bug reports.
16. Do not begin a later milestone until the previous milestone's acceptance criteria pass.
17. Do not claim universal Android-style Back support for arbitrary Win32 applications; maintain a tested capability matrix.
18. Never implement global Back by blindly injecting Escape or Alt+Left.
19. Never fake full-screen application behavior with screenshots or by hiding failures; use real HWND state and document limitations.
20. Test gesture conflicts and cancellation, not only the successful gesture path.

## Required deliverables

- `README.md`
- `ARCHITECTURE.md`
- `ROADMAP.md`
- `WINDOWS_COMPATIBILITY.md`
- `SURFACE_PRO_6_PROFILE.md`
- `TYPE_COVER_DETECTION.md`
- `TABLET_NAVIGATION_AND_BACK_COMPATIBILITY.md`
- `APP_PRESENTATION_COMPATIBILITY.md`
- `SHELL_RECOVERY.md`
- `PERFORMANCE_BUDGET.md`
- `TEST_PLAN.md`
- Per-milestone implementation notes.

---

# 19. Technical references

Use current Microsoft documentation and validate every API against the target Windows build.

- Microsoft Shell Launcher: https://learn.microsoft.com/en-us/windows/configuration/shell-launcher
- Rust for Windows (`windows-rs`): https://github.com/microsoft/windows-rs
- Windows App SDK: https://learn.microsoft.com/en-us/windows/apps/windows-app-sdk/
- Windows windowing overview: https://learn.microsoft.com/en-us/windows/apps/develop/ui/windowing-overview
- Windows file and folder pickers: https://learn.microsoft.com/en-us/windows/apps/develop/files/using-file-folder-pickers
- Slint UI framework: https://github.com/slint-ui/slint
- Xilem UI framework: https://github.com/linebender/xilem

---

# 20. Final product vision

When the Surface Pro 6 starts, the user should be greeted by a polished, full-screen tablet interface rather than a conventional Windows desktop.

With the Type Cover detached, AURA should offer:

- Android-like home screen.
- Floating glass dock.
- Gesture-driven navigation.
- Touch-first app switching.
- Split-screen multitasking.
- Notification and Quick Settings panels.
- A complete touch-friendly file manager.

When the Type Cover is attached, AURA should transition to a genuine desktop experience:

- Conventional resizable application windows.
- Taskbar and system tray/status area.
- Keyboard and mouse workflows.
- Snap layouts and overlapping windows.
- Desktop shortcuts and workspace management.

The user can switch between these modes at any time with one control. Automatic Type Cover-based switching is available, configurable, and never allowed to override the user's explicit preference permanently.

**AURA is one Rust-native Windows shell with two adaptive experiences: a fluid tablet OS-style interface and a complete desktop environment.**

The final objective is not to make Windows look like Android. It is to make the Surface Pro 6 feel like a purpose-built tablet when used by touch, and like a capable Windows PC the moment a keyboard and mouse workflow is needed.
