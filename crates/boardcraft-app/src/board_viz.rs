use boardcraft_core::{PcbStackModel, Rgb8};
use eframe::egui;

pub fn render_exploded_board(
    ui: &mut egui::Ui,
    model: &PcbStackModel,
    explode: f32,
    yaw_deg: f32,
) -> egui::Response {
    ui.label("Exploded layer stack (colour fab preview; not a STEP mesh yet)");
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
        let layer_count = model.layers.len() as f32;
        for (idx, layer) in model.layers.iter().enumerate() {
            let z = z_cursor + idx as f32 * gap;
            draw_layer_slab(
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
            );
            z_cursor += layer.thickness_mm;
        }
        let _ = layer_count;
    }
    response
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
) {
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
    let fill = egui::Color32::from_rgb(color.r, color.g, color.b);
    let top = [proj[0], proj[1], proj[2], proj[3]];
    painter.add(egui::Shape::convex_polygon(
        top.to_vec(),
        fill,
        egui::Stroke::new(1.0, egui::Color32::from_gray(40)),
    ));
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
}

pub fn board_drag_yaw(response: &egui::Response, yaw_deg: f32) -> f32 {
    if response.dragged() {
        yaw_deg + response.drag_delta().x * 0.4
    } else {
        yaw_deg
    }
}