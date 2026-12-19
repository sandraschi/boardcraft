//! Desk language: menus, workbenches, and BoardCraft gate text.
//! KiCad and BetterSPICE report lines stay in the tool's own language.

use boardcraft_core::GateStatus;

#[path = "locale_east.rs"]
mod locale_east;
#[path = "locale_west.rs"]
mod locale_west;

/// UI language. Chrome picker offers the same seven codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppLocale {
    #[default]
    English,
    Deutsch,
    Francais,
    Espanol,
    Japanese,
    Korean,
    Chinese,
}

impl AppLocale {
    /// The text for this language. A text without an entry is shown in English.
    pub fn t(self, en: &'static str) -> &'static str {
        let table = match self {
            AppLocale::English => return en,
            AppLocale::Deutsch => locale_west::GERMAN,
            AppLocale::Francais => locale_west::FRENCH,
            AppLocale::Espanol => locale_west::SPANISH,
            AppLocale::Japanese => locale_east::JAPANESE,
            AppLocale::Korean => locale_east::KOREAN,
            AppLocale::Chinese => locale_east::CHINESE,
        };
        table
            .iter()
            .find(|(key, _)| *key == en)
            .map_or(en, |(_, text)| *text)
    }

    pub fn status_label(self, status: GateStatus) -> &'static str {
        self.t(match status {
            GateStatus::Pass => "PASS",
            GateStatus::Fail => "FAIL",
            GateStatus::Blocked => "BLOCKED",
            GateStatus::Skipped => "SKIP",
            GateStatus::Stale => "STALE",
            GateStatus::Unknown => "UNKNOWN",
        })
    }

    /// Translate a BoardCraft-authored gate line. Unknown tool output stays as written.
    pub fn gate_message(self, message: &str) -> String {
        if self == AppLocale::English {
            return message.to_string();
        }
        const EASY: &str = "; EasyEDA Pro client found";
        if let Some(head) = message.strip_suffix(EASY) {
            return format!(
                "{}; {}",
                self.gate_message(head),
                self.t("EasyEDA Pro client found")
            );
        }
        let exact = self.t_owned(message);
        if exact != message {
            return exact;
        }
        for gate in [
            "toolchain_ready",
            "schematic_erc",
            "simulation_transient",
            "layout_drc",
            "fabrication_bom",
        ] {
            let pending = format!("{gate} not run yet");
            if message == pending {
                return format!("{gate} {}", self.t("not run yet"));
            }
            let passed = format!("{gate} passed");
            if message == passed {
                return format!("{gate} {}", self.t("passed"));
            }
        }
        if let Some(reason) = message.strip_prefix("waived: ") {
            return format!("{}: {reason}", self.t("waived"));
        }
        message.to_string()
    }

    fn t_owned(self, en: &str) -> String {
        let table = match self {
            AppLocale::English => return en.to_string(),
            AppLocale::Deutsch => locale_west::GERMAN,
            AppLocale::Francais => locale_west::FRENCH,
            AppLocale::Espanol => locale_west::SPANISH,
            AppLocale::Japanese => locale_east::JAPANESE,
            AppLocale::Korean => locale_east::KOREAN,
            AppLocale::Chinese => locale_east::CHINESE,
        };
        table
            .iter()
            .find(|(key, _)| *key == en)
            .map_or_else(|| en.to_string(), |(_, text)| (*text).to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn french_changes_board_and_a_blocked_gate_line() {
        let fr = AppLocale::Francais;
        assert_eq!(fr.t("Board"), "Carte");
        assert_eq!(
            fr.gate_message("ERC must pass before simulation"),
            "L'ERC doit reussir avant la simulation"
        );
        assert_eq!(
            fr.gate_message("simulation_transient not run yet"),
            "simulation_transient pas encore execute"
        );
    }

    #[test]
    fn every_german_key_has_an_entry_in_the_other_tables() {
        for (key, _) in locale_west::GERMAN {
            assert!(
                locale_west::FRENCH.iter().any(|(k, _)| k == key),
                "fr missing {key}"
            );
            assert!(
                locale_west::SPANISH.iter().any(|(k, _)| k == key),
                "es missing {key}"
            );
            assert!(
                locale_east::JAPANESE.iter().any(|(k, _)| k == key),
                "ja missing {key}"
            );
            assert!(
                locale_east::KOREAN.iter().any(|(k, _)| k == key),
                "ko missing {key}"
            );
            assert!(
                locale_east::CHINESE.iter().any(|(k, _)| k == key),
                "zh missing {key}"
            );
        }
    }
}
