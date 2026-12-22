# Performance Budget

Status: partially measured. The dev PC render loop is measured (see the results log). Surface Pro 6 numbers are still open.

## Targets

| Area | Goal | How to measure |
|---|---|---|
| UI frame rate | 60 FPS where possible | frame times while scrolling home and opening apps |
| Touch to feedback | under 16 ms | pointer event time to first drawn frame |
| Home transition | 250-350 ms | timer around a scripted transition |
| Cold shell start | under 3 s | sign-in to first usable frame |
| Idle CPU | near 0% | Task Manager / ETW over 60 s with no input |
| Idle GPU | near 0% | GPU engine counters, same period |
| Memory | budget per module | private working set per module |
| Battery | no drain when idle | battery report over 1 hour idle vs Explorer |

## Profiles

| Profile | Blur | Shadows | Animations |
|---|---|---|---|
| High | full layered glass | dynamic | full |
| Balanced (default) | simplified blur, fewer layers | optimized | key transitions kept |
| Battery saver | minimal | off | reduced, event-driven updates |

Switch profile automatically on battery saver or GPU pressure. Allow manual choice in Settings.

## Rules

- Cache blur regions. Share backdrop samples. No full-screen blur every frame.
- Render only dirty regions where practical.
- Measure before and after each optimization. Record the numbers here.
- A visual effect that breaks text readability or frame rate is removed, not tuned forever.

## Results log

| Date | Device | Build | Metric | Value | Notes |
|---|---|---|---|---|---|
| 2026-12-22 | Dev PC, Intel UHD Graphics, DX12, 1920x1080 | aura-shell 0.1.0 release, M2 | Render loop, Balanced profile (8 blur taps, 2 glass layers, shadows on, vsync off) | 129.4 fps; avg 7.73 ms; p95 15.19 ms; max 31.62 ms | `aura-shell --bench 5`; 647 frames in 5.00 s; dark theme; 1920x1080 |
| 2026-12-22 | Dev PC, Intel UHD Graphics, DX12, 1920x1080 | aura-shell 0.1.0 debug, M2 | Reveal animation (0.45 s ease-out, 16 ms timer) | 0.72 s wall time, timer stops when done | smoke test; includes first-frame shader compile |
| 2026-12-22 | Dev PC, Intel UHD Graphics, DX12, 1920x1080 | aura-shell 0.1.0 release, M3 | Render loop with Home UI: glass layers plus text atlas and shapes (128 Start Menu apps, 12 tiles) | 124.2 fps; avg 8.04 ms; p95 16.59 ms; max 31.17 ms | `aura-shell --bench 3`; 373 frames in 3.00 s; Balanced; dark theme; with M2 sample panel |
| 2026-12-22 | Dev PC, Intel UHD Graphics, DX12, 1920x1080 | aura-shell 0.1.0 release, M3 | Home UI with pages, sample panel removed (one glass layer: dock) | 178.8 fps; avg 5.59 ms; p95 11.57 ms; max 29.75 ms | `aura-shell --bench 3`; 538 frames in 3.01 s; Balanced; dark theme |
| - | Surface Pro 6, Intel UHD 620, 2736x1824 | - | Render loop, Balanced profile | not measured yet | run `aura-shell.exe --bench 5` and copy the line here |
