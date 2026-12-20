//! Schematic and board-layer pictures for the desk.
//!
//! KiCad writes SVG. This module rasterizes those files to PNG so the window can show
//! the drawing and the copper, not only a path.

use crate::adapters::{self, kicad};
use crate::{BoardError, Result};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Layers the Board page can plot. Front copper is first so traces are the default view.
pub const BOARD_LAYERS: &[(&str, &str)] = &[
    ("F.Cu", "Front copper"),
    ("B.Cu", "Back copper"),
    ("F.SilkS", "Front silkscreen"),
    ("B.SilkS", "Back silkscreen"),
    ("F.Mask", "Front solder mask"),
    ("B.Mask", "Back solder mask"),
    ("Edge.Cuts", "Board outline"),
    ("F.Fab", "Front fabrication"),
    ("B.Fab", "Back fabrication"),
];

#[derive(Debug, Clone)]
pub struct PlotSheet {
    pub label: String,
    pub png: PathBuf,
    pub bytes: u64,
}

pub fn schematic_plot_dir(project_id: &str) -> PathBuf {
    adapters::runs_dir_for(project_id).join("schematic-plot")
}

pub fn board_layer_png(project_id: &str, layer: &str) -> PathBuf {
    adapters::runs_dir_for(project_id)
        .join("board-plot")
        .join(format!("{}.png", layer_file_stem(layer)))
}

/// Export every schematic sheet and rasterize it. Cached until a schematic file is newer.
pub fn refresh_schematic_plots(schematic: &Path, project_id: &str) -> Result<Vec<PlotSheet>> {
    if kicad::resolve_cli_path().is_none() {
        return Err(BoardError::Toolchain(
            "kicad-cli not found, so the schematic cannot be drawn".into(),
        ));
    }
    let dir = schematic_plot_dir(project_id);
    let svg_dir = dir.join("svg");
    std::fs::create_dir_all(&dir)?;
    let log_dir = adapters::runs_dir_for(project_id);
    let stale = schematic_sources_newer_than(schematic, &dir);
    if stale || png_sheets_in(&dir)?.is_empty() {
        let svgs = kicad::export_sch_svg(schematic, &svg_dir, &log_dir)?;
        clear_png_files(&dir)?;
        for svg in svgs {
            let stem = svg.file_stem().and_then(|s| s.to_str()).ok_or_else(|| {
                BoardError::InvalidInput("schematic SVG name is not UTF-8".into())
            })?;
            let png = dir.join(format!("{stem}.png"));
            rasterize_svg_to_png(&svg, &png)?;
        }
    }
    let mut sheets = png_sheets_in(&dir)?;
    if sheets.is_empty() {
        return Err(BoardError::Toolchain(
            "schematic plot produced no pictures".into(),
        ));
    }
    sheets.sort_by(|a, b| b.bytes.cmp(&a.bytes).then(a.label.cmp(&b.label)));
    Ok(sheets)
}

/// Export one board layer (plus the outline) and rasterize it.
pub fn refresh_board_layer_plot(pcb: &Path, project_id: &str, layer: &str) -> Result<PathBuf> {
    if !BOARD_LAYERS.iter().any(|(id, _)| *id == layer) {
        return Err(BoardError::InvalidInput(format!(
            "unknown board layer {layer}"
        )));
    }
    if kicad::resolve_cli_path().is_none() {
        return Err(BoardError::Toolchain(
            "kicad-cli not found, so the board layer cannot be drawn".into(),
        ));
    }
    let png = board_layer_png(project_id, layer);
    let svg = png.with_extension("svg");
    let log_dir = adapters::runs_dir_for(project_id);
    std::fs::create_dir_all(png.parent().unwrap_or(Path::new(".")))?;
    if !png.is_file() || source_newer_than(pcb, &png) {
        let layers = if layer == "Edge.Cuts" {
            "Edge.Cuts".to_string()
        } else {
            format!("{layer},Edge.Cuts")
        };
        kicad::export_pcb_layer_svg(pcb, &layers, &svg, &log_dir)?;
        rasterize_svg_to_png(&svg, &png)?;
    }
    if !png.is_file() {
        return Err(BoardError::Toolchain(format!(
            "board layer plot missing: {}",
            png.display()
        )));
    }
    Ok(png)
}

