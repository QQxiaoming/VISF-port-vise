[CmdletBinding()]
param(
    [switch]$SkipFmt,
    [switch]$SkipTests
)

. "$PSScriptRoot\common.ps1"

$repoRoot = Split-Path -Parent $PSScriptRoot
Set-Location -LiteralPath $repoRoot

if (!$SkipFmt) {
    Invoke-Cargo @("fmt", "--all", "--", "--check")
}
Invoke-Cargo @("check", "--workspace", "--all-targets")
if (!$SkipTests) {
    Invoke-Cargo @("test", "--workspace", "--lib")
}

Write-Host "check passed."
