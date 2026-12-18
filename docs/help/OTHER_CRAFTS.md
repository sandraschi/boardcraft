# Other Crafts

BoardCraft is one leg of the Storytold maker stack:

```
LogicCraft -> BoardCraft -> MakerCraft
(digital)     EasyEDA Pro layout, KiCad gates, BetterSPICE
              CNC, print, reflow sit in MakerCraft
```

## MakerCraft (physical bench)

MakerCraft owns machine profiles, G-code, and shop workflows. BoardCraft owns **electrical sign-off** before you mill, print, or order PCBs.

Handoff artifact (planned): gate summary JSON + gerber zip path + BOM CSV path that MakerCraft can attach to a job ticket.

See `docs/MAKERCRAFT_BRIDGE.md`.

## EasyEDA Pro (layout editor)

EasyEDA Pro is the free desktop editor BoardCraft probes for new layout work (LCSC parts, JLCPCB). The toolchain snapshot field `easyeda_pro` is the path to `easyeda-pro.exe`. The same binary is the vendor CLI and an MCP server (`easyeda-pro --mcp stdio`). It does not replace the KiCad gates: `toolchain_ready` still requires `kicad-cli`.

Full writeup: `mcp-central-docs/integrations/easyeda/README.md`.

## kicad-mcp (side tool)

kicad-mcp stays the side tool for KiCad files: IPC edits, library search, and headless exports on `.kicad_sch` / `.kicad_pcb`. BoardCraft still proves ERC, DRC, simulation, and the fabrication pack with `kicad-cli` and `bspice`.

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