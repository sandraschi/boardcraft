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

/// Text for the screen with the user's home folder written as `~`.
///
/// Gate messages and tool paths contain the full home path (and so the account name).
/// The app shows them shortened, so a screenshot or a screen share does not carry it.
/// Stored records and command output keep the full paths.
pub fn shorten_home(text: &str) -> String {
    let home = std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .unwrap_or_default();
    shorten_home_with(text, &home)
}

/// [`shorten_home`] for a given home folder. Matches it written with back slashes,
/// forward slashes or JSON-escaped back slashes, with or without the `\\?\` prefix,
/// in any letter case.
pub fn shorten_home_with(text: &str, home: &str) -> String {
    let home = home.trim_end_matches(['\\', '/']);
    if home.len() < 3 {
        return text.to_string();
    }
    let escaped = home.replace('\\', "\\\\");
    let forward = home.replace('\\', "/");
    let mut out = text.to_string();
    // Longest spellings first, so the escaped form is not half-replaced by the plain one.
    for needle in [
        format!("\\\\\\\\?\\\\{escaped}"),
        format!("\\\\?\\{home}"),
        escaped,
        home.to_string(),
        forward,
    ] {
        out = replace_ignore_ascii_case(&out, &needle, "~");
    }
    out
}

fn replace_ignore_ascii_case(text: &str, needle: &str, with: &str) -> String {
    if needle.is_empty() {
        return text.to_string();
    }
    let hay = text.to_ascii_lowercase();
    let needle = needle.to_ascii_lowercase();
    let mut out = String::with_capacity(text.len());
    let mut pos = 0;
    // Lowercasing ASCII keeps byte offsets, so indices found in `hay` are valid in `text`.
    while let Some(found) = hay.get(pos..).and_then(|rest| rest.find(&needle)) {
        let start = pos + found;
        out.push_str(text.get(pos..start).unwrap_or_default());
        out.push_str(with);
        pos = start + needle.len();
    }
    out.push_str(text.get(pos..).unwrap_or_default());
    out
}

/// When set (MCP automation or `BOARDCRAFT_WRITE_ROOT`), artifact writes must stay under this tree.
pub fn resolve_write_root() -> Option<PathBuf> {
    for key in ["BOARDCRAFT_AUTOMATION_WRITE_ROOT", "BOARDCRAFT_WRITE_ROOT"] {
        if let Ok(s) = std::env::var(key) {
            let p = PathBuf::from(s);
            if p.is_dir() {
                return p.canonicalize().ok();
            }
        }
    }
    None
}

/// Fail when a write root is configured and `candidate` would fall outside it.
pub fn ensure_writable(candidate: &Path) -> Result<PathBuf> {
    let Some(root) = resolve_write_root() else {
        return Ok(candidate.to_path_buf());
    };
    ensure_under(&root, candidate)
}

/// Gerber output directory: under the automation write root when configured, else run logs.
pub fn gerber_output_dir(project_id: &str) -> PathBuf {
    if let Some(root) = resolve_write_root() {
        return root.join(project_id).join("gerbers");
    }
    crate::adapters::runs_dir_for(project_id).join("gerbers")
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

pub fn fixture_demo_pic_programmer() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/demo_pic_programmer")
}

pub fn fixture_demo_coldfire() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/demo_coldfire")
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
    fn home_folder_is_shown_as_tilde_in_every_spelling() {
        let home = r"C:\Users\ada";
        assert_eq!(
            shorten_home_with(
                r"report C:\Users\ada\AppData\Local\boardcraft\runs\x.json",
                home
            ),
            r"report ~\AppData\Local\boardcraft\runs\x.json"
        );
        // JSON-escaped, as in the toolchain panel.
        assert_eq!(
            shorten_home_with(r#""bspice": "C:\\Users\\ada\\AppData\\bspice.exe""#, home),
            r#""bspice": "~\\AppData\\bspice.exe""#
        );
        // Verbatim prefix from canonicalize, forward slashes, other letter case.
        assert_eq!(shorten_home_with(r"\\?\C:\Users\ada\proj", home), r"~\proj");
        assert_eq!(shorten_home_with("c:/users/ADA/proj", home), "~/proj");
        // Twice in one text, and text without the home folder is untouched.
        assert_eq!(
            shorten_home_with(r"C:\Users\ada\a and C:\Users\ada\b", home),
            r"~\a and ~\b"
        );
        assert_eq!(
            shorten_home_with(r"C:\Program Files\KiCad\10.0\bin", home),
            r"C:\Program Files\KiCad\10.0\bin"
        );
        // No home known: nothing is replaced (an empty needle must not match everywhere).
        assert_eq!(shorten_home_with("abc", ""), "abc");
    }

    #[test]
    fn saschirob_pdu_fixture_exists() {
        let d = fixture_saschirob_pdu();
        assert!(d.is_dir(), "missing fixture dir {:?}", d);
        assert!(d.join("saschirob-pdu.kicad_sch").is_file());
        assert!(d.join("sheets/power_arch.kicad_sch").is_file());
    }

    #[test]
    fn pic_programmer_fixture_exists() {
        let d = fixture_demo_pic_programmer();
        assert!(d.join("pic_programmer.kicad_sch").is_file());
        assert!(d.join("pic_programmer.kicad_pcb").is_file());
    }

    #[test]
    fn coldfire_fixture_exists() {
        let d = fixture_demo_coldfire();
        assert!(d.join("kit-dev-coldfire-xilinx_5213.kicad_sch").is_file());
        assert!(d.join("kit-dev-coldfire-xilinx_5213.kicad_pcb").is_file());
    }

    #[test]
    fn ensure_writable_skips_without_write_root() {
        let prev = std::env::var("BOARDCRAFT_WRITE_ROOT").ok();
        std::env::remove_var("BOARDCRAFT_WRITE_ROOT");
        std::env::remove_var("BOARDCRAFT_AUTOMATION_WRITE_ROOT");
        let target = PathBuf::from("C:\\anywhere\\file.bsc");
        assert!(ensure_writable(&target).is_ok());
        if let Some(v) = prev {
            std::env::set_var("BOARDCRAFT_WRITE_ROOT", v);
        }
    }
}
