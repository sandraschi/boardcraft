//! Board viewport: one projection for the layer stack, the KiCad mesh and the probe marker.
//!
//! Everything is drawn in board-local millimetres: X to the right, Y down the board (as in
//! the KiCad editor), Z up out of the copper, origin at the centre of what is shown. The
//! view turns the board about Z (yaw) and looks down at it from the near edge, so at yaw 0
//! the picture has the same left/right and top/bottom as KiCad's top view.

use boardcraft_core::{BoardMesh, PcbStackModel, ProbeCursor, Rgb8};
use eframe::egui;

/// Index in [`boardcraft_core::colorful_layer_stack`] for top copper.
const F_CU_LAYER_INDEX: usize = 2;

/// Screen foreshortening of the board's Y axis, and screen lift per mm of height.
const TILT_Y: f32 = 0.6;
const LIFT_Z: f32 = 0.8;

const VIEW_SIZE: egui::Vec2 = egui::vec2(520.0, 320.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoardViewMode {
    ExplodedLayers,
    MeshGlb,
}

/// Where the probe marker goes, in board coordinates (mm, KiCad page frame).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProbePoint {
    pub board_x_mm: f32,
    pub board_y_mm: f32,
}

#[derive(Debug, Clone, Copy)]
struct View {
    center: egui::Pos2,
    scale: f32,
    cos: f32,
    sin: f32,
}

impl View {
    fn new(center: egui::Pos2, scale: f32, yaw_deg: f32) -> Self {
        let yaw = yaw_deg.to_radians();
        Self {
            center,
            scale,
            cos: yaw.cos(),
            sin: yaw.sin(),
        }
    }

    /// Scale that keeps a `w` x `h` board of height `z` inside `rect` at any yaw.
    fn fit(rect: egui::Rect, w_mm: f32, h_mm: f32, z_mm: f32, yaw_deg: f32) -> Self {
        let radius = (w_mm * 0.5).hypot(h_mm * 0.5).max(0.5);
        let scale = (rect.width() * 0.46 / radius)
            .min(rect.height() * 0.44 / (radius * TILT_Y + z_mm.max(0.0) * LIFT_Z * 0.5));
        Self::new(rect.center(), scale, yaw_deg)
    }

    fn project(&self, x: f32, y: f32, z: f32) -> egui::Pos2 {
        let xr = x * self.cos - y * self.sin;
        let yr = x * self.sin + y * self.cos;
        egui::pos2(
            self.center.x + xr * self.scale,
            self.center.y + (yr * TILT_Y - z * LIFT_Z) * self.scale,
        )
    }

    /// Larger is nearer the viewer (paint later).
    fn depth(&self, x: f32, y: f32, z: f32) -> f32 {
        (x * self.sin + y * self.cos) * LIFT_Z + z * TILT_Y
    }
}

