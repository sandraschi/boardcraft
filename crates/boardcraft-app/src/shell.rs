use eframe::egui;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Workbench {
    Gates,
    Schematic,
    Simulation,
    Board,
    Fabrication,
    Assistant,
}

impl Workbench {
    pub const ALL: &[Workbench] = &[
        Workbench::Gates,
        Workbench::Schematic,
        Workbench::Simulation,
        Workbench::Board,
        Workbench::Fabrication,
        Workbench::Assistant,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Workbench::Gates => "Gates",
            Workbench::Schematic => "Schematic",
            Workbench::Simulation => "Simulation",
            Workbench::Board => "Board",
            Workbench::Fabrication => "Fabrication",
            Workbench::Assistant => "Assistant",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeChoice {
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppLocale {
    #[default]
    English,
    Deutsch,
}

impl AppLocale {
    pub fn label(self) -> &'static str {
        match self {
            AppLocale::English => "English",
            AppLocale::Deutsch => "Deutsch",
        }
    }
}

#[derive(Default)]
pub struct MenuActions {
    pub load_demo: bool,
    pub tier1: bool,
    pub tier2: bool,
    pub erc: bool,
    pub spice_import: bool,
    pub spice_tran: bool,
    pub drc: bool,
    pub gerbers: bool,
    pub re_probe: bool,
    pub help_center: bool,
    pub shortcuts: bool,
    pub licenses: bool,
    pub about: bool,
    pub command_palette: bool,
    pub import_kicad: bool,
    pub edit_limits: bool,
    pub theme: Option<ThemeChoice>,
    pub locale: Option<AppLocale>,
}

pub fn menu_bar(ui: &mut egui::Ui, actions: &mut MenuActions) {
    egui::MenuBar::new().ui(ui, |ui| {
        ui.menu_button("File", |ui| {
            if ui.button("Load demo").clicked() {
                actions.load_demo = true;
                ui.close();
            }
            if ui.button("Exit").clicked() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
        ui.menu_button("Edit", |ui| {
            if ui.button("Re-evaluate gates (refresh view)").clicked() {
                actions.re_probe = true;
                ui.close();
            }
        });
        ui.menu_button("View", |ui| {
            if ui.button("Theme: Dark").clicked() {
                actions.theme = Some(ThemeChoice::Dark);
                ui.close();
            }
            if ui.button("Theme: Light").clicked() {
                actions.theme = Some(ThemeChoice::Light);
                ui.close();
            }
            ui.separator();
            if ui.button("Language: English").clicked() {
                actions.locale = Some(AppLocale::English);
                ui.close();
            }
            if ui.button("Language: Deutsch").clicked() {
                actions.locale = Some(AppLocale::Deutsch);
                ui.close();
            }
        });
        ui.menu_button("Insert", |ui| {
            if ui.button("Import KiCad project…").clicked() {
                actions.import_kicad = true;
                ui.close();
            }
        });
        ui.menu_button("Modify", |ui| {
            if ui.button("Edit simulation limits…").clicked() {
                actions.edit_limits = true;
                ui.close();
            }
        });
        ui.menu_button("Commands", |ui| {
            if ui.button("Tier 1 walkthrough").clicked() {
                actions.tier1 = true;
                ui.close();
            }
            if ui.button("Tier 2 walkthrough").clicked() {
                actions.tier2 = true;
                ui.close();
            }
            if ui.button("Run ERC").clicked() {
                actions.erc = true;
                ui.close();
            }
            if ui.button("Spice import").clicked() {
                actions.spice_import = true;
                ui.close();
            }
            if ui.button("Spice tran").clicked() {
                actions.spice_tran = true;
                ui.close();
            }
            if ui.button("Run DRC").clicked() {
                actions.drc = true;
                ui.close();
            }
            if ui.button("Export gerbers").clicked() {
                actions.gerbers = true;
                ui.close();
            }
        });
        ui.menu_button("Window", |ui| {
            if ui.button("Command Palette").clicked() {
                actions.command_palette = true;
                ui.close();
            }
            if ui.button("Help Center").clicked() {
                actions.help_center = true;
                ui.close();
            }
        });
        ui.menu_button("Help", |ui| {
            if ui.button("BoardCraft Help Center").clicked() {
                actions.help_center = true;
                ui.close();
            }
            if ui.button("Command Palette").clicked() {
                actions.command_palette = true;
                ui.close();
            }
            if ui.button("Keyboard shortcuts").clicked() {
                actions.shortcuts = true;
                ui.close();
            }
            if ui.button("Licenses and notices").clicked() {
                actions.licenses = true;
                ui.close();
            }
            if ui.button("About BoardCraft").clicked() {
                actions.about = true;
                ui.close();
            }
        });
    });
}

pub fn apply_theme(ctx: &egui::Context, theme: ThemeChoice) {
    let mut visuals = match theme {
        ThemeChoice::Dark => egui::Visuals::dark(),
        ThemeChoice::Light => egui::Visuals::light(),
    };
    visuals.override_text_color = Some(match theme {
        ThemeChoice::Dark => egui::Color32::from_rgb(226, 232, 240),
        ThemeChoice::Light => egui::Color32::from_rgb(30, 41, 59),
    });
    ctx.set_visuals(visuals);
}

pub fn sidebar(
    ui: &mut egui::Ui,
    workbench: &mut Workbench,
    projects: &[(String, String)],
    selected_project: &mut Option<String>,
) {
    ui.heading("Projects");
    ui.separator();
    if projects.is_empty() {
        ui.label("No projects. File > Load demo.");
    } else {
        for (id, name) in projects {
            let picked = selected_project.as_deref() == Some(id.as_str());
            if ui
                .selectable_label(picked, format!("{name} ({id})"))
                .clicked()
            {
                *selected_project = Some(id.clone());
            }
        }
    }
    ui.separator();
    ui.heading("Workbenches");
    ui.separator();
    for wb in Workbench::ALL {
        if ui.selectable_label(*workbench == *wb, wb.label()).clicked() {
            *workbench = *wb;
        }
    }
}
