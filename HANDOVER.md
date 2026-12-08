# BoardCraft HANDOVER

Updated: 2026-12-07.

## State

**v0.3.1** (released 2026-12-07, tag on `7bcd552`): gate parity + Saschirob coupon fixes from 0.3.0, fab zip/stubs, Ollama assistant with slash dispatch, spice netlist export + ngspice probe, beta PNG captures. See `CHANGELOG.md` 0.3.1.

**v0.3.0** (published 2026-12-05): Tier 3 open workshop + Tier 4 viewport + fleet mesh hooks.

Prior releases: **v0.2.0** beta, **v0.2.1** gate integrity (staleness, history, fail-closed adapters).

**152 workspace tests, 5 of them live** (`scripts\verify.ps1`), clippy `-D warnings`, craft-floor `ok`. Live KiCad/bspice tests behind `BOARDCRAFT_LIVE_TOOLS=1`.

**Maintainer note (Goliath):** kicad-cli 10.0.3, bspice 1.0.0 under `%LOCALAPPDATA%\BetterSPICE\`; optional upstream **docs** checkout beside your fleet tree (never import GPL/AGPL source). Paths vary per machine - do not hardcode drive letters in shared docs.

Board viewport: looked at on 2026-12-07 through `--screenshot` (mesh and layer stack of `saschirob-pdu-01`, see `assets/board_dark.png`). That found and fixed three drawing defects the tests had not caught. Known limits: the KiCad mesh shows board body and parts, no visible copper or silkscreen; the probe marker in mesh view sits at the height of the tallest part, not on the copper.

No false green, what holds now: a gate passes only through its own tool run (`MarkGate` cannot set pass or skipped), DRC includes schematic parity, fabrication needs the whole pack, results go stale when their input files change, and `--smoke` fails if any demo is green before a tool ran.

## Verify

```powershell
# From repo root (any path):
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify.ps1
```

Demos: `demo-psu-01` (schematic only: ERC and simulation pass, layout and fabrication skipped), `demo-pcb-01` (bare RF board, no schematic: DRC and fabrication pass, ERC and simulation skipped), `saschirob-pdu-01` (all five gates green on real files: divider schematic plus its routed coupon).

## v0.3.2 (released 2026-12-07)

See `CHANGELOG.md` 0.3.2: light theme readable, depth-buffered board view with copper and silkscreen, ERC/DRC findings listed in the app, working command palette, real German menu texts, home folder shown as `~`, rectifier demo ERC-clean, stale files removed.

## Fleet mesh

- kicad-mcp default `http://127.0.0.1:11016` (`BOARDCRAFT_KICAD_MCP_URL` override).
- MCP: `boardcraft_kicad_mesh_health`, `boardcraft_kicad_mesh_call` (confirm for `sch_*` / `pcb_*`).
- Skill: `skill://boardcraft-operator/SKILL.md`; metadata in `metadata/`.

## Not done (next)

- Saschirob: the real PDU (power path, E-stop, bucks, servo buses). Today only the sense divider exists, as schematic and coupon.
- `demo-pcb-01` stays red on purpose (KiCad's microwave demo board has 8 real DRC errors); it is the example of a failing gate. Green projects: `saschirob-pdu-01` (all five gates) and `demo-psu-01` (ERC and simulation, no board).
- The violations lists show KiCad's texts in KiCad's UI language, and no positions yet.
- German UI covers menus, commands, sidebar and workbench names only.
- Run `scripts\merge-craft-ai-apps.ps1` once per machine when automation roots are set (optional `-WhatIf`).


## 2026-12-08 - AGY weekly token limit handover

- **Branch:** `master` (clean at `c002249` - DesignCraft A5 PDF + EPUB 3 Owner's Manual and vendored builder).
- **Status:** AGY session paused due to weekly Gemini token limit; repo released and pushed cleanly.
