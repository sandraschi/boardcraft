"""Bootstrap generator for electronics/saschirob-pdu/saschirob-pdu.kicad_pcb (rev 0.2 coupon).

Writes a small routed board for the one circuit the schematic has so far, the battery
voltage sense divider on power_arch: R1, R2 and C1 as 0603 parts on a 30 mm x 20 mm
outline, with tracks for VBAT_SENSE and GND. Footprints come from the installed KiCad
standard libraries; references, values, descriptions and symbol links are read from the
schematic, so KiCad's schematic parity check has nothing to report.

It replaces the hand-written "alpha" board of v0.3.0, which had one resistor on the wrong
nets and no R2 or C1.

After running it, let KiCad rewrite the file in its own current format:

    kicad-cli pcb upgrade --force electronics/saschirob-pdu/saschirob-pdu.kicad_pcb

From then on KiCad is the editor of record: do not re-run this over hand edits.

Usage:
    python -I scripts/gen-saschirob-pdu-pcb.py [--footprints <KiCad footprints dir>]
"""

import argparse
import math
import re
import sys
import uuid
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
PDU = REPO / "electronics" / "saschirob-pdu"
SCH = PDU / "sheets" / "power_arch.kicad_sch"
OUT = PDU / "saschirob-pdu.kicad_pcb"
DEFAULT_FOOTPRINTS = Path(r"C:\Program Files\KiCad\10.0\share\kicad\footprints")

SHEET_SYMBOL_UUID = "b0c0a3d0-0001-4000-8000-000000000010"
NS = uuid.UUID("b0c0a3d0-0001-4000-8000-0000000002ff")

NETS = ["", "GND", "VBAT", "VBAT_SENSE"]
# reference -> (x, y, rotation, {pad: net})
PLACEMENT = {
    "R1": (110.0, 108.0, 0, {"1": "VBAT", "2": "VBAT_SENSE"}),
    "R2": (114.0, 108.0, 0, {"1": "VBAT_SENSE", "2": "GND"}),
    "C1": (112.0, 111.0, 270, {"1": "VBAT_SENSE", "2": "GND"}),
}
OUTLINE = ((100.0, 100.0), (130.0, 120.0))
TRACK_WIDTH = 0.25


def uid(name: str) -> str:
    return str(uuid.uuid5(NS, name))


def fmt(v: float) -> str:
    s = f"{v:.6f}".rstrip("0").rstrip(".")
    return s if s not in ("", "-0") else "0"


def balanced(text: str, start: int) -> str:
    depth = 0
    in_str = False
    i = start
    while i < len(text):
        c = text[i]
        if in_str:
            if c == "\\":
                i += 1
            elif c == '"':
                in_str = False
        elif c == '"':
            in_str = True
        elif c == "(":
            depth += 1
        elif c == ")":
            depth -= 1
            if depth == 0:
                return text[start : i + 1]
        i += 1
    raise SystemExit("unbalanced block")


def schematic_parts() -> dict:
    """reference -> {uuid, Value, Footprint, Datasheet, Description} from the schematic."""
    text = SCH.read_text(encoding="utf-8")
    parts = {}
    for m in re.finditer(r"\n\t\(symbol\n\t\t\(lib_id ", text):
        block = balanced(text, m.start() + 2)
        props = dict(re.findall(r'\(property "([^"]+)" "([^"]*)"', block))
        ref = props.get("Reference", "")
        if ref.startswith("#") or "(on_board no)" in block:
            continue
        sym_uuid = re.search(r'\n\t\t\(uuid "([^"]+)"\)', block)
        if not sym_uuid:
            raise SystemExit(f"no uuid for {ref}")
        props["uuid"] = sym_uuid.group(1)
        parts[ref] = props
    return parts


def pad_world(fx, fy, rot, px, py):
    """Board position of a pad. KiCad rotates counter-clockwise with Y pointing down."""
    r = math.radians(rot)
    return (fx + px * math.cos(r) + py * math.sin(r), fy - px * math.sin(r) + py * math.cos(r))


def lib_pads(lib_text: str) -> dict:
    out = {}
    for m in re.finditer(r'\n\t\(pad "([^"]+)"[^\n]*\n\t\t\(at (-?[\d.]+) (-?[\d.]+)', lib_text):
        out[m.group(1)] = (float(m.group(2)), float(m.group(3)))
    return out


