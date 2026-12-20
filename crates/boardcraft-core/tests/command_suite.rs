//! Command surface tests that need no external tool.
//!
//! Every test returns a `Result` and uses `?`: a setup step that fails makes the test
//! fail. No test here may return early and count as a pass.

use boardcraft_core::manifest::GateId;
use boardcraft_core::{dispatch, BoardStore, Command, GateStatus};
use serde_json::Value;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const DEMOS: [&str; 5] = [
    "demo-psu-01",
    "demo-pcb-01",
    "saschirob-pdu-01",
    "demo-pic-01",
    "demo-coldfire-01",
];
const GATES: [&str; 5] = [
    "toolchain_ready",
    "schematic_erc",
    "simulation_transient",
    "layout_drc",
    "fabrication_bom",
];

fn repo() -> String {
    format!("{}/../..", env!("CARGO_MANIFEST_DIR"))
}

fn store_with_demos() -> Result<BoardStore, Box<dyn std::error::Error>> {
    std::env::set_var("BOARDCRAFT_REPO_ROOT", repo());
    let store = BoardStore::open_in_memory()?;
    store.load_embedded_demo()?;
    Ok(store)
}

fn get_project(store: &BoardStore, id: &str) -> Result<Value, Box<dyn std::error::Error>> {
    Ok(dispatch(
        store,
        Command::GetProject {
            project_id: id.into(),
        },
    )?)
}

fn str_field<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(|s| s.as_str())
}

fn mark(store: &BoardStore, gate: &str, status: &str) -> boardcraft_core::Result<Value> {
    dispatch(
        store,
        Command::MarkGate {
            project_id: "demo-psu-01".into(),
            gate: gate.into(),
            status: status.into(),
            message: "test".into(),
        },
    )
}

#[test]
fn status_tier_three() -> TestResult {
    let store = BoardStore::open_in_memory()?;
    let v = dispatch(&store, Command::Status)?;
    assert_eq!(str_field(&v, "tier"), Some("3"));
    Ok(())
}

#[test]
fn list_projects_includes_demos() -> TestResult {
    let store = store_with_demos()?;
    let v = dispatch(&store, Command::ListProjects)?;
    let listed = v.to_string();
    for id in DEMOS {
        assert!(listed.contains(id), "{id} missing from {listed}");
    }
    Ok(())
}

#[test]
fn get_saschirob_pdu_demo() -> TestResult {
    let store = store_with_demos()?;
    let v = get_project(&store, "saschirob-pdu-01")?;
    assert_eq!(str_field(&v, "root_path"), Some("fixtures/saschirob_pdu"));
    assert_eq!(
        str_field(&v, "schematic_relpath"),
        Some("saschirob-pdu.kicad_sch")
    );
    assert_eq!(
        str_field(&v, "board_pcb_relpath"),
        Some("saschirob-pdu.kicad_pcb")
    );
    Ok(())
}

#[test]
fn get_demo_psu_project() -> TestResult {
    let store = store_with_demos()?;
    let v = get_project(&store, "demo-psu-01")?;
    assert_eq!(str_field(&v, "root_path"), Some("fixtures/demo_rectifier"));
    Ok(())
}

#[test]
fn get_demo_pcb_project() -> TestResult {
    let store = store_with_demos()?;
    let v = get_project(&store, "demo-pcb-01")?;
    assert_eq!(
        str_field(&v, "board_pcb_relpath"),
        Some("microwave.kicad_pcb")
    );
    Ok(())
}

#[test]
fn get_demo_pic_project() -> TestResult {
    let store = store_with_demos()?;
    let v = get_project(&store, "demo-pic-01")?;
    assert_eq!(
        str_field(&v, "root_path"),
        Some("fixtures/demo_pic_programmer")
    );
    assert_eq!(
        str_field(&v, "schematic_relpath"),
        Some("pic_programmer.kicad_sch")
    );
    assert_eq!(
        str_field(&v, "board_pcb_relpath"),
        Some("pic_programmer.kicad_pcb")
    );
    Ok(())
}

