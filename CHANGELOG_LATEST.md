# BoardCraft v0.6.1 (2026-12-31)

- Added task-oriented 5-chapter User Guide (`docs/guide/`), `Help -> User Guide...` menu item, and rebuilt offline PDF/EPUB 3 Owner's Manual (`docs/booklet/`).

---

# BoardCraft v0.6.0

Changes since v0.5.1:

- test(easyeda): serialise the two tests that set EASYEDA_PRO_PATH
- build: take craft-biz-ui from its git tag, update zip and serde_json
- docs: JLCPCB assembly export, rules and fields
- feat(saschirob-pdu): LCSC/MPN on R1, R2, C1; live JLC export test
- feat(jlc): JLCPCB assembly export with board-part rules
- feat(easyeda-format): DXF board outline, placement JSON and CLI (step 2)
- test(fixtures): KiCad stock demo demo_pic_programmer, part 2 of 2
- test(fixtures): KiCad stock demo demo_pic_programmer, part 1 of 2
- test(fixtures): KiCad stock demo demo_coldfire, part 5 of 5
- test(fixtures): KiCad stock demo demo_coldfire, part 4 of 5
- test(fixtures): KiCad stock demo demo_coldfire, part 3 of 5
- test(fixtures): KiCad stock demo demo_coldfire, part 2 of 5
- test(fixtures): KiCad stock demo demo_coldfire, part 1 of 5
- docs: catalog, desk and new demo fixtures; attribution for the KiCad demos
- feat(app): dashboard desk, catalog UI and translations
- feat(mcp): catalog tools; seeds and tests for the PIC and ColdFire demos
- feat(core): board-design catalog search/download and SVG-to-PNG plots
- test(easyeda-format): fixtures for replay, paths, PCB extraction, project folder
- feat(easyeda-format): clean-room .eprj3 PCB reader (outline, stackup, placements, 3D shell)
- docs(prd): plan the EasyEDA lane for the next minor release
- docs(easyeda-format): clean-room reader specification for step 1
- fix(mcp): negotiate protocolVersion on initialize instead of hardcoding 2026-07-28

## Install

Download the per-user `boardcraft-0.6.0-setup.exe` (no admin rights, adds a
Start Menu entry and an uninstaller) or the plain `.exe` files below.
`SHA256SUMS.txt` lists the checksums. The owner's manual is attached as PDF
(print, A5) and EPUB (phone, tablet, e-reader). The exes are unsigned:
Windows SmartScreen may ask, choose "More info" then "Run anyway".

---

_Previous release notes, kept for reference (full history in CHANGELOG.md):_

# BoardCraft v0.5.1

Changes since v0.5.0:

- Help Center tabs are clickable. Each tab opens its own page.
- The desk has skins, a seven-language picker, a chat dock, LLM settings, and switches for the left sidebar and the button bar.
- Workbench labels, gate status words, and BoardCraft gate messages follow the language picker, including French, Spanish, Japanese, Korean, and Chinese. KiCad and BetterSPICE report lines stay in the tool language.
- Owner's manual PDF and EPUB rebuilt for this version.

## Install

Download the per-user `boardcraft-0.5.1-setup.exe` (no admin rights, adds a
Start Menu entry and an uninstaller) or the plain `.exe` files below.
`SHA256SUMS.txt` lists the checksums.
The exes are unsigned: Windows SmartScreen may ask, choose "More info" then
"Run anyway".

## Verify

```powershell
$env:BOARDCRAFT_REPO_ROOT = (Get-Location).Path
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify.ps1
```

---

_Previous release notes, kept for reference (full history in CHANGELOG.md):_

# BoardCraft v0.5.0

Changes since v0.4.0:

- Welcome modal on first launch, and File > Setup wizard. The wizard checks KiCad, BetterSPICE, and optional EasyEDA Pro, can load the demo, and can run the gates. It does not install tools, and a missing tool stays missing.
- EasyEDA Pro client probe. Gates still use kicad-cli and bspice.
- Help menu matches the craft Help suite (Getting Started through About), plus Bundled Skills for the operator skill that ships in the repo. The Help Center renders markdown in a side-tab window.
- docs/ONBOARDING.md records account and cost: BoardCraft, KiCad, and the EasyEDA editor are free; EasyEDA sign-in is a JLCPCB account; paid EasyEDA plans are optional.

## Install

Download the per-user `boardcraft-0.5.0-setup.exe` (no admin rights, adds a
Start Menu entry and an uninstaller) or the plain `.exe` files below.
`SHA256SUMS.txt` lists the checksums. The owner's manual attached to v0.4.0
still describes the desk; this release does not rebuild that PDF or EPUB.
The exes are unsigned: Windows SmartScreen may ask, choose "More info" then
"Run anyway".

## Verify

```powershell
$env:BOARDCRAFT_REPO_ROOT = (Get-Location).Path
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify.ps1
```
