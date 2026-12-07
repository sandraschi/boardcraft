//! Ollama-backed chat with read-only `dispatch` slash commands first.

use boardcraft_core::{dispatch, BoardStore, Command};
use eframe::egui;
use serde_json::Value;

#[derive(Debug, Clone, Default)]
pub struct LlmConfig {
    pub base_url: String,
    pub model: String,
}

impl LlmConfig {
    #[must_use]
    pub fn from_env() -> Self {
        let base_url = std::env::var("BOARDCRAFT_OLLAMA_URL")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "http://127.0.0.1:11434".to_string());
        let model = std::env::var("BOARDCRAFT_OLLAMA_MODEL")
            .ok()
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        Self { base_url, model }
    }
}

pub struct ChatAssistant {
    pub log: String,
    pub input: String,
    pub llm: LlmConfig,
    pub show_settings: bool,
    busy: bool,
    rx: Option<std::sync::mpsc::Receiver<Result<String, String>>>,
    selected_project: Option<String>,
}

impl ChatAssistant {
    #[must_use]
    pub fn new(selected_project: Option<String>) -> Self {
        let llm = LlmConfig::from_env();
        let intro = if llm.model.is_empty() {
            "Assistant: slash commands work without a model (/help, /status, /toolchain, /projects, /gates). Set BOARDCRAFT_OLLAMA_MODEL for Ollama chat.\n".to_string()
        } else {
            format!(
                "Assistant: Ollama model {}. Slash commands still run locally first.\n",
                llm.model
            )
        };
        Self {
            log: intro,
            input: String::new(),
            llm,
            show_settings: false,
            busy: false,
            rx: None,
            selected_project,
        }
    }

    pub fn set_project(&mut self, id: Option<String>) {
        self.selected_project = id;
    }

    pub fn poll(&mut self) {
        let Some(rx) = self.rx.as_ref() else {
            return;
        };
        if let Ok(res) = rx.try_recv() {
            self.busy = false;
            self.rx = None;
            match res {
                Ok(text) => {
                    self.log.push_str("\nAssistant: ");
                    self.log.push_str(&text);
                    self.log.push('\n');
                }
                Err(e) => {
                    self.log.push_str("\nAssistant (error): ");
                    self.log.push_str(&e);
                    self.log.push('\n');
                }
            }
        }
    }

    pub fn send(&mut self, store: &BoardStore) {
        let trimmed = self.input.trim().to_string();
        if trimmed.is_empty() || self.busy {
            return;
        }
        self.input.clear();
        self.log.push_str("\nUser: ");
        self.log.push_str(&trimmed);
        self.log.push('\n');

        if let Some(reply) = read_only_slash(store, &trimmed, self.selected_project.as_deref()) {
            self.log.push_str("\nAssistant: ");
            self.log.push_str(&reply);
            self.log.push('\n');
            return;
        }

        if self.llm.model.is_empty() {
            self.log.push_str(
                "\nAssistant: No model selected. Set BOARDCRAFT_OLLAMA_MODEL or use /help.\n",
            );
            return;
        }

        self.busy = true;
        // The model gets paths with the home folder shortened: the account name is not
        // needed to answer, and the chat endpoint may not be on this machine.
        let preprompt = boardcraft_core::paths::shorten_home(&assemble_preprompt(
            store,
            self.selected_project.as_deref(),
        ));
        let user = trimmed;
        let base = self.llm.base_url.trim_end_matches('/').to_string();
        let model = self.llm.model.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        self.rx = Some(rx);
        std::thread::spawn(move || {
            let res = ollama_chat(&base, &model, &preprompt, &user);
            let _ = tx.send(res);
        });
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, store: &BoardStore) {
        ui.horizontal(|ui| {
            ui.heading("Assistant");
            if ui.small_button("Settings").clicked() {
                self.show_settings = !self.show_settings;
            }
        });
        if self.show_settings {
            ui.group(|ui| {
                ui.label("Ollama URL (or BOARDCRAFT_OLLAMA_URL):");
                ui.text_edit_singleline(&mut self.llm.base_url);
                ui.label("Model (or BOARDCRAFT_OLLAMA_MODEL):");
                ui.text_edit_singleline(&mut self.llm.model);
            });
        }
        egui::ScrollArea::vertical()
            .id_salt("boardcraft_chat_log")
            .max_height(160.0)
            .show(ui, |ui| {
                ui.monospace(&self.log);
            });
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.input);
            let label = if self.busy { "..." } else { "Send" };
            if ui
                .add_enabled(!self.busy, egui::Button::new(label))
                .clicked()
            {
                self.send(store);
            }
        });
    }
}

