# BoardCraft Help

## Get Started

BoardCraft orchestrates **KiCad** (`kicad-cli`) and **BetterSPICE** (`bspice`) with explicit ERC, simulation, DRC, and fabrication gates. Pair it with **MakerCraft** on the bench.

1. Install KiCad 10, EasyEDA Pro (free), and BetterSPICE. Set `BSPICE_PATH` or `EASYEDA_PRO_PATH` when the exe is not on PATH. EasyEDA usage: `docs/help/EASYEDA.md`. Gates still use KiCad and BetterSPICE.
2. `.\start.ps1 -Smoke` or `cargo run -p boardcraft-app`.
3. **File > Load demo**, then **Commands > Run all gates** on `saschirob-pdu-01` (schematic and board, goes green) or `demo-psu-01` (schematic only, ERC and simulation).
4. `demo-pcb-01` (microwave RF board, no schematic) passes DRC and exports a bare-board fabrication pack; ERC and simulation are skipped because there is no schematic.
5. Open your own KiCad project, run the gates, and read the run log under
   `%LOCALAPPDATA%\boardcraft\runs\<project-id>\` before you order boards.

The first window is a welcome modal. **Set up this machine** opens the setup wizard. **File > Setup wizard** opens it again. Deeper docs: `docs/README.md` and in-app **Help > BoardCraft Help Center**.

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
- Read `import_report.json` before trusting the simulation gate; parts can be skipped or
  approximated on import.
- Pin `KICAD_CLI_PATH` to the KiCad build you DRC with when KiCad 10 and 11 are both installed.

## Other Crafts

**MakerCraft** (CNC/print/reflow), **LogicCraft** (digital), **EasyEDA Pro** (layout), **kicad-mcp** (KiCad side tool). See `docs/help/OTHER_CRAFTS.md` and `docs/help/EASYEDA.md`.

- **LogicCraft** (digital) comes before BoardCraft, **MakerCraft** (CNC, print, reflow) after it.
  The hand-off to MakerCraft (gate summary, gerber zip, BOM) is planned, not built.
- **EasyEDA Pro** is the free layout editor. BoardCraft probes `easyeda-pro.exe`. Drive it with its own CLI (`docs/help/EASYEDA.md`).
- **kicad-mcp** edits KiCad schematics and boards over IPC. BoardCraft proves the KiCad gates.
- **RobotCraft**: the Saschirob PDU is dogfooded here (`saschirob-pdu-01`); no crate dependency.

## Pitfalls

KiCad 10 vs 11, BetterSPICE model library size, GPL/AGPL subprocess boundary - `docs/help/PITFALLS.md`.

- **Agent writes stay under the write root.** Do not point automation roots at production fab
  folders without version control.
- **A green gate is not a safety approval** for mains or high-current boards; have the design
  reviewed.
- **Licences**: KiCad (GPL) and BetterSPICE (AGPL with Commons Clause) are used only as external
  programs; do not copy their code or models into the repo.
- **BetterSPICE installers are not code-signed**; check the SHA256 from the release.
- **An imported schematic without a ground symbol** fails simulation (`E_NO_GROUND`); fix it in
  KiCad.

## Planned Extensions

Open items in `docs/TIERED_PLAN.md` (as of 2026-12-13):

- A kicad-mcp HTTP delegate for IPC edits.
- MCP skill resources (`skill://boardcraft/*`: workflow, buying guide, Vienna makerspaces).
- A craft-launcher card and craft-ai-mcp registration.
- The hand-off file for MakerCraft (gate summary, gerber zip, BOM), see `docs/MAKERCRAFT_BRIDGE.md`.
