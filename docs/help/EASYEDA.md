# EasyEDA Pro usage

EasyEDA Pro is the free layout editor. BoardCraft records the install. KiCad still runs the gates. `kicad-mcp` stays the side tool for `.kicad_sch` and `.kicad_pcb` files.

Commands below match EasyEDA Pro 4.1.128 (`--help` header `EasyEDA Pro 4.1.128.eafc08c8`, read 2026-12-18). If a later client disagrees, trust `easyeda-pro --help` on that machine.

## Install

```powershell
winget install --id JLC.EasyEDA.Pro --exact --source winget --scope user --accept-package-agreements --accept-source-agreements --disable-interactivity
```

The user-scope exe is:

`%LOCALAPPDATA%\Programs\easyeda-pro\easyeda-pro.exe`

The installer adds that directory to the user PATH. A shell that was already open does not see it until you open a new one. If the command is still missing, set:

```powershell
$env:EASYEDA_PRO_PATH = Join-Path $env:LOCALAPPDATA "Programs\easyeda-pro\easyeda-pro.exe"
```

From client 4.1.105 there is no activation file. The first launch asks you to register or sign in. The editor is free, including commercial boards. Paid plans buy cloud storage and support.

## See it in BoardCraft

Open the app. The sidebar toolchain panel lists `EASYEDA_PRO_PATH`. Press **Re-probe**. The JSON field `easyeda_pro` is the exe path when the file exists.

`toolchain_ready` still needs `kicad-cli`. EasyEDA does not turn that gate green. When the exe is found, the gate message ends with `; EasyEDA Pro client found`.

BoardCraft does not launch the editor from a menu and does not call `open` during `verify.ps1`.

## Open the editor

```powershell
Start-Process (Join-Path $env:LOCALAPPDATA "Programs\easyeda-pro\easyeda-pro.exe")
```

Sign in once. For local project files plus the LCSC library, use half-offline. Online mode cannot be switched. The switch is global for every open window and is stored in the client config:

```powershell
easyeda-pro mode query
easyeda-pro mode switch --target half_offline
```

`offline` is the other target: `easyeda-pro mode switch --target offline`. This session did not run `mode switch`.

## Open a project from the command line

`open` talks to the desktop client. It accepts `.eprj`, `.eprj2`, `.eprj3`, and `.elib`. `.eprj3` is the unpacked folder project and stays in two-way sync with the editor. Do not hand-edit `.eprj2` (SQLite).

Use forward slashes in the path. Default `open` shows a window. `--headless true` keeps the render hidden.

```powershell
$exe = Join-Path $env:LOCALAPPDATA "Programs\easyeda-pro\easyeda-pro.exe"
$out = Join-Path $env:TEMP "easyeda-open.txt"
$err = Join-Path $env:TEMP "easyeda-open.err.txt"
Start-Process -FilePath $exe -ArgumentList @("open", "--path", "C:/path/to/project.eprj3") -Wait -NoNewWindow -RedirectStandardOutput $out -RedirectStandardError $err
Get-Content $out
```

PowerShell assignment (`$x = & easyeda-pro ...`) and `>` redirection capture nothing from this program. `Start-Process -RedirectStandardOutput` is the capture that works.

Check the top-level `ok` field. On failure, read `error`. `ok: true` from `invoke` means the script ran, not that the board operation succeeded.

Close the session when you are done. A script that opened the window must pass `--destroy true` or the editor window stays up:

```powershell
Start-Process -FilePath $exe -ArgumentList @("session", "close", "--session", "SESSION_ID", "--destroy", "true") -Wait -NoNewWindow -RedirectStandardOutput $out -RedirectStandardError $err
```

`session abort` drops unsaved edits. Prefer `session close`.

`easyeda-pro session list` shows windows you opened in the GUI and windows the CLI opened.

## Check a generated file before opening it

```powershell
easyeda-pro format validate --help
```

Read that help, then run validate on the eprj3 source you wrote. Do not invent the option names.

## MCP

The client is the MCP server. Stdio, for Cursor or another local client:

```powershell
$exe = Join-Path $env:LOCALAPPDATA "Programs\easyeda-pro\easyeda-pro.exe"
& $exe --mcp stdio
```

HTTP mode defaults to `127.0.0.1:3030`. That port is the vendor example. It is not a fleet-claimed port. Do not start `--mcp http` until a port is claimed.

## What stays on KiCad

ERC, DRC, simulation, and the fabrication pack in BoardCraft still call `kicad-cli` and `bspice`. An EasyEDA schematic can be imported by BetterSPICE (`.epro` / `.eprj`) and then simulated on the existing spice gates. Ordering from JLCPCB is done in EasyEDA after you export from that client. BoardCraft does not yet call that export.
