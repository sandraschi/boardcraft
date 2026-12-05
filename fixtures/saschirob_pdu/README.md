# saschirob-pdu

Hierarchical KiCad 10 schematic placeholder for the **Saschirob power distribution unit** (25.6 V LiFePO4 class pack, E-stop, safety relay, 24 V / 12 V / 19 V / 5.1 V rails, dual Feetech servo buses).

**Status:** schematic skeleton (2026-12-05). No PCB layout yet; BoardCraft `layout_drc` and `fabrication_bom` stay skipped or blocked until `saschirob-pdu.kicad_pcb` exists.

## Sheets

| Sheet | File | Spec section |
|-------|------|----------------|
| Root | `saschirob-pdu.kicad_sch` | Overview |
| Power architecture | `sheets/power_arch.kicad_sch` | Section 1-2 |
| E-stop and safety relay | `sheets/estop_safety.kicad_sch` | Section 3 |
| Dual 12 V Feetech buses | `sheets/servo_bus_12v.kicad_sch` | Section 4 |
| 5.1 V logic and sensors | `sheets/logic_5v.kicad_sch` | Section 2 (sensors row) |

## Open in KiCad

Open `saschirob-pdu.kicad_pro` in KiCad 10. Edit canonical sources here; run BoardCraft gates from the boardcraft repo (fixture mirror or `SASCHIROB_REPO_ROOT`).