# Get Started

BoardCraft is the **simulate-before-you-route** desk: KiCad ERC and DRC plus BetterSPICE import and analysis, behind one gate timeline.

## 1. Install dependencies

| Tool | Windows | Env override |
|------|---------|--------------|
| KiCad 10 (stable) | [kicad.org/download](https://www.kicad.org/download/) | `KICAD_CLI_PATH` |
| BetterSPICE desktop | [bspicesim.com](https://bspicesim.com/) or GitHub releases | `BSPICE_PATH` (full path to `bspice.exe`) |
| Rust stable | rustup | - |

BetterSPICE installs per-user under `%LOCALAPPDATA%\BetterSPICE\`.

## 2. Clone and verify

```powershell
Set-Location D:\Dev\repos\boardcraft
$env:BOARDCRAFT_REPO_ROOT = (Get-Location).Path
cargo test --workspace
cargo run -p boardcraft-app -- --smoke
```

## 3. First project (demo)

1. Launch `cargo run -p boardcraft-app` or use CLI below.
2. **File > Load demo** (or toolbar Load demo).
3. **Commands > Tier 2 walkthrough** (runs toolchain, ERC, spice import, tran, optional DRC/gerbers when a PCB path is set).

Logs: `%LOCALAPPDATA%\boardcraft\runs\<project-id>\`

## 4. Your own KiCad project

1. Register the project in the store (Tier 2+: import flow planned; today use manifest fields in SQLite or extend seed).
2. Set `root_path`, `schematic_relpath`, and when layout exists `board_pcb_relpath` (for example `myboard.kicad_pcb`).
3. Set `BOARDCRAFT_REPO_ROOT` only when paths are relative to the boardcraft repo.

## 5. Where to read next

- **Gates and workbenches** - `docs/help/GATES.md`
- **CLI and MCP** - `docs/help/USAGE.md`
- **Licences and traps** - `docs/help/PITFALLS.md`
- **MakerCraft handoff** - `docs/help/OTHER_CRAFTS.md`