const HELP_TEXT: &str = "Read-only slash: /help /status /toolchain /projects /gates [project-id]";

fn read_only_slash(store: &BoardStore, line: &str, project_id: Option<&str>) -> Option<String> {
    let line = line.trim();
    if !line.starts_with('/') {
        return None;
    }
    let mut parts = line.split_whitespace();
    let cmd = parts.next()?;
    match cmd {
        "/help" => Some(HELP_TEXT.into()),
        "/status" => dispatch_json(store, Command::Status),
        "/toolchain" => dispatch_json(store, Command::ProbeToolchain),
        "/projects" => dispatch_json(store, Command::ListProjects),
        "/gates" => {
            let pid = parts.next().or(project_id)?;
            dispatch_json(
                store,
                Command::EvaluateGates {
                    project_id: pid.to_string(),
                },
            )
        }
        _ => Some(format!("Unknown command {cmd}. {HELP_TEXT}")),
    }
}

fn dispatch_json(store: &BoardStore, cmd: Command) -> Option<String> {
    match dispatch(store, cmd) {
        Ok(v) => serde_json::to_string_pretty(&v)
            .ok()
            .map(|s| boardcraft_core::paths::shorten_home(&s)),
        Err(e) => Some(boardcraft_core::paths::shorten_home(&format!(
            "dispatch error: {e}"
        ))),
    }
}

fn assemble_preprompt(store: &BoardStore, project_id: Option<&str>) -> String {
    let mut out = String::from(
        "# BoardCraft assistant\n\
- Use the live snapshots below; do not invent gate results.\n\
- Mutating commands (ERC, DRC, gerbers) must be run by the operator.\n\n",
    );
    if let Ok(v) = dispatch(store, Command::Status) {
        out.push_str("## Status\n");
        out.push_str(&v.to_string());
        out.push('\n');
    }
    if let Ok(v) = dispatch(store, Command::ProbeToolchain) {
        out.push_str("## Toolchain\n");
        out.push_str(&v.to_string());
        out.push('\n');
    }
    if let Some(pid) = project_id {
        if let Ok(v) = dispatch(
            store,
            Command::EvaluateGates {
                project_id: pid.to_string(),
            },
        ) {
            out.push_str("## Gates (selected project)\n");
            out.push_str(&v.to_string());
            out.push('\n');
        }
    }
    out
}

fn ollama_chat(base: &str, model: &str, system: &str, user: &str) -> Result<String, String> {
    let url = format!("{base}/api/chat");
    let body = serde_json::json!({
        "model": model,
        "stream": false,
        "messages": [
            {"role": "system", "content": system},
            {"role": "user", "content": user},
        ],
    });
    let resp = ureq::post(&url)
        .set("Content-Type", "application/json")
        .send_json(body)
        .map_err(|e| format!("Ollama {url}: {e}"))?;
    if resp.status() != 200 {
        return Err(format!("Ollama HTTP {}", resp.status()));
    }
    let v: Value = resp.into_json().map_err(|e| format!("invalid JSON: {e}"))?;
    v.get("message")
        .and_then(|m| m.get("content"))
        .and_then(|c| c.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| "Ollama response missing message.content".to_string())
}
