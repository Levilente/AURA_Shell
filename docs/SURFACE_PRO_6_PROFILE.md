# Surface Pro 6 Target Profile

This file describes the test device. Values marked "verify" must be filled in on the real device.

## Reference hardware (from the masterplan, to verify on the device)

| Item | Target |
|---|---|
| CPU | 8th Gen Intel Core (i5-8250U / i7-8650U) — verify |
| GPU | Intel UHD Graphics 620 |
| Display | 12.3 inch PixelSense, 2736 x 1824, 3:2 |
| Touch | 10-point multitouch (verified: `SM_MAXIMUMTOUCHES = 10`) |
| Pen | Surface Pen |
| Keyboard | Detachable Type Cover |
| Orientation | Portrait and landscape |

## Windows build on the test device

Recorded from the device console: **Microsoft Windows, version 10.0.26300.9974**.

Still to read on the device (read only):

```powershell
Get-CimInstance Win32_OperatingSystem | Select Caption,Version,BuildNumber,OSArchitecture
Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon" | Select Shell,AutoRestartShell
```

Windows 11 Home and Pro do not have Shell Launcher. The `Winlogon\Shell` value is the path on those editions.

## Measured on the Surface (2026-12-22)

From the M0 probe:

- Touch and pen: `SM_DIGITIZER = 0xc5`, integrated touch and pen present, multi-input and ready.
- `SM_MAXIMUMTOUCHES = 10`.
- `SM_TABLETPC = 1`.
- `SM_CONVERTIBLESLATEMODE`: 1 with the Type Cover attached, 0 when detached.
- Type Cover device signature: `VID_045E&PID_09C0` (10 HID collections + 1 USB node).

From the M1 shell host (release exe, copied to local disk and run from `C:\Users\levil\Downloads`):

- `aura-shell.exe --smoke-test 3` ran cleanly. Exit code 0.
- Per-monitor DPI v2 awareness was accepted (`per_monitor_dpi_v2=true`).
- The host window reported **2736 x 1824** (the native display resolution).
- Config created at `%LOCALAPPDATA%\AURA\config.toml`; log at `%LOCALAPPDATA%\AURA\logs\aura-shell.log`.
- Startup entry round trip worked: `--install-startup`, `--startup-status`, `--uninstall-startup` (entry removed after the test).
- The exe cannot run from the NAS share (Windows returns "Permission denied"). Copy it to a local folder first.
- Not yet checked on the device: interactive window close with Esc, and the log file contents.

## Runtime checks to do first on the device

```text
aura-probe.exe all          > sp6_all.txt
aura-probe.exe devices HID  > sp6_hid_attached.txt
# detach the Type Cover, wait 5 s
aura-probe.exe devices HID  > sp6_hid_detached.txt
aura-probe.exe touch
# attach the Type Cover, wait 5 s
aura-probe.exe devices HID  > sp6_hid_attached2.txt
```

Compare the files. The device IDs that appear only when the cover is attached are the Type Cover signature for `TYPE_COVER_DETECTION.md`.

## Performance goals (not measured)

| Metric | Goal |
|---|---|
| Frame rate during animation | 60 FPS where possible |
| Touch to visual feedback | under 16 ms target |
| Home transition | 250-350 ms |
| Cold shell start | under 3 s target |
| Idle CPU / GPU | as close to zero as possible |

Measure with the high, balanced, and battery-saver profiles on the UHD 620. Numbers go into `PERFORMANCE_BUDGET.md`.

## Graphics profile defaults for this device

- Default: Balanced.
- Battery saver or GPU pressure: fewer blur layers, no dynamic shadows.
- Never blur full screen every frame. Blur is cached and shared.
