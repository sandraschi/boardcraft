//! Extraction of outline, stackup, components and 3D Shell from replayed PCB documents
//! (SPEC section 6). All lengths in mil, y up.

use std::fmt;

use serde_json::Value;

use crate::path::{parse_complex, parse_single, Contour};
use crate::record::{Atom, Document, Payload};

/// Layer of board-outline primitives.
const OUTLINE_LAYER: i64 = 11;

/// Something the reader could not use; the rest of the PCB is still returned.
#[derive(Debug, Clone, PartialEq)]
pub struct Warning {
    /// Id of the record concerned, if any.
    pub record_id: Option<String>,
    pub message: String,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.record_id {
            Some(id) => write!(f, "record {id}: {}", self.message),
            None => f.write_str(&self.message),
        }
    }
}

/// Where an outline contour came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutlineSource {
    /// The `BOARD` singleton (outer contour of its complex polygon).
    Board,
    /// A `POLY` with `polyType: "BOARD_OUTLINE"`.
    Poly,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Outline {
    pub source: OutlineSource,
    pub record_id: String,
    pub contour: Contour,
}

/// One physical layer of the stackup.
#[derive(Debug, Clone, PartialEq)]
pub struct StackLayer {
    /// Layer number from the record id `["LAYER_PHYS", n]`.
    pub layer_id: i64,
    pub material: Option<String>,
    /// Thickness read as mil (see the LAYER_PHYS unit conflict in the README).
    pub thickness_mil: f64,
    pub z_index: f64,
}

/// Board side of a component.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Top,
    Bottom,
    /// Any other layer number.
    Other(i64),
}

/// A placed component with its resolved library references.
#[derive(Debug, Clone, PartialEq)]
pub struct Component {
    pub id: String,
    pub designator: Option<String>,
    pub side: Side,
    pub x: f64,
    pub y: f64,
    /// Degrees, counter-clockwise positive.
    pub angle: f64,
    pub device_uuid: Option<String>,
    pub footprint_uuid: Option<String>,
    pub footprint_title: Option<String>,
    /// `Supplier Part` (LCSC number).
    pub supplier_part: Option<String>,
    pub manufacturer_part: Option<String>,
    /// `3D Model`: `<model uuid>|<library uuid>`.
    pub model_3d: Option<String>,
    pub model_3d_title: Option<String>,
    /// `3D Model Transform`, raw comma-separated string.
    pub model_3d_transform: Option<String>,
}

