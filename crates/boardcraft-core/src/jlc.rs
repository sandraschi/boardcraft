//! JLCPCB assembly files and the board-part rules they depend on.
//!
//! Pure functions over text: the KiCad parts list (`kicad-cli sch export bom` with
//! [`PART_FIELDS`]), the KiCad placement file and a MakerCraft assembly manifest. The
//! runner that calls kicad-cli and writes files is `jlc_export`.
//!
//! Rules (robotcraft `docs/saschibot/PLM_HARDWARE_AS_CODE.md`, "Board parts"):
//! 1. Every assembled part carries its order numbers: `LCSC` (a C-number) and `MPN`.
//! 2. With a manifest: exactly one manifest part names the board (`board=<name>` in its
//!    note), and no manifest part bought loose (`LCSC=` / `MPN=` in its note) is also
//!    assembled on the board.
//! 3. Cable connectors carry a mating record: `Mating`, `Contact_Side`, `Pin_1` and
//!    `Mating_Checked` (who checked it against the datasheet drawing, with a date).

use std::collections::{BTreeMap, BTreeSet};

/// Symbol fields exported for the rules, in this order. `JLC_Rotation` is an optional
/// per-part rotation offset in degrees for parts whose JLC library orientation differs.
pub const PART_FIELDS: &[&str] = &[
    "Reference",
    "Value",
    "Footprint",
    "LCSC",
    "MPN",
    "Mating",
    "Contact_Side",
    "Pin_1",
    "Mating_Checked",
    "JLC_Rotation",
    "${EXCLUDE_FROM_BOARD}",
    "${DNP}",
];

/// Column labels for [`PART_FIELDS`].
pub const PART_LABELS: &[&str] = &[
    "Reference",
    "Value",
    "Footprint",
    "LCSC",
    "MPN",
    "Mating",
    "Contact_Side",
    "Pin_1",
    "Mating_Checked",
    "JLC_Rotation",
    "Exclude_From_Board",
    "DNP",
];

const CONTACT_SIDES: &[&str] = &["top", "bottom", "both", "n/a"];

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Part {
    pub reference: String,
    pub value: String,
    pub footprint: String,
    pub lcsc: String,
    pub mpn: String,
    pub mating: String,
    pub contact_side: String,
    pub pin_1: String,
    pub mating_checked: String,
    pub jlc_rotation: String,
}

/// Split CSV text into rows. Handles quoted fields with `""` escapes, as kicad-cli writes.
pub fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let mut fields = Vec::new();
        let mut cur = String::new();
        let mut quoted = false;
        let mut chars = line.chars().peekable();
        while let Some(c) = chars.next() {
            match (c, quoted) {
                ('"', true) if chars.peek() == Some(&'"') => {
                    cur.push('"');
                    chars.next();
                }
                ('"', _) => quoted = !quoted,
                (',', false) => fields.push(std::mem::take(&mut cur)),
                _ => cur.push(c),
            }
        }
        fields.push(cur);
        rows.push(fields);
    }
    rows
}

/// Assembled parts from the KiCad parts list: on the board, not DNP, not power symbols.
pub fn assembled_parts(parts_csv: &str) -> Result<Vec<Part>, String> {
    let rows = parse_csv(parts_csv);
    let Some(header) = rows.first() else {
        return Err("parts list is empty".into());
    };
    let col = |name: &str| header.iter().position(|h| h == name);
    let missing: Vec<&str> = PART_LABELS
        .iter()
        .copied()
        .filter(|l| col(l).is_none())
        .collect();
    if !missing.is_empty() {
        return Err(format!("parts list lacks columns: {}", missing.join(", ")));
    }
    let get = |row: &[String], name: &str| {
        col(name)
            .and_then(|i| row.get(i))
            .map(|s| s.trim().to_string())
            .unwrap_or_default()
    };
    let flagged = |v: String| !v.is_empty() && !v.eq_ignore_ascii_case("no");
    let mut out = Vec::new();
    for row in &rows[1..] {
        let reference = get(row, "Reference");
        if reference.is_empty()
            || reference.starts_with('#')
            || flagged(get(row, "Exclude_From_Board"))
            || flagged(get(row, "DNP"))
        {
            continue;
        }
        out.push(Part {
            reference,
            value: get(row, "Value"),
            footprint: get(row, "Footprint"),
            lcsc: get(row, "LCSC"),
            mpn: get(row, "MPN"),
            mating: get(row, "Mating"),
            contact_side: get(row, "Contact_Side"),
            pin_1: get(row, "Pin_1"),
            mating_checked: get(row, "Mating_Checked"),
            jlc_rotation: get(row, "JLC_Rotation"),
        });
    }
    Ok(out)
}

fn is_lcsc_number(s: &str) -> bool {
    s.len() > 1 && s.starts_with('C') && s[1..].chars().all(|c| c.is_ascii_digit())
}

