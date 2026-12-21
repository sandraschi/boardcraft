# Get Started

BoardCraft is the **simulate-before-you-route** desk: KiCad ERC and DRC plus BetterSPICE import and analysis, behind one gate timeline.

## 1. Install dependencies

| Tool | Windows | Env override |
|------|---------|--------------|
| KiCad 10 (stable) | [kicad.org/download](https://www.kicad.org/download/) | `KICAD_CLI_PATH` |
| EasyEDA Pro (free layout editor) | `winget install --id JLC.EasyEDA.Pro --exact --scope user` | `EASYEDA_PRO_PATH` |
| BetterSPICE desktop | [bspicesim.com](https://bspicesim.com/) or GitHub releases | `BSPICE_PATH` (full path to `bspice.exe`) |
| Rust stable | rustup | - |

BetterSPICE installs per-user under `%LOCALAPPDATA%\BetterSPICE\`.

## 2. Clone and verify

Clone anywhere (no fixed drive letter). From the repo root:

```powershell
$env:BOARDCRAFT_REPO_ROOT = (Get-Location).Path
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\verify.ps1
```

Or run the steps manually: `cargo test --workspace`, `cargo run -p boardcraft-app -- --smoke`.

## 3. First project (demo)

The first launch opens a welcome window. **Set up this machine** starts the setup wizard (tools, demo, gates, your own board). **Look around** closes it until the next launch. **Don't show this again** writes `%LOCALAPPDATA%\boardcraft\welcome-seen`. **File > Setup wizard** opens the steps later. Screenshot runs (`--screenshot`) skip the welcome window.

1. Launch `cargo run -p boardcraft-app` or use CLI below.
2. **File > Load demo** (or toolbar Load demo).
3. **Commands > Run all gates** (toolchain, ERC, spice import and transient, DRC when the project has a board), then **Commands > Export fabrication pack**. `saschirob-pdu-01` goes green on all five gates; `demo-pcb-01` (bare RF board) passes DRC and fabrication; ERC and simulation are skipped. `demo-coldfire-01` and `demo-pic-01` are microcontroller boards with a schematic and a layout. `demo-pic-01` can pass the drawing check and the layout check. `demo-coldfire-01` can pass the drawing check and the layout check. Search ready-made boards on **Catalog**. Circuit simulation on those two cannot finish, because the chips have no SPICE models. Use `demo-psu-01` when you want a simulation that can complete.

Logs: `%LOCALAPPDATA%\boardcraft\runs\<project-id>\`

## 4. Your own KiCad project

1. Keep KiCad trees under a folder you own (for example `%USERPROFILE%\KiCadProjects`).
2. **Insert > Import KiCad project** in the app, or CLI `boardcraft-mcp import-kicad --project-id my-01 --kicad-pro path\to\foo.kicad_pro` with `BOARDCRAFT_REPO_ROOT` or `--automation-read-root` pointing at that folder.
3. For MCP agents, set matching `--automation-write-root` for `.bsc` and gerber output (see `docs/help/USAGE.md`).
4. Relative paths in the manifest resolve under `BOARDCRAFT_REPO_ROOT` when you dogfood fixtures inside this repo.

## 5. Where to read next

- **Gates and workbenches** - `docs/help/GATES.md`
- **CLI and MCP** - `docs/help/USAGE.md`
- **Licences and traps** - `docs/help/PITFALLS.md`
- **MakerCraft handoff** - `docs/help/OTHER_CRAFTS.md`