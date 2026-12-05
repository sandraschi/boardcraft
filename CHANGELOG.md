# Changelog

## Unreleased

- Saschirob PDU dogfood: `fixtures/saschirob_pdu`, seed `saschirob-pdu-01`, sync script, `docs/SASCHIROB_DOGFOOD.md`.
- Canonical KiCad moved to `electronics/saschirob-pdu/`; `rust-saschirob-mcp` is read-only checkout only.

## 0.2.0 - 2026-12-05

- Tier 2 gate pipeline: spice tran + limits, DRC, gerber export
- KiCad rectifier and microwave PCB fixtures in-repo
- Eight-menu egui shell, Help Center, command palette, EN/DE labels
- Multilevel docs under `docs/` and `docs/help/`
- MCP/CLI `tier2` walkthrough; 50+ tests
- Craft scaffold: start.ps1, release.ps1, craft-floor, xtask, NSIS template

## 0.1.0 - 2026-12-05

- Tier 0-1 scaffold: gates, ERC, spice import, MCP, minimal UI