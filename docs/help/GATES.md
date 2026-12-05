# Gates and workbenches

## Pipeline (ordered)

```
toolchain_ready -> schematic_erc -> simulation_transient -> layout_drc -> fabrication_bom
```

Each gate stores `status`, `message`, `ran_at`, and optional `log_path` on the project manifest.

| Gate | Tier 1 | Tier 2 |
|------|--------|--------|
| `toolchain_ready` | KiCad CLI found; bspice noted | Same |
| `schematic_erc` | `kicad-cli sch erc` JSON report | Same |
| `simulation_transient` | `bspice import` + `validate` | Adds `bspice tran` and limit summary from `sim_limits` |
| `layout_drc` | Blocked until sim passes | `kicad-cli pcb drc` when `board_pcb_relpath` set; else **skipped** (schematic-only) |
| `fabrication_bom` | Blocked until DRC passes | Gerber export dir + manifest path when PCB present |

Statuses: **pass**, **fail**, **blocked** (prerequisite), **skipped** (not applicable), **unknown** (not run).

## Workbench mapping

| Sidebar | Focus |
|---------|--------|
| **Gates** | Timeline grid, raw JSON, walkthrough buttons |
| **Schematic** | Schematic path, ERC report link, open KiCad (planned) |
| **Simulation** | Import report, `.bsc` path, tran output, limits table |
| **Board** | DRC report, violation counts |
| **Fabrication** | Gerber output folder, BOM export (partial) |
| **Assistant** | Chat + MCP tool hints |

## Honesty rules

- Import mismatch never silently passes: read `sim_import` counts and blocking flag.
- DRC and gerbers never run without a PCB path in the manifest.
- External tool exit codes surface in gate messages and run logs.