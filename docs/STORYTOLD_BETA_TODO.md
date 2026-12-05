# Storytold ArtCraft Beta - BoardCraft checklist

Updated: 2026-12-05 (Tier 2 beta candidate).

Target intake: https://getartcraft.com/beta

## Beta fit (summary)

- **Pair with MakerCraft** in intake text (electronics design -> fab bench).
- **Tier B at submit**, aiming Tier A after generic onboarding (install KiCad + BetterSPICE docs).

## Repo gates

- [x] 3-tier Pure-Rust workspace (`boardcraft-core`, `boardcraft-mcp`, `boardcraft-app`)
- [x] `#![forbid(unsafe_code)]` + clippy deny unwrap/expect/panic/todo/unimplemented
- [x] >= 50 tests (56 as of 2026-12-05)
- [x] Fresh clone builds on Windows without `D:\Dev\repos` paths in source
- [x] No `../../../` git dependencies
- [x] README feature matrix honest (Implemented / Partial / Planned)

## Product gates

- [x] Gates workbench screenshot (dark) - placeholder `assets/gates_dark.jpg`
- [x] Gates workbench screenshot (light) - placeholder `assets/gates_light.jpg`
- [ ] Simulation import report view (UI workbench exists; capture pending)
- [x] Settings toolchain panel in sidebar
- [x] Eight menus + 5-item Help minimum
- [x] `HELP.md` + Pitfalls (`docs/help/PITFALLS.md`)
- [x] Chat dock stub with explicit no-model error

## Release gates

- [x] `scripts\release.ps1` vendored; plain `.exe` assets (script not run here)
- [ ] NSIS installer optional first beta (template present)
- [x] CHANGELOG + version 0.2.0 < 1.0

## Legal / notices

- [x] Licenses dialog in Help menu (embedded `LICENSES_TEXT`)
- [x] No BetterSPICE source in repo

## Fleet wiring (post-beta)

- [ ] `craft-launcher` card
- [x] `mcp-central-docs/projects/boardcraft/` mirror README
- [ ] Session log admission name approved