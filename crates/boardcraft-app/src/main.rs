#![forbid(unsafe_code)]

mod board_viz;
mod help_ui;
mod limits_ui;
mod shell;
mod sim_viz;

use board_viz::BoardViewMode;
use boardcraft_core::gates::evaluate_current;
use boardcraft_core::{
    board_extents_from_pcb, board_frame_from_pcb_text, default_db_path, default_tran_json_path,
    dispatch, load_board_mesh_glb, load_tran_plot, pad_anchors_from_pcb_text,
    paths::{pcb_path, resolve_project_root},
    preview_paths, probe_cursor_at, probe_local_xy, refresh_kicad_preview, stack_model_from_pcb,
    BoardFrame, BoardMesh, BoardStore, Command, GateStatus, HelpPanel, HelpTopic, PadAnchor,
    PcbStackModel, ProbeCursor, TranPlot, APP_VERSION,
};
use eframe::egui;
use shell::{apply_theme, menu_bar, sidebar, AppLocale, MenuActions, Workbench};
use std::path::{Path, PathBuf};

fn run_smoke() -> i32 {
    std::env::set_var("BOARDCRAFT_REPO_ROOT", repo_root_hint());
    let store = match BoardStore::open_in_memory() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("smoke: store: {e}");
            return 1;
        }
    };
    if store.load_embedded_demo().is_err() {
        eprintln!("smoke: demo load failed");
        return 1;
    }
    let projects = match store.list_projects() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("smoke: list: {e}");
            return 1;
        }
    };
    if projects.is_empty() {
        eprintln!("smoke: expected demo project");
        return 1;
    }
    // Smoke needs no KiCad and no bspice. It checks what must hold on any machine: every
    // demo evaluates to five gates, and none of them is green before a tool has run.
    for project in &projects {
        let evals = evaluate_current(project);
        if evals.len() != 5 {
            eprintln!(
                "smoke: {} evaluates to {} gates, expected 5",
                project.id,
                evals.len()
            );
            return 1;
        }
        if let Some(green) = evals
            .iter()
            .find(|e| matches!(e.status, GateStatus::Pass | GateStatus::Skipped))
        {
            eprintln!(
                "smoke: {} shows {} as {} before any tool ran",
                project.id,
                green.gate.as_str(),
                green.status.as_str()
            );
            return 1;
        }
    }
    eprintln!(
        "boardcraft-app smoke OK: store opens, {} demos load, 5 gates each, none green before a tool run (no tool was run)",
        projects.len()
    );
    0
}

