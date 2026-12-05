# Tier 3 execution plan (fleet mesh + open workshop)

Updated: 2026-12-05. Target crate line: **v0.3.0**. Tier 2 beta shipped as **v0.2.0**; **v0.2.1** carries fail-closed gates, staleness, and history (unreleased).

## What Tier 3 means here

| Track | Outcome |
|-------|---------|
| **Open project** | Makers and agents register real KiCad trees, not demos only |
| **Fleet mesh** | Optional HTTP to `kicad-mcp`, `skill://boardcraft/*`, craft-launcher card |
| **Assistant** | Chat with gate-aware tools (confirm on write) |
| **Tier 4 preview** | Violations browser and board preview (Storytold visual payoff) |

Normative layer map: [TIERED_PLAN.md](TIERED_PLAN.md) L4 Tier 3-5.

## Phase A - Open project (in progress)

- [x] `ImportKiCadProject` command: parse `.kicad_pro`, sandbox under read root, SQLite upsert
- [x] CLI `import-kicad`, MCP `boardcraft_import_kicad`, Insert menu dialog in app
- [ ] Enforce write root on spice artifacts and gerber export paths
- [ ] Limits editor UI (Modify menu) wired to `SetSimLimits`
- [ ] Project picker in sidebar (all registered ids, not last demo only)

## Phase B - Saschirob green path

- [ ] Flesh out `electronics/saschirob-pdu/` sheets beyond power_arch; routed PCB
- [ ] Limits and tran PASS on real PDU content
- [ ] Sync fixture + live ERC/DRC proof in CI when `BOARDCRAFT_LIVE_TOOLS=1`

## Phase C - Fleet mesh

- [ ] HTTP bridge crate or module: health, delegate `sch_*` / `pcb_*` to local `kicad-mcp` port (claim via fleet gate)
- [ ] Bundle `skills/boardcraft-operator/SKILL.md`; expose as MCP resource
- [ ] craft-launcher metadata + craft-ai-mcp registration

## Phase D - Assistant + fab depth

- [ ] In-app or Ollama-backed chat calling read-only dispatch first
- [ ] Real fab pack: drill, pos, BOM zip, profile stubs (JLCPCB / Aisler)
- [ ] ngspice netlist path as simulation fallback without BetterSPICE

## Phase E - Storytold Tier A

- [ ] Replace mock `assets/*.jpg` with captured Gates / Simulation / Settings shots
- [ ] One demo that goes **green** end to end for reviewer video

## Later - Board viewport (Tier 4+, Sandra vision)

After a PCB is fully designed and simulation gates are green:

- **3D board view** in the Board workbench: STEP or KiCad 3D export, per-layer **exploded** stack with distinct colors (copper, mask, silk, substrate).
- **BetterSPICE animation**: tie `bspice tran` JSON to a time slider or looped waveform overlay (probe colors matching limit bands on the schematic or a mini scope pane).
- Depends on Phase B green PDU (or another in-house fixture), not KiCad GPL demo boards.

Track in [TIERED_PLAN.md](TIERED_PLAN.md) Tier 4 when scheduling; no code until import + one green project exist.

## Verify each phase

```powershell
Set-Location D:\Dev\repos\boardcraft
$env:BOARDCRAFT_REPO_ROOT = (Get-Location).Path
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo run -p boardcraft-mcp -- import-kicad --project-id my-01 --kicad-pro fixtures\demo_rectifier\rectifier.kicad_pro
powershell -NoProfile -File scripts\craft-floor.ps1
```