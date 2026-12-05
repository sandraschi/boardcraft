# Sync canonical Saschirob PDU KiCad from rust-saschirob-mcp into boardcraft fixtures (CI mirror).
param(
    [string]$SaschirobRoot = $env:SASCHIROB_REPO_ROOT,
    [string]$BoardcraftRoot = $env:BOARDCRAFT_REPO_ROOT
)

$ErrorActionPreference = "Stop"

if (-not $SaschirobRoot -or -not (Test-Path -LiteralPath $SaschirobRoot)) {
    $SaschirobRoot = "D:\Dev\repos\rust-saschirob-mcp"
}
if (-not $BoardcraftRoot -or -not (Test-Path -LiteralPath $BoardcraftRoot)) {
    $scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
    $BoardcraftRoot = (Resolve-Path -LiteralPath (Join-Path $scriptDir "..")).Path
}

$src = Join-Path -Path $SaschirobRoot -ChildPath "electronics\saschirob-pdu"
$dst = Join-Path -Path $BoardcraftRoot -ChildPath "fixtures\saschirob_pdu"

if (-not (Test-Path -LiteralPath $src)) {
    Write-Error "Missing canonical PDU tree: $src"
}

if (Test-Path -LiteralPath $dst) {
    Remove-Item -LiteralPath $dst -Recurse -Force
}
New-Item -ItemType Directory -Path $dst -Force | Out-Null
Get-ChildItem -LiteralPath $src -Force | ForEach-Object {
    Copy-Item -LiteralPath $_.FullName -Destination $dst -Recurse -Force
}

Write-Output "[sync-saschirob-pdu] ok $dst"