/// `--screenshot <file.png>`: the app draws its own window, saves it and exits.
struct ShotPlan {
    out: PathBuf,
    frames: u32,
    requested: bool,
    /// Set by the backend's callback once the picture is saved (or saving failed).
    done: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

/// Frames to draw before the capture, so layout and the mesh have settled.
const SHOT_SETTLE_FRAMES: u32 = 10;

fn save_png(path: &Path, image: &egui::ColorImage) -> Result<(), String> {
    let w = u32::try_from(image.size[0]).map_err(|e| e.to_string())?;
    let h = u32::try_from(image.size[1]).map_err(|e| e.to_string())?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    image::save_buffer(path, image.as_raw(), w, h, image::ExtendedColorType::Rgba8)
        .map_err(|e| e.to_string())
}

fn arg_value(args: &[String], flag: &str) -> Option<String> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn repo_root_hint() -> String {
    if let Ok(cwd) = std::env::current_dir() {
        return cwd.display().to_string();
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .display()
        .to_string()
}

fn open_store(path: &Path) -> Option<BoardStore> {
    if let Ok(s) = BoardStore::open(path) {
        return Some(s);
    }
    BoardStore::open_in_memory().ok()
}

fn status_label(status: GateStatus) -> &'static str {
    match status {
        GateStatus::Pass => "PASS",
        GateStatus::Fail => "FAIL",
        GateStatus::Blocked => "BLOCKED",
        GateStatus::Skipped => "SKIP",
        GateStatus::Stale => "STALE",
        GateStatus::Unknown => "UNKNOWN",
    }
}

struct BoardCraftApp {
    store: BoardStore,
    selected_project: Option<String>,
    gate_text: String,
    status_line: String,
    toolchain_text: String,
    last_action: String,
    workbench: Workbench,
    help_open: bool,
    help_panel: HelpPanel,
    help_tab: HelpTopic,
    about_open: bool,
    licenses_open: bool,
    shortcuts_open: bool,
    command_palette_open: bool,
    import_open: bool,
    import_project_id: String,
    import_kicad_pro: String,
    import_replace: bool,
    locale: AppLocale,
    chat_input: String,
    chat_log: String,
    viz_project_key: Option<String>,
    tran_plot: Option<TranPlot>,
    stack_model: Option<PcbStackModel>,
    board_mesh: Option<BoardMesh>,
    board_view_mesh: bool,
    preview_step_path: Option<PathBuf>,
    board_frame: Option<BoardFrame>,
    pad_anchors: Vec<PadAnchor>,
    board_explode: f32,
    board_yaw_deg: f32,
    sim_scrub: f32,
    sim_playing: bool,
    limits_editor: limits_ui::LimitsEditor,
    sidebar_projects: Vec<(String, String)>,
    shot: Option<ShotPlan>,
}

impl BoardCraftApp {
    fn with_db(path: PathBuf) -> Option<Self> {
        std::env::set_var("BOARDCRAFT_REPO_ROOT", repo_root_hint());
        let store = open_store(&path)?;
        let selected_project = store
            .list_projects()
            .ok()
            .and_then(|v| v.first().map(|p| p.id.clone()));
        let mut app = Self {
            store,
            selected_project,
            gate_text: String::new(),
            status_line: format!("BoardCraft v{APP_VERSION} (Tier 3)"),
            toolchain_text: String::new(),
            last_action: String::new(),
            workbench: Workbench::Gates,
            help_open: false,
            help_panel: HelpPanel::Operator,
            help_tab: HelpTopic::GetStarted,
            about_open: false,
            licenses_open: false,
            shortcuts_open: false,
            command_palette_open: false,
            import_open: false,
            import_project_id: String::new(),
            import_kicad_pro: String::new(),
            import_replace: false,
            locale: AppLocale::English,
            chat_input: String::new(),
            chat_log: "Assistant: select a model in Tier 3; chat sends are disabled until then.\n"
                .into(),
            viz_project_key: None,
            tran_plot: None,
            stack_model: None,
            board_mesh: None,
            board_view_mesh: true,
            preview_step_path: None,
            board_frame: None,
            pad_anchors: Vec::new(),
            board_explode: 0.55,
            board_yaw_deg: 28.0,
            sim_scrub: 0.0,
            sim_playing: false,
            limits_editor: limits_ui::LimitsEditor::new(),
            sidebar_projects: Vec::new(),
            shot: None,
        };
        app.refresh_sidebar_projects();
        app.refresh_toolchain_probe();
        app.refresh_gates();
        Some(app)
    }

    fn refresh_sidebar_projects(&mut self) {
        self.sidebar_projects = self
            .store
            .list_projects()
            .map(|list| list.into_iter().map(|p| (p.id, p.display_name)).collect())
            .unwrap_or_default();
    }

    fn project_id(&self) -> Option<String> {
        self.selected_project.clone()
    }

    fn refresh_toolchain_probe(&mut self) {
        match dispatch(&self.store, Command::ProbeToolchain) {
            Ok(v) => {
                self.toolchain_text = serde_json::to_string_pretty(&v)
                    .unwrap_or_else(|_| format!("{{\"raw\":{}}}", v));
            }
            Err(e) => self.toolchain_text = format!("probe error: {e}"),
        }
    }