pub fn rasterize_svg_to_png(svg: &Path, png: &Path) -> Result<()> {
    let svg_data = std::fs::read(svg)?;
    let opt = resvg::usvg::Options {
        resources_dir: svg.parent().map(Path::to_path_buf),
        ..resvg::usvg::Options::default()
    };
    let font_resolver = resvg::usvg::FontdbResolver::system();
    let resolvers = resvg::usvg::Resolvers {
        font: &font_resolver,
        ..resvg::usvg::Resolvers::default()
    };
    let tree = resvg::usvg::Tree::from_data(&svg_data, &opt, &resolvers)
        .map_err(|e| BoardError::InvalidInput(format!("SVG parse failed: {e}")))?;
    let size = tree.size();
    let long = size.width().max(size.height()).max(1.0);
    // Draw large enough that a cropped schematic still has readable wires.
    let mut scale = 2400.0 / long;
    if long * scale > 3200.0 {
        scale = 3200.0 / long;
    }
    let width = (size.width() * scale).ceil().max(1.0) as u32;
    let height = (size.height() * scale).ceil().max(1.0) as u32;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height).ok_or_else(|| {
        BoardError::InvalidInput(format!("SVG pixmap size {width}x{height} was rejected"))
    })?;
    let transform = resvg::tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    let pixmap = crop_pixmap_to_ink(&pixmap).unwrap_or(pixmap);
    if let Some(parent) = png.parent() {
        std::fs::create_dir_all(parent)?;
    }
    pixmap
        .save_png(png)
        .map_err(|e| BoardError::InvalidInput(format!("PNG write failed: {e}")))?;
    Ok(())
}

/// KiCad schematic plots sit on a full A4 sheet. Crop the empty paper so the circuit
/// fills the window. A board plot that already fills the page is left as it is.
fn crop_pixmap_to_ink(pixmap: &resvg::tiny_skia::Pixmap) -> Option<resvg::tiny_skia::Pixmap> {
    let width = pixmap.width();
    let height = pixmap.height();
    if width < 8 || height < 8 {
        return None;
    }
    let bg = paper_color(pixmap)?;
    let mut min_x = width;
    let mut min_y = height;
    let mut max_x = 0;
    let mut max_y = 0;
    let mut ink = 0_u32;
    // KiCad board plots draw a pale frame on the page edge. Ignore that rim so the
    // crop follows the copper, not the frame.
    let margin = 8;
    for y in margin..height.saturating_sub(margin) {
        for x in margin..width.saturating_sub(margin) {
            let px = pixmap.pixel(x, y)?;
            if pixel_is_ink(px, bg) {
                ink += 1;
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }
    if ink < 20 || min_x > max_x || min_y > max_y {
        return None;
    }
    let pad = 16;
    let x0 = min_x.saturating_sub(pad);
    let y0 = min_y.saturating_sub(pad);
    let x1 = (max_x + pad + 1).min(width);
    let y1 = (max_y + pad + 1).min(height);
    let crop_w = x1.saturating_sub(x0);
    let crop_h = y1.saturating_sub(y0);
    if crop_w < 8 || crop_h < 8 {
        return None;
    }
    if crop_w * 10 > width * 9 && crop_h * 10 > height * 9 {
        return None;
    }
    let x = i32::try_from(x0).ok()?;
    let y = i32::try_from(y0).ok()?;
    let rect = resvg::tiny_skia::IntRect::from_xywh(x, y, crop_w, crop_h)?;
    pixmap.clone_rect(rect)
}

fn paper_color(pixmap: &resvg::tiny_skia::Pixmap) -> Option<[u8; 4]> {
    let width = pixmap.width();
    let height = pixmap.height();
    let mut counts: std::collections::HashMap<(u8, u8, u8, u8), u32> =
        std::collections::HashMap::new();
    let step_x = (width / 40).max(1);
    let step_y = (height / 40).max(1);
    let mut y = 0;
    while y < height {
        let mut x = 0;
        while x < width {
            if let Some(px) = pixmap.pixel(x, y) {
                let key = if px.alpha() < 16 {
                    (0, 0, 0, 0)
                } else {
                    (px.red(), px.green(), px.blue(), 255)
                };
                *counts.entry(key).or_insert(0) += 1;
            }
            x = x.saturating_add(step_x);
        }
        y = y.saturating_add(step_y);
    }
    let ((r, g, b, a), _) = counts.into_iter().max_by_key(|(_, n)| *n)?;
    Some([r, g, b, a])
}

fn pixel_is_ink(px: resvg::tiny_skia::PremultipliedColorU8, bg: [u8; 4]) -> bool {
    if px.alpha() < 16 {
        return false;
    }
    if bg[3] < 16 {
        return true;
    }
    pixel_diff([px.red(), px.green(), px.blue(), px.alpha()], bg) > 18
}

fn pixel_diff(a: [u8; 4], b: [u8; 4]) -> u8 {
    a[0].abs_diff(b[0])
        .max(a[1].abs_diff(b[1]))
        .max(a[2].abs_diff(b[2]))
}

fn png_sheets_in(dir: &Path) -> Result<Vec<PlotSheet>> {
    let mut sheets = Vec::new();
    if !dir.is_dir() {
        return Ok(sheets);
    }
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if !path.is_file() {
            continue;
        }
        let is_png = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("png"));
        if !is_png {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("sheet")
            .to_string();
        let bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        sheets.push(PlotSheet {
            label: sheet_label(&stem),
            png: path,
            bytes,
        });
    }
    Ok(sheets)
}

fn sheet_label(stem: &str) -> String {
    if stem.ends_with("power_arch") {
        return "Power architecture".into();
    }
    if stem.ends_with("estop_safety") {
        return "E-stop and safety relay".into();
    }
    if stem.ends_with("servo_bus_12v") {
        return "12 V servo buses".into();
    }
    if stem.ends_with("logic_5v") {
        return "5.1 V logic and sensors".into();
    }
    if stem == "saschirob-pdu" {
        return "Overview".into();
    }
    stem.replace('_', " ")
}

fn layer_file_stem(layer: &str) -> String {
    layer.replace('.', "_")
}

fn clear_png_files(dir: &Path) -> Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("png"))
        {
            std::fs::remove_file(path)?;
        }
    }
    Ok(())
}