#[allow(clippy::too_many_arguments)]
pub fn render_board_viewport(
    ui: &mut egui::Ui,
    mode: BoardViewMode,
    model: &PcbStackModel,
    board_center_mm: [f32; 2],
    mesh: Option<&BoardMesh>,
    explode: f32,
    yaw_deg: f32,
    probe: Option<&ProbeCursor>,
    probe_point: Option<ProbePoint>,
    pulse: f32,
    step_path: Option<&std::path::Path>,
) -> egui::Response {
    if mode == BoardViewMode::MeshGlb {
        if let Some(mesh) = mesh {
            ui.label("KiCad GLB mesh (kicad-cli export); drag to turn, Explode stretches height");
            if let Some(step) = step_path {
                if step.is_file() {
                    ui.monospace(boardcraft_core::paths::shorten_home(&format!(
                        "STEP: {}",
                        step.display()
                    )));
                }
            }
            return render_glb_mesh(
                ui,
                mesh,
                model.board_thickness_mm,
                explode,
                yaw_deg,
                probe,
                probe_point,
                pulse,
            );
        }
    }
    ui.label(if mesh.is_some() {
        "Exploded fab stack (colour layers, heights not to scale)"
    } else {
        "Exploded fab stack (colour layers, heights not to scale); the 3D mesh needs kicad-cli"
    });
    render_exploded_board(
        ui,
        model,
        board_center_mm,
        explode,
        yaw_deg,
        probe,
        probe_point,
        pulse,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn render_exploded_board(
    ui: &mut egui::Ui,
    model: &PcbStackModel,
    board_center_mm: [f32; 2],
    explode: f32,
    yaw_deg: f32,
    probe: Option<&ProbeCursor>,
    probe_point: Option<ProbePoint>,
    pulse: f32,
) -> egui::Response {
    ui.label(format!(
        "Board {:.1} x {:.1} mm, {:.2} mm thick",
        model.width_mm, model.height_mm, model.board_thickness_mm
    ));
    let (rect, response) = ui.allocate_exact_size(VIEW_SIZE, egui::Sense::drag());
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 4.0, egui::Color32::from_rgb(15, 23, 42));
    // The gap between layers is drawn in board units so it grows with the board.
    let gap = explode.max(0.0) * model.width_mm.max(model.height_mm) * 0.08;
    // `model.layers` lists the stack from the top side down (F.SilkS first), so heights
    // are assigned from the last layer upwards and the slabs are painted bottom first.
    let mut tops: Vec<f32> = vec![0.0; model.layers.len()];
    let mut z = 0.0_f32;
    for (idx, layer) in model.layers.iter().enumerate().rev() {
        z += layer.thickness_mm;
        if let Some(slot) = tops.get_mut(idx) {
            *slot = z;
        }
        z += gap;
    }
    let stack_height = tops.first().copied().unwrap_or(0.0);
    // Centre the stack on the view: half of it above the centre line, half below.
    let z_mid = stack_height * 0.5;
    for top in &mut tops {
        *top -= z_mid;
    }
    let view = View::fit(rect, model.width_mm, model.height_mm, stack_height, yaw_deg);
    for (idx, layer) in model.layers.iter().enumerate().rev() {
        let top = tops.get(idx).copied().unwrap_or(0.0);
        let highlight = idx == F_CU_LAYER_INDEX && probe.is_some();
        draw_layer_slab(
            &painter,
            &view,
            model.width_mm,
            model.height_mm,
            top - layer.thickness_mm,
            top,
            layer.color,
            layer.label,
            highlight,
            pulse,
        );
    }
    if let Some(probe) = probe {
        let z_fcu = tops.get(F_CU_LAYER_INDEX).copied().unwrap_or(z_mid);
        let anchor = probe_point.map(|p| {
            view.project(
                p.board_x_mm - board_center_mm[0],
                p.board_y_mm - board_center_mm[1],
                z_fcu,
            )
        });
        draw_probe_highlight(&painter, rect, anchor, probe, pulse);
    }
    response
}

#[allow(clippy::too_many_arguments)]
pub fn render_glb_mesh(
    ui: &mut egui::Ui,
    mesh: &BoardMesh,
    board_thickness_mm: f32,
    explode: f32,
    yaw_deg: f32,
    probe: Option<&ProbeCursor>,
    probe_point: Option<ProbePoint>,
    pulse: f32,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(VIEW_SIZE, egui::Sense::drag());
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 4.0, egui::Color32::from_rgb(10, 16, 28));
    let b = &mesh.bounds_mm;
    let z_scale = 1.0 + explode.max(0.0) * 1.5;
    // Heights are taken from the middle of the mesh, so it sits centred in the view.
    let z0 = (b.min[2] + b.max[2]) * 0.5;
    let view = View::fit(
        rect,
        b.max[0] - b.min[0],
        b.max[1] - b.min[1],
        (b.max[2] - b.min[2]) * z_scale,
        yaw_deg,
    );
    // The mesh is drawn into a picture with a depth buffer and shown as a texture.
    // Sorting triangles back to front is not enough here: the board body, the soldermask
    // and the copper are large faces a few hundredths of a millimetre apart, and sorted
    // by their centres they overpaint each other.
    let ppp = ui.ctx().pixels_per_point();
    let size = [
        ((rect.width() * ppp).round() as usize).clamp(16, 4096),
        ((rect.height() * ppp).round() as usize).clamp(16, 4096),
    ];
    let key = MeshKey {
        triangles: mesh.triangles.len(),
        bounds: [b.min, b.max],
        yaw_deg,
        z_scale,
        size,
    };
    let cache_id = egui::Id::unique("boardcraft_mesh_texture");
    let cached: Option<(MeshKey, egui::TextureHandle)> = ui.ctx().data(|d| d.get_temp(cache_id));
    let texture = match cached {
        Some((k, tex)) if k == key => tex,
        _ => {
            let image_rect = egui::Rect::from_min_size(
                egui::pos2(0.0, 0.0),
                egui::vec2(size[0] as f32, size[1] as f32),
            );
            let image_view = View::fit(
                image_rect,
                b.max[0] - b.min[0],
                b.max[1] - b.min[1],
                (b.max[2] - b.min[2]) * z_scale,
                yaw_deg,
            );
            let image = rasterize(mesh, &image_view, size, z0, z_scale);
            let tex = ui
                .ctx()
                .load_texture("boardcraft_mesh", image, egui::TextureOptions::LINEAR);
            ui.ctx()
                .data_mut(|d| d.insert_temp(cache_id, (key, tex.clone())));
            tex
        }
    };
    painter.image(
        texture.id(),
        rect,
        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
        egui::Color32::WHITE,
    );
    if let Some(probe) = probe {
        // Mesh vertices are stored relative to `center_mm`, so the pad goes there too.
        // KiCad puts the bottom of the board at height 0, so the top copper is at the
        // board thickness: the marker sits on the pad, not on top of the tallest part.
        let pad_z = board_thickness_mm.clamp(b.min[2], b.max[2]);
        let anchor = probe_point.map(|p| {
            view.project(
                p.board_x_mm - mesh.center_mm[0],
                p.board_y_mm - mesh.center_mm[1],
                (pad_z - z0) * z_scale,
            )
        });
        draw_probe_highlight(&painter, rect, anchor, probe, pulse);
    }
    response
}

