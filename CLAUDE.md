# BoardCraft

Pure-Rust KiCad + BetterSPICE gate orchestration craft. Read `AGENTS.md` and `docs/README.md` before changes.

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo run -p boardcraft-app -- --smoke
powershell -NoProfile -File scripts\craft-floor.ps1
```