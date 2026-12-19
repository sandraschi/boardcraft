//! Shared craft chrome: skins, seven locales, sidebar and button bar,
//! chat dock, and the LLM settings page.
//!
//! The chat dock refuses a send when no model is selected (`LlmConfig`).

use craft_ai_ui::craft_ai_core::chat::ToolSpec;
use craft_ai_ui::{ChatHost, ChatPanel, LlmSettingsPanel};
use craft_biz_ui::i18n::{locale_selector, LocaleState};
use craft_biz_ui::shell::{Layout, UiSettings};
use craft_biz_ui::skins::{skin_settings_card, skin_toolbar_controls, SkinId, SkinState};
use serde_json::{json, Value};
use std::path::PathBuf;

use crate::shell::{AppLocale, Workbench};

pub struct StudioChrome {
    pub skin: SkinState,
    pub locale: LocaleState,
    pub layout: Layout,
    pub chat: ChatPanel,
    pub llm: LlmSettingsPanel,
    pub settings_open: bool,
}

impl StudioChrome {
    pub fn load() -> Self {
        let locale = LocaleState::load("boardcraft");
        let skin = SkinState::load("boardcraft");
        let stored = UiSettings::load(&ui_path());
        let mut layout = stored.layout;
        if !ui_path().is_file() {
            layout.nav = true;
            layout.quick = true;
        }
        Self {
            skin,
            locale,
            layout,
            chat: ChatPanel::new(),
            llm: LlmSettingsPanel::new("boardcraft"),
            settings_open: false,
        }
    }

    pub fn domain_locale(&self) -> AppLocale {
        match self.locale.locale {
            craft_biz_ui::i18n::AppLocale::En => AppLocale::English,
            craft_biz_ui::i18n::AppLocale::De => AppLocale::Deutsch,
            craft_biz_ui::i18n::AppLocale::Fr => AppLocale::Francais,
            craft_biz_ui::i18n::AppLocale::Es => AppLocale::Espanol,
            craft_biz_ui::i18n::AppLocale::Ja => AppLocale::Japanese,
            craft_biz_ui::i18n::AppLocale::Ko => AppLocale::Korean,
            craft_biz_ui::i18n::AppLocale::Zh => AppLocale::Chinese,
        }
    }

    pub fn apply_skin(&self, ctx: &egui::Context) {
        self.skin.apply_to_ctx(ctx);
    }

    pub fn pick_skin(&mut self, id: SkinId) {
        self.skin.select(id);
    }

    pub fn save_layout(&self) {
        let mut stored = UiSettings::load(&ui_path());
        stored.layout = self.layout;
        stored.lang = self.locale.locale.code().to_string();
        stored.skin = Some(format!("{:?}", self.skin.skin));
        let _ = stored.save(&ui_path());
    }

    pub fn button_bar(&mut self, ui: &mut egui::Ui, workbench: &mut Workbench, domain: AppLocale) {
        ui.horizontal_wrapped(|ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
            for wb in Workbench::ALL {
                if ui
                    .selectable_label(*workbench == *wb, domain.t(wb.label()))
                    .clicked()
                {
                    *workbench = *wb;
                }
            }
            skin_toolbar_controls(ui, &mut self.skin);
            let mut picked = self.locale.locale;
            if locale_selector(ui, "boardcraft_locale_bar", &mut picked) {
                self.locale.select(picked);
            }
        });
    }

    pub fn settings_page(&mut self, ui: &mut egui::Ui) {
        ui.heading(craft_biz_ui::i18n::t(
            craft_biz_ui::i18n::ChromeKey::LlmSettings,
            self.locale.locale,
        ));
        let close = self.domain_locale().t("Close");
        if ui.button(close).clicked() {
            self.settings_open = false;
        }
        ui.separator();
        skin_settings_card(ui, &mut self.skin);
        ui.separator();
        let mut picked = self.locale.locale;
        if locale_selector(ui, "boardcraft_locale_settings", &mut picked) {
            self.locale.select(picked);
        }
        ui.separator();
        self.llm.show(ui);
    }

    pub fn chat_dock(&mut self, ui: &mut egui::Ui, project: Option<&str>, status: &str) {
        let mut chat = std::mem::take(&mut self.chat);
        chat.lang_de = self.locale.locale.is_de();
        let mut host = DeskHost {
            project: project.map(str::to_string),
            status: status.to_string(),
        };
        chat.dock(ui, &mut host);
        if chat.settings_requested {
            self.settings_open = true;
            chat.settings_requested = false;
        }
        self.chat = chat;
    }
}

fn ui_path() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."));
    base.join("boardcraft").join("ui.json")
}

struct DeskHost {
    project: Option<String>,
    status: String,
}

impl ChatHost for DeskHost {
    fn app_name(&self) -> String {
        "BoardCraft".to_string()
    }

    fn app_id(&self) -> String {
        "boardcraft".to_string()
    }

    fn skills(&self) -> Vec<(String, String)> {
        vec![(
            "boardcraft-operator".to_string(),
            boardcraft_core::OPERATOR_SKILL.to_string(),
        )]
    }

    fn tools(&self) -> Vec<ToolSpec> {
        vec![ToolSpec {
            name: "boardcraft_status".to_string(),
            description: "Selected project and the status line. Read only.".to_string(),
            input_schema: json!({"type": "object", "properties": {}}),
            read_only: true,
        }]
    }

    fn status(&mut self) -> Value {
        json!({
            "project": self.project,
            "status": self.status,
        })
    }

    fn selection(&mut self) -> Option<Value> {
        self.project.clone().map(|id| json!({"project_id": id}))
    }

    fn call_tool(&mut self, name: &str, _args: &Value, _actor: &str) -> Result<Value, String> {
        if name == "boardcraft_status" {
            Ok(self.status())
        } else {
            Err(format!("unknown tool {name}"))
        }
    }
}
