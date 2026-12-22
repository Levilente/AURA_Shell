# Windows Compatibility and Shell Replacement

Status: research for M0. Checked on 2026-12-22 against Microsoft Learn.

## Shell replacement paths

| Path | Where it works | Notes |
|---|---|---|
| Shell Launcher v2 (`WESL_UserSetting`) | Enterprise, Education, IoT Enterprise only | Official kiosk feature. Not on Windows 11 Pro. |
| `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon\Shell` | All desktop editions | Default is `explorer.exe`. Read at sign-in. Needs admin. Used by third-party shells. |
| Replacing the `explorer.exe` file | Not supported | Windows Update and the system file checker can restore it. Do not do this. |
| Standard Shell Mode | All editions | AURA runs as a normal startup app. Explorer stays. Safe default for development. |

Plan: Stage 1 uses Standard Shell Mode. Stage 2 uses the `Winlogon\Shell` value (or Shell Launcher when the edition allows it). The code must detect the edition and keep the two paths separate.

## What Explorer still does

Explorer is not only a window. Other parts of Windows expect it:

- Shell namespace: common file dialogs, file associations (`ShellExecute`), drag-and-drop between apps, Recycle Bin, context menus, property sheets, icon handlers.
- Tray area: `Shell_NotifyIcon` is how apps add tray icons.
- Windows 11 shell processes: `StartMenuExperienceHost.exe`, `SearchHost.exe`, `ShellExperienceHost.exe`, and `TextInputHost.exe` (touch keyboard and input) run separately, but they use shell services.
- UWP / MSIX launch, toast notifications, and the share UI.
- Keyboard shortcuts that Explorer handles: Win+R, Win+D, Win+E, Win+Tab, Alt+Tab.

## Facts that matter for the design

- Under Shell Launcher, starting `explorer.exe` again does not bring back the desktop, taskbar, or Start menu. It only opens a File Explorer window (Microsoft Q&A). Once AURA is the shell, getting Explorer back means restore the registry and sign in again.
- A Bluetooth keyboard is not a valid tablet-mode trigger. Windows uses `ConvertibleSlateMode` for form factor. See `TYPE_COVER_DETECTION.md`.
- `GetSystemMetrics(SM_CONVERTIBLESLATEMODE)` returns 0 on ordinary desktops too. It is not a Type Cover signal.

## Must test on the Surface Pro 6 (not yet done)

1. Launch a Win32 app, a UWP app by AUMID, a Store app, and a protocol handler (`ms-settings:`).
2. Open a common file dialog (Open/Save) from a Win32 app without Explorer running.
3. Real window previews for UWP windows (`ApplicationFrameWindow` hosted apps).
4. Toast notifications without Explorer.
5. Tray icon creation by an app that expects Explorer.
6. Touch keyboard (`TabTip.exe`) show/hide and its position.
7. Elevated windows, UAC prompt, and the secure desktop.
8. Multi-monitor and mixed DPI.
9. Behaviors that break when `explorer.exe` is not running at all.

Each item goes in the compatibility matrix with: Windows build, app class, result, workaround.
