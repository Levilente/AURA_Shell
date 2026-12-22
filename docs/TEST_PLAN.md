# Test Plan

## M0 hardware capture (Surface Pro 6)

Run the probe on the Surface before any AURA UI exists:

```text
aura-probe.exe all          > sp6_all.txt
aura-probe.exe touch
aura-probe.exe devices HID  > sp6_hid_attached.txt
aura-probe.exe devices USB  > sp6_usb_attached.txt
# detach the Type Cover, wait 5 seconds
aura-probe.exe devices HID  > sp6_hid_detached.txt
aura-probe.exe devices USB  > sp6_usb_detached.txt
aura-probe.exe touch
# attach the Type Cover, wait 5 seconds
aura-probe.exe devices HID  > sp6_hid_attached2.txt
```

Save the files in the chat. They give the Type Cover signature and the touch metrics.

## M0 shell tests (test user account only)

Do these in a separate admin-created account, after the restore script is tested:

1. Set `Winlogon\Shell` to the probe or a placeholder app. Sign in as the test user.
2. Check what still works without Explorer: file dialogs, UWP launch by AUMID, tray icons, toasts, touch keyboard, Win key shortcuts.
3. Run the restore script. Confirm Explorer returns after sign-in.

Do not do this on the main account.

## M0 close-out on the Surface Pro 6

1. Touch, pen, and rotation:
   - Run `aura-probe.exe touch` in landscape and in portrait. The digitizer values must not change; note the screen size change.
   - Draw with the pen and with one finger in a paint or whiteboard app. Note any lag or lost strokes.
   - Rotate while an app is open. Note which apps redraw correctly.
   - Send the results to the dev side for `docs/M0_AUDIT.md`.
2. Shell test in a separate test account only:
   - In an elevated PowerShell in `scripts`, run `.\shell_backup.ps1`. Keep `C:\ProgramData\AURA\shell-backup.json`.
   - Optional: in the test account only, set a non-Explorer shell and confirm what still works (file dialogs, AUMID launch, toasts, touch keyboard).
   - Run `.\shell_restore.ps1` and sign out and in. Explorer must come back. Never do this on the main account.
3. Benchmark on the Surface:
   - Copy `bin\aura-shell.exe` to a local folder (the NAS share does not run exe files).
   - Run `aura-shell.exe --bench 5` and send the `AURA render benchmark:` line for `docs/PERFORMANCE_BUDGET.md`.
4. M2 visual check:
   - Run `aura-shell.exe --smoke-test 4`, or `aura-shell.exe` and press Esc.
   - Expect: dark wallpaper with two soft glows, a frosted glass panel that slides and fades in (about 0.45 s) with a blurred backdrop and soft shadow, a soft-acrylic dock near the bottom, crisp edges. No GDI fallback text.
   - Send the `gpu renderer ready` log line from `%LOCALAPPDATA%\AURA\logs\aura-shell.log` (adapter, format, size, scale).
   - Result 2026-12-22: user report: "it looks good on the sp6".
5. M3 Home screen check:
   - Copy the new `bin\aura-shell.exe` to a local folder and run `aura-shell.exe`.
   - Expect: clock and date at top left, battery pill at top right, app tiles with letters in a 4-column grid, page dots, a dock with 4 tiles near the bottom. Text must be sharp, not clipped or upside down.
   - Tap or click `All apps` (or press Tab): the app drawer panel opens with a search box and a grid of apps.
   - Type a few letters (for example `not`): the grid shows only matching apps. Backspace removes a letter.
   - Tap outside the panel or press Esc: the drawer closes. Esc again closes the host window.
   - Send the `start menu apps found` count and the `app tile tapped` log line if a tile is tapped, plus any layout problems you see.
   - Result 2026-12-22 (first look, screenshot): clock, date, battery, grid, text, dots and dock drawn correctly. The old M2 sample glass panel showed behind the grid; it is now removed.
   - Swipe/pages check: on Home, swipe left (finger drag) or press Right arrow. The next page of apps must show and the active dot moves. Swipe right or Left arrow goes back. Tap a page dot to jump to that page. In the drawer with many apps, swipe or arrows also change the page.
   - Drawer check: `All apps` or Tab opens it; tap outside or Esc closes it; typing filters; Backspace edits.

## Required matrix (full product)

- Type Cover attached and detached.
- External USB keyboard.
- Bluetooth keyboard.
- Mouse and touchpad.
- Surface Pen.
- Portrait and landscape.
- Sleep and resume.
- Battery saver and plugged in.
- Full-screen app.
- Full screen app in native, borderless, and maximized window form.
- App with native Back, app with a verified adapter, app with no safe Back.
- Horizontal carousel and app-owned edge gesture.
- Pen or drawing app with active pointer capture.
- Game or remote desktop that must suppress global edge gestures.
- Gesture pill auto-hide and reappear; Back swipe preview and cancel.
- Elevated app and UAC prompt.
- Modal dialogs.
- Multiple windows from one app.
- Multiple displays.
- Mixed DPI.
- Network unavailable.
- Shell crash and recovery.
- Installer interruption and rollback.

## Definition of done

A milestone is done only when its checklist passes on real hardware. A screenshot or a mock is not evidence. Record the command, the output, and the build.
