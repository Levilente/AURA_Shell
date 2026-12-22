# AURA

AURA is a touch-first Windows shell replacement written in Rust. The reference target is the Surface Pro 6. The full plan is in [AURA_MASTERPLAN.md](AURA_MASTERPLAN.md).

Status: **M0 (feasibility audit) in progress.** Nothing is installed and no shell setting is changed yet.

## Layout

```text
AURA_MASTERPLAN.md          product and engineering plan
docs/
  ARCHITECTURE.md           planned modules and tracker design
  M0_AUDIT.md               dev PC facts and probe results
  WINDOWS_COMPATIBILITY.md  shell replacement paths and Explorer dependencies
  SURFACE_PRO_6_PROFILE.md  test device profile and first-run checks
  TYPE_COVER_DETECTION.md   cover detection plan
  TABLET_NAVIGATION_AND_BACK_COMPATIBILITY.md  gesture pill, edge Back, arbitration
  APP_PRESENTATION_COMPATIBILITY.md  immersive launch and app matrix
  SHELL_RECOVERY.md         backup and restore rules
  PERFORMANCE_BUDGET.md     targets and results log
  TEST_PLAN.md              device capture steps and test matrix
  ROADMAP.md                milestones M0-M11 (includes M5A)
prototypes/aura-probe/      M0 Rust probe (windows-rs)
```

## Probe

```bash
cd prototypes/aura-probe
cargo build
./target/debug/aura-probe.exe all          # touch metrics, HID/USB devices, windows
./target/debug/aura-probe.exe list         # top-level windows
./target/debug/aura-probe.exe watch 8      # follow window events for 8 seconds
./target/debug/aura-probe.exe touch        # touch, pen, tablet metrics
./target/debug/aura-probe.exe devices HID  # present HID devices
```

It only reads. It changes no system setting.

## Safety

Do not edit `explorer.exe`, and do not change the `Winlogon\Shell` value until the restore script is tested. See [docs/SHELL_RECOVERY.md](docs/SHELL_RECOVERY.md).
