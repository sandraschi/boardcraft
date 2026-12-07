//! Board size hints and the KiCad 3D preview export for the Board viewport.

use crate::adapters::{self, kicad};
use crate::pcb_parse::board_frame_from_pcb_text;
use crate::Result;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct PcbPreviewPaths {
    pub glb: PathBuf,
    pub step: PathBuf,
}

pub fn preview_paths(project_id: &str) -> PcbPreviewPaths {
    let dir = adapters::runs_dir_for(project_id);
    PcbPreviewPaths {
        // The name carries the export options: `preview.glb` (0.3.x, board body and parts
        // only) must not be reused now that copper and silkscreen are exported.
        glb: dir.join("preview-copper-silk.glb"),
        step: dir.join("preview.step"),
    }
}

/// Regenerate the GLB (and, best effort, the STEP) when KiCad is available and the PCB is
/// newer than the cached preview. Without KiCad the paths are returned and no file exists.
pub fn refresh_kicad_preview(pcb: &Path, project_id: &str) -> Result<PcbPreviewPaths> {
    let paths = preview_paths(project_id);
    let log_dir = adapters::runs_dir_for(project_id);
    std::fs::create_dir_all(&log_dir)?;
    if kicad::resolve_cli_path().is_none() {
        return Ok(paths);
    }
    let regen = !paths.glb.is_file() || source_newer_than(pcb, &paths.glb);
    if regen {
        kicad::export_glb(pcb, &paths.glb, &log_dir)?;
        // STEP is for CAD interchange only; the viewport does not need it.
        let _ = kicad::export_step(pcb, &paths.step, &log_dir);
    }
    Ok(paths)
}

fn source_newer_than(source: &Path, cached: &Path) -> bool {
    let Ok(src_m) = std::fs::metadata(source) else {
        return true;
    };
    let Ok(cache_m) = std::fs::metadata(cached) else {
        return true;
    };
    match (src_m.modified(), cache_m.modified()) {
        (Ok(a), Ok(b)) => a > b,
        _ => true,
    }
}

#[derive(Debug, Clone, Copy)]
pub struct BoardExtents {
    pub width_mm: f32,
    pub height_mm: f32,
    pub thickness_mm: f32,
}

/// Outline size and board thickness. `None` when the file cannot be read or has no
/// `Edge.Cuts` outline: no default size is invented.
pub fn board_extents_from_pcb(path: &Path) -> Option<BoardExtents> {
    let text = std::fs::read_to_string(path).ok()?;
    let frame = board_frame_from_pcb_text(&text)?;
    Some(BoardExtents {
        width_mm: frame.width_mm,
        height_mm: frame.height_mm,
        thickness_mm: frame.thickness_mm,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = std::result::Result<(), Box<dyn std::error::Error>>;

    fn fixture(rel: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures")
            .join(rel)
    }

    #[test]
    fn microwave_fixture_has_real_outline() -> TestResult {
        let ext = board_extents_from_pcb(&fixture("demo_microwave_pcb/microwave.kicad_pcb"))
            .ok_or("no extents")?;
        assert!(ext.width_mm > 200.0);
        assert!(ext.height_mm > 100.0);
        assert!((ext.thickness_mm - 1.6).abs() < 0.01);
        Ok(())
    }

    #[test]
    fn pdu_coupon_is_30_by_20() -> TestResult {
        let ext = board_extents_from_pcb(&fixture("saschirob_pdu/saschirob-pdu.kicad_pcb"))
            .ok_or("no extents")?;
        assert!((ext.width_mm - 30.0).abs() < 0.01);
        assert!((ext.height_mm - 20.0).abs() < 0.01);
        Ok(())
    }

    #[test]
    fn board_without_outline_has_no_extents() -> TestResult {
        let dir = std::env::temp_dir().join("boardcraft-preview-no-outline");
        std::fs::create_dir_all(&dir)?;
        let path = dir.join("bare.kicad_pcb");
        std::fs::write(&path, "(kicad_pcb (general (thickness 1.6)))")?;
        assert!(board_extents_from_pcb(&path).is_none());
        Ok(())
    }

    #[test]
    fn missing_file_has_no_extents() {
        assert!(board_extents_from_pcb(Path::new("no/such/board.kicad_pcb")).is_none());
    }
}
