# BoardCraft - multilayer tiered plan

Updated: 2026-12-05. Companion to `docs/PRD.md`.

## Layer map (how to read this document)

| Layer | Audience | Question answered |
|-------|----------|-------------------|
| **L0 Strategic** | Sandra, Storytold intake | Why beta, why next to MakerCraft |
| **L1 Product** | Users, agents | What workbenches and gates exist |
| **L2 Domain** | Core engineers | Manifest, limits, import reports |
| **L3 Integration** | Backend | kicad-cli, bspice, kicad-mcp HTTP |
| **L4 Execution tiers** | Implementers | Week-sized deliverables |
| **L5 Beta packaging** | Release | Screenshots, installer, catalog |
| **L6 Risk** | Everyone | Licence, clean room, honesty |

---

## L0 Strategic

**Positioning:** The missing half of the **maker workbench stack**.

```
LogicCraft (learn gates) -> BoardCraft (simulate analog, KiCad fab) -> MakerCraft (mill/print/reflow)
```

**Storytold beta narrative (one paragraph for intake form):**

> BoardCraft is the agent-native bridge between schematic validation and the fabrication bench.
> It runs KiCad headless and BetterSPICE analyses behind explicit PASS/FAIL gates so makers and
> agents do not route or order boards until simulation and DRC agree. It pairs with MakerCraft
> for the physical build. Pure Rust, MCP stdio, no cloud requirement.

**Tier placement:** Submit at **v0.2+** (Tier 2 tests, installer, 4 screenshots). Scaffold is Tier 0.

---

## L1 Product workbenches

### Gates (primary - Tier 0 UI)

- Timeline: toolchain -> ERC -> sim -> DRC -> fab.
- Each node: status chip, last run timestamp, open log path.
- Actions: `Evaluate all`, `Run next blocked gate` (dispatches adapters when implemented).

### Schematic (Tier 1)

- Project tree: `.kicad_sch`, sheets, last ERC path.
- Actions: `Run ERC`, `Export netlist`, `Open in KiCad` (shell execute, confirm).

### Simulation (Tier 1)

- Import report table: matched / approximated / skipped.
- Limits editor for active probes.
- Actions: `bspice import`, `bspice tran`, attach HTML report path to manifest.

### Board (Tier 2)

- DRC violation list; STEP export path for preview texture.

### Fabrication (Tier 2)

- Gerber zip manifest; BOM CSV; JLC-style column checklist (Partial).

### Assistant (Tier 1)

- Chat with tools: `gates_evaluate`, `toolchain_probe`, `project_open` (read), write behind confirm.

---

## L2 Domain model

**`BoardProject` (SQLite + JSON snapshot)**

- `id`, `display_name`, `root_path` (KiCad project dir)
- `kicad_pro`, `active_schematic`, `board_pcb` optional
- `stages`: map `GateId` -> `GateRecord { status, ran_at, log_path, summary }`
- `sim_limits`: vector of `{ probe, min, max, unit }`
- `sim_import`: optional `ImportReport` struct
- `toolchain_snapshot`: versions from probe

**`ImportReport` (from bspice import --report JSON, normalized)**

- `matched`, `approximated`, `skipped` counts + row list
- `blocking_errors`: bool

**Gate evaluation** is pure on manifest + optional live adapter results (injected before evaluate).

---

## L3 Integration matrix

| Operation | v0.1 | v0.2 | Owner |
|-----------|------|------|-------|
| `kicad-cli sch erc` | stub/probe | live | adapter_kicad |
| `kicad-cli sch export netlist` | planned | live | adapter_kicad |
| `kicad-cli pcb drc` | planned | live | adapter_kicad |
| `kicad-cli pcb export gerber` | planned | live | adapter_kicad |
| `bspice import` | planned | live | adapter_spice |
| `bspice validate` | planned | live | adapter_spice |
| `bspice tran` | planned | live | adapter_spice |
| `bspice report --html` | planned | live | adapter_spice |
| kicad-mcp HTTP `sch_*` / `pcb_*` | - | optional | bridge_http |

