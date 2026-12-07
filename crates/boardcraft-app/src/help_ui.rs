use boardcraft_core::{HelpPanel, HelpTopic, ABOUT_TEXT, APP_VERSION, LICENSES_TEXT};
use eframe::egui;

pub fn render_help_center(
    ctx: &egui::Context,
    open: &mut bool,
    panel: &mut HelpPanel,
    tab: &mut HelpTopic,
) {
    if !*open {
        return;
    }
    if !panel.topics().contains(tab) {
        *tab = panel.default_topic();
    }
    egui::Window::new("BoardCraft Help Center")
        .open(open)
        .default_size([760.0, 580.0])
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Panel:");
                for candidate in HelpPanel::ALL {
                    let selected = *panel == *candidate;
                    if ui.selectable_label(selected, candidate.label()).clicked() {
                        *panel = *candidate;
                        *tab = candidate.default_topic();
                    }
                }
            });
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                ui.label("Topic:");
                for topic in panel.topics() {
                    let selected = *tab == *topic;
                    if ui.selectable_label(selected, topic.label()).clicked() {
                        *tab = *topic;
                    }
                }
            });
            ui.separator();
            ui.label(format!("{} - {}", panel.label(), tab.label()));
            ui.separator();
            egui::ScrollArea::vertical()
                .id_salt(("boardcraft_help_scroll", panel.label(), tab.label()))
                .show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut topic_scratch(*tab))
                            .desired_width(f32::INFINITY)
                            .interactive(false)
                            .font(egui::TextStyle::Monospace),
                    );
                });
        });
}

fn topic_scratch(topic: HelpTopic) -> String {
    topic.body().to_string()
}

pub fn render_about(ctx: &egui::Context, open: &mut bool) {
    if !*open {
        return;
    }
    egui::Window::new("About BoardCraft")
        .open(open)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.heading(format!("BoardCraft v{APP_VERSION}"));
            ui.label(ABOUT_TEXT);
            ui.separator();
            ui.label("Simulate before you route.");
        });
}

pub fn render_licenses(ctx: &egui::Context, open: &mut bool) {
    if !*open {
        return;
    }
    egui::Window::new("Licenses and notices")
        .open(open)
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                let mut text = LICENSES_TEXT.to_string();
                ui.add(
                    egui::TextEdit::multiline(&mut text)
                        .desired_width(f32::INFINITY)
                        .interactive(false),
                );
            });
        });
}

/// Type to filter, click (or Enter for the first match) to run. Runs on the selected
/// project, exactly like the menu entry of the same name.
pub fn render_command_palette(
    ctx: &egui::Context,
    open: &mut bool,
    filter: &mut String,
    actions: &mut crate::shell::MenuActions,
    l: crate::shell::AppLocale,
) {
    if !*open {
        return;
    }
    let mut chosen: Option<fn(&mut crate::shell::MenuActions)> = None;
    egui::Window::new(l.t("Command Palette"))
        .id(egui::Id::unique("boardcraft_command_palette"))
        .open(open)
        .collapsible(false)
        .default_width(420.0)
        .show(ctx, |ui| {
            let field = ui.add(
                egui::TextEdit::singleline(filter)
                    .hint_text(l.t("Type to filter"))
                    .desired_width(f32::INFINITY),
            );
            field.request_focus();
            let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
            let needle = filter.trim().to_lowercase();
            let mut first = true;
            for (label, run) in crate::shell::COMMANDS {
                let shown = l.t(label);
                if !needle.is_empty() && !shown.to_lowercase().contains(&needle) {
                    continue;
                }
                let clicked = ui.selectable_label(first && enter, shown).clicked();
                if clicked || (first && enter) {
                    chosen = Some(*run);
                }
                first = false;
            }
            if first {
                ui.label(l.t("No command matches."));
            }
        });
    if let Some(run) = chosen {
        run(actions);
        filter.clear();
        *open = false;
    }
}

pub fn render_shortcuts(ctx: &egui::Context, open: &mut bool) {
    if !*open {
        return;
    }
    let text = "F1                  Help Center\nCtrl+K              Command Palette\nCtrl + mouse wheel  Zoom the window\nDrag in Board view  Turn the board\n";
    egui::Window::new("Keyboard shortcuts")
        .open(open)
        .show(ctx, |ui| {
            ui.monospace(text);
        });
}
