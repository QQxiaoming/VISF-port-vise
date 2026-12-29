[CmdletBinding()]
param(
    [switch]$SkipBundle
)

. "$PSScriptRoot\common.ps1"

$repoRoot = Split-Path -Parent $PSScriptRoot
Set-Location -LiteralPath $repoRoot

$packsRoot = Join-Path $repoRoot "assets\packs"
$packNames = Get-PackNames -PacksRoot $packsRoot

Invoke-Cargo @("build", "--release", "-p", "visf-vise-plugin")

$dll = Join-Path $repoRoot "target\release\visf_vise.dll"
if (!(Test-Path -LiteralPath $dll)) {
    throw "Missing build output: $dll"
}

if (!$SkipBundle) {
    $bundle = Join-Path $repoRoot "dist\VISF-VISE-Portable"
    if (Test-Path -LiteralPath $bundle) {
        Remove-Item -LiteralPath $bundle -Recurse -Force
    }
    New-Item -ItemType Directory -Force (Join-Path $bundle "plugins\visf") | Out-Null
    Copy-Item -LiteralPath $dll -Destination (Join-Path $bundle "plugins\visf-vise.asi") -Force
    Copy-Item -LiteralPath $packsRoot -Destination (Join-Path $bundle "plugins\visf\packs") -Recurse
    $climaxSrc = Join-Path $repoRoot "assets\climax"
    if (Test-Path -LiteralPath $climaxSrc) {
        Copy-Item -LiteralPath $climaxSrc -Destination (Join-Path $bundle "plugins\visf\climax") -Recurse
    }
    Copy-Item -LiteralPath (Join-Path $repoRoot "LICENSE") -Destination (Join-Path $bundle "LICENSE.txt") -Force
    Copy-Item -LiteralPath (Join-Path $repoRoot "README.md") -Destination (Join-Path $bundle "README.md") -Force

    $bundledCount = @(Get-ChildItem -LiteralPath (Join-Path $bundle "plugins\visf\packs") -Directory |
        Where-Object { Test-Path -LiteralPath (Join-Path $_.FullName "pack.json") }).Count
    if ($bundledCount -ne $packNames.Count) {
        throw "Expected $($packNames.Count) animation packs; found $bundledCount"
    }
    Write-Host "Portable bundle assembled: $bundle ($bundledCount animation packs)"
}

Write-Host "build passed."