fn schematic_sources_newer_than(schematic: &Path, cache_dir: &Path) -> bool {
    let Some(cache_time) = oldest_png_time(cache_dir) else {
        return true;
    };
    schematic_tree_newer_than(schematic, cache_time)
}

fn schematic_tree_newer_than(schematic: &Path, cache_time: SystemTime) -> bool {
    if file_newer_than(schematic, cache_time) {
        return true;
    }
    let Some(parent) = schematic.parent() else {
        return false;
    };
    dir_schematics_newer_than(parent, cache_time)
        || dir_schematics_newer_than(&parent.join("sheets"), cache_time)
}

fn dir_schematics_newer_than(dir: &Path, cache_time: SystemTime) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let is_sch = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("kicad_sch"));
        if is_sch && file_newer_than(&path, cache_time) {
            return true;
        }
    }
    false
}

fn oldest_png_time(dir: &Path) -> Option<SystemTime> {
    let mut oldest: Option<SystemTime> = None;
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        let is_png = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("png"));
        if !is_png {
            continue;
        }
        let modified = std::fs::metadata(&path).ok()?.modified().ok()?;
        oldest = Some(match oldest {
            Some(prev) if prev <= modified => prev,
            _ => modified,
        });
    }
    oldest
}

fn file_newer_than(path: &Path, cache_time: SystemTime) -> bool {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .map(|t| t > cache_time)
        .unwrap_or(true)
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
    fn rasterize_tiny_svg_writes_png() -> TestResult {
        let dir = std::env::temp_dir().join("boardcraft-plot-svg");
        std::fs::create_dir_all(&dir)?;
        let svg = dir.join("dot.svg");
        let png = dir.join("dot.png");
        std::fs::write(
            &svg,
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10"><rect width="20" height="10" fill="#c83434"/></svg>"##,
        )?;
        rasterize_svg_to_png(&svg, &png)?;
        let meta = std::fs::metadata(&png)?;
        assert!(meta.len() > 40);
        Ok(())
    }

    #[test]
    fn rectifier_svg_crop_drops_empty_paper() -> TestResult {
        let svg = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tmp/plot-probe/sch-rect/rectifier.svg");
        if !svg.is_file() {
            eprintln!("NOT RUN: rectifier_svg_crop_drops_empty_paper (probe SVG missing)");
            return Ok(());
        }
        let dir = std::env::temp_dir().join("boardcraft-plot-crop");
        std::fs::create_dir_all(&dir)?;
        let png = dir.join("rectifier-crop.png");
        rasterize_svg_to_png(&svg, &png)?;
        let bytes = std::fs::read(&png)?;
        let width = u32::from_be_bytes(bytes[16..20].try_into()?);
        let height = u32::from_be_bytes(bytes[20..24].try_into()?);
        assert!(
            width < 1600 && height < 700,
            "schematic crop stayed too large: {width}x{height}"
        );
        Ok(())
    }

    #[test]
    fn saschirob_front_copper_plot_has_traces() -> TestResult {
        if kicad::resolve_cli_path().is_none() {
            eprintln!("NOT RUN: saschirob_front_copper_plot_has_traces (kicad-cli not found)");
            return Ok(());
        }
        let pcb = fixture("saschirob_pdu/saschirob-pdu.kicad_pcb");
        let png = refresh_board_layer_plot(&pcb, "plot-test-saschirob", "F.Cu")?;
        let meta = std::fs::metadata(&png)?;
        assert!(meta.len() > 800, "copper plot too small: {}", meta.len());
        let bytes = std::fs::read(&png)?;
        let width = u32::from_be_bytes(bytes[16..20].try_into()?);
        let height = u32::from_be_bytes(bytes[20..24].try_into()?);
        assert!(
            width < 2000 && height < 1400,
            "copper plot stayed too large: {width}x{height}"
        );
        Ok(())
    }

    #[test]
    fn rectifier_schematic_plot_is_drawn() -> TestResult {
        if kicad::resolve_cli_path().is_none() {
            eprintln!("NOT RUN: rectifier_schematic_plot_is_drawn (kicad-cli not found)");
            return Ok(());
        }
        let sch = fixture("demo_rectifier/rectifier.kicad_sch");
        let sheets = refresh_schematic_plots(&sch, "plot-test-rectifier")?;
        assert!(!sheets.is_empty());
        let meta = std::fs::metadata(&sheets[0].png)?;
        assert!(
            meta.len() > 2000,
            "schematic plot too small: {}",
            meta.len()
        );
        Ok(())
    }
}
