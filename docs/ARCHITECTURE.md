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
```

## Adapter traits (Tier 1 implementation)

**KiCad:** resolve binary from `KICAD_CLI_PATH` or `shutil.which` equivalent on Windows; run with quoted paths; capture stdout/stderr to `%LOCALAPPDATA%\boardcraft\runs\<uuid>\`.

**Spice:** `BSPICE_PATH` default `bspice.exe`; parse JSON lines on stderr per BetterSPICE CLI conventions.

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