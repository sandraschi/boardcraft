//! First-launch welcome and the setup wizard.
//!
//! The welcome window shows until the operator finishes the wizard or chooses
//! "Don't show this again". File > Setup wizard opens the steps again later.
//! Screenshot runs skip the welcome window so the captured workbench stays clear.

use super::shell::AppLocale;
use boardcraft_core::paths::shorten_home;
use eframe::egui;
use serde_json::Value;
use std::path::{Path, PathBuf};

pub const STEP_COUNT: usize = 6;

#[derive(Default)]
pub struct OnboardingAction {
    pub load_demo: bool,
    pub run_gates: bool,
    pub open_import: bool,
    pub launch_easyeda: bool,
    pub re_probe: bool,
    pub mark_seen: bool,
    pub open_wizard: bool,
}

pub struct ToolStatus {
    pub name: &'static str,
    pub found: bool,
    pub path: Option<String>,
    pub role: &'static str,
    pub install: &'static str,
}

pub fn seen_path(db: &Path) -> PathBuf {
    match db.parent() {
        Some(dir) => dir.join("welcome-seen"),
        None => PathBuf::from("welcome-seen"),
    }
}

pub fn is_seen(db: &Path) -> bool {
    seen_path(db).is_file()
}

pub fn mark_seen(db: &Path) -> Result<(), String> {
    let path = seen_path(db);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(&path, b"seen").map_err(|e| e.to_string())
}

pub fn step_forward(step: usize) -> usize {
    (step + 1).min(STEP_COUNT - 1)
}

pub fn step_back(step: usize) -> usize {
    step.saturating_sub(1)
}

pub fn tool_status(probe: &Value) -> [ToolStatus; 3] {
    [
        ToolStatus {
            name: "KiCad CLI",
            found: path_of(probe, "kicad_cli").is_some(),
            path: path_of(probe, "kicad_cli"),
            role: "Required. ERC, DRC, and the fabrication pack run this.",
            install: "Install KiCad 10. Set KICAD_CLI_PATH if kicad-cli is not on PATH.",
        },
        ToolStatus {
            name: "BetterSPICE",
            found: path_of(probe, "bspice").is_some(),
            path: path_of(probe, "bspice"),
            role: "Required for the simulation gate. Schematic-only demos use it.",
            install: "Install BetterSPICE. Set BSPICE_PATH to bspice.exe.",
        },
        ToolStatus {
            name: "EasyEDA Pro",
            found: path_of(probe, "easyeda_pro").is_some(),
            path: path_of(probe, "easyeda_pro"),
            role: "Free layout editor for LCSC parts and a JLCPCB order. The KiCad gates do not use it.",
            install: "winget install --id JLC.EasyEDA.Pro --exact --scope user",
        },
    ]
}

fn path_of(probe: &Value, key: &str) -> Option<String> {
    probe
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

pub fn launch_exe(path: &str) -> Result<(), String> {
    std::process::Command::new(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("could not start {path}: {e}"))
}

pub fn show_welcome(ctx: &egui::Context, open: &mut bool, locale: AppLocale) -> OnboardingAction {
    let mut action = OnboardingAction::default();
    if !*open {
        return action;
    }
    egui::Window::new(locale.t("Welcome to BoardCraft"))
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .default_width(460.0)
        .show(ctx, |ui| {
            ui.label(locale.t(
                "BoardCraft helps you check a circuit board before you order it. Load a sample project, run the checks, and only then make the files a factory needs.",
            ));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button(locale.t("Set up this machine")).clicked() {
                    action.open_wizard = true;
                    *open = false;
                }
                if ui.button(locale.t("Look around")).clicked() {
                    *open = false;
                }
            });
            if ui.button(locale.t("Don't show this again")).clicked() {
                action.mark_seen = true;
                *open = false;
            }
        });
    action
}

pub fn show_wizard(
    ctx: &egui::Context,
    open: &mut bool,
    step: &mut usize,
    locale: AppLocale,
    probe: &Value,
    project_id: Option<&str>,
    last_action: &str,
) -> OnboardingAction {
    let mut action = OnboardingAction::default();
    if !*open {
        return action;
    }
    let step_no = (*step).min(STEP_COUNT - 1);
    *step = step_no;
    let title = format!(
        "{} ({}/{})",
        locale.t("Setup wizard"),
        step_no + 1,
        STEP_COUNT
    );
    egui::Window::new(title)
        .collapsible(false)
        .resizable(true)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .default_width(520.0)
        .show(ctx, |ui| {
            ui.heading(locale.t(step_title(step_no)));
            ui.separator();
            match step_no {
                0 => {
                    ui.label(locale.t(
                        "You will check the three tools, load a demo, and see how the gates run. Nothing here orders a board.",
                    ));
                }
                1 => tools_step(ui, locale, probe, &mut action),
                2 => demo_step(ui, locale, project_id, &mut action),
                3 => gates_step(ui, locale, project_id, last_action, &mut action),
                4 => board_step(ui, locale, probe, &mut action),
                _ => done_step(ui, locale, probe),
            }
            ui.separator();
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(step_no > 0, egui::Button::new(locale.t("Back")))
                    .clicked()
                {
                    *step = step_back(step_no);
                }
                if step_no + 1 < STEP_COUNT {
                    if ui.button(locale.t("Next")).clicked() {
                        *step = step_forward(step_no);
                    }
                } else if ui.button(locale.t("Finish")).clicked() {
                    action.mark_seen = true;
                    *open = false;
                }
                if ui.button(locale.t("Close")).clicked() {
                    *open = false;
                }
            });
        });
    action
}