/// A cable connector: reference `J<n>`/`P<n>`, or a footprint from a `Connector*` library.
pub fn is_connector(p: &Part) -> bool {
    let prefix: String = p
        .reference
        .chars()
        .take_while(|c| c.is_ascii_alphabetic())
        .collect();
    matches!(prefix.as_str(), "J" | "P") || p.footprint.starts_with("Connector")
}

fn has_iso_date(s: &str) -> bool {
    s.as_bytes().windows(10).any(|w| {
        w.iter().enumerate().all(|(i, b)| match i {
            4 | 7 => *b == b'-',
            _ => b.is_ascii_digit(),
        })
    })
}

/// Rules 1 and 3. Each problem names the part and what is missing.
pub fn check_parts(parts: &[Part]) -> Vec<String> {
    let mut problems = Vec::new();
    for p in parts {
        let r = &p.reference;
        if !is_lcsc_number(&p.lcsc) {
            problems.push(if p.lcsc.is_empty() {
                format!("{r}: no LCSC part number")
            } else {
                format!("{r}: LCSC {:?} is not a C-number", p.lcsc)
            });
        }
        if p.mpn.is_empty() {
            problems.push(format!("{r}: no MPN"));
        }
        if !p.jlc_rotation.is_empty() && p.jlc_rotation.parse::<f64>().is_err() {
            problems.push(format!(
                "{r}: JLC_Rotation {:?} is not a number",
                p.jlc_rotation
            ));
        }
        if is_connector(p) {
            if p.mating.is_empty() {
                problems.push(format!(
                    "{r}: connector without Mating (the cable or plug it takes)"
                ));
            }
            if !CONTACT_SIDES.contains(&p.contact_side.to_ascii_lowercase().as_str()) {
                problems.push(format!(
                    "{r}: connector Contact_Side must be top, bottom, both or n/a (from the datasheet drawing)"
                ));
            }
            if p.pin_1.is_empty() {
                problems.push(format!("{r}: connector without Pin_1"));
            }
            if !has_iso_date(&p.mating_checked) {
                problems.push(format!(
                    "{r}: connector mating record not signed off (Mating_Checked: who and YYYY-MM-DD)"
                ));
            }
        }
    }
    problems
}

/// `name=value` tags in a free-text note, e.g. `board=saschirob-pdu LCSC=C25803`.
fn note_tags(note: &str) -> Vec<(String, String)> {
    note.split(|c: char| c.is_whitespace() || c == ';' || c == ',')
        .filter_map(|w| w.split_once('='))
        .filter(|(k, v)| !k.is_empty() && !v.is_empty())
        .map(|(k, v)| (k.to_string(), v.trim_end_matches('.').to_string()))
        .collect()
}

/// Rule 2 against one MakerCraft assembly file (`[[part]]` tables with `name` and `note`).
pub fn check_manifest(manifest_toml: &str, board: &str, parts: &[Part]) -> Vec<String> {
    let doc: toml::Table = match manifest_toml.parse() {
        Ok(d) => d,
        Err(e) => return vec![format!("manifest is not valid TOML: {e}")],
    };
    let entries = doc
        .get("part")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let on_board: BTreeSet<&str> = parts
        .iter()
        .flat_map(|p| [p.lcsc.as_str(), p.mpn.as_str()])
        .filter(|s| !s.is_empty())
        .collect();
    let mut board_parts = Vec::new();
    let mut problems = Vec::new();
    for e in &entries {
        let name = e.get("name").and_then(|v| v.as_str()).unwrap_or("?");
        let note = e.get("note").and_then(|v| v.as_str()).unwrap_or("");
        for (k, v) in note_tags(note) {
            match k.as_str() {
                "board" if v == board => board_parts.push(name.to_string()),
                "LCSC" | "MPN" if on_board.contains(v.as_str()) => problems.push(format!(
                    "manifest part {name:?} is bought loose ({k}={v}) and also assembled on the board"
                )),
                _ => {}
            }
        }
    }
    match board_parts.len() {
        1 => {}
        0 => problems.insert(
            0,
            format!("no manifest part names this board (add board={board} to its note)"),
        ),
        n => problems.insert(
            0,
            format!(
                "{n} manifest parts name this board: {}",
                board_parts.join(", ")
            ),
        ),
    }
    problems
}

fn short_footprint(f: &str) -> &str {
    f.split_once(':').map(|(_, n)| n).unwrap_or(f)
}

