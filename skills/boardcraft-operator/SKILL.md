# BoardCraft operator skill

Use BoardCraft when an agent must **prove** KiCad schematic, simulation, layout, and fab gates on a project manifest - not when it must edit symbols or traces (use **kicad-mcp** for IPC edits).

## Workflow

1. `boardcraft_load_demo` or `boardcraft_import_kicad` under the automation read root.
2. `boardcraft_probe_toolchain` - need `kicad-cli` and `bspice` on PATH or env overrides.
3. `boardcraft_set_sim_limits` with probes that exist in `bspice tran` output (e.g. `V(RECT_OUT)`).
4. `boardcraft_run_tier2` or stepwise ERC, spice import, spice tran, DRC, gerbers.
5. `boardcraft_evaluate_gates` before declaring layout or fab sign-off.

## Sandboxes

- Reads stay under `BOARDCRAFT_AUTOMATION_READ_ROOT` or `BOARDCRAFT_REPO_ROOT` (absolute paths on the host machine - never assume a particular drive letter).
- Writes (`.boardcraft.bsc`, gerbers) stay under `BOARDCRAFT_AUTOMATION_WRITE_ROOT` when set.

## Fleet mesh

- Optional `boardcraft_kicad_mesh_health` - local kicad-mcp backend (default `http://127.0.0.1:11016`).
- `boardcraft_kicad_mesh_call` delegates `sch_*` / `pcb_*` tools to kicad-mcp REST control; pass `confirm: true` for mutations.

## Dogfood

- `demo-psu-01` rectifier simulation.
- `demo-pcb-01` microwave RF board without schematic: DRC and a bare-board fabrication pack.
- `saschirob-pdu-01` Saschirob PDU hierarchical schematic (sense divider only) + its routed test coupon.