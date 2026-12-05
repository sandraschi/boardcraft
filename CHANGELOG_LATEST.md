# BoardCraft v0.3.0

Tier 3 open workshop: import KiCad projects, 3D viewport, fleet mesh to kicad-mcp, Saschirob alpha PCB.

## Highlights

- **Open project:** `import-kicad`, MCP `boardcraft_import_kicad`, Insert dialog, write-root enforcement, project picker, simulation limits editor.
- **Viewport:** exploded layer stack, bspice tran scrub/play, KiCad GLB mesh, probe-linked highlight, net-aware pad placement.
- **Fleet mesh:** `boardcraft_kicad_mesh_health` / `boardcraft_kicad_mesh_call` (HTTP to kicad-mcp default `127.0.0.1:11016`), bundled `skill://boardcraft-operator/SKILL.md`, MCP resources, `metadata/craft-launcher.json` and craft-ai fragment.
- **Saschirob PDU:** alpha `saschirob-pdu.kicad_pcb` with `VBAT_SENSE`; live tier2 no longer skips layout DRC when a PCB is linked.

## Verify

```powershell
Set-Location D:\Dev\repos\boardcraft
$env:BOARDCRAFT_REPO_ROOT = (Get-Location).Path
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo run -p boardcraft-app -- --smoke
powershell -NoProfile -File scripts\craft-floor.ps1
```