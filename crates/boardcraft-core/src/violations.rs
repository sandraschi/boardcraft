//! What a failed ERC or DRC found: the entries of the report the last run wrote.
//!
//! The gate only counts; this lists. Report shapes are the ones written by kicad-cli
//! 10.0.3 (`erc.v1`: `sheets[].violations[]`; `drc.v1`: `violations`, `unconnected_items`,
//! `schematic_parity`). Texts come from KiCad in its own UI language.

use crate::{BoardError, Result};
use serde_json::Value;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViolationSource {
    Erc,
    Drc,
    Unconnected,
    Parity,
}

impl ViolationSource {
    pub fn label(self) -> &'static str {
        match self {
            ViolationSource::Erc => "ERC",
            ViolationSource::Drc => "DRC",
            ViolationSource::Unconnected => "unrouted",
            ViolationSource::Parity => "schematic parity",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Violation {
    pub source: ViolationSource,
    /// `error`, `warning` or `exclusion`, as KiCad rates it.
    pub severity: String,
    /// KiCad's rule key, for example `power_pin_not_driven`.
    pub kind: String,
    pub description: String,
    /// The objects involved, as KiCad describes them.
    pub items: Vec<String>,
}

impl Violation {
    /// Whether this entry fails the gate. Unrouted nets and parity items always do.
    pub fn fails_gate(&self) -> bool {
        self.severity == "error"
            || matches!(
                self.source,
                ViolationSource::Unconnected | ViolationSource::Parity
            )
    }
}

pub fn erc_report_path(project_id: &str) -> PathBuf {
    crate::adapters::runs_dir_for(project_id).join("erc_report.json")
}

pub fn drc_report_path(project_id: &str) -> PathBuf {
    crate::adapters::runs_dir_for(project_id).join("drc_report.json")
}

fn read_json(path: &Path) -> Result<Value> {
    let text = std::fs::read_to_string(path)?;
    serde_json::from_str(&text)
        .map_err(|e| BoardError::InvalidInput(format!("{}: not JSON ({e})", path.display())))
}

fn text(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

fn collect(entries: &[Value], source: ViolationSource, out: &mut Vec<Violation>) {
    for e in entries {
        let items = e
            .get("items")
            .and_then(Value::as_array)
            .map(|items| items.iter().map(|i| text(i, "description")).collect())
            .unwrap_or_default();
        out.push(Violation {
            source,
            severity: text(e, "severity"),
            kind: text(e, "type"),
            description: text(e, "description"),
            items,
        });
    }
}

/// Entries of an ERC report, in report order.
pub fn load_erc(report: &Path) -> Result<Vec<Violation>> {
    let v = read_json(report)?;
    let sheets = v.get("sheets").and_then(Value::as_array).ok_or_else(|| {
        BoardError::InvalidInput(format!("{}: no sheets array", report.display()))
    })?;
    let mut out = Vec::new();
    for sheet in sheets {
        if let Some(list) = sheet.get("violations").and_then(Value::as_array) {
            collect(list, ViolationSource::Erc, &mut out);
        }
    }
    Ok(out)
}

/// Entries of a DRC report: rule violations, then unrouted nets, then parity items.
pub fn load_drc(report: &Path) -> Result<Vec<Violation>> {
    let v = read_json(report)?;
    let violations = v
        .get("violations")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            BoardError::InvalidInput(format!("{}: no violations array", report.display()))
        })?;
    let mut out = Vec::new();
    collect(violations, ViolationSource::Drc, &mut out);
    if let Some(list) = v.get("unconnected_items").and_then(Value::as_array) {
        collect(list, ViolationSource::Unconnected, &mut out);
    }
    if let Some(list) = v.get("schematic_parity").and_then(Value::as_array) {
        collect(list, ViolationSource::Parity, &mut out);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = std::result::Result<(), Box<dyn std::error::Error>>;

    fn data(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/data")
            .join(name)
    }

    /// Real report of the rectifier demo before its ground got a PWR_FLAG.
    #[test]
    fn erc_report_lists_the_undriven_power_pin() -> TestResult {
        let list = load_erc(&data("erc_report_power_pin.json"))?;
        assert_eq!(list.len(), 1);
        let v = &list[0];
        assert_eq!(v.source, ViolationSource::Erc);
        assert_eq!(v.severity, "error");
        assert_eq!(v.kind, "power_pin_not_driven");
        assert_eq!(v.items.len(), 1);
        assert!(v.items[0].contains("#PWR01"));
        assert!(v.fails_gate());
        Ok(())
    }

    /// Real report of KiCad's original microwave demo board (8 errors, 16 warnings),
    /// kept as test data; the fixture board itself was fixed on 2026-12-07.
    #[test]
    fn drc_report_lists_errors_and_warnings() -> TestResult {
        let list = load_drc(&data("drc_report_microwave.json"))?;
        assert_eq!(list.len(), 24);
        assert_eq!(list.iter().filter(|v| v.fails_gate()).count(), 8);
        assert!(list.iter().all(|v| v.source == ViolationSource::Drc));
        assert!(list.iter().any(|v| v.kind == "shorting_items"));
        assert!(list.iter().all(|v| !v.kind.is_empty()));
        Ok(())
    }

    #[test]
    fn unrouted_and_parity_entries_fail_the_gate_whatever_their_severity() -> TestResult {
        let dir = std::env::temp_dir().join("boardcraft-violations");
        std::fs::create_dir_all(&dir)?;
        let path = dir.join("drc.json");
        std::fs::write(
            &path,
            r#"{"violations":[{"severity":"warning","type":"silk_overlap","description":"w","items":[]}],
               "unconnected_items":[{"severity":"warning","type":"unconnected_items","description":"u","items":[{"description":"Pad 1 of R1"},{"description":"Pad 2 of C1"}]}],
               "schematic_parity":[{"severity":"warning","type":"net_conflict","description":"p","items":[]}]}"#,
        )?;
        let list = load_drc(&path)?;
        let fails: Vec<bool> = list.iter().map(Violation::fails_gate).collect();
        assert_eq!(fails, vec![false, true, true]);
        assert_eq!(list[1].items, vec!["Pad 1 of R1", "Pad 2 of C1"]);
        assert_eq!(list[2].source.label(), "schematic parity");
        Ok(())
    }

    #[test]
    fn a_report_of_the_wrong_shape_is_an_error_not_an_empty_list() -> TestResult {
        let dir = std::env::temp_dir().join("boardcraft-violations");
        std::fs::create_dir_all(&dir)?;
        let path = dir.join("shape.json");
        std::fs::write(&path, r#"{"unresolved":[]}"#)?;
        assert!(load_erc(&path).is_err());
        assert!(load_drc(&path).is_err());
        assert!(load_erc(&dir.join("missing.json")).is_err());
        Ok(())
    }
}
