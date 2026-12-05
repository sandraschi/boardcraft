//! Edit `sim_limits` and transient stop through `SetSimLimits`.

use boardcraft_core::manifest::SimLimit;
use boardcraft_core::{dispatch, BoardStore, Command};
use eframe::egui;

#[derive(Clone)]
struct LimitDraft {
    probe: String,
    min: String,
    max: String,
    unit: String,
}

impl LimitDraft {
    fn from_limit(l: &SimLimit) -> Self {
        Self {
            probe: l.probe.clone(),
            min: l.min.map(|v| v.to_string()).unwrap_or_default(),
            max: l.max.map(|v| v.to_string()).unwrap_or_default(),
            unit: if l.unit.is_empty() {
                "V".into()
            } else {
                l.unit.clone()
            },
        }
    }

    fn parse(&self) -> Result<SimLimit, String> {
        let probe = self.probe.trim().to_string();
        if probe.is_empty() {
            return Err("each limit needs a probe name (e.g. V(RECT_OUT))".into());
        }
        let min = parse_optional_f64(&self.min)?;
        let max = parse_optional_f64(&self.max)?;
        Ok(SimLimit {
            probe,
            min,
            max,
            unit: self.unit.trim().to_string(),
        })
    }
}

fn parse_optional_f64(s: &str) -> Result<Option<f64>, String> {
    let t = s.trim();
    if t.is_empty() {
        return Ok(None);
    }
    t.parse::<f64>()
        .map(Some)
        .map_err(|_| format!("invalid number: {t:?}"))
}

pub struct LimitsEditor {
    pub open: bool,
    project_id: Option<String>,
    rows: Vec<LimitDraft>,
    stop: String,
    status: String,
}

impl LimitsEditor {
    pub fn new() -> Self {
        Self {
            open: false,
            project_id: None,
            rows: Vec::new(),
            stop: String::new(),
            status: String::new(),
        }
    }

    pub fn open_for(&mut self, project_id: &str, store: &BoardStore) {
        self.project_id = Some(project_id.to_string());
        self.rows.clear();
        self.stop.clear();
        self.status.clear();
        if let Ok(p) = store.get_project(project_id) {
            self.rows = p.sim_limits.iter().map(LimitDraft::from_limit).collect();
            self.stop = p.sim_stop.clone().unwrap_or_default();
            if self.rows.is_empty() {
                self.rows.push(LimitDraft {
                    probe: String::new(),
                    min: String::new(),
                    max: String::new(),
                    unit: "V".into(),
                });
            }
        }
        self.open = true;
    }

    pub fn render(&mut self, ctx: &egui::Context, store: &BoardStore, on_saved: &mut dyn FnMut()) {
        if !self.open {
            return;
        }
        let mut save = false;
        let mut add_row = false;
        let mut remove_idx: Option<usize> = None;
        egui::Window::new("Simulation limits")
            .open(&mut self.open)
            .collapsible(false)
            .default_width(520.0)
            .show(ctx, |ui| {
                ui.label("Probes must match bspice tran signal names. Leave min or max empty for a one-sided bound.");
                ui.label("Changing limits clears an earlier simulation PASS until you run Spice tran again.");
                if !self.status.is_empty() {
                    ui.colored_label(egui::Color32::LIGHT_RED, &self.status);
                }
                egui::Grid::new("limits_editor_grid")
                    .num_columns(5)
                    .show(ui, |ui| {
                        ui.label("Probe");
                        ui.label("Min");
                        ui.label("Max");
                        ui.label("Unit");
                        ui.label("");
                        ui.end_row();
                        for (i, row) in self.rows.iter_mut().enumerate() {
                            ui.text_edit_singleline(&mut row.probe);
                            ui.text_edit_singleline(&mut row.min);
                            ui.text_edit_singleline(&mut row.max);
                            ui.text_edit_singleline(&mut row.unit);
                            if ui.small_button("Remove").clicked() {
                                remove_idx = Some(i);
                            }
                            ui.end_row();
                        }
                    });
                if ui.button("Add limit").clicked() {
                    add_row = true;
                }
                ui.horizontal(|ui| {
                    ui.label("Tran stop (e.g. 10m):");
                    ui.text_edit_singleline(&mut self.stop);
                });
                if ui.button("Save").clicked() {
                    save = true;
                }
            });
        if let Some(i) = remove_idx {
            if self.rows.len() > 1 {
                self.rows.remove(i);
            } else {
                self.rows[0] = LimitDraft {
                    probe: String::new(),
                    min: String::new(),
                    max: String::new(),
                    unit: "V".into(),
                };
            }
        }
        if add_row {
            self.rows.push(LimitDraft {
                probe: String::new(),
                min: String::new(),
                max: String::new(),
                unit: "V".into(),
            });
        }
        if save {
            self.try_save(store, on_saved);
        }
    }

    fn try_save(&mut self, store: &BoardStore, on_saved: &mut dyn FnMut()) {
        let Some(pid) = self.project_id.clone() else {
            self.status = "No project selected.".into();
            return;
        };
        let mut limits = Vec::new();
        for row in &self.rows {
            let lim = row.parse();
            match lim {
                Ok(l) if l.min.is_some() || l.max.is_some() => limits.push(l),
                Ok(_) => {}
                Err(e) => {
                    self.status = e;
                    return;
                }
            }
        }
        let stop = {
            let t = self.stop.trim();
            if t.is_empty() {
                None
            } else {
                Some(t.to_string())
            }
        };
        match dispatch(
            store,
            Command::SetSimLimits {
                project_id: pid,
                limits,
                stop,
            },
        ) {
            Ok(_) => {
                self.status.clear();
                self.open = false;
                on_saved();
            }
            Err(e) => self.status = e.to_string(),
        }
    }
}