    fn refresh_gates(&mut self) {
        let Some(id) = self.project_id() else {
            self.gate_text = "No project loaded.".into();
            return;
        };
        match dispatch(
            &self.store,
            Command::EvaluateGates {
                project_id: id.clone(),
            },
        ) {
            Ok(v) => {
                self.gate_text = serde_json::to_string_pretty(&v)
                    .unwrap_or_else(|_| format!("{{\"raw\":{}}}", v));
            }
            Err(e) => self.gate_text = format!("Error: {e}"),
        }
    }

    fn run_cmd(&mut self, cmd: Command) {
        match dispatch(&self.store, cmd) {
            Ok(v) => {
                self.last_action = serde_json::to_string_pretty(&v).unwrap_or_else(|_| "ok".into());
            }
            Err(e) => self.last_action = format!("Error: {e}"),
        }
        self.viz_project_key = None;
        self.refresh_gates();
        self.refresh_toolchain_probe();
    }

    fn refresh_viz_cache(&mut self) {
        let Some(pid) = self.project_id() else {
            self.viz_project_key = None;
            self.tran_plot = None;
            self.stack_model = None;
            self.board_mesh = None;
            self.preview_step_path = None;
            self.board_frame = None;
            self.pad_anchors.clear();
            return;
        };
        if self.viz_project_key.as_deref() == Some(pid.as_str()) {
            return;
        }
        let Ok(project) = self.store.get_project(&pid) else {
            return;
        };
        let tran_path = default_tran_json_path(&pid);
        self.tran_plot = load_tran_plot(&tran_path).ok();
        // No stand-in board: without a PCB and an outline there is nothing to draw.
        self.stack_model = None;
        self.board_mesh = None;
        self.preview_step_path = None;
        self.board_frame = None;
        self.pad_anchors.clear();
        if let Some(pcb_rel) = &project.board_pcb_relpath {
            let root = resolve_project_root(&project.root_path);
            let pcb = pcb_path(&root, pcb_rel);
            if let Ok(text) = std::fs::read_to_string(&pcb) {
                self.board_frame = board_frame_from_pcb_text(&text);
                self.pad_anchors = pad_anchors_from_pcb_text(&text);
            }
            self.stack_model = board_extents_from_pcb(&pcb)
                .map(|e| stack_model_from_pcb(e.width_mm, e.height_mm, e.thickness_mm));
            if refresh_kicad_preview(&pcb, &pid).is_ok() {
                let paths = preview_paths(&pid);
                self.preview_step_path = Some(paths.step.clone());
                self.board_mesh = load_board_mesh_glb(&paths.glb).ok();
            }
        }
        if self.board_mesh.is_some() {
            self.board_view_mesh = true;
        }
        self.viz_project_key = Some(pid);
    }

    fn probe_pulse(&self) -> f32 {
        (self.sim_scrub * std::f32::consts::TAU * 2.0).sin() * 0.5 + 0.5
    }

    fn active_probe(&self, limits: &[boardcraft_core::manifest::SimLimit]) -> Option<ProbeCursor> {
        let plot = self.tran_plot.as_ref()?;
        probe_cursor_at(plot, limits, self.sim_scrub)
    }

