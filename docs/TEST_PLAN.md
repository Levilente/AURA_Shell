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
