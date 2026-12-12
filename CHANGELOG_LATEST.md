# BoardCraft v0.4.0

Changes since v0.3.2:

- docs(booklet): add DesignCraft A5 PDF + EPUB 3 Owner's Manual and vendored builder
- assets and docs: demo-pcb-01 passes; screenshots retaken
- fix(app): thin copper drew as dashes in the Board view
- fix(fixture): the 8 DRC errors and 16 warnings of the microwave demo board
- fix(core): fabrication pack must carry the board outline; bare boards need no BOM

## Install

Download the per-user `boardcraft-0.4.0-setup.exe` (no admin rights, adds a
Start Menu entry and an uninstaller) or the plain `.exe` files below.
`SHA256SUMS.txt` lists the checksums. The owner's manual is attached as PDF
(print, A5) and EPUB (phone, tablet, e-reader). The exes are unsigned:
Windows SmartScreen may ask, choose "More info" then "Run anyway".

---

_Previous release notes, kept for reference (full history in CHANGELOG.md):_

# BoardCraft v0.3.2

Bugs, gaps and stale files after 0.3.1. Every screen was looked at through the app's own
`--screenshot`, in both themes.

## Highlights

- **Light theme readable.** The workbench area was dark text on a dark background.
- **Board view:** drawn with a depth buffer, with copper tracks and silkscreen; the probe
  marker sits on the pad.
- **Gate status is the evaluated one everywhere.** Schematic, Simulation, Board and
  Fabrication showed the stored record, so a stale or blocked gate still read "pass" there.
- **What failed:** the entries of the last ERC and DRC report are listed in the app.
- **Boards without a schematic** skip simulation instead of staying blocked before DRC.
- **Command palette (Ctrl+K)** runs commands; German texts for menus, commands, sidebar
  and workbench names.
- **Paths on screen show the home folder as `~`**, also in the context sent to the chat
  model. Screenshots in `assets/` carry no account name.
- **Demos:** `saschirob-pdu-01` passes all five gates, `demo-psu-01` passes ERC and
  simulation (schematic only), `demo-pcb-01` fails DRC with 8 real errors and is kept as
  the example of a failing gate.

## Known limits

- The findings lists show KiCad's texts in KiCad's UI language and no positions.
- The board view has no zoom or pan and no soldermask.
- German covers menus, commands, sidebar and workbench names only.
- Gated simulation needs BetterSPICE; the ngspice path only exports a netlist.
- The only board that passes all gates is a three-part divider coupon.

## Verify

```powershell
$env:BOARDCRAFT_REPO_ROOT = (Get-Location).Path
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify.ps1
```
