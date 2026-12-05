//! Lightweight KiCad `.kicad_pcb` hints and CAD preview export for the Board viewport.

use crate::adapters::{self, kicad};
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
        glb: dir.join("preview.glb"),
        step: dir.join("preview.step"),
    }
}

/// Regenerate GLB (and best-effort STEP) when KiCad is available and the PCB is newer than the cache.
pub fn refresh_kicad_preview(pcb: &Path, project_id: &str) -> Result<PcbPreviewPaths> {
    let paths = preview_paths(project_id);
    let log_dir = adapters::runs_dir_for(project_id);
    std::fs::create_dir_all(&log_dir)?;
    if kicad::resolve_cli_path().is_none() {
        return Ok(paths);
    }
    let regen = !paths.glb.is_file() || source_newer_than(pcb, &paths.glb);
    if regen {
        let _ = kicad::export_glb(pcb, &paths.glb, &log_dir)?;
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

#[derive(Debug, Clone, Copy, Default)]
pub struct BoardExtents {
    pub width_mm: f32,
    pub height_mm: f32,
    pub thickness_mm: f32,
}

/// Read board thickness and Edge.Cuts bounding box when present.
pub fn board_extents_from_pcb(path: &Path) -> Option<BoardExtents> {
    let text = std::fs::read_to_string(path).ok()?;
    let thickness_mm = parse_thickness_mm(&text).unwrap_or(1.6);
    let (w, h) = edge_cuts_bbox_mm(&text).unwrap_or((80.0, 50.0));
    Some(BoardExtents {
        width_mm: w,
        height_mm: h,
        thickness_mm,
    })
}

fn parse_thickness_mm(text: &str) -> Option<f32> {
    for line in text.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("(thickness ") {
            let num = rest.trim_end_matches(')');
            return num.parse().ok();
        }
    }
    None
}

fn edge_cuts_bbox_mm(text: &str) -> Option<(f32, f32)> {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let mut found = false;
    let mut i = 0usize;
    let bytes = text.as_bytes();
    while i < bytes.len() {
        let Some(rel) = text[i..].find("(gr_line") else {
            break;
        };
        let start = i + rel;
        let end = text[start..]
            .find("\n\t)")
            .map(|o| start + o)
            .unwrap_or(text.len());
        let block = &text[start..end];
        if block.contains("Edge.Cuts") {
            for line in block.lines() {
                let t = line.trim();
                if let Some(xy) = t
                    .strip_prefix("(start ")
                    .or_else(|| t.strip_prefix("(end "))
                {
                    if let Some((x, y)) = parse_xy(xy) {
                        found = true;
                        min_x = min_x.min(x);
                        min_y = min_y.min(y);
                        max_x = max_x.max(x);
                        max_y = max_y.max(y);
                    }
                }
            }
        }
        i = start.saturating_add(7);
    }
    if !found {
        return None;
    }
    let w = (max_x - min_x) as f32;
    let h = (max_y - min_y) as f32;
    if w > 1.0 && h > 1.0 {
        Some((w, h))
    } else {
        None
    }
}

fn parse_xy(rest: &str) -> Option<(f64, f64)> {
    let rest = rest.trim_end_matches(')');
    let mut parts = rest.split_whitespace();
    let x: f64 = parts.next()?.parse().ok()?;
    let y: f64 = parts.next()?.parse().ok()?;
    Some((x, y))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn microwave_fixture_has_real_outline() {
        let pcb = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/demo_microwave_pcb/microwave.kicad_pcb");
        let Some(ext) = board_extents_from_pcb(&pcb) else {
            return;
        };
        assert!(ext.width_mm > 200.0);
        assert!(ext.height_mm > 100.0);
        assert!((ext.thickness_mm - 1.6).abs() < 0.01);
    }
}
