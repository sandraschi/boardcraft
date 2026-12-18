use crate::manifest::{BoardProject, GateId, GateStatus};
#[cfg(test)]
use crate::manifest::{GateRecord, ImportReportSummary, ToolchainSnapshot};

#[derive(Debug, Clone)]
pub struct GateEvaluation {
    pub gate: GateId,
    pub status: GateStatus,
    pub message: String,
}

/// Evaluate against the files as they are now: a PASS or FAIL whose inputs changed since
/// the run reads STALE. Use this everywhere a user or agent sees gate status.
pub fn evaluate_current(project: &BoardProject) -> Vec<GateEvaluation> {
    evaluate_all(&crate::staleness::apply(project))
}

/// Pure evaluation of the recorded gate states (no file access).
pub fn evaluate_all(project: &BoardProject) -> Vec<GateEvaluation> {
    GateId::PIPELINE
        .iter()
        .map(|g| evaluate_one(project, *g))
        .collect()
}

pub fn evaluate_one(project: &BoardProject, gate: GateId) -> GateEvaluation {
    // An explicit skip (waiver with a reason, or "not applicable" recorded by a runner)
    // is shown as recorded; it does not depend on the gates before it.
    if gate != GateId::ToolchainReady {
        let record = project.gate(gate);
        if record.status == GateStatus::Skipped {
            return GateEvaluation {
                gate,
                status: GateStatus::Skipped,
                message: record.message,
            };
        }
    }
    let prereq = prerequisite_met(project, gate);
    if !prereq.met {
        return GateEvaluation {
            gate,
            status: GateStatus::Blocked,
            message: prereq.reason,
        };
    }

    let record = project.gate(gate);
    match record.status {
        GateStatus::Pass => GateEvaluation {
            gate,
            status: GateStatus::Pass,
            message: if record.message.is_empty() {
                format!("{} passed", gate.as_str())
            } else {
                record.message
            },
        },
        GateStatus::Fail => GateEvaluation {
            gate,
            status: GateStatus::Fail,
            message: record.message,
        },
        GateStatus::Skipped => GateEvaluation {
            gate,
            status: GateStatus::Skipped,
            message: record.message,
        },
        GateStatus::Blocked => GateEvaluation {
            gate,
            status: GateStatus::Blocked,
            message: record.message,
        },
        GateStatus::Stale => GateEvaluation {
            gate,
            status: GateStatus::Stale,
            message: record.message,
        },
        GateStatus::Unknown => GateEvaluation {
            gate,
            status: GateStatus::Unknown,
            message: if record.message.is_empty() {
                format!("{} not run yet", gate.as_str())
            } else {
                record.message
            },
        },
    }
}

struct Prereq {
    met: bool,
    reason: String,
}

fn prerequisite_met(project: &BoardProject, gate: GateId) -> Prereq {
    match gate {
        GateId::ToolchainReady => Prereq {
            met: true,
            reason: String::new(),
        },
        GateId::SchematicErc => toolchain_prereq(project),
        GateId::SimulationTransient => {
            let t = toolchain_prereq(project);
            if !t.met {
                return t;
            }
            if !spice_toolchain_ready(project) {
                return Prereq {
                    met: false,
                    reason: "BetterSPICE (bspice) not found; set BSPICE_PATH for simulation".into(),
                };
            }
            gate_pass_or_skipped(
                project,
                GateId::SchematicErc,
                "ERC must pass before simulation",
            )
        }
        GateId::LayoutDrc => {
            let t = toolchain_prereq(project);
            if !t.met {
                return t;
            }
            gate_pass_or_skipped(
                project,
                GateId::SimulationTransient,
                "simulation gate must pass, or be waived with a reason, before layout sign-off",
            )
        }
        GateId::FabricationBom => {
            let t = toolchain_prereq(project);
            if !t.met {
                return t;
            }
            layout_ready_for_fab(project)
        }
    }
}

fn toolchain_prereq(project: &BoardProject) -> Prereq {
    let snap = &project.toolchain;
    if snap.kicad_cli.is_some() {
        Prereq {
            met: true,
            reason: String::new(),
        }
    } else {
        Prereq {
            met: false,
            reason: "KiCad CLI (kicad-cli) must be on PATH or set KICAD_CLI_PATH".into(),
        }
    }
}

pub fn spice_toolchain_ready(project: &BoardProject) -> bool {
    project.toolchain.bspice.is_some()
}

fn layout_ready_for_fab(project: &BoardProject) -> Prereq {
    match project.gate(GateId::LayoutDrc).status {
        GateStatus::Pass | GateStatus::Skipped => Prereq {
            met: true,
            reason: String::new(),
        },
        _ => Prereq {
            met: false,
            reason: "DRC must pass (or be skipped for schematic-only) before fabrication export"
                .into(),
        },
    }
}