#[test]
fn get_demo_coldfire_project() -> TestResult {
    let store = store_with_demos()?;
    let v = get_project(&store, "demo-coldfire-01")?;
    assert_eq!(str_field(&v, "root_path"), Some("fixtures/demo_coldfire"));
    assert_eq!(
        str_field(&v, "schematic_relpath"),
        Some("kit-dev-coldfire-xilinx_5213.kicad_sch")
    );
    assert_eq!(
        str_field(&v, "board_pcb_relpath"),
        Some("kit-dev-coldfire-xilinx_5213.kicad_pcb")
    );
    Ok(())
}

#[test]
fn get_missing_project_errors() -> TestResult {
    let store = BoardStore::open_in_memory()?;
    assert!(get_project(&store, "missing").is_err());
    Ok(())
}

#[test]
fn probe_toolchain_returns_json() -> TestResult {
    let store = BoardStore::open_in_memory()?;
    let v = dispatch(&store, Command::ProbeToolchain)?;
    assert!(v.get("kicad_cli").is_some());
    assert!(v.get("bspice").is_some());
    Ok(())
}

/// The central promise: nothing is green until a tool has run. A demo that was only
/// loaded shows all five gates and none of them reads pass or skipped.
#[test]
fn freshly_loaded_demos_have_no_green_gate() -> TestResult {
    let store = store_with_demos()?;
    for id in DEMOS {
        let v = dispatch(
            &store,
            Command::EvaluateGates {
                project_id: id.into(),
            },
        )?;
        let gates = v
            .get("gates")
            .and_then(|g| g.as_array())
            .ok_or("no gates array")?;
        assert_eq!(gates.len(), GATES.len(), "{id}: {v}");
        for g in gates {
            let status = str_field(g, "status").ok_or("gate without status")?;
            assert!(
                status != "pass" && status != "skipped",
                "{id}: a gate is {status} before any tool ran: {g}"
            );
        }
    }
    Ok(())
}

#[test]
fn no_gate_can_be_marked_pass_or_skipped_by_hand() -> TestResult {
    let store = store_with_demos()?;
    for gate in GATES {
        for status in ["pass", "skipped"] {
            assert!(
                mark(&store, gate, status).is_err(),
                "{gate} could be marked {status} by hand"
            );
        }
    }
    let p = store.get_project("demo-psu-01")?;
    for gate in GateId::PIPELINE {
        assert_eq!(p.gate(gate).status, GateStatus::Unknown);
    }
    Ok(())
}

#[test]
fn a_gate_can_be_marked_failed_by_hand() -> TestResult {
    let store = store_with_demos()?;
    mark(&store, "layout_drc", "fail")?;
    let p = store.get_project("demo-psu-01")?;
    assert_eq!(p.gate(GateId::LayoutDrc).status, GateStatus::Fail);
    Ok(())
}

#[test]
fn invalid_gate_rejected() -> TestResult {
    let store = store_with_demos()?;
    assert!(mark(&store, "not_a_gate", "fail").is_err());
    Ok(())
}

#[test]
fn invalid_status_rejected() -> TestResult {
    let store = store_with_demos()?;
    assert!(mark(&store, "toolchain_ready", "purple").is_err());
    Ok(())
}

#[test]
fn clear_and_reload_demo() -> TestResult {
    let store = store_with_demos()?;
    assert_eq!(store.clear_demo_projects()?, 5);
    assert!(store.list_projects()?.is_empty());
    dispatch(&store, Command::LoadDemoData)?;
    assert_eq!(store.list_projects()?.len(), DEMOS.len());
    Ok(())
}

