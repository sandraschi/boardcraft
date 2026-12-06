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
                    ui.monospace(format!("STEP: {}", step.display()));
                }
            }
            return render_glb_mesh(ui, mesh, explode, yaw_deg, probe, probe_point, pulse);
        }
    }
    ui.label("Exploded fab stack (colour layers); the GLB mesh needs kicad-cli");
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
    let mut tops: Vec<f32> = Vec::with_capacity(model.layers.len());
    let mut z = 0.0_f32;
    for layer in &model.layers {
        z += layer.thickness_mm;
        tops.push(z);
        z += gap;
    }
    let stack_height = tops.last().copied().unwrap_or(0.0);
    let view = View::fit(rect, model.width_mm, model.height_mm, stack_height, yaw_deg);
    for (idx, layer) in model.layers.iter().enumerate() {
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
        let z_fcu = tops.get(F_CU_LAYER_INDEX).copied().unwrap_or(stack_height);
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

pub fn render_glb_mesh(
    ui: &mut egui::Ui,
    mesh: &BoardMesh,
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
    let z0 = b.min[2];
    let z_scale = 1.0 + explode.max(0.0) * 1.5;
    let view = View::fit(
        rect,
        b.max[0] - b.min[0],
        b.max[1] - b.min[1],
        (b.max[2] - z0) * z_scale,
        yaw_deg,
    );
    let lift = |v: &[f32; 3]| (v[2] - z0) * z_scale;
    let mut ranked: Vec<(f32, usize)> = mesh
        .triangles
        .iter()
        .enumerate()
        .map(|(i, tri)| {
            let x = (tri[0][0] + tri[1][0] + tri[2][0]) / 3.0;
            let y = (tri[0][1] + tri[1][1] + tri[2][1]) / 3.0;
            let z = (lift(&tri[0]) + lift(&tri[1]) + lift(&tri[2])) / 3.0;
            (view.depth(x, y, z), i)
        })
        .collect();
    ranked.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, i) in ranked {
        let Some(tri) = mesh.triangles.get(i) else {
            continue;
        };
        let col = mesh
            .triangle_colors
            .get(i)
            .copied()
            .unwrap_or([200, 150, 60]);
        let pts: Vec<egui::Pos2> = tri
            .iter()
            .map(|v| view.project(v[0], v[1], lift(v)))
            .collect();
        painter.add(egui::Shape::convex_polygon(
            pts,
            egui::Color32::from_rgb(col[0], col[1], col[2]),
            egui::Stroke::NONE,
        ));
    }
    if let Some(probe) = probe {
        // Mesh vertices are stored relative to `center_mm`, so the pad goes there too.
        let anchor = probe_point.map(|p| {
            view.project(
                p.board_x_mm - mesh.center_mm[0],
                p.board_y_mm - mesh.center_mm[1],
                (b.max[2] - z0) * z_scale,
            )
        });
        draw_probe_highlight(&painter, rect, anchor, probe, pulse);
    }
    response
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
