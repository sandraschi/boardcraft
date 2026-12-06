# BoardCraft v0.3.1

Gate parity and Saschirob coupon fix from 0.3.0, plus Tier 3 assistant, fab zip, and screenshot automation.

## Highlights

- **No false green:** v0.3.0 showed the Saschirob demo green on a board that did not match its schematic. Now DRC checks schematic parity, the fabrication gate needs the whole pack, no gate can be marked pass by hand, and `--smoke` fails if anything is green before a tool ran.
- **Integrity:** real routed Saschirob divider coupon, parser/mesh/viewport fixes (viewport checked by eye through `--screenshot`).
- **Fab pack:** gerbers + drill + CPL + BOM + `fabrication-pack.zip` + JLCPCB/Aisler checklist notes. A board without a schematic has no BOM and does not pass.
- **Assistant:** Ollama chat with read-only `/status` `/gates` dispatch; `BOARDCRAFT_OLLAMA_MODEL`.
- **SPICE fallback path:** `ExportSpiceNetlist` + ngspice on toolchain probe (bspice still gates simulation).
- **Beta assets:** `scripts/capture-beta-screenshots.ps1` uses `--screenshot`.

## Known limits

- The only green demo is a three-part divider coupon. The other two demos are red because their fixtures have real ERC/DRC errors.
- The 3D mesh shows board body and parts, no copper or silkscreen.
- Gated simulation needs BetterSPICE; the ngspice path only exports a netlist.

## Verify

```powershell
$env:BOARDCRAFT_REPO_ROOT = (Get-Location).Path
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify.ps1
```