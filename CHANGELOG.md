# Changelog

## 0.6.0 - 2026-12-24

Changes since v0.5.1 (commit subjects, newest first):

- test(easyeda): serialise the two tests that set EASYEDA_PRO_PATH
- build: take craft-biz-ui from its git tag, update zip and serde_json
- docs: JLCPCB assembly export, rules and fields
- feat(saschirob-pdu): LCSC/MPN on R1, R2, C1; live JLC export test
- feat(jlc): JLCPCB assembly export with board-part rules
- feat(easyeda-format): DXF board outline, placement JSON and CLI (step 2)
- test(fixtures): KiCad stock demo demo_pic_programmer, part 2 of 2
- test(fixtures): KiCad stock demo demo_pic_programmer, part 1 of 2
- test(fixtures): KiCad stock demo demo_coldfire, part 5 of 5
- test(fixtures): KiCad stock demo demo_coldfire, part 4 of 5
- test(fixtures): KiCad stock demo demo_coldfire, part 3 of 5
- test(fixtures): KiCad stock demo demo_coldfire, part 2 of 5
- test(fixtures): KiCad stock demo demo_coldfire, part 1 of 5
- docs: catalog, desk and new demo fixtures; attribution for the KiCad demos
- feat(app): dashboard desk, catalog UI and translations
- feat(mcp): catalog tools; seeds and tests for the PIC and ColdFire demos
- feat(core): board-design catalog search/download and SVG-to-PNG plots
- test(easyeda-format): fixtures for replay, paths, PCB extraction, project folder
- feat(easyeda-format): clean-room .eprj3 PCB reader (outline, stackup, placements, 3D shell)
- docs(prd): plan the EasyEDA lane for the next minor release
- docs(easyeda-format): clean-room reader specification for step 1
- fix(mcp): negotiate protocolVersion on initialize instead of hardcoding 2026-07-28

## Unreleased

