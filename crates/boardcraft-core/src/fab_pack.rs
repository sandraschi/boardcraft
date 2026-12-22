//! Fabrication pack zip and fab-house profile stubs (JLCPCB / Aisler).

use crate::{BoardError, Result};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const JLCPCB_STUB: &str = "JLCPCB upload checklist (stub profile)\n\
- Gerbers: upload all GTL/GBL/GTS/GBS/GTO/GBO/GKO (or KiCad default names) from this folder.\n\
- Drill: include all .drl files from the same export.\n\
- BOM: for SMT assembly use jlc/bom_jlc.csv from `boardcraft-mcp jlc-export` (LCSC numbers checked).\n\
- CPL: jlc/cpl_jlc.csv from the same export; check rotation in the JLC placement preview.\n\
- Zip: use fabrication-pack.zip in this folder if the portal wants one archive.\n";

const AISLER_STUB: &str = "Aisler upload checklist (stub profile)\n\
- Upload fabrication-pack.zip or individual gerbers + drills.\n\
- BOM: bom.csv; match Aisler part matcher against Value/FPID columns.\n\
- Pick-and-place: position.csv (check rotation convention).\n\
- Board outline: confirm Edge.Cuts layer in gerbers before ordering.\n";

pub fn write_vendor_stubs(out_dir: &Path) -> Result<()> {
    std::fs::create_dir_all(out_dir)?;
    std::fs::write(out_dir.join("JLCPCB_order_notes.txt"), JLCPCB_STUB)?;
    std::fs::write(out_dir.join("Aisler_order_notes.txt"), AISLER_STUB)?;
    Ok(())
}

/// Zip every file in `out_dir` except any existing `fabrication-pack.zip`.
pub fn zip_fabrication_pack(out_dir: &Path) -> Result<PathBuf> {
    let zip_path = out_dir.join("fabrication-pack.zip");
    if zip_path.is_file() {
        std::fs::remove_file(&zip_path)?;
    }
    let file = std::fs::File::create(&zip_path)?;
    let mut writer = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for entry in std::fs::read_dir(out_dir)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name_os) = path.file_name() else {
            continue;
        };
        let Some(name) = name_os.to_str() else {
            return Err(BoardError::InvalidInput(
                "fabrication file name is not UTF-8".into(),
            ));
        };
        if name.eq_ignore_ascii_case("fabrication-pack.zip") {
            continue;
        }
        writer
            .start_file(name, options)
            .map_err(|e| BoardError::Toolchain(format!("zip start {name}: {e}")))?;
        let mut src = std::fs::File::open(&path)?;
        let mut buf = Vec::new();
        src.read_to_end(&mut buf)?;
        writer
            .write_all(&buf)
            .map_err(|e| BoardError::Toolchain(format!("zip write {name}: {e}")))?;
    }
    writer
        .finish()
        .map_err(|e| BoardError::Toolchain(format!("zip finish failed: {e}")))?;
    Ok(zip_path)
}

/// Vendor notes plus a single zip archive for upload portals.
pub fn finalize_pack(out_dir: &Path) -> Result<PathBuf> {
    write_vendor_stubs(out_dir)?;
    zip_fabrication_pack(out_dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = std::result::Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn stubs_and_zip_roundtrip() -> TestResult {
        let dir = std::env::temp_dir().join("boardcraft-fab-pack-test");
        if dir.is_dir() {
            for entry in std::fs::read_dir(&dir)?.flatten() {
                if entry.path().is_file() {
                    std::fs::remove_file(entry.path())?;
                }
            }
        } else {
            std::fs::create_dir_all(&dir)?;
        }
        std::fs::write(dir.join("demo.gtl"), b"G04 demo")?;
        let zip = finalize_pack(&dir)?;
        assert!(zip.is_file());
        assert!(dir.join("JLCPCB_order_notes.txt").is_file());
        assert!(dir.join("Aisler_order_notes.txt").is_file());
        Ok(())
    }
}
