<#
.SYNOPSIS
    Read the current Windows shell configuration and save a backup file.

.DESCRIPTION
    Reads Winlogon\Shell and Winlogon\AutoRestartShell (read only) and writes
    a JSON backup. The default backup path is C:\ProgramData\AURA\shell-backup.json.
    This script changes nothing. Keep the backup file safe.

.PARAMETER KeyPath
    Registry key to read. The default is the real Winlogon key.
    Tests can point this to a scratch key.

.PARAMETER BackupPath
    Where to write the backup JSON.

.PARAMETER DryRun
    Print the backup content and do not write the file.

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File shell_backup.ps1 -DryRun
#>
param(
    [string]$KeyPath = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon',
    [string]$BackupPath = (Join-Path $env:ProgramData 'AURA\shell-backup.json'),
    [switch]$DryRun
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

# Read the shell values. The key and the Shell value must exist.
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

$state = Get-ShellState -Path $KeyPath
$backup = [pscustomobject]@{
    created_utc      = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
    computer         = $env:COMPUTERNAME
    KeyPath          = $KeyPath
    Shell            = $state.Shell
    AutoRestartShell = $state.AutoRestartShell
}

if ($DryRun) {
    Write-Host "DRY RUN: no file written. Backup content:"
    $backup | Format-List
    return
}

$dir = Split-Path -Parent $BackupPath
if ($dir -and -not (Test-Path -LiteralPath $dir)) {
    New-Item -ItemType Directory -Path $dir -Force | Out-Null
}
# Keep the old backup file, if any.
if (Test-Path -LiteralPath $BackupPath) {
    $stamp = (Get-Date).ToUniversalTime().ToString('yyyyMMdd-HHmmss')
    Copy-Item -LiteralPath $BackupPath -Destination "$BackupPath.$stamp.bak" -Force
}
$backup | ConvertTo-Json | Set-Content -LiteralPath $BackupPath -Encoding UTF8
Write-Host "Shell backup written: $BackupPath"
Write-Host "  Shell            = $($backup.Shell)"
Write-Host "  AutoRestartShell = $($backup.AutoRestartShell)"
