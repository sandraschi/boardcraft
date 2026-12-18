# Install BoardCraft

> **First time?** Complete [docs/ONBOARDING.md](docs/ONBOARDING.md) before expecting live KiCad or BetterSPICE gates. BoardCraft does not install those tools.

## Install

Tell Claude, Cursor, Antigravity, or OpenCode: **Install boardcraft from github sandraschi.**

Or from a local checkout:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\install-craft.ps1
```

That command installs the Windows app and the CLI under `%LOCALAPPDATA%\Programs\BoardCraft` (Start Menu shortcut, CLI on the user PATH).

`-RegisterClients` also registers the installed MCP exe with the IDEs that are present. `-Uninstall` removes the app, the Start Menu entries, the PATH entry, and the IDE config entries. `-Check` prints the plan and writes nothing.

From a checkout without installing:

```powershell
$env:BOARDCRAFT_REPO_ROOT = (Get-Location).Path
.\start.ps1
```

`start.ps1` runs the craft floor and stays closed when that gate fails.
