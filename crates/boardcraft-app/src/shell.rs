use boardcraft_core::HelpTopic;
use craft_biz_ui::i18n::{locale_selector, AppLocale as CraftLocale, ChromeKey, LocaleState};
use craft_biz_ui::shell::Layout;
use craft_biz_ui::skins::{SkinId, SkinState};
use eframe::egui;

/// What View and Window flip. The studio module owns the values.
pub struct DeskChrome<'a> {
    pub layout: &'a mut Layout,
    pub skin: &'a mut SkinState,
    pub locale: &'a mut LocaleState,
    pub chat_open: &'a mut bool,
    pub settings_open: &'a mut bool,
    pub layout_dirty: &'a mut bool,
}

fn chrome_label(key: ChromeKey, locale: CraftLocale) -> &'static str {
    craft_biz_ui::i18n::t(key, locale)
}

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

/// UI language. German covers the menus, the commands, the sidebar and the workbench
/// names. Gate messages, tool output and the help texts stay English (KiCad's own report
/// texts come in KiCad's language).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppLocale {
    #[default]
    English,
    Deutsch,
}

impl AppLocale {
    /// The text for this language. A text without a German entry is shown in English.
    pub fn t(self, en: &'static str) -> &'static str {
        if self == AppLocale::English {
            return en;
        }
        GERMAN
            .iter()
            .find(|(key, _)| *key == en)
            .map_or(en, |(_, de)| *de)
    }
}

const GERMAN: &[(&str, &str)] = &[
    ("File", "Datei"),
    ("Edit", "Bearbeiten"),
    ("View", "Ansicht"),
    ("Insert", "Einfügen"),
    ("Modify", "Ändern"),
    ("Commands", "Befehle"),
    ("Window", "Fenster"),
    ("Help", "Hilfe"),
    ("Load demo", "Demo laden"),
    ("Setup wizard", "Einrichtungsassistent"),
    ("Welcome to BoardCraft", "Willkommen bei BoardCraft"),
    ("Set up this machine", "Diesen Rechner einrichten"),
    ("Look around", "Nur umsehen"),
    ("Don't show this again", "Nicht mehr anzeigen"),
    ("Back", "Zurück"),
    ("Next", "Weiter"),
    ("Finish", "Fertig"),
    ("Close", "Schließen"),
    ("Found", "Gefunden"),
    ("Missing", "Fehlt"),
    ("Re-check tools", "Werkzeuge neu prüfen"),
    ("What this desk does", "Was dieser Platz macht"),
    ("Tools on this machine", "Werkzeuge auf diesem Rechner"),
    ("Load a demo", "Eine Demo laden"),
    ("Run the gates", "Die Gates ausführen"),
    ("Your own board", "Die eigene Platine"),
    ("Done", "Fertig"),
    ("Selected project", "Gewähltes Projekt"),
    ("No project is selected yet.", "Noch kein Projekt gewählt."),
    ("Load a demo first.", "Zuerst eine Demo laden."),
    ("Open EasyEDA Pro", "EasyEDA Pro öffnen"),
    ("Exit", "Beenden"),
    ("Re-evaluate gates (refresh view)", "Gates neu auswerten"),
    ("Theme: Dark", "Design: Dunkel"),
    ("Theme: Light", "Design: Hell"),
    ("Import KiCad project...", "KiCad-Projekt importieren..."),
    (
        "Edit simulation limits...",
        "Simulationsgrenzen bearbeiten...",
    ),
    (
        "Run all gates (toolchain, ERC, simulation, DRC)",
        "Alle Gates ausführen (Werkzeuge, ERC, Simulation, DRC)",
    ),
    (
        "Run toolchain check and ERC only",
        "Nur Werkzeugprüfung und ERC",
    ),
    ("Run ERC", "ERC ausführen"),
    (
        "Simulation: import schematic",
        "Simulation: Schaltplan importieren",
    ),
    (
        "Simulation: run transient and check limits",
        "Simulation: Transiente rechnen und Grenzen prüfen",
    ),
    ("Run DRC", "DRC ausführen"),
    ("Export fabrication pack", "Fertigungspaket exportieren"),
    ("Edit simulation limits", "Simulationsgrenzen bearbeiten"),
    ("Import KiCad project", "KiCad-Projekt importieren"),
    ("Load demo projects", "Demo-Projekte laden"),
    ("Re-check tools and gates", "Werkzeuge und Gates neu prüfen"),
    ("Help Center", "Hilfe-Center"),
    ("Command Palette", "Befehlspalette"),
    ("Command Palette...", "Befehlspalette..."),
    ("BoardCraft Help Center", "BoardCraft Hilfe-Center"),
    ("Keyboard shortcuts", "Tastenkürzel"),
    ("Keyboard Shortcuts...", "Tastenkürzel..."),
    ("Getting Started...", "Erste Schritte..."),
    (
        "Usage (GUI, CLI & MCP)...",
        "Bedienung (Fenster, CLI und MCP)...",
    ),
    ("Usage (GUI, CLI & MCP)", "Bedienung (Fenster, CLI und MCP)"),
    ("Tips & Tricks...", "Tipps und Tricks..."),
    ("Tips & Tricks", "Tipps und Tricks"),
    (
        "Common Pitfalls & Safety...",
        "Häufige Fehler und Sicherheit...",
    ),
    ("Common Pitfalls & Safety", "Häufige Fehler und Sicherheit"),
    ("Planned Extensions...", "Geplante Erweiterungen..."),
    ("Bundled Skills...", "Mitgelieferte Skills..."),
    ("Bundled Skills", "Mitgelieferte Skills"),
    ("Planned Extensions", "Geplante Erweiterungen"),
    (
        "Project Files & Docs...",
        "Projektdateien und Dokumentation...",
    ),
    ("Project Files & Docs", "Projektdateien und Dokumentation"),
    ("Licenses & Notices...", "Lizenzen und Hinweise..."),
    ("Licenses and notices", "Lizenzen und Hinweise"),
    ("About BoardCraft", "Über BoardCraft"),
    ("Get Started", "Erste Schritte"),
    ("Functions", "Funktionen"),
    ("Other Crafts", "Andere Crafts"),
    ("Setup guide", "Einrichtungsanleitung"),
    ("Usage manual", "Bedienungsanleitung"),
    ("EasyEDA", "EasyEDA"),
    ("Pitfalls manual", "Fehlerhandbuch"),
    ("Fleet map", "Flottenkarte"),
    ("Saschirob PDU", "Saschirob PDU"),
    ("Other crafts manual", "Handbuch andere Crafts"),
    ("Copy", "Kopieren"),
    ("Keys", "Tasten"),
    ("Action", "Aktion"),
    ("Version", "Version"),
    ("Safe Rust", "Sicheres Rust"),
    (
        "This crate forbids unsafe code.",
        "Diese Crate verbietet unsicheren Code.",
    ),
    ("Build date", "Baudatum"),
    (
        "Not stamped in this build.",
        "In diesem Build nicht erfasst.",
    ),
    ("Commit", "Commit"),
    (
        "Simulate before you route.",
        "Simulieren, bevor du routest.",
    ),
    ("Command palette", "Befehlspalette"),
    ("Zoom the window", "Fenster zoomen"),
    ("Close this dialog", "Diesen Dialog schließen"),
    ("Turn the board", "Platine drehen"),
    ("Projects", "Projekte"),
    ("Workbenches", "Arbeitsbereiche"),
    ("Toolchain", "Werkzeuge"),
    ("Re-probe", "Neu prüfen"),
    ("Schematic", "Schaltplan"),
    ("Board", "Platine"),
    ("Fabrication", "Fertigung"),
    ("Assistant", "Assistent"),
    (
        "No projects. File > Load demo.",
        "Keine Projekte. Datei > Demo laden.",
    ),
    ("Type to filter", "Tippen zum Filtern"),
    ("No command matches.", "Kein Befehl passt."),
];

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
    pub help_topic: Option<HelpTopic>,
    pub shortcuts: bool,
    pub licenses: bool,
    pub about: bool,
    pub command_palette: bool,
    pub import_kicad: bool,
    pub edit_limits: bool,
    pub setup_wizard: bool,
    pub theme: Option<ThemeChoice>,
    pub locale: Option<AppLocale>,
}

