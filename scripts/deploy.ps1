[CmdletBinding()]
param(
    [string]$DeployRoot = $env:VISF_DEPLOY_ROOT,
    [switch]$SkipTests
)

. "$PSScriptRoot\common.ps1"

$repoRoot = Split-Path -Parent $PSScriptRoot
if ([string]::IsNullOrWhiteSpace($DeployRoot)) {
    throw "Specify -DeployRoot <path to Larp\bin> or set VISF_DEPLOY_ROOT."
}

function Assert-GameStopped {
    # Get-Process is fast and avoids Get-CimInstance/WMI stalls in background sessions.
    $processes = @(
        Get-Process -ErrorAction SilentlyContinue | Where-Object {
            $_.ProcessName -match 'larp|scarlett|vise|vodka' -or
            ($_.Path -and $_.Path.StartsWith(
                $DeployRoot,
                [System.StringComparison]::OrdinalIgnoreCase
            ))
        }
    )
    if ($processes.Count -gt 0) {
        $names = $processes | ForEach-Object { "$($_.ProcessName)($($_.Id))" }
        throw "Close the game/runner before deployment: $($names -join ', ')"
    }
}

function Assert-DeployedHashes {
    param(
        [Parameter(Mandatory)][string[]]$Paths,
        [Parameter(Mandatory)][string]$Target
    )
    $script:mismatches = 0
    foreach ($relative in $Paths) {
        $installed = Join-Path $Target $relative
        $manifest = Join-Path $Target "SHA256SUMS.txt"
        $line = Get-Content -LiteralPath $manifest |
            Where-Object { $_ -match "^([0-9A-F]{64})  ([^\r\n]+)$" -and $Matches[2] -eq $relative } |
            Select-Object -First 1
        if (!$line -or $line -notmatch "^([0-9A-F]{64})  ") {
            Write-Warning "Verification entry missing: $relative"
            $script:mismatches += 1
            continue
        }
        if (!(Test-Path -LiteralPath $installed) -or
            (Get-FileHash -LiteralPath $installed -Algorithm SHA256).Hash -ne $Matches[1]) {
            Write-Warning "Verification mismatch: $relative"
            $script:mismatches += 1
        }
    }
    if ($script:mismatches -ne 0) {
        throw "$script:mismatches deployed files failed SHA-256 verification."
    }
}

Set-Location -LiteralPath $repoRoot

if (!$SkipTests) {
    & (Join-Path $PSScriptRoot "check.ps1")
}

& (Join-Path $PSScriptRoot "build.ps1") -SkipBundle

$packsRoot = Join-Path $repoRoot "assets\packs"
$packNames = Get-PackNames -PacksRoot $packsRoot
$reservedDirs = @($Script:ReservedPackDirs | Where-Object {
    Test-Path -LiteralPath (Join-Path $packsRoot $_)
})
$climaxSrc = Join-Path $repoRoot "assets\climax"

Assert-GameStopped
$pluginRoot = Join-Path $DeployRoot "plugins"
$dataRoot = Join-Path $pluginRoot "visf"
$packRoot = Join-Path $dataRoot "packs"
New-Item -ItemType Directory -Force $pluginRoot | Out-Null
New-Item -ItemType Directory -Force $dataRoot | Out-Null
New-Item -ItemType Directory -Force $packRoot | Out-Null

# Incremental overwrite only: never bulk-deploy-remove the installed pack tree
# (large recursive deletes trip safety guards and destroy the log directory).
Copy-Item -LiteralPath "target\release\visf_vise.dll" `
    -Destination (Join-Path $pluginRoot "visf-vise.asi") -Force
foreach ($name in @($packNames) + @($reservedDirs)) {
    $src = (Resolve-Path -LiteralPath (Join-Path $packsRoot $name)).Path
    $dst = Join-Path $packRoot $name
    New-Item -ItemType Directory -Force $dst | Out-Null
    Get-ChildItem -LiteralPath $src -Recurse -File | ForEach-Object {
        $relative = $_.FullName.Substring($src.Length).TrimStart([char]"\")
        $target = Join-Path $dst $relative
        $targetDir = Split-Path -Parent $target
        New-Item -ItemType Directory -Force $targetDir | Out-Null
        Copy-Item -LiteralPath $_.FullName -Destination $target -Force
    }
}
if (Test-Path -LiteralPath $climaxSrc) {
    $climaxDst = Join-Path $dataRoot "climax"
    New-Item -ItemType Directory -Force $climaxDst | Out-Null
    Get-ChildItem -LiteralPath $climaxSrc -Recurse -File | ForEach-Object {
        $relative = $_.FullName.Substring($climaxSrc.Length).TrimStart([char]"\")
        $target = Join-Path $climaxDst $relative
        $targetDir = Split-Path -Parent $target
        New-Item -ItemType Directory -Force $targetDir | Out-Null
        Copy-Item -LiteralPath $_.FullName -Destination $target -Force
    }
}
foreach ($doc in @("LICENSE", "README.md")) {
    $ext = if ($doc -eq "LICENSE") { ".txt" } else { ".md" }
    Copy-Item -LiteralPath $doc -Destination (Join-Path $DeployRoot "$doc$ext") -Force
}

$payload = @("plugins\visf-vise.asi")
Get-ChildItem -LiteralPath $packRoot -Recurse -File | ForEach-Object {
    $payload += "plugins\visf\packs\" + $_.FullName.Substring($packRoot.Length).TrimStart([char]"\")
}
if (Test-Path -LiteralPath $climaxDst) {
    Get-ChildItem -LiteralPath $climaxDst -Recurse -File | ForEach-Object {
        $payload += "plugins\visf\climax\" + $_.FullName.Substring($climaxDst.Length).TrimStart([char]"\")
    }
}
$payload | ForEach-Object {
    $relative = $_
    $full = Join-Path $DeployRoot $relative
    "$((Get-FileHash -LiteralPath $full -Algorithm SHA256).Hash)  $relative"
} | Set-Content -LiteralPath (Join-Path $DeployRoot "SHA256SUMS.txt") -Encoding ascii

Assert-DeployedHashes -Paths $payload -Target $DeployRoot

$pluginHash = (Get-FileHash -LiteralPath (Join-Path $pluginRoot "visf-vise.asi") -Algorithm SHA256).Hash
Write-Host "VISF VISE deployment complete."
Write-Host "Deploy root: $DeployRoot"
Write-Host "Plugin SHA256: $pluginHash"
Write-Host "Animation packs: $($packNames.Count)"
