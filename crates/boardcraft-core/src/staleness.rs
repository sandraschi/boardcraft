//! Input fingerprints: a gate result is tied to the files it was computed from.
//!
//! A runner fingerprints its inputs before it starts the tool and stores them on the
//! gate record. When gates are evaluated, a PASS or FAIL whose inputs changed is shown
//! as STALE, which blocks the gates after it until the gate is run again.
//!
//! Inputs per gate:
//! - ERC: every `.kicad_sch` and `.kicad_pro` under the root schematic's folder.
//! - Simulation: every `.kicad_sch` and SPICE model file under that folder.
//! - DRC: the `.kicad_pcb`, plus `.kicad_pro` and `.kicad_dru` beside it. When a schematic
//!   with the board's name sits beside it (DRC then checks schematic parity), every
//!   `.kicad_sch` under that folder as well.
//! - Fabrication: the `.kicad_pcb`, plus every `.kicad_sch` of the project (the BOM is
//!   made from the schematic).

use crate::manifest::{BoardProject, GateId, GateRecord, GateStatus, InputHash};
use crate::paths::{pcb_path, resolve_project_root, schematic_path};
use crate::{BoardError, Result};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

const MAX_INPUT_FILES: usize = 500;

/// A file whose modification time is within this window of the fingerprint is "racy":
/// an edit of the same length inside the timestamp resolution would look unchanged, so
/// such files are hashed on every check (the rule git uses for its index).
const RACY_WINDOW_MS: u64 = 2000;

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .map(|d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or(0)
}
const MAX_DEPTH: usize = 4;

const SCHEMATIC_EXTS: &[&str] = &["kicad_sch", "kicad_pro"];
const SIMULATION_EXTS: &[&str] = &["kicad_sch", "lib", "mod", "cir", "sub", "sp", "spice"];
const BOARD_SIDE_EXTS: &[&str] = &["kicad_pro", "kicad_dru"];

fn modified_ms(meta: &std::fs::Metadata) -> u64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or(0)
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest.iter() {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

pub fn fingerprint(path: &Path) -> Result<InputHash> {
    let bytes = std::fs::read(path)?;
    let meta = std::fs::metadata(path)?;
    Ok(InputHash {
        path: path.display().to_string(),
        sha256: sha256_hex(&bytes),
        len: meta.len(),
        modified_ms: modified_ms(&meta),
        taken_ms: now_ms(),
    })
}

fn has_ext(path: &Path, exts: &[&str]) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| exts.iter().any(|x| e.eq_ignore_ascii_case(x)))
}

fn collect(dir: &Path, exts: &[&str], depth: usize, out: &mut Vec<PathBuf>) -> Result<()> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if depth < MAX_DEPTH {
                collect(&path, exts, depth + 1, out)?;
            }
        } else if has_ext(&path, exts) {
            out.push(path);
            if out.len() > MAX_INPUT_FILES {
                return Err(BoardError::InvalidInput(format!(
                    "more than {MAX_INPUT_FILES} input files under {}; point the project at a narrower folder",
                    dir.display()
                )));
            }
        }
    }
    Ok(())
}

fn fingerprint_all(mut files: Vec<PathBuf>) -> Result<Vec<InputHash>> {
    files.sort();
    files.dedup();
    files.iter().map(|f| fingerprint(f)).collect()
}

fn schematic_inputs(project: &BoardProject, exts: &[&str]) -> Result<Vec<InputHash>> {
    if project.schematic_relpath.trim().is_empty() {
        return Ok(Vec::new());
    }
    let root = resolve_project_root(&project.root_path);
    let sch = schematic_path(&root, &project.schematic_relpath);
    let mut files = vec![sch.clone()];
    if let Some(dir) = sch.parent() {
        collect(dir, exts, 0, &mut files)?;
    }
    fingerprint_all(files)
}

fn board_file(project: &BoardProject) -> Option<PathBuf> {
    let rel = project.board_pcb_relpath.as_ref()?;
    let root = resolve_project_root(&project.root_path);
    Some(pcb_path(&root, rel))
}

/// Fingerprint the files a gate reads. Call this before starting the tool.
pub fn gate_inputs(project: &BoardProject, gate: GateId) -> Result<Vec<InputHash>> {
    match gate {
        GateId::ToolchainReady => Ok(Vec::new()),
        GateId::SchematicErc => schematic_inputs(project, SCHEMATIC_EXTS),
        GateId::SimulationTransient => schematic_inputs(project, SIMULATION_EXTS),
        GateId::LayoutDrc => {
            let Some(pcb) = board_file(project) else {
                return Ok(Vec::new());
            };
            let mut files = vec![pcb.clone()];
            if let Some(dir) = pcb.parent() {
                if let Ok(entries) = std::fs::read_dir(dir) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if path.is_file() && has_ext(&path, BOARD_SIDE_EXTS) {
                            files.push(path);
                        }
                    }
                }
            }
            if crate::adapters::kicad::parity_schematic(&pcb).is_some() {
                if let Some(dir) = pcb.parent() {
                    collect(dir, &["kicad_sch"], 0, &mut files)?;
                }
            }
            fingerprint_all(files)
        }
        GateId::FabricationBom => match board_file(project) {
            Some(pcb) => {
                let mut all = fingerprint_all(vec![pcb])?;
                for input in schematic_inputs(project, &["kicad_sch"])? {
                    if !all.iter().any(|i| i.path == input.path) {
                        all.push(input);
                    }
                }
                Ok(all)
            }
            None => Ok(Vec::new()),
        },
    }
}

fn file_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(path)
        .to_string()
}

