<!-- craft-agents:start source=5b1a2b1982fe7c774739d06d4a3818033cf4884c sha256=41dc0e35957946bfe7639237fbf1eca92093fe7f6bd76a778779c359c4e4a82a -->
# Rules for agents in Craft repositories

Source: `standards/app-agents.md` in storytold/craft-contrib; fleet copy mirrors logiccraft. Standards live in `mcp-central-docs/standards/`.

## This repository

# BoardCraft - AGENTS.md

Pure-Rust ArtCraft (`boardcraft-core`, `boardcraft-mcp`, `boardcraft-app`). Follow `mcp-central-docs/standards/RUST_ARTCRAFT_STANDARD.md`.

## Gates

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify.ps1
```

(`verify.ps1` runs fmt, clippy, tests, smoke, and craft-floor from the repo root; sets `BOARDCRAFT_REPO_ROOT` automatically.)

## Rules

- Adapters call KiCad/BetterSPICE as **external processes** only; no GPL/AGPL source imports.
- UI edits go through `Command::dispatch`.
- `Floor = $true` in `scripts/craft.config.psd1` after `craft-floor.ps1` passes.
- Max 10 files per commit; `.bak` before 3+ file edits.

## Docs

`docs/README.md` hub; mirror fleet index at `mcp-central-docs/projects/boardcraft/`.

<!-- craft-agents:end -->

## Fleet rules: line endings and branches

- Line endings are LF only (UTF-8, no BOM); only `.bat` and `.cmd` keep CRLF. The repo's
  `.gitattributes` (`* text=auto eol=lf`) and `.editorconfig` enforce this; do not remove or
  loosen them. If a tool wrote CRLF, convert your own files back to LF before committing, and
  never commit a whole-file line-ending diff.
- One trunk: work on the default branch. Do not leave `agent/*`, feature or WIP branches behind.
  If a risky change needs isolation, use a short-lived branch or worktree, rebase it onto the
  trunk, merge it and delete it before you finish.
- Before pushing, `git fetch` and rebase onto the remote trunk. Never force-push the trunk.
- Full rules: `mcp-central-docs/templates/agent_kit/AGENTS.md` and
  `mcp-central-docs/standards/GIT_AND_GITHUB.md`.
