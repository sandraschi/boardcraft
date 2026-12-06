#Requires -Version 5.1
# Headless beta screenshots via boardcraft-app --screenshot (ASCII only).
param(
    [string]$RepoRoot = '',
    [switch]$WithLiveRun
)

$ErrorActionPreference = 'Stop'
if (-not $RepoRoot) { $RepoRoot = Split-Path -Parent $PSScriptRoot }
Set-Location -LiteralPath $RepoRoot
$env:BOARDCRAFT_REPO_ROOT = $RepoRoot

$assets = Join-Path $RepoRoot 'assets'
if (-not (Test-Path -LiteralPath $assets)) {
    New-Item -ItemType Directory -Path $assets | Out-Null
}

function Invoke-BoardShot {
    param(
        [string]$OutRel,
        [string[]]$ExtraArgs
    )
    $out = Join-Path $RepoRoot ($OutRel -replace '/', '\')
    $parent = Split-Path -Parent $out
    if (-not (Test-Path -LiteralPath $parent)) {
        New-Item -ItemType Directory -Path $parent | Out-Null
    }
    $all = @(
        'run', '-p', 'boardcraft-app', '--',
        '--screenshot', $out
    ) + $ExtraArgs
    Write-Host "cargo $($all -join ' ')"
    & cargo @all
    if ($LASTEXITCODE -ne 0) {
        throw "screenshot failed: $OutRel (exit $LASTEXITCODE)"
    }
    if (-not (Test-Path -LiteralPath $out)) {
        throw "screenshot missing file: $out"
    }
    $len = (Get-Item -LiteralPath $out).Length
    Write-Host "  wrote $OutRel ($len bytes)"
}

$common = @('--project', 'demo-psu-01', '--workbench', 'Gates')
Invoke-BoardShot -OutRel 'assets/gates_dark.png' -ExtraArgs ($common + @('--theme', 'dark'))
Invoke-BoardShot -OutRel 'assets/gates_light.png' -ExtraArgs ($common + @('--theme', 'light'))

$simArgs = @('--project', 'demo-psu-01', '--workbench', 'Simulation', '--theme', 'dark')
if ($WithLiveRun) {
    $simArgs += '--run'
}
Invoke-BoardShot -OutRel 'assets/simulation_dark.png' -ExtraArgs $simArgs

$toolArgs = @('--project', 'demo-psu-01', '--workbench', 'Gates', '--theme', 'dark')
Invoke-BoardShot -OutRel 'assets/toolchain_panel.png' -ExtraArgs $toolArgs

# Board viewport of the green demo. Needs KiCad (GLB export) and bspice (probe value),
# so it is only taken with -WithLiveRun.
if ($WithLiveRun) {
    $boardArgs = @('--project', 'saschirob-pdu-01', '--workbench', 'Board', '--theme', 'dark', '--scrub', '0.9', '--run')
    Invoke-BoardShot -OutRel 'assets/board_dark.png' -ExtraArgs $boardArgs
}

Write-Host ''
Write-Host 'Update assets/MANIFEST.txt min-byte floors from the sizes above.'
Write-Host 'Optional: pass -WithLiveRun when BOARDCRAFT_LIVE_TOOLS=1 and KiCad/bspice are installed.'