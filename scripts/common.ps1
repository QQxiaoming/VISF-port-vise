$ErrorActionPreference = "Stop"

function Get-CargoExe {
    $cargo = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
    if (Test-Path -LiteralPath $cargo) {
        return $cargo
    }
    return "cargo"
}

function Invoke-Cargo {
    param(
        [Parameter(Mandatory)][string[]]$Arguments
    )
    # Do NOT use Start-Process -Wait -NoNewWindow here: in a background PowerShell session it
    # inherits the parent's redirected stdout/stderr pipes, and cargo's progress output on stderr
    # can fill the pipe buffer and hang the build indefinitely.
    # cmd.exe /c redirects both streams to a log file so Windows PowerShell 5.1 does not wrap
    # cargo's normal stderr progress lines into NativeCommandError records.
    $cargo = Get-CargoExe
    $log = Join-Path $env:TEMP "visf-cargo-build.log"
    $quoted = ($Arguments | ForEach-Object {
        if ($_ -match '\s') { '"' + $_ + '"' } else { $_ }
    }) -join ' '
    & cmd.exe /c "`"$cargo`" $quoted > `"$log`" 2>&1" | Out-Null
    $code = $LASTEXITCODE
    if (Test-Path -LiteralPath $log) {
        Get-Content -LiteralPath $log | Out-Host
    }
    if ($code -ne 0) {
        throw "cargo failed ($code): $($Arguments -join ' ')"
    }
}

# Folders under assets\packs that hold animation assets but are not selectable packs
# (mirrors upstream VISF `mods/intimacy/src/pack.rs` RESERVED_DIRS).
$Script:ReservedPackDirs = @("after-finisher")

function Get-PackNames {
    param(
        [Parameter(Mandatory)][string]$PacksRoot
    )
    if (!(Test-Path -LiteralPath $PacksRoot)) {
        throw "Packs directory not found: $PacksRoot"
    }
    $names = @(Get-ChildItem -LiteralPath $PacksRoot -Directory |
        Where-Object { $Script:ReservedPackDirs -notcontains $_.Name } |
        Select-Object -ExpandProperty Name | Sort-Object)
    foreach ($name in $names) {
        if (!(Test-Path -LiteralPath (Join-Path (Join-Path $PacksRoot $name) "pack.json"))) {
            throw "Missing pack.json in $(Join-Path $PacksRoot $name)"
        }
    }
    return $names
}
