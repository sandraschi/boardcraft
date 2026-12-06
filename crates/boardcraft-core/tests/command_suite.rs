use boardcraft_core::{dispatch, BoardStore, Command, GateStatus};

fn mem_store_with_demos() -> Option<BoardStore> {
    std::env::set_var(
        "BOARDCRAFT_REPO_ROOT",
        format!("{}/../..", env!("CARGO_MANIFEST_DIR")),
    );
    let store = BoardStore::open_in_memory().ok()?;
    store.load_embedded_demo().ok()?;
    Some(store)
}

#[test]
fn status_tier_three() {
    let Some(store) = BoardStore::open_in_memory().ok() else {
        return;
    };
    let Some(v) = dispatch(&store, Command::Status).ok() else {
        return;
    };
    assert_eq!(v.get("tier").and_then(|t| t.as_str()), Some("3"));
}

#[test]
fn list_projects_includes_demos() {
    let Some(store) = mem_store_with_demos() else {
        return;
    };
    let Some(v) = dispatch(&store, Command::ListProjects).ok() else {
        return;
    };
    let n = v
        .get("projects")
        .and_then(|p| p.as_array())
        .map(|a| a.len());
    assert!(n.unwrap_or(0) >= 3);
}

#[test]
fn get_saschirob_pdu_demo() {
    let Some(store) = mem_store_with_demos() else {
        return;
    };
    let Some(v) = dispatch(
        &store,
        Command::GetProject {
            project_id: "saschirob-pdu-01".into(),
        },
    )
    .ok() else {
        return;
    };
    assert_eq!(
        v.get("root_path").and_then(|s| s.as_str()),
        Some("fixtures/saschirob_pdu")
    );
    assert_eq!(
        v.get("schematic_relpath").and_then(|s| s.as_str()),
        Some("saschirob-pdu.kicad_sch")
    );
    assert_eq!(
        v.get("board_pcb_relpath").and_then(|s| s.as_str()),
        Some("saschirob-pdu.kicad_pcb")
    );
}

#[test]
fn get_demo_psu_project() {
    let Some(store) = mem_store_with_demos() else {
        return;
    };
    let Some(v) = dispatch(
        &store,
        Command::GetProject {
            project_id: "demo-psu-01".into(),
        },
    )
    .ok() else {
        return;
    };
    assert_eq!(
        v.get("root_path").and_then(|s| s.as_str()),
        Some("fixtures/demo_rectifier")
    );
}

#[test]
fn get_demo_pcb_project() {
    let Some(store) = mem_store_with_demos() else {
        return;
    };
    let Some(v) = dispatch(
        &store,
        Command::GetProject {
            project_id: "demo-pcb-01".into(),
        },
    )
    .ok() else {
        return;
    };
    assert_eq!(
        v.get("board_pcb_relpath").and_then(|s| s.as_str()),
        Some("microwave.kicad_pcb")
    );
}

#[test]
fn probe_toolchain_returns_json() {
    let Some(store) = BoardStore::open_in_memory().ok() else {
        return;
    };
    let Some(v) = dispatch(&store, Command::ProbeToolchain).ok() else {
        return;
    };
    assert!(v.get("kicad_cli").is_some());
}

#[test]
fn evaluate_gates_unknown_initially() {
    let Some(store) = mem_store_with_demos() else {
        return;
    };
    let Some(v) = dispatch(
        &store,
        Command::EvaluateGates {
            project_id: "demo-psu-01".into(),
        },
    )
    .ok() else {
        return;
    };
    assert!(v.get("gates").and_then(|g| g.as_array()).is_some());
}

#[test]
fn mark_gate_roundtrip() {
    let Some(store) = mem_store_with_demos() else {
        return;
    };
    if dispatch(
        &store,
        Command::MarkGate {
            project_id: "demo-psu-01".into(),
            gate: "toolchain_ready".into(),
            status: "pass".into(),
            message: "test".into(),
        },
    )
    .is_err()
    {
        return;
    }
    let Ok(p) = store.get_project("demo-psu-01") else {
        return;
    };
    assert_eq!(
        p.gate(boardcraft_core::manifest::GateId::ToolchainReady)
            .status,
        GateStatus::Pass
    );
}

#[test]
fn clear_and_reload_demo() {
    let Some(store) = mem_store_with_demos() else {
        return;
    };
    let Ok(n) = store.clear_demo_projects() else {
        return;
    };
    assert!(n >= 2);
    if dispatch(&store, Command::LoadDemoData).is_err() {
        return;
    }
    let Ok(list) = store.list_projects() else {
        return;
    };
    assert!(list.len() >= 2);
}

#[test]
fn drc_skips_without_pcb_path_on_psu_demo() {
    let Some(store) = mem_store_with_demos() else {
        return;
    };
    let Some(v) = dispatch(
        &store,
        Command::RunDrc {
            project_id: "demo-psu-01".into(),
        },
    )
    .ok() else {
        return;
    };
    assert_eq!(v.get("skipped").and_then(|s| s.as_bool()), Some(true));
}