/// JLCPCB BOM: one line per (value, footprint, LCSC number).
pub fn jlc_bom(parts: &[Part]) -> String {
    let mut groups: BTreeMap<(String, String, String), Vec<String>> = BTreeMap::new();
    for p in parts {
        groups
            .entry((
                p.value.clone(),
                short_footprint(&p.footprint).to_string(),
                p.lcsc.clone(),
            ))
            .or_default()
            .push(p.reference.clone());
    }
    let mut out = String::from("Comment,Designator,Footprint,LCSC Part #\n");
    for ((value, fp, lcsc), refs) in groups {
        out.push_str(&format!(
            "{},{},{},{}\n",
            quote(&value),
            quote(&refs.join(",")),
            quote(&fp),
            quote(&lcsc)
        ));
    }
    out
}

fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}

/// JLCPCB placement (CPL) from the KiCad placement CSV, for the assembled parts only.
/// Every assembled part must be placed on the board, and every placed footprint must be in
/// the parts list; a mismatch is an error, not a silent drop.
pub fn jlc_cpl(position_csv: &str, parts: &[Part]) -> Result<String, Vec<String>> {
    let rows = parse_csv(position_csv);
    let Some(header) = rows.first() else {
        return Err(vec!["placement file is empty".into()]);
    };
    let col = |name: &str| header.iter().position(|h| h == name);
    let (Some(ri), Some(xi), Some(yi), Some(rot), Some(si)) = (
        col("Ref"),
        col("PosX"),
        col("PosY"),
        col("Rot"),
        col("Side"),
    ) else {
        return Err(vec![format!(
            "placement file header not understood: {header:?}"
        )]);
    };
    let by_ref: BTreeMap<&str, &Part> = parts.iter().map(|p| (p.reference.as_str(), p)).collect();
    let mut problems = Vec::new();
    let mut placed = BTreeSet::new();
    let mut out = String::from("Designator,Mid X,Mid Y,Layer,Rotation\n");
    for row in &rows[1..] {
        let field = |i: usize| row.get(i).map(|s| s.trim()).unwrap_or("");
        let r = field(ri);
        let Some(part) = by_ref.get(r) else {
            problems.push(format!(
                "{r}: placed on the board but not in the parts list"
            ));
            continue;
        };
        placed.insert(r.to_string());
        let base: f64 = field(rot).parse().unwrap_or(0.0);
        let offset: f64 = part.jlc_rotation.parse().unwrap_or(0.0);
        let angle = (base + offset).rem_euclid(360.0);
        let layer = if field(si).eq_ignore_ascii_case("bottom") {
            "Bottom"
        } else {
            "Top"
        };
        out.push_str(&format!(
            "{},{}mm,{}mm,{},{}\n",
            quote(r),
            field(xi),
            field(yi),
            layer,
            trim_number(angle)
        ));
    }
    for p in parts {
        if !placed.contains(&p.reference) {
            problems.push(format!(
                "{}: in the parts list but not placed on the board",
                p.reference
            ));
        }
    }
    if problems.is_empty() {
        Ok(out)
    } else {
        Err(problems)
    }
}

