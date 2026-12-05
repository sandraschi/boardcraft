"""Bootstrap generator for electronics/saschirob-pdu/sheets/power_arch.kicad_sch (rev 0.2).

Writes the first real circuit of the Saschirob PDU: the battery voltage sense divider
(VBAT -> 100k / 10k -> VBAT_SENSE, 100 nF filter) with a DC source standing in for the
25.6 V LiFePO4 pack. Symbols are taken from the installed KiCad standard libraries
(Device, power, Simulation_SPICE), the same way KiCad embeds them when a part is placed.

This script produced revision 0.2 once. From then on KiCad is the editor of record for
the sheet: do not re-run it over hand edits. It stays in the repo to show how the sheet
was made and to regenerate it if the bootstrap itself has to change.

Usage:
    python -I scripts/gen-saschirob-pdu-power-arch.py [--symbols <KiCad symbols dir>] [--check]
"""

import argparse
import re
import sys
import uuid
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
OUT = REPO / "electronics" / "saschirob-pdu" / "sheets" / "power_arch.kicad_sch"
DEFAULT_SYMBOLS = Path(r"C:\Program Files\KiCad\10.0\share\kicad\symbols")

ROOT_UUID = "b0c0a3d0-0001-4000-8000-000000000001"
SHEET_SYMBOL_UUID = "b0c0a3d0-0001-4000-8000-000000000010"
SHEET_UUID = "b0c0a3d0-0001-4000-8000-000000000101"
PROJECT = "saschirob-pdu"
NS = uuid.UUID("b0c0a3d0-0001-4000-8000-0000000001ff")


def uid(name: str) -> str:
    """Stable UUIDs, so a re-run gives the same file."""
    return str(uuid.uuid5(NS, name))


def extract_symbol(lib_path: Path, name: str) -> str:
    """Return the balanced `(symbol "<name>" ...)` block of a .kicad_sym library."""
    text = lib_path.read_text(encoding="utf-8")
    m = re.search(r'^\t\(symbol "%s"\s*$' % re.escape(name), text, flags=re.M)
    if not m:
        raise SystemExit(f"symbol {name!r} not found in {lib_path}")
    i = m.start() + 1  # skip the leading tab
    depth = 0
    in_str = False
    j = i
    while j < len(text):
        c = text[j]
        if in_str:
            if c == "\\":
                j += 1
            elif c == '"':
                in_str = False
        elif c == '"':
            in_str = True
        elif c == "(":
            depth += 1
        elif c == ")":
            depth -= 1
            if depth == 0:
                return text[i : j + 1]
        j += 1
    raise SystemExit(f"unbalanced symbol block for {name!r}")


def embed(lib: str, name: str, block: str) -> str:
    """Rename the top-level symbol to `lib:name` and indent it for lib_symbols."""
    if "(extends " in block:
        raise SystemExit(f"{lib}:{name} extends another symbol; not supported here")
    block = block.replace(f'(symbol "{name}"', f'(symbol "{lib}:{name}"', 1)
    return "\n".join("\t" + line for line in block.splitlines())


def pins(block: str) -> dict:
    """Pin number -> (x, y) in symbol coordinates."""
    out = {}
    for m in re.finditer(
        r'\(pin\s+\S+\s+\S+\s*\(at\s+(-?[\d.]+)\s+(-?[\d.]+)(?:\s+-?[\d.]+)?\)(.*?)\(number\s+"([^"]+)"',
        block,
        flags=re.S,
    ):
        out[m.group(4)] = (float(m.group(1)), float(m.group(2)))
    return out


def fmt(v: float) -> str:
    s = f"{v:.4f}".rstrip("0").rstrip(".")
    return s if s else "0"


def prop(name, value, x, y, hide=False, justify=None):
    eff = ["(font\n\t\t\t\t\t(size 1.27 1.27)\n\t\t\t\t)"]
    if justify:
        eff.append(f"(justify {justify})")
    if hide:
        eff.append("(hide yes)")
    body = "\n\t\t\t\t".join(eff)
    return (
        f'\t\t(property "{name}" "{value}"\n'
        f"\t\t\t(at {fmt(x)} {fmt(y)} 0)\n"
        f"\t\t\t(effects\n\t\t\t\t{body}\n\t\t\t)\n"
        f"\t\t)"
    )


