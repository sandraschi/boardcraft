# Tier 3 execution plan (fleet mesh + open workshop)

Updated: 2026-12-05. Shipped crate line: **v0.3.0**. Tier 2 beta **v0.2.0**; gate integrity **v0.2.1**; open workshop + viewport in **v0.3.0**.

## What Tier 3 means here

| Track | Outcome |
|-------|---------|
| **Open project** | Makers and agents register real KiCad trees, not demos only |
| **Fleet mesh** | Optional HTTP to `kicad-mcp`, `skill://boardcraft/*`, craft-launcher card |
| **Assistant** | Chat with gate-aware tools (confirm on write) |
| **Tier 4 preview** | Violations browser and board preview (Storytold visual payoff) |

Normative layer map: [TIERED_PLAN.md](TIERED_PLAN.md) L4 Tier 3-5.

## Phase A - Open project (done)

- [x] `ImportKiCadProject` command: parse `.kicad_pro`, sandbox under read root, SQLite upsert
- [x] CLI `import-kicad`, MCP `boardcraft_import_kicad`, Insert menu dialog in app (2026-12-06: existing id refused unless `replace`; PCB-only and bare `.kicad_pcb` accepted; the CLI name was `import-ki-cad` in 0.3.0)
- [x] Enforce write root on spice artifacts and gerber export paths
- [x] Limits editor UI (Modify menu) wired to `SetSimLimits`
- [x] Project picker in sidebar (all registered ids, not last demo only)

## Phase B - Saschirob green path (in progress)

- [ ] Flesh out `electronics/saschirob-pdu/` sheets beyond power_arch; production-routed PCB
- [x] Limits and tran PASS on real PDU content (live test with `BOARDCRAFT_LIVE_TOOLS=1`)
- [x] Sync fixture + live ERC/DRC proof when `BOARDCRAFT_LIVE_TOOLS=1` (2026-12-06: routed coupon of the divider, DRC and schematic parity clean; GitHub CI has no KiCad, so live tests run on Goliath only)

## Phase C - Fleet mesh (done)

- [x] HTTP bridge module: health, delegate `sch_*` / `pcb_*` to local `kicad-mcp` (default port 11016)
- [x] Bundle `skills/boardcraft-operator/SKILL.md`; expose as MCP resource
- [x] craft-launcher metadata + craft-ai-mcp registration fragment

## Phase D - Assistant + fab depth

- [x] In-app Ollama-backed chat with read-only slash dispatch first (`/status`, `/gates`, ...)
- [x] Real fab pack: drill, pos, BOM, `fabrication-pack.zip`, JLCPCB / Aisler stub notes
- [x] ngspice netlist export command + toolchain probe (gated sim still requires BetterSPICE)

## Phase E - Storytold Tier A

- [x] `scripts/capture-beta-screenshots.ps1` drives `--screenshot` (replace `assets/*.png` on a machine with a GPU)
- [x] One demo that goes **green** end to end for reviewer video (`saschirob-pdu-01`, 2026-12-06; it is a three-part divider, so a thin demo)

## Board viewport (Tier 4, in progress)

- [x] **Exploded colourful layer stack** in Board workbench (isometric slabs, explode + yaw; sizes from `.kicad_pcb` Edge.Cuts).
- [x] **BetterSPICE tran animation** in Simulation workbench (`tran.json` scrub + play, limit bands).
- [x] KiCad **GLB + STEP** export via `kicad-cli` and mesh preview (material colours from glTF).
- [x] **Probe-linked highlight** on F.Cu / mesh (pulse + banner tied to Simulation scrub).
- [x] Net-aware probe placement (pad net + footprint Reference vs `V(NET)` / `I(C1)`). Reworked 2026-12-06: the 0.3.0 version read footprint-local pad coordinates as board coordinates and could not read KiCad 10 net names; a probe with no pad on the board now shows no marker instead of the board centre.
- [x] Look at the viewport on a real board (2026-12-07, through `--screenshot`). Found and fixed: streaks from feathered polygons in the mesh, layer stack upside down and out of view, mesh/stack choice reset on refresh. Since then: depth-buffered drawing, copper and silkscreen shown. Still open: no zoom or pan, no soldermask.
- [x] Violations browser: the entries of the last ERC and DRC report are listed in the Schematic and Board workbenches (2026-12-07; KiCad's texts, no positions, no click-to-locate yet).

Depends on running **Spice tran** on a project with bspice; use `demo-pcb-01` for layers and `demo-psu-01` after tran for waveforms.

## Verify each phase

```powershell
$env:BOARDCRAFT_REPO_ROOT = (Get-Location).Path
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify.ps1
cargo run -p boardcraft-mcp -- import-kicad --project-id my-01 --kicad-pro fixtures\demo_rectifier\rectifier.kicad_pro
```