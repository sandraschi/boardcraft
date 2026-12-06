# Pitfalls and safety

## Portable paths (all developers)

- **Do not** hardcode `D:\...` in scripts, docs, or MCP config. Other machines use other drives and layouts.
- Set `BOARDCRAFT_REPO_ROOT` to the **absolute path of this clone** when resolving fixture paths (`fixtures/...`, `electronics/...`).
- MCP sandboxes: pick any read folder (your KiCad projects) and a write folder under it (`boardcraft-out` is a common default).
- Gate scripts: `scripts\verify.ps1` sets `BOARDCRAFT_REPO_ROOT` from the repo location automatically.

## Licences and subprocess boundary

- **BoardCraft** is MIT OR Apache-2.0.
- **KiCad** is GPL: use `kicad-cli` only; do not import KiCad source into this repo.
- **BetterSPICE** is AGPL with Commons Clause: use `bspice` CLI only; do not vendor engine code or models in git.

Help > **Licenses and notices** lists shipped BoardCraft notices; external tools remain user-installed.

## KiCad 10 vs 11 hybrid fleets

Probe with `kicad-cli --version`. Pin `KICAD_CLI_PATH` to the stable build you DRC with. ERC and DRC reports are JSON; format drift is handled in adapters but unexpected fields may require adapter updates.

## BetterSPICE model library

Full vendor library is large (optional installer). Schematic-only tutorials work with built-in models; KiCad import may mark parts **skipped** or **approximated**. Read `import_report.json` before trusting the simulation gate.

## Installing BetterSPICE on Windows (checked 2026-12-05, bspice 1.0.0)

Releases since 0.6.0 ship patches only. A fresh machine needs two steps, both per-user
(no administrator rights):

1. `BetterSPICE-0.5.0-Windows-Setup.exe` from the 0.5.0 release (`/S` installs silently).
2. `BetterSPICE-1.0.0-Windows-Patch.exe` from the 1.0.0 release. It is a console program
   that asks `[Y/n]`; let it finish, do not stop it mid-run.

Verify both against the `SHA256SUMS.txt` of their release. `bspice.exe` lands in
`%LOCALAPPDATA%\BetterSPICE\`, which BoardCraft probes after `BSPICE_PATH` and `PATH`.

## Model files are resolved next to the .bsc

A KiCad schematic that names a model file (`diode.mod`) imports cleanly but fails
`validate` with `E_MODEL` when the `.bsc` sits in another folder. BoardCraft therefore
writes `<name>.boardcraft.bsc` beside the schematic (git-ignored here).

## Import without ground

`bspice validate` / `op` / `tran` fail with `E_NO_GROUND` when the imported schematic has no global ground symbol. Fix the KiCad schematic, re-run ERC, then re-import.

## Agent write safety

MCP write tools must stay under `BOARDCRAFT_WRITE_ROOT`. Do not point automation roots at production fab folders without version control.

## SmartScreen (Windows)

BetterSPICE installers are not code-signed yet. Verify SHA256 from the GitHub release before running.