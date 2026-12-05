# BoardCraft fixtures

## demo_hv_divider

Tier 1 walking skeleton: empty-but-valid KiCad 10 schematic and project used for:

- `kicad-cli sch erc` (expect 0 errors on a clean sheet)
- `bspice import` when BetterSPICE is installed (`BSPICE_PATH` or on PATH)

Paths in the demo seed are relative to the boardcraft repo root (`fixtures/demo_hv_divider`).

## saschirob_pdu

**Saschirob PDU** hierarchical schematic (dogfood). Canonical source:
`electronics/saschirob-pdu/`. Refresh this mirror with
`scripts/sync-saschirob-pdu-fixture.ps1`. Demo id: `saschirob-pdu-01`.