# AURA

AURA is a touch-first Windows shell replacement written in Rust. The reference target is the Surface Pro 6. The full plan is in [AURA_MASTERPLAN.md](AURA_MASTERPLAN.md).

Status: **M0 close-out on the Surface; M1 built; M2 (visual engine) in progress.** AURA runs in **Standard Shell Mode** only: a normal app next to `explorer.exe`. No shell registry value is changed. Explorer stays as the fallback. Full Shell Mode is planned for M10 and needs a tested restore path first.

## Layout

```text
AURA_MASTERPLAN.md          product and engineering plan
Cargo.toml                  workspace for crates/aura-*
crates/
  aura-config/              versioned config, migration, validation (schema v2)
  aura-platform/            Win32 wrappers: DPI, single instance, startup entry
  aura-ui/                  design system: themes, glass materials, animation, profiles, wgpu renderer
  aura-shell/               shell host: host window, logging, diagnostics, lifecycle
scripts/
  shell_backup.ps1          read Winlogon shell values and write a backup file
  shell_restore.ps1         restore from backup; -DryRun, -SelfTest
docs/
  M0_EXIT.md                M0 exit review and open device items
  ARCHITECTURE.md           modules, UI framework decision, tracker design
  M0_AUDIT.md               dev PC facts and probe results
  WINDOWS_COMPATIBILITY.md  shell replacement paths and Explorer dependencies
  SURFACE_PRO_6_PROFILE.md  test device profile and measured facts
  TYPE_COVER_DETECTION.md   cover detection and measured signature
  TABLET_NAVIGATION_AND_BACK_COMPATIBILITY.md  gesture pill, edge Back, arbitration
  APP_PRESENTATION_COMPATIBILITY.md  immersive launch and app matrix
  SHELL_RECOVERY.md         backup and restore rules and scripts
  PERFORMANCE_BUDGET.md     targets and measured numbers
  TEST_PLAN.md              device capture steps and test matrix
  ROADMAP.md                milestones M0-M11 (includes M5A)
prototypes/aura-probe/      M0 Rust probe (windows-rs)
```

## Build and run

```bash
cargo build
cargo test --workspace
./target/debug/aura-shell.exe                    # host window with GPU renderer; Esc closes it
./target/debug/aura-shell.exe --smoke-test 3     # open host, close after 3 s
./target/debug/aura-shell.exe --bench 5          # render benchmark (1-30 s), prints fps and frame times
./target/debug/aura-shell.exe --install-startup  # HKCU Run entry; starts with Explorer at sign-in
./target/debug/aura-shell.exe --startup-status
./target/debug/aura-shell.exe --uninstall-startup
```

- Config: `%LOCALAPPDATA%\AURA\config.toml` (schema v2: theme, performance_profile, reduced_transparency; old files backed up before migration).
- Logs: `%LOCALAPPDATA%\AURA\logs\aura-shell.log`; crash reports `crash-*.log` in the same folder.
- Renderer: wgpu on DX12 (falls back to GDI paint if GPU init fails). Theme and profile come from config.
- The startup entry uses `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. It needs no admin rights.
- A prebuilt release exe is in `bin\aura-shell.exe` on the NAS. Copy it to a local disk before running; the NAS share blocks exe files.

## Shell backup scripts

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\shell_backup.ps1 -DryRun
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\shell_restore.ps1 -SelfTest
```

See [docs/SHELL_RECOVERY.md](docs/SHELL_RECOVERY.md).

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
