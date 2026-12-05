use boardcraft_core::{HelpTopic, ABOUT_TEXT, LICENSES_TEXT, APP_VERSION};
use eframe::egui;

pub fn render_help_center(ctx: &egui::Context, open: &mut bool, tab: &mut HelpTopic) {
    if !*open {
        return;
    }
    egui::Window::new("BoardCraft Help Center")
        .open(open)
        .default_size([720.0, 560.0])
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                for topic in HelpTopic::ALL {
                    let selected = *tab == *topic;
                    if ui.selectable_label(selected, topic.label()).clicked() {
                        *tab = *topic;
                    }
                }
            });
            ui.separator();
            egui::ScrollArea::vertical()
                .id_salt("boardcraft_help_scroll")
                .show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut topic_scratch(*tab))
                            .desired_width(f32::INFINITY)
                            .interactive(false),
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