# Importing your own KiCad projects and Catalog

## Importing a KiCad project

Choose **Insert -> Import KiCad project...** (or `boardcraft-mcp import-kicad`) to register an existing KiCad schematic+PCB project or a PCB-only board in `%LOCALAPPDATA%\boardcraft\boardcraft.db`:
- Overwrite protection prevents clobbering existing project records.
- Every gate run writes its full log and artifacts under `%LOCALAPPDATA%\boardcraft\runs\<project-id>\`.
- Modifying any source file invalidates prior gate passes automatically via SHA-256 staleness tracking.

## Searching open-hardware Catalogs

Open **Catalog** in the sidebar to search ready-made board designs across KiCad demos, GitHub, Kitspace, OSHWHub, Open Hardware Directory and GitLab, then inspect saved designs under **Downloads**.

## Board viewport

The 3D Board viewport renders the KiCad GLB mesh with parts, copper and silkscreen layers alongside probe markers (soldermask and interactive zoom/pan are still in progress).
