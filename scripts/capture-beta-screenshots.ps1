#Requires -Version 5.1
# Capture Storytold beta screenshots after a manual UI pass.
# ASCII only. Run from repo root after: .\start.ps1
param(
    [string]$RepoRoot = ''
)

$ErrorActionPreference = 'Stop'
if (-not $RepoRoot) { $RepoRoot = Split-Path -Parent $PSScriptRoot }
$out = Join-Path $RepoRoot 'assets'
Write-Host "BoardCraft beta screenshots:"
Write-Host "  1. Gates workbench (dark)  - View > Theme Dark, sidebar Gates"
Write-Host "  2. Gates workbench (light) - View > Theme Light"
Write-Host "  3. Simulation workbench    - after tier2 on demo-psu-01"
Write-Host "  4. Settings/toolchain      - left sidebar toolchain panel"
Write-Host ""
Write-Host "Placeholder mocks already in assets\gates_dark.jpg and gates_light.jpg for intake drafts."
Write-Host "Replace with real captures when the window looks right."