# BoardCraft HANDOVER

Updated: 2026-12-05.

## State

**v0.3.0** (in progress to publish): Tier 3 open workshop + Tier 4 viewport + fleet mesh hooks.

Prior releases: **v0.2.0** beta, **v0.2.1** gate integrity (staleness, history, fail-closed adapters).

**111 tests** (`cargo test --workspace`), clippy `-D warnings`, craft-floor `ok`. Live KiCad/bspice tests behind `BOARDCRAFT_LIVE_TOOLS=1`.

## Verify

```powershell
Set-Location D:\Dev\repos\boardcraft
$env:BOARDCRAFT_REPO_ROOT = (Get-Location).Path
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo run -p boardcraft-app -- --smoke
powershell -NoProfile -File scripts\craft-floor.ps1
```

Demos: `demo-psu-01`, `demo-pcb-01`, `saschirob-pdu-01` (sim green; alpha PCB with `VBAT_SENSE` pad).

## Fleet mesh

- kicad-mcp default `http://127.0.0.1:11016` (`BOARDCRAFT_KICAD_MCP_URL` override).
- MCP: `boardcraft_kicad_mesh_health`, `boardcraft_kicad_mesh_call` (confirm for `sch_*` / `pcb_*`).
- Skill: `skill://boardcraft-operator/SKILL.md`; metadata in `metadata/`.

## Not done (next)

- Saschirob production routing and DRC-green PCB (alpha layout may fail DRC).
- Phase D assistant chat + real fab pack.
- Phase E real UI screenshots (replace `assets/*.jpg` mocks).
- Merge `metadata/craft-ai-mcp.apps.fragment.json` into local craft-ai gateway when roots are set.