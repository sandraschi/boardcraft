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