    fn handle_menus(&mut self, actions: &mut MenuActions) {
        if actions.load_demo {
            let _ = dispatch(&self.store, Command::LoadDemoData);
            self.refresh_sidebar_projects();
            if let Ok(list) = self.store.list_projects() {
                self.selected_project = list.first().map(|p| p.id.clone());
            }
            self.viz_project_key = None;
            self.refresh_gates();
        }
        if actions.edit_limits {
            if let Some(id) = self.project_id() {
                self.limits_editor.open_for(&id, &self.store);
            } else {
                self.last_action = "Load a project before editing limits.".into();
            }
        }
        if actions.re_probe {
            self.refresh_gates();
            self.refresh_toolchain_probe();
        }
        if let Some(id) = self.project_id() {
            if actions.tier1 {
                self.run_cmd(Command::RunTier1Walkthrough {
                    project_id: id.clone(),
                });
            }
            if actions.tier2 {
                self.run_cmd(Command::RunTier2Walkthrough {
                    project_id: id.clone(),
                });
            }
            if actions.erc {
                self.run_cmd(Command::RunErc {
                    project_id: id.clone(),
                });
            }
            if actions.spice_import {
                self.run_cmd(Command::RunSpiceImport {
                    project_id: id.clone(),
                });
            }
            if actions.spice_tran {
                self.run_cmd(Command::RunSpiceTran {
                    project_id: id.clone(),
                });
            }
            if actions.drc {
                self.run_cmd(Command::RunDrc {
                    project_id: id.clone(),
                });
            }
            if actions.gerbers {
                self.run_cmd(Command::RunGerbers {
                    project_id: id.clone(),
                });
            }
        }
        if actions.help_center {
            self.help_open = true;
        }
        if actions.shortcuts {
            self.shortcuts_open = true;
        }
        if actions.licenses {
            self.licenses_open = true;
        }
        if actions.about {
            self.about_open = true;
        }
        if actions.command_palette {
            self.command_palette_open = true;
        }
        if actions.import_kicad {
            self.import_open = true;
        }
        if let Some(loc) = actions.locale {
            self.locale = loc;
        }
        *actions = MenuActions::default();
    }

    fn render_workbench(&mut self, ui: &mut egui::Ui) {
        match self.workbench {
            Workbench::Gates => self.render_gates(ui),
            Workbench::Schematic => self.render_schematic(ui),
            Workbench::Simulation => self.render_simulation(ui),
            Workbench::Board => self.render_board(ui),
            Workbench::Fabrication => self.render_fabrication(ui),
            Workbench::Assistant => self.render_assistant(ui),
        }
    }

    fn render_gates(&mut self, ui: &mut egui::Ui) {
        ui.heading("Gates workbench");
        if let Some(id) = self.project_id() {
            ui.label(format!("Project: {id}"));
        }
        if !self.last_action.is_empty() {
            ui.label("Last action:");
            ui.monospace(&self.last_action);
        }
        ui.separator();
        if let (Some(_id), Some(project)) = (
            self.project_id(),
            self.project_id()
                .as_ref()
                .and_then(|pid| self.store.get_project(pid).ok()),
        ) {
            let evals = evaluate_current(&project);
            egui::Grid::new("gate_grid").show(ui, |ui| {
                ui.label("Gate");
                ui.label("Status");
                ui.label("Message");
                ui.end_row();
                for ev in evals {
                    ui.label(ev.gate.as_str());
                    ui.colored_label(
                        match ev.status {
                            GateStatus::Pass => egui::Color32::LIGHT_GREEN,
                            GateStatus::Fail => egui::Color32::LIGHT_RED,
                            GateStatus::Blocked => egui::Color32::YELLOW,
                            GateStatus::Skipped => egui::Color32::GRAY,
                            GateStatus::Stale => egui::Color32::from_rgb(234, 120, 20),
                            _ => egui::Color32::GRAY,
                        },
                        status_label(ev.status),
                    );
                    ui.label(&ev.message);
                    ui.end_row();
                }
            });
        }
        ui.separator();
        ui.collapsing("Raw gate JSON", |ui| {
            ui.add(
                egui::TextEdit::multiline(&mut self.gate_text)
                    .font(egui::TextStyle::Monospace)
                    .desired_width(f32::INFINITY)
                    .desired_rows(10),
            );
        });
    }

    fn render_schematic(&mut self, ui: &mut egui::Ui) {
        ui.heading("Schematic");
        if let (Some(_id), Some(project)) = (
            self.project_id(),
            self.project_id()
                .as_ref()
                .and_then(|pid| self.store.get_project(pid).ok()),
        ) {
            ui.label(format!(
                "Schematic: {}/{}",
                project.root_path, project.schematic_relpath
            ));
            let rec = project.gate(boardcraft_core::manifest::GateId::SchematicErc);
            ui.label(format!(
                "ERC gate: {} - {}",
                rec.status.as_str(),
                rec.message
            ));
        } else {
            ui.label("Load a project from File > Load demo.");
        }
    }

