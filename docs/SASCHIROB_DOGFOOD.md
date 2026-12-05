# Saschirob controller board dogfood

BoardCraft proves electrical sign-off for **Saschirob** open-hardware electronics. Nori A3 keeps production PCBs and harness docs private; this path is the fleet-open alternative aligned with [`rust-saschirob-mcp`](../../rust-saschirob-mcp) and [`robotcraft`](../../robotcraft).

## Two-repo layout

| Repo | Role |
|------|------|
| **rust-saschirob-mcp** | **Canonical** KiCad under `electronics/saschirob-pdu/`; spec in `docs/ELECTRICAL_POWER_SCHEMATIC.md` |
| **boardcraft** | Gate orchestration; **CI mirror** at `fixtures/saschirob_pdu/` (sync script below) |

```
rust-saschirob-mcp/electronics/saschirob-pdu/   <-- edit here
            |
            |  scripts/sync-saschirob-pdu-fixture.ps1
            v
boardcraft/fixtures/saschirob_pdu/              <-- embedded demo + tests
```

## Demo project

| Field | Value |
|-------|-------|
| Project id | `saschirob-pdu-01` |
| Root (default) | `fixtures/saschirob_pdu` |
| Schematic | `saschirob-pdu.kicad_sch` (4 hierarchical sheets) |
| PCB | not yet (layout gates skipped until `.kicad_pcb` exists) |

Load with **Load demo** in the app, MCP `load-demo`, or fresh SQLite store seed.

## Operator commands

```powershell
Set-Location D:\Dev\repos\boardcraft
$env:BOARDCRAFT_REPO_ROOT = (Get-Location).Path
$env:SASCHIROB_REPO_ROOT = "D:\Dev\repos\rust-saschirob-mcp"
cargo run -p boardcraft-mcp -- load-demo
cargo run -p boardcraft-mcp -- erc --project-id saschirob-pdu-01
cargo run -p boardcraft-mcp -- tier1 --project-id saschirob-pdu-01
```

After editing KiCad in saschirob:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\sync-saschirob-pdu-fixture.ps1
```

Optional: set `SASCHIROB_REPO_ROOT` and use canonical tree directly by importing a project with `root_path` pointing at `../rust-saschirob-mcp/electronics/saschirob-pdu` (absolute path on your machine).

## Roadmap boards (not in tree yet)

1. **saschirob-pdu** (this dogfood) - power, E-stop, Feetech buses, 5 V logic
2. **saschirob-servo-hub** - bench FE-URT class adapter, test points
3. **saschirob-estop-io** - RP2040-class sense and watchdog
4. **saschirob-dock** - pogo and IR dock (Saschirob-only)

## Cross-craft

| Craft | Touches electronics how |
|-------|---------------------------|
| **MakerCraft** | Bench bring-up after gerbers (see `MAKERCRAFT_BRIDGE.md`) |
| **RobotCraft** | URDF and mechanical plans; link only, no crate dependency |
| **rust-saschirob-mcp** | Feetech protection firmware (complements, does not replace, PDU) |
| **norirobotics-mcp** | A3 reference math in `DIY_A3_EQUIVALENT.md`, not vendor schematics |

## Nori A3 "trouble" we address

Public Nori docs lag on power and cabling; their EE hiring focuses on **prototype-to-production PCB consolidation**, harnesses, and commissioning fixtures. Dogfood here forces **ERC (and later DRC) on every revision** before Metalab or JLCPCB, with artifacts Fable can review in GitHub.