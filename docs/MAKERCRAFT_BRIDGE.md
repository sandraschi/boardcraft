# BoardCraft and MakerCraft

## Split of responsibility

| Stage | BoardCraft | MakerCraft |
|-------|------------|------------|
| Schematic ERC | orchestrates `kicad-cli` | - |
| SPICE validation | orchestrates `bspice` | - |
| PCB DRC / Gerbers | orchestrates `kicad-cli` | - |
| BOM / pick-place export | generates artifacts | may consume for job setup |
| CNC / 3D print | - | G-code lint, Klipper/GRBL |
| Bench instruments | - | scope, logic analyzer, Bus Pirate |
| Reflow / assembly | documentation checklist | workshop skills |

## User story

1. BoardCraft: gate dashboard all green through `fabrication_ready`.
2. Export Gerber zip + BOM to a known folder under the project.
3. MakerCraft: optional `project` workspace (Tier 2+) opens BOM for stocking check; CNC tab for enclosure milling from STEP exported in BoardCraft Tier 4.

## Shared skills (planned Tier 3)

Cross-link in HELP.md **Other Crafts**:

- `makercraft` skill `vienna-makerspaces`
- `makercraft` skill `buying-guide`
- New `boardcraft` skill `simulate-before-route` (workflow)

No Rust crate dependency between repos (CRAFT_FLEET_RULES).

## Vienna / Happylab narrative

Aligns with fleet thesis **Bench-in-a-Box**: student designs PSU in BoardCraft, simulates, orders JLCPCB, assembles at Metalab bench using MakerCraft instrument capture for bring-up debug.