**Env vars:** `KICAD_CLI_PATH`, `KICAD_IPC_CLI_PATH`, `BSPICE_PATH`, `BOARDCRAFT_READ_ROOT`, `BOARDCRAFT_WRITE_ROOT`.

---

## L4 Execution tiers (timeboxed)

### Tier 0 - Scaffold (2026-12-05)

- [x] PRD, architecture, beta todo, MakerCraft bridge doc
- [x] 3-crate workspace, dispatch, gates pure logic, store, MCP status tools
- [x] `--smoke`, >= 5 domain tests, README matrix
- [x] `git init`, CI workflow, craft start scripts
- [ ] Session log admission name tick

### Tier 1 - Walking skeleton (2026-12-05)

- [x] Real `kicad-cli sch erc` on `fixtures/demo_hv_divider/`
- [x] `bspice import` + `validate` adapters (skip when bspice absent)
- [x] Gates workbench grid + Tier 1 / ERC / spice buttons
- [x] HELP.md Tier 1; Settings toolchain panel (partial)
- [x] 20+ domain tests (unit + kicad integration when installed)

### Tier 2 - Beta candidate (shipped v0.2.0)

- [x] Multilevel docs hub (`docs/README.md`, `docs/help/*`, Tier 2 `HELP.md`)
- [x] Help Center in GUI (embedded `docs/help/` + `HELP.md`)
- [x] `bspice tran` + `sim_limits` check (best-effort JSON)
- [x] `kicad-cli pcb drc` + gerber export when `board_pcb_relpath` set
- [x] 8-menu shell, sidebar workbenches, chat stub (no model)
- [x] `tier2` CLI/MCP walkthrough; GitHub release with NSIS installer
- [x] 60+ tests; PCB fixture for live DRC/gerber proof
- [x] Dark/Light screenshots for Storytold: real captures in `assets/*.png` (2026-12-07, `scripts/capture-beta-screenshots.ps1 -WithLiveRun`)

### Tier 3 - Fleet mesh (v0.3.0 target)

See [TIER3_PLAN.md](TIER3_PLAN.md).

- [x] `ImportKiCadProject` under automation read root (CLI, MCP, Insert dialog)
- [ ] kicad-mcp HTTP delegate for IPC edits
- [ ] MCP resources: `skill://boardcraft/*` (workflow, buying-guide, vienna-makerspaces cross-link)
- [ ] craft-launcher card + craft-ai-mcp registration

### Tier 4 - Board viewport

- SVG schematic thumb; STEP-derived board preview in egui

### Tier 5 - Tolerance / Monte Carlo

- Parse BetterSPICE tolerance reports into gate summaries

---

## L5 Storytold beta packaging

See `docs/STORYTOLD_BETA_TODO.md`. Blockers for submit:

1. Fresh clone `cargo test --workspace` on Windows (no Goliath paths in code).
2. Four screenshots: Gates dark, Gates light, Simulation report, Settings toolchain.
3. Plain exe release asset + optional portable zip.
4. One-page **Other Crafts** diagram with MakerCraft + LogicCraft.

---

## L6 Risk register

| Risk | Mitigation |
|------|------------|
| Import mismatch KiCad vs BetterSPICE | Surface import report; never silent PASS |
| Hybrid KiCad 10/11 | Docs + probe both CLIs; DRC on stable only |
| AGPL Commons Clause | Subprocess boundary; legal section in Licenses dialog |
| Agent overwrites production pcb | Automation write root + confirm + copy-on-open |
| Beta reviewer without KiCad | Demo mode with bundled read-only fixture + video link |

---

## Dependency graph (build order)

```mermaid
flowchart TD
  T0[Tier 0 scaffold] --> T1a[KiCad ERC adapter]
  T0 --> T1b[Bspice import adapter]
  T1a --> T1c[Gates UI live]
  T1b --> T1c
  T1c --> T2[Tran + DRC + fab gates]
  T2 --> T5[Beta submit]
  T2 --> T3[Fleet HTTP optional]
```