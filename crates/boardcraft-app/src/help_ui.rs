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
            ui.label(format!(
                "{} — {}",
                panel.label(),
                tab.label()
            ));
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

pub fn render_command_palette(ctx: &egui::Context, open: &mut bool) {
    if !*open {
        return;
    }
    let text = "Command Palette\n\nTier 2 walkthrough\nRun ERC\nSpice import\nSpice tran\nRun DRC\nExport gerbers\nLoad demo\n";
    egui::Window::new("Command Palette")
        .open(open)
        .show(ctx, |ui| {
            ui.label("Quick actions (use Commands menu or list below):");
            ui.monospace(text);
        });
}

pub fn render_shortcuts(ctx: &egui::Context, open: &mut bool) {
    if !*open {
        return;
    }
    let text = "F1 — Help Center\nCtrl+K — Command Palette\n";
    egui::Window::new("Keyboard shortcuts")
        .open(open)
        .show(ctx, |ui| {
            ui.monospace(text);
        });
}