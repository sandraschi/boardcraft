# Handover - BoardCraft v0.5.0 prepared, not published

- When: 2026-12-18, after 19:53 local
- Repo: boardcraft, branch master
- Last commit: 3de063d feat(help): add Bundled Skills for the operator skill that ships in the repo
- Also on master, not pushed: 405ec49 welcome and setup wizard, f6e02f0 Help suite and markdown Help Center, 2ad0783 v0.5.0 notes and onboarding doc

## Done

- Welcome modal and File > Setup wizard
- Help menu matches the craft suite, including Bundled Skills
- HELP.md has the seven standard headings
- docs/ONBOARDING.md and INSTALL.md
- scripts\release.ps1 -AllowDirty finished. Artifacts in dist\: boardcraft-app.exe, boardcraft-mcp.exe, boardcraft-0.5.0-setup.exe, the portable zip, SHA256SUMS.txt
- fmt, clippy -D warnings, tests, app smoke, and cli smoke passed
- Not tagged, not pushed, not uploaded

## Next

- Publish only when asked: the tree must be clean first. The untracked file HANDOVER_2026-12-17_0158_cursor_status-refresh.md is why this run used -AllowDirty. Then `powershell -NoProfile -ExecutionPolicy Bypass -File scripts\release.ps1 -Publish`
- Look at the Help Center on screen (English and Deutsch, Dark and Light). This pass did not open the window.

## Not done

- No new owner's manual PDF or EPUB. The v0.4.0 booklet is still the one on GitHub.
- MCP initialize is not in scripts\craft.config.psd1 smoke (Mcpb is false).
