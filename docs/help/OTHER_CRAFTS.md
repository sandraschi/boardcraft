# Other Crafts

BoardCraft is one leg of the Storytold maker stack:

```
LogicCraft  ->  BoardCraft  ->  MakerCraft
(digital)       (KiCad + SPICE)   (CNC, print, reflow)
```

## MakerCraft (physical bench)

MakerCraft owns machine profiles, G-code, and shop workflows. BoardCraft owns **electrical sign-off** before you mill, print, or order PCBs.

Handoff artifact (planned): gate summary JSON + gerber zip path + BOM CSV path that MakerCraft can attach to a job ticket.

See `docs/MAKERCRAFT_BRIDGE.md`.

## kicad-mcp (fleet Python server)

Use kicad-mcp when an agent must **edit** schematics or boards over KiCad IPC. Use BoardCraft when the agent must **prove** ERC/DRC/simulation gates on a manifest.

## LogicCraft

Digital breadboard and logic learning; not a substitute for analog SPICE or KiCad fab.

## rust-saschirob-mcp and RobotCraft (Saschirob PDU dogfood)

Open A3-class **power and controller** electronics for the Saschirob humanoid:

- Canonical KiCad: `electronics/saschirob-pdu/` (this repo)
- Demo id: `saschirob-pdu-01` via `fixtures/saschirob_pdu/`
- Full write-up: [SASCHIROB_DOGFOOD.md](../SASCHIROB_DOGFOOD.md)
- Archived MCP: read-only `rust-saschirob-mcp` checkout; lineage in robotcraft `docs/lineage/RUST_SASCHIROB_MCP_RETIREMENT.md`

RobotCraft owns robot studio and planned fab/sim ingest. No Rust crate dependency between repos.

## craft-launcher (planned Tier 3)

BoardCraft will register beside other `*craft` apps in the fleet launcher with a shared Help and skills index.