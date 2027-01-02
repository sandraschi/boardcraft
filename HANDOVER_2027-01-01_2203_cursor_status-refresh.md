---
created: 2027-01-01T22:03:00+01:00
agent: cursor
model: grok-4.7
status: done
tags: [boardcraft, rust, handover]
pinned_head: 7f3601a
pinned_dirty: 1
supersedes: HANDOVER_2026-12-19_0233_cursor_v051.md
---

## What's happening right now

`master` is clean at `7f3601a` (`origin/master`), tag **v0.6.1**. `Cargo.toml` and `CHANGELOG_LATEST.md` say 0.6.1 (2026-12-31). The newest handover before this one is `HANDOVER_2026-12-19_0233_cursor_v051.md` and stops at v0.5.1. The Dec 17 refresh (`HANDOVER_2026-12-17_0158_cursor_status-refresh.md`) still describes v0.4.0.

## Last concrete action

Read `git log`, `git status` (clean), `Cargo.toml` (`version = "0.6.1"`), `CHANGELOG.md`, `CHANGELOG_LATEST.md`, and the dated handovers from 2026-12-17 through 2026-12-19. Commits after tag `v0.6.0` (`5811fee`): `6caca5d` screenshots and manual, `900ac05` README, `f6b90bd` user guide, `20acfbf` booklet rebuild, `017be7d` Help > User Guide, `7f3601a` version bump. Did not re-run `scripts\verify.ps1`.

## Next step

Add a `## 0.6.1` section to `CHANGELOG.md`. That file jumps from `## 0.6.0` to `## Unreleased`, and the Unreleased block still describes the JLCPCB export that the 0.6.0 section already lists.

## Blockers

None.

## Open items from earlier handovers

From `HANDOVER_2026-12-19_0233_cursor_v051.md`:

- Still open, not rechecked on screen: Help Center body text was English; seven locales covered chrome, menus, workbench labels, and BoardCraft gate messages.
- Still open, not rechecked: MCP initialize was not in `scripts\craft.config.psd1` smoke (`Mcpb` false).
- Closed by later releases: v0.5.1 was already published in that handover. v0.6.0 and v0.6.1 are tagged on `master`.

From `HANDOVER_2026-12-18_1627_cursor_easyeda-lane.md` and the Dec 19 note:

- Still open: `crates/boardcraft-mcp` has no EasyEDA tool name. Core has `adapters/easyeda.rs` (probe). `easyeda-format` is a separate crate and CLI for `.eprj3` outline, placement JSON, and DXF. No BoardCraft command that calls EasyEDA `open` or `invoke` was found in the MCP crate.

From `HANDOVER_2026-12-17_0158_cursor_status-refresh.md`:

- Still open: Saschirob is still the sense-divider coupon. v0.6.0 added LCSC, MPN, and Manufacturer on R1, R2, and C1. It is not the full PDU.
- Still open: `violations.rs` still has no position fields.
- Closed: the Unreleased block that repeated v0.4.0 is gone from the current `CHANGELOG.md`. A different Unreleased block now repeats the v0.6.0 JLC export.

## Context the next agent needs

Do not edit older `HANDOVER_*.md` or the legacy `HANDOVER.md`. `CHANGELOG_LATEST.md` is the release note that matches 0.6.1. `CHANGELOG.md` does not.