    fn render_simulation(&mut self, ui: &mut egui::Ui) {
        ui.heading("Simulation");
        self.refresh_viz_cache();
        if let (Some(_id), Some(project)) = (
            self.project_id(),
            self.project_id()
                .as_ref()
                .and_then(|pid| self.store.get_project(pid).ok()),
        ) {
            sim_viz::render_tran_animation(
                ui,
                self.tran_plot.as_ref(),
                &project.sim_limits,
                &mut self.sim_scrub,
                &mut self.sim_playing,
            );
            ui.separator();
            if let Some(import) = &project.sim_import {
                ui.label(format!(
                    "Import: {} components, matched {} ({} low confidence), unmatched {}, skipped {}, errors {}",
                    import.components,
                    import.matched,
                    import.low_confidence,
                    import.unmatched,
                    import.skipped,
                    import.errors
                ));
            }
            if let Some(bsc) = &project.spice_bsc_relpath {
                ui.monospace(format!("BSC: {bsc}"));
            }
            ui.label("Sim limits:");
            egui::Grid::new("sim_limits").show(ui, |ui| {
                ui.label("Probe");
                ui.label("Min");
                ui.label("Max");
                ui.end_row();
                for lim in &project.sim_limits {
                    ui.label(&lim.probe);
                    ui.label(lim.min.map_or("-".into(), |v| v.to_string()));
                    ui.label(lim.max.map_or("-".into(), |v| v.to_string()));
                    ui.end_row();
                }
            });
        }
    }

    fn render_board(&mut self, ui: &mut egui::Ui) {
        ui.heading("Board");
        self.refresh_viz_cache();
        if let (Some(_id), Some(project)) = (
            self.project_id(),
            self.project_id()
                .as_ref()
                .and_then(|pid| self.store.get_project(pid).ok()),
        ) {
            match &project.board_pcb_relpath {
                Some(pcb) => {
                    ui.label(format!("PCB: {}/{}", project.root_path, pcb));
                }
                None => {
                    ui.label(
                        "Schematic-only project: no board to show until a .kicad_pcb is linked.",
                    );
                }
            }
            if project.board_pcb_relpath.is_some() && self.stack_model.is_none() {
                ui.label("This PCB has no board outline on Edge.Cuts (or could not be read), so its size is unknown and nothing is drawn.");
            }
            if let Some(model) = self.stack_model.as_ref() {
                ui.horizontal(|ui| {
                    ui.add(egui::Slider::new(&mut self.board_explode, 0.0..=1.0).text("Explode"));
                    ui.add(egui::Slider::new(&mut self.board_yaw_deg, -60.0..=60.0).text("Yaw"));
                    let mesh_ok = self.board_mesh.is_some();
                    ui.add_enabled(
                        mesh_ok,
                        egui::Checkbox::new(&mut self.board_view_mesh, "3D GLB mesh"),
                    );
                });
                let mode = if self.board_view_mesh && self.board_mesh.is_some() {
                    BoardViewMode::MeshGlb
                } else {
                    BoardViewMode::ExplodedLayers
                };
                let probe = self.active_probe(&project.sim_limits);
                let probe_point = probe.as_ref().and_then(|p| {
                    let frame = self.board_frame.as_ref()?;
                    let local = probe_local_xy(&p.probe, frame, &self.pad_anchors)?;
                    Some(board_viz::ProbePoint {
                        board_x_mm: frame.center_x + local[0],
                        board_y_mm: frame.center_y + local[1],
                    })
                });
                let board_center = self
                    .board_frame
                    .as_ref()
                    .map(|f| [f.center_x, f.center_y])
                    .unwrap_or([0.0, 0.0]);
                let pulse = self.probe_pulse();
                let step = self.preview_step_path.as_deref();
                let response = board_viz::render_board_viewport(
                    ui,
                    mode,
                    model,
                    board_center,
                    self.board_mesh.as_ref(),
                    self.board_explode,
                    self.board_yaw_deg,
                    probe.as_ref(),
                    probe_point,
                    pulse,
                    step,
                );
                self.board_yaw_deg = board_viz::board_drag_yaw(&response, self.board_yaw_deg);
            }
            let rec = project.gate(boardcraft_core::manifest::GateId::LayoutDrc);
            ui.label(format!(
                "DRC gate: {} - {}",
                rec.status.as_str(),
                rec.message
            ));
        }
    }

