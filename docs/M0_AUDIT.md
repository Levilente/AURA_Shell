# M0 Audit — Development PC

Date: 2026-12-22. This is the machine where AURA is built. The Surface Pro 6 is the test device.

## Machine facts (measured)

| Item | Value |
|---|---|
| OS | Microsoft Windows 11 Pro, version 10.0.26300, 64-bit |
| Model | GIGABYTE G5 KD (laptop) |
| CPU | 11th Gen Intel Core i5-11400H, 6 cores |
| RAM | 34,128,322,560 bytes (~31.8 GiB) |
| GPU | Intel UHD Graphics, NVIDIA GeForce RTX 3060 Laptop GPU |
| Display | 1920 x 1080 (plus a "SudoMaker Virtual Display Adapter" at 1280 x 800) |
| Input | Mouse, touchpad, keyboards. No touchscreen. No pen. No Type Cover. |
| Toolchain | rustc 1.100.1, cargo 1.100.1, stable-x86_64-pc-windows-msvc |
| Shell config | `HKLM\...\CurrentVersion\Winlogon\Shell = explorer.exe`, `AutoRestartShell = 1` |

## Hardware limits on this PC

The probe gave these values:

- `SM_DIGITIZER = 0x0`: no touch and no pen hardware.
- `SM_MAXIMUMTOUCHES = 0`.
- `SM_TABLETPC = 0`.
- `SM_CONVERTIBLESLATEMODE = 0`. On a desktop or laptop this value is not a keyboard signal. Do not trust it here.
- 18 HID devices and 19 USB devices. All are USB or vendor devices (ELAN touchpad, keyboards).

Result: touch, pen, rotation, and Type Cover behavior cannot be verified on this PC. Build them here. Test them on the Surface Pro 6.

## Shell replacement limits on this PC

- Shell Launcher works only on Enterprise, Education, and IoT Enterprise. Windows 11 Pro does not have it.
- On Pro, the only supported path is the `Winlogon\Shell` value. It applies at the next sign-in and needs admin rights.
- No shell configuration on this PC was changed. The shell is still `explorer.exe`.

## UI framework benchmark status

Not started. It needs a GPU and a screen. The Surface Pro 6 with Intel UHD 620 is the reference target. Run the same benchmark on this PC and on the Surface.

## Prototype result: window tracking

`prototypes/aura-probe` (Rust, `windows` crate 0.61.3) built and ran:

- `list` found 5 top-level windows and mapped each one to its process name (Chrome, Freebuff, Settings, TextInputHost).
- `watch 7` saw a real Notepad window: `SHOW`, `FOREGROUND`, `HIDE`, `DESTROY`.
- It also saw about 30 untitled `DESTROY` events from hidden helper windows.

Conclusion: `EnumWindows` + `SetWinEventHook` is enough to find and track real application windows. The tracker needs two layers before M5: a window filter and an event debounce.

## Surface Pro 6 probe results (partial)

From the first `aura-probe touch` runs on the Surface Pro 6 (Windows 11, build 10.0.26300.9974):

| Metric | Type Cover attached | Type Cover detached |
|---|---|---|
| `SM_DIGITIZER` | `0xc5` | `0xc5` |
| integrated touch | true | true |
| integrated pen | true | true |
| multi input | true | true |
| ready | true | true |
| `SM_MAXIMUMTOUCHES` | 10 | 10 |
| `SM_TABLETPC` | 1 | 1 |
| `SM_CONVERTIBLESLATEMODE` | 1 (laptop) | 0 (slate / tablet) |
| `SM_REMOTESESSION` | 0 | 0 |

What this shows:

- Touch and pen hardware is present and reported as ready.
- The digitizer metrics do not change when the Type Cover attaches or detaches.
- `SM_CONVERTIBLESLATEMODE` does change with the Type Cover on this device: 1 with the cover attached, 0 after detach. The firmware reports the posture.
- The PnP presence check stays the primary Type Cover signal. `SM_CONVERTIBLESLATEMODE` can be a second check.

Type Cover device capture (the 6 files are in `prototypes/aura-probe/`, ignored by git):

| State | HID devices | USB devices |
|---|---|---|
| Type Cover attached | 28 | 4 |
| Type Cover detached | 18 | 3 |
| Type Cover attached again | 28 | 4 |

The extra nodes are the Type Cover: `VID_045E&PID_09C0` (10 HID collections + 1 USB node). The signature is the same on re-attach. See `TYPE_COVER_DETECTION.md` for the full list and the detection rule.

Still open:

- Real touch, pen, and rotation tests are not done yet.
- Cover timing, sleep/resume, and partial attach are not tested yet.

## Next M0 tasks

1. Write `ARCHITECTURE.md` (done in this pass).
2. On the Surface: Type Cover signature captured (done).
3. On the Surface: test real touch, pen, rotation, and sleep/resume.
4. On the Surface: test AUMID launch, file dialogs, and toast notifications without Explorer.
5. Benchmark candidate UI frameworks on both PCs.
6. Test the shell switch and restore script in a test user account.
