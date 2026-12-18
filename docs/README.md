# BoardCraft documentation hub

Multilevel stack aligned with `docs/TIERED_PLAN.md` layer map. Start here if you are an agent, reviewer, or new operator.

## Reading order

| Layer | Document | Audience | You learn |
|-------|----------|----------|-----------|
| **L0 Strategic** | [PRD.md](PRD.md) | Storytold intake, sponsors | Why BoardCraft sits between LogicCraft and MakerCraft |
| **L0 Strategic** | [MAKERCRAFT_BRIDGE.md](MAKERCRAFT_BRIDGE.md) | Fleet integrators | What stays in MakerCraft vs BoardCraft |
| **L1 Product** | [help/GATES.md](help/GATES.md) | Makers, agents | Gate pipeline and workbenches |
| **L1 Product** | [../HELP.md](../HELP.md) | Operators | Quick start, CLI, MCP (in-app Help Center tabs) |
| **L1 Product** | [ONBOARDING.md](ONBOARDING.md) | First-time operators | KiCad, BetterSPICE, EasyEDA account and cost |
| **L2 Domain** | [ARCHITECTURE.md](ARCHITECTURE.md) | Core engineers | Crates, adapters, subprocess boundary |
| **L2 Domain** | [TIERED_PLAN.md](TIERED_PLAN.md) | Implementers | Tier 0-6 execution checklist |
| **L4 Tier 3** | [TIER3_PLAN.md](TIER3_PLAN.md) | Implementers | Open project, fleet mesh, assistant |
| **L3 Integration** | [help/USAGE.md](help/USAGE.md) | DevOps, agents | Env vars, kicad-cli, bspice, MCP roots |
| **L3 Dogfood** | [SASCHIROB_DOGFOOD.md](SASCHIROB_DOGFOOD.md) | Robotics | Saschirob PDU KiCad in two-repo layout |
| **L3 Dogfood** | [saschirob/README.md](saschirob/README.md) | Robotics | Sub-hub + short stack diagram |
| **L3 Ecosystem** | [help/FLEET_MAP.md](help/FLEET_MAP.md) | Integrators | Full fleet map (ASCII + mermaid) |
| **L5 Beta** | [STORYTOLD_BETA_TODO.md](STORYTOLD_BETA_TODO.md) | Release | Screenshots, installer, admission |
| **L6 Risk** | [help/PITFALLS.md](help/PITFALLS.md) | Everyone | KiCad hybrid, licences, import honesty |

## In-app Help Center (Tier 2+)

The Help Center opens from **Help > Getting Started...** (and the other Help items) as a movable window with a side tab list. Markdown is rendered. Sources are embedded at build time via `boardcraft-core::help`.

The first seven tabs are the `## ` sections of `HELP.md`. The longer pages stay as further tabs:

| Tab | Source file |
|-----|-------------|
| Get Started, Functions, Usage, Tips & Tricks, Common Pitfalls & Safety, Planned Extensions, Other Crafts | sections of `HELP.md` |
| Bundled Skills | `skills/boardcraft-operator/SKILL.md` |
| Setup guide | `docs/help/GET_STARTED.md` |
| Usage manual | `docs/help/USAGE.md` |
| EasyEDA | `docs/help/EASYEDA.md` |
| Gates | `docs/help/GATES.md` |
| Pitfalls manual | `docs/help/PITFALLS.md` |
| Fleet map | `docs/help/FLEET_MAP.md` |
| Saschirob PDU | `docs/SASCHIROB_DOGFOOD.md` |
| Other crafts manual | `docs/help/OTHER_CRAFTS.md` |
| Project Files & Docs | full `HELP.md` |

## Repo map

```
boardcraft/
  HELP.md              L1 operator manual (root, installer ships this)
  docs/                L0-L6 written standards
  docs/help/           L1 slices for GUI + agents
  crates/boardcraft-core/   manifest, gates, adapters
  crates/boardcraft-mcp/    CLI + MCP
  crates/boardcraft-app/    egui workstation
  electronics/         Canonical KiCad (Saschirob PDU dogfood)
  fixtures/            KiCad demo mirrors for CI (sync from electronics/)
  seed/                Embedded demo manifest JSON
```

## External tools (not bundled)

- [KiCad](https://www.kicad.org/) - GPL, `kicad-cli` only
- [BetterSPICE](https://bspicesim.com/) - subprocess `bspice` only (AGPL + Commons Clause)

BoardCraft is **MIT OR Apache-2.0**; it does not vendor simulation or layout engine source.