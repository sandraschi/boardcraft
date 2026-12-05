# 0.2.0

First public beta: Tier 2 electrical sign-off for KiCad + BetterSPICE.

- Gate pipeline: toolchain, ERC, SPICE import/tran, DRC, fabrication gerbers and BOM
- In-repo demos: rectifier PSU (`demo-psu-01`), microwave PCB (`demo-pcb-01`), Saschirob PDU (`saschirob-pdu-01`)
- Canonical Saschirob KiCad under `electronics/saschirob-pdu/` with CI fixture sync
- egui workstation: gates workbench, Help Center with Operator / Ecosystem / Reference panels (fleet stack map, dogfood guide)
- CLI and MCP (`boardcraft-mcp`): status, gates, tier2 walkthrough
- Windows installer (NSIS), portable zip, and SHA256 checksums

Requires user-installed KiCad (`kicad-cli`) and optional BetterSPICE (`bspice`). Set `BOARDCRAFT_REPO_ROOT` to the repo when using fleet PDU paths.