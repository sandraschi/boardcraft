# BoardCraft Help

## Get Started

BoardCraft orchestrates **KiCad** (`kicad-cli`) and **BetterSPICE** (`bspice`) with explicit ERC, simulation, DRC, and fabrication gates. Pair it with **MakerCraft** on the bench. The projects named `demo-` are fixtures shipped with the repo, not a board you ordered.

1. Install KiCad 10, EasyEDA Pro (free), and BetterSPICE. Set `BSPICE_PATH` or `EASYEDA_PRO_PATH` when the exe is not on PATH. EasyEDA usage: `docs/help/EASYEDA.md`. Gates still use KiCad and BetterSPICE. You will see the tool paths on the Gates workbench after **Re-probe**.
2. Launch with `.\start.ps1` or `cargo run -p boardcraft-app`. The first window is a welcome modal. **Set up this machine** opens the setup wizard. **Look around** closes it until the next launch. **Don't show this again** writes `%LOCALAPPDATA%\boardcraft\welcome-seen`. Screenshot runs (`--screenshot`) skip the welcome window.
3. **File > Load demo**, then open **Projects**. `demo-coldfire-01` is a ColdFire microcontroller board with a schematic and a layout. `demo-pic-01` is a PIC programmer board with a schematic and a layout. `saschirob-pdu-01` is a small divider coupon. `demo-psu-01` is the schematic that circuit simulation can finish. `demo-pcb-01` is a board only.
4. **Commands > Run all gates** on the selected project. `saschirob-pdu-01` goes green. `demo-psu-01` passes ERC and simulation. `demo-pic-01` and `demo-coldfire-01` pass the drawing check and the layout check. Circuit simulation on those two stops because the microcontroller chips have no SPICE models. `demo-pcb-01` (microwave RF board, no schematic) passes DRC and exports a bare-board fabrication pack; ERC and simulation are skipped because there is no schematic. The Checks page shows each result. Open **Catalog** to search ready-made boards from KiCad demos, GitHub, Kitspace, OSHWHub, Open Hardware Directory, and GitLab, then **Downloads** to open a saved design.
5. Open your own KiCad project (**Insert > Import KiCad project...**), run the gates, and read the run log under `%LOCALAPPDATA%\boardcraft\runs\<project-id>\` before you order boards.

**File > Setup wizard** opens the same steps later. Deeper pages are the other Help Center tabs and `docs/README.md`.

## Functions

- **Gate pipeline.** Toolchain, ERC, spice import, transient, limits, DRC with schematic parity, and the fabrication pack (gerbers, drill, position file, BOM). In the window: **Commands** menu, one entry per step, or **Run all gates**. On the command line the same walk is `cargo run -p boardcraft-mcp -- tier2 --project-id <id>`, which prints a JSON summary.
- **What a failed ERC or DRC found.** Listed in the Schematic and Board workbenches (KiCad's own text, no coordinates yet).
- **Demo projects.** **File > Load demo** installs the rectifier schematic (`demo-psu-01`), the microwave PCB (`demo-pcb-01`), the Saschirob sense divider with its routed coupon (`saschirob-pdu-01`), the PIC programmer board (`demo-pic-01`), and the ColdFire microcontroller board (`demo-coldfire-01`). BoardCraft simulation is analog SPICE, so the PIC and ColdFire chips cannot be simulated.
- **MCP stdio.** `cargo run -p boardcraft-mcp -- mcp` after both automation roots are set. Agents call `boardcraft_run_tier2` and the other `boardcraft_*` tools; each returns the same JSON the CLI prints.
- **SQLite manifest.** `%LOCALAPPDATA%\boardcraft\boardcraft.db`. The welcome flag is the sibling file `welcome-seen`.

## Usage (GUI, CLI & MCP)

### In the window

Eight menus, sidebar workbenches, **View > Theme** (Dark/Light), **View > Language** (English / Deutsch: menus, commands, sidebar and workbench names; gate messages and help texts stay English). **Ctrl+K** opens the command palette. **F1** and **Ctrl+/** open keyboard shortcuts. **Ctrl + mouse wheel** zooms. Paths are shown with the home folder as `~`.

Worked example: **File > Load demo**, click `demo-psu-01` in the sidebar, then **Commands > Run all gates (toolchain, ERC, simulation, DRC)**. The Gates workbench lists toolchain, ERC, and simulation. DRC stays skipped until the project has a board. A missing `kicad-cli` or `bspice` stays **fail**; the wizard does not install tools for you.

### On the command line

```powershell
$env:BOARDCRAFT_REPO_ROOT = (Get-Location).Path
cargo run -p boardcraft-mcp -- load-demo
cargo run -p boardcraft-mcp -- tier2 --project-id demo-psu-01
cargo run -p boardcraft-mcp -- run-drc --project-id demo-pcb-01
```

Success prints pretty JSON and exits 0. A gate or tool error prints the message on the error stream and exits 1.

### For agents (MCP)

```powershell
cargo run -p boardcraft-mcp -- mcp --automation-read-root ... --automation-write-root ...
```

The process speaks MCP over stdio. `initialize` answers, `tools/list` names the `boardcraft_*` tools, and `boardcraft_run_tier2` with a `project_id` returns the same JSON object the CLI prints for `tier2`.

## Tips & Tricks

- **Help > Getting Started...** opens this page. **F1** or **Help > Keyboard Shortcuts...** lists the hotkeys.
- **Ctrl+K** opens the command palette (quick actions list).
- **File > Setup wizard** re-checks KiCad, BetterSPICE, and EasyEDA Pro, and can load the demo or run the gates. It never marks a missing tool as found.
- Logs: `%LOCALAPPDATA%\boardcraft\runs\<project-id>\`
- Schematic-only projects skip DRC until you set `board_pcb_relpath`.
- Read `import_report.json` before trusting the simulation gate; parts can be skipped or approximated on import.
- Pin `KICAD_CLI_PATH` to the KiCad build you DRC with when KiCad 10 and 11 are both installed.

## Common Pitfalls & Safety

KiCad 10 vs 11, BetterSPICE model library size, GPL/AGPL subprocess boundary. The long page is the **Pitfalls manual** tab (`docs/help/PITFALLS.md`).

- **Agent writes stay under the write root.** Do not point automation roots at production fab folders without version control.
- **A green gate is not a safety approval** for mains or high-current boards; have the design reviewed.
- **Licences**: KiCad (GPL) and BetterSPICE (AGPL with Commons Clause) are used only as external programs; do not copy their code or models into the repo.
- **BetterSPICE installers are not code-signed**; check the SHA256 from the release.
- **An imported schematic without a ground symbol** fails simulation (`E_NO_GROUND`); fix it in KiCad.
- **EasyEDA Pro** needs a JLCPCB account sign-in. The editor is free. Paid plans are optional services. BoardCraft only records the exe path. Do not bind the vendor MCP example port; it is not a fleet port.

## Planned Extensions

Open items in `docs/TIERED_PLAN.md` (as of 2026-12-18):

- A kicad-mcp HTTP delegate for IPC edits.
- MCP skill resources (`skill://boardcraft/*`: workflow, buying guide, Vienna makerspaces).
- A craft-launcher card and craft-ai-mcp registration.
- The hand-off file for MakerCraft (gate summary, gerber zip, BOM), see `docs/MAKERCRAFT_BRIDGE.md`.

## Other Crafts

**MakerCraft** (CNC/print/reflow), **LogicCraft** (digital), **EasyEDA Pro** (layout), **kicad-mcp** (KiCad side tool). See `docs/help/OTHER_CRAFTS.md` and `docs/help/EASYEDA.md`. Never modify upstream Storytold repos from this one.

- **LogicCraft** (digital) comes before BoardCraft, **MakerCraft** (CNC, print, reflow) after it. The hand-off to MakerCraft (gate summary, gerber zip, BOM) is planned, not built. The file that would carry it is described in `docs/MAKERCRAFT_BRIDGE.md`.
- **EasyEDA Pro** is the free layout editor. BoardCraft probes `easyeda-pro.exe`. Drive it with its own CLI (`docs/help/EASYEDA.md`).
- **kicad-mcp** edits KiCad schematics and boards over IPC. BoardCraft proves the KiCad gates.
- **RobotCraft**: the Saschirob PDU is dogfooded here (`saschirob-pdu-01`); no crate dependency.