class Sheet:
    def __init__(self):
        self.items = []
        self.lib = {}

    def use(self, lib, name, block):
        self.lib[f"{lib}:{name}"] = (embed(lib, name, block), pins(block))

    def pin_at(self, lib_id, x, y, number):
        px, py = self.lib[lib_id][1][number]
        # Symbol Y points up, sheet Y points down.
        return (x + px, y - py)

    def symbol(self, lib_id, ref, value, x, y, extra=(), in_bom=True, on_board=True,
               footprint="", description=""):
        pin_numbers = sorted(self.lib[lib_id][1])
        hidden_ref = ref.startswith("#")
        lines = [
            "\t(symbol",
            f'\t\t(lib_id "{lib_id}")',
            f"\t\t(at {fmt(x)} {fmt(y)} 0)",
            "\t\t(unit 1)",
            "\t\t(exclude_from_sim no)",
            f"\t\t(in_bom {'yes' if in_bom else 'no'})",
            f"\t\t(on_board {'yes' if on_board else 'no'})",
            "\t\t(dnp no)",
            f'\t\t(uuid "{uid("sym-" + ref)}")',
            prop("Reference", ref, x + 2.54, y - 1.27, hide=hidden_ref, justify="left"),
            prop("Value", value, x + 2.54, y + 1.27, justify="left"),
            prop("Footprint", footprint, x, y, hide=True),
            prop("Datasheet", "~", x, y, hide=True),
            prop("Description", description, x, y, hide=True),
        ]
        for k, v in extra:
            lines.append(prop(k, v, x, y, hide=True))
        for n in pin_numbers:
            lines.append(f'\t\t(pin "{n}"\n\t\t\t(uuid "{uid(f"pin-{ref}-{n}")}")\n\t\t)')
        lines += [
            "\t\t(instances",
            f'\t\t\t(project "{PROJECT}"',
            f'\t\t\t\t(path "/{ROOT_UUID}/{SHEET_SYMBOL_UUID}"',
            f'\t\t\t\t\t(reference "{ref}")',
            "\t\t\t\t\t(unit 1)",
            "\t\t\t\t)",
            "\t\t\t)",
            "\t\t)",
            "\t)",
        ]
        self.items.append("\n".join(lines))

    def wire(self, a, b):
        key = f"wire-{fmt(a[0])}-{fmt(a[1])}-{fmt(b[0])}-{fmt(b[1])}"
        self.items.append(
            "\t(wire\n\t\t(pts\n"
            f"\t\t\t(xy {fmt(a[0])} {fmt(a[1])}) (xy {fmt(b[0])} {fmt(b[1])})\n"
            "\t\t)\n\t\t(stroke\n\t\t\t(width 0)\n\t\t\t(type default)\n\t\t)\n"
            f'\t\t(uuid "{uid(key)}")\n\t)'
        )

    def path(self, *pts):
        for a, b in zip(pts, pts[1:]):
            self.wire(a, b)

    def junction(self, p):
        self.items.append(
            f"\t(junction\n\t\t(at {fmt(p[0])} {fmt(p[1])})\n\t\t(diameter 0)\n"
            f'\t\t(color 0 0 0 0)\n\t\t(uuid "{uid(f"j-{fmt(p[0])}-{fmt(p[1])}")}")\n\t)'
        )

    def label(self, text, p):
        self.items.append(
            f'\t(label "{text}"\n\t\t(at {fmt(p[0])} {fmt(p[1])} 0)\n'
            "\t\t(effects\n\t\t\t(font\n\t\t\t\t(size 1.27 1.27)\n\t\t\t)\n"
            "\t\t\t(justify left bottom)\n\t\t)\n"
            f'\t\t(uuid "{uid("label-" + text)}")\n\t)'
        )

    def global_label(self, text, p, shape, rot):
        """Global label anchored at a wire end. Global names keep the net name stable
        across tools (a local label gets a per-sheet prefix)."""
        justify = "left" if rot == 0 else "right"
        self.items.append(
            f'\t(global_label "{text}"\n\t\t(shape {shape})\n'
            f"\t\t(at {fmt(p[0])} {fmt(p[1])} {rot})\n"
            "\t\t(effects\n\t\t\t(font\n\t\t\t\t(size 1.27 1.27)\n\t\t\t)\n"
            f"\t\t\t(justify {justify})\n\t\t)\n"
            f'\t\t(uuid "{uid("glabel-" + text)}")\n'
            '\t\t(property "Intersheetrefs" "${INTERSHEET_REFS}"\n'
            f"\t\t\t(at {fmt(p[0])} {fmt(p[1])} 0)\n"
            "\t\t\t(effects\n\t\t\t\t(font\n\t\t\t\t\t(size 1.27 1.27)\n\t\t\t\t)\n"
            f"\t\t\t\t(justify {justify})\n\t\t\t\t(hide yes)\n\t\t\t)\n\t\t)\n\t)"
        )

    def text(self, body, p):
        self.items.append(
            f'\t(text "{body}"\n\t\t(exclude_from_sim no)\n\t\t(at {fmt(p[0])} {fmt(p[1])} 0)\n'
            "\t\t(effects\n\t\t\t(font\n\t\t\t\t(size 1.27 1.27)\n\t\t\t)\n"
            "\t\t\t(justify left bottom)\n\t\t)\n"
            f'\t\t(uuid "{uid("text-" + body[:24])}")\n\t)'
        )

    def render(self) -> str:
        libs = "\n".join(v[0] for _, v in sorted(self.lib.items()))
        head = (
            "(kicad_sch\n\t(version 20250114)\n"
            '\t(generator "boardcraft-saschirob-dogfood")\n'
            f'\t(uuid "{SHEET_UUID}")\n\t(paper "A4")\n'
            "\t(title_block\n"
            '\t\t(title "PDU power_arch")\n\t\t(date "2026-12-05")\n\t\t(rev "0.2")\n'
            '\t\t(comment 1 "25.6V LiFePO4, ANL fuse, main switch, safety relay bus")\n'
            '\t\t(comment 2 "Bucks: 12V/20A, 19V/8A, 5.1V/5A per ELECTRICAL_POWER_SCHEMATIC.md")\n'
            '\t\t(comment 3 "Rev 0.2: battery voltage sense divider (real parts). Rest of the sheet is still to draw.")\n'
            "\t)\n"
            f"\t(lib_symbols\n{libs}\n\t)\n"
        )
        tail = "\n\t(embedded_fonts no)\n)\n"
        return head + "\n".join(self.items) + tail


