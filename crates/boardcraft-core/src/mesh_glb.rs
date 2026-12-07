//! Load a `kicad-cli pcb export glb` preview for the Board workbench.
//!
//! Checked against exports of KiCad 10.0.3:
//! - glTF is in metres with Y up. The board lies in the X/Z plane: glTF X is the board's X,
//!   glTF Z is the board's Y (down, as KiCad shows it) and glTF Y is the height.
//! - Component meshes are placed by node transforms; without them every part sits at the
//!   origin.
//!
//! The mesh is returned in millimetres in board axes (X right, Y down, Z up), with X and Y
//! measured from the centre of the mesh's bounding box. `center_mm` is that centre in board
//! coordinates, so a pad at board position `p` is at `p - center_mm` in the mesh.

use crate::{BoardError, Result};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct BoardMesh {
    /// Triangle vertices in millimetres: X right, Y down, Z up; X/Y relative to `center_mm`.
    pub triangles: Vec<[[f32; 3]; 3]>,
    pub triangle_colors: Vec<[u8; 3]>,
    /// Bounds of `triangles` (so X and Y are centred on zero).
    pub bounds_mm: MeshBounds,
    /// Centre of the mesh's X/Y bounding box in board coordinates.
    pub center_mm: [f32; 2],
}

#[derive(Debug, Clone, Copy)]
pub struct MeshBounds {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

/// Above this the mesh is thinned (every n-th triangle kept), which leaves visible holes.
/// The viewport draws into a depth buffer, so the limit can be generous: thinning is a
/// memory guard for very large boards, not something normal boards should hit.
const MAX_TRIANGLES: usize = 400_000;
const MM_PER_METRE: f32 = 1000.0;

type Mat4 = [[f32; 4]; 4];

const IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

/// `a * b` for column-major matrices (`m[column][row]`), as glTF stores them.
fn mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0f32; 4]; 4];
    for (col, out_col) in out.iter_mut().enumerate() {
        for (row, cell) in out_col.iter_mut().enumerate() {
            *cell = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}

fn transform(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * p[0] + m[1][0] * p[1] + m[2][0] * p[2] + m[3][0],
        m[0][1] * p[0] + m[1][1] * p[1] + m[2][1] * p[2] + m[3][1],
        m[0][2] * p[0] + m[1][2] * p[1] + m[2][2] * p[2] + m[3][2],
    ]
}

/// glTF metres (Y up) to board millimetres (X right, Y down, Z up).
fn to_board_mm(p: [f32; 3]) -> [f32; 3] {
    [
        p[0] * MM_PER_METRE,
        p[2] * MM_PER_METRE,
        p[1] * MM_PER_METRE,
    ]
}

type RawTriangle = ([[f32; 3]; 3], [u8; 3]);

fn collect_node(
    node: &gltf::Node<'_>,
    parent: &Mat4,
    buffers: &[gltf::buffer::Data],
    out: &mut Vec<RawTriangle>,
) {
    let world = mul(parent, &node.transform().matrix());
    if let Some(mesh) = node.mesh() {
        for primitive in mesh.primitives() {
            let reader = primitive.reader(|buf| buffers.get(buf.index()).map(|d| d.0.as_slice()));
            let positions: Vec<[f32; 3]> = reader
                .read_positions()
                .map(|iter| iter.map(|p| to_board_mm(transform(&world, p))).collect())
                .unwrap_or_default();
            let color = material_rgb(&primitive.material());
            let indices: Vec<usize> = match reader.read_indices() {
                Some(iter) => iter.into_u32().map(|i| i as usize).collect(),
                None => (0..positions.len()).collect(),
            };
            for tri in indices.as_chunks::<3>().0 {
                // A triangle that names a vertex the mesh does not have is dropped.
                if let (Some(a), Some(b), Some(c)) = (
                    positions.get(tri[0]),
                    positions.get(tri[1]),
                    positions.get(tri[2]),
                ) {
                    out.push(([*a, *b, *c], color));
                }
            }
        }
    }
    for child in node.children() {
        collect_node(&child, &world, buffers, out);
    }
}

