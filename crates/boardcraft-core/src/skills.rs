//! Bundled operator skills for MCP `skill://` resources.

/// One embedded skill directory (`skills/<name>/SKILL.md`).
#[derive(Debug, Clone, Copy)]
pub struct BundledSkill {
    pub name: &'static str,
    pub description: &'static str,
    pub skill_md: &'static str,
}

const SKILLS: &[BundledSkill] = &[BundledSkill {
    name: "boardcraft-operator",
    description: "Gate-aware KiCad + bspice workflows for BoardCraft MCP",
    skill_md: include_str!("../../../skills/boardcraft-operator/SKILL.md"),
}];

pub fn skills_list() -> &'static [BundledSkill] {
    SKILLS
}

pub fn skill_by_name(name: &str) -> Option<&'static BundledSkill> {
    skills_list().iter().find(|s| s.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operator_skill_non_empty() {
        assert!(skill_by_name("boardcraft-operator").is_some_and(|s| {
            s.skill_md.contains("boardcraft_run_tier2")
        }));
    }
}