def text_prop(name, value, layer="F.Fab"):
    return (
        f'\t(property "{name}" "{value}"\n\t\t(at 0 0 0)\n\t\t(unlocked yes)\n'
        f'\t\t(layer "{layer}")\n\t\t(hide yes)\n'
        "\t\t(effects\n\t\t\t(font\n\t\t\t\t(size 1.27 1.27)\n\t\t\t\t(thickness 0.15)\n\t\t\t)\n\t\t)\n\t)"
    )


def place(lib_text: str, lib_id: str, ref: str, part: dict) -> str:
    x, y, rot, pad_nets = PLACEMENT[ref]
    t = lib_text.strip()
    t = re.sub(r'^\(footprint "[^"]+"', f'(footprint "{lib_id}"', t, count=1)
    t = re.sub(r"\n\t\((?:version|generator|generator_version) [^\n]*\)", "", t)
    at = f"(at {fmt(x)} {fmt(y)} {rot})" if rot else f"(at {fmt(x)} {fmt(y)})"
    t = t.replace('\n\t(layer "F.Cu")', f'\n\t(layer "F.Cu")\n\t(uuid "{uid("fp-" + ref)}")\n\t{at}', 1)
    t = re.sub(r'\(property "Reference" "[^"]*"', f'(property "Reference" "{ref}"', t, count=1)
    t = re.sub(r'\(property "Value" "[^"]*"', f'(property "Value" "{part["Value"]}"', t, count=1)
    link = (
        # KiCad reads a "~" datasheet in the schematic as empty.
        text_prop("Datasheet", "" if part.get("Datasheet", "~") == "~" else part["Datasheet"])
        + "\n"
        + text_prop("Description", part.get("Description", ""))
        + f'\n\t(path "/{SHEET_SYMBOL_UUID}/{part["uuid"]}")'
        + '\n\t(sheetname "/power_arch/")'
        + '\n\t(sheetfile "sheets/power_arch.kicad_sch")'
    )
    t = t.replace("\n\t(attr ", "\n" + link + "\n\t(attr ", 1)
    if rot:
        # Texts of a rotated footprint turn with it (their angle is absolute in the file).
        t = re.sub(r"\(at (-?[\d.]+) (-?[\d.]+) 0\)", rf"(at \1 \2 {rot})", t)

    def pad_fix(m):
        block = m.group(0)
        num = m.group(1)
        net = pad_nets[num]
        if rot:
            block = re.sub(r"\(at (-?[\d.]+) (-?[\d.]+)\)", rf"(at \1 \2 {rot})", block, count=1)
        block = re.sub(
            r"(\n\t\t\(layers [^\n]*\))",
            rf'\1\n\t\t(net {NETS.index(net)} "{net}")\n\t\t(uuid "{uid(f"pad-{ref}-{num}")}")',
            block,
            count=1,
        )
        return block

    t = re.sub(r'\n\t\(pad "([^"]+)".*?\n\t\)', pad_fix, t, flags=re.S)
    return "\n".join("\t" + line for line in t.splitlines())


def segment(a, b, net):
    key = f"seg-{fmt(a[0])}-{fmt(a[1])}-{fmt(b[0])}-{fmt(b[1])}"
    return (
        f"\t(segment\n\t\t(start {fmt(a[0])} {fmt(a[1])})\n\t\t(end {fmt(b[0])} {fmt(b[1])})\n"
        f'\t\t(width {TRACK_WIDTH})\n\t\t(layer "F.Cu")\n\t\t(net {NETS.index(net)})\n'
        f'\t\t(uuid "{uid(key)}")\n\t)'
    )


