//! Catalog search and the Downloads list for ready-made board designs.

use eframe::egui;
use serde_json::Value;

use boardcraft_core::paths::shorten_home;

use crate::shell::AppLocale;

pub struct CatalogState {
    pub query: String,
    pub source_kicad: bool,
    pub source_github: bool,
    pub source_kitspace: bool,
    pub source_oshwhub: bool,
    pub source_openhardware: bool,
    pub source_gitlab: bool,
    pub page: u32,
    pub hits: Vec<Value>,
    pub source_errors: Vec<Value>,
    pub status: String,
    pub downloads: Vec<Value>,
    pub searched: bool,
}

impl Default for CatalogState {
    fn default() -> Self {
        Self {
            query: "esp32".into(),
            source_kicad: true,
            source_github: true,
            source_kitspace: true,
            source_oshwhub: true,
            source_openhardware: true,
            source_gitlab: true,
            page: 1,
            hits: Vec::new(),
            source_errors: Vec::new(),
            status: String::new(),
            downloads: Vec::new(),
            searched: false,
        }
    }
}

impl CatalogState {
    pub fn selected_sources(&self) -> Vec<String> {
        let mut out = Vec::new();
        if self.source_kicad {
            out.push("kicad_demos".into());
        }
        if self.source_github {
            out.push("github".into());
        }
        if self.source_kitspace {
            out.push("kitspace".into());
        }
        if self.source_oshwhub {
            out.push("oshwhub".into());
        }
        if self.source_openhardware {
            out.push("openhardware".into());
        }
        if self.source_gitlab {
            out.push("gitlab".into());
        }
        out
    }
}

pub struct CatalogClick {
    pub search: bool,
    pub download: Option<(String, String, bool)>,
    pub open_downloads: bool,
}

pub struct DownloadsClick {
    pub refresh: bool,
    pub open: Option<(String, String)>,
}

pub fn render_catalog(
    ui: &mut egui::Ui,
    locale: AppLocale,
    state: &mut CatalogState,
) -> CatalogClick {
    let mut click = CatalogClick {
        search: false,
        download: None,
        open_downloads: false,
    };
    ui.heading(locale.t("Catalog"));
    ui.label(locale.t(
        "Search ready-made board designs from KiCad demos, GitHub, Kitspace, OSHWHub, Open Hardware Directory, and GitLab. Download a hit, then open it as a BoardCraft project when a KiCad file is in the download.",
    ));
    ui.horizontal(|ui| {
        ui.label(locale.t("Search"));
        ui.text_edit_singleline(&mut state.query);
        if ui.button(locale.t("Search boards")).clicked() {
            click.search = true;
        }
        if ui.button(locale.t("Show downloads")).clicked() {
            click.open_downloads = true;
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.checkbox(&mut state.source_kicad, locale.t("KiCad demos"));
        ui.checkbox(&mut state.source_github, "GitHub");
        ui.checkbox(&mut state.source_kitspace, "Kitspace");
        ui.checkbox(&mut state.source_oshwhub, "OSHWHub");
        ui.checkbox(
            &mut state.source_openhardware,
            locale.t("Open Hardware Directory"),
        );
        ui.checkbox(&mut state.source_gitlab, "GitLab");
    });
    if !state.status.is_empty() {
        ui.label(&state.status);
    }
    for err in &state.source_errors {
        let source = err.get("source").and_then(Value::as_str).unwrap_or("?");
        let message = err.get("error").and_then(Value::as_str).unwrap_or("");
        ui.label(format!("{source}: {message}"));
    }
    ui.separator();
    if state.hits.is_empty() {
        ui.label(locale.t("No catalog results yet. Search to list ready-made boards."));
    }
    egui::ScrollArea::vertical().show(ui, |ui| {
        for hit in &state.hits {
            let source = hit.get("source").and_then(Value::as_str).unwrap_or("");
            let id = hit.get("id").and_then(Value::as_str).unwrap_or("");
            let title = hit.get("title").and_then(Value::as_str).unwrap_or(id);
            let desc = hit.get("description").and_then(Value::as_str).unwrap_or("");
            let page = hit.get("page_url").and_then(Value::as_str).unwrap_or("");
            let kicad = hit
                .get("kicad_likely")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            ui.group(|ui| {
                ui.label(format!("{title}  [{source}]"));
                if !desc.is_empty() {
                    ui.label(desc);
                }
                ui.label(page);
                ui.horizontal(|ui| {
                    if ui.button(locale.t("Download")).clicked() {
                        click.download = Some((source.to_string(), id.to_string(), false));
                    }
                    if kicad && ui.button(locale.t("Download and open")).clicked() {
                        click.download = Some((source.to_string(), id.to_string(), true));
                    }
                });
            });
            ui.add_space(6.0);
        }
    });
    click
}

pub fn render_downloads(
    ui: &mut egui::Ui,
    locale: AppLocale,
    state: &mut CatalogState,
) -> DownloadsClick {
    let mut click = DownloadsClick {
        refresh: false,
        open: None,
    };
    ui.heading(locale.t("Downloads"));
    ui.label(locale.t(
        "These are board designs already saved under the BoardCraft catalog folder. Open one when it contains a KiCad project file.",
    ));
    if ui.button(locale.t("Refresh downloads")).clicked() {
        click.refresh = true;
    }
    if !state.status.is_empty() {
        ui.label(&state.status);
    }
    ui.separator();
    if state.downloads.is_empty() {
        ui.label(locale.t("Nothing downloaded yet. Search the catalog first."));
    }
    for item in &state.downloads {
        let source = item.get("source").and_then(Value::as_str).unwrap_or("");
        let id = item.get("id").and_then(Value::as_str).unwrap_or("");
        let title = item.get("title").and_then(Value::as_str).unwrap_or(id);
        let dir = item.get("local_dir").and_then(Value::as_str).unwrap_or("");
        let ready = item
            .get("kicad_ready")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        ui.group(|ui| {
            ui.label(format!("{title}  [{source}]"));
            ui.label(shorten_home(dir));
            if ready {
                if ui.button(locale.t("Open in BoardCraft")).clicked() {
                    click.open = Some((source.to_string(), id.to_string()));
                }
            } else {
                ui.label(locale.t(
                    "No KiCad project file in this download. The source page is saved with the files.",
                ));
            }
        });
        ui.add_space(6.0);
    }
    click
}
