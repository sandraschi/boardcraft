# Storytold ArtCraft Beta - BoardCraft checklist

Updated: 2026-12-06 (Tier 3 beta candidate, release **v0.3.1**).

Target intake: https://getartcraft.com/beta

## Beta fit (summary)

- **Pair with MakerCraft** in intake text (electronics design -> fab bench).
- **Tier B at submit**, aiming Tier A after generic onboarding (install KiCad + BetterSPICE docs).

## Repo gates

- [x] 3-tier Pure-Rust workspace (`boardcraft-core`, `boardcraft-mcp`, `boardcraft-app`)
- [x] `#![forbid(unsafe_code)]` + clippy deny unwrap/expect/panic/todo/unimplemented
- [x] >= 50 tests (141 as of 2026-12-07, 5 of them live)
- [x] Fresh clone builds on Windows without `D:\Dev\repos` paths in source
- [x] No `../../../` git dependencies
- [x] README feature matrix honest (Implemented / Partial / Planned)

## Product gates

- [x] Gates workbench screenshot (dark) - `assets/gates_dark.png` via capture script
- [x] Gates workbench screenshot (light) - `assets/gates_light.png`
- [x] Simulation workbench - `assets/simulation_dark.png` (use `-WithLiveRun` for live tran curves)
- [x] Settings toolchain panel in sidebar
- [x] Eight menus + 5-item Help minimum
- [x] `HELP.md` + Pitfalls (`docs/help/PITFALLS.md`)
- [x] Chat dock with explicit no-model error and Ollama + read-only slash commands

## Release gates

- [x] `scripts\release.ps1` vendored; plain `.exe` assets
- [ ] NSIS installer optional first beta (template present)
- [x] CHANGELOG + version 0.3.1 < 1.0

## Legal / notices

- [x] Licenses dialog in Help menu (embedded `LICENSES_TEXT`)
- [x] No BetterSPICE source in repo

## Fleet wiring (post-beta)

- [ ] `craft-launcher` card registered in launcher (metadata file present)
- [x] `mcp-central-docs/projects/boardcraft/` mirror README
- [ ] Session log admission name approved