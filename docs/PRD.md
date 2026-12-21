# BoardCraft - PRD

**Status:** spec v0.1 scaffold, 2026-12-05.  
**Repo:** [github.com/sandraschi/boardcraft](https://github.com/sandraschi/boardcraft) (clone to any path; set `BOARDCRAFT_REPO_ROOT` to that directory)  
**Family:** ArtCraft pure-Rust craft app; Storytold community beta candidate (paired with **MakerCraft**)  
**Name:** BoardCraft (display). Repo folder `boardcraft`.  
**Name check 2026-12-05:** no `boardcraft` / BoardCraft app on GitHub in the EDA space; generic "board craft" hits are unrelated hobbies.  
**Admission gate item 4:** Sandra requested PRD + scaffold in Cursor session 2026-12-05; formal session-log tick pending.

## 1. One-liner

A native **simulate-before-you-route** flight deck for KiCad projects: one egui workstation and one MCP server that orchestrate **headless KiCad** (`kicad-cli` / IPC via fleet **kicad-mcp** semantics) and **BetterSPICE** (`bspice`) behind a single `Command::dispatch` bus, with explicit **gates** (ERC, SPICE limits, DRC, fab readiness) and honest handoff reports for agents and makers.

## 2. Why Storytold community beta (assessment)

| Criterion | Fit | Notes |
|-----------|-----|-------|
| Visual payoff | Strong | Gate dashboard, scope previews, DRC/sim PASS-FAIL cards; screenshots sell the loop. |
| Generic core (Tier A/B) | Tier B now, Tier A at v0.3 | v0.1 is fleet-first (Goliath has KiCad + BetterSPICE installed). Onboarding path must work on a clean Windows box with documented wrappees. |
| MCP + agent story | Strong | Matches ArtCraft beta narrative; complements BetterSPICE's own `bspice mcp` by owning **project gates** and KiCad fab. |
| MakerCraft adjacency | Strong | MakerCraft ends at **G-code and bench**; BoardCraft ends at **Gerbers and validated analog**. Shared Vienna makerspace / buying-guide skills; "Bench-in-a-Box" thesis #5 in fleet expansion. |
| LogicCraft adjacency | Complementary | LogicCraft = discrete/digital didactics; BoardCraft = analog/power + real KiCad fab (no overlap). |
| ModCraft expansion row | Narrower focus | Master plan listed ModCraft as broad CAD; BoardCraft is deliberately **not** FreeCAD/QCAD - only the KiCad + SPICE + fab strip. |
| Clean clone / beta pitfalls | Must scrub early | No `../../../` path deps; external tools only via env + `which`; see `docs/STORYTOLD_BETA_TODO.md`. |
| Licence narrative | Careful | BetterSPICE is AGPL+Commons Clause - **subprocess only**, never vendored engine. KiCad GPL - same. BoardCraft MIT/Apache. |

**Verdict:** Good beta candidate **next to MakerCraft** once Tier 1 exits: clear workshop story (design on screen, simulate, mill/print via MakerCraft), distinct screenshot, and a gate model agents can reason about. Not beta-ready at scaffold day - target submission after Tier 2 (50+ tests, installer, dark/light shots).

## 3. Why a craft, not a mode (admission gate item 1)

BoardCraft is not a MakerCraft tab (fabrication machines vs KiCad project lifecycle), not LogicCraft (digital breadboard), not kicad-mcp renamed (Python FastMCP + React dashboard vs Rust Pattern-2 viewport craft), and not "run bspice inside MakerCraft" (SPICE engine stays external). It is the **orchestration shell** for two existing fleet backends plus a unified gate manifest.

## 4. Scope

**First release (v0.1) WILL:**

- Open a KiCad project path under automation roots; persist a `BoardProject` manifest in SQLite WAL.
- Probe toolchain: `KICAD_CLI_PATH`, optional `KICAD_IPC_CLI_PATH`, `BSPICE_PATH`.
- Evaluate **gate definitions** from manifest state (demo + user-set sim limits); return PASS/FAIL/BLOCKED with reasons.
- CLI `--json` + MCP stdio (`2026-07-28`) for status, gate evaluation, demo load, toolchain probe.
- egui shell: **Gates** workbench + placeholder workbenches (Schematic, Simulation, Board, Fabrication) marked Partial; `--smoke` exits 0.
- Seed demo project metadata (no checked-in `.kicad_pcb` until Tier 1 fixture).
- Document MakerCraft bridge (`docs/MAKERCRAFT_BRIDGE.md`).

**First release WILL NOT:**

- Embed BetterSPICE or KiCad UI.
- Reimplement SPICE or push-and-shove routing.
- Claim simulation accuracy (delegates to `bspice`).
- Ship vendor model packs.
- Replace kicad-mcp Python server (may delegate HTTP in Tier 2).

## 5. Non-goals (persistent)

- Selling or rebranding BetterSPICE.
- DRM circumvention or grey-market part libraries.
- Altium/Cadence importers in v1 (KiCad + SPICE netlist path only).

## 6. Architecture (RUST_ARTCRAFT_STANDARD)

```
crates/
  boardcraft-core     L1  manifest, gates, adapters (kicad, spice), Command::dispatch, SQLite store
  boardcraft-mcp      L2  clap CLI (--json) + MCP stdio + path sandbox roots
  boardcraft-app      L3  eframe/egui Pattern-2 workstation
```

Integration seams (preference order):

1. **Subprocess `bspice`** for import, validate, tran/op, report (JSON/CSV on stdout).
2. **Subprocess `kicad-cli`** for ERC, netlist, DRC, gerbers (parity with kicad-mcp tools).
3. **Optional Tier 2:** HTTP to local kicad-mcp for IPC CRUD without reimplementing kipy.
4. **Optional Tier 3:** `kicad-mcp` marketplace / 3D assets as MCP resources (read-only).

See `docs/ARCHITECTURE.md` and `docs/TIERED_PLAN.md`.

## 7. Workbenches (L3)

| Workbench | v0.1 | Tier 2+ |
|-----------|------|---------|
| **Gates** | Implemented (dashboard) | Custom gate recipes |
| **Schematic** | Partial (metadata, export links) | SVG preview, ERC launch |
| **Simulation** | Partial (import report, limits) | CSV scope plot, tolerance |
| **Board** | Planned | DRC overlay, 3D preview texture |
| **Fabrication** | Planned | Gerber zip, BOM CSV |
| **Assistant** | Partial skeleton | Full chat per CRAFT_SKILLS_AND_CHAT_STANDARD |

Eight menus per `CRAFT_MENU_BAR_STANDARD.md` (File, Edit, View, Insert, Modify, Commands, Window, Help).

## 8. Gate model (domain core)

Gates are ordered checks on a `BoardProject`:

| Gate | Requires | Blocks |
|------|----------|--------|
| `toolchain_ready` | KiCad CLI + bspice discoverable | all |
| `schematic_erc` | ERC run, zero errors (warnings configurable) | sim + layout export |
| `simulation_transient` | Import report has zero `error` rows; tran PASS vs limits | `layout_ready` |
| `layout_drc` | DRC clean | `fabrication_ready` |
| `fabrication_bom` | BOM generated, required fields | gerber zip |

Limits example: `vout_min`, `vout_max`, `ripple_mv`, `power_dissipation_mw` per part ref.

## 9. Skinning / appearance (PRD gate section 1)

Per `djcraft` / `EGUI_DESKTOP_UI_AND_PARITY.md`:

- Dark + Light + **Bench** skin (slate + amber accent, matches fleet MCP webapps).
- Card decorations for gate PASS/FAIL.
- `Ctrl+wheel` zoom on schematic/board preview panels.
- Persist `%LOCALAPPDATA%\boardcraft\ui.json`.

Tier 0: Dark only. Tier 1 exit: three skins.

## 10. Multilevel help (PRD gate section 2)

- Root `HELP.md` + in-app Help Center tabs per `CRAFT_MENU_BAR_STANDARD.md` §2.3.
- Pitfalls tab: KiCad hybrid 10/11, BSPICE model pack size, GPL tool paths.
- **Other Crafts** tab: MakerCraft, LogicCraft, kicad-mcp (fleet), sdrcraft RF note.

Tier 0: HELP.md + About. Tier 1: full Help Center.

## 11. Enhanced chat (PRD gate section 3)

Chat dock (`Ctrl+J`): provider pill, tools on/off, confirm for write tools, JSONL transcripts.  
System prompt emphasizes **gates** and **never fab without DRC**.  
Tier 1 ships chat; scaffold includes empty dock placeholder.

## 12. LLM discovery (PRD gate section 4)

Per `CRAFT_LLM_PROVIDER_STANDARD.md`: no blind default model; Ollama/LM Studio/OpenAI-compat; BYOK masked keys; Test Connection.

## 13. Settings (PRD gate section 5)

Full window Settings (`Ctrl+,`): Appearance, Toolchain paths, Automation roots, LLM, Agentic MCP card (`boardcraft-mcp mcp` + `start.ps1 -Mcp`), Clear demo data.

## 14. MakerCraft bridge

Physical flow: BoardCraft validates Gerbers/BOM -> MakerCraft runs pick-and-place / CNC / reflow checklist (documentation + shared skills in Tier 2; no hardcoded cross-crate dep).

## 15. EasyEDA lane (planned, next minor release)

**Status 2026-12-21:** Planned. Today BoardCraft only locates `easyeda-pro.exe`
(`adapters::easyeda`, probe only), lists it in the setup wizard and documents install and sign-in
(`docs/help/EASYEDA.md`). It reads no EasyEDA project and runs no EasyEDA command; every gate is
KiCad.

**Why:** EasyEDA Pro (JLC) is the free editor most small-batch boards are drawn in, tied to JLCPCB
fabrication and assembly. Reading its projects lets BoardCraft check, document and hand on those
boards (BOM with LCSC numbers, placements, the enclosure chain to codecad-mcp / SolidCraft /
freecad-mcp) without the user converting to KiCad first.

**Phase A: read EasyEDA projects (native, low risk)**

| Item | Status |
|------|--------|
| `crates/easyeda-format`: clean-room `.eprj3` PCB reader (outline, stackup, placements with LCSC and 3D-model refs, 3D Shell) per `crates/easyeda-format/SPEC.md` | Partial: spec committed, implementation in progress |
| `import-easyeda` (CLI, MCP, app dialog), beside `import-kicad`; manifest records the source as EasyEDA | Planned |
| Board workbench draws the EasyEDA outline and placements | Planned |
| BOM and placement export from the project data (LCSC part numbers) | Planned |
| Enclosure handoff: outline DXF + placement JSON for codecad-mcp / SolidCraft / freecad-mcp | Planned |

Tests need no EasyEDA install, so `verify.ps1` stays deterministic.

**Phase B: drive the EasyEDA client (operator-gated, high risk)**

| Item | Status |
|------|--------|
| EasyEDA DRC through the vendor CLI / MCP (`invoke`, `--mcp stdio`) | Planned |
| Gerber, BOM, pick-and-place and 3D STEP export through the client (component 3D models live in the vendor's online library, so STEP needs the client) | Planned |
| Operator switch; never run by `verify.ps1`, CI or `--smoke`; no `--mcp http` until a fleet port is claimed | Planned |

Needs a signed-in account and half-offline mode, and can break on any client update; pin the
tested client version and fail closed (an unknown client version is BLOCKED, not PASS).

**Decision needed (Sandra) before Phase B:** which gate is the source of truth for an EasyEDA
board. Either (a) EasyEDA's own DRC and fabrication output count as `layout_drc` and
`fabrication_bom` for EasyEDA projects, or (b) KiCad stays the only gate engine and EasyEDA is
import-only. Phase A does not depend on this choice.

**Prerequisites:**

- Phase A waits until the 31 uncommitted files from 2026-12-19 (catalog, plot, desk UI, demo
  fixtures, root `Cargo.toml`) are committed or discarded by their owner: the import touches the
  same core, MCP and app files.
- `easyeda-format` passes its own gates first; it may later move to storytold `craft-libs` as
  `craft-easyeda` (issue drafted, not posted). Depend on it by path until then.

**Clean room:** the reader is built from EasyEDA's published MIT format spec
(`easyeda/easyeda-format-skill`); its implementer never ran the client. If BoardCraft goes to
Storytold Beta, Phase B follows craft-contrib `standards/clean-room.md` section 2: one session
operates EasyEDA Pro and writes a behaviour spec of the CLI/MCP; a different session writes the
adapter. EasyEDA's example projects carry no licence and are never committed as fixtures.

## 16. Clean room

- Do **not** read BetterSPICE or KiCad **source** (GPL/AGPL). CLI `--help`, user manuals, and stdout/json protocols only.
- Adapter code is fleet-authored; behaviour specs in `docs/ARCHITECTURE.md`.

## 17. Success metrics

| Milestone | Metric |
|-----------|--------|
| Tier 0 (scaffold) | `cargo test --workspace`, clippy deny, >= 5 domain tests, PRD + plan |
| Tier 1 (v0.1) | One real `.kicad_pro` end-to-end: ERC + bspice import + tran + gate JSON |
| Tier 2 (beta prep) | 50+ tests, installer, screenshots, STORYTOLD_BETA_TODO complete |
| Tier 3 | kicad-mcp HTTP delegation for IPC place/route |

## 18. References

- Fleet: `kicad-mcp`, `makercraft`, `logiccraft`, `mcp-central-docs/projects/craft-fleet-expansion/MASTER_CRAFT_EXPANSION_PLAN.md`
- External: [BetterSPICE](https://bspicesim.com), [KiCad](https://www.kicad.org/)
- Standards: `RUST_ARTCRAFT_STANDARD.md`, `CRAFT_ONE_SHOT_SCAFFOLD_STANDARD.md`, `CRAFT_FLEET_RULES.md`