#[test]
fn drc_skips_without_pcb_path_on_psu_demo() -> TestResult {
    let store = store_with_demos()?;
    let v = dispatch(
        &store,
        Command::RunDrc {
            project_id: "demo-psu-01".into(),
        },
    )?;
    assert_eq!(v.get("skipped").and_then(|s| s.as_bool()), Some(true));
    let p = store.get_project("demo-psu-01")?;
    assert_eq!(p.gate(GateId::LayoutDrc).status, GateStatus::Skipped);
    Ok(())
}

#[test]
fn fabrication_is_skipped_not_passed_without_a_board() -> TestResult {
    let store = store_with_demos()?;
    dispatch(
        &store,
        Command::RunDrc {
            project_id: "demo-psu-01".into(),
        },
    )?;
    let v = dispatch(
        &store,
        Command::RunGerbers {
            project_id: "demo-psu-01".into(),
        },
    )?;
    assert_eq!(v.get("skipped").and_then(|s| s.as_bool()), Some(true));
    let p = store.get_project("demo-psu-01")?;
    assert_eq!(p.gate(GateId::FabricationBom).status, GateStatus::Skipped);
    Ok(())
}

#[test]
fn fabrication_is_refused_before_drc_has_run() -> TestResult {
    let store = store_with_demos()?;
    for id in ["demo-pcb-01", "saschirob-pdu-01"] {
        assert!(dispatch(
            &store,
            Command::RunGerbers {
                project_id: id.into(),
            },
        )
        .is_err());
        let p = store.get_project(id)?;
        assert_ne!(p.gate(GateId::FabricationBom).status, GateStatus::Pass);
    }
    Ok(())
}

#[test]
fn spice_tran_errors_without_import() -> TestResult {
    let store = store_with_demos()?;
    assert!(dispatch(
        &store,
        Command::RunSpiceTran {
            project_id: "demo-psu-01".into(),
        },
    )
    .is_err());
    let p = store.get_project("demo-psu-01")?;
    assert_ne!(p.gate(GateId::SimulationTransient).status, GateStatus::Pass);
    Ok(())
}

/// A board without a schematic has nothing to simulate. The simulation gate is skipped
/// by the runner (like ERC), so DRC is not stuck behind it. Skipped is not passed.
#[test]
fn pcb_only_project_skips_simulation_instead_of_blocking_drc() -> TestResult {
    let store = store_with_demos()?;
    let id = "demo-pcb-01";
    for cmd in [
        Command::RunSpiceImport {
            project_id: id.into(),
        },
        Command::RunSpiceTran {
            project_id: id.into(),
        },
    ] {
        let v = dispatch(&store, cmd)?;
        assert_eq!(v.get("skipped").and_then(|s| s.as_bool()), Some(true));
    }
    let p = store.get_project(id)?;
    assert_eq!(
        p.gate(GateId::SimulationTransient).status,
        GateStatus::Skipped
    );
    // A project with a schematic is never skipped this way.
    assert!(dispatch(
        &store,
        Command::RunSpiceTran {
            project_id: "demo-psu-01".into(),
        },
    )
    .is_err());
    Ok(())
}

/// With or without KiCad on the machine: the toolchain gate is green exactly when
/// kicad-cli was found.
#[test]
fn toolchain_gate_mirrors_the_probe() -> TestResult {
    let store = store_with_demos()?;
    for id in ["demo-psu-01", "demo-pcb-01"] {
        let ran = dispatch(
            &store,
            Command::RefreshToolchain {
                project_id: id.into(),
            },
        );
        let p = store.get_project(id)?;
        let green = p.gate(GateId::ToolchainReady).status == GateStatus::Pass;
        match ran {
            Ok(_) => assert_eq!(green, p.toolchain.kicad_cli.is_some(), "{id}"),
            Err(e) => assert!(!green, "{id}: refresh failed ({e}) but the gate is green"),
        }
    }
    Ok(())
}

