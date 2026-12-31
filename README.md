# BoardCraft

**Check a KiCad board before you order it.** BoardCraft runs the electrical rule check, the design rule check and a SPICE simulation, then exports Gerbers and the parts list. Each step has to pass before the next one opens.

**[Download for Windows](https://github.com/sandraschi/boardcraft/releases/latest)** (free, open source, no account; the `setup.exe` needs no admin rights)

![Simulation page: waveforms of a rectifier circuit with a time cursor, and the pass result with its limits below](assets/simulation_dark.png)

*The built-in rectifier demo, v0.3.2. KiCad and BetterSPICE have to be installed.*

![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)
![Rust 1.90+](https://img.shields.io/badge/rust-1.90%2B-orange?logo=rust)
![Tier](https://img.shields.io/badge/tier-3-green)

**Simulate before you route** - a pure-Rust ArtCraft workstation that orchestrates **KiCad** (headless CLI, fleet-aligned with `kicad-mcp`) and **BetterSPICE** (`bspice`) behind one gate pipeline and one MCP server. Pairs with **MakerCraft** on the physical bench.

> **User Guide & Owner's Manual**: Start with the task-oriented [**User Guide**](docs/guide/index.md), or download the offline [**EPUB 3 e-book**](https://github.com/sandraschi/boardcraft/releases/download/v0.6.0/boardcraft-manual-v0.6.0.epub) (Apple Books, Kindle, Kobo, Calibre) or [**Print-Ready A5 PDF**](https://github.com/sandraschi/boardcraft/releases/download/v0.6.0/boardcraft-manual-v0.6.0.pdf) ([source files](docs/booklet/)).

## Documentation (multilevel)

| Layer | Document |
|-------|----------|
| **Hub** | [docs/README.md](docs/README.md) - reading order for agents and reviewers |
| **L0 Product** | [docs/PRD.md](docs/PRD.md) |
| **L1 Operator** | [HELP.md](HELP.md) + [docs/help/](docs/help/) (embedded in Help Center) |
| **Onboarding** | [docs/ONBOARDING.md](docs/ONBOARDING.md) - KiCad, BetterSPICE, EasyEDA account and cost |
| **Install** | [INSTALL.md](INSTALL.md) |
| **L2 Engineering** | [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), [docs/TIERED_PLAN.md](docs/TIERED_PLAN.md) |
| **Integration** | [docs/MAKERCRAFT_BRIDGE.md](docs/MAKERCRAFT_BRIDGE.md) |
| **Beta** | [docs/STORYTOLD_BETA_TODO.md](docs/STORYTOLD_BETA_TODO.md) |

## Feature matrix (v0.3.2, 2026-12-07)

| Area | Status |
|------|--------|
| Gate model + pure evaluation | **Implemented** |
| SQLite project store + fixture demo | **Implemented** |
| Toolchain probe (KiCad + bspice, incl. default install paths) | **Implemented** |
| ERC, DRC: fail-closed (no report or bad exit is FAIL; unconnected items and schematic parity counted) | **Implemented**, verified against kicad-cli 10.0.3. Schematic parity is actually run since 2026-12-06 (unreleased); v0.3.0 and earlier never ran it |
| Spice import / validate / tran + limits over the settled window | **Implemented**, verified against bspice 1.0.0 |
| Simulation waiver with a written reason (CLI only) | **Implemented** |
| Fabrication pack (when `board_pcb_relpath` set) | **Implemented** - gerbers, drill, position file, BOM and a zip; the gate fails if any part is missing (a PCB-only project has no BOM and cannot pass) |
| JLCPCB assembly export (`jlc-export`, MCP `boardcraft_jlc_export`) | **Implemented** (unreleased) - after the fabrication pack passed: `jlc/gerbers.zip`, `bom_jlc.csv`, `cpl_jlc.csv`. Writes the BOM and CPL only when every assembled part has `LCSC` and `MPN`, every cable connector has a signed mating record, and (optional) a MakerCraft manifest names the board once and buys none of its parts loose. Not yet checked: JLC basic vs extended parts, rotation of parts whose JLC library orientation differs (set `JLC_Rotation`; check the JLC preview) |
| Open your own KiCad project (`import-kicad`, MCP, app dialog) | **Implemented** in v0.3.0; overwrite protection, PCB-only projects and the documented CLI name since 2026-12-06 (unreleased) |
| Gate staleness (input SHA-256) and gate history | **Implemented** (v0.3.0) |
| MCP path sandbox (`--automation-*-root`) | **Partial** - import is confined to the read root, `.bsc` and gerber output to the write root; not audited beyond that |
| MCP stdio (22 tools) | **Implemented** |
| Board viewport (layer stack, KiCad GLB mesh, probe marker) | **Partial** - v0.3.0 drew real boards wrongly (units, axes, pad positions); fixed and checked by eye (2026-12-07). Depth-buffered mesh with parts, copper and silkscreen; no soldermask, no zoom or pan yet |
| Simulation workbench (tran scrub and play, limit bands) | **Implemented** (v0.3.0) |
| Fleet mesh to kicad-mcp (health, delegated calls) | **Implemented** (v0.3.0), not exercised against a running kicad-mcp in tests |
| 8-menu shell, workbenches, Help Center, command palette (Ctrl+K) | **Implemented**. German covers menus, commands, sidebar and workbench names only |
| ERC and DRC findings listed in the app | **Implemented** (texts in KiCad's UI language, no positions yet) |
| Chat dock (Ollama + slash dispatch) | **Partial** (read-only `/gates` without model) |
| NSIS installer | **Implemented** |
| Beta screenshots | **Real captures** (`assets/*.png`, written by the app's own `--screenshot` after real tool runs; no account name in any path) |

Open findings and the order of work: [docs/assessments/2026-12-05_fable-5.2_assessment.md](docs/assessments/2026-12-05_fable-5.2_assessment.md).

## Quick start

```powershell
$env:BOARDCRAFT_REPO_ROOT = (Get-Location).Path
cargo test --workspace
cargo run -p boardcraft-app -- --smoke
cargo run -p boardcraft-mcp -- load-demo
cargo run -p boardcraft-mcp -- tier2 --project-id demo-psu-01
```

Requires Rust stable. KiCad and BetterSPICE are expected on the operator machine for full gate passes.

## Layout

- `crates/boardcraft-core` - L1 manifest, gates, adapters, `Command::dispatch`, embedded help
- `crates/boardcraft-mcp` - L2 CLI + MCP
- `crates/boardcraft-app` - L3 egui (`boardcraft-app`)

Public on GitHub since 2026-12-05. Use v0.2.1 or later: v0.2.0 gates could report PASS without evidence. Craft admission gate item 4 (session-log tick) is still open, and the Storytold submission waits on the assessment items above.

## Live tests

`cargo test --workspace` runs without KiCad or BetterSPICE. The tests against the real tools run with:

```powershell
$env:BOARDCRAFT_LIVE_TOOLS = "1"
cargo test --workspace
```

With that set, a missing tool fails the test. Without it each live test prints `NOT RUN`.