/// Sets the flag of one command; the app runs it on the selected project.
pub type CommandFn = fn(&mut MenuActions);

/// Every command of the Commands menu, by its (English) menu text. The command palette
/// lists the same entries, so the two cannot drift apart.
pub const COMMANDS: &[(&str, CommandFn)] = &[
    ("Run all gates (toolchain, ERC, simulation, DRC)", |a| {
        a.tier2 = true
    }),
    ("Run toolchain check and ERC only", |a| a.tier1 = true),
    ("Run ERC", |a| a.erc = true),
    ("Simulation: import schematic", |a| a.spice_import = true),
    ("Simulation: run transient and check limits", |a| {
        a.spice_tran = true
    }),
    ("Run DRC", |a| a.drc = true),
    ("Export fabrication pack", |a| a.gerbers = true),
    ("Edit simulation limits", |a| a.edit_limits = true),
    ("Import KiCad project", |a| a.import_kicad = true),
    ("Load demo projects", |a| a.load_demo = true),
    ("Re-check tools and gates", |a| a.re_probe = true),
    ("Help Center", |a| a.help_center = true),
    ("Setup wizard", |a| a.setup_wizard = true),
];

/// How many leading entries of [`COMMANDS`] the Commands menu shows.
const COMMANDS_MENU_LEN: usize = 7;