- Added: JLCPCB assembly export, `jlc-export --project-id <id> [--manifest <assembly.toml>]` and MCP `boardcraft_jlc_export`. Runs after `fabrication_bom` passed and writes `jlc/gerbers.zip` (gerbers and drill only), `bom_jlc.csv` (Comment, Designator, Footprint, LCSC Part #) and `cpl_jlc.csv` (Designator, Mid X, Mid Y, Layer, Rotation) beside the fabrication pack, plus `report.json`. The BOM and CPL are written only when the board-part rules hold: every assembled part has an `LCSC` C-number and an `MPN`; every cable connector (`J`/`P` or a `Connector*` footprint) has `Mating`, `Contact_Side`, `Pin_1` and a dated `Mating_Checked`; placed and listed parts agree; and an optional MakerCraft assembly names the board once (`board=<pcb name>` in a note) and does not buy one of its parts loose (`LCSC=`/`MPN=` in a note). Every problem is listed. Optional `JLC_Rotation` field per part. Over MCP the manifest must lie under the automation read root.
- Changed: Saschirob PDU coupon R1, R2, C1 carry LCSC, MPN and Manufacturer (C25803 UNI-ROYAL 0603WAF1003T5E, C25804 UNI-ROYAL 0603WAF1002T5E, C14663 YAGEO CC0603KRX7R9BB104; read from lcsc.com 2026-12-22) in the schematic and on the board, so DRC parity stays clean.

## 0.5.1 - 2026-12-19

- Fixed: Help Center tabs sit in their own column, so a click changes the page. A shared markdown cache no longer keeps the first page on screen.
- Added: craft chrome with skins, seven locales, a chat dock, LLM settings, and switches for the left sidebar and the button bar.
- Added: workbench labels, gate status words, and BoardCraft gate messages in French, Spanish, Japanese, Korean, and Chinese. German already covered the menus. KiCad and BetterSPICE report lines stay in the tool language.
- Added: owner's manual PDF and EPUB for this version.

## 0.5.0 - 2026-12-18

- Added: welcome modal on first launch, and **File > Setup wizard** (tools, demo, gates, own board, optional EasyEDA Pro). A missing tool stays missing. `--screenshot` skips the modal.
- Added: EasyEDA Pro desktop client probe (`EASYEDA_PRO_PATH`, PATH, then the per-user install path). The toolchain gate still requires `kicad-cli`.
- Changed: Help menu is the suite from the craft menu standard, including Bundled Skills because `skills/boardcraft-operator/SKILL.md` ships with the repo. **Getting Started** opens the Help Center on Get Started. Help text is rendered markdown with a side tab list. `HELP.md` uses the seven standard headings. Longer manuals stay as further tabs.
- Added: `docs/ONBOARDING.md` and `INSTALL.md` for KiCad, BetterSPICE, and the EasyEDA account.

## 0.4.0 - 2026-12-12

Changes since v0.3.2 (commit subjects, newest first):

- docs(booklet): add DesignCraft A5 PDF + EPUB 3 Owner's Manual and vendored builder
- assets and docs: demo-pcb-01 passes; screenshots retaken
- fix(app): thin copper drew as dashes in the Board view
- fix(fixture): the 8 DRC errors and 16 warnings of the microwave demo board
- fix(core): fabrication pack must carry the board outline; bare boards need no BOM

## Unreleased

- Fixed: the fabrication gate passed a pack without the board outline. It counted gerber
  files, and a board whose plot settings leave Edge.Cuts out (KiCad's microwave demo is
  one) produced a pack no board house can cut. The pack must now contain the outline:
  BoardCraft plots Edge.Cuts itself when the plot settings leave it out and says so, and
  a board without an outline fails.
- Fixed: a bare board (no parts to place) failed fabrication for lack of a BOM. It needs
  none now. A board with parts still needs a BOM from its schematic.
- Fixed: the 8 DRC errors and 16 warnings of `demo-pcb-01`. KiCad's microwave demo draws
  each RF line as a copper polygon joining two pads, which KiCad accepts only from a
  net-tie footprint, and its reference texts were 0.076 mm high. The four `POLY`
  footprints are now net ties, marked as copper (not in BOM or position files) with legal
  hidden texts. The copper is unchanged. `demo-pcb-01` passes DRC and fabrication.
- Fixed: thin copper drew as dashes and stripes in the Board view; triangles narrower
  than a pixel are now filled.
- Tests: 154 (5 live).

## 0.3.2 - 2026-12-07

Bugs, gaps and stale files after 0.3.1.

- Fixed: light theme. The workbench area was drawn on the dark window background with dark
  text and could not be read. It is a proper panel now, and the gate status colours have
  a readable variant for each theme.
- Fixed: Board view. The mesh is drawn with a depth buffer (sorting triangles let the board
  body, copper and silkscreen overpaint each other), copper and silkscreen are exported and
  shown, the mesh is no longer thinned to 12 000 triangles, and the probe marker sits on
  the pad instead of at the height of the tallest part.
- Fixed: Schematic, Simulation, Board and Fabrication showed the stored gate record, so a
  stale or blocked gate still read "pass" there. They show the evaluated status now, as
  the Gates workbench does.
- Fixed: the import dialog showed the last error of any command; it shows its own.
- Fixed: em dashes (one of them mis-encoded) in the app's texts and in docs.
- Added: what a failed ERC or DRC found is listed in the Schematic and Board workbenches
  (`violations` module; rule violations, unrouted nets, schematic parity).
- Added: the Fabrication workbench lists the files of the pack with their sizes.
- Added: the command palette (Ctrl+K) works: filter, click or Enter. It was a text list.
- Changed: View > Language was a switch that changed one label. German now covers the
  menus, the commands, the sidebar and the workbench names; everything else stays English.
- Changed: Commands menu entries are named by what they do ("Run all gates", "Export
  fabrication pack") instead of "Tier 2 walkthrough" and "Export gerbers".
- Changed: paths on screen show the home folder as `~` (gate messages, toolchain panel,
  logs, assistant, and the context sent to the chat model). Stored records and command
  output keep full paths.
- Changed: `demo-psu-01` is ERC-clean (its ground got a PWR_FLAG) and ships limits for
  `V(RECT_OUT)`, so it goes green through ERC and simulation. `demo-pcb-01` stays red and
  says so in its name.
- Assets: new screenshots without account name in any path, taken by
  `scripts/capture-beta-screenshots.ps1 -WithLiveRun` after real tool runs.
- Removed: the mock `gates_*.jpg`, `toolchain_panel.png` (a second copy of the gates
  shot), the tracked `.kicad_prl` files (KiCad's per-user window state).
- Fixed: a project without a schematic has nothing to simulate; its simulation gate is
  recorded as skipped by the runner (like ERC). Before, such a project stayed blocked in
  front of DRC until someone wrote a waiver, so the app could not show its DRC result.
- Tests: 152 (5 live).

## 0.3.1 - 2026-12-07

Fixes for defects in 0.3.0 (2026-12-06). The 0.3.0 Saschirob demo showed all five gates
green on a board that did not match its schematic; that is corrected here. Phase D/E hygiene
for Tier 3 beta intake.

- Fixed: the DRC gate now checks the board against its schematic (`--schematic-parity`)
  whenever a schematic with the board's name sits beside it, and every parity item fails
  the gate whatever severity KiCad gives it. The gate message says whether parity was
  checked. The DRC fingerprint includes the schematic files, so a schematic edit makes a
  DRC result stale.
- Replaced: the Saschirob PDU board. The 0.3.0 file was a hand-written stand-in (one pad,
  100 mm x 70 mm outline). It is now a routed 30 mm x 20 mm coupon of the sense divider
  (R1, R2, C1 from KiCad's own footprint libraries, five tracks), written by
  `scripts/gen-saschirob-pdu-pcb.py` and normalised by `kicad-cli pcb upgrade`. DRC: 0
  violations, 0 unconnected, 0 parity. The demo is green end to end on real files.
- Fixed: board parser. Pad positions are footprint-local in `.kicad_pcb` and are now
  transformed by footprint position and rotation; KiCad 10 net names (`(net "NAME")`,
  no net table) are read; probes match a net exactly or by its last path segment, never
  by substring; a board without an Edge.Cuts outline has no size (no 80 mm x 50 mm
  stand-in).
- Fixed: GLB mesh. glTF metres and Y-up are converted to board millimetres, and node
  transforms are applied (component models were stacked at the origin before).
- Fixed: Board viewport. Layer stack, mesh and probe marker share one projection; the
  probe ring is drawn only when the probe maps to a pad.
- Fixed: `export_glb` / `export_step` remove an older output first and require exit code 0.
- Fixed: import. An id that is already registered is refused unless `replace` is set
  (CLI `--replace`, MCP `replace`, a checkbox in the dialog). PCB-only projects and a bare
  `.kicad_pcb` are accepted. The app dialog reads from the folder you point at, or from
  `BOARDCRAFT_AUTOMATION_READ_ROOT` when that is set. The CLI subcommand is now
  `import-kicad` as documented (`import-ki-cad` stays as an alias).
- Added: fabrication pack depth: drill, position.csv, bom.csv, `fabrication-pack.zip`, and
  `JLCPCB_order_notes.txt` / `Aisler_order_notes.txt` stubs after a successful gerber export.
- Added: Ollama assistant (`BOARDCRAFT_OLLAMA_MODEL`) with read-only slash dispatch
  (`/status`, `/toolchain`, `/projects`, `/gates`) before any LLM call; explicit no-model error.
- Added: `ExportSpiceNetlist` command (`kicad-cli sch export netlist --format spice`) and
  ngspice path probe on the toolchain snapshot (BetterSPICE remains the gated simulation path).
- Added: Ctrl + mouse wheel zooms the app window.
- Added: `scripts/capture-beta-screenshots.ps1` drives `--screenshot` captures for beta assets.
- Fixed: the fabrication gate passes on the whole pack or not at all (gerbers, drill,
  position file and BOM, each written by this run; files of an earlier run are removed
  first). A missing part fails the gate and is named in the message. A PCB-only project
  has no schematic and so no BOM: its fabrication gate fails. In 0.3.0 gerbers alone
  were a PASS.
- Fixed: no gate can be set to pass or skipped by hand. `MarkGate` accepts fail, blocked
  and unknown only; `seed_demo_gates` is removed and the demo PASS fixtures are compiled
  for tests only.
- Fixed: `--smoke` checks something. It used to print OK whatever the walkthrough did; it
  now fails unless every demo evaluates to five gates with none green before a tool run,
  and it says that no tool was run.
- Fixed: Board viewport, found by looking at the real window (`--screenshot`): the mesh
  was drawn with feathered polygons, which turned small triangles into long streaks; the
  layer stack was upside down and ran out of the view; the mesh/stack choice was reset
  on every refresh. The mesh is now one shaded triangle mesh and both views are centred.
- Added: `--screenshot <file.png>` with `--project`, `--workbench`, `--view`, `--scrub`,
  `--theme` and `--run`: the app draws its own window, saves it and exits non-zero when no
  picture was written.
- Tests: 141 (5 live). New live tests: a board whose R1 value differs from the schematic
  fails DRC and gerber export is refused; the PDU fabrication pack has 3 placements and 3
  BOM lines; a board without schematic cannot pass fabrication. The command suite was
  rewritten: its tests returned early instead of failing.
- Removed: `tests/data/tiny_probe_pcb.kicad_pcb` (synthetic; parser tests use real KiCad
  files now).
- Added: `scripts/verify.ps1` (portable local gate) and `scripts/merge-craft-ai-apps.ps1`
  (craft-ai `apps.json` merge). Docs no longer use hardcoded `D:\` paths in examples.

## 0.3.0 - 2026-12-05

Tier 3 open workshop + Tier 4 viewport preview + fleet mesh hooks.

- Added: KiCad project import (`ImportKiCadProject`), MCP/CLI/UI, automation write-root checks on `.bsc` and gerbers.
- Added: Board workbench (exploded layers, GLB mesh, probe-linked highlight, net-aware pads).
- Added: Simulation workbench tran scrub/play with limit bands.
- Added: Sidebar project picker; Modify menu simulation limits editor (`SetSimLimits`).
- Added: `bridge_http` client and MCP tools `boardcraft_kicad_mesh_health`, `boardcraft_kicad_mesh_call` (delegate `sch_*` / `pcb_*` to kicad-mcp).
- Added: `skills/boardcraft-operator/SKILL.md` as MCP resource + `boardcraft_skill_read`.
- Added: `metadata/craft-launcher.json` and `metadata/craft-ai-mcp.apps.fragment.json`.
- Added: Saschirob alpha PCB (`saschirob-pdu.kicad_pcb`) with `VBAT_SENSE` pad; seed links layout path.
- Dependency: `ureq` 2.12 for localhost kicad-mcp HTTP.

## 0.2.1 follow-on (included in 0.3.0 history)

- Added: gate staleness. Each tool result stores SHA-256 fingerprints of the files it read
  (taken before the tool starts). A PASS or FAIL whose inputs changed reads STALE and blocks
  the gates after it. Gerber export refuses a stale DRC.
- Added: gate history (append-only SQLite table), `gate-history` CLI command and MCP tool
  `boardcraft_gate_history`.
- Changed: validate and transient results are tied to the files the last import read.
- Dependency: `sha2` 0.11.
- Saschirob PDU rev 0.2: `power_arch` has its first real circuit, the battery voltage sense
  divider. `saschirob-pdu-01` is the first demo that is PASS through simulation (layout and
  fabrication are skipped: no PCB yet). Seeded limit: `V(VBAT_SENSE)` 2.25 V to 2.40 V.

## 0.2.1 - 2026-12-05

Gate integrity pass after the 2026-12-05 assessment (`docs/assessments/`). Adapters are now
checked against the real tools: kicad-cli 10.0.3 and bspice 1.0.0.

- Fixed: ERC and DRC reported PASS when kicad-cli wrote no report (`unwrap_or((0, 0))`).
  A missing or unparseable report, or an unexpected exit code, is now FAIL.
- Fixed: DRC ignored unrouted nets. `unconnected_items` and `schematic_parity` are counted
  (the code read a nonexistent `unresolved` key).
- Fixed: `bspice import` alone passed the simulation gate. Only `tran` with limits that hold can.
- Fixed: import report and transient output were parsed with guessed keys, so counts were
  always 0 and no probe was ever found. Parsers now use the real shapes (`matchedCount`,
  `errors`, line-delimited diagnostics).
- Added: live tests gated by `BOARDCRAFT_LIVE_TOOLS=1`.
- Docs: assessments, tier plan, pitfalls.

## 0.2.0 - 2026-12-04

Tier 2 beta candidate (Storytold ArtCraft intake).

- Desktop app with five gates, SQLite store, embedded demos.
- MCP + CLI on `boardcraft-core::dispatch`.
- KiCad 10 + BetterSPICE adapters.

## 0.1.0

Initial prototype.