# saschirob-pdu

Hierarchical KiCad 10 schematic placeholder for the **Saschirob power distribution unit** (25.6 V LiFePO4 class pack, E-stop, safety relay, 24 V / 12 V / 19 V / 5.1 V rails, dual Feetech servo buses).

**Status (rev 0.2, 2026-12-05):** `sheets/power_arch.kicad_sch` holds the first real circuit, the battery voltage sense divider (R1 100k, R2 10k, C1 100n, with source V1 standing in for the 25.6 V pack). It passes ERC with 0 violations and simulates in BetterSPICE: `V(VBAT_SENSE)` is 2.327 V at 25.6 V, and BoardCraft checks it against 2.25 V to 2.40 V. Everything else on that sheet (ANL fuse, main switch, safety relay, the three buck regulators) and the other three sheets are still empty.

The sheet was bootstrapped by `scripts/gen-saschirob-pdu-power-arch.py` from the installed KiCad standard libraries. From here on KiCad is the editor of record; do not re-run the script over hand edits.

**Layout (rev 0.3, 2026-12-06):** `saschirob-pdu.kicad_pcb` is a routed 30 mm x 20 mm coupon of the sense divider only (R1, R2 0603, C1 0603, five tracks on F.Cu). It was bootstrapped by `scripts/gen-saschirob-pdu-pcb.py` from KiCad's footprint libraries and normalised by `kicad-cli pcb upgrade`; from here on KiCad is the editor of record. DRC with schematic parity: 0 violations, 0 unconnected, 0 parity. It is a test coupon, not the PDU board: there is no connector, no mounting hole and nothing of the power path. Mirror to the fixture with `scripts/sync-saschirob-pdu-fixture.ps1`.

**Earlier status:** schematic skeleton (2026-12-05). No PCB layout yet; BoardCraft `layout_drc` and `fabrication_bom` stay skipped or blocked until `saschirob-pdu.kicad_pcb` exists.

**Order fields (2026-12-22):** R1, R2 and C1 carry `LCSC`, `MPN` and `Manufacturer` in the schematic and on the board: C25803 (UNI-ROYAL 0603WAF1003T5E, 100k 1 %), C25804 (UNI-ROYAL 0603WAF1002T5E, 10k 1 %), C14663 (YAGEO CC0603KRX7R9BB104, 100 nF 50 V X7R), read from lcsc.com. Every new part needs them, or `jlc-export` refuses the BOM; add the same fields to the footprint (Update PCB from Schematic) or DRC parity fails.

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