def build(symbols_dir: Path) -> str:
    s = Sheet()
    for lib, name in (
        ("Device", "R"),
        ("Device", "C"),
        ("power", "GND"),
        ("power", "PWR_FLAG"),
        ("Simulation_SPICE", "VDC"),
    ):
        s.use(lib, name, extract_symbol(symbols_dir / f"{lib}.kicad_sym", name))

    R, C, GND, FLAG, VDC = "Device:R", "Device:C", "power:GND", "power:PWR_FLAG", "Simulation_SPICE:VDC"
    v1, r1, r2, c1 = (50.8, 76.2), (76.2, 63.5), (76.2, 78.74), (88.9, 78.74)
    gnd_y, top_y, sense_y = 88.9, 55.88, 71.12

    # V1 stands in for the battery pack: it is not a part on the PDU board.
    s.symbol(VDC, "V1", "25.6", *v1, in_bom=False, on_board=False,
             description="Model of the 8S LiFePO4 pack at nominal voltage (not on the board)",
             extra=(("Sim.Device", "V"), ("Sim.Type", "DC"), ("Sim.Params", "dc=25.6"),
                    ("Sim.Pins", "1=+ 2=-")))
    s.symbol(R, "R1", "100k", *r1, footprint="Resistor_SMD:R_0603_1608Metric",
             description="VBAT sense divider, top. 1 %, 0603, 75 V rated")
    s.symbol(R, "R2", "10k", *r2, footprint="Resistor_SMD:R_0603_1608Metric",
             description="VBAT sense divider, bottom. 1 %, 0603")
    s.symbol(C, "C1", "100n", *c1, footprint="Capacitor_SMD:C_0603_1608Metric",
             description="VBAT sense filter. X7R, 50 V, 0603")
    s.symbol(GND, "#PWR0101", "GND", v1[0], gnd_y + 2.54)
    s.symbol(FLAG, "#FLG0101", "PWR_FLAG", 63.5, gnd_y)

    v_pos = s.pin_at(VDC, *v1, "1")
    v_neg = s.pin_at(VDC, *v1, "2")
    r1_a, r1_b = s.pin_at(R, *r1, "1"), s.pin_at(R, *r1, "2")
    r2_a, r2_b = s.pin_at(R, *r2, "1"), s.pin_at(R, *r2, "2")
    c1_a, c1_b = s.pin_at(C, *c1, "1"), s.pin_at(C, *c1, "2")

    # VBAT
    s.path(v_pos, (v1[0], top_y), (r1[0], top_y), r1_a)
    s.wire((v1[0], top_y), (v1[0] - 7.62, top_y))
    s.junction((v1[0], top_y))
    s.global_label("VBAT", (v1[0] - 7.62, top_y), "input", 180)
    # VBAT_SENSE
    node = (r1[0], sense_y)
    s.path(r1_b, node, r2_a)
    s.path(node, (c1[0], sense_y), c1_a)
    s.junction(node)
    s.wire((c1[0], sense_y), (c1[0] + 7.62, sense_y))
    s.junction((c1[0], sense_y))
    s.global_label("VBAT_SENSE", (c1[0] + 7.62, sense_y), "output", 0)
    # GND
    s.path(v_neg, (v1[0], gnd_y), (63.5, gnd_y), (r2[0], gnd_y), (c1[0], gnd_y), c1_b)
    s.wire(r2_b, (r2[0], gnd_y))
    s.wire((v1[0], gnd_y), (v1[0], gnd_y + 2.54))
    for p in ((v1[0], gnd_y), (63.5, gnd_y), (r2[0], gnd_y)):
        s.junction(p)

    s.text("VBAT sense: 25.6 V nominal -> 2.327 V. 29.2 V (full) -> 2.655 V, below a 3.3 V ADC.", (45.72, 101.6))
    s.text("Limit checked by BoardCraft: V(VBAT_SENSE) 2.25 V .. 2.40 V at 25.6 V.", (45.72, 104.14))
    return s.render()


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--symbols", type=Path, default=DEFAULT_SYMBOLS)
    ap.add_argument("--check", action="store_true", help="exit 1 if the file on disk differs")
    args = ap.parse_args()
    text = build(args.symbols)
    if args.check:
        same = OUT.is_file() and OUT.read_text(encoding="utf-8") == text
        print("up to date" if same else "differs")
        return 0 if same else 1
    OUT.write_text(text, encoding="utf-8", newline="\n")
    print(f"wrote {OUT} ({len(text)} bytes)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
