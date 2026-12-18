---
created: 2026-12-18T16:27:00+01:00
agent: cursor
model: grok-4.7
status: done
tags: [boardcraft, easyeda, handover]
pinned_head: unknown
pinned_dirty: yes
supersedes: HANDOVER_2026-12-17_0158_cursor_status-refresh.md
---

## What's happening right now

EasyEDA Pro 4.1.128 is installed for the current user. BoardCraft probes `easyeda-pro.exe` onto the toolchain snapshot. KiCad gates are unchanged. kicad-mcp stays the side tool for `.kicad_*` files.

## Last concrete action

`winget install --id JLC.EasyEDA.Pro --exact --scope user` succeeded. Exe: `%LOCALAPPDATA%\Programs\easyeda-pro\easyeda-pro.exe`. `--help` header: `EasyEDA Pro 4.1.128.eafc08c8`. Wrote `mcp-central-docs/integrations/easyeda/README.md`. BoardCraft: `adapters/easyeda.rs`, `ToolchainSnapshot.easyeda_pro`, toolchain gate message suffix, sidebar label, `docs/help/OTHER_CRAFTS.md`, `docs/help/USAGE.md`, `docs/ARCHITECTURE.md`. `cargo test -p boardcraft-core --lib adapters::easyeda` : 2 passed. Did not run `scripts\verify.ps1`. Did not launch the GUI. Did not sign in.

## Next step

Operator signs in once in EasyEDA Pro. Then one named `.eprj3` opened with `easyeda-pro open --path` and closed with `session close`, checking the JSON `ok` field and the files on disk. Do not bind `--mcp http` (vendor example port 3030) until `claim_ports.py` assigns a port. `verify.ps1` must not start the GUI.

## Blockers

No EasyEDA account was created in this session. Headless ERC/DRC/Gerbers still require `kicad-cli`. The vendor CLI talks to a running editor session.

## Open items from earlier handovers

From `HANDOVER_2026-12-17_0158_cursor_status-refresh.md`, still open and not touched here:

- Clear the stale `## Unreleased` block in `CHANGELOG.md`.
- Saschirob is still the sense-divider schematic plus the routed coupon, not the full PDU.
- Violation lists have no coordinates. German covers menus, commands, sidebar, and workbench names.

## Context the next agent needs

Fleet writeup is the source of truth for commands: `mcp-central-docs/integrations/easyeda/README.md`. Trust `easyeda-pro --help` on the installed build when it disagrees. Do not vendor third-party EasyEDA MCP servers. The `LICENSE` file beside the exe is the Electron notice. The EULA pdf is in the same folder. `.bak` copies from this edit use the suffix `.20261218_1627.bak`.
