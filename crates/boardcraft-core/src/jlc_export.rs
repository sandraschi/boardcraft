//! JLCPCB assembly export: `jlc/` beside the fabrication pack, with gerbers.zip,
//! bom_jlc.csv, cpl_jlc.csv and report.json.
//!
//! Runs only after `fabrication_bom` passed and is not stale, so the gerbers, drill files
//! and placement file it reuses belong to the current board. It writes the BOM and CPL only
//! when every board-part rule holds (`crate::jlc`); otherwise it lists every problem.
//! It records no gate: it is the assembly step on top of the fabrication pack.

use crate::adapters::{self, kicad};
use crate::jlc;
use crate::manifest::{GateId, GateStatus};
use crate::paths::{gerber_output_dir, pcb_path, resolve_project_root, schematic_path};
use crate::staleness;
use crate::store::BoardStore;
use crate::{BoardError, Result};
use serde_json::{json, Value};
use std::io::Write;
use std::path::Path;

/// Gerber and drill files only: what the JLC PCB order takes.
fn is_fab_file(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    ext == "drl" || ext == "gbr" || (ext.starts_with('g') && ext != "gbrjob" && ext.len() <= 3)
}

fn zip_gerbers(src: &Path, zip_path: &Path) -> Result<usize> {
    let file = std::fs::File::create(zip_path)?;
    let mut w = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let mut n = 0;
    let mut entries: Vec<_> = std::fs::read_dir(src)?
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();
    for path in entries
        .into_iter()
        .filter(|p| p.is_file() && is_fab_file(p))
    {
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            return Err(BoardError::InvalidInput(
                "gerber file name is not UTF-8".into(),
            ));
        };
        w.start_file(name, opts)
            .map_err(|e| BoardError::Toolchain(format!("zip start {name}: {e}")))?;
        w.write_all(&std::fs::read(&path)?)
            .map_err(|e| BoardError::Toolchain(format!("zip write {name}: {e}")))?;
        n += 1;
    }
    w.finish()
        .map_err(|e| BoardError::Toolchain(format!("zip finish failed: {e}")))?;
    Ok(n)
}

/// Build the JLC assembly files. `manifest` is an optional MakerCraft assembly TOML (rule 2).
pub fn run_jlc_export(
    store: &BoardStore,
    project_id: &str,
    manifest: Option<&str>,
) -> Result<Value> {
    let p = store.get_project(project_id)?;
    match staleness::apply(&p).gate(GateId::FabricationBom).status {
        GateStatus::Pass => {}
        GateStatus::Stale => {
            return Err(BoardError::InvalidInput(
                "fabrication_bom is stale (the board changed since); run gerbers again first"
                    .into(),
            ))
        }
        _ => {
            return Err(BoardError::InvalidInput(
                "fabrication_bom must pass before the JLC assembly export".into(),
            ))
        }
    }
    let (Some(pcb_rel), false) = (
        p.board_pcb_relpath.clone(),
        p.schematic_relpath.trim().is_empty(),
    ) else {
        return Err(BoardError::InvalidInput(
            "the JLC assembly export needs both a schematic and a PCB".into(),
        ));
    };
    let root = resolve_project_root(&p.root_path);
    let pcb = pcb_path(&root, &pcb_rel);
    let board = pcb
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("board")
        .to_string();
    let fab_dir = gerber_output_dir(project_id);
    let out = fab_dir.join("jlc");
    if out.is_dir() {
        std::fs::remove_dir_all(&out)?;
    }
    std::fs::create_dir_all(&out)?;
    let log_dir = adapters::runs_dir_for(project_id);

    let parts_csv = out.join("parts.csv");
    kicad::export_parts(
        &schematic_path(&root, &p.schematic_relpath),
        &parts_csv,
        &log_dir,
    )?;
    let parts = jlc::assembled_parts(&std::fs::read_to_string(&parts_csv)?)
        .map_err(BoardError::InvalidInput)?;
    let mut problems = jlc::check_parts(&parts);
    let manifest_checked = match manifest {
        Some(m) => {
            let text = std::fs::read_to_string(m)
                .map_err(|e| BoardError::InvalidInput(format!("manifest {m}: {e}")))?;
            problems.extend(jlc::check_manifest(&text, &board, &parts));
            Some(m.to_string())
        }
        None => None,
    };
    let position = std::fs::read_to_string(fab_dir.join("position.csv"))?;
    let cpl = jlc::jlc_cpl(&position, &parts);
    if let Err(e) = &cpl {
        problems.extend(e.iter().cloned());
    }
    if parts.is_empty() {
        problems.push("no assembled parts: order the bare board from fabrication-pack.zip".into());
    }

    let gerber_files = zip_gerbers(&fab_dir, &out.join("gerbers.zip"))?;
    let ok = problems.is_empty();
    if let (true, Ok(cpl)) = (ok, &cpl) {
        std::fs::write(out.join("bom_jlc.csv"), jlc::jlc_bom(&parts))?;
        std::fs::write(out.join("cpl_jlc.csv"), cpl)?;
    }
    let report = json!({
        "ok": ok,
        "board": board,
        "dir": out.display().to_string(),
        "gerber_files": gerber_files,
        "assembled_parts": parts.len(),
        "manifest": manifest_checked,
        "problems": problems,
        "files": if ok { json!(["gerbers.zip", "bom_jlc.csv", "cpl_jlc.csv"]) } else { json!(["gerbers.zip"]) },
        "check_in_jlc_viewer": "part rotation and polarity in the JLC placement preview before paying",
    });
    std::fs::write(
        out.join("report.json"),
        serde_json::to_string_pretty(&report)?,
    )?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_gerbers_and_drills_go_in_the_zip() {
        for (name, keep) in [
            ("b-F_Cu.gtl", true),
            ("b-Edge_Cuts.gm1", true),
            ("b-F_Cu.gbr", true),
            ("b.drl", true),
            ("b-job.gbrjob", false),
            ("position.csv", false),
            ("bom.csv", false),
            ("fabrication-pack.zip", false),
            ("JLCPCB_order_notes.txt", false),
        ] {
            assert_eq!(is_fab_file(Path::new(name)), keep, "{name}");
        }
    }
}