/// A 3D Shell (enclosure) primitive.
#[derive(Debug, Clone, PartialEq)]
pub struct Shell {
    pub id: String,
    /// `"T&B"` (upper and lower shell) or `"DRAWER"` (push cover).
    pub shell_type: String,
    pub shell_height: f64,
    pub pcb_height: f64,
    pub thickness: f64,
    /// Outer contour of `path`; `None` if it could not be read (a warning says why).
    pub outline: Option<Contour>,
    pub bottom_height: Option<f64>,
    pub top_inner_height: Option<f64>,
    pub bottom_inner_height: Option<f64>,
    /// Push-cover direction, e.g. `X_AXIS_POSITIVE`.
    pub direction: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CounterBore {
    pub height: f64,
    pub diameter: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stiffener {
    pub top_width: f64,
    pub bottom_width: f64,
    pub height: f64,
    pub stiff_thickness: f64,
}

/// A screw boss (pillar) of the 3D Shell.
#[derive(Debug, Clone, PartialEq)]
pub struct Boss {
    pub id: String,
    pub layer_id: i64,
    pub center_x: f64,
    pub center_y: f64,
    /// `M2`..`M6`, or `None`.
    pub specification: Option<String>,
    /// Unit not stated by the sources; read as mil.
    pub depth: f64,
    pub thickness: f64,
    pub hole_diameter: f64,
    pub counter_bore: Option<CounterBore>,
    pub stiffener: Option<Stiffener>,
}

/// Everything step 1 extracts from one PCB document.
#[derive(Debug, Clone, PartialEq)]
pub struct Pcb {
    pub name: String,
    pub uuid: String,
    /// `BOARD` first if present, then outline POLYs in ticket order.
    pub outline: Vec<Outline>,
    /// Ordered by `zIndex`, top to bottom.
    pub stackup: Vec<StackLayer>,
    pub components: Vec<Component>,
    pub shells: Vec<Shell>,
    pub bosses: Vec<Boss>,
    pub warnings: Vec<Warning>,
}

impl Pcb {
    /// Sum of all stackup layer thicknesses, in mil.
    pub fn board_thickness_mil(&self) -> f64 {
        self.stackup.iter().map(|l| l.thickness_mil).sum()
    }
}

fn num(p: &Payload, key: &str) -> Option<f64> {
    p.get(key).and_then(Value::as_f64)
}

fn text(p: &Payload, key: &str) -> Option<String> {
    p.get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

struct Ctx<'a> {
    docs: &'a [Document],
    warnings: Vec<Warning>,
}

impl<'a> Ctx<'a> {
    fn warn(&mut self, id: Option<&str>, message: impl Into<String>) {
        self.warnings.push(Warning {
            record_id: id.map(str::to_string),
            message: message.into(),
        });
    }

    /// Reads required numbers, warning (and returning `None`) if any is missing.
    fn require<const N: usize>(&mut self, atom: &Atom, keys: [&str; N]) -> Option<[f64; N]> {
        let mut out = [0.0; N];
        let missing: Vec<&str> = keys
            .iter()
            .zip(out.iter_mut())
            .filter_map(|(k, slot)| match num(&atom.payload, k) {
                Some(v) => {
                    *slot = v;
                    None
                }
                None => Some(*k),
            })
            .collect();
        if missing.is_empty() {
            Some(out)
        } else {
            let msg = format!("{} skipped: missing {}", atom.kind, missing.join(", "));
            self.warn(Some(&atom.id), msg);
            None
        }
    }

    fn doc(&self, doc_type: &str, uuid: &str) -> Option<&'a Document> {
        self.docs
            .iter()
            .find(|d| d.doc_type == doc_type && d.uuid == uuid)
    }
}

fn outline(doc: &Document, ctx: &mut Ctx) -> Vec<Outline> {
    let mut out = Vec::new();
    if let Some(board) = doc.records("BOARD").into_iter().find(|a| a.id == "BOARD") {
        let parsed = board
            .payload
            .get("path")
            .ok_or_else(|| "BOARD has no path".to_string())
            .and_then(|p| parse_complex(p).map_err(|e| e.to_string()));
        match parsed {
            Ok(mut contours) if !contours.is_empty() => out.push(Outline {
                source: OutlineSource::Board,
                record_id: board.id.clone(),
                contour: contours.swap_remove(0),
            }),
            Ok(_) => ctx.warn(Some(&board.id), "BOARD path is empty"),
            Err(e) => ctx.warn(Some(&board.id), e),
        }
    }
    for poly in doc.records("POLY") {
        if text(&poly.payload, "polyType").as_deref() != Some("BOARD_OUTLINE") {
            continue;
        }
        match poly.payload.get("path").map(parse_single) {
            Some(Ok(contour)) => out.push(Outline {
                source: OutlineSource::Poly,
                record_id: poly.id.clone(),
                contour,
            }),
            Some(Err(e)) => ctx.warn(Some(&poly.id), e.to_string()),
            None => ctx.warn(Some(&poly.id), "BOARD_OUTLINE POLY has no path"),
        }
    }
    let loose = ["LINE", "ARC"]
        .iter()
        .flat_map(|k| doc.records(k))
        .filter(|a| a.payload.get("layerId").and_then(Value::as_i64) == Some(OUTLINE_LAYER))
        .count();
    if loose > 0 {
        ctx.warn(
            None,
            format!("{loose} loose LINE/ARC segment(s) on layer {OUTLINE_LAYER} (board outline) not assembled"),
        );
    }
    if out.is_empty() {
        ctx.warn(
            None,
            "no board outline found (no BOARD record, no BOARD_OUTLINE POLY)",
        );
    }
    out
}

fn stackup(doc: &Document, ctx: &mut Ctx) -> Vec<StackLayer> {
    let mut layers = Vec::new();
    for atom in doc.records("LAYER_PHYS") {
        let layer_id = serde_json::from_str::<Value>(&atom.id)
            .ok()
            .and_then(|v| v.get(1).and_then(Value::as_i64));
        let Some(layer_id) = layer_id else {
            ctx.warn(
                Some(&atom.id),
                "LAYER_PHYS id is not [\"LAYER_PHYS\", n]; skipped",
            );
            continue;
        };
        let Some([thickness_mil, z_index]) = ctx.require(atom, ["thickness", "zIndex"]) else {
            continue;
        };
        layers.push(StackLayer {
            layer_id,
            material: text(&atom.payload, "material"),
            thickness_mil,
            z_index,
        });
    }
    layers.sort_by(|a, b| a.z_index.total_cmp(&b.z_index));
    layers
}

fn components(doc: &Document, ctx: &mut Ctx) -> Vec<Component> {
    let attrs = doc.records("ATTR");
    let mut out = Vec::new();
    for atom in doc.records("COMPONENT") {
        let Some([x, y]) = ctx.require(atom, ["x", "y"]) else {
            continue;
        };
        let attr = |key: &str| {
            attrs
                .iter()
                .filter(|a| {
                    a.payload.get("parentId").and_then(Value::as_str) == Some(atom.id.as_str())
                        && a.payload.get("key").and_then(Value::as_str) == Some(key)
                })
                .filter_map(|a| text(&a.payload, "value"))
                .next_back()
        };
        let side = match atom.payload.get("layerId").and_then(Value::as_i64) {
            Some(1) => Side::Top,
            Some(2) => Side::Bottom,
            Some(n) => Side::Other(n),
            None => Side::Other(0),
        };
        let device_uuid = attr("Device").or_else(|| {
            atom.payload
                .get("attrs")
                .and_then(|a| a.get("DeviceName"))
                .and_then(Value::as_str)
                .and_then(|s| serde_json::from_str::<Value>(s).ok())
                .and_then(|v| v.get("uuid").and_then(Value::as_str).map(str::to_string))
                .filter(|s| !s.is_empty())
        });
        let footprint_uuid = attr("Footprint");
        let device_attrs = device_uuid
            .as_deref()
            .and_then(|u| ctx.doc("DEVICE", u))
            .and_then(|d| d.get("META", "META"))
            .and_then(|m| m.get("attributes"))
            .and_then(Value::as_object);
        let dev = |key: &str| device_attrs.and_then(|a| text(a, key));
        let footprint_title = footprint_uuid
            .as_deref()
            .and_then(|u| ctx.doc("FOOTPRINT", u))
            .and_then(|d| d.get("META", "META"))
            .and_then(|m| text(m, "title"));
        out.push(Component {
            id: atom.id.clone(),
            designator: attr("Designator"),
            side,
            x,
            y,
            angle: num(&atom.payload, "angle").unwrap_or(0.0),
            supplier_part: dev("Supplier Part"),
            manufacturer_part: dev("Manufacturer Part"),
            model_3d: dev("3D Model"),
            model_3d_title: dev("3D Model Title"),
            model_3d_transform: dev("3D Model Transform"),
            device_uuid,
            footprint_uuid,
            footprint_title,
        });
    }
    out
}

fn shells(doc: &Document, ctx: &mut Ctx) -> Vec<Shell> {
    let mut out = Vec::new();
    for atom in doc.records("SHELL") {
        let Some([shell_height, pcb_height, thickness]) =
            ctx.require(atom, ["shellHeight", "pcbHeight", "thickness"])
        else {
            continue;
        };
        let outline = match atom.payload.get("path").map(parse_complex) {
            Some(Ok(mut cs)) => Some(cs.swap_remove(0)),
            Some(Err(e)) => {
                ctx.warn(Some(&atom.id), e.to_string());
                None
            }
            None => {
                ctx.warn(Some(&atom.id), "SHELL has no path");
                None
            }
        };
        let p = &atom.payload;
        out.push(Shell {
            id: atom.id.clone(),
            shell_type: text(p, "shellType").unwrap_or_default(),
            shell_height,
            pcb_height,
            thickness,
            outline,
            bottom_height: num(p, "bottomHeight"),
            top_inner_height: num(p, "topInnerHeight"),
            bottom_inner_height: num(p, "bottomInnerHeight"),
            direction: text(p, "direction"),
        });
    }
    out
}

fn bosses(doc: &Document, ctx: &mut Ctx) -> Vec<Boss> {
    let mut out = Vec::new();
    for atom in doc.records("BOSS") {
        let keys = ["centerX", "centerY", "depth", "thickness", "holeDiameter"];
        let Some([center_x, center_y, depth, thickness, hole_diameter]) = ctx.require(atom, keys)
        else {
            continue;
        };
        let p = &atom.payload;
        let obj = |key: &str| p.get(key).and_then(Value::as_object);
        let counter_bore = obj("counterBore").and_then(|o| {
            Some(CounterBore {
                height: num(o, "height")?,
                diameter: num(o, "diameter")?,
            })
        });
        let stiffener = obj("stiffener").and_then(|o| {
            Some(Stiffener {
                top_width: num(o, "topWidth")?,
                bottom_width: num(o, "bottomWidth")?,
                height: num(o, "height")?,
                stiff_thickness: num(o, "stiffThickness")?,
            })
        });
        out.push(Boss {
            id: atom.id.clone(),
            layer_id: p.get("layerId").and_then(Value::as_i64).unwrap_or(0),
            center_x,
            center_y,
            specification: text(p, "specification"),
            depth,
            thickness,
            hole_diameter,
            counter_bore,
            stiffener,
        });
    }
    out
}

/// Extracts every live PCB document of one file. `name` is the PCB name (the file stem).
/// `docs` must be all documents of that file, so components can resolve their DEVICE and
/// FOOTPRINT documents.
pub fn extract_pcbs(docs: &[Document], name: &str) -> Vec<Pcb> {
    docs.iter()
        .filter(|d| d.doc_type == "PCB")
        .map(|doc| {
            let mut ctx = Ctx {
                docs,
                warnings: Vec::new(),
            };
            let outline = outline(doc, &mut ctx);
            let stackup = stackup(doc, &mut ctx);
            let components = components(doc, &mut ctx);
            let shells = shells(doc, &mut ctx);
            let bosses = bosses(doc, &mut ctx);
            Pcb {
                name: name.to_string(),
                uuid: doc.uuid.clone(),
                outline,
                stackup,
                components,
                shells,
                bosses,
                warnings: ctx.warnings,
            }
        })
        .collect()
}
