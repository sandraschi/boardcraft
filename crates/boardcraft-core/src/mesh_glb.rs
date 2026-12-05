//! Load KiCad `kicad-cli pcb export glb` previews for the Board workbench.

use crate::{BoardError, Result};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct BoardMesh {
    /// Triangle vertices in millimetres, centred on the board XY centroid.
    pub triangles: Vec<[[f32; 3]; 3]>,
    pub triangle_colors: Vec<[u8; 3]>,
    pub bounds_mm: MeshBounds,
}

#[derive(Debug, Clone, Copy)]
pub struct MeshBounds {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

const MAX_TRIANGLES: usize = 12_000;

pub fn load_board_mesh_glb(path: &Path) -> Result<BoardMesh> {
    if !path.is_file() {
        return Err(BoardError::InvalidInput(format!(
            "GLB not found: {}",
            path.display()
        )));
    }
    let (doc, buffers, _images) =
        gltf::import(path).map_err(|e| BoardError::InvalidInput(format!("glb import: {e}")))?;
    let mut raw_tris: Vec<([[f32; 3]; 3], [u8; 3])> = Vec::new();
    for mesh in doc.meshes() {
        for primitive in mesh.primitives() {
            let reader = primitive.reader(|buf| Some(&buffers[buf.index()]));
            let positions: Vec<[f32; 3]> = reader
                .read_positions()
                .map(|iter| iter.collect())
                .unwrap_or_default();
            let colors = material_rgb(&doc, primitive.material().index());
            if let Some(iter) = reader.read_indices() {
                let indices: Vec<u32> = iter.into_u32().collect();
                for [a, b, c] in indices
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .map(|t| [t[0] as usize, t[1] as usize, t[2] as usize])
                {
                    let tri = [
                        *positions.get(a).unwrap_or(&[0.0, 0.0, 0.0]),
                        *positions.get(b).unwrap_or(&[0.0, 0.0, 0.0]),
                        *positions.get(c).unwrap_or(&[0.0, 0.0, 0.0]),
                    ];
                    raw_tris.push((tri, colors));
                }
            } else {
                for chunk in positions.as_chunks::<3>().0 {
                    raw_tris.push(([chunk[0], chunk[1], chunk[2]], colors));
                }
            }
        }
    }
    if raw_tris.is_empty() {
        return Err(BoardError::InvalidInput(
            "GLB contained no renderable triangles".into(),
        ));
    }
    let step = (raw_tris.len() / MAX_TRIANGLES).max(1);
    let mut triangles = Vec::new();
    let mut triangle_colors = Vec::new();
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for (i, (tri, col)) in raw_tris.into_iter().enumerate() {
        if i % step != 0 {
            continue;
        }
        for v in &tri {
            for (axis, &coord) in v.iter().enumerate() {
                min[axis] = min[axis].min(coord);
                max[axis] = max[axis].max(coord);
            }
        }
        triangles.push(tri);
        triangle_colors.push(col);
    }
    let cx = (min[0] + max[0]) * 0.5;
    let cy = (min[1] + max[1]) * 0.5;
    for tri in &mut triangles {
        for v in tri {
            v[0] -= cx;
            v[1] -= cy;
        }
    }
    Ok(BoardMesh {
        triangles,
        triangle_colors,
        bounds_mm: MeshBounds { min, max },
    })
}

fn material_rgb(doc: &gltf::Document, material_index: Option<usize>) -> [u8; 3] {
    let Some(idx) = material_index else {
        return [210, 150, 60];
    };
    let Some(mat) = doc.materials().nth(idx) else {
        return [210, 150, 60];
    };
    let pbr = mat.pbr_metallic_roughness();
    let base = pbr.base_color_factor();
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

/// Pick the primary limit probe when present in the tran plot, else the first series.
pub fn probe_cursor_at(
    plot: &crate::viz::TranPlot,
    limits: &[crate::manifest::SimLimit],
    scrub: f32,
) -> Option<ProbeCursor> {
    let preferred = limits.first().map(|l| l.probe.as_str());
    let samples = crate::viz::sample_tran_at(plot, f64::from(scrub));
    if let Some(name) = preferred {
        if let Some((_, v, u)) = samples.iter().find(|(n, _, _)| n == name) {
            return Some(ProbeCursor {
                probe: name.to_string(),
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
