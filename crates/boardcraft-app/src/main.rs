#![forbid(unsafe_code)]

mod board_viz;
mod catalog_ui;
mod chat_assistant;
mod desk;
mod help_ui;
mod limits_ui;
mod locale;
mod onboarding;
mod shell;
mod sim_viz;
mod studio;

use board_viz::BoardViewMode;
use boardcraft_core::gates::evaluate_current;
use boardcraft_core::manifest::{BoardProject, GateId};
use boardcraft_core::paths::shorten_home;
use boardcraft_core::violations::{self, Violation};
use boardcraft_core::{
    board_extents_from_pcb, board_frame_from_pcb_text, default_db_path, default_tran_json_path,
    dispatch, load_board_mesh_glb, load_tran_plot, pad_anchors_from_pcb_text,
    paths::{pcb_path, resolve_project_root, schematic_path},
    preview_paths, probe_cursor_at, probe_local_xy, refresh_board_layer_plot,
    refresh_kicad_preview, refresh_schematic_plots, stack_model_from_pcb, BoardFrame, BoardMesh,
    BoardStore, Command, GateStatus, HelpTopic, PadAnchor, PcbStackModel, PlotSheet, ProbeCursor,
    TranPlot, APP_VERSION, BOARD_LAYERS,
};
use eframe::egui;
use shell::{
    apply_theme, menu_bar, sidebar, AppLocale, DeskChrome, MenuActions, ThemeChoice, Workbench,
};
use std::collections::HashMap;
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
    match dispatch(
        &store,
        Command::SearchCatalog {
            query: "coldfire".into(),
            sources: vec!["kicad_demos".into()],
            page: Some(1),
            page_size: Some(20),
        },
    ) {
        Ok(v) => {
            let count = v.get("count").and_then(|n| n.as_u64()).unwrap_or(0);
            let errors = v
                .get("source_errors")
                .and_then(|e| e.as_array())
                .map(|a| a.len())
                .unwrap_or(0);
            if count == 0 && errors == 0 {
                eprintln!("smoke: catalog search for coldfire in KiCad demos returned nothing");
                return 1;
            }
        }
        Err(e) => {
            eprintln!("smoke: catalog search: {e}");
            return 1;
        }
    }
    eprintln!(
        "boardcraft-app smoke OK: store opens, {} demos load, 5 gates each, none green before a tool run, catalog search ran (no tool was run)",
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

fn load_png_texture(ctx: &egui::Context, path: &Path) -> Result<egui::TextureHandle, String> {
    let image = image::open(path).map_err(|e| e.to_string())?;
    let rgba = image.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    let color = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
    Ok(ctx.load_texture(
        path.display().to_string(),
        color,
        egui::TextureOptions::LINEAR,
    ))
}

fn save_png(path: &Path, image: &egui::ColorImage) -> Result<(), String> {
    let w = u32::try_from(image.size[0]).map_err(|e| e.to_string())?;
    let h = u32::try_from(image.size[1]).map_err(|e| e.to_string())?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    image::save_buffer(path, image.as_raw(), w, h, image::ExtendedColorType::Rgba8)
        .map_err(|e| e.to_string())
}

/// Status colours that stay readable on both themes (pale green or yellow on white
/// is not).
fn status_colour(status: GateStatus, dark: bool) -> egui::Color32 {
    let (on_dark, on_light) = match status {
        GateStatus::Pass => ((134, 239, 172), (21, 128, 61)),
        GateStatus::Fail => ((252, 165, 165), (185, 28, 28)),
        GateStatus::Blocked => ((253, 224, 71), (133, 77, 14)),
        GateStatus::Stale => ((251, 146, 60), (194, 65, 12)),
        _ => ((203, 213, 225), (71, 85, 105)),
    };
    let (r, g, b) = if dark { on_dark } else { on_light };
    egui::Color32::from_rgb(r, g, b)
}

/// One gate as the user must see it: evaluated against the files as they are now (so
/// stale and blocked show up), with the home folder shortened.
fn gate_line(project: &BoardProject, gate: GateId, locale: AppLocale) -> String {
    evaluate_current(project)
        .into_iter()
        .find(|e| e.gate == gate)
        .map(|e| {
            format!(
                "{}: {} - {}",
                gate.as_str(),
                locale.status_label(e.status),
                locale.gate_message(&shorten_home(&e.message))
            )
        })
        .unwrap_or_default()
}

/// Files of the fabrication pack folder with their sizes, by name.
fn pack_files(dir: &Path) -> Vec<(String, u64)> {
    let mut files: Vec<(String, u64)> = std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .filter(|e| e.path().is_file())
                .filter_map(|e| {
                    let len = e.metadata().ok()?.len();
                    Some((e.file_name().to_string_lossy().into_owned(), len))
                })
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    files
}

/// The entries of the last ERC or DRC report. `loaded` is `None` when no report exists.
fn render_violations(
    ui: &mut egui::Ui,
    id: &str,
    tool: &str,
    loaded: Option<boardcraft_core::Result<Vec<Violation>>>,
) {
    let list = match loaded {
        None => {
            ui.label(format!(
                "No {tool} report yet. Run {tool} from the Commands menu."
            ));
            return;
        }
        Some(Err(e)) => {
            ui.colored_label(
                egui::Color32::from_rgb(220, 38, 38),
                shorten_home(&format!("The {tool} report cannot be read: {e}")),
            );
            return;
        }
        Some(Ok(list)) => list,
    };
    let failing = list.iter().filter(|v| v.fails_gate()).count();
    ui.label(format!(
        "Last {tool} report: {} entries, {failing} of them fail the gate. KiCad writes these texts in its own language.",
        list.len()
    ));
    if list.is_empty() {
        return;
    }
    egui::ScrollArea::vertical()
        .id_salt(id)
        .max_height(260.0)
        .show(ui, |ui| {
            for v in &list {
                let (tag, colour) = if v.fails_gate() {
                    ("FAILS", egui::Color32::from_rgb(220, 38, 38))
                } else {
                    ("warning", egui::Color32::from_rgb(202, 138, 4))
                };
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(colour, tag);
                    ui.monospace(format!("{} / {}", v.source.label(), v.kind));
                    ui.label(&v.description);
                });
                for item in &v.items {
                    ui.label(format!("      {item}"));
                }
            }
        });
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

