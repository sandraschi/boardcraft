#Requires -Version 5.1
<#
.SYNOPSIS
    Local CI gate for BoardCraft (portable: no fixed drive letters).

.DESCRIPTION
    Sets BOARDCRAFT_REPO_ROOT from this repo's directory, then runs fmt check,
    clippy, tests, app smoke, and craft-floor.ps1.
#>
param(
    [switch]$SkipFloor
)

$ErrorActionPreference = "Stop"
$RepoRoot = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot "..")).Path
Set-Location -LiteralPath $RepoRoot
$env:BOARDCRAFT_REPO_ROOT = $RepoRoot

Write-Host "BOARDCRAFT_REPO_ROOT=$RepoRoot"

cargo fmt --all --check
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

cargo clippy --workspace --all-targets --all-features -- -D warnings
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

cargo test --workspace
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

cargo run -p boardcraft-app -- --smoke
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

if (-not $SkipFloor) {
    powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $RepoRoot "scripts\craft-floor.ps1")
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

Write-Host "[verify] ok"