#Requires -Version 5.1
<#
.SYNOPSIS
    Real screenshots for assets\: the app draws its own window (--screenshot) and exits.

.DESCRIPTION
    No desktop automation. The app shows paths with the home folder as "~", so the
    pictures do not carry the account name. A throwaway project store in the temp folder
    is used; the real store is not touched.

    Without -WithLiveRun only gates_light.png is taken (demo projects loaded, no tool run,
    nothing green). With -WithLiveRun the gates are really run first (needs kicad-cli and
    bspice) and all pictures are taken.

    ASCII only.
#>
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

& cargo build -p boardcraft-app
if ($LASTEXITCODE -ne 0) { throw "build failed (exit $LASTEXITCODE)" }
$exe = Join-Path $RepoRoot 'target\debug\boardcraft-app.exe'
if (-not (Test-Path -LiteralPath $exe)) { throw "app not found: $exe" }

$db = Join-Path ([System.IO.Path]::GetTempPath()) ("boardcraft-shots-" + [System.Guid]::NewGuid().ToString('N') + '.sqlite')

function Invoke-BoardShot {
    param(
        [string]$Name,
        [string[]]$ExtraArgs
    )
    $out = Join-Path $assets $Name
    $all = @('--db', $db, '--screenshot', $out) + $ExtraArgs
    $p = Start-Process -FilePath $exe -ArgumentList $all -WorkingDirectory $RepoRoot -PassThru -Wait
    if ($p.ExitCode -ne 0) { throw "screenshot failed: $Name (exit $($p.ExitCode))" }
    if (-not (Test-Path -LiteralPath $out)) { throw "screenshot missing: $out" }
    Write-Host ("  wrote assets\{0} ({1} bytes)" -f $Name, (Get-Item -LiteralPath $out).Length)
}

try {
    if ($WithLiveRun) {
        # Order matters: --run executes the gates of that project and the later shots of
        # the same project show the results.
        Invoke-BoardShot 'gates_dark.png'          @('--project', 'saschirob-pdu-01', '--workbench', 'Gates', '--theme', 'dark', '--run')
        Invoke-BoardShot 'board_dark.png'          @('--project', 'saschirob-pdu-01', '--workbench', 'Board', '--theme', 'dark', '--scrub', '0.9')
        Invoke-BoardShot 'fabrication_dark.png'    @('--project', 'saschirob-pdu-01', '--workbench', 'Fabrication', '--theme', 'dark')
        Invoke-BoardShot 'simulation_dark.png'     @('--project', 'demo-psu-01', '--workbench', 'Simulation', '--theme', 'dark', '--run', '--scrub', '0.6')
        Invoke-BoardShot 'board_rf_dark.png'       @('--project', 'demo-pcb-01', '--workbench', 'Board', '--theme', 'dark', '--run')
        Invoke-BoardShot 'gates_light.png'         @('--project', 'demo-pcb-01', '--workbench', 'Gates', '--theme', 'light')
    }
    else {
        Invoke-BoardShot 'gates_light.png' @('--project', 'demo-psu-01', '--workbench', 'Gates', '--theme', 'light')
        Write-Host 'Only gates_light.png was taken. Pass -WithLiveRun (kicad-cli and bspice installed) for the full set.'
    }
}
finally {
    Remove-Item -LiteralPath $db -ErrorAction SilentlyContinue
}
