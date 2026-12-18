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
pub const OPERATOR_SKILL: &str = include_str!("../../../skills/boardcraft-operator/SKILL.md");

/// The seven `HELP.md` sections the Help Center tabs are named after.
pub const HELP_SECTIONS: &[&str] = &[
    "Get Started",
    "Functions",
    "Usage (GUI, CLI & MCP)",
    "Tips & Tricks",
    "Common Pitfalls & Safety",
    "Planned Extensions",
    "Other Crafts",
];

/// Slice one `## ` section out of [`HELP_MD`], including its heading.
/// A missing heading returns a static sentence so the tab can say so.
pub fn help_section(heading: &str) -> &'static str {
    let at_start = format!("## {heading}\n");
    let later = format!("\n## {heading}\n");
    let at = if HELP_MD.starts_with(&at_start) {
        0
    } else if let Some(pos) = HELP_MD.find(&later) {
        pos + 1
    } else {
        return "This section is missing from HELP.md.";
    };
    let rest = &HELP_MD[at..];
    let body_from = at_start.len();
    if body_from > rest.len() {
        return rest;
    }
    if let Some(rel) = rest[body_from..].find("\n## ") {
        &rest[..body_from + rel]
    } else {
        rest
    }
}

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
                HelpTopic::Functions,
                HelpTopic::Usage,
                HelpTopic::Tips,
                HelpTopic::Pitfalls,
                HelpTopic::Planned,
                HelpTopic::SetupGuide,
                HelpTopic::UsageManual,
                HelpTopic::Easyeda,
                HelpTopic::Gates,
                HelpTopic::PitfallsManual,
                HelpTopic::Skills,
            ],
            HelpPanel::Ecosystem => &[
                HelpTopic::OtherCrafts,
                HelpTopic::OtherCraftsManual,
                HelpTopic::FleetMap,
                HelpTopic::SaschirobDogfood,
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
    Functions,
    Usage,
    Tips,
    Pitfalls,
    Planned,
    OtherCrafts,
    SetupGuide,
    UsageManual,
    Easyeda,
    Gates,
    PitfallsManual,
    FleetMap,
    SaschirobDogfood,
    OtherCraftsManual,
    FullManual,
    Skills,
}

impl HelpTopic {
    /// Side-tab order. The seven standard sections come first. Longer embedded
    /// pages stay after them so nothing that used to be a topic disappears.
    pub const SIDE: &[HelpTopic] = &[
        HelpTopic::GetStarted,
        HelpTopic::Functions,
        HelpTopic::Usage,
        HelpTopic::Tips,
        HelpTopic::Pitfalls,
        HelpTopic::Planned,
        HelpTopic::OtherCrafts,
        HelpTopic::Skills,
        HelpTopic::SetupGuide,
        HelpTopic::UsageManual,
        HelpTopic::Easyeda,
        HelpTopic::Gates,
        HelpTopic::PitfallsManual,
        HelpTopic::FleetMap,
        HelpTopic::SaschirobDogfood,
        HelpTopic::OtherCraftsManual,
        HelpTopic::FullManual,
    ];

    pub const ALL: &[HelpTopic] = Self::SIDE;

    pub fn panel(self) -> HelpPanel {
        match self {
            HelpTopic::GetStarted
            | HelpTopic::Functions
            | HelpTopic::Usage
            | HelpTopic::Tips
            | HelpTopic::Pitfalls
            | HelpTopic::Planned
            | HelpTopic::SetupGuide
            | HelpTopic::UsageManual
            | HelpTopic::Easyeda
            | HelpTopic::Gates
            | HelpTopic::PitfallsManual
            | HelpTopic::Skills => HelpPanel::Operator,
            HelpTopic::OtherCrafts
            | HelpTopic::OtherCraftsManual
            | HelpTopic::FleetMap
            | HelpTopic::SaschirobDogfood => HelpPanel::Ecosystem,
            HelpTopic::FullManual => HelpPanel::Reference,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            HelpTopic::GetStarted => "Get Started",
            HelpTopic::Functions => "Functions",
            HelpTopic::Usage => "Usage (GUI, CLI & MCP)",
            HelpTopic::Tips => "Tips & Tricks",
            HelpTopic::Pitfalls => "Common Pitfalls & Safety",
            HelpTopic::Planned => "Planned Extensions",
            HelpTopic::OtherCrafts => "Other Crafts",
            HelpTopic::SetupGuide => "Setup guide",
            HelpTopic::UsageManual => "Usage manual",
            HelpTopic::Easyeda => "EasyEDA",
            HelpTopic::Gates => "Gates",
            HelpTopic::PitfallsManual => "Pitfalls manual",
            HelpTopic::FleetMap => "Fleet map",
            HelpTopic::SaschirobDogfood => "Saschirob PDU",
            HelpTopic::OtherCraftsManual => "Other crafts manual",
            HelpTopic::FullManual => "Project Files & Docs",
            HelpTopic::Skills => "Bundled Skills",
        }
    }

    pub fn body(self) -> &'static str {
        match self {
            HelpTopic::GetStarted => help_section("Get Started"),
            HelpTopic::Functions => help_section("Functions"),
            HelpTopic::Usage => help_section("Usage (GUI, CLI & MCP)"),
            HelpTopic::Tips => help_section("Tips & Tricks"),
            HelpTopic::Pitfalls => help_section("Common Pitfalls & Safety"),
            HelpTopic::Planned => help_section("Planned Extensions"),
            HelpTopic::OtherCrafts => help_section("Other Crafts"),
            HelpTopic::SetupGuide => GET_STARTED,
            HelpTopic::UsageManual => USAGE,
            HelpTopic::Easyeda => EASYEDA,
            HelpTopic::Gates => GATES,
            HelpTopic::PitfallsManual => PITFALLS,
            HelpTopic::FleetMap => FLEET_MAP,
            HelpTopic::SaschirobDogfood => SASCHIROB_DOGFOOD,
            HelpTopic::OtherCraftsManual => OTHER_CRAFTS,
            HelpTopic::FullManual => HELP_MD,
            HelpTopic::Skills => OPERATOR_SKILL,
        }
    }
}

pub const LICENSES_TEXT: &str = r#"# BoardCraft licenses

BoardCraft source in this repository: MIT OR Apache-2.0 (see LICENSE files).

External tools (not bundled, user-installed):

- KiCad (GPL) - invoked as kicad-cli subprocess only
- BetterSPICE (AGPL + Commons Clause) - invoked as bspice subprocess only
- EasyEDA Pro (proprietary freeware) - user-installed desktop client. BoardCraft only records the exe path

BoardCraft does not redistribute KiCad, BetterSPICE, EasyEDA, or vendor model libraries.

The workspace lint `unsafe_code = forbid` applies to BoardCraft's own crates.
"#;

pub const ABOUT_TEXT: &str = concat!(
    "BoardCraft - simulate before you route.\n",
    "KiCad + BetterSPICE gate orchestration for the Storytold craft suite.\n",
    "Pairs with MakerCraft on the physical bench.\n"
);

#[cfg(test)]
mod tests {
    use super::{HelpTopic, HELP_SECTIONS};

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

    #[test]
    fn help_md_sections_match_the_seven_headings() {
        for (index, heading) in HELP_SECTIONS.iter().enumerate() {
            let body = super::help_section(heading);
            assert!(
                body.starts_with(&format!("## {heading}\n")),
                "{heading} missing"
            );
            assert!(
                !body[heading.len() + 4..].contains("\n## "),
                "{heading} ran into the next section"
            );
            assert_eq!(HelpTopic::SIDE[index].label(), *heading);
        }
    }
}
