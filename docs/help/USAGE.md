# Usage (GUI, CLI, MCP)

## Environment variables

| Variable | Purpose |
|----------|---------|
| `KICAD_CLI_PATH` | Full path to `kicad-cli` if not on PATH |
| `BSPICE_PATH` | Full path to `bspice.exe` |
| `EASYEDA_PRO_PATH` | Full path to `easyeda-pro.exe` if it is not under `%LOCALAPPDATA%\Programs\easyeda-pro\` or on PATH |
| `BOARDCRAFT_REPO_ROOT` | Resolve relative fixture and seed paths |
| Project `root_path` | `electronics/saschirob-pdu` or `fleet:saschirob-pdu` resolves under `BOARDCRAFT_REPO_ROOT` |
| `BOARDCRAFT_READ_ROOT` / `BOARDCRAFT_WRITE_ROOT` | MCP automation sandboxes (required for `mcp` subcommand) |

## Desktop app (Tier 2 shell)

- **Eight menus**: File, Edit, View, Insert, Modify, Commands, Window, Help (per fleet craft menu standard).
- **Welcome modal** on first launch, then **File > Setup wizard** (also in the command palette). The wizard probes KiCad, BetterSPICE, and EasyEDA Pro, can load the demo, and can run the gates. It does not install those tools for you.
- **Sidebar workbenches**: Gates, Schematic, Simulation, Board, Fabrication, Assistant.
- **Help** menu: Command Palette, Keyboard Shortcuts, Getting Started, Usage, Tips & Tricks, Common Pitfalls & Safety, Planned Extensions, Project Files & Docs, Licenses & Notices, About. Getting Started opens the Help Center on the Get Started tab. Longer pages (EasyEDA, gates, fleet map) stay in the side list.
- **View > Theme**: Dark / Light (Bench palette planned for beta screenshots).

Chat dock (Assistant) requires a configured model; sending without one shows an explicit error.

## CLI

```powershell
$env:BOARDCRAFT_REPO_ROOT = (Get-Location).Path
cargo run -p boardcraft-mcp -- load-demo
cargo run -p boardcraft-mcp -- tier1 --project-id demo-psu-01
cargo run -p boardcraft-mcp -- tier2 --project-id demo-psu-01
cargo run -p boardcraft-mcp -- run-erc --project-id demo-psu-01
cargo run -p boardcraft-mcp -- run-drc --project-id demo-psu-01
cargo run -p boardcraft-mcp -- run-gerbers --project-id demo-psu-01
cargo run -p boardcraft-mcp -- run-spice-tran --project-id demo-psu-01
cargo run -p boardcraft-mcp -- search-catalog --query esp32 --sources kicad_demos,github,kitspace
cargo run -p boardcraft-mcp -- download-catalog --source kicad_demos --id pic_programmer --import
cargo run -p boardcraft-mcp -- list-catalog-downloads
```

Database default: `%LOCALAPPDATA%\boardcraft\boardcraft.db`. Override with `--db path`.

## MCP stdio

Use absolute paths on **your** machine (examples use `%USERPROFILE%`, not a fleet drive letter):

```powershell
$read = Join-Path $env:USERPROFILE "KiCadProjects"
$write = Join-Path $read "boardcraft-out"
cargo run -p boardcraft-mcp -- mcp `
  --automation-read-root $read `
  --automation-write-root $write
```

After `cargo build -p boardcraft-mcp --release`, you can register the server in the craft-ai gateway:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\merge-craft-ai-apps.ps1
```

Optional: `-ReadRoot`, `-WriteRoot`, `-McpExe`, `-WhatIf`. Defaults use `BOARDCRAFT_AUTOMATION_*` env vars when set.

Tools include `boardcraft_run_tier2`, `boardcraft_run_drc`, `boardcraft_run_gerbers`, `boardcraft_run_spice_tran`, plus Tier 1 tools.

JSON arguments use `project_id` for project-scoped operations.

## EasyEDA Pro

EasyEDA Pro is the free layout editor. Install, sign-in, half-offline mode, `open` / `session close`, and `--mcp stdio` are in [EASYEDA.md](EASYEDA.md) (Help Center topic **EasyEDA**).

BoardCraft only probes the exe (`easyeda_pro` on the toolchain JSON, **Re-probe** in the sidebar). `toolchain_ready` still requires `kicad-cli`. Set `EASYEDA_PRO_PATH` when the exe is not on PATH and not under `%LOCALAPPDATA%\Programs\easyeda-pro\`.

## MCP vs kicad-mcp / bspice mcp

| Server | Owns |
|--------|------|
| **BoardCraft** | Project gate manifest, batch walkthroughs, fab readiness. Probes EasyEDA Pro. Does not drive it |
| **EasyEDA Pro** | Layout editor, its own CLI, and `easyeda-pro --mcp stdio` |
| **kicad-mcp** | KiCad IPC edits, React dashboard (side tool) |
| **bspice mcp** | In-editor SPICE agent tools |

BoardCraft calls **CLI binaries** only; it does not replace those MCP servers.