//! Gate integrity tests that need no external tool.
//!
//! Every test returns a `Result` and uses `?`: a setup step that fails makes the test
//! fail. No test here may return early and count as a pass.

use boardcraft_core::manifest::{GateId, SimLimit};
use boardcraft_core::{dispatch, BoardStore, Command, GateStatus};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn store_with_demos() -> Result<BoardStore, Box<dyn std::error::Error>> {
    std::env::set_var(
        "BOARDCRAFT_REPO_ROOT",
        format!("{}/../..", env!("CARGO_MANIFEST_DIR")),
    );
    let store = BoardStore::open_in_memory()?;
    store.load_embedded_demo()?;
    Ok(store)
}

fn mark(store: &BoardStore, project: &str, gate: &str, status: &str) -> TestResult {
    dispatch(
        store,
        Command::MarkGate {
            project_id: project.into(),
            gate: gate.into(),
            status: status.into(),
            message: "test setup".into(),
        },
    )?;
    Ok(())
}

fn limit(probe: &str, min: Option<f64>, max: Option<f64>) -> SimLimit {
    SimLimit {
        probe: probe.into(),
        min,
        max,
        unit: "V".into(),
    }
}

#[test]
fn failed_erc_rerun_replaces_an_earlier_pass() -> TestResult {
    let store = store_with_demos()?;
    mark(&store, "demo-psu-01", "schematic_erc", "pass")?;
    let mut p = store.get_project("demo-psu-01")?;
    p.schematic_relpath = "does_not_exist.kicad_sch".into();
    store.upsert_project(&p)?;

    let res = dispatch(
        &store,
        Command::RunErc {
            project_id: "demo-psu-01".into(),
        },
    );
    assert!(res.is_err());
    let after = store.get_project("demo-psu-01")?;
    let rec = after.gate(GateId::SchematicErc);
    assert_eq!(rec.status, GateStatus::Fail);
    assert!(rec.message.contains("did not complete"), "{}", rec.message);
    Ok(())
}

#[test]
fn pcb_only_project_skips_erc_instead_of_passing_it() -> TestResult {
    let store = store_with_demos()?;
    let v = dispatch(
        &store,
        Command::RunErc {
            project_id: "demo-pcb-01".into(),
        },
    )?;
    assert_eq!(v.get("skipped").and_then(|s| s.as_bool()), Some(true));
    let p = store.get_project("demo-pcb-01")?;
    assert_eq!(p.gate(GateId::SchematicErc).status, GateStatus::Skipped);
    Ok(())
}

#[test]
fn failed_drc_rerun_replaces_an_earlier_pass() -> TestResult {
    let store = store_with_demos()?;
    mark(&store, "demo-pcb-01", "layout_drc", "pass")?;
    let mut p = store.get_project("demo-pcb-01")?;
    p.board_pcb_relpath = Some("does_not_exist.kicad_pcb".into());
    store.upsert_project(&p)?;

    let res = dispatch(
        &store,
        Command::RunDrc {
            project_id: "demo-pcb-01".into(),
        },
    );
    assert!(res.is_err());
    let after = store.get_project("demo-pcb-01")?;
    assert_eq!(after.gate(GateId::LayoutDrc).status, GateStatus::Fail);
    Ok(())
}

#[test]
fn waiver_needs_a_real_reason_and_only_covers_simulation() -> TestResult {
    let store = store_with_demos()?;
    let short = dispatch(
        &store,
        Command::WaiveGate {
            project_id: "demo-pcb-01".into(),
            gate: "simulation_transient".into(),
            reason: "n/a".into(),
        },
    );
    assert!(short.is_err());
    let wrong_gate = dispatch(
        &store,
        Command::WaiveGate {
            project_id: "demo-pcb-01".into(),
            gate: "layout_drc".into(),
            reason: "this should never be waivable".into(),
        },
    );
    assert!(wrong_gate.is_err());

    dispatch(
        &store,
        Command::WaiveGate {
            project_id: "demo-pcb-01".into(),
            gate: "simulation_transient".into(),
            reason: "PCB-only RF demo, nothing to simulate".into(),
        },
    )?;
    let p = store.get_project("demo-pcb-01")?;
    let rec = p.gate(GateId::SimulationTransient);
    assert_eq!(rec.status, GateStatus::Skipped);
    assert_eq!(rec.message, "waived: PCB-only RF demo, nothing to simulate");
    Ok(())
}

#[test]
fn set_sim_limits_validates_and_resets_an_earlier_pass() -> TestResult {
    let store = store_with_demos()?;
    let no_bounds = dispatch(
        &store,
        Command::SetSimLimits {
            project_id: "demo-psu-01".into(),
            limits: vec![limit("V(RECT_OUT)", None, None)],
            stop: None,
        },
    );
    assert!(no_bounds.is_err());
    let inverted = dispatch(
        &store,
        Command::SetSimLimits {
            project_id: "demo-psu-01".into(),
            limits: vec![limit("V(RECT_OUT)", Some(1.0), Some(0.5))],
            stop: None,
        },
    );
    assert!(inverted.is_err());
    let bad_stop = dispatch(
        &store,
        Command::SetSimLimits {
            project_id: "demo-psu-01".into(),
            limits: vec![limit("V(RECT_OUT)", Some(0.3), Some(0.5))],
            stop: Some("--out".into()),
        },
    );
    assert!(bad_stop.is_err());

    mark(&store, "demo-psu-01", "simulation_transient", "pass")?;
    dispatch(
        &store,
        Command::SetSimLimits {
            project_id: "demo-psu-01".into(),
            limits: vec![limit("V(RECT_OUT)", Some(0.3), Some(0.5))],
            stop: Some("20m".into()),
        },
    )?;
    let p = store.get_project("demo-psu-01")?;
    assert_eq!(p.sim_limits.len(), 1);
    assert_eq!(p.sim_stop.as_deref(), Some("20m"));
    assert_eq!(
        p.gate(GateId::SimulationTransient).status,
        GateStatus::Unknown
    );
    Ok(())
}

#[test]
fn tran_before_import_is_an_error() -> TestResult {
    let store = store_with_demos()?;
    let res = dispatch(
        &store,
        Command::RunSpiceTran {
            project_id: "demo-psu-01".into(),
        },
    );
    assert!(res.is_err());
    Ok(())
}

#[test]
fn old_project_blobs_with_approximated_still_load() -> TestResult {
    let json = r#"{"matched": 3, "approximated": 1, "skipped": 0, "blocking": false}"#;
    let s: boardcraft_core::manifest::ImportReportSummary = serde_json::from_str(json)?;
    assert_eq!(s.low_confidence, 1);
    assert_eq!(s.components, 0);
    Ok(())
}
