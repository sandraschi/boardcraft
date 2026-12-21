# BoardCraft fixtures

## demo_hv_divider

Tier 1 walking skeleton: empty-but-valid KiCad 10 schematic and project used for:

- `kicad-cli sch erc` (expect 0 errors on a clean sheet)
- `bspice import` when BetterSPICE is installed (`BSPICE_PATH` or on PATH)

Paths in the demo seed are relative to the boardcraft repo root (`fixtures/demo_hv_divider`).

## demo_pic_programmer

KiCad 10 stock demo `demos/pic_programmer`. PIC programmer with PIC12C508A and PIC16F54
sockets, schematic and routed board. Demo id: `demo-pic-01`.

## demo_coldfire

KiCad 10 stock demo `demos/kit-dev-coldfire-xilinx_5213`. ColdFire MCF5213 microcontroller
board with schematic and layout. Demo id: `demo-coldfire-01`. The drawing check can pass.
The drawing check and the layout check can both run. 146 footprint-library warnings remain. Circuit simulation cannot run the MCU.

## saschirob_pdu

**Saschirob PDU** hierarchical schematic (dogfood). Canonical source:
`electronics/saschirob-pdu/`. Refresh this mirror with
`scripts/sync-saschirob-pdu-fixture.ps1`. Demo id: `saschirob-pdu-01`.