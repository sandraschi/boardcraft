# Gate pipeline, simulation and fabrication packs

Every BoardCraft gate is **fail-closed**: a missing report, non-zero exit code or stale input SHA-256 fails the gate automatically.

## Gate sequence

1. **Toolchain probe**: verifies `kicad-cli` and `bspice` binaries.
2. **ERC (Electrical Rule Check)**: runs `kicad-cli` ERC; counts unconnected pins and checks schematic parity.
3. **SPICE Simulation**: imports schematic netlist, runs transient simulation (`bspice`) and checks settled-window voltage/current limits. Always inspect `import_report.json` to see if any parts were skipped or approximated. (Microcontroller boards without SPICE models require a written CLI simulation waiver.)
4. **DRC (Design Rule Check)**: runs `kicad-cli` DRC with schematic-to-PCB parity.
5. **Fabrication pack**: generates Gerbers, drill files, position file, BOM and a zip when `board_pcb_relpath` is set (fails if any required part is missing; PCB-only projects have no BOM).

## JLCPCB assembly export (`jlc-export`)

After the fabrication pack passes, run `jlc-export` (MCP `boardcraft_jlc_export`) to write `jlc/gerbers.zip`, `bom_jlc.csv` and `cpl_jlc.csv`. BoardCraft only writes assembly files when every assembled part has `LCSC` and `MPN` fields, every cable connector has a signed mating record, and no board parts are duplicated loose in a linked MakerCraft manifest. Always verify part rotation (`JLC_Rotation`) in JLCPCB's preview before ordering.
