# Tablet Navigation and Back Compatibility

Status: design for M5A. No implementation yet. All behavior must be tested on the Surface Pro 6.

## Parts

1. Bottom gesture pill and its activation zone.
2. Left and right edge Back swipe with reversible preview.
3. Gesture arbitration service (who owns the touch).
4. Capability-based Back routing (what Back does in the foreground app).

## Bottom gesture pill

| Gesture | Action | Notes |
|---|---|---|
| Short swipe up from bottom zone | Home | Commit after distance, direction, and velocity check |
| Swipe up, then hold | Recent Apps | Hold threshold in ms, configurable |
| Horizontal swipe along bottom zone | Switch recent app | Only when history is unambiguous |
| Tap on pill | Home (optional) | Off by default; can conflict with app touches |
| Long press on pill | Multitasking overview or user action | Configurable |

Rules:
- The activation zone is a narrow strip at the physical bottom edge. It must not overlap app controls above it.
- The pill is visible on Home, App Drawer, Recent Apps, and AURA surfaces.
- In an app it may auto-hide after an idle delay. Its activation zone stays reachable.
- Settings: sensitivity, always visible, left/right-handed layout, onboarding hint on first use, accessibility.

## Edge Back swipe

- Inward swipe from left or right edge. Each edge can be disabled. Width and sensitivity are configurable.
- Preview follows the finger. Release early or return to the edge: cancel, no app state change.
- Commit only after direction, distance, velocity, and confidence checks pass.

### Back routing (capability profile)

Each application gets a profile with a state:

| State | Meaning | Action on Back |
|---|---|---|
| `NativeBack` | App exposes a safe, documented navigation path we can use | Call it |
| `VerifiedAdapter` | AURA has a tested adapter for this app family | Use the adapter |
| `UserConfigured` | User mapped an action for this app | Run the user action |
| `NoSafeBack` | No safe path known | Show a short non-destructive hint |

Rules:
- Never send `Escape` or `Alt+Left` blindly. They can close dialogs, cancel work, or trigger unknown commands.
- Never close an app, kill a process, or dismiss an unknown dialog as "Back".
- AURA's own surfaces define their own Back history.
- The profile stores confidence, source, and notes. Default state is conservative: `NoSafeBack` until tested.
- Win32 has no general Back concept. UWP apps have `SystemNavigationManager.BackRequested`. Treat UWP as a candidate for `NativeBack`, but verify on the device first.

## Gesture arbitration

Priority, highest first:

1. Secure desktop, credential UI, UAC prompts: AURA never intercepts.
2. System dialogs, exclusive games, remote desktop, presentations: global gestures off unless the user asks.
3. Active pen or drawing input, explicit app pointer capture: app wins.
4. Known app-owned edge gestures (from the profile): app wins.
5. AURA edge zones and pill: AURA handles.

Also:
- Temporary suppression per app, per session, or by a quick user action.
- No interference with keyboard shortcuts or normal mouse use.
- Log rejected, cancelled, and adapted gestures. No keystroke or content capture.

## Open questions for M5A

- How does our gesture layer see touches over other apps' windows: low-level mouse hook, `Raw Input`, or touch injection? Must not break app touch. Test on the Surface.
- Does a full-screen Win32 window let the bottom-edge zone work after auto-hide?
- Which UWP apps deliver Back through `SystemNavigationManager` to a shell we control?
- How much latency does a low-level input hook add? Measure against the 16 ms target.
