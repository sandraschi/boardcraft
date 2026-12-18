//! Embedded operator docs for the Help Center (sources under `docs/help/` and root `HELP.md`).

pub const GET_STARTED: &str = include_str!("../../../docs/help/GET_STARTED.md");
pub const USAGE: &str = include_str!("../../../docs/help/USAGE.md");
pub const EASYEDA: &str = include_str!("../../../docs/help/EASYEDA.md");
pub const GATES: &str = include_str!("../../../docs/help/GATES.md");
pub const PITFALLS: &str = include_str!("../../../docs/help/PITFALLS.md");
pub const OTHER_CRAFTS: &str = include_str!("../../../docs/help/OTHER_CRAFTS.md");
pub const FLEET_MAP: &str = include_str!("../../../docs/help/FLEET_MAP.md");
pub const SASCHIROB_DOGFOOD: &str = include_str!("../../../docs/SASCHIROB_DOGFOOD.md");
pub const HELP_MD: &str = include_str!("../../../HELP.md");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelpPanel {
    Operator,
    Ecosystem,
    Reference,
}

impl HelpPanel {
    pub const ALL: &[HelpPanel] = &[
        HelpPanel::Operator,
        HelpPanel::Ecosystem,
        HelpPanel::Reference,
    ];

    pub fn label(self) -> &'static str {
        match self {
            HelpPanel::Operator => "Operator",
            HelpPanel::Ecosystem => "Ecosystem",
            HelpPanel::Reference => "Reference",
        }
    }

    pub fn topics(self) -> &'static [HelpTopic] {
        match self {
            HelpPanel::Operator => &[
                HelpTopic::GetStarted,
                HelpTopic::Usage,
                HelpTopic::Easyeda,
                HelpTopic::Gates,
                HelpTopic::Pitfalls,
            ],
            HelpPanel::Ecosystem => &[
                HelpTopic::FleetMap,
                HelpTopic::SaschirobDogfood,
                HelpTopic::OtherCrafts,
            ],
            HelpPanel::Reference => &[HelpTopic::FullManual],
        }
    }

    pub fn default_topic(self) -> HelpTopic {
        self.topics()[0]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelpTopic {
    GetStarted,
    Usage,
    Easyeda,
    Gates,
    Pitfalls,
    FleetMap,
    SaschirobDogfood,
    OtherCrafts,
    FullManual,
}

impl HelpTopic {
    pub const ALL: &[HelpTopic] = &[
        HelpTopic::GetStarted,
        HelpTopic::Usage,
        HelpTopic::Easyeda,
        HelpTopic::Gates,
        HelpTopic::Pitfalls,
        HelpTopic::FleetMap,
        HelpTopic::SaschirobDogfood,
        HelpTopic::OtherCrafts,
        HelpTopic::FullManual,
    ];

    pub fn panel(self) -> HelpPanel {
        match self {
            HelpTopic::GetStarted
            | HelpTopic::Usage
            | HelpTopic::Easyeda
            | HelpTopic::Gates
            | HelpTopic::Pitfalls => HelpPanel::Operator,
            HelpTopic::FleetMap | HelpTopic::SaschirobDogfood | HelpTopic::OtherCrafts => {
                HelpPanel::Ecosystem
            }
            HelpTopic::FullManual => HelpPanel::Reference,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            HelpTopic::GetStarted => "Get Started",
            HelpTopic::Usage => "Usage",
            HelpTopic::Easyeda => "EasyEDA",
            HelpTopic::Gates => "Gates",
            HelpTopic::Pitfalls => "Pitfalls",
            HelpTopic::FleetMap => "Fleet map",
            HelpTopic::SaschirobDogfood => "Saschirob PDU",
            HelpTopic::OtherCrafts => "Other Crafts",
            HelpTopic::FullManual => "HELP.md",
        }
    }

    pub fn body(self) -> &'static str {
        match self {
            HelpTopic::GetStarted => GET_STARTED,
            HelpTopic::Usage => USAGE,
            HelpTopic::Easyeda => EASYEDA,
            HelpTopic::Gates => GATES,
            HelpTopic::Pitfalls => PITFALLS,
            HelpTopic::FleetMap => FLEET_MAP,
            HelpTopic::SaschirobDogfood => SASCHIROB_DOGFOOD,
            HelpTopic::OtherCrafts => OTHER_CRAFTS,
            HelpTopic::FullManual => HELP_MD,
        }
    }
}

pub const LICENSES_TEXT: &str = r#"BoardCraft licenses

BoardCraft source in this repository: MIT OR Apache-2.0 (see LICENSE files).

External tools (not bundled, user-installed):

- KiCad (GPL) - invoked as kicad-cli subprocess only
- BetterSPICE (AGPL + Commons Clause) - invoked as bspice subprocess only
- EasyEDA Pro (proprietary freeware) - user-installed desktop client. BoardCraft only records the exe path

BoardCraft does not redistribute KiCad, BetterSPICE, EasyEDA, or vendor model libraries.
"#;

pub const ABOUT_TEXT: &str = concat!(
    "BoardCraft - simulate before you route.\n",
    "KiCad + BetterSPICE gate orchestration for the Storytold craft suite.\n",
    "Pairs with MakerCraft on the physical bench.\n"
);

#[cfg(test)]
mod tests {
    use super::HelpTopic;

    #[test]
    fn every_topic_has_body() {
        for topic in HelpTopic::ALL {
            assert!(topic.body().len() > 50, "{:?}", topic);
        }
    }

    #[test]
    fn labels_unique() {
        let mut labels = std::collections::HashSet::new();
        for topic in HelpTopic::ALL {
            assert!(labels.insert(topic.label()));
        }
    }

    #[test]
    fn every_topic_in_a_panel() {
        for topic in HelpTopic::ALL {
            let panel = topic.panel();
            assert!(panel.topics().contains(topic), "{topic:?}");
        }
    }
}