    fn render_fabrication(&mut self, ui: &mut egui::Ui) {
        ui.heading("Fabrication");
        if let (Some(_id), Some(project)) = (
            self.project_id(),
            self.project_id()
                .as_ref()
                .and_then(|pid| self.store.get_project(pid).ok()),
        ) {
            if let Some(dir) = &project.gerber_dir {
                ui.monospace(format!("Gerbers: {dir}"));
            } else {
                ui.label("Gerbers not exported yet. Commands > Export gerbers when a PCB exists.");
            }
            let rec = project.gate(boardcraft_core::manifest::GateId::FabricationBom);
            ui.label(format!(
                "Fab gate: {} - {}",
                rec.status.as_str(),
                rec.message
            ));
        }
    }

    fn render_assistant(&mut self, ui: &mut egui::Ui) {
        ui.heading("Assistant");
        ui.label(&self.chat_log);
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.chat_input);
            if ui.button("Send").clicked() {
                if self.chat_input.trim().is_empty() {
                    return;
                }
                let _msg = self.chat_input.clone();
                self.chat_input.clear();
                self.chat_log.push_str("\nUser: ");
                self.chat_log.push_str(&_msg);
                self.chat_log
                    .push_str("\nAssistant: No model selected. Configure chat in Tier 3.\n");
            }
        });
    }

    fn render_import_dialog(&mut self, ctx: &egui::Context) {
        if !self.import_open {
            return;
        }
        let mut register = false;
        egui::Window::new("Import KiCad project")
            .open(&mut self.import_open)
            .collapsible(false)
            .show(ctx, |ui| {
                ui.label("Path to a .kicad_pro, a bare .kicad_pcb, or the project folder:");
                ui.text_edit_singleline(&mut self.import_kicad_pro);
                ui.label("Project id (lowercase, e.g. my-psu-01):");
                ui.text_edit_singleline(&mut self.import_project_id);
                ui.checkbox(
                    &mut self.import_replace,
                    "Replace a project that already has this id (discards its gates, limits and waivers)",
                );
                ui.label("BoardCraft only reads the project folder. Set BOARDCRAFT_AUTOMATION_READ_ROOT to restrict imports to one tree.");
                if ui.button("Register").clicked() {
                    register = true;
                }
                if self.last_action.starts_with("Error:") {
                    ui.colored_label(egui::Color32::from_rgb(220, 38, 38), &self.last_action);
                }
            });
        if register {
            let project_id = self.import_project_id.trim().to_string();
            let kicad_pro_path = self.import_kicad_pro.trim().trim_matches('"').to_string();
            // The person typed this path at their own desk, so the folder they point at is
            // the read root, unless an administrator pinned one in the environment.
            let read_root = std::env::var("BOARDCRAFT_AUTOMATION_READ_ROOT")
                .ok()
                .filter(|s| !s.trim().is_empty())
                .or_else(|| {
                    let typed = Path::new(&kicad_pro_path);
                    let folder = if typed.is_dir() {
                        Some(typed)
                    } else {
                        typed.parent()
                    };
                    folder.map(|f| f.display().to_string())
                });
            self.run_cmd(Command::ImportKiCadProject {
                project_id: project_id.clone(),
                kicad_pro_path,
                display_name: None,
                read_root,
                replace: self.import_replace,
            });
            self.refresh_sidebar_projects();
            // Close and switch only when the import went through; a refusal stays on screen.
            let imported = !self.last_action.starts_with("Error:");
            if imported {
                self.selected_project = Some(project_id);
                self.viz_project_key = None;
                self.refresh_gates();
                self.import_open = false;
                self.import_replace = false;
            }
        }
    }
}

