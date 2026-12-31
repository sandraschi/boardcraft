# Working headless, CLI, MCP and shortcuts

## CLI (`boardcraft-mcp`) and MCP server (22 tools)

```powershell
$env:BOARDCRAFT_REPO_ROOT = (Get-Location).Path
cargo run -p boardcraft-app -- --smoke
cargo run -p boardcraft-mcp -- load-demo
cargo run -p boardcraft-mcp -- tier2 --project-id demo-psu-01
cargo run -p boardcraft-mcp -- run-drc --project-id demo-pcb-01

# Start folder-locked MCP stdio server (22 boardcraft_* tools)
cargo run -p boardcraft-mcp -- mcp --automation-read-root D:\BoardsIn --automation-write-root D:\BoardsOut
```

Success prints JSON and exits `0`; any gate or tool error prints to stderr and exits `1`.

## Common pitfalls and safety rules

- **A green gate is not a mains/high-current safety approval**: always have high-voltage or high-current boards independently reviewed.
- **`E_NO_GROUND` in simulation**: add a ground symbol to your schematic in KiCad before running SPICE.
- **Pin `KICAD_CLI_PATH`**: if both KiCad 10 and 11 are installed, pin the exact binary you DRC against.
- **Subprocess boundary**: KiCad (GPL) and BetterSPICE (AGPL with Commons Clause) run strictly as external user-installed executables.
- **Agent write roots**: never point `--automation-write-root` at unversioned production fab folders.

## Keyboard shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl + K` | Open Command Palette |
| `F1` or `Ctrl + /` | Open Keyboard Shortcuts |
| `Ctrl + Mouse Wheel` | Zoom UI |
