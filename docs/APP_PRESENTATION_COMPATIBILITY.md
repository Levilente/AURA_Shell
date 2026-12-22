# App Presentation Compatibility

Status: design for M5A. No implementation yet. The matrix below starts empty and fills only with test evidence.

## Presentation modes

| Mode | What AURA does | Distinction |
|---|---|---|
| `Immersive` (default in Tablet UI) | Maximizes the real HWND and hides AURA taskbar/chrome. The bottom gesture zone stays reachable. | Not the same as app-native full screen |
| `Maximized` | Sends the normal maximize to the real window | Normal Windows maximize |
| `Windowed` | Restores the app's own window size | User choice |
| `AppDefault` | No AURA change | For apps that manage their own window |

Terms must stay separate in code and UI:

1. **Maximized HWND**: normal Windows maximized state.
2. **AURA immersive**: AURA hides its own chrome around a maximized window. It does not restyle the app.
3. **App-native full screen**: the app's own mode (games, video, F11). AURA does not resize or restyle it.

## Launch flow (Tablet UI)

1. User starts the app from Home or the App Drawer.
2. Window tracker waits for the new top-level HWND (with timeout).
3. Check the app profile before any window change:
   - App is in its own full screen or exclusive mode: do nothing.
   - App is a game, video player, presentation, or remote desktop: do nothing by default.
   - App refuses maximize or has unusual styles: fall back and log a diagnostic.
4. Apply the preferred presentation: immersive by default, then maximize.
5. Remember the window's earlier state for the Desktop UI switch.
6. If the app opens more windows: show the primary window; list the rest in Recent Apps.

## Hard rules

- No undocumented window tricks, no destructive style removal, no focus stealing.
- Never fake full screen with a screenshot or an overlay that hides failure.
- Elevated and protected windows keep normal Windows behavior.
- Mode switch restores each window to its saved state per mode.

## Compatibility matrix (to fill on the Surface Pro 6)

Columns: app, class, window style notes, launch in Tablet UI, immersive result, back to Desktop result, issues, workaround.

| App | Type | Immersive result | Notes |
|---|---|---|---|
| Notepad | Win32 / packaged | not tested | |
| File Explorer | Win32 | not tested | |
| Settings | UWP (ApplicationFrameHost) | not tested | |
| Microsoft Store | UWP | not tested | |
| Calculator | UWP | not tested | |
| Edge | Win32 | not tested | |
| Chrome | Win32 | not tested | |
| A full-screen game | Win32 / exclusive | not tested | must not be touched |
| Remote Desktop | Win32 | not tested | |

## Diagnostics

For each launch that falls back, log:

- process name and class
- window styles and min/max size limits
- the rule that blocked the change
- what was done instead

Keep this log local. Do not record screen or document content.