pub fn menu_bar(
    ui: &mut egui::Ui,
    actions: &mut MenuActions,
    l: AppLocale,
    chrome: &mut DeskChrome<'_>,
) {
    egui::MenuBar::new().ui(ui, |ui| {
        ui.menu_button(l.t("File"), |ui| {
            if ui.button(l.t("Load demo")).clicked() {
                actions.load_demo = true;
                ui.close();
            }
            if ui.button(l.t("Setup wizard")).clicked() {
                actions.setup_wizard = true;
                ui.close();
            }
            if ui.button(l.t("Exit")).clicked() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
        ui.menu_button(l.t("Edit"), |ui| {
            if ui.button(l.t("Re-evaluate gates (refresh view)")).clicked() {
                actions.re_probe = true;
                ui.close();
            }
        });
        ui.menu_button(l.t("View"), |ui| {
            if ui.button(l.t("Theme: Dark")).clicked() {
                actions.theme = Some(ThemeChoice::Dark);
                ui.close();
            }
            if ui.button(l.t("Theme: Light")).clicked() {
                actions.theme = Some(ThemeChoice::Light);
                ui.close();
            }
            ui.separator();
            if ui.button("Language: English").clicked() {
                actions.locale = Some(AppLocale::English);
                ui.close();
            }
            if ui.button("Sprache: Deutsch").clicked() {
                actions.locale = Some(AppLocale::Deutsch);
                ui.close();
            }
            ui.separator();
            let side = chrome_label(ChromeKey::ShowSidebar, chrome.locale.locale);
            if ui.checkbox(&mut chrome.layout.nav, side).changed() {
                *chrome.layout_dirty = true;
            }
            let bar = chrome_label(ChromeKey::ShowButtonbar, chrome.locale.locale);
            if ui.checkbox(&mut chrome.layout.quick, bar).changed() {
                *chrome.layout_dirty = true;
            }
            ui.menu_button(
                chrome_label(ChromeKey::InterfaceSkin, chrome.locale.locale),
                |ui| {
                    for skin in SkinId::ALL {
                        if ui
                            .selectable_label(chrome.skin.skin == skin, skin.label())
                            .clicked()
                        {
                            chrome.skin.select(skin);
                            ui.close();
                        }
                    }
                },
            );
            let mut picked = chrome.locale.locale;
            if locale_selector(ui, "boardcraft_locale_menu", &mut picked) {
                chrome.locale.select(picked);
            }
        });
        ui.menu_button(l.t("Insert"), |ui| {
            if ui.button(l.t("Import KiCad project...")).clicked() {
                actions.import_kicad = true;
                ui.close();
            }
        });
        ui.menu_button(l.t("Modify"), |ui| {
            if ui.button(l.t("Edit simulation limits...")).clicked() {
                actions.edit_limits = true;
                ui.close();
            }
        });
        ui.menu_button(l.t("Commands"), |ui| {
            for (label, run) in COMMANDS.iter().take(COMMANDS_MENU_LEN) {
                if ui.button(l.t(label)).clicked() {
                    run(actions);
                    ui.close();
                }
            }
        });
        ui.menu_button(l.t("Window"), |ui| {
            if ui.button(l.t("Command Palette")).clicked() {
                actions.command_palette = true;
                ui.close();
            }
            if ui.button(l.t("Help Center")).clicked() {
                actions.help_center = true;
                ui.close();
            }
            ui.separator();
            let chat = chrome_label(ChromeKey::ShowChatDock, chrome.locale.locale);
            if ui.checkbox(chrome.chat_open, chat).changed() {
                // The flag is the chat panel's open bit. Nothing else to store.
            }
            if ui
                .button(chrome_label(ChromeKey::LlmSettings, chrome.locale.locale))
                .clicked()
            {
                *chrome.settings_open = true;
                ui.close();
            }
        });
        ui.menu_button(l.t("Help"), |ui| {
            if ui.button(l.t("Command Palette...")).clicked() {
                actions.command_palette = true;
                ui.close();
            }
            if ui.button(l.t("Keyboard Shortcuts...")).clicked() {
                actions.shortcuts = true;
                ui.close();
            }
            ui.separator();
            if ui.button(l.t("Getting Started...")).clicked() {
                actions.help_topic = Some(HelpTopic::GetStarted);
                ui.close();
            }
            if ui.button(l.t("Usage (GUI, CLI & MCP)...")).clicked() {
                actions.help_topic = Some(HelpTopic::Usage);
                ui.close();
            }
            if ui.button(l.t("Tips & Tricks...")).clicked() {
                actions.help_topic = Some(HelpTopic::Tips);
                ui.close();
            }
            if ui.button(l.t("Common Pitfalls & Safety...")).clicked() {
                actions.help_topic = Some(HelpTopic::Pitfalls);
                ui.close();
            }
            if ui.button(l.t("Planned Extensions...")).clicked() {
                actions.help_topic = Some(HelpTopic::Planned);
                ui.close();
            }
            if ui.button(l.t("Bundled Skills...")).clicked() {
                actions.help_topic = Some(HelpTopic::Skills);
                ui.close();
            }
            if ui.button(l.t("Project Files & Docs...")).clicked() {
                actions.help_topic = Some(HelpTopic::FullManual);
                ui.close();
            }
            ui.separator();
            if ui.button(l.t("Licenses & Notices...")).clicked() {
                actions.licenses = true;
                ui.close();
            }
            if ui.button(l.t("About BoardCraft")).clicked() {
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
    l: AppLocale,
) {
    ui.heading(l.t("Projects"));
    ui.separator();
    if projects.is_empty() {
        ui.label(l.t("No projects. File > Load demo."));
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
    ui.heading(l.t("Workbenches"));
    ui.separator();
    for wb in Workbench::ALL {
        if ui
            .selectable_label(*workbench == *wb, l.t(wb.label()))
            .clicked()
        {
            *workbench = *wb;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_is_returned_unchanged_and_unknown_german_falls_back() {
        assert_eq!(AppLocale::English.t("Board"), "Board");
        assert_eq!(AppLocale::Deutsch.t("Board"), "Platine");
        assert_eq!(AppLocale::Deutsch.t("Gates"), "Gates");
    }

    /// The switch must not be a label that changes nothing: every menu title, every
    /// command and every workbench but "Gates" and "Simulation" has a German text.
    #[test]
    fn german_covers_menus_commands_and_workbenches() {
        let de = AppLocale::Deutsch;
        for menu in [
            "File", "Edit", "View", "Insert", "Modify", "Commands", "Window", "Help",
        ] {
            assert_ne!(de.t(menu), menu, "menu {menu} has no German text");
        }
        for (label, _) in COMMANDS {
            assert_ne!(de.t(label), *label, "command {label} has no German text");
        }
        for wb in Workbench::ALL {
            let same_in_german = matches!(wb, Workbench::Gates | Workbench::Simulation);
            assert_eq!(de.t(wb.label()) == wb.label(), same_in_german);
        }
    }

    #[test]
    fn the_commands_menu_is_a_prefix_of_the_palette_list() {
        assert!(COMMANDS_MENU_LEN <= COMMANDS.len());
    }

    #[test]
    fn help_suite_labels_have_full_german_words() {
        let de = AppLocale::Deutsch;
        for label in [
            "Command Palette...",
            "Keyboard Shortcuts...",
            "Getting Started...",
            "Usage (GUI, CLI & MCP)...",
            "Tips & Tricks...",
            "Common Pitfalls & Safety...",
            "Planned Extensions...",
            "Bundled Skills...",
            "Project Files & Docs...",
            "Licenses & Notices...",
            "About BoardCraft",
            "Get Started",
            "Functions",
            "Usage (GUI, CLI & MCP)",
            "Tips & Tricks",
            "Common Pitfalls & Safety",
            "Planned Extensions",
            "Bundled Skills",
            "Other Crafts",
            "Setup guide",
            "Usage manual",
            "Pitfalls manual",
            "Fleet map",
            "Other crafts manual",
            "Copy",
        ] {
            let shown = de.t(label);
            assert_ne!(shown, label, "{label}");
            assert!(shown.chars().count() >= 4, "{label} -> {shown}");
        }
    }
}
