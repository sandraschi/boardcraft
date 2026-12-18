---
created: 2026-12-17T01:58:00+01:00
agent: cursor
model: grok-4.7
status: done
tags: [boardcraft, rust, handover]
pinned_head: 4ec61cd
pinned_dirty: 1
supersedes: HANDOVER.md
---

## What's happening right now

`master` is clean at `4ec61cd` (`origin/master`), version **0.4.0** (tag `v0.4.0` on `bfeaaa3`, 2026-12-12). The bare `HANDOVER.md` (updated 2026-12-07, plus a 2026-12-08 note) is legacy and stops at v0.3.2. It is not the current state.

## Last concrete action

Read `git log v0.4.0..HEAD`, `Cargo.toml` (`version = "0.4.0"`), `CHANGELOG.md`, and `HANDOVER.md`. Working tree was clean before this file. Commits after the tag: `20ec914` (v0.4.0 screenshots and owner's manual), `6381a1b` (HELP.md Help Center sections), `b3ab45f` (Linux and macOS CI), `4ec61cd` (LF line endings and a single trunk).

## Next step

Clear the `## Unreleased` block in `CHANGELOG.md`. It repeats the v0.4.0 fixes (outline in the fab pack, bare boards without a BOM, `demo-pcb-01` DRC, thin copper) that already shipped.

## Blockers

None.

## Open items from earlier handovers

From `HANDOVER.md` (2026-12-07):

- Still open: Saschirob is still the sense-divider schematic plus the routed coupon, not the full PDU.
- Still open: violation lists have no coordinates (`violations.rs` has no position fields). German covers menus, commands, sidebar, and workbench names.
- Closed in v0.4.0: `demo-pcb-01` is no longer the red microwave example. Changelog says its 8 DRC errors and 16 warnings were fixed and the board passes DRC and fabrication.
- Closed: the 2026-12-08 AGY token-limit pause. Later commits are on `master` and match `origin/master`.

## Context the next agent needs

Do not edit `HANDOVER.md`. It is read-only legacy. `CHANGELOG_LATEST.md` matches v0.4.0. Test count in the changelog at that release is 154 (5 live); this refresh did not re-run `scripts\verify.ps1`.
