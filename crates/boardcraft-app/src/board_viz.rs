use boardcraft_core::{BoardMesh, PcbStackModel, ProbeCursor, Rgb8};
use eframe::egui;

/// Index in [`boardcraft_core::colorful_layer_stack`] for top copper.
const F_CU_LAYER_INDEX: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoardViewMode {
    ExplodedLayers,
    MeshGlb,
}

#[allow(clippy::too_many_arguments)]
pub fn render_board_viewport(
    ui: &mut egui::Ui,
    mode: BoardViewMode,
    model: &PcbStackModel,
    mesh: Option<&BoardMesh>,
    explode: f32,
    yaw_deg: f32,
    probe: Option<&ProbeCursor>,
    probe_local_mm: Option<[f32; 2]>,
    pulse: f32,
    step_path: Option<&std::path::Path>,
) -> egui::Response {
    if mode == BoardViewMode::MeshGlb {
        if let Some(mesh) = mesh {
            ui.label("KiCad GLB mesh (kicad-cli export); drag to yaw, explode separates Z");
            if let Some(step) = step_path {
                if step.is_file() {
                    ui.monospace(format!("STEP: {}", step.display()));
                }
            }
            return render_glb_mesh(
                ui,
                mesh,
                explode,
                yaw_deg,
                probe,
                probe_local_mm,
                pulse,
            );
        }
    }
    ui.label("Exploded fab stack (colour layers); enable KiCad CLI for GLB + STEP export");
    render_exploded_board(
        ui,
        model,
        explode,
        yaw_deg,
        probe,
        probe_local_mm,
        pulse,
        Some(F_CU_LAYER_INDEX),
    )
}

#[allow(clippy::too_many_arguments)]
pub fn render_exploded_board(
    ui: &mut egui::Ui,
    model: &PcbStackModel,
    explode: f32,
    yaw_deg: f32,
    probe: Option<&ProbeCursor>,
    probe_local_mm: Option<[f32; 2]>,
    pulse: f32,
    highlight_layer: Option<usize>,
) -> egui::Response {
    ui.horizontal(|ui| {
        ui.label(format!(
            "Board {:.1} x {:.1} mm, {:.2} mm thick",
            model.width_mm, model.height_mm, model.board_thickness_mm
        ));
    });
    let (rect, response) = ui.allocate_exact_size(egui::vec2(520.0, 320.0), egui::Sense::drag());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 4.0, egui::Color32::from_rgb(15, 23, 42));
        let center = rect.center();
        let scale = (rect.width() * 0.42 / model.width_mm)
            .min(rect.height() * 0.35 / model.height_mm);
        let yaw = yaw_deg.to_radians();
        let cos_y = yaw.cos();
        let sin_y = yaw.sin();
        let gap = explode.max(0.0) * 8.0;
        let mut z_cursor = 0.0_f32;
        let z_fcu = {
            let mut z = 0.0_f32;
            for (idx, layer) in model.layers.iter().enumerate() {
                if idx < F_CU_LAYER_INDEX {
                    z += layer.thickness_mm + idx as f32 * gap;
                }
            }
            z + F_CU_LAYER_INDEX as f32 * gap
        };
        for (idx, layer) in model.layers.iter().enumerate() {
            let z = z_cursor + idx as f32 * gap;
            let hl = highlight_layer == Some(idx) && probe.is_some();
            let _top = draw_layer_slab(
                &painter,
                center,
                model.width_mm,
                model.height_mm,
                layer.thickness_mm,
                z,
                layer.color,
                scale,
                cos_y,
                sin_y,
                layer.label,
                hl,
                pulse,
            );
            z_cursor += layer.thickness_mm;
        }
        if let Some(probe) = probe {
            let anchor = probe_local_mm.map(|local| {
                project_board_point(local[0], local[1], z_fcu, center, scale, cos_y, sin_y)
            });
            let fallback = project_board_point(0.0, 0.0, z_fcu, center, scale, cos_y, sin_y);
            draw_probe_highlight(
                &painter,
                rect,
                anchor.unwrap_or(fallback),
                probe,
                pulse,
                probe_local_mm.is_some(),
            );
        }
    }
    response
}

