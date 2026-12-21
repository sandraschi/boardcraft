//! Placement JSON: components, board size and 3D Shell for downstream CAD, in millimetres.
//!
//! Shape (`"format": "easyeda-format/placements"`, `"version": 1`): lengths in mm rounded to
//! 6 decimals, y up, rotation in degrees counter-clockwise, `side` = `"top"` | `"bottom"` |
//! `"layer:<n>"`. Missing references are `null`, never omitted.

use serde_json::{json, Value};

use crate::mil_to_mm;
use crate::path::Bounds;
use crate::pcb::{Boss, Component, Pcb, Shell, Side};

pub const FORMAT: &str = "easyeda-format/placements";
pub const VERSION: u32 = 1;

fn mm(mil: f64) -> f64 {
    (mil_to_mm(mil) * 1e6).round() / 1e6
}

fn opt_mm(mil: Option<f64>) -> Value {
    mil.map_or(Value::Null, |v| json!(mm(v)))
}

fn bbox(b: Option<Bounds>) -> Value {
    match b {
        None => Value::Null,
        Some(b) => json!({
            "min_x": mm(b.min_x), "min_y": mm(b.min_y),
            "max_x": mm(b.max_x), "max_y": mm(b.max_y),
            "width": mm(b.width()), "height": mm(b.height()),
        }),
    }
}

fn union(items: impl Iterator<Item = Bounds>) -> Option<Bounds> {
    items.reduce(|a, b| Bounds {
        min_x: a.min_x.min(b.min_x),
        min_y: a.min_y.min(b.min_y),
        max_x: a.max_x.max(b.max_x),
        max_y: a.max_y.max(b.max_y),
    })
}

fn side(s: Side) -> String {
    match s {
        Side::Top => "top".into(),
        Side::Bottom => "bottom".into(),
        Side::Other(n) => format!("layer:{n}"),
    }
}

fn component(c: &Component) -> Value {
    let model = c.model_3d.as_deref().map(|m| {
        let (uuid, library) = m.split_once('|').unwrap_or((m, ""));
        json!({
            "uuid": uuid,
            "library_uuid": if library.is_empty() { Value::Null } else { json!(library) },
            "title": c.model_3d_title,
            "transform": c.model_3d_transform,
        })
    });
    json!({
        "id": c.id,
        "designator": c.designator,
        "side": side(c.side),
        "x": mm(c.x),
        "y": mm(c.y),
        "rotation": c.angle,
        "lcsc": c.supplier_part,
        "mpn": c.manufacturer_part,
        "footprint": c.footprint_title,
        "device_uuid": c.device_uuid,
        "footprint_uuid": c.footprint_uuid,
        "model_3d": model,
    })
}

fn shell(s: &Shell) -> Value {
    json!({
        "id": s.id,
        "type": s.shell_type,
        "shell_height": mm(s.shell_height),
        "pcb_height": mm(s.pcb_height),
        "thickness": mm(s.thickness),
        "bottom_height": opt_mm(s.bottom_height),
        "top_inner_height": opt_mm(s.top_inner_height),
        "bottom_inner_height": opt_mm(s.bottom_inner_height),
        "direction": s.direction,
        "outline_bbox": bbox(s.outline.as_ref().map(|c| c.bounding_box())),
    })
}

fn boss(b: &Boss) -> Value {
    json!({
        "id": b.id,
        "x": mm(b.center_x),
        "y": mm(b.center_y),
        "specification": b.specification,
        "depth": mm(b.depth),
        "thickness": mm(b.thickness),
        "hole_diameter": mm(b.hole_diameter),
        "counter_bore": b.counter_bore.map(|c| json!({
            "height": mm(c.height), "diameter": mm(c.diameter),
        })),
        "stiffener": b.stiffener.map(|s| json!({
            "top_width": mm(s.top_width), "bottom_width": mm(s.bottom_width),
            "height": mm(s.height), "thickness": mm(s.stiff_thickness),
        })),
    })
}

/// Placement document for one PCB.
pub fn placements_json(pcb: &Pcb) -> Value {
    let outline = union(pcb.outline.iter().map(|o| o.contour.bounding_box()));
    let thickness = (!pcb.stackup.is_empty()).then(|| pcb.board_thickness_mil());
    json!({
        "format": FORMAT,
        "version": VERSION,
        "units": "mm",
        "axes": "x right, y up; rotation degrees counter-clockwise",
        "pcb": { "name": pcb.name, "uuid": pcb.uuid },
        "board": {
            "thickness": opt_mm(thickness),
            "outline_bbox": bbox(outline),
        },
        "components": pcb.components.iter().map(component).collect::<Vec<_>>(),
        "enclosure": {
            "shells": pcb.shells.iter().map(shell).collect::<Vec<_>>(),
            "bosses": pcb.bosses.iter().map(boss).collect::<Vec<_>>(),
        },
        "warnings": pcb.warnings.iter().map(ToString::to_string).collect::<Vec<_>>(),
    })
}
