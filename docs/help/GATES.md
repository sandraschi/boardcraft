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

## How a gate passes (fail-closed, 2026-12-05)

- **ERC / DRC:** the report must be written by this run and must parse. No report, an
  unexpected exit code or an unknown report shape is FAIL. DRC counts `violations`,
  `unconnected_items` (unrouted nets) and `schematic_parity`.
- **PCB-only project** (empty `schematic_relpath`): ERC is skipped, not passed.
- **Simulation:** `bspice import` and `bspice validate` can only fail the gate. Only
  `bspice tran` with limits that hold records PASS. No limits, a probe that is not in the
  output, or an import with 0 components is FAIL.
- **Limits** name a signal as bspice prints it (`V(RECT_OUT)`; a bare net name matches its
  voltage). Each limit is checked against the signal's minimum and maximum over the last
  20 % of the run, so `max` also bounds the ripple there. Set them with
  `boardcraft-mcp set-sim-limits` or the MCP tool `boardcraft_set_sim_limits`.
- **Waiver:** a board with nothing to simulate needs
  `boardcraft-mcp waive-gate --project-id <id> --reason "<why>"`. The gate then shows
  SKIPPED with the reason and layout sign-off can proceed. Only the simulation gate can be
  waived, and only from the CLI: it is a human decision, not an MCP tool.
- **A re-run that does not complete records FAIL**, so an earlier PASS never outlives it.
- The `.bsc` is written next to the schematic as `<name>.boardcraft.bsc` because bspice
  resolves model files relative to it.

## Honesty rules

- Import mismatch never silently passes: read `sim_import` counts and blocking flag.
- DRC and gerbers never run without a PCB path in the manifest.
- External tool exit codes surface in gate messages and run logs.