/// What the cached mesh picture was drawn from; a change redraws it.
#[derive(Debug, Clone, PartialEq)]
struct MeshKey {
    triangles: usize,
    bounds: [[f32; 3]; 2],
    yaw_deg: f32,
    z_scale: f32,
    size: [usize; 2],
}

const MESH_BACKGROUND: egui::Color32 = egui::Color32::from_rgb(10, 16, 28);

/// Draw the mesh into a picture, nearest surface wins per pixel (depth buffer).
/// `view` maps board millimetres to picture pixels.
fn rasterize(
    mesh: &BoardMesh,
    view: &View,
    size: [usize; 2],
    z0: f32,
    z_scale: f32,
) -> egui::ColorImage {
    let [w, h] = size;
    let mut pixels = vec![MESH_BACKGROUND; w * h];
    let mut depth = vec![f32::NEG_INFINITY; w * h];
    let edge = |a: egui::Pos2, b: egui::Pos2, p: egui::Pos2| {
        (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x)
    };
    // A pixel is drawn when its centre lies inside the triangle or within half a pixel of
    // it. Long thin triangles (copper outlines are fanned into hundreds of them) miss most
    // pixel centres, and plain centre sampling draws them as dashes and stripes.
    const REACH_PX: f32 = 0.5;
    for (i, tri) in mesh.triangles.iter().enumerate() {
        let lifted = tri.map(|v| [v[0], v[1], (v[2] - z0) * z_scale]);
        let p = lifted.map(|v| view.project(v[0], v[1], v[2]));
        let d = lifted.map(|v| view.depth(v[0], v[1], v[2]));
        let area = edge(p[0], p[1], p[2]);
        if area.abs() < 1e-6 {
            continue;
        }
        // Edge lengths in pixels, to turn edge functions into distances.
        let len = |a: egui::Pos2, b: egui::Pos2| (b - a).length().max(1e-6);
        let lens = [len(p[1], p[2]), len(p[2], p[0]), len(p[0], p[1])];
        let min_x = (p[0].x.min(p[1].x).min(p[2].x) - REACH_PX).floor().max(0.0) as usize;
        let min_y = (p[0].y.min(p[1].y).min(p[2].y) - REACH_PX).floor().max(0.0) as usize;
        let max_x =
            ((p[0].x.max(p[1].x).max(p[2].x) + REACH_PX).ceil().max(0.0) as usize).min(w - 1);
        let max_y =
            ((p[0].y.max(p[1].y).max(p[2].y) + REACH_PX).ceil().max(0.0) as usize).min(h - 1);
        // w_i * |area| / len_i is the distance to edge i (positive inside, either winding),
        // so "within REACH_PX outside" is w_i >= -REACH_PX * len_i / |area|.
        let reach = [
            REACH_PX * lens[0] / area.abs(),
            REACH_PX * lens[1] / area.abs(),
            REACH_PX * lens[2] / area.abs(),
        ];
        if min_x > max_x || min_y > max_y {
            continue;
        }
        let rgb = mesh
            .triangle_colors
            .get(i)
            .copied()
            .unwrap_or([200, 150, 60]);
        let color = shade(rgb, facing(tri));
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let s = egui::pos2(x as f32 + 0.5, y as f32 + 0.5);
                let w0 = edge(p[1], p[2], s) / area;
                let w1 = edge(p[2], p[0], s) / area;
                let w2 = edge(p[0], p[1], s) / area;
                if w0 < -reach[0] || w1 < -reach[1] || w2 < -reach[2] {
                    continue;
                }
                // Depth from the weights clamped into the triangle, so the extra fringe
                // does not extrapolate the depth.
                let (c0, c1, c2) = (w0.max(0.0), w1.max(0.0), w2.max(0.0));
                let sum = (c0 + c1 + c2).max(1e-6);
                let z = (c0 * d[0] + c1 * d[1] + c2 * d[2]) / sum;
                if let (Some(slot), Some(px)) =
                    (depth.get_mut(y * w + x), pixels.get_mut(y * w + x))
                {
                    if z > *slot {
                        *slot = z;
                        *px = color;
                    }
                }
            }
        }
    }
    egui::ColorImage::new(size, pixels)
}