fn status_label(status: GateStatus, locale: AppLocale) -> &'static str {
    locale.status_label(status)
}

struct BoardCraftApp {
    store: BoardStore,
    selected_project: Option<String>,
    gate_text: String,
    status_line: String,
    toolchain_error: Option<String>,
    last_action: String,
    workbench: Workbench,
    help_open: bool,
    help_tab: HelpTopic,
    about_open: bool,
    licenses_open: bool,
    shortcuts_open: bool,
    shortcut_filter: String,
    command_palette_open: bool,
    import_open: bool,
    import_project_id: String,
    import_kicad_pro: String,
    import_replace: bool,
    import_error: Option<String>,
    locale: AppLocale,
    palette_filter: String,
    /// Actions chosen in the command palette; they run at the start of the next frame.
    pending_actions: MenuActions,
    chat: chat_assistant::ChatAssistant,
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
    schematic_sheets: Vec<PlotSheet>,
    schematic_sheet: usize,
    schematic_plot_key: Option<String>,
    board_layer: String,
    board_layer_png: Option<PathBuf>,
    board_plot_key: Option<String>,
    plot_error: Option<String>,
    plot_textures: HashMap<String, egui::TextureHandle>,
    shot: Option<ShotPlan>,
    db_path: PathBuf,
    toolchain_probe: serde_json::Value,
    welcome_open: bool,
    wizard_open: bool,
    wizard_step: usize,
    chrome: studio::StudioChrome,
    catalog: catalog_ui::CatalogState,
}

