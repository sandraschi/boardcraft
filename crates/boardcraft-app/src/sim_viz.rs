use boardcraft_core::manifest::SimLimit;
use boardcraft_core::{limit_bands, probe_cursor_at, sample_tran_at, TranPlot};
use eframe::egui;

const PLOT_COLORS: [egui::Color32; 4] = [
    egui::Color32::from_rgb(56, 189, 248),
    egui::Color32::from_rgb(251, 146, 60),
    egui::Color32::from_rgb(167, 139, 250),
    egui::Color32::from_rgb(74, 222, 128),
];

pub fn render_tran_animation(
    ui: &mut egui::Ui,
    plot: Option<&TranPlot>,
    limits: &[SimLimit],
    scrub: &mut f32,
    playing: &mut bool,
) {
    ui.label("BetterSPICE transient (scrub time or play animation)");
    ui.horizontal(|ui| {
        if ui.button(if *playing { "Pause" } else { "Play" }).clicked() {
            *playing = !*playing;
        }
        ui.add(egui::Slider::new(scrub, 0.0..=1.0).text("time"));
    });

    let Some(plot) = plot else {
        ui.colored_label(
            egui::Color32::YELLOW,
            "No tran.json yet. Commands > Spice tran on a project with bspice installed.",
        );
        return;
    };

    let samples = sample_tran_at(plot, f64::from(*scrub));
    if let Some(cursor) = probe_cursor_at(plot, limits, *scrub) {
        ui.colored_label(
            egui::Color32::from_rgb(253, 224, 71),
            format!(
                "Board highlight: {} = {:.4} {}",
                cursor.probe, cursor.value, cursor.unit
            ),
        );
    }
    ui.horizontal_wrapped(|ui| {
        for (name, val, unit) in &samples {
            ui.monospace(format!("{name}: {val:.4} {unit}"));
        }
    });

    let (rect, _resp) = ui.allocate_exact_size(egui::vec2(520.0, 220.0), egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 4.0, egui::Color32::from_rgb(12, 18, 32));
        draw_waveforms(&painter, rect, plot, limits, *scrub);
    }

    if *playing {
        let dt = ui.input(|i| i.unstable_dt);
        *scrub = (*scrub + dt * 0.08).rem_euclid(1.0);
        ui.ctx().request_repaint();
    }
}

fn draw_waveforms(
    painter: &egui::Painter,
    rect: egui::Rect,
    plot: &TranPlot,
    limits: &[SimLimit],
    scrub: f32,
) {
    let pad = 12.0;
    let inner = rect.shrink(pad);
    if plot.t.is_empty() || plot.series.is_empty() {
        painter.text(
            inner.center(),
            egui::Align2::CENTER_CENTER,
            "empty tran series",
            egui::FontId::proportional(14.0),
            egui::Color32::GRAY,
        );
        return;
    }
    let t_min = plot.t.first().copied().unwrap_or(0.0);
    let t_max = plot.t.last().copied().unwrap_or(1.0);
    let mut ymin = f64::INFINITY;
    let mut ymax = f64::NEG_INFINITY;
    for s in &plot.series {
        for &v in &s.values {
            if v.is_finite() {
                ymin = ymin.min(v);
                ymax = ymax.max(v);
            }
        }
    }
    for band in limit_bands(limits) {
        if let Some(mn) = band.1 {
            ymin = ymin.min(mn);
        }
        if let Some(mx) = band.2 {
            ymax = ymax.max(mx);
        }
    }
    if !ymin.is_finite() || !ymax.is_finite() {
        ymin = -1.0;
        ymax = 1.0;
    }
    if (ymax - ymin).abs() < 1e-9 {
        ymax += 1.0;
        ymin -= 1.0;
    }

    for (li, lim) in limits.iter().enumerate() {
        let col = PLOT_COLORS[li % PLOT_COLORS.len()];
        if let Some(min) = lim.min {
            let y = value_to_y(min, ymin, ymax, inner);
            painter.line_segment(
                [egui::pos2(inner.left(), y), egui::pos2(inner.right(), y)],
                egui::Stroke::new(1.0, col.gamma_multiply(0.5)),
            );
        }
        if let Some(max) = lim.max {
            let y = value_to_y(max, ymin, ymax, inner);
            painter.line_segment(
                [egui::pos2(inner.left(), y), egui::pos2(inner.right(), y)],
                egui::Stroke::new(1.0, col.gamma_multiply(0.5)),
            );
        }
    }

    for (si, series) in plot.series.iter().enumerate() {
        let color = PLOT_COLORS[si % PLOT_COLORS.len()];
        let points = decimated_points(
            &plot.t,
            &series.values,
            t_min,
            t_max,
            ymin,
            ymax,
            inner,
            220,
        );
        if points.len() >= 2 {
            painter.add(egui::Shape::line(points, egui::Stroke::new(1.5, color)));
        }
    }

    let target_t = f64::from(scrub) * t_max;
    let x_scrub = time_to_x(target_t, t_min, t_max, inner);
    painter.line_segment(
        [
            egui::pos2(x_scrub, inner.top()),
            egui::pos2(x_scrub, inner.bottom()),
        ],
        egui::Stroke::new(2.0, egui::Color32::from_rgb(248, 113, 113)),
    );
    painter.line_segment(
        [
            egui::pos2(inner.left(), inner.bottom()),
            egui::pos2(inner.right(), inner.bottom()),
        ],
        egui::Stroke::new(1.0, egui::Color32::DARK_GRAY),
    );
}

#[allow(clippy::too_many_arguments)]
fn decimated_points(
    t: &[f64],
    v: &[f64],
    t_min: f64,
    t_max: f64,
    ymin: f64,
    ymax: f64,
    inner: egui::Rect,
    max_pts: usize,
) -> Vec<egui::Pos2> {
    let n = t.len().min(v.len());
    if n == 0 {
        return Vec::new();
    }
    let step = (n / max_pts.max(1)).max(1);
    let mut pts = Vec::new();
    let mut i = 0;
    while i < n {
        if v[i].is_finite() {
            pts.push(egui::pos2(
                time_to_x(t[i], t_min, t_max, inner),
                value_to_y(v[i], ymin, ymax, inner),
            ));
        }
        i += step;
    }
    pts
}

fn time_to_x(t: f64, t_min: f64, t_max: f64, inner: egui::Rect) -> f32 {
    let u = if (t_max - t_min).abs() < 1e-12 {
        0.5
    } else {
        ((t - t_min) / (t_max - t_min)).clamp(0.0, 1.0)
    };
    inner.left() + inner.width() * u as f32
}

fn value_to_y(val: f64, ymin: f64, ymax: f64, inner: egui::Rect) -> f32 {
    let u = ((val - ymin) / (ymax - ymin)).clamp(0.0, 1.0);
    inner.bottom() - inner.height() * u as f32
}
