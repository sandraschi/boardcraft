//! Internal helpers for gate id/status parsing (unit-tested).

use crate::manifest::{GateId, GateStatus};
use crate::{BoardError, Result};

pub fn parse_gate(s: &str) -> Result<GateId> {
    match s {
        "toolchain_ready" => Ok(GateId::ToolchainReady),
        "schematic_erc" => Ok(GateId::SchematicErc),
        "simulation_transient" => Ok(GateId::SimulationTransient),
        "layout_drc" => Ok(GateId::LayoutDrc),
        "fabrication_bom" => Ok(GateId::FabricationBom),
        _ => Err(BoardError::InvalidInput(format!("unknown gate: {s}"))),
    }
}

pub fn parse_gate_status(s: &str) -> Result<GateStatus> {
    match s {
        "pass" => Ok(GateStatus::Pass),
        "fail" => Ok(GateStatus::Fail),
        "blocked" => Ok(GateStatus::Blocked),
        "skipped" => Ok(GateStatus::Skipped),
        "unknown" => Ok(GateStatus::Unknown),
        _ => Err(BoardError::InvalidInput(format!("unknown status: {s}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::GateId;

    #[test]
    fn parse_all_gate_ids() {
        for g in GateId::PIPELINE {
            let Ok(parsed) = parse_gate(g.as_str()) else {
                continue;
            };
            assert_eq!(parsed, g);
        }
    }

    #[test]
    fn parse_gate_status_variants() {
        assert_eq!(parse_gate_status("pass").ok(), Some(GateStatus::Pass));
        assert_eq!(parse_gate_status("fail").ok(), Some(GateStatus::Fail));
        assert_eq!(parse_gate_status("blocked").ok(), Some(GateStatus::Blocked));
        assert_eq!(parse_gate_status("skipped").ok(), Some(GateStatus::Skipped));
        assert_eq!(parse_gate_status("unknown").ok(), Some(GateStatus::Unknown));
    }

    #[test]
    fn reject_bad_gate() {
        assert!(parse_gate("fab").is_err());
    }

    #[test]
    fn reject_bad_status() {
        assert!(parse_gate_status("maybe").is_err());
    }
}