/// Met when the earlier gate passed or carries an explicit skip (waived / not applicable).
fn gate_pass_or_skipped(project: &BoardProject, gate: GateId, msg: &str) -> Prereq {
    match project.gate(gate).status {
        GateStatus::Pass | GateStatus::Skipped => Prereq {
            met: true,
            reason: String::new(),
        },
        _ => Prereq {
            met: false,
            reason: msg.to_string(),
        },
    }
}

// Test fixtures for the evaluation logic below. They are compiled for tests only: no
// shipped code path can plant a PASS that a tool did not produce.
#[cfg(test)]
pub(crate) fn apply_demo_toolchain_pass(project: &mut BoardProject) {
    project.toolchain = ToolchainSnapshot {
        kicad_cli: Some("demo-kicad-cli".into()),
        bspice: Some("demo-bspice".into()),
        ngspice: None,
        easyeda_pro: None,
    };
    project.set_gate(
        GateId::ToolchainReady,
        GateRecord {
            status: GateStatus::Pass,
            message: "demo toolchain".into(),
            ran_at: Some(chrono::Utc::now()),
            log_path: None,
            inputs: Vec::new(),
        },
    );
}

#[cfg(test)]
pub(crate) fn apply_demo_erc_pass(project: &mut BoardProject) {
    project.set_gate(
        GateId::SchematicErc,
        GateRecord {
            status: GateStatus::Pass,
            message: "demo ERC clean".into(),
            ran_at: Some(chrono::Utc::now()),
            log_path: None,
            inputs: Vec::new(),
        },
    );
}

