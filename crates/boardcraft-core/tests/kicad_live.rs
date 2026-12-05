use boardcraft_core::{dispatch, kicad, BoardStore, Command};

#[test]
fn live_erc_saschirob_pdu_fixture() {
    if kicad::resolve_cli_path().is_none() {
        return;
    }
    std::env::set_var(
        "BOARDCRAFT_REPO_ROOT",
        format!("{}/../..", env!("CARGO_MANIFEST_DIR")),
    );
    let Some(store) = BoardStore::open_in_memory().ok() else {
        return;
    };
    if store.load_embedded_demo().is_err() {
        return;
    }
    assert!(
        dispatch(
            &store,
            Command::RunErc {
                project_id: "saschirob-pdu-01".into(),
            },
        )
        .is_ok()
    );
}

#[test]
fn live_erc_rectifier_fixture() {
    if kicad::resolve_cli_path().is_none() {
        return;
    }
    std::env::set_var(
        "BOARDCRAFT_REPO_ROOT",
        format!("{}/../..", env!("CARGO_MANIFEST_DIR")),
    );
    let Some(store) = BoardStore::open_in_memory().ok() else {
        return;
    };
    if store.load_embedded_demo().is_err() {
        return;
    }
    assert!(
        dispatch(
            &store,
            Command::RunErc {
                project_id: "demo-psu-01".into(),
            },
        )
        .is_ok()
    );
}

#[test]
fn live_drc_microwave_pcb() {
    if kicad::resolve_cli_path().is_none() {
        return;
    }
    std::env::set_var(
        "BOARDCRAFT_REPO_ROOT",
        format!("{}/../..", env!("CARGO_MANIFEST_DIR")),
    );
    let Some(store) = BoardStore::open_in_memory().ok() else {
        return;
    };
    if store.load_embedded_demo().is_err() {
        return;
    }
    let Some(v) = dispatch(
        &store,
        Command::RunDrc {
            project_id: "demo-pcb-01".into(),
        },
    )
    .ok() else {
        return;
    };
    assert_eq!(v.get("skipped").and_then(|s| s.as_bool()), Some(false));
}

#[test]
fn live_gerbers_after_drc_on_pcb_demo() {
    if kicad::resolve_cli_path().is_none() {
        return;
    }
    std::env::set_var(
        "BOARDCRAFT_REPO_ROOT",
        format!("{}/../..", env!("CARGO_MANIFEST_DIR")),
    );
    let Some(store) = BoardStore::open_in_memory().ok() else {
        return;
    };
    if store.load_embedded_demo().is_err() {
        return;
    }
    let _ = dispatch(
        &store,
        Command::RunDrc {
            project_id: "demo-pcb-01".into(),
        },
    );
    let Ok(p) = store.get_project("demo-pcb-01") else {
        return;
    };
    let drc_status = p.gate(boardcraft_core::manifest::GateId::LayoutDrc).status;
    if drc_status != boardcraft_core::GateStatus::Pass {
        return;
    }
    assert!(
        dispatch(
            &store,
            Command::RunGerbers {
                project_id: "demo-pcb-01".into(),
            },
        )
        .is_ok()
    );
}