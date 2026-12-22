<#
.SYNOPSIS
    Restore Winlogon\Shell and Winlogon\AutoRestartShell from a backup file.

.DESCRIPTION
    Reads the backup made by shell_backup.ps1 and puts Shell and
    AutoRestartShell back. It needs an elevated prompt for the real HKLM key.
    Sign out and sign in again after a restore so Windows starts Explorer.

    -DryRun prints what would change and writes nothing.
    -SelfTest runs the real backup and restore functions against a scratch
    key under HKCU and deletes the scratch key afterwards. No system shell
    value is touched. Use it to prove the restore logic works.

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File shell_restore.ps1 -SelfTest

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File shell_restore.ps1 -DryRun
#>
param(
    [string]$KeyPath = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon',
    [string]$BackupPath = (Join-Path $env:ProgramData 'AURA\shell-backup.json'),
    [switch]$DryRun,
    [switch]$SelfTest
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Get-ShellState {
    param([string]$Path)
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Registry key not found: $Path"
    }
    $item = Get-ItemProperty -LiteralPath $Path
    $shellValue = $item.PSObject.Properties['Shell']
    if ($null -eq $shellValue -or $null -eq $shellValue.Value) {
        throw "Value 'Shell' not found under $Path"
    }
    $autoValue = $item.PSObject.Properties['AutoRestartShell']
    $auto = $null
    if ($null -ne $autoValue -and $null -ne $autoValue.Value) {
        $auto = [int]$autoValue.Value
    }
    [pscustomobject]@{
        Shell            = [string]$shellValue.Value
        AutoRestartShell = $auto
    }
}

function Set-ShellState {
    param(
        [string]$Path,
        [string]$Shell,
        [Nullable[int]]$AutoRestartShell
    )
    if (-not (Test-Path -LiteralPath $Path)) {
        New-Item -Path $Path -Force | Out-Null
    }
    Set-ItemProperty -LiteralPath $Path -Name 'Shell' -Value $Shell -Type String
    if ($null -ne $AutoRestartShell) {
        Set-ItemProperty -LiteralPath $Path -Name 'AutoRestartShell' -Value ([int]$AutoRestartShell) -Type DWord
    }
}

function Save-ShellBackup {
    param([string]$Path, [string]$OutFile)
    $state = Get-ShellState -Path $Path
    $backup = [pscustomobject]@{
        created_utc      = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
        computer         = $env:COMPUTERNAME
        KeyPath          = $Path
        Shell            = $state.Shell
        AutoRestartShell = $state.AutoRestartShell
    }
    $backup | ConvertTo-Json | Set-Content -LiteralPath $OutFile -Encoding UTF8
    $backup
}

function Read-ShellBackup {
    param([string]$File)
    if (-not (Test-Path -LiteralPath $File)) {
        throw "Backup file not found: $File. Run shell_backup.ps1 first."
    }
    $backup = Get-Content -LiteralPath $File -Raw | ConvertFrom-Json
    if ($null -eq $backup.Shell -or [string]::IsNullOrWhiteSpace([string]$backup.Shell)) {
        throw "Backup file has no Shell value: $File"
    }
    $backup
}

function Test-Admin {
    $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
    $principal = New-Object Security.Principal.WindowsPrincipal($identity)
    $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
}

if ($SelfTest) {
    # Exercise the same functions on a scratch key under HKCU. HKLM is not touched.
    $testKey = 'HKCU:\Software\AURAShellScriptTest'
    $testFile = Join-Path $env:TEMP ("aura-shell-selftest-{0}.json" -f $PID)
    try {
        if (Test-Path -LiteralPath $testKey) { Remove-Item -LiteralPath $testKey -Recurse -Force }
        New-Item -Path $testKey -Force | Out-Null
        Set-ShellState -Path $testKey -Shell 'explorer.exe' -AutoRestartShell 1

        $saved = Save-ShellBackup -Path $testKey -OutFile $testFile
        if ($saved.Shell -ne 'explorer.exe' -or $saved.AutoRestartShell -ne 1) {
            throw "Self-test backup read wrong values"
        }

        # Simulate a changed shell, then restore.
        Set-ShellState -Path $testKey -Shell 'C:\Fake\aura-shell.exe' -AutoRestartShell 0
        $backup = Read-ShellBackup -File $testFile
        Set-ShellState -Path $testKey -Shell ([string]$backup.Shell) -AutoRestartShell ([Nullable[int]]$backup.AutoRestartShell)

        $after = Get-ShellState -Path $testKey
        if ($after.Shell -ne 'explorer.exe' -or $after.AutoRestartShell -ne 1) {
            throw "Self-test restore failed: Shell=$($after.Shell) AutoRestartShell=$($after.AutoRestartShell)"
        }
        Write-Host "SELFTEST PASS: backup -> change -> restore round trip on scratch key $testKey"
        Write-Host "  restored Shell = $($after.Shell), AutoRestartShell = $($after.AutoRestartShell)"
    }
    catch {
        Write-Host "SELFTEST FAIL: $($_.Exception.Message)"
        exit 1
    }
    finally {
        if (Test-Path -LiteralPath $testKey) { Remove-Item -LiteralPath $testKey -Recurse -Force }
        if (Test-Path -LiteralPath $testFile) { Remove-Item -LiteralPath $testFile -Force }
    }
    exit 0
}

$backup = Read-ShellBackup -File $BackupPath
$shell = [string]$backup.Shell
$auto = $null
if ($null -ne $backup.AutoRestartShell) { $auto = [int]$backup.AutoRestartShell }

if ($DryRun) {
    Write-Host "DRY RUN: no registry change. Restore would write to $KeyPath"
    Write-Host "  Shell            = $shell"
    Write-Host "  AutoRestartShell = $auto"
    return
}

if ($KeyPath -like 'HKLM:*' -and -not (Test-Admin)) {
    throw "Restoring the real shell key needs an elevated (Administrator) prompt. Open PowerShell as Administrator and run this script again."
}

Set-ShellState -Path $KeyPath -Shell $shell -AutoRestartShell ([Nullable[int]]$auto)
Write-Host "Shell restored from $BackupPath"
Write-Host "  Shell            = $shell"
Write-Host "  AutoRestartShell = $auto"
Write-Host "Sign out and sign in again to start Explorer with the restored values."