fn step_title(step: usize) -> &'static str {
    match step {
        0 => "What this desk does",
        1 => "Tools on this machine",
        2 => "Load a demo",
        3 => "Run the gates",
        4 => "Your own board",
        _ => "Done",
    }
}

fn tools_step(ui: &mut egui::Ui, locale: AppLocale, probe: &Value, action: &mut OnboardingAction) {
    for tool in tool_status(probe) {
        let state = if tool.found {
            locale.t("Found")
        } else {
            locale.t("Missing")
        };
        ui.label(format!("{}: {state}", tool.name));
        ui.label(locale.t(tool.role));
        if let Some(path) = &tool.path {
            ui.monospace(shorten_home(path));
        } else {
            ui.monospace(tool.install);
        }
        ui.add_space(6.0);
    }
    if ui.button(locale.t("Re-check tools")).clicked() {
        action.re_probe = true;
    }
}

fn demo_step(
    ui: &mut egui::Ui,
    locale: AppLocale,
    project_id: Option<&str>,
    action: &mut OnboardingAction,
) {
    ui.label(locale.t(
        "File > Load demo installs five projects. demo-coldfire-01 is a ColdFire microcontroller board with a schematic and a layout. demo-pic-01 is a PIC programmer board with a schematic and a layout. saschirob-pdu-01 is a small divider coupon. demo-psu-01 is a schematic that can be simulated. demo-pcb-01 is a board only. The microcontroller chips cannot be simulated: BoardCraft simulation is analog SPICE.",
    ));
    ui.add_space(6.0);
    match project_id {
        Some(id) => {
            ui.label(format!("{}: {id}", locale.t("Selected project")));
        }
        None => {
            ui.label(locale.t("No project is selected yet."));
        }
    }
    if ui.button(locale.t("Load demo projects")).clicked() {
        action.load_demo = true;
    }
}

fn gates_step(
    ui: &mut egui::Ui,
    locale: AppLocale,
    project_id: Option<&str>,
    last_action: &str,
    action: &mut OnboardingAction,
) {
    ui.label(locale.t(
        "The gates run in order: toolchain, ERC, simulation, DRC, fabrication. A missing tool fails the gate. It does not pretend to pass.",
    ));
    ui.add_space(6.0);
    let enabled = project_id.is_some();
    if ui
        .add_enabled(
            enabled,
            egui::Button::new(locale.t("Run all gates (toolchain, ERC, simulation, DRC)")),
        )
        .clicked()
    {
        action.run_gates = true;
    }
    if !enabled {
        ui.label(locale.t("Load a demo first."));
    }
    if !last_action.is_empty() {
        ui.separator();
        ui.label(last_action);
    }
}

fn board_step(ui: &mut egui::Ui, locale: AppLocale, probe: &Value, action: &mut OnboardingAction) {
    ui.label(locale.t(
        "A KiCad project you already have is imported here. A new board for JLCPCB is drawn in EasyEDA Pro. kicad-mcp remains the side tool for editing .kicad files.",
    ));
    ui.add_space(6.0);
    if ui.button(locale.t("Import KiCad project")).clicked() {
        action.open_import = true;
    }
    if ui.button(locale.t("Open EasyEDA Pro")).clicked() {
        action.launch_easyeda = true;
    }
    if path_of(probe, "easyeda_pro").is_none() {
        ui.monospace("winget install --id JLC.EasyEDA.Pro --exact --scope user");
    }
}

fn done_step(ui: &mut egui::Ui, locale: AppLocale, probe: &Value) {
    ui.label(locale.t(
        "Finish hides the welcome window on later launches. File > Setup wizard opens these steps again.",
    ));
    ui.add_space(6.0);
    for tool in tool_status(probe) {
        let state = if tool.found {
            locale.t("Found")
        } else {
            locale.t("Missing")
        };
        ui.label(format!("{}: {state}", tool.name));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_stay_inside_the_wizard() {
        assert_eq!(step_back(0), 0);
        assert_eq!(step_forward(0), 1);
        assert_eq!(step_forward(STEP_COUNT - 1), STEP_COUNT - 1);
        assert_eq!(step_back(3), 2);
    }

    #[test]
    fn probe_json_marks_present_tools() {
        let probe = serde_json::json!({
            "kicad_cli": "C:/KiCad/bin/kicad-cli.exe",
            "bspice": null,
            "easyeda_pro": "  "
        });
        let rows = tool_status(&probe);
        assert!(rows[0].found);
        assert!(!rows[1].found);
        assert!(!rows[2].found);
        assert_eq!(rows[0].path.as_deref(), Some("C:/KiCad/bin/kicad-cli.exe"));
    }

    #[test]
    fn seen_flag_is_a_file_next_to_the_database() {
        let dir = std::env::temp_dir().join("boardcraft-welcome-test");
        let _ = std::fs::remove_dir_all(&dir);
        assert!(std::fs::create_dir_all(&dir).is_ok());
        let db = dir.join("boardcraft.db");
        assert!(!is_seen(&db));
        assert!(mark_seen(&db).is_ok());
        assert!(is_seen(&db));
        assert_eq!(seen_path(&db), dir.join("welcome-seen"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
