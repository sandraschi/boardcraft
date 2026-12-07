# BoardCraft Help

## Get Started

BoardCraft orchestrates **KiCad** (`kicad-cli`) and **BetterSPICE** (`bspice`) with explicit ERC, simulation, DRC, and fabrication gates. Pair it with **MakerCraft** on the bench.

1. Install KiCad 10 and BetterSPICE. Set `BSPICE_PATH` to `bspice.exe` if needed.
2. `.\start.ps1 -Smoke` or `cargo run -p boardcraft-app`.
3. **File > Load demo**, then **Commands > Run all gates** on `saschirob-pdu-01` (schematic and board, goes green) or `demo-psu-01` (schematic only, ERC and simulation).
4. `demo-pcb-01` (microwave RF board, no schematic) passes DRC and exports a bare-board fabrication pack; ERC and simulation are skipped because there is no schematic.

Deeper docs: `docs/README.md` and in-app **Help > BoardCraft Help Center**.

## Functions

- Gate pipeline: toolchain, ERC, spice import/tran/limits, DRC with schematic parity, fabrication pack (gerbers, drill, position file, BOM)
- What a failed ERC or DRC found, listed in the Schematic and Board workbenches
- Demo projects: rectifier schematic (`demo-psu-01`), microwave PCB (`demo-pcb-01`), Saschirob sense divider with its routed coupon (`saschirob-pdu-01`)
- MCP stdio tools for agents (`boardcraft_run_tier2`, etc.)
- SQLite manifest at `%LOCALAPPDATA%\boardcraft\boardcraft.db`

## Usage

### Desktop

Eight menus, sidebar workbenches, **View > Theme** (Dark/Light), **View > Language** (English / Deutsch: menus, commands, sidebar and workbench names; gate messages and help texts stay English). **Ctrl+K** opens the command palette, **Ctrl + mouse wheel** zooms. Paths are shown with the home folder as `~`.

### CLI

```powershell
$env:BOARDCRAFT_REPO_ROOT = (Get-Location).Path
cargo run -p boardcraft-mcp -- load-demo
cargo run -p boardcraft-mcp -- tier2 --project-id demo-psu-01
cargo run -p boardcraft-mcp -- run-drc --project-id demo-pcb-01
```

### MCP

`cargo run -p boardcraft-mcp -- mcp --automation-read-root ... --automation-write-root ...`

## Tips

- Press **F1** or **Help > BoardCraft Help Center** for embedded manuals.
- **Ctrl+K** opens the command palette (quick actions list).
- Logs: `%LOCALAPPDATA%\boardcraft\runs\<project-id>\`
- Schematic-only projects skip DRC until you set `board_pcb_relpath`.

## Other Crafts

**MakerCraft** (CNC/print/reflow), **LogicCraft** (digital), **kicad-mcp** (IPC edits). See `docs/help/OTHER_CRAFTS.md`.

## Pitfalls

KiCad 10 vs 11, BetterSPICE model library size, GPL/AGPL subprocess boundary - `docs/help/PITFALLS.md`.