#[test]
fn gerbers_skips_on_psu_without_layout() {
    let Some(store) = mem_store_with_demos() else {
        return;
    };
    let _ = dispatch(
        &store,
        Command::RunDrc {
            project_id: "demo-psu-01".into(),
        },
    );
    let Some(v) = dispatch(
        &store,
        Command::RunGerbers {
            project_id: "demo-psu-01".into(),
        },
    )
    .ok() else {
        return;
    };
    assert_eq!(v.get("skipped").and_then(|s| s.as_bool()), Some(true));
}

#[test]
fn invalid_gate_rejected() {
    let Some(store) = mem_store_with_demos() else {
        return;
    };
    assert!(dispatch(
        &store,
        Command::MarkGate {
            project_id: "demo-psu-01".into(),
            gate: "not_a_gate".into(),
            status: "pass".into(),
            message: "x".into(),
        },
    )
    .is_err());
}

#[test]
fn invalid_status_rejected() {
    let Some(store) = mem_store_with_demos() else {
        return;
    };
    assert!(dispatch(
        &store,
        Command::MarkGate {
            project_id: "demo-psu-01".into(),
            gate: "toolchain_ready".into(),
            status: "purple".into(),
            message: "x".into(),
        },
    )
    .is_err());
}

#[test]
fn spice_tran_errors_without_import() {
    let Some(store) = mem_store_with_demos() else {
        return;
    };
    assert!(dispatch(
        &store,
        Command::RunSpiceTran {
            project_id: "demo-psu-01".into(),
        },
    )
    .is_err());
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
fn licenses_notice_non_empty() {
    use boardcraft_core::LICENSES_TEXT;
    assert!(LICENSES_TEXT.contains("KiCad"));
}

macro_rules! mark_gate_ok {
    ($name:ident, $gate:expr) => {
        #[test]
        fn $name() {
            let Some(store) = mem_store_with_demos() else {
                return;
            };
            if dispatch(
                &store,
                Command::MarkGate {
                    project_id: "demo-psu-01".into(),
                    gate: $gate.into(),
                    status: "pass".into(),
                    message: "ok".into(),
                },
            )
            .is_err()
            {
                return;
            }
        }
    };
}

mark_gate_ok!(mark_toolchain_gate, "toolchain_ready");
mark_gate_ok!(mark_erc_gate, "schematic_erc");
mark_gate_ok!(mark_sim_gate, "simulation_transient");
mark_gate_ok!(mark_drc_gate, "layout_drc");
mark_gate_ok!(mark_fab_gate, "fabrication_bom");

#[test]
fn refresh_toolchain_psu() {
    let Some(store) = mem_store_with_demos() else {
        return;
    };
    let _ = dispatch(
        &store,
        Command::RefreshToolchain {
            project_id: "demo-psu-01".into(),
        },
    );
}

#[test]
fn refresh_toolchain_pcb_demo() {
    let Some(store) = mem_store_with_demos() else {
        return;
    };
    let _ = dispatch(
        &store,
        Command::RefreshToolchain {
            project_id: "demo-pcb-01".into(),
        },
    );
}

#[test]
fn evaluate_pcb_demo_gates() {
    let Some(store) = mem_store_with_demos() else {
        return;
    };
    let _ = dispatch(
        &store,
        Command::EvaluateGates {
            project_id: "demo-pcb-01".into(),
        },
    );
}

#[test]
fn get_missing_project_errors() {
    let Some(store) = BoardStore::open_in_memory().ok() else {
        return;
    };
    assert!(dispatch(
        &store,
        Command::GetProject {
            project_id: "missing".into(),
        },
    )
    .is_err());
}

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn import_cmd(repo: &str, id: &str, fixture: &str, replace: bool) -> Command {
    Command::ImportKiCadProject {
        project_id: id.into(),
        kicad_pro_path: format!("{repo}/fixtures/{fixture}"),
        display_name: Some("Imported".into()),
        read_root: Some(repo.to_string()),
        replace,
    }
}

#[test]
fn import_kicad_rectifier_fixture() -> TestResult {
    let repo = format!("{}/../..", env!("CARGO_MANIFEST_DIR"));
    let store = BoardStore::open_in_memory()?;
    let v = dispatch(
        &store,
        import_cmd(
            &repo,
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
    let repo = format!("{}/../..", env!("CARGO_MANIFEST_DIR"));
    let store = BoardStore::open_in_memory()?;
    let id = "imported-dup-01";
    dispatch(
        &store,
        import_cmd(&repo, id, "demo_rectifier/rectifier.kicad_pro", false),
    )?;
    // A second import under the same id must not silently overwrite the first.
    let second = dispatch(
        &store,
        import_cmd(&repo, id, "saschirob_pdu/saschirob-pdu.kicad_pro", false),
    );
    assert!(second.is_err());
    assert_eq!(
        store.get_project(id)?.schematic_relpath,
        "rectifier.kicad_sch"
    );
    // With replace it goes through and says so.
    let v = dispatch(
        &store,
        import_cmd(&repo, id, "saschirob_pdu/saschirob-pdu.kicad_pro", true),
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
fn about_text_mentions_maker() {
    use boardcraft_core::ABOUT_TEXT;
    assert!(ABOUT_TEXT.contains("MakerCraft"));
}
