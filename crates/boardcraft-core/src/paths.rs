use crate::{BoardError, Result};
use std::path::{Path, PathBuf};

/// Resolve a project root that may be relative to the boardcraft repo or absolute.
pub fn resolve_project_root(root_path: &str) -> PathBuf {
    let p = Path::new(root_path);
    if p.is_absolute() {
        return p.to_path_buf();
    }
    if root_path == "fleet:saschirob-pdu" || root_path == "electronics/saschirob-pdu" {
        if let Ok(repo) = std::env::var("BOARDCRAFT_REPO_ROOT") {
            let pdu = PathBuf::from(&repo).join("electronics/saschirob-pdu");
            if pdu.is_dir() {
                return pdu;
            }
        }
        if let Ok(manifest) = std::env::var("CARGO_MANIFEST_DIR") {
            let pdu = PathBuf::from(manifest).join("../../electronics/saschirob-pdu");
            if pdu.is_dir() {
                return pdu;
            }
        }
    }
    if let Ok(repo) = std::env::var("BOARDCRAFT_REPO_ROOT") {
        return PathBuf::from(repo).join(p);
    }
    if let Ok(cwd) = std::env::current_dir() {
        if cwd.join(p).is_dir() {
            return cwd.join(p);
        }
        let parent = cwd.join("..").join(p);
        if parent.is_dir() {
            return parent;
        }
    }
    if let Ok(manifest) = std::env::var("CARGO_MANIFEST_DIR") {
        let from_crate = PathBuf::from(manifest).join("../..").join(p);
        if from_crate.is_dir() {
            return from_crate;
        }
    }
    p.to_path_buf()
}

pub fn schematic_path(project_root: &Path, relpath: &str) -> PathBuf {
    project_root.join(relpath)
}

pub fn pcb_path(project_root: &Path, relpath: &str) -> PathBuf {
    project_root.join(relpath)
}

pub fn ensure_under(root: &Path, candidate: &Path) -> Result<PathBuf> {
    let canon_root = root
        .canonicalize()
        .map_err(|e| BoardError::InvalidInput(format!("automation root invalid: {e}")))?;
    let full = if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        canon_root.join(candidate)
    };
    let canon = full
        .canonicalize()
        .map_err(|e| BoardError::InvalidInput(format!("path not found: {e}")))?;
    if !canon.starts_with(&canon_root) {
        return Err(BoardError::InvalidInput(
            "path escapes automation read root".into(),
        ));
    }
    Ok(canon)
}

pub fn fixture_demo_hv_divider() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/demo_hv_divider")
}

pub fn fixture_demo_rectifier() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/demo_rectifier")
}

pub fn fixture_demo_microwave_pcb() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/demo_microwave_pcb")
}

pub fn fixture_saschirob_pdu() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/saschirob_pdu")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_dir_exists() {
        let d = fixture_demo_rectifier();
        assert!(d.is_dir(), "missing fixture dir {:?}", d);
        assert!(d.join("rectifier.kicad_sch").is_file());
    }

    #[test]
    fn microwave_pcb_fixture_exists() {
        let d = fixture_demo_microwave_pcb();
        assert!(d.join("microwave.kicad_pcb").is_file());
    }

    #[test]
    fn saschirob_pdu_fixture_exists() {
        let d = fixture_saschirob_pdu();
        assert!(d.is_dir(), "missing fixture dir {:?}", d);
        assert!(d.join("saschirob-pdu.kicad_sch").is_file());
        assert!(d.join("sheets/power_arch.kicad_sch").is_file());
    }
}
