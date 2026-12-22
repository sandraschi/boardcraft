//! Live tests against the real tools (kicad-cli, bspice).
//!
//! They run only with `BOARDCRAFT_LIVE_TOOLS=1`. With that set, a missing tool is a test
//! failure, not a silent skip. Without it each test prints that it did not run.
//! Each project is used by exactly one test: runs share a log folder per project.

use boardcraft_core::adapters::spice;
use boardcraft_core::manifest::{GateId, SimLimit};
use boardcraft_core::{dispatch, kicad, BoardStore, Command, GateStatus};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn live(test: &str) -> bool {
    let on = std::env::var("BOARDCRAFT_LIVE_TOOLS").is_ok_and(|v| v == "1");
    if !on {
        eprintln!("NOT RUN: {test} (set BOARDCRAFT_LIVE_TOOLS=1 to run against real tools)");
    }
    on
}

fn store_with_demos() -> Result<BoardStore, Box<dyn std::error::Error>> {
    std::env::set_var(
        "BOARDCRAFT_REPO_ROOT",
        format!("{}/../..", env!("CARGO_MANIFEST_DIR")),
    );
    let store = BoardStore::open_in_memory()?;
    store.load_embedded_demo()?;
    Ok(store)
}

fn gate(
    store: &BoardStore,
    project: &str,
    gate: GateId,
) -> Result<GateStatus, Box<dyn std::error::Error>> {
    Ok(store.get_project(project)?.gate(gate).status)
}

