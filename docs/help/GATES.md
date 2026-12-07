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

Statuses: **pass**, **fail**, **blocked** (prerequisite), **skipped** (not applicable or waived), **stale** (inputs changed since the run), **unknown** (not run).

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
  `unconnected_items` (unrouted nets) and `schematic_parity`. When a schematic with the
  board's name sits beside the board, DRC runs with `--schematic-parity` and every
  parity item fails the gate (2026-12-06; before that the parity check was never run).
  The gate message says "matches schematic" or "parity not checked".
- **PCB-only project** (empty `schematic_relpath`): ERC is skipped, not passed.
- **Fabrication:** passes only when this run wrote gerbers, drill files, `position.csv`
  and `bom.csv` (then the zip). Anything missing fails the gate and is named. The BOM
  comes from the schematic, so a board with parts but no schematic cannot pass fabrication. A bare board (no parts to place: every footprint excluded from position files, or none) needs no BOM. The pack must contain the board outline: when the board's plot settings leave Edge.Cuts out, BoardCraft plots it separately and says so; a board without an outline fails.
- **By hand:** nobody can mark a gate pass or skipped. `MarkGate` sets fail, blocked or
  unknown; the simulation gate can be waived with a written reason (CLI only).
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

## Stale results and history

- Every tool result stores a fingerprint (SHA-256, size, modification time) of the files it
  read, taken before the tool started: ERC the `.kicad_sch` and `.kicad_pro` files under
  the schematic's folder; simulation the `.kicad_sch` and SPICE model files there; DRC the
  `.kicad_pcb` plus `.kicad_pro` and `.kicad_dru` beside it; fabrication the `.kicad_pcb`.
- When one of those files changes, a PASS or FAIL reads **STALE** and the gates after it
  are blocked until it is run again. A file that was only touched (same content) is not stale.
- Validate and transient results are tied to the files the last import read. Edit the
  schematic after the import and the simulation result is stale: import again.
- Gerber export refuses a stale DRC.
- Skips and waivers have no input files and do not go stale.
- Every result, including failed runs, waivers and limit changes, is appended to the gate
  history: `boardcraft-mcp gate-history --project-id <id> [--gate layout_drc] [--limit 20]`
  or the MCP tool `boardcraft_gate_history`.

## Honesty rules

- Import mismatch never silently passes: read `sim_import` counts and blocking flag.
- DRC and gerbers never run without a PCB path in the manifest.
- External tool exit codes surface in gate messages and run logs.