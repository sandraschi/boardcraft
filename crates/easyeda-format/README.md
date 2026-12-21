# easyeda-format

Clean-room Rust reader for EasyEDA Pro folder projects (`.eprj3`). Step 1 returns, for each PCB,
the board outline, the layer stackup, component placements (with LCSC part number and 3D model
references) and the 3D Shell (enclosure) primitives, so CAD tools can build an enclosure around an
EasyEDA board. Read-only; no schematics, no copper, no rendering.

```rust
let project = easyeda_format::read_project(std::path::Path::new("MyBoard"))?;
for pcb in &project.pcbs {
    let thickness_mm = easyeda_format::mil_to_mm(pcb.board_thickness_mil());
    println!("{}: {} parts, {thickness_mm:.2} mm", pcb.name, pcb.components.len());
}
```

All lengths are kept in **mil** with **y up** and angles in degrees counter-clockwise, as on disk;
`mil_to_mm` converts. Geometry that cannot be interpreted becomes a `Warning` on the PCB (naming
the record id), never a file error. Framing errors name the file and line.

Standalone crate (own `[workspace]`), deps `serde_json` and `thiserror` only, MIT OR Apache-2.0.

## Feature matrix

| Feature | Status | Notes |
|---|---|---|
| Record framing (`OUTER\|\|INNER\|`, LF/CRLF, BOM) | Implemented | errors name the line |
| Append-only replay (ticket wins, empty payload deletes, `DELETE_DOC`) | Implemented | |
| Project folder (`.eprj3` name, `pcb/*.epcb2`) | Implemented | `sch/`, `panel/` not read |
| Board outline: `BOARD` record, `POLY` `BOARD_OUTLINE` | Implemented | BOARD: outer contour only |
| Board outline from loose `LINE`/`ARC` on layer 11 | Planned | warns when present |
| Path grammar: `L`, `ARC`, `CARC`, `R` (rotation 0, corner radius), `CIRCLE` | Implemented | exact bounding box, `flatten` |
| Path grammar: `C` (Bezier), rotated `R` | Planned | warning "unsupported" |
| Stackup (`LAYER_PHYS`), board thickness | Implemented | thickness read as mil, see conflict below |
| Components: designator, side, x/y/angle | Implemented | |
| Components: device / footprint across documents; LCSC, MPN, 3D model ref, title, transform | Implemented | transform kept as raw string |
| 3D model transform decoding | Planned | |
| 3D model geometry | Planned | not in the project file (vendor online library) |
| 3D Shell: `SHELL`, `BOSS` | Implemented | |
| `SHELL_ENTITY`, `CREASE`, `SHELLCUT` | Planned | |
| DXF board outline (`dxf::outline_dxf`) | Implemented | mm, R12 `POLYLINE` with bulges + `CIRCLE`, layer `BOARD_OUTLINE` |
| Placement JSON (`placement::placements_json`) | Implemented | mm; components, board bbox/thickness, shells, bosses, warnings |
| CLI `easyeda-format` | Implemented | writes `<pcb>.outline.dxf` + `<pcb>.placements.json` |
| DXF: shell outline, boss holes, board holes | Planned | |

## Step 2 outputs

```powershell
cargo run --release -- D:\path\to\MyProject --out D:\path\to\export
```

The input may be a project folder, its `.eprj3` file, or a single `.epcb2` file. For every PCB the
CLI writes `<pcb>.outline.dxf` and `<pcb>.placements.json` into `--out` (default: the current
folder), prints the written paths, and prints warnings to stderr.

- **DXF**: ASCII, `$INSUNITS` = 4 (mm), y up. Each outline contour is one closed R12
  `POLYLINE` (arcs as vertex bulges `tan(sweep/4)`), circles are `CIRCLE`. If a board has both a
  `BOARD` record and `BOARD_OUTLINE` POLYs, all of them are written (they may overlap).
- **Placement JSON** (`"format": "easyeda-format/placements"`, `"version": 1`): lengths in mm
  rounded to 6 decimals, rotation in degrees CCW, `side` = `top` / `bottom` / `layer:<n>`.
  Keys: `project`, `pcb {name, uuid}`, `board {thickness, outline_bbox}`, `components[]`
  (`designator`, `side`, `x`, `y`, `rotation`, `lcsc`, `mpn`, `footprint`, `model_3d {uuid,
  library_uuid, title, transform}`, plus ids), `enclosure {shells[], bosses[]}`, `warnings[]`.
  Missing values are `null`. `model_3d.transform` is the raw string from the device.

## Spec conflicts

1. **LAYER_PHYS thickness unit.** The format skill says the on-disk thickness is in 0.1 mm
   units. The vendor example project only makes sense in mil: copper 1.378 (35 um), FR4 core
   59.449, total 62.994 mil = 1.600 mm (in 0.1 mm units it would be 6.3 mm). This crate reads mil.
   The opt-in corpus test confirms a total of 1.600 mm on the example.
2. `BOSS.depth` has no unit in the skill; read as mil like every other length.
3. The pivot of a rotated `"R"` rectangle is undocumented; such rectangles give a warning.
4. Equal tickets inside one document: the later line wins.
5. `3D Model Transform` sizes: the skill says sizes are divided by 10 on decode, but the example's
   values look like mil (`39.37,19.685,...` for a 1.0 x 0.5 mm 0402 part). Not decoded yet; to
   settle before transform decoding is implemented.

## Provenance

Written in a clean room from `SPEC.md` (this folder, commit `cfec89c`) and the public sources it
lists. The implementing session did not run EasyEDA Pro or its CLI, did not read its install or
CLI documentation dump, and did not read any other EasyEDA reader or converter source.

| Source | Edition | Licence |
|---|---|---|
| `github.com/easyeda/easyeda-format-skill`, `skill_en/` (primitives PCB/DEVICE, REFERENCE single polygon, SKILL.md) | commit `dd668f5b` | MIT |
| `github.com/easyeda/easyeda-eprj3-format` README; example project read as corpus evidence only, not copied | commit `211ebee8` | none stated |
| prodocs format pages, `prodocs.easyeda.com/en/format/` | crawled 2026-12-21 | public docs |

All test fixtures are invented in test code. The vendor example is only read by an opt-in test:

```powershell
$env:EASYEDA_FORMAT_CORPUS = "D:\path\to\eprj3-example"; cargo test -- --ignored --nocapture
```