fn copy_dir(from: &std::path::Path, to: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

/// The fabrication gate passes on the whole pack or not at all. A board without a
/// schematic passes DRC (parity cannot be checked, and the message says so) but has no
/// BOM, so fabrication must fail and name what is missing.
#[test]
fn live_board_without_schematic_cannot_pass_fabrication() -> TestResult {
    if !live("live_board_without_schematic_cannot_pass_fabrication") {
        return Ok(());
    }
    kicad::resolve_cli_path().ok_or("kicad-cli not found")?;
    let work = std::env::temp_dir().join("boardcraft-live-pcb-only");
    if work.exists() {
        std::fs::remove_dir_all(&work)?;
    }
    std::fs::create_dir_all(&work)?;
    let src = boardcraft_core::paths::fixture_saschirob_pdu();
    std::fs::copy(
        src.join("saschirob-pdu.kicad_pcb"),
        work.join("coupon.kicad_pcb"),
    )?;

    let store = BoardStore::open_in_memory()?;
    let id = "pcb-only-01";
    dispatch(
        &store,
        Command::ImportKiCadProject {
            project_id: id.into(),
            kicad_pro_path: work.join("coupon.kicad_pcb").display().to_string(),
            display_name: None,
            read_root: Some(work.display().to_string()),
            replace: false,
        },
    )?;
    let drc = dispatch(
        &store,
        Command::RunDrc {
            project_id: id.into(),
        },
    )?;
    assert_eq!(
        drc.get("parity_checked").and_then(|b| b.as_bool()),
        Some(false),
        "{drc}"
    );
    let drc_record = store.get_project(id)?.gate(GateId::LayoutDrc);
    assert_eq!(
        drc_record.status,
        GateStatus::Pass,
        "{}",
        drc_record.message
    );
    assert!(
        drc_record.message.contains("parity not checked"),
        "{}",
        drc_record.message
    );

    let fab = dispatch(
        &store,
        Command::RunGerbers {
            project_id: id.into(),
        },
    )?;
    assert_eq!(
        fab.get("ok").and_then(|b| b.as_bool()),
        Some(false),
        "{fab}"
    );
    let fab_record = store.get_project(id)?.gate(GateId::FabricationBom);
    assert_eq!(fab_record.status, GateStatus::Fail);
    assert!(fab_record.message.contains("BOM"), "{}", fab_record.message);
    Ok(())
}

/// The board must match its schematic. A copy of the PDU whose board says R1 is 47k while
/// the schematic says 100k has no DRC violation and no unrouted net, and must still fail.
#[test]
fn live_board_that_disagrees_with_its_schematic_fails_drc() -> TestResult {
    if !live("live_board_that_disagrees_with_its_schematic_fails_drc") {
        return Ok(());
    }
    kicad::resolve_cli_path().ok_or("kicad-cli not found")?;
    let work = std::env::temp_dir().join("boardcraft-live-parity");
    if work.exists() {
        std::fs::remove_dir_all(&work)?;
    }
    copy_dir(&boardcraft_core::paths::fixture_saschirob_pdu(), &work)?;
    let pcb = work.join("saschirob-pdu.kicad_pcb");
    let text = std::fs::read_to_string(&pcb)?;
    assert!(
        text.contains("\"100k\""),
        "fixture board no longer has R1 100k"
    );
    std::fs::write(&pcb, text.replace("\"100k\"", "\"47k\""))?;

    let store = BoardStore::open_in_memory()?;
    let id = "pdu-parity-01";
    dispatch(
        &store,
        Command::ImportKiCadProject {
            project_id: id.into(),
            kicad_pro_path: work.join("saschirob-pdu.kicad_pro").display().to_string(),
            display_name: None,
            read_root: Some(work.display().to_string()),
            replace: false,
        },
    )?;
    let drc = dispatch(
        &store,
        Command::RunDrc {
            project_id: id.into(),
        },
    )?;
    assert_eq!(
        drc.get("parity_checked").and_then(|b| b.as_bool()),
        Some(true),
        "{drc}"
    );
    assert!(
        drc.get("parity_count").and_then(|n| n.as_u64()) >= Some(1),
        "{drc}"
    );
    assert_eq!(gate(&store, id, GateId::LayoutDrc)?, GateStatus::Fail);
    // Gerbers are refused for a board that does not match its schematic.
    assert!(dispatch(
        &store,
        Command::RunGerbers {
            project_id: id.into()
        }
    )
    .is_err());
    Ok(())
}

#[test]
fn live_rectifier_erc_and_simulation_gate() -> TestResult {
    if !live("live_rectifier_erc_and_simulation_gate") {
        return Ok(());
    }
    kicad::resolve_cli_path().ok_or("kicad-cli not found")?;
    spice::resolve_cli_path().ok_or("bspice not found")?;
    let store = store_with_demos()?;
    let id = "demo-psu-01";
    let pid = || id.to_string();

    dispatch(&store, Command::RefreshToolchain { project_id: pid() })?;

    // ERC: the gate must mirror the report.
    let erc = dispatch(&store, Command::RunErc { project_id: pid() })?;
    let errors = erc
        .get("error_count")
        .and_then(|n| n.as_u64())
        .ok_or("no error_count")?;
    // The demo's ground has a PWR_FLAG, so ERC is clean.
    assert_eq!(errors, 0, "{erc}");
    assert_eq!(gate(&store, id, GateId::SchematicErc)?, GateStatus::Pass);

    // The ERC result is tied to the schematic it read.
    let erc_inputs = store.get_project(id)?.gate(GateId::SchematicErc).inputs;
    assert!(erc_inputs
        .iter()
        .any(|i| i.path.ends_with("rectifier.kicad_sch") && i.sha256.len() == 64));

    // Import alone must not pass the simulation gate.
    let import = dispatch(&store, Command::RunSpiceImport { project_id: pid() })?;
    assert_eq!(
        import
            .get("summary")
            .and_then(|s| s.get("components"))
            .and_then(|n| n.as_u64()),
        Some(5)
    );
    assert_eq!(
        gate(&store, id, GateId::SimulationTransient)?,
        GateStatus::Unknown
    );

    let validate = dispatch(&store, Command::RunSpiceValidate { project_id: pid() })?;
    assert_eq!(validate.get("valid").and_then(|b| b.as_bool()), Some(true));
    assert_eq!(
        gate(&store, id, GateId::SimulationTransient)?,
        GateStatus::Unknown
    );

    // A transient without limits is a FAIL, not a pass. The seed ships limits, so they
    // are removed first.
    dispatch(
        &store,
        Command::SetSimLimits {
            project_id: pid(),
            limits: Vec::new(),
            stop: None,
        },
    )?;
    dispatch(&store, Command::RunSpiceTran { project_id: pid() })?;
    assert_eq!(
        gate(&store, id, GateId::SimulationTransient)?,
        GateStatus::Fail
    );

    // Limits that hold: PASS.
    let limits = |max: f64| {
        vec![SimLimit {
            probe: "V(RECT_OUT)".into(),
            min: Some(0.3),
            max: Some(max),
            unit: "V".into(),
        }]
    };
    dispatch(
        &store,
        Command::SetSimLimits {
            project_id: pid(),
            limits: limits(0.5),
            stop: Some("10m".into()),
        },
    )?;
    let tran = dispatch(&store, Command::RunSpiceTran { project_id: pid() })?;
    assert_eq!(
        gate(&store, id, GateId::SimulationTransient)?,
        GateStatus::Pass,
        "{tran}"
    );
    // The simulation result is tied to the schematic and its model file.
    let sim_inputs = store
        .get_project(id)?
        .gate(GateId::SimulationTransient)
        .inputs;
    assert!(sim_inputs.iter().any(|i| i.path.ends_with("diode.mod")));
    assert!(sim_inputs
        .iter()
        .any(|i| i.path.ends_with("rectifier.kicad_sch")));

    // Tighter limit than the real ripple: FAIL.
    dispatch(
        &store,
        Command::SetSimLimits {
            project_id: pid(),
            limits: limits(0.38),
            stop: None,
        },
    )?;
    dispatch(&store, Command::RunSpiceTran { project_id: pid() })?;
    assert_eq!(
        gate(&store, id, GateId::SimulationTransient)?,
        GateStatus::Fail
    );
    Ok(())
}

#[test]
fn live_pcb_demo_drc_mirrors_the_report() -> TestResult {
    if !live("live_pcb_demo_drc_mirrors_the_report") {
        return Ok(());
    }
    kicad::resolve_cli_path().ok_or("kicad-cli not found")?;
    let store = store_with_demos()?;
    let id = "demo-pcb-01";
    let pid = || id.to_string();
    dispatch(&store, Command::RefreshToolchain { project_id: pid() })?;

    let erc = dispatch(&store, Command::RunErc { project_id: pid() })?;
    assert_eq!(erc.get("skipped").and_then(|s| s.as_bool()), Some(true));

    // No schematic: nothing to simulate, so the gate is skipped, not passed.
    let sim = dispatch(&store, Command::RunSpiceTran { project_id: pid() })?;
    assert_eq!(sim.get("skipped").and_then(|s| s.as_bool()), Some(true));

    // The RF lines are net-tie footprints since 2026-12-07: DRC is clean, warnings too.
    let drc = dispatch(&store, Command::RunDrc { project_id: pid() })?;
    assert_eq!(drc.get("skipped").and_then(|s| s.as_bool()), Some(false));
    assert_eq!(
        drc.get("error_count").and_then(|n| n.as_u64()),
        Some(0),
        "{drc}"
    );
    assert_eq!(
        drc.get("warning_count").and_then(|n| n.as_u64()),
        Some(0),
        "{drc}"
    );
    assert_eq!(
        drc.get("parity_checked").and_then(|b| b.as_bool()),
        Some(false)
    );
    assert_eq!(gate(&store, id, GateId::LayoutDrc)?, GateStatus::Pass);

    // A bare board: no parts to place, so no BOM. The board's plot settings leave the
    // outline out; the pack must carry it anyway.
    let fab = dispatch(&store, Command::RunGerbers { project_id: pid() })?;
    assert_eq!(fab.get("ok").and_then(|b| b.as_bool()), Some(true), "{fab}");
    assert_eq!(
        fab.get("outline").and_then(|b| b.as_bool()),
        Some(true),
        "{fab}"
    );
    assert_eq!(fab.get("bare_board").and_then(|b| b.as_bool()), Some(true));
    assert_eq!(fab.get("placements").and_then(|n| n.as_u64()), Some(0));
    assert!(fab.get("bom_lines").is_some_and(|v| v.is_null()), "{fab}");
    assert!(fab.to_string().contains("plotted separately"), "{fab}");
    let record = store.get_project(id)?.gate(GateId::FabricationBom);
    assert_eq!(record.status, GateStatus::Pass, "{}", record.message);
    assert!(record.message.contains("bare board"), "{}", record.message);
    Ok(())
}

#[test]
fn live_saschirob_pdu_is_green_through_simulation() -> TestResult {
    if !live("live_saschirob_pdu_is_green_through_simulation") {
        return Ok(());
    }
    kicad::resolve_cli_path().ok_or("kicad-cli not found")?;
    spice::resolve_cli_path().ok_or("bspice not found")?;
    let store = store_with_demos()?;
    let id = "saschirob-pdu-01";
    dispatch(
        &store,
        Command::RefreshToolchain {
            project_id: id.to_string(),
        },
    )?;
    let erc = dispatch(
        &store,
        Command::RunErc {
            project_id: id.to_string(),
        },
    )?;
    assert_eq!(erc.get("skipped").and_then(|s| s.as_bool()), Some(false));
    assert_eq!(erc.get("error_count").and_then(|n| n.as_u64()), Some(0));

    // The whole walkthrough with the limits from the seed: V(VBAT_SENSE) 2.25 V .. 2.40 V.
    let walk = dispatch(
        &store,
        Command::RunTier2Walkthrough {
            project_id: id.to_string(),
        },
    )?;
    let gates = walk
        .get("gates")
        .and_then(|g| g.as_array())
        .ok_or("no gates in walkthrough")?;
    let status = |name: &str| {
        gates
            .iter()
            .find(|g| g.get("gate").and_then(|n| n.as_str()) == Some(name))
            .and_then(|g| g.get("status"))
            .and_then(|s| s.as_str())
            .map(|s| s.to_string())
    };
    assert_eq!(status("toolchain_ready").as_deref(), Some("pass"), "{walk}");
    assert_eq!(status("schematic_erc").as_deref(), Some("pass"), "{walk}");
    assert_eq!(
        status("simulation_transient").as_deref(),
        Some("pass"),
        "{walk}"
    );
    // The board is a routed coupon of the same circuit: DRC is clean, nothing is
    // unrouted, and it matches the schematic.
    assert_eq!(status("layout_drc").as_deref(), Some("pass"), "{walk}");
    let drc_record = store.get_project(id)?.gate(GateId::LayoutDrc);
    assert!(
        drc_record.message.contains("matches schematic"),
        "{}",
        drc_record.message
    );
    // The DRC result is tied to the board and to the schematic it was compared with.
    assert!(drc_record
        .inputs
        .iter()
        .any(|i| i.path.ends_with("saschirob-pdu.kicad_pcb")));
    assert!(drc_record
        .inputs
        .iter()
        .any(|i| i.path.ends_with("power_arch.kicad_sch")));

    // Fabrication: the whole pack, counted from what this run wrote.
    let fab = dispatch(
        &store,
        Command::RunGerbers {
            project_id: id.to_string(),
        },
    )?;
    assert_eq!(fab.get("ok").and_then(|b| b.as_bool()), Some(true), "{fab}");
    assert!(
        fab.get("file_count").and_then(|n| n.as_u64()) >= Some(5),
        "{fab}"
    );
    assert!(
        fab.get("drill_files").and_then(|n| n.as_u64()) >= Some(1),
        "{fab}"
    );
    // R1, R2, C1 are placed and are on the BOM; the source V1 is on neither.
    assert_eq!(
        fab.get("placements").and_then(|n| n.as_u64()),
        Some(3),
        "{fab}"
    );
    assert_eq!(
        fab.get("bom_lines").and_then(|n| n.as_u64()),
        Some(3),
        "{fab}"
    );
    let fab_dir = std::path::PathBuf::from(
        fab.get("gerber_dir")
            .and_then(|s| s.as_str())
            .ok_or("no gerber_dir")?,
    );
    assert!(fab_dir.join("bom.csv").is_file());
    assert!(fab_dir.join("position.csv").is_file());
    assert_eq!(gate(&store, id, GateId::FabricationBom)?, GateStatus::Pass);

    // JLC assembly: every part carries LCSC + MPN, so the BOM and CPL are written.
    let jlc = dispatch(
        &store,
        Command::JlcExport {
            project_id: id.to_string(),
            manifest: None,
        },
    )?;
    assert_eq!(jlc.get("ok").and_then(|b| b.as_bool()), Some(true), "{jlc}");
    let jlc_dir = fab_dir.join("jlc");
    let bom = std::fs::read_to_string(jlc_dir.join("bom_jlc.csv"))?;
    assert!(
        bom.contains("\"R1\",\"R_0603_1608Metric\",\"C25803\""),
        "{bom}"
    );
    let cpl = std::fs::read_to_string(jlc_dir.join("cpl_jlc.csv"))?;
    assert_eq!(cpl.lines().count(), 4, "{cpl}");
    // A manifest that does not name the board refuses the BOM and CPL.
    let manifest = std::env::temp_dir().join("boardcraft-live-jlc-manifest.toml");
    std::fs::write(
        &manifest,
        "[[part]]\nname = \"fuse\"\nqty = 1\nprocess = \"buy\"\n",
    )?;
    let refused = dispatch(
        &store,
        Command::JlcExport {
            project_id: id.to_string(),
            manifest: Some(manifest.display().to_string()),
        },
    )?;
    assert_eq!(refused.get("ok").and_then(|b| b.as_bool()), Some(false));
    assert!(!jlc_dir.join("bom_jlc.csv").exists());

    // A limit the divider cannot meet must fail the gate.
    dispatch(
        &store,
        Command::SetSimLimits {
            project_id: id.to_string(),
            limits: vec![SimLimit {
                probe: "V(VBAT_SENSE)".into(),
                min: Some(2.4),
                max: Some(2.5),
                unit: "V".into(),
            }],
            stop: None,
        },
    )?;
    dispatch(
        &store,
        Command::RunSpiceTran {
            project_id: id.to_string(),
        },
    )?;
    assert_eq!(
        gate(&store, id, GateId::SimulationTransient)?,
        GateStatus::Fail
    );
    Ok(())
}