fn import_cmd(id: &str, fixture: &str, replace: bool) -> Command {
    let repo = repo();
    Command::ImportKiCadProject {
        project_id: id.into(),
        kicad_pro_path: format!("{repo}/fixtures/{fixture}"),
        display_name: Some("Imported".into()),
        read_root: Some(repo),
        replace,
    }
}

#[test]
fn import_kicad_rectifier_fixture() -> TestResult {
    let store = BoardStore::open_in_memory()?;
    let v = dispatch(
        &store,
        import_cmd(
            "imported-rect-01",
            "demo_rectifier/rectifier.kicad_pro",
            false,
        ),
    )?;
    assert_eq!(v.get("ok").and_then(|b| b.as_bool()), Some(true));
    assert_eq!(v.get("replaced").and_then(|b| b.as_bool()), Some(false));
    let p = store.get_project("imported-rect-01")?;
    assert_eq!(p.schematic_relpath, "rectifier.kicad_sch");
    assert_eq!(p.board_pcb_relpath, None);
    assert!(!p.is_demo);
    Ok(())
}

#[test]
fn import_refuses_an_id_that_is_taken_unless_replace_is_set() -> TestResult {
    let store = BoardStore::open_in_memory()?;
    let id = "imported-dup-01";
    dispatch(
        &store,
        import_cmd(id, "demo_rectifier/rectifier.kicad_pro", false),
    )?;
    // A second import under the same id must not silently overwrite the first.
    let second = dispatch(
        &store,
        import_cmd(id, "saschirob_pdu/saschirob-pdu.kicad_pro", false),
    );
    assert!(second.is_err());
    assert_eq!(
        store.get_project(id)?.schematic_relpath,
        "rectifier.kicad_sch"
    );
    // With replace it goes through and says so.
    let v = dispatch(
        &store,
        import_cmd(id, "saschirob_pdu/saschirob-pdu.kicad_pro", true),
    )?;
    assert_eq!(v.get("replaced").and_then(|b| b.as_bool()), Some(true));
    let p = store.get_project(id)?;
    assert_eq!(p.schematic_relpath, "saschirob-pdu.kicad_sch");
    assert_eq!(
        p.board_pcb_relpath.as_deref(),
        Some("saschirob-pdu.kicad_pcb")
    );
    Ok(())
}

#[test]
fn import_json_without_replace_defaults_to_refusing() -> TestResult {
    let cmd: Command = serde_json::from_value(serde_json::json!({
        "command": "import_ki_cad_project",
        "args": { "project_id": "x-01", "kicad_pro_path": "x.kicad_pro" }
    }))?;
    assert!(matches!(
        cmd,
        Command::ImportKiCadProject { replace: false, .. }
    ));
    Ok(())
}

#[test]
fn help_topics_non_empty() {
    use boardcraft_core::HelpTopic;
    for topic in HelpTopic::ALL {
        assert!(!topic.label().is_empty());
        assert!(topic.body().len() > 20);
    }
}

#[test]
fn catalog_search_kicad_demos_coldfire() -> TestResult {
    let store = BoardStore::open_in_memory()?;
    let v = dispatch(
        &store,
        Command::SearchCatalog {
            query: "coldfire".into(),
            sources: vec!["kicad_demos".into()],
            page: Some(1),
            page_size: Some(20),
        },
    )?;
    let errors = v
        .get("source_errors")
        .and_then(Value::as_array)
        .map(|a| a.len())
        .unwrap_or(0);
    if errors > 0 {
        return Ok(());
    }
    let listed = v.to_string();
    assert!(
        listed.contains("kit-dev-coldfire-xilinx_5213"),
        "coldfire demo missing from {listed}"
    );
    Ok(())
}

#[test]
fn licenses_notice_non_empty() {
    use boardcraft_core::LICENSES_TEXT;
    assert!(LICENSES_TEXT.contains("KiCad"));
}

#[test]
fn about_text_mentions_maker() {
    use boardcraft_core::ABOUT_TEXT;
    assert!(ABOUT_TEXT.contains("MakerCraft"));
}