pub fn render_glb_mesh(
    ui: &mut egui::Ui,
    mesh: &BoardMesh,
    explode: f32,
    yaw_deg: f32,
    probe: Option<&ProbeCursor>,
    probe_local_mm: Option<[f32; 2]>,
    pulse: f32,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(520.0, 320.0), egui::Sense::drag());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 4.0, egui::Color32::from_rgb(10, 16, 28));
        let center = rect.center();
        let span_x = (mesh.bounds_mm.max[0] - mesh.bounds_mm.min[0]).max(1.0);
        let span_y = (mesh.bounds_mm.max[1] - mesh.bounds_mm.min[1]).max(1.0);
        let scale = (rect.width() * 0.45 / span_x).min(rect.height() * 0.5 / span_y);
        let yaw = yaw_deg.to_radians();
        let cos_y = yaw.cos();
        let sin_y = yaw.sin();
        let z_scale = 1.0 + explode * 1.5;
        let mut ranked: Vec<(f32, usize)> = mesh
            .triangles
            .iter()
            .enumerate()
            .map(|(i, tri)| {
                let z = (tri[0][2] + tri[1][2] + tri[2][2]) / 3.0 * z_scale;
                let x = (tri[0][0] + tri[1][0] + tri[2][0]) / 3.0;
                let depth = x * sin_y + z * cos_y;
                (depth, i)
            })
            .collect();
        ranked.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, i) in ranked {
            let tri = mesh.triangles[i];
            let col = mesh.triangle_colors.get(i).copied().unwrap_or([200, 150, 60]);
            let pts: Vec<egui::Pos2> = tri
                .iter()
                .map(|v| {
                    let z = v[2] * z_scale;
                    let xr = v[0] * cos_y - z * sin_y;
                    let zr = v[0] * sin_y + z * cos_y;
                    egui::pos2(
                        center.x + xr * scale,
                        center.y - v[1] * scale + zr * scale * 0.35,
                    )
                })
                .collect();
            let fill = egui::Color32::from_rgb(col[0], col[1], col[2]);
            painter.add(egui::Shape::convex_polygon(
                pts,
                fill,
                egui::Stroke::new(0.5, egui::Color32::from_black_alpha(80)),
            ));
        }
        if let Some(probe) = probe {
            let top_z = mesh.bounds_mm.max[2] * z_scale;
            let local = probe_local_mm.unwrap_or([0.0, 0.0]);
            let lx = local[0];
            let ly = local[1];
            let anchor = project_board_point(lx, ly, top_z, center, scale, cos_y, sin_y);
            draw_probe_highlight(
                &painter,
                rect,
                anchor,
                probe,
                pulse,
                probe_local_mm.is_some(),
            );
        }
    }
    response
}

fn project_board_point(
    local_x: f32,
    local_y: f32,
    z_mm: f32,
    center: egui::Pos2,
    scale: f32,
    cos_y: f32,
    sin_y: f32,
) -> egui::Pos2 {
    let x = local_x * scale;
    let y = local_y * scale;
    let z = z_mm * scale * 0.35;
    let xr = x * cos_y - z * sin_y;
    let zr = x * sin_y + z * cos_y;
    egui::pos2(center.x + xr, center.y - y + zr)
}

fn draw_probe_highlight(
    painter: &egui::Painter,
    rect: egui::Rect,
    anchor: egui::Pos2,
    probe: &ProbeCursor,
    pulse: f32,
    on_net: bool,
) {
    let radius = 14.0 + pulse * 10.0;
    let ring = egui::Color32::from_rgba_unmultiplied(251, 191, 36, (120.0 + pulse * 120.0) as u8);
    painter.circle_stroke(anchor, radius, egui::Stroke::new(2.5, ring));
    painter.circle_filled(
        anchor,
        5.0,
        egui::Color32::from_rgb(254, 243, 199),
    );
    let suffix = if on_net { " @ pad" } else { " (board centre)" };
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
    center: egui::Pos2,
    w_mm: f32,
    h_mm: f32,
    t_mm: f32,
    z_mm: f32,
    color: Rgb8,
    scale: f32,
    cos_y: f32,
    sin_y: f32,
    label: &str,
    highlight: bool,
    pulse: f32,
) -> egui::Pos2 {
    let hw = w_mm * 0.5 * scale;
    let hh = h_mm * 0.5 * scale;
    let z = z_mm * scale * 0.35;
    let t = t_mm.max(0.01) * scale * 0.25;
    let corners = [
        (-hw, -hh, z),
        (hw, -hh, z),
        (hw, hh, z),
        (-hw, hh, z),
        (-hw, -hh, z - t),
        (hw, -hh, z - t),
        (hw, hh, z - t),
        (-hw, hh, z - t),
    ];
    let proj: Vec<egui::Pos2> = corners
        .iter()
        .map(|(x, y, zz)| {
            let xr = *x * cos_y - *zz * sin_y;
            let zr = *x * sin_y + *zz * cos_y;
            egui::pos2(center.x + xr, center.y + *y - zr)
        })
        .collect();
    let mut fill = egui::Color32::from_rgb(color.r, color.g, color.b);
    if highlight {
        fill = fill.linear_multiply(1.0 + pulse * 0.35);
    }
    let top = [proj[0], proj[1], proj[2], proj[3]];
    let stroke = if highlight {
        egui::Stroke::new(2.0 + pulse * 2.0, egui::Color32::from_rgb(253, 224, 71))
    } else {
        egui::Stroke::new(1.0, egui::Color32::from_gray(40))
    };
    painter.add(egui::Shape::convex_polygon(top.to_vec(), fill, stroke));
    let side_a = [proj[1], proj[2], proj[6], proj[5]];
    let side_b = [proj[2], proj[3], proj[7], proj[6]];
    let shade = egui::Color32::from_rgb(
        color.r.saturating_sub(25),
        color.g.saturating_sub(25),
        color.b.saturating_sub(25),
    );
    painter.add(egui::Shape::convex_polygon(
        side_a.to_vec(),
        shade,
        egui::Stroke::NONE,
    ));
    painter.add(egui::Shape::convex_polygon(
        side_b.to_vec(),
        shade.linear_multiply(0.85),
        egui::Stroke::NONE,
    ));
    painter.text(
        proj[2] + egui::vec2(6.0, -4.0),
        egui::Align2::LEFT_TOP,
        label,
        egui::FontId::proportional(11.0),
        egui::Color32::WHITE,
    );
    proj[2]
}

pub fn board_drag_yaw(response: &egui::Response, yaw_deg: f32) -> f32 {
    if response.dragged() {
        yaw_deg + response.drag_delta().x * 0.4
    } else {
        yaw_deg
    }
}