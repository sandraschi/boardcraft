# BoardCraft User Guide

Welcome to BoardCraft, a pure-Rust KiCad and BetterSPICE gate workstation. Run electrical rule checks (ERC), analog SPICE simulation, design rule checks (DRC with schematic parity), and fabrication / JLCPCB assembly packs in strict fail-closed order - every gate must pass before the next opens.

![BoardCraft simulation workbench showing rectifier waveforms and pass limits](../../assets/simulation_dark.png)

## Start here

1. [Getting started](getting-started.md): install KiCad 10 and BetterSPICE, launch BoardCraft, load the 5 demo boards and run your first full gate check.
2. [Gate pipeline, simulation and fabrication packs](gates-and-fabrication.md): ERC, SPICE transient & limit bands, DRC with schematic parity, Gerbers/BOM/CPL, JLCPCB export and MakerCraft hand-off.

## Projects, automation and safety

3. [Importing your own KiCad projects and Catalog](projects-and-catalog.md): `import-kicad`, overwrite protection, PCB-only boards, searching KiCad/GitHub/Kitspace/OSHWHub catalogs and run logs.
4. [Working headless, CLI, MCP and shortcuts](working-headless-and-troubleshooting.md): `boardcraft-mcp` CLI & 22-tool folder-locked MCP server, safety boundaries, EasyEDA Pro notes and keyboard shortcuts.

## About this guide

- Every chapter here focuses on practical board-verification tasks. Specs, assessments and EasyEDA notes stay in `docs/` (including [docs/ONBOARDING.md](../ONBOARDING.md) and [docs/help/PITFALLS.md](../help/PITFALLS.md)).
- The same chapters also build the offline PDF and EPUB 3 Owner's Manual in `docs/booklet/`.
