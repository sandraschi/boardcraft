# Getting started

This chapter takes you from installing BoardCraft and its external tools to running your first fail-closed ERC, SPICE and DRC pass on the built-in demo boards.

## Prerequisites and install

- **External tools**: install **KiCad 10** (`kicad-cli`) and **BetterSPICE** (`bspice`), plus optional **EasyEDA Pro**. If they are not on `PATH`, set `KICAD_CLI_PATH`, `BSPICE_PATH` or `EASYEDA_PRO_PATH`.
- **Install BoardCraft**: download and run the per-user Windows `setup.exe` from GitHub Releases (no administrator rights needed), or launch from source with `.\start.ps1`.

## First 5-minute gate run

1. **Welcome & Setup wizard**: click **Set up this machine** on first launch (or **File -> Setup wizard** later) to probe KiCad and BetterSPICE paths. Missing tools stay marked **fail** - the wizard never fakes a pass.
2. **Load demo fixtures**: choose **File -> Load demo** to install 5 test projects (`saschirob-pdu-01`, `demo-psu-01`, `demo-pcb-01`, `demo-pic-01`, `demo-coldfire-01`).
3. **Run all gates**: pick `saschirob-pdu-01` or `demo-psu-01` in **Projects**, then choose **Commands -> Run all gates**.
   - `saschirob-pdu-01` passes every gate end-to-end.
   - `demo-psu-01` passes ERC and analog SPICE simulation (DRC is skipped until a PCB is attached).
   - `demo-pcb-01` (bare microwave RF board) passes DRC and exports a bare-board fab pack.
4. **Inspect findings & waveforms**: check the **Checks** page for ERC/DRC findings and the **Simulation** workbench to scrub transient waveforms and verify limit bands.
