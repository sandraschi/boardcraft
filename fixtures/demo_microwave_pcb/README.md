# KiCad microwave PCB demo (fixture)

Copied from KiCad 10 stock demo `demos/microwave` (GPL). PCB-only sample for `kicad-cli pcb drc` and gerber export gates.

No matching schematic in this folder; use project `demo-pcb-01` in seed JSON.

Modified for BoardCraft (2026-12-07). KiCad 10 reported 8 DRC errors and 16 warnings on the stock file:
the four RF lines (footprint `POLY`) are copper polygons joining pad 1 and pad 2, which KiCad
accepts only from a net-tie footprint, and their reference and value texts were 0.076 mm high.
Changed: each `POLY` footprint got `(net_tie_pad_groups "1,2")` and the attributes
`smd board_only exclude_from_pos_files exclude_from_bom` (they are copper, not parts); the
reference and value texts are 1 mm, hidden. The copper is unchanged (the F.Cu gerber is
identical). DRC with all severities: 0 violations.
