#Requires -Version 5.1
<#
.SYNOPSIS
    Merge metadata/craft-ai-mcp.apps.fragment.json into the local craft-ai apps registry.

.DESCRIPTION
    Targets %LOCALAPPDATA%\ArtCraft\mcp\apps.json by default. Substitutes:
      {repo_root}  - this BoardCraft clone (resolved absolute path)
      {read_root}  - -ReadRoot or BOARDCRAFT_AUTOMATION_READ_ROOT or %USERPROFILE%\KiCadProjects
      {write_root} - -WriteRoot or BOARDCRAFT_AUTOMATION_WRITE_ROOT or read_root\boardcraft-out

    Resolves boardcraft-mcp.exe from PATH, or target\release after a release build in this repo.
#>
param(
    [string]$AppsJson,
    [string]$ReadRoot,
    [string]$WriteRoot,
    [string]$McpExe,
    [switch]$WhatIf
)

$ErrorActionPreference = "Stop"
$RepoRoot = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot "..")).Path

if (-not $AppsJson) {
    $local = [Environment]::GetFolderPath("LocalApplicationData")
    $AppsJson = Join-Path $local "ArtCraft\mcp\apps.json"
}

if (-not $ReadRoot) {
    $ReadRoot = $env:BOARDCRAFT_AUTOMATION_READ_ROOT
}
if (-not $ReadRoot) {
    $ReadRoot = Join-Path $env:USERPROFILE "KiCadProjects"
}
$ReadRoot = (Resolve-Path -LiteralPath $ReadRoot).Path

if (-not $WriteRoot) {
    $WriteRoot = $env:BOARDCRAFT_AUTOMATION_WRITE_ROOT
}
if (-not $WriteRoot) {
    $WriteRoot = Join-Path $ReadRoot "boardcraft-out"
}
if (-not (Test-Path -LiteralPath $WriteRoot)) {
    New-Item -ItemType Directory -Path $WriteRoot -Force | Out-Null
}
$WriteRoot = (Resolve-Path -LiteralPath $WriteRoot).Path

if (-not $McpExe) {
    $cmd = Get-Command boardcraft-mcp -ErrorAction SilentlyContinue
    if ($cmd) {
        $McpExe = $cmd.Source
    } else {
        $candidate = Join-Path $RepoRoot "target\release\boardcraft-mcp.exe"
        if (Test-Path -LiteralPath $candidate) {
            $McpExe = (Resolve-Path -LiteralPath $candidate).Path
        } else {
            Write-Error "boardcraft-mcp not on PATH and not found at $candidate; build with: cargo build -p boardcraft-mcp --release"
        }
    }
} else {
    $McpExe = (Resolve-Path -LiteralPath $McpExe).Path
}

$fragmentPath = Join-Path $RepoRoot "metadata\craft-ai-mcp.apps.fragment.json"
if (-not (Test-Path -LiteralPath $fragmentPath)) {
    Write-Error "Missing fragment: $fragmentPath"
}

$fragmentText = [System.IO.File]::ReadAllText($fragmentPath)
function Json-Path([string]$p) {
    return $p.Replace("\", "/")
}

$fragmentText = $fragmentText.Replace("{repo_root}", (Json-Path $RepoRoot))
$fragmentText = $fragmentText.Replace("{read_root}", (Json-Path $ReadRoot))
$fragmentText = $fragmentText.Replace("{write_root}", (Json-Path $WriteRoot))
$fragment = $fragmentText | ConvertFrom-Json

$boardcraft = $fragment.boardcraft
if (-not $boardcraft) {
    Write-Error "Fragment has no boardcraft entry"
}
$boardcraft.stdio.command = (Json-Path $McpExe)

$apps = @{}
if (Test-Path -LiteralPath $AppsJson) {
    $existing = Get-Content -LiteralPath $AppsJson -Raw | ConvertFrom-Json
    if ($null -ne $existing) {
        $existing.PSObject.Properties | ForEach-Object { $apps[$_.Name] = $_.Value }
    }
} else {
    $parent = Split-Path -Parent $AppsJson
    if (-not (Test-Path -LiteralPath $parent)) {
        New-Item -ItemType Directory -Path $parent -Force | Out-Null
    }
}

$apps["boardcraft"] = $boardcraft

$out = ($apps | ConvertTo-Json -Depth 8)
if ($WhatIf) {
    Write-Output $out
    exit 0
}

$bak = "$AppsJson.bak-$(Get-Date -Format 'yyyyMMdd-HHmmss')"
Copy-Item -LiteralPath $AppsJson -Destination $bak -ErrorAction SilentlyContinue
[System.IO.File]::WriteAllText($AppsJson, $out)
Write-Output "[merge-craft-ai-apps] ok $AppsJson (backup if existed: $bak)"
Write-Output "  mcp: $McpExe"
Write-Output "  read_root: $ReadRoot"
Write-Output "  write_root: $WriteRoot"