impl eframe::App for BoardCraftApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let mut menu_actions = MenuActions::default();
        egui::Panel::top("boardcraft_menubar").show(ui, |ui| {
            menu_bar(ui, &mut menu_actions);
        });

        if let Some(theme) = menu_actions.theme.take() {
            apply_theme(ui.ctx(), theme);
        }
        if ui.input(|i| i.key_pressed(egui::Key::F1)) {
            self.help_open = true;
        }
        // Ctrl + mouse wheel (and pinch) zooms the whole window.
        let zoom = ui.input(|i| i.zoom_delta());
        if (zoom - 1.0).abs() > 1e-4 {
            let ctx = ui.ctx();
            ctx.set_zoom_factor((ctx.zoom_factor() * zoom).clamp(0.5, 3.0));
        }
        if ui.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::K)) {
            self.command_palette_open = true;
        }

        let prev_project = self.selected_project.clone();
        egui::Panel::left("boardcraft_sidebar").show(ui, |ui| {
            sidebar(
                ui,
                &mut self.workbench,
                &self.sidebar_projects,
                &mut self.selected_project,
            );
            ui.separator();
            ui.heading("Toolchain");
            ui.label("KICAD_CLI_PATH / BSPICE_PATH");
            ui.add(
                egui::TextEdit::multiline(&mut self.toolchain_text)
                    .font(egui::TextStyle::Monospace)
                    .desired_rows(8)
                    .desired_width(f32::INFINITY),
            );
            if ui.button("Re-probe").clicked() {
                self.refresh_toolchain_probe();
            }
        });

        if prev_project != self.selected_project {
            self.viz_project_key = None;
            self.refresh_gates();
        }
        ui.label(format!("{} | {}", self.status_line, self.locale.label()));
        self.handle_menus(&mut menu_actions);
        self.render_workbench(ui);
        let mut limits_saved = false;
        self.limits_editor
            .render(ui.ctx(), &self.store, &mut || limits_saved = true);
        if limits_saved {
            self.viz_project_key = None;
            self.refresh_gates();
            self.last_action = "Simulation limits saved.".into();
        }

        help_ui::render_help_center(
            ui.ctx(),
            &mut self.help_open,
            &mut self.help_panel,
            &mut self.help_tab,
        );
        help_ui::render_about(ui.ctx(), &mut self.about_open);
        help_ui::render_licenses(ui.ctx(), &mut self.licenses_open);
        help_ui::render_shortcuts(ui.ctx(), &mut self.shortcuts_open);
        help_ui::render_command_palette(ui.ctx(), &mut self.command_palette_open);
        self.render_import_dialog(ui.ctx());
        self.drive_screenshot(ui.ctx());
    }
}

