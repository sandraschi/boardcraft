//! Register a user KiCad tree in the project store (Tier 3 open-project path).

use crate::adapters;
use crate::manifest::BoardProject;
use crate::paths::ensure_under;
use crate::{BoardError, Result};
use std::path::{Path, PathBuf};

/// Resolve the automation read root: explicit flag, then `BOARDCRAFT_AUTOMATION_READ_ROOT`, then
/// `BOARDCRAFT_REPO_ROOT` (developer dogfood).
pub fn resolve_read_root(explicit: Option<&Path>) -> Result<PathBuf> {
    if let Some(p) = explicit {
        return p
            .canonicalize()
            .map_err(|e| BoardError::InvalidInput(format!("read root invalid: {e}")));
    }
    for key in ["BOARDCRAFT_AUTOMATION_READ_ROOT", "BOARDCRAFT_REPO_ROOT"] {
        if let Ok(s) = std::env::var(key) {
            let p = PathBuf::from(s);
            if p.is_dir() {
                return p.canonicalize().map_err(|e| {
                    BoardError::InvalidInput(format!("{key} is not a directory: {e}"))
                });
            }
        }
    }
    Err(BoardError::InvalidInput(
        "set --automation-read-root or BOARDCRAFT_AUTOMATION_READ_ROOT (or BOARDCRAFT_REPO_ROOT for dev)".into(),
    ))
}

pub fn validate_project_id(id: &str) -> Result<()> {
    let ok = !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
        && id
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
    if ok {
        Ok(())
    } else {
        Err(BoardError::InvalidInput(
            "project_id must be 1-64 chars, lowercase alphanumeric with - or _, starting with letter or digit".into(),
        ))
    }
}

/// Given a `.kicad_pro` file (or a directory containing exactly one), return project dir and
/// schematic / PCB paths relative to that dir.
pub fn discover_layout(kicad_pro: &Path) -> Result<(PathBuf, String, Option<String>)> {
    let pro_path = if kicad_pro.is_dir() {
        let mut matches: Vec<PathBuf> = std::fs::read_dir(kicad_pro)
            .map_err(|e| BoardError::InvalidInput(format!("cannot read directory: {e}")))?
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "kicad_pro"))
            .collect();
        matches.sort();
        match matches.len() {
            0 => {
                return Err(BoardError::InvalidInput(
                    "directory has no .kicad_pro file".into(),
                ))
            }
            1 => matches.remove(0),
            n => {
                return Err(BoardError::InvalidInput(format!(
                    "directory has {n} .kicad_pro files; pass the file path explicitly"
                )))
            }
        }
    } else {
        kicad_pro.to_path_buf()
    };
    if pro_path.extension().is_none_or(|e| e != "kicad_pro") {
        return Err(BoardError::InvalidInput(
            "path must be a .kicad_pro file or a directory containing one".into(),
        ));
    }
    if !pro_path.is_file() {
        return Err(BoardError::InvalidInput(
            "kicad_pro file does not exist".into(),
        ));
    }
    let project_dir = pro_path
        .parent()
        .ok_or_else(|| BoardError::InvalidInput("kicad_pro has no parent".into()))?
        .to_path_buf();
    let stem = pro_path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| BoardError::InvalidInput("kicad_pro name not utf-8".into()))?;
    let sch_name = format!("{stem}.kicad_sch");
    let sch_path = project_dir.join(&sch_name);
    if !sch_path.is_file() {
        return Err(BoardError::InvalidInput(format!(
            "expected root schematic {sch_name} beside the project file"
        )));
    }
    let pcb_name = format!("{stem}.kicad_pcb");
    let pcb_rel = if project_dir.join(&pcb_name).is_file() {
        Some(pcb_name)
    } else {
        None
    };
    Ok((project_dir, sch_name, pcb_rel))
}

pub fn build_project(
    read_root: &Path,
    kicad_pro: &Path,
    project_id: &str,
    display_name: Option<String>,
) -> Result<BoardProject> {
    validate_project_id(project_id)?;
    let pro_canon = ensure_under(read_root, kicad_pro)?;
    let (project_dir, sch_rel, pcb_rel) = discover_layout(&pro_canon)?;
    let root_canon = project_dir
        .canonicalize()
        .map_err(|e| BoardError::InvalidInput(format!("project dir: {e}")))?;
    ensure_under(read_root, &root_canon)?;
    let display = display_name.unwrap_or_else(|| {
        pro_canon
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(project_id)
            .to_string()
    });
    Ok(BoardProject {
        id: project_id.to_string(),
        display_name: display,
        root_path: root_canon.display().to_string(),
        schematic_relpath: sch_rel,
        board_pcb_relpath: pcb_rel,
        spice_bsc_relpath: None,
        gerber_dir: None,
        gates: Default::default(),
        sim_limits: Vec::new(),
        sim_stop: Some("10m".into()),
        sim_import: None,
        sim_import_inputs: Vec::new(),
        toolchain: adapters::probe_toolchain()?,
        is_demo: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::fixture_demo_rectifier;

    #[test]
    fn discover_rectifier_fixture() {
        let dir = fixture_demo_rectifier();
        let pro = dir.join("rectifier.kicad_pro");
        assert!(
            matches!(
                discover_layout(&pro),
                Ok((ref root, ref sch, None)) if root == &dir && sch == "rectifier.kicad_sch"
            ),
            "discover_layout should find rectifier root sch"
        );
    }

    #[test]
    fn rejects_bad_project_id() {
        assert!(validate_project_id("My-Board").is_err());
        assert!(validate_project_id("ok-id_1").is_ok());
    }

    #[test]
    fn import_under_read_root() {
        let read = fixture_demo_rectifier();
        let pro = read.join("rectifier.kicad_pro");
        let built = build_project(&read, &pro, "user-rect-01", Some("Rectifier import".into()));
        assert!(
            built.as_ref().is_ok_and(|p| {
                p.schematic_relpath == "rectifier.kicad_sch"
                    && !p.is_demo
                    && p.root_path.ends_with("demo_rectifier")
            }),
            "build_project: {:?}",
            built.err()
        );
    }
}
