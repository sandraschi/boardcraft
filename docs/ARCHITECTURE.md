# BoardCraft architecture

## Command bus

All panels, CLI, and MCP call `boardcraft_core::dispatch(store, cmd) -> Result<Value>`.

```text
L3 boardcraft-app  --Command-->
L2 boardcraft-mcp   --Command-->  L1 boardcraft-core::dispatch
                                       |
                                       +-- store (SQLite)
                                       +-- gates::evaluate
                                       +-- adapters::kicad::probe / run_erc (Tier 1+)
                                       +-- adapters::spice::probe / import (Tier 1+)
                                       +-- adapters::easyeda::resolve_exe_path (probe only)
```

## Adapter traits (Tier 1 implementation)

**KiCad:** resolve binary from `KICAD_CLI_PATH` or `shutil.which` equivalent on Windows; run with quoted paths; capture stdout/stderr to `%LOCALAPPDATA%\boardcraft\runs\<uuid>\`. ERC, DRC, and fabrication stay on this adapter.

**Spice:** `BSPICE_PATH` default `bspice.exe`; parse JSON lines on stderr per BetterSPICE CLI conventions.

**EasyEDA Pro:** resolve `easyeda-pro.exe` from `EASYEDA_PRO_PATH`, PATH, or `%LOCALAPPDATA%\Programs\easyeda-pro\`. The probe does not launch the GUI and does not call `open`. The vendor CLI (sessions, `invoke`, `--mcp stdio`) is documented in `mcp-central-docs/integrations/easyeda/README.md`. Do not bind `--mcp http` until a port is claimed. The client is proprietary freeware; do not import its source. The `LICENSE` file beside the exe is the Electron notice, not the EasyEDA EULA.

## MCP path sandbox

`boardcraft-mcp mcp` requires:

- `--automation-read-root`
- `--automation-write-root`

Project paths must canonicalize under read root; writes under write root. Matches fleet craft agent rules (storytold craft-contrib).

## Data paths

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\boardcraft\boardcraft.db` | Projects + gate history |
| `%LOCALAPPDATA%\boardcraft\runs\` | Adapter logs |
| `%LOCALAPPDATA%\boardcraft\ui.json` | Theme/zoom |
| `%LOCALAPPDATA%\boardcraft\chat\` | JSONL transcripts |

## No network ports (L3 default)

In-process dispatch only. Optional Tier 3 HTTP client to kicad-mcp on assigned fleet port (claim via `claim_ports.py` when added).