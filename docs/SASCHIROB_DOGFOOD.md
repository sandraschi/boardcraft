# Saschirob controller board dogfood

See **[help/FLEET_MAP.md](help/FLEET_MAP.md)** and **[saschirob/README.md](saschirob/README.md)** for the stack diagram.

BoardCraft proves electrical sign-off for **Saschirob** open-hardware electronics. Nori A3 keeps production PCBs private; this is the open, gated alternative. Robot/sim/fab narrative lives in **robotcraft**; archived MCP code is a **read-only checkout** on disk only.

## Canonical layout (edit here)

| Path | Purpose |
|------|---------|
| `electronics/saschirob-pdu/` | KiCad project (hierarchical PDU schematic) |
| `docs/saschirob/ELECTRICAL_POWER_SCHEMATIC.md` | P2 power architecture spec |
| `fixtures/saschirob_pdu/` | CI/demo mirror (run sync script after KiCad edits) |

```
electronics/saschirob-pdu/          <-- edit in KiCad
        |
        |  scripts/sync-saschirob-pdu-fixture.ps1
        v
fixtures/saschirob_pdu/             <-- tests + embedded demo seed
```

**Retired:** `rust-saschirob-mcp` (GitHub archived). Optional read-only checkout beside your fleet tree; see `robotcraft/docs/lineage/RUST_SASCHIROB_MCP_RETIREMENT.md`.

## Demo project

| Field | Value |
|-------|------|
| Project id | `saschirob-pdu-01` |
| Root (default) | `fixtures/saschirob_pdu` |
| Schematic | `saschirob-pdu.kicad_sch` |
| Real content | rev 0.2: battery voltage sense divider on `power_arch` (4 parts). The other sheets are empty |
| Simulation limits | `V(VBAT_SENSE)` 2.25 V to 2.40 V at 25.6 V (seeded) |
| Gate state with KiCad 10 + bspice 1.0.0 | toolchain PASS, ERC PASS, simulation PASS, layout DRC PASS with schematic parity (routed divider coupon, 2026-12-06), fabrication PASS (full pack + zip when live tools run) |
| PCB | routed 30 mm x 20 mm divider coupon (`saschirob-pdu.kicad_pcb`); full PDU layout still planned |

## Operator commands

```powershell
$env:BOARDCRAFT_REPO_ROOT = (Get-Location).Path
cargo run -p boardcraft-mcp -- load-demo
cargo run -p boardcraft-mcp -- run-erc --project-id saschirob-pdu-01
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\sync-saschirob-pdu-fixture.ps1
```

## Roadmap boards

1. **saschirob-pdu** (active skeleton)
2. **saschirob-servo-hub** - FE-URT class bench adapter
3. **saschirob-estop-io** - MCU sense and watchdog
4. **saschirob-dock** - pogo and IR dock

## Cross-craft

| Craft | Role |
|-------|------|
| **robotcraft** | Saschibot kinematics, fab CAD ingest (phase 2), sim dojos |
| **makercraft** | Bench bring-up after gerbers |
| **norirobotics-mcp** | A3 reference math, not vendor schematics |