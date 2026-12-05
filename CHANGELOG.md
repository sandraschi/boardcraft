# Changelog

## Unreleased

(nothing yet)

## 0.2.0 - 2026-12-05

- Tier 2 gate pipeline: spice tran + limits, DRC, gerber export
- KiCad rectifier and microwave PCB fixtures in-repo
- Eight-menu egui shell, Help Center (Operator / Ecosystem / Reference panels), command palette, EN/DE labels
- Fleet map and Saschirob PDU topics in Help; `docs/help/FLEET_MAP.md`, `docs/saschirob/README.md`
- Saschirob PDU dogfood: `electronics/saschirob-pdu/`, `fixtures/saschirob_pdu`, seed `saschirob-pdu-01`, sync script, `docs/SASCHIROB_DOGFOOD.md`
- Canonical KiCad in boardcraft; `rust-saschirob-mcp` is read-only checkout only
- Multilevel docs under `docs/` and `docs/help/`
- MCP/CLI `tier2` walkthrough; 60+ tests
- Craft scaffold: start.ps1, release.ps1, craft-floor, xtask, NSIS template

## 0.1.0 - 2026-12-05

- Tier 0-1 scaffold: gates, ERC, spice import, MCP, minimal UI