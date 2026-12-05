# BoardCraft HANDOVER

Updated: 2026-12-05.

## State

Tier 2 beta packaging landed: **v0.2.0**, **56 tests**, **`craft-floor.ps1` ok**, fixtures in-repo, Help Center, release scaffold.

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

- GitHub push (16 split commits on `master`; each batch capped at 10 files per fleet rule).
- Session-log admission name tick.
- Real UI screenshots (placeholders in `assets/*.jpg`; see `scripts/capture-beta-screenshots.ps1`).
- NSIS build run (`scripts\release.ps1`) not executed this session.
- Chat model wiring (Tier 3).