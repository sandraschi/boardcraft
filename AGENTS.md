<!-- craft-agents:start source=5b1a2b1982fe7c774739d06d4a3818033cf4884c sha256=41dc0e35957946bfe7639237fbf1eca92093fe7f6bd76a778779c359c4e4a82a -->
# Rules for agents in Craft repositories

Source: `standards/app-agents.md` in storytold/craft-contrib; fleet copy mirrors logiccraft. Standards live in `mcp-central-docs/standards/`.

## This repository

# BoardCraft — AGENTS.md

Pure-Rust ArtCraft (`boardcraft-core`, `boardcraft-mcp`, `boardcraft-app`). Follow `mcp-central-docs/standards/RUST_ARTCRAFT_STANDARD.md`.

## Gates

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
cargo run -p boardcraft-app -- --smoke
powershell -NoProfile -File scripts\craft-floor.ps1
```

## Rules

- Adapters call KiCad/BetterSPICE as **external processes** only; no GPL/AGPL source imports.
- UI edits go through `Command::dispatch`.
- `Floor = $true` in `scripts/craft.config.psd1` after `craft-floor.ps1` passes.
- Max 10 files per commit; `.bak` before 3+ file edits.

## Docs

`docs/README.md` hub; mirror fleet index at `mcp-central-docs/projects/boardcraft/`.

<!-- craft-agents:end -->