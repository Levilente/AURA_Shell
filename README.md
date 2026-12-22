# AURA

AURA is a touch-first Windows shell replacement written in Rust. The reference target is the Surface Pro 6. The full plan is in [AURA_MASTERPLAN.md](AURA_MASTERPLAN.md).

Status: **M1 (core shell foundation) in progress.** AURA runs in **Standard Shell Mode** only: a normal app next to `explorer.exe`. No shell registry value is changed. Explorer stays as the fallback. Full Shell Mode is planned for M10 and needs a tested restore path first.

## Layout

```text
AURA_MASTERPLAN.md          product and engineering plan
Cargo.toml                  workspace for crates/aura-*
crates/
  aura-config/              versioned config, migration, validation
  aura-platform/            Win32 wrappers: DPI, single instance, startup entry
  aura-shell/               shell host: host window, logging, diagnostics, lifecycle
docs/
  ARCHITECTURE.md           modules and tracker design
  M0_AUDIT.md               dev PC facts and probe results
  WINDOWS_COMPATIBILITY.md  shell replacement paths and Explorer dependencies
  SURFACE_PRO_6_PROFILE.md  test device profile and first-run checks
  TYPE_COVER_DETECTION.md   cover detection and measured signature
  TABLET_NAVIGATION_AND_BACK_COMPATIBILITY.md  gesture pill, edge Back, arbitration
  APP_PRESENTATION_COMPATIBILITY.md  immersive launch and app matrix
  SHELL_RECOVERY.md         backup and restore rules
  PERFORMANCE_BUDGET.md     targets and results log
  TEST_PLAN.md              device capture steps and test matrix
  ROADMAP.md                milestones M0-M11 (includes M5A)
prototypes/aura-probe/      M0 Rust probe (windows-rs)
```

## Build and run (M1 shell host)

```bash
cargo build
cargo test -p aura-config
./target/debug/aura-shell.exe                    # host window; Esc closes it
./target/debug/aura-shell.exe --smoke-test 3     # open host, close after 3 s
./target/debug/aura-shell.exe --install-startup  # HKCU Run entry; starts with Explorer at sign-in
./target/debug/aura-shell.exe --startup-status
./target/debug/aura-shell.exe --uninstall-startup
```

- Config: `%LOCALAPPDATA%\AURA\config.toml` (created on first run, schema version 1, old files backed up before migration).
- Logs: `%LOCALAPPDATA%\AURA\logs\aura-shell.log`; crash reports `crash-*.log` in the same folder.
- The startup entry uses `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. It needs no admin rights.

## Probe (M0)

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

Do not edit `explorer.exe`. Do not change the `Winlogon\Shell` value until the restore script is tested. Standard Shell Mode keeps Explorer as the fallback. See [docs/SHELL_RECOVERY.md](docs/SHELL_RECOVERY.md).