impl BoardCraftApp {
    /// Screenshot mode: draw a few frames, ask the backend for the frame, save it, close.
    fn drive_screenshot(&mut self, ctx: &egui::Context) {
        let Some(shot) = self.shot.as_mut() else {
            return;
        };
        use std::sync::atomic::Ordering;
        if shot.done.load(Ordering::SeqCst) {
            self.shot = None;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        shot.frames += 1;
        if shot.frames >= SHOT_SETTLE_FRAMES && !shot.requested {
            shot.requested = true;
            let out = shot.out.clone();
            let done = shot.done.clone();
            ctx.request_screenshot(move |image| {
                match save_png(&out, &image) {
                    Ok(()) => eprintln!(
                        "screenshot: {} ({} x {})",
                        out.display(),
                        image.size[0],
                        image.size[1]
                    ),
                    Err(e) => eprintln!("screenshot failed: {e}"),
                }
                done.store(true, Ordering::SeqCst);
            });
        }
        ctx.request_repaint();
    }

    /// Apply the `--project`, `--workbench`, `--view`, `--scrub` and `--run` options.
    fn apply_cli_view(&mut self, args: &[String]) -> Result<(), String> {
        if let Some(id) = arg_value(args, "--project") {
            self.store
                .get_project(&id)
                .map_err(|e| format!("--project {id}: {e}"))?;
            self.selected_project = Some(id);
            self.viz_project_key = None;
        }
        if let Some(name) = arg_value(args, "--workbench") {
            self.workbench = Workbench::ALL
                .iter()
                .copied()
                .find(|w| w.label().eq_ignore_ascii_case(&name))
                .ok_or_else(|| format!("--workbench {name}: unknown workbench"))?;
        }
        match arg_value(args, "--view").as_deref() {
            None | Some("mesh") => {}
            Some("stack") => self.board_view_mesh = false,
            Some(other) => return Err(format!("--view {other}: expected mesh or stack")),
        }
        if let Some(s) = arg_value(args, "--scrub") {
            let v: f32 = s
                .parse()
                .map_err(|_| format!("--scrub {s}: not a number"))?;
            self.sim_scrub = v.clamp(0.0, 1.0);
        }
        // --run: run the real tools first, so the picture shows real results.
        if args.iter().any(|a| a == "--run") {
            if let Some(id) = self.project_id() {
                self.run_cmd(Command::RunTier2Walkthrough {
                    project_id: id.clone(),
                });
                self.run_cmd(Command::RunGerbers { project_id: id });
            }
        }
        self.refresh_gates();
        Ok(())
    }
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--smoke" || a == "--smoke-test") {
        std::process::exit(run_smoke());
    }

    let mut db_path = default_db_path();
    let mut idx = 1;
    while idx < args.len() {
        if args[idx] == "--db" && idx + 1 < args.len() {
            db_path = PathBuf::from(&args[idx + 1]);
            idx += 2;
        } else {
            idx += 1;
        }
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1120.0, 780.0])
            .with_title(format!("BoardCraft v{APP_VERSION}")),
        ..Default::default()
    };

    let shot_out = arg_value(&args, "--screenshot").map(PathBuf::from);
    if let Some(out) = &shot_out {
        // An older picture must not pass for this run's.
        if out.is_file() && std::fs::remove_file(out).is_err() {
            eprintln!("screenshot: cannot replace {}", out.display());
            std::process::exit(1);
        }
    }
    let theme = match arg_value(&args, "--theme").as_deref() {
        Some("light") => Some(shell::ThemeChoice::Light),
        Some("dark") => Some(shell::ThemeChoice::Dark),
        _ => None,
    };
    let shot_for_app = shot_out.clone();
    let cli_args = args.clone();

    let ran = eframe::run_native(
        "BoardCraft",
        options,
        Box::new(move |cc| {
            let mut app = BoardCraftApp::with_db(db_path).ok_or_else(|| {
                eframe::Error::AppCreation("failed to open boardcraft store".into())
            })?;
            if let Some(theme) = theme {
                apply_theme(&cc.egui_ctx, theme);
            }
            app.apply_cli_view(&cli_args)
                .map_err(|e| eframe::Error::AppCreation(e.into()))?;
            app.shot = shot_for_app.map(|out| ShotPlan {
                out,
                frames: 0,
                requested: false,
                done: Default::default(),
            });
            Ok(Box::new(app) as Box<dyn eframe::App>)
        }),
    );
    if let Some(out) = shot_out {
        if ran.is_err() || !out.is_file() {
            eprintln!("screenshot: no picture was written to {}", out.display());
            std::process::exit(1);
        }
    }
    ran
}
