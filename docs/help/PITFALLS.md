# Pitfalls and safety

## Licences and subprocess boundary

- **BoardCraft** is MIT OR Apache-2.0.
- **KiCad** is GPL: use `kicad-cli` only; do not import KiCad source into this repo.
- **BetterSPICE** is AGPL with Commons Clause: use `bspice` CLI only; do not vendor engine code or models in git.

Help > **Licenses and notices** lists shipped BoardCraft notices; external tools remain user-installed.

## KiCad 10 vs 11 hybrid fleets

Probe with `kicad-cli --version`. Pin `KICAD_CLI_PATH` to the stable build you DRC with. ERC and DRC reports are JSON; format drift is handled in adapters but unexpected fields may require adapter updates.

## BetterSPICE model library

Full vendor library is large (optional installer). Schematic-only tutorials work with built-in models; KiCad import may mark parts **skipped** or **approximated**. Read `import_report.json` before trusting the simulation gate.

## Import without ground

`bspice validate` / `op` / `tran` fail with `E_NO_GROUND` when the imported schematic has no global ground symbol. Fix the KiCad schematic, re-run ERC, then re-import.

## Agent write safety

MCP write tools must stay under `BOARDCRAFT_WRITE_ROOT`. Do not point automation roots at production fab folders without version control.

## SmartScreen (Windows)

BetterSPICE installers are not code-signed yet. Verify SHA256 from the GitHub release before running.