impl BoardCraftApp {
    fn with_db(path: PathBuf) -> Option<Self> {
        std::env::set_var("BOARDCRAFT_REPO_ROOT", repo_root_hint());
        let store = open_store(&path)?;
        let selected_project = store
            .list_projects()
            .ok()
            .and_then(|v| v.first().map(|p| p.id.clone()));
        let chat = chat_assistant::ChatAssistant::new(selected_project.clone());
        let mut app = Self {
            store,
            selected_project,
            gate_text: String::new(),
            status_line: format!("BoardCraft v{APP_VERSION} (Tier 3)"),
            toolchain_error: None,
            last_action: String::new(),
            workbench: Workbench::Dashboard,
            help_open: false,
            help_tab: HelpTopic::GetStarted,
            about_open: false,
            licenses_open: false,
            shortcuts_open: false,
            shortcut_filter: String::new(),
            command_palette_open: false,
            import_open: false,
            import_project_id: String::new(),
            import_kicad_pro: String::new(),
            import_replace: false,
            import_error: None,
            locale: AppLocale::default(),
            palette_filter: String::new(),
            pending_actions: MenuActions::default(),
            chat,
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
            schematic_sheets: Vec::new(),
            schematic_sheet: 0,
            schematic_plot_key: None,
            board_layer: "F.Cu".into(),
            board_layer_png: None,
            board_plot_key: None,
            plot_error: None,
            plot_textures: HashMap::new(),
            shot: None,
            db_path: path,
            toolchain_probe: serde_json::Value::Null,
            welcome_open: false,
            wizard_open: false,
            wizard_step: 0,
            chrome: studio::StudioChrome::load(),
            catalog: catalog_ui::CatalogState::default(),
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
                self.toolchain_probe = v;
                self.toolchain_error = None;
            }
            Err(e) => {
                self.toolchain_probe = serde_json::Value::Null;
                self.toolchain_error = Some(shorten_home(&format!("probe error: {e}")));
            }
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
                self.gate_text = shorten_home(
                    &serde_json::to_string_pretty(&v)
                        .unwrap_or_else(|_| format!("{{\"raw\":{}}}", v)),
                );
            }
            Err(e) => self.gate_text = format!("Error: {e}"),
        }
    }

    fn run_cmd(&mut self, cmd: Command) {
        match dispatch(&self.store, cmd) {
            Ok(v) => {
                self.last_action =
                    shorten_home(&serde_json::to_string_pretty(&v).unwrap_or_else(|_| "ok".into()));
            }
            Err(e) => self.last_action = shorten_home(&format!("Error: {e}")),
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
        // The mesh/stack choice is the user's (checkbox, or --view): it is not reset here.
        self.viz_project_key = Some(pid);
        self.schematic_plot_key = None;
        self.board_plot_key = None;
        self.plot_textures.clear();
    }

    fn refresh_schematic_view(&mut self, project: &BoardProject) {
        if self.schematic_plot_key.as_deref() == Some(project.id.as_str()) {
            return;
        }
        self.plot_error = None;
        self.schematic_sheets.clear();
        self.schematic_sheet = 0;
        self.plot_textures.clear();
        let root = resolve_project_root(&project.root_path);
        let sch = schematic_path(&root, &project.schematic_relpath);
        match refresh_schematic_plots(&sch, &project.id) {
            Ok(sheets) => {
                self.schematic_sheets = sheets;
                self.schematic_plot_key = Some(project.id.clone());
            }
            Err(e) => {
                self.plot_error = Some(e.to_string());
                self.schematic_plot_key = Some(project.id.clone());
            }
        }
    }

    fn refresh_board_layer_view(&mut self, project: &BoardProject) {
        let key = format!("{}:{}", project.id, self.board_layer);
        if self.board_plot_key.as_deref() == Some(key.as_str()) {
            return;
        }
        self.plot_error = None;
        self.board_layer_png = None;
        self.plot_textures.clear();
        let Some(pcb_rel) = &project.board_pcb_relpath else {
            self.board_plot_key = Some(key);
            return;
        };
        let root = resolve_project_root(&project.root_path);
        let pcb = pcb_path(&root, pcb_rel);
        match refresh_board_layer_plot(&pcb, &project.id, &self.board_layer) {
            Ok(png) => {
                self.board_layer_png = Some(png);
                self.board_plot_key = Some(key);
            }
            Err(e) => {
                self.plot_error = Some(e.to_string());
                self.board_plot_key = Some(key);
            }
        }
    }

    fn show_plot_image(&mut self, ui: &mut egui::Ui, png: &Path) {
        let key = png.display().to_string();
        if !self.plot_textures.contains_key(&key) {
            match load_png_texture(ui.ctx(), png) {
                Ok(tex) => {
                    self.plot_textures.insert(key.clone(), tex);
                }
                Err(e) => {
                    ui.label(e);
                    return;
                }
            }
        }
        if let Some(tex) = self.plot_textures.get(&key) {
            egui::ScrollArea::both().max_height(520.0).show(ui, |ui| {
                let size = tex.size_vec2();
                let avail = ui.available_width().max(320.0);
                let scale = if size.x > 1.0 {
                    (avail / size.x).clamp(0.2, 3.0)
                } else {
                    1.0
                };
                ui.add(egui::Image::from_texture(tex).fit_to_exact_size(size * scale));
            });
        }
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
        if actions.settings {
            self.open_settings();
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
        if let Some(topic) = actions.help_topic {
            self.help_tab = topic;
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
        if actions.setup_wizard {
            self.welcome_open = false;
            self.wizard_open = true;
            self.wizard_step = 0;
        }
        if let Some(locale) = actions.locale {
            self.locale = locale;
        }
        *actions = MenuActions::default();
    }

    fn open_settings(&mut self) {
        self.workbench = Workbench::Settings;
        self.chrome.settings_open = true;
    }

    fn clear_demo_data(&mut self) {
        match dispatch(&self.store, Command::ClearDemoData) {
            Ok(v) => {
                let removed = v.get("removed").and_then(|n| n.as_u64()).unwrap_or(0);
                self.last_action = format!("Cleared {removed} demo projects.");
            }
            Err(e) => {
                self.last_action = format!("Could not clear demo data: {e}");
            }
        }
        self.refresh_sidebar_projects();
        self.selected_project = self
            .store
            .list_projects()
            .ok()
            .and_then(|list| list.first().map(|p| p.id.clone()));
        self.viz_project_key = None;
        self.refresh_gates();
    }

    fn render_workbench(&mut self, ui: &mut egui::Ui) {
        match self.workbench {
            Workbench::Dashboard => self.render_dashboard(ui),
            Workbench::Projects => self.render_projects(ui),
            Workbench::Catalog => self.render_catalog(ui),
            Workbench::Downloads => self.render_downloads(ui),
            Workbench::Gates => self.render_gates(ui),
            Workbench::Schematic => self.render_schematic(ui),
            Workbench::Simulation => self.render_simulation(ui),
            Workbench::Board => self.render_board(ui),
            Workbench::Fabrication => self.render_fabrication(ui),
            Workbench::Assistant => self.render_assistant(ui),
            Workbench::Settings => self.render_settings(ui),
        }
    }

    fn render_dashboard(&mut self, ui: &mut egui::Ui) {
        let project = self
            .project_id()
            .as_ref()
            .and_then(|pid| self.store.get_project(pid).ok());
        let click = desk::render_dashboard(
            ui,
            self.locale,
            project.as_ref(),
            &self.last_action,
            &self.toolchain_probe,
            self.toolchain_error.as_deref(),
        );
        if click.open_gates {
            self.workbench = Workbench::Gates;
            self.chrome.settings_open = false;
        }
        if click.open_settings {
            self.open_settings();
        }
        if click.load_demo {
            let mut actions = MenuActions {
                load_demo: true,
                ..MenuActions::default()
            };
            self.handle_menus(&mut actions);
        }
        if click.re_probe {
            self.refresh_gates();
            self.refresh_toolchain_probe();
        }
        if click.run_gates {
            if let Some(id) = self.project_id() {
                self.run_cmd(Command::RunTier2Walkthrough { project_id: id });
            } else {
                self.last_action = "Load a sample project before running the checks.".into();
            }
        }
    }

    fn render_settings(&mut self, ui: &mut egui::Ui) {
        self.chrome.settings_chrome(ui);
        ui.separator();
        if desk::render_settings_tools(
            ui,
            self.locale,
            &self.toolchain_probe,
            self.toolchain_error.as_deref(),
        ) {
            self.refresh_toolchain_probe();
        }
        ui.separator();
        self.chrome.settings_llm(ui);
        ui.separator();
        let click = desk::render_settings_coop(ui, self.locale);
        if click.clear_demo {
            self.clear_demo_data();
        }
        if click.load_demo {
            let mut actions = MenuActions {
                load_demo: true,
                ..MenuActions::default()
            };
            self.handle_menus(&mut actions);
        }
    }

    fn render_catalog(&mut self, ui: &mut egui::Ui) {
        if !self.catalog.searched {
            self.catalog.searched = true;
            self.run_catalog_search();
        }
        let click = catalog_ui::render_catalog(ui, self.locale, &mut self.catalog);
        if click.search {
            self.run_catalog_search();
        }
        if click.open_downloads {
            self.workbench = Workbench::Downloads;
            self.refresh_catalog_downloads();
        }
        if let Some((source, id, import)) = click.download {
            self.run_catalog_download(&source, &id, import);
        }
    }

    fn render_downloads(&mut self, ui: &mut egui::Ui) {
        if self.catalog.downloads.is_empty() {
            self.refresh_catalog_downloads();
        }
        let click = catalog_ui::render_downloads(ui, self.locale, &mut self.catalog);
        if click.refresh {
            self.refresh_catalog_downloads();
        }
        if let Some((source, id)) = click.open {
            self.run_catalog_download(&source, &id, true);
        }
    }

    fn run_catalog_search(&mut self) {
        match dispatch(
            &self.store,
            Command::SearchCatalog {
                query: self.catalog.query.clone(),
                sources: self.catalog.selected_sources(),
                page: Some(self.catalog.page),
                page_size: Some(20),
            },
        ) {
            Ok(v) => {
                self.catalog.hits = v
                    .get("hits")
                    .and_then(|h| h.as_array())
                    .cloned()
                    .unwrap_or_default();
                self.catalog.source_errors = v
                    .get("source_errors")
                    .and_then(|h| h.as_array())
                    .cloned()
                    .unwrap_or_default();
                self.catalog.status = format!(
                    "{} hits from {} sources.",
                    self.catalog.hits.len(),
                    self.catalog.selected_sources().len()
                );
            }
            Err(e) => {
                self.catalog.status = format!("Catalog search failed: {e}");
            }
        }
    }

    fn refresh_catalog_downloads(&mut self) {
        match dispatch(&self.store, Command::ListCatalogDownloads) {
            Ok(v) => {
                self.catalog.downloads = v
                    .get("items")
                    .and_then(|h| h.as_array())
                    .cloned()
                    .unwrap_or_default();
            }
            Err(e) => {
                self.catalog.status = format!("Could not list downloads: {e}");
            }
        }
    }

    fn run_catalog_download(&mut self, source: &str, id: &str, import: bool) {
        match dispatch(
            &self.store,
            Command::DownloadCatalog {
                source: source.to_string(),
                id: id.to_string(),
                import,
                project_id: None,
                replace: true,
            },
        ) {
            Ok(v) => {
                self.catalog.status = format!("Downloaded {source}:{id}.");
                if import {
                    if let Some(pid) = v.pointer("/imported/project_id").and_then(|s| s.as_str()) {
                        self.selected_project = Some(pid.to_string());
                        self.refresh_sidebar_projects();
                        self.workbench = Workbench::Projects;
                    }
                }
                self.refresh_catalog_downloads();
            }
            Err(e) => {
                self.catalog.status = format!("Download failed: {e}");
            }
        }
    }

    fn render_projects(&mut self, ui: &mut egui::Ui) {
        let selected = self.selected_project.clone();
        let cards: Vec<desk::ProjectCard> = self
            .store
            .list_projects()
            .unwrap_or_default()
            .iter()
            .map(|p| desk::project_card(self.locale, p))
            .collect();
        let click = desk::render_projects(ui, self.locale, &cards, selected.as_deref());
        if let Some(id) = click.selected {
            self.selected_project = Some(id);
        }
        if click.load_demo {
            let mut actions = MenuActions {
                load_demo: true,
                ..MenuActions::default()
            };
            self.handle_menus(&mut actions);
        }
        if click.open_import {
            self.import_open = true;
        }
    }

    fn render_gates(&mut self, ui: &mut egui::Ui) {
        ui.heading(self.locale.t("Checks"));
        ui.label(self.locale.t(
            "A board is ready to order only after these checks pass. Run them from the buttons on the Dashboard, or from the Commands menu.",
        ));
        if let Some(id) = self.project_id() {
            if let Ok(project) = self.store.get_project(&id) {
                ui.label(format!(
                    "{}: {}",
                    self.locale.t("Project"),
                    project.display_name
                ));
            }
        }
        if !self.last_action.is_empty() {
            ui.label(self.locale.t("Last action"));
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
            let locale = self.locale;
            egui::Grid::new("gate_grid").show(ui, |ui| {
                ui.label(locale.t("Check"));
                ui.label(locale.t("Status"));
                ui.label(locale.t("What this means"));
                ui.end_row();
                for ev in evals {
                    ui.label(desk::check_title(ev.gate, locale));
                    ui.colored_label(
                        status_colour(ev.status, ui.visuals().dark_mode),
                        status_label(ev.status, locale),
                    );
                    ui.label(desk::plain_gate_message(locale, &ev.message));
                    ui.end_row();
                }
            });
        }
        ui.separator();
        ui.collapsing(self.locale.t("Raw check data"), |ui| {
            ui.add(
                egui::TextEdit::multiline(&mut self.gate_text)
                    .font(egui::TextStyle::Monospace)
                    .desired_width(f32::INFINITY)
                    .desired_rows(10),
            );
        });
    }

    fn render_schematic(&mut self, ui: &mut egui::Ui) {
        ui.heading(self.locale.t("Schematic"));
        if let (Some(_id), Some(project)) = (
            self.project_id(),
            self.project_id()
                .as_ref()
                .and_then(|pid| self.store.get_project(pid).ok()),
        ) {
            if project.schematic_relpath.trim().is_empty() {
                ui.label(
                    self.locale
                        .t("PCB-only project: there is no schematic, so ERC is skipped."),
                );
            } else {
                ui.label(shorten_home(&format!(
                    "Schematic: {}/{}",
                    project.root_path, project.schematic_relpath
                )));
                self.refresh_schematic_view(&project);
                if let Some(err) = &self.plot_error {
                    ui.colored_label(egui::Color32::from_rgb(185, 28, 28), err);
                }
                if self.schematic_sheets.len() > 1 {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(self.locale.t("Sheet"));
                        for (idx, sheet) in self.schematic_sheets.iter().enumerate() {
                            if ui
                                .selectable_label(self.schematic_sheet == idx, &sheet.label)
                                .clicked()
                            {
                                self.schematic_sheet = idx;
                            }
                        }
                    });
                }
                if let Some(sheet) = self.schematic_sheets.get(self.schematic_sheet) {
                    let png = sheet.png.clone();
                    self.show_plot_image(ui, &png);
                }
            }
            ui.label(gate_line(&project, GateId::SchematicErc, self.locale));
            ui.separator();
            let report = violations::erc_report_path(&project.id);
            render_violations(
                ui,
                "erc_violations",
                "ERC",
                report.is_file().then(|| violations::load_erc(&report)),
            );
        } else {
            ui.label(self.locale.t("Load a project from File > Load demo."));
        }
    }

    fn render_simulation(&mut self, ui: &mut egui::Ui) {
        ui.heading(self.locale.t("Simulation"));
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
                // The circuit file sits next to the schematic; its name is enough here.
                let name = Path::new(bsc)
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| bsc.clone());
                ui.monospace(format!(
                    "BetterSPICE circuit: {name} (beside the schematic)"
                ));
            }
            ui.label(gate_line(
                &project,
                GateId::SimulationTransient,
                self.locale,
            ));
            ui.label(self.locale.t("Sim limits"));
            egui::Grid::new("sim_limits").show(ui, |ui| {
                ui.label(self.locale.t("Probe"));
                ui.label(self.locale.t("Min"));
                ui.label(self.locale.t("Max"));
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
        ui.heading(self.locale.t("Board"));
        self.refresh_viz_cache();
        if let (Some(_id), Some(project)) = (
            self.project_id(),
            self.project_id()
                .as_ref()
                .and_then(|pid| self.store.get_project(pid).ok()),
        ) {
            match &project.board_pcb_relpath {
                Some(pcb) => {
                    ui.label(shorten_home(&format!(
                        "{}: {}/{}",
                        self.locale.t("PCB"),
                        project.root_path,
                        pcb
                    )));
                }
                None => {
                    ui.label(self.locale.t(
                        "Schematic-only project: no board to show until a .kicad_pcb is linked.",
                    ));
                }
            }
            if project.board_pcb_relpath.is_some() {
                self.refresh_board_layer_view(&project);
                ui.label(self.locale.t(
                    "Pick a layer to see the copper traces, pads, and silk. Front copper is the default.",
                ));
                ui.horizontal_wrapped(|ui| {
                    for (id, title) in BOARD_LAYERS {
                        if ui
                            .selectable_label(self.board_layer == *id, self.locale.t(title))
                            .clicked()
                        {
                            self.board_layer = (*id).to_string();
                            self.board_plot_key = None;
                        }
                    }
                });
                if let Some(err) = &self.plot_error {
                    ui.colored_label(egui::Color32::from_rgb(185, 28, 28), err);
                }
                if let Some(png) = self.board_layer_png.clone() {
                    self.show_plot_image(ui, &png);
                }
                ui.separator();
            }
            if project.board_pcb_relpath.is_some() && self.stack_model.is_none() {
                ui.label(self.locale.t(
                    "This PCB has no board outline on Edge.Cuts (or could not be read), so its size is unknown and nothing is drawn.",
                ));
            }
            if let Some(model) = self.stack_model.as_ref() {
                ui.horizontal(|ui| {
                    ui.add(
                        egui::Slider::new(&mut self.board_explode, 0.0..=1.0)
                            .text(self.locale.t("Explode")),
                    );
                    ui.add(
                        egui::Slider::new(&mut self.board_yaw_deg, -60.0..=60.0)
                            .text(self.locale.t("Yaw")),
                    );
                    let mesh_ok = self.board_mesh.is_some();
                    ui.add_enabled(
                        mesh_ok,
                        egui::Checkbox::new(
                            &mut self.board_view_mesh,
                            self.locale.t("3D GLB mesh"),
                        ),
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
            ui.label(gate_line(&project, GateId::LayoutDrc, self.locale));
            if project.board_pcb_relpath.is_some() {
                ui.separator();
                let report = violations::drc_report_path(&project.id);
                render_violations(
                    ui,
                    "drc_violations",
                    "DRC",
                    report.is_file().then(|| violations::load_drc(&report)),
                );
            }
        }
    }

    fn render_fabrication(&mut self, ui: &mut egui::Ui) {
        ui.heading(self.locale.t("Fabrication"));
        if let (Some(_id), Some(project)) = (
            self.project_id(),
            self.project_id()
                .as_ref()
                .and_then(|pid| self.store.get_project(pid).ok()),
        ) {
            ui.label(gate_line(&project, GateId::FabricationBom, self.locale));
            ui.separator();
            match &project.gerber_dir {
                Some(dir) => {
                    ui.monospace(shorten_home(&format!("Pack folder: {dir}")));
                    let files = pack_files(Path::new(dir));
                    if files.is_empty() {
                        ui.label(self.locale.t("The pack folder is empty."));
                    } else {
                        ui.label(format!(
                            "{} files written by the last export (the gate above says whether the pack is complete and current):",
                            files.len()
                        ));
                        egui::ScrollArea::vertical()
                            .id_salt("fab_files")
                            .max_height(320.0)
                            .show(ui, |ui| {
                                egui::Grid::new("fab_file_grid")
                                    .striped(true)
                                    .show(ui, |ui| {
                                        ui.strong(self.locale.t("File"));
                                        ui.strong(self.locale.t("Bytes"));
                                        ui.end_row();
                                        for (name, bytes) in &files {
                                            ui.monospace(name);
                                            ui.monospace(bytes.to_string());
                                            ui.end_row();
                                        }
                                    });
                            });
                    }
                }
                None => {
                    ui.label(self.locale.t(
                        "Nothing exported yet. Commands > Export fabrication pack, after DRC has passed.",
                    ));
                }
            }
        }
    }

    fn render_assistant(&mut self, ui: &mut egui::Ui) {
        self.chat.set_project(self.selected_project.clone());
        self.chat.ui(ui, &self.store);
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
                if let Some(err) = &self.import_error {
                    ui.colored_label(egui::Color32::from_rgb(220, 38, 38), err);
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
            if self.last_action.starts_with("Error:") {
                self.import_error = Some(self.last_action.clone());
            } else {
                self.import_error = None;
                self.selected_project = Some(project_id);
                self.viz_project_key = None;
                self.refresh_gates();
                self.import_open = false;
                self.import_replace = false;
            }
        }
    }

    fn render_onboarding(&mut self, ctx: &egui::Context) {
        let welcome = onboarding::show_welcome(ctx, &mut self.welcome_open, self.locale);
        if welcome.open_wizard {
            self.wizard_open = true;
            self.wizard_step = 0;
        }
        let project = self.project_id();
        let wizard = onboarding::show_wizard(
            ctx,
            &mut self.wizard_open,
            &mut self.wizard_step,
            self.locale,
            &self.toolchain_probe,
            project.as_deref(),
            &self.last_action,
        );
        self.apply_onboarding(welcome);
        self.apply_onboarding(wizard);
    }

    fn apply_onboarding(&mut self, action: onboarding::OnboardingAction) {
        if action.mark_seen {
            match onboarding::mark_seen(&self.db_path) {
                Ok(()) => self.welcome_open = false,
                Err(e) => self.last_action = format!("Could not remember the welcome choice: {e}"),
            }
        }
        if action.re_probe {
            self.refresh_toolchain_probe();
        }
        if action.load_demo {
            let mut actions = MenuActions {
                load_demo: true,
                ..MenuActions::default()
            };
            self.handle_menus(&mut actions);
        }
        if action.run_gates {
            if let Some(id) = self.project_id() {
                self.run_cmd(Command::RunTier2Walkthrough { project_id: id });
            } else {
                self.last_action = "Load a demo before running the gates.".into();
            }
        }
        if action.open_import {
            self.import_open = true;
        }
        if action.launch_easyeda {
            match self
                .toolchain_probe
                .get("easyeda_pro")
                .and_then(serde_json::Value::as_str)
            {
                Some(path) if !path.trim().is_empty() => {
                    if let Err(e) = onboarding::launch_exe(path) {
                        self.last_action = e;
                    } else {
                        self.last_action = "Opened EasyEDA Pro.".into();
                    }
                }
                _ => {
                    self.last_action =
                        "EasyEDA Pro was not found. winget install --id JLC.EasyEDA.Pro --exact --scope user"
                            .into();
                }
            }
        }
    }
}

impl eframe::App for BoardCraftApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.chat.poll();
        let mut menu_actions = std::mem::take(&mut self.pending_actions);
        let mut layout_dirty = false;
        egui::Panel::top("boardcraft_menubar").show(ui, |ui| {
            let mut desk = DeskChrome {
                layout: &mut self.chrome.layout,
                skin: &mut self.chrome.skin,
                locale: &mut self.chrome.locale,
                chat_open: &mut self.chrome.chat.open,
                settings_open: &mut self.chrome.settings_open,
                layout_dirty: &mut layout_dirty,
            };
            menu_bar(ui, &mut menu_actions, self.locale, &mut desk);
        });
        if layout_dirty {
            self.chrome.save_layout();
        }
        if let Some(theme) = menu_actions.theme.take() {
            let skin = match theme {
                ThemeChoice::Dark => craft_biz_ui::skins::SkinId::BattleConsole,
                ThemeChoice::Light => craft_biz_ui::skins::SkinId::DaylightStudio,
            };
            self.chrome.pick_skin(skin);
        }
        if let Some(loc) = menu_actions.locale.take() {
            let picked = match loc {
                AppLocale::English => craft_biz_ui::i18n::AppLocale::En,
                AppLocale::Deutsch => craft_biz_ui::i18n::AppLocale::De,
                AppLocale::Francais => craft_biz_ui::i18n::AppLocale::Fr,
                AppLocale::Espanol => craft_biz_ui::i18n::AppLocale::Es,
                AppLocale::Japanese => craft_biz_ui::i18n::AppLocale::Ja,
                AppLocale::Korean => craft_biz_ui::i18n::AppLocale::Ko,
                AppLocale::Chinese => craft_biz_ui::i18n::AppLocale::Zh,
            };
            self.chrome.locale.select(picked);
        }
        self.locale = self.chrome.domain_locale();
        self.chrome.apply_skin(ui.ctx());
        self.chrome.llm.poll(ui.ctx());
        if ui.input(|i| {
            i.key_pressed(egui::Key::F1) || (i.modifiers.command && i.key_pressed(egui::Key::Slash))
        }) {
            self.shortcuts_open = true;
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
        if ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::J)) {
            self.chrome.chat.open = !self.chrome.chat.open;
        }
        if ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Comma)) {
            self.open_settings();
        }

        let prev_workbench = self.workbench;
        if self.chrome.layout.quick {
            let locale = self.locale;
            egui::Panel::top("boardcraft_buttonbar").show(ui, |ui| {
                self.chrome.button_bar(ui, &mut self.workbench, locale);
            });
        }

        let prev_project = self.selected_project.clone();
        if self.chrome.layout.nav {
            egui::Panel::left("boardcraft_sidebar").show(ui, |ui| {
                sidebar(ui, &mut self.workbench, self.locale);
            });
        }

        if prev_project != self.selected_project {
            self.viz_project_key = None;
            self.refresh_gates();
        }
        if self.workbench != prev_workbench && self.workbench != Workbench::Settings {
            self.chrome.settings_open = false;
        }
        if self.workbench == Workbench::Settings {
            self.chrome.settings_open = true;
        }
        self.handle_menus(&mut menu_actions);
        let project = self.selected_project.clone();
        let status = self.status_line.clone();
        self.chrome.chat_dock(ui, project.as_deref(), &status);
        if self.chrome.settings_open {
            self.workbench = Workbench::Settings;
        }
        // A real central panel: it paints the theme's background. Drawn straight on the
        // root, the light theme put dark text on the dark window clear colour.
        egui::CentralPanel::default().show(ui, |ui| {
            ui.label(&self.status_line);
            egui::ScrollArea::vertical()
                .id_salt("workbench_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    self.render_workbench(ui);
                });
        });
        if prev_project != self.selected_project {
            self.viz_project_key = None;
            self.refresh_gates();
        }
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
            &mut self.help_tab,
            self.locale,
        );
        help_ui::render_about(ui.ctx(), &mut self.about_open, self.locale);
        help_ui::render_licenses(ui.ctx(), &mut self.licenses_open, self.locale);
        help_ui::render_shortcuts(
            ui.ctx(),
            &mut self.shortcuts_open,
            &mut self.shortcut_filter,
            self.locale,
        );
        help_ui::render_command_palette(
            ui.ctx(),
            &mut self.command_palette_open,
            &mut self.palette_filter,
            &mut self.pending_actions,
            self.locale,
        );
        self.render_import_dialog(ui.ctx());
        self.render_onboarding(ui.ctx());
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

    /// Apply the `--project`, `--workbench`, `--view`, `--scrub`, `--run`,
    /// `--help-center`, `--help-tab`, `--chat` and `--settings` options.
    fn apply_cli_view(&mut self, args: &[String]) -> Result<(), String> {
        if let Some(id) = arg_value(args, "--project") {
            self.store
                .get_project(&id)
                .map_err(|e| format!("--project {id}: {e}"))?;
            self.selected_project = Some(id);
            self.viz_project_key = None;
        }
        if let Some(name) = arg_value(args, "--workbench") {
            self.workbench = Workbench::from_cli_name(&name)
                .ok_or_else(|| format!("--workbench {name}: unknown workbench"))?;
        }
        if let Some(id) = self.project_id() {
            if let Ok(project) = self.store.get_project(&id) {
                if self.workbench == Workbench::Schematic
                    && !project.schematic_relpath.trim().is_empty()
                {
                    self.refresh_schematic_view(&project);
                }
                if self.workbench == Workbench::Board && project.board_pcb_relpath.is_some() {
                    self.refresh_board_layer_view(&project);
                }
            }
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
        if args.iter().any(|a| a == "--help-center") {
            self.help_open = true;
        }
        if let Some(label) = arg_value(args, "--help-tab") {
            self.help_tab = HelpTopic::SIDE
                .iter()
                .copied()
                .find(|topic| topic.label().eq_ignore_ascii_case(&label))
                .ok_or_else(|| format!("--help-tab {label}: unknown help topic"))?;
            self.help_open = true;
        }
        if args.iter().any(|a| a == "--chat") {
            self.chrome.chat.open = true;
        }
        if args.iter().any(|a| a == "--settings") {
            self.open_settings();
        }
        if let Some(code) = arg_value(args, "--locale") {
            let picked = match code.as_str() {
                "en" => craft_biz_ui::i18n::AppLocale::En,
                "de" => craft_biz_ui::i18n::AppLocale::De,
                "fr" => craft_biz_ui::i18n::AppLocale::Fr,
                "es" => craft_biz_ui::i18n::AppLocale::Es,
                "ja" => craft_biz_ui::i18n::AppLocale::Ja,
                "ko" => craft_biz_ui::i18n::AppLocale::Ko,
                "zh" => craft_biz_ui::i18n::AppLocale::Zh,
                other => return Err(format!("--locale {other}: expected en de fr es ja ko zh")),
            };
            self.chrome.locale.select(picked);
            self.locale = self.chrome.domain_locale();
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
                app.chrome.skin.skin = match theme {
                    ThemeChoice::Light => craft_biz_ui::skins::SkinId::DaylightStudio,
                    ThemeChoice::Dark => craft_biz_ui::skins::SkinId::BattleConsole,
                };
            }
            if shot_for_app.is_none() && !onboarding::is_seen(&app.db_path) {
                app.welcome_open = true;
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
