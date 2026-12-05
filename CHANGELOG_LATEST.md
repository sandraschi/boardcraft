# 0.2.1

Gate integrity release. **Replaces 0.2.0, whose gates could report PASS without evidence.**
Adapters are now checked against the real tools: kicad-cli 10.0.3 and bspice 1.0.0.

## Fixed

- ERC and DRC reported PASS when kicad-cli wrote no report. A missing or unparseable
  report, or an unexpected exit code, is now FAIL.
- DRC ignored unrouted nets. `unconnected_items` and `schematic_parity` are counted.
- `bspice import` alone passed the simulation gate. Only a transient with limits that hold can.
- The bspice import report and transient output were parsed with guessed keys, so counts
  were always 0 and no probe was ever found. Parsers use the real shapes and reject others.
- Limits passed when the probe was missing or no limits were set. Both now fail. Limits are
  checked as minimum and maximum over the last 20 % of the run, not the last sample.
- `bspice validate` errors now fail the gate (the result was discarded).
- `demo-pcb-01` ran ERC on a `.kicad_pcb`. PCB-only projects skip ERC.
- A tool run that does not complete records FAIL instead of leaving an older PASS.
- Walkthroughs report every step instead of stopping at the first failure.

## Added

- `waive-gate` (CLI only): waive the simulation gate with a written reason, for boards with
  nothing to simulate. Layout sign-off accepts a passed or waived simulation gate.
- `set-sim-limits` (CLI and MCP `boardcraft_set_sim_limits`), `run-spice-validate`
  (CLI and MCP), per-project transient stop time.
- BetterSPICE default install path is probed; the KiCad probe picks the highest version.

## Known gaps

No demo project is green yet, you cannot open your own KiCad project, and gates do not go
stale when inputs change. See `docs/assessments/2026-12-05_fable-5.2_assessment.md`.

Requires user-installed KiCad (`kicad-cli`) and, for the simulation gate, BetterSPICE (`bspice`).