/// Why a record no longer matches its inputs, or `None` when it still does.
///
/// Size and modification time are compared first. The file is hashed when one of them
/// differs, and always when it was modified within `RACY_WINDOW_MS` of the fingerprint.
/// A touched but unchanged file is not stale.
pub fn stale_reason(record: &GateRecord) -> Option<String> {
    for input in &record.inputs {
        let path = Path::new(&input.path);
        let Ok(meta) = std::fs::metadata(path) else {
            return Some(format!("{} is gone", file_name(&input.path)));
        };
        let settled = input.modified_ms.saturating_add(RACY_WINDOW_MS) < input.taken_ms;
        if settled && meta.len() == input.len && modified_ms(&meta) == input.modified_ms {
            continue;
        }
        match std::fs::read(path) {
            Ok(bytes) => {
                if sha256_hex(&bytes) != input.sha256 {
                    return Some(format!("{} changed", file_name(&input.path)));
                }
            }
            Err(_) => return Some(format!("{} cannot be read", file_name(&input.path))),
        }
    }
    None
}

/// A copy of the project in which every PASS or FAIL with changed inputs reads STALE.
/// Nothing is written back: staleness is a property of the files right now.
pub fn apply(project: &BoardProject) -> BoardProject {
    let mut out = project.clone();
    for gate in GateId::PIPELINE {
        let record = project.gate(gate);
        if !matches!(record.status, GateStatus::Pass | GateStatus::Fail) {
            continue;
        }
        if let Some(reason) = stale_reason(&record) {
            out.set_gate(
                gate,
                GateRecord {
                    status: GateStatus::Stale,
                    message: format!(
                        "stale: {reason} since the last {}; run this gate again",
                        record.status.as_str()
                    ),
                    ..record
                },
            );
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = std::result::Result<(), Box<dyn std::error::Error>>;

    fn record_for(path: &Path, status: GateStatus) -> Result<GateRecord> {
        Ok(GateRecord {
            status,
            message: "ran".into(),
            ran_at: None,
            log_path: None,
            inputs: vec![fingerprint(path)?],
        })
    }

    fn tmp(name: &str) -> std::io::Result<PathBuf> {
        let dir = std::env::temp_dir().join("boardcraft-staleness").join(name);
        std::fs::create_dir_all(&dir)?;
        Ok(dir)
    }

    #[test]
    fn sha256_matches_known_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn unchanged_file_is_not_stale() -> TestResult {
        let f = tmp("unchanged")?.join("a.kicad_sch");
        std::fs::write(&f, "(kicad_sch)")?;
        let rec = record_for(&f, GateStatus::Pass)?;
        assert_eq!(stale_reason(&rec), None);
        Ok(())
    }

    #[test]
    fn edited_file_is_stale() -> TestResult {
        let f = tmp("edited")?.join("a.kicad_sch");
        std::fs::write(&f, "(kicad_sch)")?;
        let rec = record_for(&f, GateStatus::Pass)?;
        std::fs::write(&f, "(kicad_sch (symbol))")?;
        assert_eq!(stale_reason(&rec).as_deref(), Some("a.kicad_sch changed"));
        Ok(())
    }

    #[test]
    fn same_length_edit_right_after_the_fingerprint_is_stale() -> TestResult {
        let f = tmp("samelen")?.join("a.kicad_sch");
        std::fs::write(&f, "AAAA")?;
        let mut rec = record_for(&f, GateStatus::Pass)?;
        std::fs::write(&f, "BBBB")?;
        // Worst case: the edit keeps the length and lands on the recorded timestamp.
        // The file was fresh when fingerprinted, so it must be hashed anyway.
        rec.inputs[0].modified_ms = modified_ms(&std::fs::metadata(&f)?);
        assert_eq!(stale_reason(&rec).as_deref(), Some("a.kicad_sch changed"));
        Ok(())
    }

    #[test]
    fn settled_file_with_same_size_and_time_takes_the_fast_path() -> TestResult {
        let f = tmp("settled")?.join("a.kicad_sch");
        std::fs::write(&f, "(kicad_sch)")?;
        let mut rec = record_for(&f, GateStatus::Pass)?;
        // Pretend the fingerprint was taken long after the file was last written, and
        // break the stored hash: the fast path must not look at it.
        rec.inputs[0].taken_ms = rec.inputs[0].modified_ms + 60_000;
        rec.inputs[0].sha256 = "0".repeat(64);
        assert_eq!(stale_reason(&rec), None);
        Ok(())
    }

    #[test]
    fn touched_but_identical_file_is_not_stale() -> TestResult {
        let f = tmp("touched")?.join("a.kicad_sch");
        std::fs::write(&f, "(kicad_sch)")?;
        let mut rec = record_for(&f, GateStatus::Pass)?;
        rec.inputs[0].modified_ms = rec.inputs[0].modified_ms.wrapping_add(5000);
        assert_eq!(stale_reason(&rec), None);
        Ok(())
    }

    #[test]
    fn removed_file_is_stale() -> TestResult {
        let f = tmp("removed")?.join("a.kicad_sch");
        std::fs::write(&f, "(kicad_sch)")?;
        let rec = record_for(&f, GateStatus::Pass)?;
        std::fs::remove_file(&f)?;
        assert_eq!(stale_reason(&rec).as_deref(), Some("a.kicad_sch is gone"));
        Ok(())
    }

    #[test]
    fn record_without_inputs_never_goes_stale() {
        let rec = GateRecord {
            status: GateStatus::Skipped,
            message: "waived: nothing to simulate".into(),
            ran_at: None,
            log_path: None,
            inputs: Vec::new(),
        };
        assert_eq!(stale_reason(&rec), None);
    }
}
