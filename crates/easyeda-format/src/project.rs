//! Project folder reader (SPEC section 1).
//!
//! A folder project holds `<name>.eprj3` plus `sch/`, `pcb/` and `panel/`. Step 1 reads only
//! `pcb/*.epcb2`; the `.eprj3` file is used for the project name.

use std::fs;
use std::path::{Path, PathBuf};

use crate::pcb::{extract_pcbs, Pcb};
use crate::record::parse_documents;
use crate::{Error, Result};

/// A folder project with every PCB found under `pcb/`.
#[derive(Debug, Clone, PartialEq)]
pub struct Project {
    /// Stem of the `.eprj3` file, else the folder name.
    pub name: String,
    pub root: PathBuf,
    /// PCBs in file-name order.
    pub pcbs: Vec<Pcb>,
}

fn io(path: &Path) -> impl FnOnce(std::io::Error) -> Error + '_ {
    move |source| Error::Io {
        path: path.to_path_buf(),
        source,
    }
}

fn has_ext(path: &Path, ext: &str) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case(ext))
}

fn stem(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Files in `dir` with extension `ext`, sorted by name.
fn files_with_ext(dir: &Path, ext: &str) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).map_err(io(dir))? {
        let path = entry.map_err(io(dir))?.path();
        if path.is_file() && has_ext(&path, ext) {
            out.push(path);
        }
    }
    out.sort();
    Ok(out)
}

/// Parses PCB source text. `name` becomes the name of every PCB in it.
pub fn read_pcb_str(text: &str, name: &str) -> Result<Vec<Pcb>> {
    let docs = parse_documents(text)?;
    Ok(extract_pcbs(&docs, name))
}

/// Reads one `.epcb2` file; the PCB name is the file stem. Errors name the file.
pub fn read_pcb_file(path: &Path) -> Result<Vec<Pcb>> {
    let text = fs::read_to_string(path).map_err(io(path))?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    read_pcb_str(text, &stem(path)).map_err(|e| Error::File {
        path: path.to_path_buf(),
        source: Box::new(e),
    })
}

/// Reads a folder project. `path` may be the folder or its `.eprj3` file.
pub fn read_project(path: &Path) -> Result<Project> {
    let root = if has_ext(path, "eprj3") && path.is_file() {
        path.parent().unwrap_or(Path::new(".")).to_path_buf()
    } else {
        path.to_path_buf()
    };
    let index = files_with_ext(&root, "eprj3")?;
    let name = match index.first() {
        Some(file) => stem(file),
        None => root
            .canonicalize()
            .map(|p| stem(&p))
            .unwrap_or_else(|_| stem(&root)),
    };
    let pcb_dir = root.join("pcb");
    let mut pcbs = Vec::new();
    if pcb_dir.is_dir() {
        for file in files_with_ext(&pcb_dir, "epcb2")? {
            pcbs.extend(read_pcb_file(&file)?);
        }
    }
    Ok(Project { name, root, pcbs })
}
