# Type Cover Detection

Status: plan and research. Partial Surface Pro 6 data captured (touch metrics and posture). Device ID lists pending.

## What Windows does, and what it does not do

- Windows tablet mode is driven by `ConvertibleSlateMode`, not by keyboard presence. Microsoft says a Bluetooth keyboard is not a valid trigger for tablet mode.
- `SM_CONVERTIBLESLATEMODE` is therefore not a Type Cover signal. It is 0 on many desktops. Do not use it alone.
- The Type Cover is a real PnP keyboard device (HID). When it attaches, its device nodes appear. When it detaches, they go away.

## Chosen approach

Detect the cover as a device, not as "any keyboard":

1. On the Surface, run `aura-probe devices HID` with the cover attached and detached.
2. Save the device IDs that exist only when the cover is attached. Those IDs (or their hardware IDs / PnP instance paths) are the signature.
3. At runtime, register for device notifications with `CM_Register_Notification` (no window needed) for keyboard / HID interfaces. Also listen for `WM_DEVICECHANGE` with `DBT_DEVNODES_CHANGED` as a backup.
4. On each event, check whether a signature device is present. Confirm the new state after a short delay.
5. Ignore USB and Bluetooth keyboards unless they match the signature. A generic keyboard must not force Desktop UI.

## Robustness rules (from the masterplan)

- Debounce: cover state must stay the same for about 1.5 s before it counts.
- Coalesce burst events. The M0 probe showed Windows sends bursty device and window events.
- Re-check state after sleep or resume, and after display or orientation changes.
- Low-cost periodic reconciliation (for example every 30 s) only as a fallback.
- Log why a switch happened: old state, new state, event source, wait time.

## User settings

- Automatic (default): attached = Desktop UI, detached = Tablet UI.
- Tablet preferred, Desktop preferred, Manual only.
- Optional: switch only when idle, ask first, delay in seconds, skip during full screen or presentation.
- Manual override lasts until the next hardware change or until sign-in (user choice).

## Surface Pro 6 data so far

Measured on the Surface Pro 6 (Windows 11, build 10.0.26300.9974) with `aura-probe touch`:

- Type Cover attached: `SM_CONVERTIBLESLATEMODE = 1` (laptop).
- Type Cover detached: `SM_CONVERTIBLESLATEMODE = 0` (slate / tablet).
- `SM_DIGITIZER` stayed `0xc5` in both states. Touch and pen do not change with the cover.

So on this device `SM_CONVERTIBLESLATEMODE` does follow the Type Cover. It is a useful second signal. The device presence check stays the primary signal, because it names the exact Type Cover device and ignores other keyboards.

## Type Cover device signature (measured)

From the `aura-probe devices HID` and `devices USB` runs on the Surface Pro 6, Type Cover attached vs. detached:

Attached only (all 10 HID collections):

```text
HID\VID_045E&PID_09C0&Col01\6&1c2aa645&0&0000
HID\VID_045E&PID_09C0&Col02\6&1c2aa645&0&0001
HID\VID_045E&PID_09C0&Col03\6&1c2aa645&0&0002
HID\VID_045E&PID_09C0&Col04\6&1c2aa645&0&0003
HID\VID_045E&PID_09C0&Col05\6&1c2aa645&0&0004
HID\VID_045E&PID_09C0&Col06\6&1c2aa645&0&0005
HID\VID_045E&PID_09C0&Col07\6&1c2aa645&0&0006
HID\VID_045E&PID_09C0&Col08\6&1c2aa645&0&0007
HID\VID_045E&PID_09C0&Col09\6&1c2aa645&0&0008
HID\VID_045E&PID_09C0&Col0A\6&1c2aa645&0&0009
```

Attached only (USB node):

```text
USB\VID_045E&PID_09C0\5&2c705bfe&0&7
```

What the diff shows:

- Device counts: 28 HID / 4 USB attached, 18 HID / 3 USB detached. The difference is exactly the Type Cover nodes.
- All 10 HID collections and the USB node come and go together. No partial attach was seen in this capture.
- The instance paths are the same after detach and re-attach (`6&1c2aa645`). The signature is stable across attach cycles.
- Other devices did not change: Intel HID over I2C (`VEN_8086&DEV_9D3E`), Surface HID (`MSHW0125`), Bluetooth (`Vid_8087&Pid_0AC2`), the Qualcomm/other USB device (`VID_1286&PID_204C`), and the Microsoft USB device `VID_045E&PID_0306`.
- `VID_045E&PID_0306` is not the cover. It stayed present when the cover was detached.

## Detection rule

- Cover attached = a present device ID starts with `HID\VID_045E&PID_09C0&` or `USB\VID_045E&PID_09C0\`.
- Match the vendor and product ID (`VID_045E&PID_09C0`), not the full instance path. The path can change after a firmware or driver update.
- Use only the present device list (`CM_GETIDLIST_FILTER_PRESENT`). The 10 HID collections are one logical cover.
- Generic USB or Bluetooth keyboards have other IDs. They do not match.
- `SM_CONVERTIBLESLATEMODE` stays a second check (1 = attached, 0 = detached on this device).

## Open questions for the Surface test

- [answered] The IDs include the vendor and product: `VID_045E&PID_09C0`.
- [answered] The cover is 10 HID collections plus 1 USB node. All appeared together in this capture.
- How long does Windows take to report attach and detach? (Not measured yet. The probe ran on a 5 s wait, but did not time the event.)
- What changes after sleep or resume with the cover attached? (Not measured yet.)
- Does the firmware expose a posture signal that is better than device presence? (Answered in part: `SM_CONVERTIBLESLATEMODE` follows the cover on this device. Device presence names the exact cover, so it stays the primary signal.)
- Does a cover with a different firmware or SKU use the same PID? Test with another cover if one is available.
