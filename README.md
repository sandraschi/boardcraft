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

## Feature matrix (v0.2.0 Tier 2)

| Area | Status |
|------|--------|
| Gate model + pure evaluation | **Implemented** |
| SQLite project store + fixture demo | **Implemented** |
| Toolchain probe (KiCad + bspice) | **Implemented** |
| ERC, spice import/validate/tran + limits | **Implemented** |
| DRC + gerbers (when `board_pcb_relpath` set) | **Implemented** |
| MCP stdio (12 tools) | **Implemented** |
| 8-menu shell, workbenches, Help Center | **Implemented** |
| Chat dock (model required) | **Stub** (Tier 3) |
| NSIS installer + beta screenshots | **Planned** |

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

**Local-only** until craft admission gate item 4 is ticked in session log and Storytold beta checklist advances.