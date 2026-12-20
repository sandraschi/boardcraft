use boardcraft_core::{HelpTopic, ABOUT_TEXT, APP_VERSION, LICENSES_TEXT};
use eframe::egui;
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};

use crate::shell::AppLocale;

pub fn render_help_center(ctx: &egui::Context, open: &mut bool, tab: &mut HelpTopic, l: AppLocale) {
    if !*open {
        return;
    }
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        *open = false;
        return;
    }
    if !HelpTopic::SIDE.contains(tab) {
        *tab = HelpTopic::GetStarted;
    }
    let screen = ctx.content_rect().size();
    let width = (screen.x * 0.75).clamp(screen.x.min(760.0), screen.x);
    let height = (screen.y * 0.80).clamp(screen.y.min(520.0), screen.y);
    egui::Window::new(l.t("BoardCraft Help Center"))
        .open(open)
        .default_size([width, height])
        .min_size([screen.x.min(760.0), screen.y.min(520.0)])
        .resizable(true)
        .show(ctx, |ui| {
            // Two columns with reserved widths. A horizontal row that only
            // set max_width let the body scroll area cover the tab buttons,
            // so clicks never changed the page.
            let raw_h = ui.available_height();
            let body_h = if raw_h.is_finite() {
                raw_h.max(280.0)
            } else {
                520.0
            };
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    egui::vec2(220.0, body_h),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt("boardcraft_help_tabs")
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.set_width(200.0);
                                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                                for topic in HelpTopic::SIDE {
                                    if ui
                                        .selectable_label(*tab == *topic, l.t(topic.label()))
                                        .clicked()
                                    {
                                        *tab = *topic;
                                    }
                                }
                            });
                    },
                );
                ui.separator();
                let page = *tab;
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width().max(280.0), body_h),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.horizontal(|ui| {
                            ui.heading(l.t(page.label()));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.button(l.t("Copy")).clicked() {
                                        ui.ctx().copy_text(page.body().to_string());
                                    }
                                },
                            );
                        });
                        egui::ScrollArea::vertical()
                            .id_salt(("boardcraft_help_body", page.label()))
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                show_markdown(ui, page.body());
                            });
                    },
                );
            });
        });
}

fn show_markdown(ui: &mut egui::Ui, markdown: &str) {
    // A cache kept across topics kept showing the first page after a tab click.
    let mut cache = CommonMarkCache::default();
    CommonMarkViewer::new().show(ui, &mut cache, markdown);
}

pub fn render_about(ctx: &egui::Context, open: &mut bool, l: AppLocale) {
    if !*open {
        return;
    }
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        *open = false;
        return;
    }
    egui::Window::new(l.t("About BoardCraft"))
        .open(open)
        .collapsible(false)
        .resizable(true)
        .default_width(480.0)
        .min_width(480.0)
        .show(ctx, |ui| {
            ui.heading(format!("BoardCraft v{APP_VERSION}"));
            egui::Grid::new("boardcraft_about")
                .num_columns(2)
                .striped(true)
                .show(ui, |ui| {
                    ui.label(l.t("Version"));
                    ui.label(APP_VERSION);
                    ui.end_row();
                    ui.label(l.t("Safe Rust"));
                    ui.label(l.t("This crate forbids unsafe code."));
                    ui.end_row();
                    ui.label(l.t("Build date"));
                    ui.label(l.t("Not stamped in this build."));
                    ui.end_row();
                    ui.label(l.t("Commit"));
                    ui.label(l.t("Not stamped in this build."));
                    ui.end_row();
                });
            ui.separator();
            ui.label(ABOUT_TEXT);
            ui.label(l.t("Simulate before you route."));
        });
}

pub fn render_licenses(ctx: &egui::Context, open: &mut bool, l: AppLocale) {
    if !*open {
        return;
    }
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        *open = false;
        return;
    }
    egui::Window::new(l.t("Licenses & Notices..."))
        .open(open)
        .resizable(true)
        .default_size([640.0, 480.0])
        .min_size([640.0, 480.0])
        .show(ctx, |ui| {
            ui.heading(l.t("Licenses & Notices..."));
            ui.separator();
            egui::ScrollArea::vertical()
                .id_salt("boardcraft_licenses")
                .show(ui, |ui| {
                    show_markdown(ui, LICENSES_TEXT);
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
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        *open = false;
        return;
    }
    let mut chosen: Option<fn(&mut crate::shell::MenuActions)> = None;
    egui::Window::new(l.t("Command Palette"))
        .id(egui::Id::unique("boardcraft_command_palette"))
        .open(open)
        .collapsible(false)
        .resizable(true)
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

pub fn render_shortcuts(ctx: &egui::Context, open: &mut bool, filter: &mut String, l: AppLocale) {
    if !*open {
        return;
    }
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        *open = false;
        return;
    }
    egui::Window::new(l.t("Keyboard Shortcuts..."))
        .open(open)
        .resizable(true)
        .default_size([560.0, 440.0])
        .min_size([560.0, 440.0])
        .show(ctx, |ui| {
            ui.add(
                egui::TextEdit::singleline(filter)
                    .hint_text(l.t("Type to filter"))
                    .desired_width(f32::INFINITY),
            );
            let needle = filter.trim().to_lowercase();
            shortcut_group(
                ui,
                l,
                &needle,
                "Window",
                &[
                    ("F1", "Keyboard shortcuts"),
                    ("Ctrl+/", "Keyboard shortcuts"),
                    ("Ctrl+K", "Command palette"),
                    ("Ctrl+,", "Settings"),
                    ("Ctrl + mouse wheel", "Zoom the window"),
                    ("Esc", "Close this dialog"),
                ],
            );
            shortcut_group(
                ui,
                l,
                &needle,
                "Board",
                &[("Drag in Board view", "Turn the board")],
            );
        });
}

fn shortcut_group(
    ui: &mut egui::Ui,
    l: AppLocale,
    needle: &str,
    title: &'static str,
    rows: &[(&'static str, &'static str)],
) {
    let shown: Vec<(&str, &str)> = rows
        .iter()
        .copied()
        .filter(|(keys, action)| {
            needle.is_empty()
                || keys.to_lowercase().contains(needle)
                || l.t(action).to_lowercase().contains(needle)
                || l.t(title).to_lowercase().contains(needle)
        })
        .collect();
    if shown.is_empty() {
        return;
    }
    ui.heading(l.t(title));
    egui::Grid::new(("boardcraft_keys", title))
        .num_columns(2)
        .striped(true)
        .show(ui, |ui| {
            ui.strong(l.t("Keys"));
            ui.strong(l.t("Action"));
            ui.end_row();
            for (keys, action) in shown {
                ui.monospace(keys);
                ui.label(l.t(action));
                ui.end_row();
            }
        });
}