#[cfg(test)]
pub(crate) fn apply_demo_sim_import(project: &mut BoardProject) {
    project.sim_import = Some(ImportReportSummary {
        matched: 12,
        low_confidence: 1,
        skipped: 0,
        blocking: false,
        components: 12,
        unmatched: 0,
        errors: 0,
        warnings: 0,
    });
    project.set_gate(
        GateId::SimulationTransient,
        GateRecord {
            status: GateStatus::Pass,
            message: "demo transient within limits".into(),
            ran_at: Some(chrono::Utc::now()),
            log_path: None,
            inputs: Vec::new(),
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::BoardProject;

    fn empty_project() -> BoardProject {
        BoardProject {
            id: "p1".into(),
            display_name: "test".into(),
            root_path: "fixtures/demo".into(),
            schematic_relpath: "divider.kicad_sch".into(),
            board_pcb_relpath: None,
            spice_bsc_relpath: None,
            gerber_dir: None,
            gates: std::collections::BTreeMap::new(),
            sim_limits: Vec::new(),
            sim_stop: None,
            sim_import: None,
            sim_import_inputs: Vec::new(),
            toolchain: ToolchainSnapshot {
                kicad_cli: None,
                bspice: None,
                ngspice: None,
                easyeda_pro: None,
            },
            is_demo: true,
        }
    }

    #[test]
    fn stale_simulation_blocks_layout() {
        let mut p = empty_project();
        apply_demo_toolchain_pass(&mut p);
        apply_demo_erc_pass(&mut p);
        p.set_gate(
            GateId::SimulationTransient,
            GateRecord {
                status: GateStatus::Stale,
                message: "stale: a.kicad_sch changed since the last pass; run this gate again"
                    .into(),
                ran_at: None,
                log_path: None,
                inputs: Vec::new(),
            },
        );
        assert_eq!(
            evaluate_one(&p, GateId::SimulationTransient).status,
            GateStatus::Stale
        );
        assert_eq!(
            evaluate_one(&p, GateId::LayoutDrc).status,
            GateStatus::Blocked
        );
    }

    #[test]
    fn waived_simulation_unblocks_layout() {
        let mut p = empty_project();
        apply_demo_toolchain_pass(&mut p);
        apply_demo_erc_pass(&mut p);
        p.set_gate(
            GateId::SimulationTransient,
            GateRecord {
                status: GateStatus::Skipped,
                message: "waived: digital board, nothing to simulate".into(),
                ran_at: None,
                log_path: None,
                inputs: Vec::new(),
            },
        );
        let sim = evaluate_one(&p, GateId::SimulationTransient);
        assert_eq!(sim.status, GateStatus::Skipped);
        assert!(sim.message.starts_with("waived:"));
        let layout = evaluate_one(&p, GateId::LayoutDrc);
        assert_ne!(layout.status, GateStatus::Blocked);
    }

    #[test]
    fn waiver_holds_without_bspice() {
        let mut p = empty_project();
        p.toolchain.kicad_cli = Some("kicad".into());
        p.set_gate(
            GateId::SimulationTransient,
            GateRecord {
                status: GateStatus::Skipped,
                message: "waived: no analog content".into(),
                ran_at: None,
                log_path: None,
                inputs: Vec::new(),
            },
        );
        assert_eq!(
            evaluate_one(&p, GateId::SimulationTransient).status,
            GateStatus::Skipped
        );
    }

    #[test]
    fn skipped_erc_does_not_block_simulation() {
        let mut p = empty_project();
        apply_demo_toolchain_pass(&mut p);
        p.set_gate(
            GateId::SchematicErc,
            GateRecord {
                status: GateStatus::Skipped,
                message: "no schematic in project (PCB-only)".into(),
                ran_at: None,
                log_path: None,
                inputs: Vec::new(),
            },
        );
        assert_ne!(
            evaluate_one(&p, GateId::SimulationTransient).status,
            GateStatus::Blocked
        );
    }

    #[test]
    fn unknown_gate_keeps_its_recorded_message() {
        let mut p = empty_project();
        apply_demo_toolchain_pass(&mut p);
        apply_demo_erc_pass(&mut p);
        p.set_gate(
            GateId::SimulationTransient,
            GateRecord {
                status: GateStatus::Unknown,
                message: "import ok; transient not run yet".into(),
                ran_at: None,
                log_path: None,
                inputs: Vec::new(),
            },
        );
        let sim = evaluate_one(&p, GateId::SimulationTransient);
        assert_eq!(sim.status, GateStatus::Unknown);
        assert!(sim.message.contains("transient not run yet"));
    }

    #[test]
    fn simulation_blocked_without_kicad() {
        let p = empty_project();
        let sim = evaluate_one(&p, GateId::SimulationTransient);
        assert_eq!(sim.status, GateStatus::Blocked);
    }

    #[test]
    fn simulation_blocked_without_bspice_when_kicad_ok() {
        let mut p = empty_project();
        p.toolchain.kicad_cli = Some("kicad".into());
        apply_demo_erc_pass(&mut p);
        let sim = evaluate_one(&p, GateId::SimulationTransient);
        assert_eq!(sim.status, GateStatus::Blocked);
    }

    #[test]
    fn simulation_blocked_without_erc() {
        let mut p = empty_project();
        apply_demo_toolchain_pass(&mut p);
        let sim = evaluate_one(&p, GateId::SimulationTransient);
        assert_eq!(sim.status, GateStatus::Blocked);
    }

    #[test]
    fn fabrication_not_blocked_when_drc_skipped() {
        let mut p = empty_project();
        apply_demo_toolchain_pass(&mut p);
        p.set_gate(
            GateId::LayoutDrc,
            GateRecord {
                status: GateStatus::Skipped,
                message: "schematic-only".into(),
                ran_at: None,
                log_path: None,
                inputs: Vec::new(),
            },
        );
        let fab = evaluate_one(&p, GateId::FabricationBom);
        assert_ne!(fab.status, GateStatus::Blocked);
    }

    #[test]
    fn layout_blocked_until_sim_passes() {
        let mut p = empty_project();
        apply_demo_toolchain_pass(&mut p);
        apply_demo_erc_pass(&mut p);
        let layout = evaluate_one(&p, GateId::LayoutDrc);
        assert_eq!(layout.status, GateStatus::Blocked);
    }

    #[test]
    fn full_demo_pipeline_passes() {
        let mut p = empty_project();
        apply_demo_toolchain_pass(&mut p);
        apply_demo_erc_pass(&mut p);
        apply_demo_sim_import(&mut p);
        p.set_gate(
            GateId::LayoutDrc,
            GateRecord {
                status: GateStatus::Pass,
                message: "demo drc".into(),
                ran_at: None,
                log_path: None,
                inputs: Vec::new(),
            },
        );
        p.set_gate(
            GateId::FabricationBom,
            GateRecord {
                status: GateStatus::Pass,
                message: "demo bom".into(),
                ran_at: None,
                log_path: None,
                inputs: Vec::new(),
            },
        );
        for ev in evaluate_all(&p) {
            assert_eq!(
                ev.status,
                GateStatus::Pass,
                "gate {:?} failed: {}",
                ev.gate,
                ev.message
            );
        }
    }

    #[test]
    fn import_blocking_would_fail_sim_gate_when_set() {
        let mut p = empty_project();
        apply_demo_toolchain_pass(&mut p);
        apply_demo_erc_pass(&mut p);
        p.sim_import = Some(ImportReportSummary {
            matched: 0,
            low_confidence: 0,
            skipped: 5,
            blocking: true,
            components: 5,
            unmatched: 0,
            errors: 1,
            warnings: 0,
        });
        p.set_gate(
            GateId::SimulationTransient,
            GateRecord {
                status: GateStatus::Fail,
                message: "import had blocking rows".into(),
                ran_at: None,
                log_path: None,
                inputs: Vec::new(),
            },
        );
        let sim = evaluate_one(&p, GateId::SimulationTransient);
        assert_eq!(sim.status, GateStatus::Fail);
    }
}
