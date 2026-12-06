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

/// Given a `.kicad_pro` file, a `.kicad_pcb` file (board saved without a project), or a
/// directory containing exactly one `.kicad_pro`, return the project dir and the schematic /
/// PCB paths relative to it.
///
/// The schematic path is empty for a PCB-only project (ERC and simulation are then skipped).
/// A project with neither a root schematic nor a board is refused.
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
    if pro_path
        .extension()
        .is_none_or(|e| e != "kicad_pro" && e != "kicad_pcb")
    {
        return Err(BoardError::InvalidInput(
            "path must be a .kicad_pro file, a .kicad_pcb file, or a directory containing one .kicad_pro".into(),
        ));
    }
    if !pro_path.is_file() {
        return Err(BoardError::InvalidInput(format!(
            "{} does not exist",
            pro_path.display()
        )));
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
    let pcb_name = format!("{stem}.kicad_pcb");
    let has_sch = project_dir.join(&sch_name).is_file();
    let has_pcb = project_dir.join(&pcb_name).is_file();
    if !has_sch && !has_pcb {
        return Err(BoardError::InvalidInput(format!(
            "neither {sch_name} nor {pcb_name} exists beside the project file"
        )));
    }
    Ok((
        project_dir,
        if has_sch { sch_name } else { String::new() },
        has_pcb.then_some(pcb_name),
    ))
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
    use crate::paths::{fixture_demo_rectifier, fixture_saschirob_pdu};

    type TestResult = std::result::Result<(), Box<dyn std::error::Error>>;

    fn tmp(name: &str) -> std::io::Result<PathBuf> {
        let dir = std::env::temp_dir().join("boardcraft-import").join(name);
        if dir.exists() {
            std::fs::remove_dir_all(&dir)?;
        }
        std::fs::create_dir_all(&dir)?;
        Ok(dir)
    }

    #[test]
    fn discover_rectifier_fixture() -> TestResult {
        let dir = fixture_demo_rectifier();
        let (root, sch, pcb) = discover_layout(&dir.join("rectifier.kicad_pro"))?;
        assert_eq!(root, dir);
        assert_eq!(sch, "rectifier.kicad_sch");
        assert_eq!(pcb, None);
        Ok(())
    }

    #[test]
    fn discover_finds_schematic_and_board() -> TestResult {
        let (_, sch, pcb) = discover_layout(&fixture_saschirob_pdu())?;
        assert_eq!(sch, "saschirob-pdu.kicad_sch");
        assert_eq!(pcb.as_deref(), Some("saschirob-pdu.kicad_pcb"));
        Ok(())
    }

    #[test]
    fn pcb_only_project_is_accepted() -> TestResult {
        let dir = tmp("pcb-only")?;
        std::fs::write(dir.join("amp.kicad_pro"), "{}")?;
        std::fs::write(dir.join("amp.kicad_pcb"), "(kicad_pcb)")?;
        let (_, sch, pcb) = discover_layout(&dir.join("amp.kicad_pro"))?;
        assert_eq!(sch, "");
        assert_eq!(pcb.as_deref(), Some("amp.kicad_pcb"));
        Ok(())
    }

    #[test]
    fn bare_board_file_is_accepted() -> TestResult {
        let dir = tmp("bare-board")?;
        std::fs::write(dir.join("amp.kicad_pcb"), "(kicad_pcb)")?;
        let (root, sch, pcb) = discover_layout(&dir.join("amp.kicad_pcb"))?;
        assert_eq!(root, dir);
        assert_eq!(sch, "");
        assert_eq!(pcb.as_deref(), Some("amp.kicad_pcb"));
        Ok(())
    }

    #[test]
    fn project_file_with_nothing_beside_it_is_refused() -> TestResult {
        let dir = tmp("empty-project")?;
        std::fs::write(dir.join("amp.kicad_pro"), "{}")?;
        assert!(discover_layout(&dir.join("amp.kicad_pro")).is_err());
        Ok(())
    }

    #[test]
    fn rejects_bad_project_id() {
        assert!(validate_project_id("My-Board").is_err());
        assert!(validate_project_id("").is_err());
        assert!(validate_project_id("-lead").is_err());
        assert!(validate_project_id("ok-id_1").is_ok());
    }

    #[test]
    fn import_under_read_root() -> TestResult {
        let read = fixture_demo_rectifier();
        let pro = read.join("rectifier.kicad_pro");
        let p = build_project(&read, &pro, "user-rect-01", Some("Rectifier import".into()))?;
        assert_eq!(p.schematic_relpath, "rectifier.kicad_sch");
        assert!(!p.is_demo);
        assert!(p.root_path.ends_with("demo_rectifier"));
        Ok(())
    }

    #[test]
    fn project_outside_the_read_root_is_refused() {
        let read = fixture_demo_rectifier();
        let pro = fixture_saschirob_pdu().join("saschirob-pdu.kicad_pro");
        assert!(build_project(&read, &pro, "escape-01", None).is_err());
    }
}
