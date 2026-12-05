# BoardCraft HANDOVER

Updated: 2026-12-05.

## State

**v0.2.0** published: https://github.com/sandraschi/boardcraft/releases/tag/v0.2.0 (installer, exes, portable zip, SHA256SUMS). **60 tests**, Help multipanel + fleet map, Saschirob PDU dogfood.

**After v0.2.0 (unreleased, 2026-12-05, Claude Fable 5.2):** gate integrity pass. Gates are fail-closed, adapters are verified against kicad-cli 10.0.3 and bspice 1.0.0, **85 tests** (3 live behind `BOARDCRAFT_LIVE_TOOLS=1`). Assessment and open items: `docs/assessments/2026-12-05_fable-5.2_assessment.md`. No demo is green yet; that is the real state, not a regression.

Toolchain on Goliath: bspice 1.0.0 at `%LOCALAPPDATA%\BetterSPICE\bspice.exe` (`BSPICE_PATH` set for the user), upstream docs checkout at `D:\Dev\repos\_upstream\BetterSPICE` (read docs only, never source: clean-room rule in the PRD), installers archived in `D:\Dev\archives\betterspice`. `bspice mcp` is registered in Claude Desktop.

## Verify (Fable / reviewers)

```powershell
Set-Location D:\Dev\repos\boardcraft
$env:BOARDCRAFT_REPO_ROOT = (Get-Location).Path
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo run -p boardcraft-app -- --smoke
powershell -NoProfile -File scripts\craft-floor.ps1
.\start.ps1 -Smoke
```

Demo projects after `load-demo`: `demo-psu-01` (rectifier ERC/spice), `demo-pcb-01` (microwave DRC/gerbers when DRC passes).

## Not done

- Remote: https://github.com/sandraschi/boardcraft (`master`, tag `v0.2.0`).
- Session-log admission name tick.
- Real UI screenshots (placeholders in `assets/*.jpg`; see `scripts/capture-beta-screenshots.ps1`).
- Chat model wiring (Tier 3).
- Next up (assessment order of work): input hashes + stale status + gate history, then open project.
- The v0.2.0 release binaries still contain the false-pass bugs; cut v0.2.1 after the next item or mark v0.2.0 as prerelease.