LAYERS = """\t(layers
\t\t(0 "F.Cu" signal)
\t\t(31 "B.Cu" signal)
\t\t(32 "B.Adhes" user "B.Adhesive")
\t\t(33 "F.Adhes" user "F.Adhesive")
\t\t(34 "B.Paste" user)
\t\t(35 "F.Paste" user)
\t\t(36 "B.SilkS" user "B.Silkscreen")
\t\t(37 "F.SilkS" user "F.Silkscreen")
\t\t(38 "B.Mask" user)
\t\t(39 "F.Mask" user)
\t\t(40 "Dwgs.User" user "User.Drawings")
\t\t(41 "Cmts.User" user "User.Comments")
\t\t(42 "Eco1.User" user "User.Eco1")
\t\t(43 "Eco2.User" user "User.Eco2")
\t\t(44 "Edge.Cuts" user)
\t\t(45 "Margin" user)
\t\t(46 "B.CrtYd" user "B.Courtyard")
\t\t(47 "F.CrtYd" user "F.Courtyard")
\t\t(48 "B.Fab" user)
\t\t(49 "F.Fab" user)
\t)"""


def build(footprints_dir: Path) -> str:
    parts = schematic_parts()
    missing = sorted(set(PLACEMENT) - set(parts))
    extra = sorted(set(parts) - set(PLACEMENT))
    if missing or extra:
        raise SystemExit(f"schematic and placement disagree: missing {missing}, unplaced {extra}")

    blocks = []
    pads = {}
    for ref in sorted(PLACEMENT):
        lib_id = parts[ref]["Footprint"]
        lib, name = lib_id.split(":", 1)
        lib_text = (footprints_dir / f"{lib}.pretty" / f"{name}.kicad_mod").read_text(encoding="utf-8")
        blocks.append(place(lib_text, lib_id, ref, parts[ref]))
        x, y, rot, _ = PLACEMENT[ref]
        for num, (px, py) in lib_pads(lib_text).items():
            pads[(ref, num)] = pad_world(x, y, rot, px, py)

    r1_2, r2_1, r2_2 = pads[("R1", "2")], pads[("R2", "1")], pads[("R2", "2")]
    c1_1, c1_2 = pads[("C1", "1")], pads[("C1", "2")]
    tee = (c1_1[0], r1_2[1])
    corner = (r2_2[0], c1_2[1])
    tracks = [
        segment(r1_2, tee, "VBAT_SENSE"),
        segment(tee, r2_1, "VBAT_SENSE"),
        segment(tee, c1_1, "VBAT_SENSE"),
        segment(r2_2, corner, "GND"),
        segment(corner, c1_2, "GND"),
    ]
    (x0, y0), (x1, y1) = OUTLINE
    outline = (
        f"\t(gr_rect\n\t\t(start {fmt(x0)} {fmt(y0)})\n\t\t(end {fmt(x1)} {fmt(y1)})\n"
        "\t\t(stroke\n\t\t\t(width 0.1)\n\t\t\t(type default)\n\t\t)\n\t\t(fill none)\n"
        f'\t\t(layer "Edge.Cuts")\n\t\t(uuid "{uid("outline")}")\n\t)'
    )
    nets = "\n".join(f'\t(net {i} "{n}")' for i, n in enumerate(NETS))
    head = (
        "(kicad_pcb\n\t(version 20240108)\n"
        '\t(generator "boardcraft-saschirob-dogfood")\n\t(generator_version "8.0")\n'
        "\t(general\n\t\t(thickness 1.6)\n\t\t(legacy_teardrops no)\n\t)\n"
        '\t(paper "A4")\n'
        "\t(title_block\n"
        '\t\t(title "Saschirob PDU: VBAT sense coupon")\n\t\t(date "2026-12-06")\n\t\t(rev "0.2")\n'
        '\t\t(comment 1 "Only the battery sense divider of power_arch. Not the PDU board.")\n'
        "\t)\n"
        f"{LAYERS}\n"
        "\t(setup\n\t\t(pad_to_mask_clearance 0)\n\t\t(allow_soldermask_bridges_in_footprints no)\n\t)\n"
        f"{nets}\n"
    )
    return head + "\n".join(blocks) + "\n" + outline + "\n" + "\n".join(tracks) + "\n)\n"


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--footprints", type=Path, default=DEFAULT_FOOTPRINTS)
    args = ap.parse_args()
    text = build(args.footprints)
    OUT.write_text(text, encoding="utf-8", newline="\n")
    print(f"wrote {OUT} ({len(text)} bytes); now run: kicad-cli pcb upgrade --force <file>")
    return 0


if __name__ == "__main__":
    sys.exit(main())
