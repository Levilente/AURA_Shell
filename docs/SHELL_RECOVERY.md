# Shell Recovery

Rule: AURA must never leave the device without a working way back to Explorer.

## Current state

No shell setting has been changed. The shell is still `explorer.exe`.

## Scripts

- `scripts/shell_backup.ps1` reads `Winlogon\Shell` and `Winlogon\AutoRestartShell` and writes `C:\ProgramData\AURA\shell-backup.json`. An old backup is kept as `.bak-<time>`. It changes nothing. `-DryRun` prints the values and writes no file.
- `scripts/shell_restore.ps1` puts both values back from the backup file. It needs an elevated prompt for the real HKLM key. `-DryRun` shows what would change. `-SelfTest` runs the real backup and restore functions against a scratch key under HKCU (`HKCU:\Software\AURAShellScriptTest`), then deletes it. It does not touch HKLM.
- Tested on the dev PC (2026-12-22): `shell_backup.ps1 -DryRun` printed `Shell = explorer.exe`, `AutoRestartShell = 1`; `shell_restore.ps1 -SelfTest` passed; the scratch key was removed. Not yet run against the real shell values on the Surface.

## Before the first shell change (mandatory)

1. Read and save the current values:
   - `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon\Shell`
   - `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon\AutoRestartShell`
   - any Shell Launcher configuration, if the edition has it
2. Write a restore script that puts the saved values back.
3. Test the restore script before using AURA as the shell.
4. Keep a second admin account on the device.
5. Have a Windows install USB at hand (WinRE) in case sign-in fails.

## Recovery paths if Explorer does not start

- Ctrl+Alt+Del still works. Open Task Manager, then File, then Run new task: `regedit.exe` or `cmd.exe`.
- From there, restore the `Shell` value and sign out and in again.
- Sign in with the second admin account and run the restore script.
- Safe Mode uses the same `Winlogon\Shell` value, so Safe Mode alone may not bring Explorer back. Do not count on it.
- Win+R does not work when Explorer is not the shell.

## Watchdog and logging (M10)

- The installer backs up the shell config before enabling Full Shell Mode.
- A watchdog restarts AURA after a crash where that is safe. Repeated crashes fall back to Explorer.
- Structured recovery logs go to the user's local app data folder, not inside the project.
- The uninstaller restores the original shell config.

## Confirmation gate

The installer must explain edition limits and ask for clear confirmation before Full Shell Mode. Standard Shell Mode needs no registry change.
