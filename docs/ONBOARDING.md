# Onboarding - boardcraft

## What this is for

BoardCraft is the desktop desk that runs KiCad and BetterSPICE gates before you order a board. It records whether `kicad-cli`, `bspice`, and the optional EasyEDA Pro client are on this machine, loads demo projects, and runs ERC, simulation, DRC, and a fabrication pack.

It does not replace KiCad, BetterSPICE, or EasyEDA. It does not edit their files in-process. It does not order boards or spend money.

## Cost and accounts (money / CC)

| Question | Answer |
|----------|--------|
| Do I need an account? | No account for BoardCraft, KiCad, or BetterSPICE. EasyEDA Pro asks you to sign in with a JLCPCB account before the editor is useful. |
| Free tier? | BoardCraft, KiCad, and the EasyEDA Pro editor are free, including commercial use of the editor. BetterSPICE is a free download. EasyEDA Premium is an optional paid service. |
| Credit card required? | No for the editor and the gates. Only if you buy an EasyEDA paid plan or a JLCPCB order. |
| Ongoing cost? | None for the local gates. EasyEDA Premium is listed on the vendor pricing page as $19.9 per month, annual billing only ($238.80 per year). Enterprise is marked coming soon. Checkout was not opened for this note, so confirm the figure on the vendor page before you pay. |
| Who bills? | JLCPCB / LCSC for EasyEDA plans and board orders. Not sandraschi. |

## Prerequisites outside this repo

- Windows. The app is built and released here as a Windows exe.
- KiCad 10 or newer, with `kicad-cli` on PATH or `KICAD_CLI_PATH` set. The toolchain gate fails closed without it.
- BetterSPICE (`bspice`) for the simulation gate. Set `BSPICE_PATH` when it is not on PATH. The installer is not code-signed; check the SHA256 the vendor publishes.
- EasyEDA Pro 4.1 desktop client, optional. `winget install --id JLC.EasyEDA.Pro --exact --scope user`. Sign in after install. Half-offline is the local-plus-LCSC mode.
- No fleet port. Do not start the vendor MCP HTTP example on port 3030.

## First-timer setup steps

1. Install KiCad and BetterSPICE. Install EasyEDA Pro only if you want that layout editor.
2. From this checkout, run `powershell -NoProfile -ExecutionPolicy Bypass -File scripts\install-craft.ps1` or `.\start.ps1`. Packaging options stay in [INSTALL.md](../INSTALL.md).
3. The first window is the welcome modal. Choose **Set up this machine**.
4. On the tools step, read Found or Missing. **Re-check tools** after you install something. The wizard does not download the tools.
5. **Load demo projects**, select `demo-coldfire-01` to see a microcontroller board, or `demo-psu-01` when you want a simulation that can finish, then **Run the gates**.
6. Sign in to EasyEDA only when you want that editor. **Open EasyEDA Pro** launches the exe the probe found.

## Pitfalls

- A missing tool stays missing. The welcome flag does not mean the gates passed.
- KiCad 10 and KiCad 11 on the same machine: pin `KICAD_CLI_PATH` to the build you want DRC to use.
- KiCad is GPL and BetterSPICE is AGPL with a Commons Clause. BoardCraft runs them as programs. Do not copy their source or model libraries into this repo.
- EasyEDA `invoke` reporting `ok: true` means the script ran, not that the design operation succeeded.
- Close EasyEDA sessions with `session close --destroy true` or the windows stay open.
- Do not point MCP automation roots at a production fab folder that has no version control.
- A green gate is not a safety approval for mains or high-current boards.

## Sanity check

- The Gates workbench shows a path for `kicad-cli` after **Re-probe**. Simulation also shows a `bspice` path when that gate can run.
- `cargo run -p boardcraft-mcp -- tier2 --project-id demo-psu-01` prints JSON and exits 0 when KiCad and BetterSPICE are installed. ERC and simulation pass on that demo. DRC is skipped because the demo has no board.
- `%LOCALAPPDATA%\boardcraft\welcome-seen` exists after **Don't show this again** or **Finish**.

## Declared doubles

- Demo projects (`demo-psu-01`, `demo-pcb-01`, `saschirob-pdu-01`, `demo-pic-01`, `demo-coldfire-01`) are fixtures in this repo. Their names say demo. They are not a live fabrication order. Circuit simulation on the PIC and ColdFire boards cannot finish: those chips have no SPICE models.
- A project with no schematic skips ERC and simulation and says so. That skip is not a pass of those gates.
- `--screenshot` skips the welcome modal so captures stay stable. It does not mark onboarding finished.
- EasyEDA is optional. The toolchain gate still requires `kicad-cli` when EasyEDA is the only editor installed.