fn trim_number(v: f64) -> String {
    let s = format!("{v:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = "\"Reference\",\"Value\",\"Footprint\",\"LCSC\",\"MPN\",\"Mating\",\"Contact_Side\",\"Pin_1\",\"Mating_Checked\",\"JLC_Rotation\",\"Exclude_From_Board\",\"DNP\"";

    fn parts_csv(rows: &[&str]) -> String {
        let mut s = format!("{HEADER}\n");
        for r in rows {
            s.push_str(r);
            s.push('\n');
        }
        s
    }

    fn ok_r1() -> &'static str {
        "\"R1\",\"100k\",\"Resistor_SMD:R_0603_1608Metric\",\"C25803\",\"0603WAF1003T5E\",\"\",\"\",\"\",\"\",\"\",\"\",\"\""
    }

    #[test]
    fn missing_order_numbers_are_named() -> Result<(), String> {
        let csv = parts_csv(&[
            ok_r1(),
            "\"R2\",\"10k\",\"Resistor_SMD:R_0603_1608Metric\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\"",
            "\"C1\",\"100n\",\"Capacitor_SMD:C_0603_1608Metric\",\"14663\",\"X\",\"\",\"\",\"\",\"\",\"\",\"\",\"\"",
        ]);
        let problems = check_parts(&assembled_parts(&csv)?);
        assert_eq!(
            problems,
            vec![
                "R2: no LCSC part number",
                "R2: no MPN",
                "C1: LCSC \"14663\" is not a C-number"
            ]
        );
        Ok(())
    }

    #[test]
    fn off_board_dnp_and_power_symbols_are_not_assembled() -> Result<(), String> {
        let csv = parts_csv(&[
            ok_r1(),
            "\"V1\",\"25.6\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"Excluded from board\",\"\"",
            "\"R9\",\"1k\",\"R_0603\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"DNP\"",
            "\"#PWR01\",\"GND\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\"",
        ]);
        let parts = assembled_parts(&csv)?;
        assert_eq!(parts.len(), 1);
        assert!(check_parts(&parts).is_empty());
        Ok(())
    }

    #[test]
    fn connector_needs_a_signed_mating_record() -> Result<(), String> {
        let bare = "\"J1\",\"FPC 24p\",\"Connector_FFC-FPC:Hirose_FH12-24S\",\"C123\",\"FH12-24S-0.5SH\",\"\",\"up\",\"\",\"checked\",\"\",\"\",\"\"";
        let problems = check_parts(&assembled_parts(&parts_csv(&[bare]))?);
        assert_eq!(problems.len(), 4, "{problems:?}");
        let full = "\"J1\",\"FPC 24p\",\"Connector_FFC-FPC:Hirose_FH12-24S\",\"C123\",\"FH12-24S-0.5SH\",\"24p 0.5 mm FFC, contacts down\",\"bottom\",\"left, square pad\",\"Sandra 2026-12-22\",\"\",\"\",\"\"";
        assert!(check_parts(&assembled_parts(&parts_csv(&[full]))?).is_empty());
        Ok(())
    }

    #[test]
    fn missing_columns_are_refused() {
        assert!(assembled_parts("\"Reference\",\"Value\"\n\"R1\",\"1k\"\n").is_err());
    }

    #[test]
    fn bom_groups_by_value_footprint_and_lcsc() -> Result<(), String> {
        let csv = parts_csv(&[
            ok_r1(),
            "\"R3\",\"100k\",\"Resistor_SMD:R_0603_1608Metric\",\"C25803\",\"0603WAF1003T5E\",\"\",\"\",\"\",\"\",\"\",\"\",\"\"",
        ]);
        let bom = jlc_bom(&assembled_parts(&csv)?);
        assert_eq!(
            bom,
            "Comment,Designator,Footprint,LCSC Part #\n\"100k\",\"R1,R3\",\"R_0603_1608Metric\",\"C25803\"\n"
        );
        Ok(())
    }

    #[test]
    fn cpl_applies_rotation_offset_and_checks_parity() -> Result<(), String> {
        let mut r1 = assembled_parts(&parts_csv(&[ok_r1()]))?;
        r1[0].jlc_rotation = "180".into();
        let pos = "Ref,Val,Package,PosX,PosY,Rot,Side\n\"R1\",\"100k\",\"R_0603\",110.000000,-108.000000,-90.000000,top\n";
        let cpl = jlc_cpl(pos, &r1).map_err(|e| e.join("; "))?;
        assert_eq!(
            cpl,
            "Designator,Mid X,Mid Y,Layer,Rotation\n\"R1\",110.000000mm,-108.000000mm,Top,90\n"
        );
        let extra = format!("{pos}\"R7\",\"1k\",\"R_0603\",1,2,0,bottom\n");
        let err = jlc_cpl(&extra, &r1).err().unwrap_or_default();
        assert_eq!(
            err,
            vec!["R7: placed on the board but not in the parts list"]
        );
        let none = jlc_cpl("Ref,Val,Package,PosX,PosY,Rot,Side\n", &r1)
            .err()
            .unwrap_or_default();
        assert_eq!(
            none,
            vec!["R1: in the parts list but not placed on the board"]
        );
        Ok(())
    }

    #[test]
    fn manifest_names_the_board_once_and_no_part_twice() -> Result<(), String> {
        let parts = assembled_parts(&parts_csv(&[ok_r1()]))?;
        let good = "[[part]]\nname = \"PDU board\"\nqty = 1\nprocess = \"buy\"\nnote = \"JLCPCB assembled. board=saschirob-pdu\"\n";
        assert!(check_manifest(good, "saschirob-pdu", &parts).is_empty());
        let none = "[[part]]\nname = \"fuse\"\nqty = 1\nprocess = \"buy\"\n";
        assert_eq!(
            check_manifest(none, "saschirob-pdu", &parts),
            vec!["no manifest part names this board (add board=saschirob-pdu to its note)"]
        );
        let twice = format!(
            "{good}[[part]]\nname = \"spare resistor\"\nqty = 1\nprocess = \"buy\"\nnote = \"LCSC=C25803\"\n"
        );
        assert_eq!(
            check_manifest(&twice, "saschirob-pdu", &parts),
            vec!["manifest part \"spare resistor\" is bought loose (LCSC=C25803) and also assembled on the board"]
        );
        assert!(
            check_manifest("not [toml", "x", &parts)[0].starts_with("manifest is not valid TOML")
        );
        Ok(())
    }

    #[test]
    fn csv_handles_quotes_and_commas() {
        assert_eq!(
            parse_csv("\"a,b\",\"say \"\"hi\"\"\",3\n"),
            vec![vec![
                "a,b".to_string(),
                "say \"hi\"".to_string(),
                "3".to_string()
            ]]
        );
    }
}
