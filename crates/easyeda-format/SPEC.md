# easyeda-format: reader specification (step 1)

Scope of step 1: read an EasyEDA Pro folder project (`.eprj3`) and, for each PCB in it, return the
board outline, the layer stackup, component placements and the 3D Shell (enclosure) primitives.
No writing, no schematics, no copper/pads/tracks, no rendering. Written for the implementer of
`crates/easyeda-format` (clean-room rules at the end).

## Sources (public; cite these in the crate docs)

| Source | Edition | Licence | Use |
|---|---|---|---|
| `github.com/easyeda/easyeda-format-skill`, `skill_en/` (SKILL.md, documents/PCB.md, primitives/PCB/*.md, primitives/REFERENCE/*.md, schemas/) | commit `dd668f5b`, 2026-12-09 | MIT | Normative for record framing, replay, field names |
| `github.com/easyeda/easyeda-eprj3-format` README + example project | commit `211ebee8`, 2026-10-28 | none stated | Folder layout; the example is corpus evidence only: read it, never commit or copy it |
| prodocs format pages, `prodocs.easyeda.com/en/format/` (offline mirror `D:\Dev\repos\_upstream\easyeda\prodocs\en\format\`) | crawled 2026-12-21 | public docs | Cross-check |

Where the skill and the example disagree, the example (real saved data) wins and the
disagreement is listed under "Spec conflicts".

## 1. Project folder

- Root folder holds `<name>.eprj3` (JSON project index) plus `sch/`, `pcb/`, `panel/`.
- Each `pcb/<title>.epcb2` is one PCB source file. Project name = stem of the `.eprj3` file
  (fall back to the folder name). PCB name = file stem.
- Step 1 reads only `pcb/*.epcb2`; the `.eprj3` index is used for the name only.

## 2. Record framing (`.epcb2`, `.esch2`, `.epan2`)

- UTF-8 text, one record per line. Line = `OUTER||INNER` followed by a terminating `|`
  (the last line of a file may lack it). Accept LF and CRLF.
- `OUTER` is a JSON object `{"type": string, "id"?: string, "ticket"?: integer}`.
- `INNER` is a JSON object (the payload), or empty. Split at the first `||`; strip one trailing
  `|` from INNER. An empty INNER means "this atom is deleted".
- `id` is usually a 16-hex string, a fixed name (`"META"`, `"CANVAS"`, `"BOARD"`), or a JSON-array
  string such as `"[\"LAYER_PHYS\",1]"`. Treat it as an opaque string key.
- `DOCHEAD` lines have no `id` and may have no `ticket`. Every other line needs a `ticket`;
  a missing ticket is a parse error naming the line.

## 3. Documents and replay

- A `DOCHEAD` line starts a new document; its payload carries `docType` (`PCB`, `FOOTPRINT`,
  `DEVICE`, `SYMBOL`, ...), `uuid`, `client`. One `.epcb2` holds several documents: the PCB itself
  plus the FOOTPRINT, DEVICE and SYMBOL documents its components use.
- A non-DOCHEAD line before any DOCHEAD is a parse error.
- Storage is append-only. Within one document, key = (`type`, `id`). For each key keep the line
  with the larger `ticket`; on equal tickets keep the later line. File order does not decide.
  After replay, drop keys whose winning payload is empty.
- `DELETE_DOC` (`{"type":"DELETE_DOC","ticket":N}||{"isDelete":true}`, no id) marks the whole
  document deleted when its winning payload has `isDelete: true`. Skip deleted documents.

## 4. Units and axes (PCB domain)

- Coordinates and lengths are in **mil** (1 mil = 0.0254 mm). Y points **up**.
- Angles are degrees, counter-clockwise positive.
- Keep mil in the model; offer mil-to-mm as a helper only.

## 5. Path grammar (`path` fields)

A single polygon is a flat JSON array mixing numbers and instruction strings:

- Instruction form: `x0, y0` start, then repeated groups:
  - `"L", x, y, x, y, ...`: straight segments to each point, until the next string.
  - `"ARC", angle, x, y` and `"CARC", angle, x, y`: arc from the current point to (x, y)
    sweeping `angle` degrees (CCW positive). Both have the same argument shape; treat alike.
  - `"C", ...` (cubic Bezier): the outline decoder does not support it; report as unsupported.
  - The polygon closes implicitly if the last point is not the start.
- Rectangle form: `["R", x, y, width, height, rotation, cornerRadius]`, (x, y) = top-left corner
  in a y-up frame, so the rectangle spans y-height..y. Rotation other than 0: report as
  unsupported (the pivot is not documented). cornerRadius > 0: corners become 90-degree arcs.
- Circle form: `["CIRCLE", cx, cy, r]`.
- A complex polygon (`BOARD.path`, `SHELL.path`) is an array of single polygons:
  first = outer contour, rest = holes.

A path that cannot be interpreted is not a file error: skip that contour and add a warning
naming the record id.

## 6. What to extract from each PCB document

### Board outline
- If a `BOARD` record (id `"BOARD"`) exists: its `path[0]`.
- Also every `POLY` with `polyType: "BOARD_OUTLINE"` (layer 11 in practice), in ticket order.
  The vendor example has no BOARD record and one such POLY using the `"R"` form.
- `LINE`/`ARC` records on layer 11 (loose outline segments) are not assembled in step 1;
  if present, add a warning so a missing outline is never silent.

### Stackup
- `LAYER_PHYS` records: id `["LAYER_PHYS", <layerId>]`, payload `material` (string or null),
  `thickness`, `zIndex`. Order by `zIndex` (top to bottom). Board thickness = sum of thicknesses.

### Components
- `COMPONENT` records: `layerId` (1 = top side, 2 = bottom side, anything else: keep the number),
  `x`, `y` (mil), `angle`, `attrs` (object of strings; `DeviceName` is itself a JSON string with
  a `uuid` field).
- `ATTR` records with `parentId` = component id carry `key`/`value` pairs; use
  `Designator` (e.g. `C1`), `Device` (DEVICE document uuid) and `Footprint` (FOOTPRINT document uuid).
- Device uuid: `ATTR Device`, else `attrs.DeviceName.uuid`.
- From the DEVICE document with that uuid, its `META.attributes`: `Supplier Part` (LCSC number),
  `Manufacturer Part`, `3D Model` (`<uuid>|<library uuid>`), `3D Model Title`,
  `3D Model Transform` (comma-separated numbers; keep the raw string in step 1).
- From the FOOTPRINT document with the footprint uuid: `META.title`.
- A component whose device or footprint document is missing keeps those fields empty.
- 3D model geometry is not in the project (it lives in the vendor's online library);
  step 1 only reports the reference.

### 3D Shell
- `SHELL`: `shellType` (`"T&B"` = upper and lower shell, `"DRAWER"` = push cover), `shellHeight`,
  `pcbHeight`, `thickness`, `path` (complex polygon; use the outer contour), optional
  `bottomHeight`, `topInnerHeight`, `bottomInnerHeight`, `direction` (push-cover only).
- `BOSS` (screw pillar, layer 54 in the skill's example): `centerX`, `centerY`,
  `specification` (`M2`..`M6` or null), `depth`, `thickness`, `holeDiameter`,
  `counterBore` (`{height, diameter}` or null), `stiffener`
  (`{topWidth, bottomWidth, height, stiffThickness}` or null).
- `SHELL_ENTITY`, `CREASE`, deprecated `SHELLCUT`: not in step 1.

## 7. Spec conflicts and open questions

1. **LAYER_PHYS thickness unit.** The skill says on-disk thickness is 0.1 mm units. The vendor
   example's values only make sense as mil: copper `1.378` (= 35 um, 1 oz, in mil), FR4 core
   `59.449`, stackup total `62.99` (= 1.600 mm in mil; it would be 6.3 mm in 0.1 mm units).
   Implement as mil, keep a test on relations (copper thinner than core, total near 1.6 mm for a
   standard board), and record this conflict in the crate docs.
2. `BOSS.depth` has no unit in the skill; treat as mil like every other length, flagged.
3. Pivot of `"R"` rotation: undocumented (see section 5).
4. Same-ticket tie between different clients (`client` comparison) cannot occur within one
   document read from one file; "later line wins" is used.

## 8. Tests (no vendor files)

- Fixtures are written in the test code from our own invented data (no file copied from any
  vendor project, no vendor part numbers needed). A temp folder is built for the project test.
- Behaviour to guard: replay picks the larger ticket regardless of file order; empty payload
  deletes; DELETE_DOC skips a document; BOARD wins and BOARD_OUTLINE POLYs are collected;
  rectangle/arc/circle paths parse, `C` and rotated `R` give a warning, not an error;
  components resolve designator, side, device and footprint across documents; stackup ordering
  and thickness; SHELL and BOSS fields; malformed framing errors name the line.
- An opt-in test (`#[ignore]`, path from env `EASYEDA_FORMAT_CORPUS`) may read the vendor example
  folder from the local mirror to check that real data parses; it MUST NOT be committed data.

## 9. Clean-room rules for the implementer (storytold craft-contrib `standards/clean-room.md`)

- The implementing session MUST NOT run EasyEDA Pro (`easyeda-pro` CLI included), read its
  install (`%LOCALAPPDATA%\Programs\easyeda-pro`) or its CLI documentation dump
  (`D:\Dev\repos\_upstream\easyeda\cli-doc-4.1.128\`, generated by running the app).
- MUST NOT read other EasyEDA readers' source (BetterSPICE `bs-import`, KiCad's importer,
  any GitHub converter). Work only from this file and the sources table.
- Crate licence MIT OR Apache-2.0; dependencies only `serde_json` and `thiserror`.
- Record provenance (this spec, sources with editions) in the crate README.

Provenance of this file: written 2026-12-21 by a Claude Code session (observer role) from the
public sources above and from reading the vendor example project as corpus evidence. That session
had earlier run the EasyEDA Pro CLI documentation commands, so it does not implement the crate.
