# BoardCraft

![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)
![Rust 1.90+](https://img.shields.io/badge/rust-1.90%2B-orange?logo=rust)
![Tier](https://img.shields.io/badge/tier-2-green)

**Simulate before you route** - a pure-Rust ArtCraft workstation that orchestrates **KiCad** (headless CLI, fleet-aligned with `kicad-mcp`) and **BetterSPICE** (`bspice`) behind one gate pipeline and one MCP server. Pairs with **MakerCraft** on the physical bench.

## Documentation (multilevel)

| Layer | Document |
|-------|----------|
| **Hub** | [docs/README.md](docs/README.md) - reading order for agents and reviewers |
| **L0 Product** | [docs/PRD.md](docs/PRD.md) |
| **L1 Operator** | [HELP.md](HELP.md) + [docs/help/](docs/help/) (embedded in Help Center) |
| **L2 Engineering** | [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), [docs/TIERED_PLAN.md](docs/TIERED_PLAN.md) |
| **Integration** | [docs/MAKERCRAFT_BRIDGE.md](docs/MAKERCRAFT_BRIDGE.md) |
| **Beta** | [docs/STORYTOLD_BETA_TODO.md](docs/STORYTOLD_BETA_TODO.md) |

## Feature matrix (v0.2.1 Tier 2)

| Area | Status |
|------|--------|
| Gate model + pure evaluation | **Implemented** |
| SQLite project store + fixture demo | **Implemented** |
| Toolchain probe (KiCad + bspice, incl. default install paths) | **Implemented** |
| ERC, DRC: fail-closed (no report or bad exit is FAIL; unconnected items and schematic parity counted) | **Implemented**, verified against kicad-cli 10.0.3 |
| Spice import / validate / tran + limits over the settled window | **Implemented**, verified against bspice 1.0.0 |
| Simulation waiver with a written reason (CLI only) | **Implemented** |
| Gerber export (when `board_pcb_relpath` set) | **Partial** - gerbers only, no drill, BOM or position files |
| Open your own KiCad project | **Missing** - demo projects only |
| Gate staleness (input SHA-256) and gate history | **Implemented** (after v0.2.1, unreleased) |
| MCP path sandbox (`--automation-*-root`) | **Not enforced** - flags are required but unused |
| MCP stdio (14 tools) | **Implemented** |
| 8-menu shell, workbenches, Help Center | **Partial** - Insert/Modify menus, command palette and the Deutsch toggle are inert |
| Chat dock (model required) | **Stub** (Tier 3) |
| NSIS installer | **Implemented** |
| Beta screenshots | **Mock images only** (`assets/*.jpg`); real captures pending |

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