# BoardCraft HANDOVER

Updated: 2026-12-06.

## State

**v0.3.0** (published 2026-12-05): Tier 3 open workshop + Tier 4 viewport + fleet mesh hooks.

**After v0.3.0, on master, not released (2026-12-06, Claude Fable 5.2):** fixes for 0.3.0 defects, see `CHANGELOG.md` "Unreleased". The 0.3.0 Saschirob demo was green on a board that did not match its schematic; the DRC gate now checks schematic parity and the board is a real routed coupon. Board parser, GLB mesh and viewport projection were wrong for real KiCad files and are fixed. Import no longer overwrites an existing id.

Prior releases: **v0.2.0** beta, **v0.2.1** gate integrity (staleness, history, fail-closed adapters).

**142 tests** (`cargo test --workspace`, 4 of them live), clippy `-D warnings`, craft-floor `ok`. Live KiCad/bspice tests behind `BOARDCRAFT_LIVE_TOOLS=1`.

**Maintainer note (Goliath):** kicad-cli 10.0.3, bspice 1.0.0 under `%LOCALAPPDATA%\BetterSPICE\`; optional upstream **docs** checkout beside your fleet tree (never import GPL/AGPL source). Paths vary per machine - do not hardcode drive letters in shared docs.

Not verified: the Board viewport was checked by tests on a real KiCad GLB and on the projection maths, not by looking at the window. Look at `saschirob-pdu-01` in the Board workbench once before a release.

## Verify

```powershell
# From repo root (any path):
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify.ps1
```

Demos: `demo-psu-01` (ERC fails, 1 real error), `demo-pcb-01` (PCB only, DRC fails, real errors), `saschirob-pdu-01` (all five gates green on real files: divider schematic plus its routed coupon).

## Fleet mesh

- kicad-mcp default `http://127.0.0.1:11016` (`BOARDCRAFT_KICAD_MCP_URL` override).
- MCP: `boardcraft_kicad_mesh_health`, `boardcraft_kicad_mesh_call` (confirm for `sch_*` / `pcb_*`).
- Skill: `skill://boardcraft-operator/SKILL.md`; metadata in `metadata/`.

## Not done (next)

- Saschirob: the real PDU (power path, E-stop, bucks, servo buses). Today only the sense divider exists, as schematic and coupon.
- Fabrication gate still passes on gerbers alone (no drill, BOM or position files).
- Phase D assistant chat + real fab pack.
- Phase E real UI screenshots (replace `assets/*.jpg` mocks).
- Run `scripts\merge-craft-ai-apps.ps1` once per machine when automation roots are set (optional `-WhatIf`).