/// How much a triangle faces the light (0..1). The light comes from above and a little
/// from the near left, so top faces are bright and side walls are readable.
fn facing(tri: &[[f32; 3]; 3]) -> f32 {
    let a = [
        tri[1][0] - tri[0][0],
        tri[1][1] - tri[0][1],
        tri[1][2] - tri[0][2],
    ];
    let b = [
        tri[2][0] - tri[0][0],
        tri[2][1] - tri[0][1],
        tri[2][2] - tri[0][2],
    ];
    let n = [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if len <= f32::EPSILON {
        return 1.0;
    }
    const LIGHT: [f32; 3] = [-0.35, 0.45, 0.82];
    // Winding is not trusted (both sides are drawn), so the sign is dropped.
    ((n[0] * LIGHT[0] + n[1] * LIGHT[1] + n[2] * LIGHT[2]) / len).abs()
}

fn shade(rgb: [u8; 3], facing: f32) -> egui::Color32 {
    let k = 0.45 + 0.55 * facing.clamp(0.0, 1.0);
    let ch = |c: u8| (f32::from(c) * k).round().clamp(0.0, 255.0) as u8;
    egui::Color32::from_rgb(ch(rgb[0]), ch(rgb[1]), ch(rgb[2]))
}

/// Value banner always; the ring only when the probe maps to a pad on this board.
fn draw_probe_highlight(
    painter: &egui::Painter,
    rect: egui::Rect,
    anchor: Option<egui::Pos2>,
    probe: &ProbeCursor,
    pulse: f32,
) {
    if let Some(anchor) = anchor {
        let radius = 14.0 + pulse * 10.0;
        let ring =
            egui::Color32::from_rgba_unmultiplied(251, 191, 36, (120.0 + pulse * 120.0) as u8);
        painter.circle_stroke(anchor, radius, egui::Stroke::new(2.5, ring));
        painter.circle_filled(anchor, 5.0, egui::Color32::from_rgb(254, 243, 199));
    }
    let suffix = if anchor.is_some() {
        " @ pad"
    } else {
        " (no pad for this probe on the board)"
    };
    let label = format!(
        "{} = {:.4} {}{}",
        probe.probe, probe.value, probe.unit, suffix
    );
    let banner = egui::Rect::from_min_size(
        egui::pos2(rect.left() + 8.0, rect.top() + 8.0),
        egui::vec2(rect.width() - 16.0, 22.0),
    );
    painter.rect_filled(
        banner,
        4.0,
        egui::Color32::from_rgba_unmultiplied(15, 23, 42, 220),
    );
    painter.text(
        banner.left_center() + egui::vec2(8.0, 0.0),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::monospace(12.0),
        egui::Color32::from_rgb(253, 224, 71),
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_layer_slab(
    painter: &egui::Painter,
    view: &View,
    w_mm: f32,
    h_mm: f32,
    z_bottom: f32,
    z_top: f32,
    color: Rgb8,
    label: &str,
    highlight: bool,
    pulse: f32,
) {
    let hw = w_mm * 0.5;
    let hh = h_mm * 0.5;
    let corners = [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)];
    let shade = egui::Color32::from_rgb(
        color.r.saturating_sub(40),
        color.g.saturating_sub(40),
        color.b.saturating_sub(40),
    );
    // Side walls first, far ones before near ones; the top face covers the rest.
    let mut sides: Vec<(f32, [egui::Pos2; 4])> = (0..4)
        .map(|i| {
            let (ax, ay) = corners[i];
            let (bx, by) = corners[(i + 1) % 4];
            let depth = view.depth((ax + bx) * 0.5, (ay + by) * 0.5, z_bottom);
            (
                depth,
                [
                    view.project(ax, ay, z_top),
                    view.project(bx, by, z_top),
                    view.project(bx, by, z_bottom),
                    view.project(ax, ay, z_bottom),
                ],
            )
        })
        .collect();
    sides.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, quad) in sides {
        painter.add(egui::Shape::convex_polygon(
            quad.to_vec(),
            shade,
            egui::Stroke::NONE,
        ));
    }
    let top: Vec<egui::Pos2> = corners
        .iter()
        .map(|(x, y)| view.project(*x, *y, z_top))
        .collect();
    let mut fill = egui::Color32::from_rgb(color.r, color.g, color.b);
    if highlight {
        fill = fill.linear_multiply(1.0 + pulse * 0.35);
    }
    let stroke = if highlight {
        egui::Stroke::new(2.0 + pulse * 2.0, egui::Color32::from_rgb(253, 224, 71))
    } else {
        egui::Stroke::new(1.0, egui::Color32::from_gray(40))
    };
    // Label at the corner that is furthest right on screen.
    let label_at = top
        .iter()
        .copied()
        .max_by(|a, b| a.x.total_cmp(&b.x))
        .unwrap_or(view.center);
    painter.add(egui::Shape::convex_polygon(top, fill, stroke));
    painter.text(
        label_at + egui::vec2(6.0, -6.0),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(11.0),
        egui::Color32::WHITE,
    );
}

pub fn board_drag_yaw(response: &egui::Response, yaw_deg: f32) -> f32 {
    if response.dragged() {
        yaw_deg + response.drag_delta().x * 0.4
    } else {
        yaw_deg
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(yaw_deg: f32) -> View {
        View::new(egui::pos2(100.0, 100.0), 2.0, yaw_deg)
    }

    #[test]
    fn origin_projects_to_the_view_centre() {
        assert_eq!(view(37.0).project(0.0, 0.0, 0.0), egui::pos2(100.0, 100.0));
    }

    #[test]
    fn at_yaw_zero_the_axes_match_the_kicad_top_view() {
        let v = view(0.0);
        let c = v.project(0.0, 0.0, 0.0);
        let right = v.project(5.0, 0.0, 0.0);
        assert!(right.x > c.x && (right.y - c.y).abs() < 1e-3);
        let down = v.project(0.0, 5.0, 0.0);
        assert!(down.y > c.y && (down.x - c.x).abs() < 1e-3);
        let up = v.project(0.0, 0.0, 5.0);
        assert!(up.y < c.y && (up.x - c.x).abs() < 1e-3);
    }

    fn one_triangle_mesh(tris: Vec<([[f32; 3]; 3], [u8; 3])>) -> BoardMesh {
        BoardMesh {
            triangles: tris.iter().map(|t| t.0).collect(),
            triangle_colors: tris.iter().map(|t| t.1).collect(),
            bounds_mm: boardcraft_core::MeshBounds {
                min: [-10.0, -10.0, 0.0],
                max: [10.0, 10.0, 2.0],
            },
            center_mm: [0.0, 0.0],
        }
    }

    /// Two large flat faces, the red one a hair above the blue one. Whatever the order
    /// in the mesh, the upper face must be what is seen (the bug this rasteriser fixes).
    #[test]
    fn the_upper_of_two_overlapping_faces_wins_in_either_order() {
        let face = |z: f32, c: [u8; 3]| ([[-8.0, -8.0, z], [8.0, -8.0, z], [0.0, 8.0, z]], c);
        let low = face(1.00, [0, 0, 255]);
        let high = face(1.04, [255, 0, 0]);
        let view = View::new(egui::pos2(100.0, 60.0), 4.0, 0.0);
        for order in [vec![low, high], vec![high, low]] {
            let image = rasterize(&one_triangle_mesh(order), &view, [200, 120], 0.0, 1.0);
            let centre = view.project(0.0, 0.0, 1.04);
            let px = image.pixels[(centre.y as usize) * 200 + centre.x as usize];
            assert!(px.r() > px.b(), "the lower face shows through: {px:?}");
        }
    }

    /// A long sliver a fifth of a pixel wide, like the fanned copper of an RF line: it
    /// must come out as one unbroken line, not as dashes.
    #[test]
    fn a_thin_sliver_is_drawn_without_gaps() {
        let sliver = (
            [[-20.0, 0.0, 0.0], [20.0, 0.0, 0.0], [20.0, 0.05, 0.0]],
            [255, 255, 255],
        );
        let view = View::new(egui::pos2(100.0, 60.0), 4.0, 0.0);
        let image = rasterize(
            &one_triangle_mesh(vec![sliver]),
            &view,
            [200, 120],
            0.0,
            1.0,
        );
        let row = view.project(0.0, 0.0, 0.0).y as usize;
        let lit: Vec<bool> = (30..=170)
            .map(|x| {
                (row.saturating_sub(1)..=row + 1)
                    .any(|y| image.pixels[y * 200 + x] != MESH_BACKGROUND)
            })
            .collect();
        assert!(lit.iter().all(|&l| l), "the sliver has gaps");
    }

    #[test]
    fn pixels_outside_the_mesh_keep_the_background() {
        let tri = (
            [[-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], [0.0, 1.0, 0.0]],
            [255, 255, 255],
        );
        let view = View::new(egui::pos2(100.0, 60.0), 4.0, 0.0);
        let image = rasterize(&one_triangle_mesh(vec![tri]), &view, [200, 120], 0.0, 1.0);
        assert_eq!(image.pixels[0], MESH_BACKGROUND);
        assert!(image.pixels.iter().any(|p| *p != MESH_BACKGROUND));
    }

    #[test]
    fn top_faces_are_brighter_than_side_walls() {
        let top = [[0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [0.0, 1.0, 1.0]];
        let wall = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
        assert!(facing(&top) > facing(&wall));
        // Winding must not matter.
        let flipped = [top[0], top[2], top[1]];
        assert!((facing(&top) - facing(&flipped)).abs() < 1e-6);
        // A degenerate triangle does not produce NaN.
        assert!(facing(&[[1.0; 3]; 3]).is_finite());
    }

    #[test]
    fn near_edge_and_higher_points_paint_later() {
        let v = view(0.0);
        assert!(v.depth(0.0, 5.0, 0.0) > v.depth(0.0, -5.0, 0.0));
        assert!(v.depth(0.0, 0.0, 2.0) > v.depth(0.0, 0.0, 0.0));
    }

    #[test]
    fn fitted_board_stays_inside_the_viewport_at_any_yaw() {
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), VIEW_SIZE);
        for yaw in [-60.0_f32, -20.0, 0.0, 33.0, 60.0, 90.0] {
            let v = View::fit(rect, 30.0, 20.0, 4.0, yaw);
            for (x, y) in [(-15.0, -10.0), (15.0, -10.0), (15.0, 10.0), (-15.0, 10.0)] {
                for z in [0.0, 4.0] {
                    assert!(
                        rect.contains(v.project(x, y, z)),
                        "corner ({x},{y},{z}) leaves the view at yaw {yaw}"
                    );
                }
            }
        }
    }
}
