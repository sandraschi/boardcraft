//! Embedded operator docs for the Help Center (sources under `docs/help/` and root `HELP.md`).

pub const GET_STARTED: &str = include_str!("../../../docs/help/GET_STARTED.md");
pub const USAGE: &str = include_str!("../../../docs/help/USAGE.md");
pub const GATES: &str = include_str!("../../../docs/help/GATES.md");
pub const PITFALLS: &str = include_str!("../../../docs/help/PITFALLS.md");
pub const OTHER_CRAFTS: &str = include_str!("../../../docs/help/OTHER_CRAFTS.md");
pub const HELP_MD: &str = include_str!("../../../HELP.md");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelpTopic {
    GetStarted,
    Usage,
    Gates,
    Pitfalls,
    OtherCrafts,
    FullManual,
}

impl HelpTopic {
    pub const ALL: &[HelpTopic] = &[
        HelpTopic::GetStarted,
        HelpTopic::Usage,
        HelpTopic::Gates,
        HelpTopic::Pitfalls,
        HelpTopic::OtherCrafts,
        HelpTopic::FullManual,
    ];

    pub fn label(self) -> &'static str {
        match self {
            HelpTopic::GetStarted => "Get Started",
            HelpTopic::Usage => "Usage (GUI/CLI/MCP)",
            HelpTopic::Gates => "Gates",
            HelpTopic::Pitfalls => "Pitfalls",
            HelpTopic::OtherCrafts => "Other Crafts",
            HelpTopic::FullManual => "HELP.md",
        }
    }

    pub fn body(self) -> &'static str {
        match self {
            HelpTopic::GetStarted => GET_STARTED,
            HelpTopic::Usage => USAGE,
            HelpTopic::Gates => GATES,
            HelpTopic::Pitfalls => PITFALLS,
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

BoardCraft does not redistribute KiCad, BetterSPICE, or vendor model libraries.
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
}