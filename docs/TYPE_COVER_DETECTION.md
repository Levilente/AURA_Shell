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

Still missing: the HID and USB device lists with the cover attached and detached. Without them there is no device signature yet.

## Open questions for the Surface test

- Do the cover device IDs include the vendor (for example `MSHW` or `VID_045E`) or only generic HID IDs?
- Does the cover enumerate as one device or several? Does a partial attach create a false "attached" state?
- How long does Windows take to report attach and detach?
- What changes after sleep or resume with the cover attached?
- Does the firmware expose a posture signal that is better than device presence?