pub fn load_board_mesh_glb(path: &Path) -> Result<BoardMesh> {
    if !path.is_file() {
        return Err(BoardError::InvalidInput(format!(
            "GLB not found: {}",
            path.display()
        )));
    }
    let (doc, buffers, _images) =
        gltf::import(path).map_err(|e| BoardError::InvalidInput(format!("glb import: {e}")))?;
    let mut raw: Vec<RawTriangle> = Vec::new();
    for scene in doc.scenes() {
        for node in scene.nodes() {
            collect_node(&node, &IDENTITY, &buffers, &mut raw);
        }
    }
    if raw.is_empty() {
        return Err(BoardError::InvalidInput(
            "GLB contained no renderable triangles".into(),
        ));
    }
    // Bounds come from every triangle, so thinning below cannot shrink the board.
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for (tri, _) in &raw {
        for v in tri {
            for (axis, &coord) in v.iter().enumerate() {
                min[axis] = min[axis].min(coord);
                max[axis] = max[axis].max(coord);
            }
        }
    }
    let center_mm = [(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5];
    let step = raw.len().div_ceil(MAX_TRIANGLES).max(1);
    let mut triangles = Vec::new();
    let mut triangle_colors = Vec::new();
    for (i, (mut tri, col)) in raw.into_iter().enumerate() {
        if i % step != 0 {
            continue;
        }
        for v in &mut tri {
            v[0] -= center_mm[0];
            v[1] -= center_mm[1];
        }
        triangles.push(tri);
        triangle_colors.push(col);
    }
    Ok(BoardMesh {
        triangles,
        triangle_colors,
        bounds_mm: MeshBounds {
            min: [min[0] - center_mm[0], min[1] - center_mm[1], min[2]],
            max: [max[0] - center_mm[0], max[1] - center_mm[1], max[2]],
        },
        center_mm,
    })
}

fn material_rgb(material: &gltf::Material<'_>) -> [u8; 3] {
    let base = material.pbr_metallic_roughness().base_color_factor();
    [
        (base[0].clamp(0.0, 1.0) * 255.0) as u8,
        (base[1].clamp(0.0, 1.0) * 255.0) as u8,
        (base[2].clamp(0.0, 1.0) * 255.0) as u8,
    ]
}

#[derive(Debug, Clone)]
pub struct ProbeCursor {
    pub probe: String,
    pub value: f64,
    pub unit: String,
}

/// The first limit's probe when the transient has that exact signal, else the first series.
pub fn probe_cursor_at(
    plot: &crate::viz::TranPlot,
    limits: &[crate::manifest::SimLimit],
    scrub: f32,
) -> Option<ProbeCursor> {
    let preferred = limits.first().map(|l| l.probe.as_str());
    let samples = crate::viz::sample_tran_at(plot, f64::from(scrub));
    if let Some(name) = preferred {
        if let Some((n, v, u)) = samples
            .iter()
            .find(|(n, _, _)| n.eq_ignore_ascii_case(name))
        {
            return Some(ProbeCursor {
                probe: n.clone(),
                value: *v,
                unit: u.clone(),
            });
        }
    }
    samples.first().map(|(n, v, u)| ProbeCursor {
        probe: n.clone(),
        value: *v,
        unit: u.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    type TestResult = std::result::Result<(), Box<dyn std::error::Error>>;

    /// `kicad-cli pcb export glb --subst-models` of fixtures/saschirob_pdu (KiCad 10.0.3):
    /// a 30 mm x 20 mm board with outline (100,100)-(130,120) and three 0603 parts.
    fn pdu_glb() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("data")
            .join("saschirob_pdu_preview.glb")
    }

    #[test]
    fn real_export_is_read_in_millimetres() -> TestResult {
        let mesh = load_board_mesh_glb(&pdu_glb())?;
        let span = |axis: usize| mesh.bounds_mm.max[axis] - mesh.bounds_mm.min[axis];
        assert!((span(0) - 30.0).abs() < 0.5, "width {}", span(0));
        assert!((span(1) - 20.0).abs() < 0.5, "height {}", span(1));
        // Board plus 0603 parts: a couple of millimetres tall, not 20 and not 0.002.
        assert!(span(2) > 1.4 && span(2) < 4.0, "thickness {}", span(2));
        Ok(())
    }

    #[test]
    fn mesh_centre_is_the_outline_centre_in_board_coordinates() -> TestResult {
        let mesh = load_board_mesh_glb(&pdu_glb())?;
        assert!(
            (mesh.center_mm[0] - 115.0).abs() < 0.5,
            "{:?}",
            mesh.center_mm
        );
        assert!(
            (mesh.center_mm[1] - 110.0).abs() < 0.5,
            "{:?}",
            mesh.center_mm
        );
        assert!((mesh.bounds_mm.min[0] + mesh.bounds_mm.max[0]).abs() < 0.01);
        Ok(())
    }

    #[test]
    fn node_transforms_place_the_parts_on_the_board() -> TestResult {
        // Without node transforms the three parts would sit at the origin, 100 mm away
        // from the board, and the bounding box would be about 130 mm wide.
        let mesh = load_board_mesh_glb(&pdu_glb())?;
        assert!(mesh.bounds_mm.max[0] - mesh.bounds_mm.min[0] < 40.0);
        // Some geometry rises above the bare board (1.6 mm): the parts are there.
        assert!(mesh.bounds_mm.max[2] > 1.7);
        assert!(mesh.triangles.len() > 12);
        assert_eq!(mesh.triangles.len(), mesh.triangle_colors.len());
        Ok(())
    }

    #[test]
    fn missing_file_is_an_error() {
        assert!(load_board_mesh_glb(Path::new("no/such/preview.glb")).is_err());
    }

    #[test]
    fn matrix_product_applies_the_right_hand_side_first() {
        let mut translate = IDENTITY;
        translate[3] = [10.0, 0.0, 0.0, 1.0];
        let mut scale = IDENTITY;
        scale[0][0] = 2.0;
        // translate * scale: scale first, then move.
        let p = transform(&mul(&translate, &scale), [1.0, 0.0, 0.0]);
        assert!((p[0] - 12.0).abs() < 1e-6);
    }
}
