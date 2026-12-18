//! Gate runners. Each runner records the outcome of its tool run on the project.
//!
//! Rules (fail-closed):
//! - A tool run that does not complete records FAIL on its gate before the error is returned,
//!   so an earlier PASS never outlives a failed re-run.
//! - Only `run_spice_tran` can record PASS on the simulation gate, and only with limits that hold.
//! - A walkthrough never stops at the first failing step; it reports every step.

use crate::adapters::{self, kicad, spice};
use crate::limits::check_tran_limits;
use crate::manifest::{BoardProject, GateId, GateRecord, GateStatus, InputHash};
use crate::paths::{
    ensure_writable, gerber_output_dir, pcb_path, resolve_project_root, schematic_path,
};
use crate::staleness;
use crate::store::BoardStore;
use crate::{BoardError, Result};
use chrono::Utc;
use serde_json::{json, Value};
use std::path::PathBuf;

/// Record a result that is tied to input files (`inputs` were fingerprinted before the run).
fn record_with(
    store: &BoardStore,
    p: &mut BoardProject,
    gate: GateId,
    status: GateStatus,
    message: String,
    log_path: Option<String>,
    inputs: Vec<InputHash>,
) -> Result<()> {
    let rec = GateRecord {
        status,
        message,
        ran_at: Some(Utc::now()),
        log_path,
        inputs,
    };
    store.append_history(&p.id, gate, &rec)?;
    p.set_gate(gate, rec);
    store.upsert_project(p)
}

/// Record a result without input files (skips, toolchain, runs that did not complete).
fn record(
    store: &BoardStore,
    p: &mut BoardProject,
    gate: GateId,
    status: GateStatus,
    message: String,
    log_path: Option<String>,
) -> Result<()> {
    record_with(store, p, gate, status, message, log_path, Vec::new())
}

/// Fingerprint a gate's inputs before its tool runs; a failure records FAIL.
fn inputs_or_fail(
    store: &BoardStore,
    p: &mut BoardProject,
    gate: GateId,
    what: &str,
) -> Result<Vec<InputHash>> {
    match staleness::gate_inputs(p, gate) {
        Ok(i) => Ok(i),
        Err(e) => fail_and_return(store, p, gate, what, e),
    }
}

/// Record FAIL for a run that did not complete, then hand the error back.
fn fail_and_return<T>(
    store: &BoardStore,
    p: &mut BoardProject,
    gate: GateId,
    what: &str,
    err: BoardError,
) -> Result<T> {
    record(
        store,
        p,
        gate,
        GateStatus::Fail,
        format!("{what} did not complete: {err}"),
        None,
    )?;
    Err(err)
}

fn has_schematic(p: &BoardProject) -> bool {
    !p.schematic_relpath.trim().is_empty()
}

fn project_schematic(p: &BoardProject) -> PathBuf {
    let root = resolve_project_root(&p.root_path);
    schematic_path(&root, &p.schematic_relpath)
}

pub fn refresh_toolchain(store: &BoardStore, project_id: &str) -> Result<()> {
    let mut p = store.get_project(project_id)?;
    let log_dir = adapters::runs_dir_for(project_id);
    p.toolchain = adapters::refresh_toolchain_on_disk(&log_dir)?;
    let easy = if p.toolchain.easyeda_pro.is_some() {
        "; EasyEDA Pro client found"
    } else {
        ""
    };
    let (status, msg) = if p.toolchain.kicad_cli.is_some() {
        let note = if p.toolchain.bspice.is_some() {
            format!("KiCad CLI and bspice found{easy}")
        } else {
            format!("KiCad CLI found; bspice not found (simulation blocked until installed){easy}")
        };
        (GateStatus::Pass, note)
    } else {
        (GateStatus::Fail, format!("kicad-cli not found{easy}"))
    };
    record(store, &mut p, GateId::ToolchainReady, status, msg, None)
}

pub fn run_erc(store: &BoardStore, project_id: &str) -> Result<Value> {
    let mut p = store.get_project(project_id)?;
    if !has_schematic(&p) {
        record(
            store,
            &mut p,
            GateId::SchematicErc,
            GateStatus::Skipped,
            "no schematic in project (PCB-only)".into(),
            None,
        )?;
        return Ok(json!({ "skipped": true, "reason": "no schematic in project" }));
    }
    let sch = project_schematic(&p);
    if !sch.is_file() {
        let err = BoardError::InvalidInput(format!("schematic not found: {}", sch.display()));
        return fail_and_return(store, &mut p, GateId::SchematicErc, "ERC", err);
    }
    let inputs = inputs_or_fail(store, &mut p, GateId::SchematicErc, "ERC")?;
    let log_dir = adapters::runs_dir_for(project_id);
    let outcome = match kicad::run_erc(&sch, &log_dir) {
        Ok(o) => o,
        Err(e) => return fail_and_return(store, &mut p, GateId::SchematicErc, "ERC", e),
    };
    let (status, msg) = if outcome.error_count == 0 {
        (
            GateStatus::Pass,
            format!(
                "ERC clean ({} warnings); report {}",
                outcome.warning_count,
                outcome.report_path.display()
            ),
        )
    } else {
        (
            GateStatus::Fail,
            format!(
                "ERC: {} errors, {} warnings",
                outcome.error_count, outcome.warning_count
            ),
        )
    };
    record_with(
        store,
        &mut p,
        GateId::SchematicErc,
        status,
        msg,
        Some(outcome.log_path.display().to_string()),
        inputs,
    )?;
    Ok(json!({
        "skipped": false,
        "error_count": outcome.error_count,
        "warning_count": outcome.warning_count,
        "report_path": outcome.report_path.display().to_string(),
    }))
}

/// Import the schematic into a `.bsc`. This never records PASS: a clean import leaves the
/// simulation gate at "unknown" until `run_spice_tran` has checked limits.
///
/// The `.bsc` is written next to the schematic (`<name>.boardcraft.bsc`) because bspice
/// resolves model files (`.mod`, `.lib`) relative to the `.bsc`.
/// A project without a schematic has nothing to simulate: the simulation gate is recorded
/// as skipped (not applicable), the same way ERC is. Without this a PCB-only project
/// stayed blocked before DRC until someone wrote a waiver.
fn skip_simulation_without_schematic(
    store: &BoardStore,
    p: &mut BoardProject,
) -> Result<Option<Value>> {
    if has_schematic(p) {
        return Ok(None);
    }
    record(
        store,
        p,
        GateId::SimulationTransient,
        GateStatus::Skipped,
        "no schematic in project (PCB-only): nothing to simulate".into(),
        None,
    )?;
    Ok(Some(
        json!({ "skipped": true, "reason": "no schematic in project" }),
    ))
}

pub fn run_spice_import(store: &BoardStore, project_id: &str) -> Result<Value> {
    let mut p = store.get_project(project_id)?;
    if let Some(skipped) = skip_simulation_without_schematic(store, &mut p)? {
        return Ok(skipped);
    }
    if p.toolchain.bspice.is_none() {
        p.toolchain = adapters::probe_toolchain()?;
    }
    if p.toolchain.bspice.is_none() {
        return Err(BoardError::Toolchain("bspice not installed".into()));
    }
    let sch = project_schematic(&p);
    if !sch.is_file() {
        let err = BoardError::InvalidInput(format!("schematic not found: {}", sch.display()));
        return fail_and_return(
            store,
            &mut p,
            GateId::SimulationTransient,
            "spice import",
            err,
        );
    }
    let stem = sch
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("schematic")
        .to_string();
    let bsc = sch.with_file_name(format!("{stem}.boardcraft.bsc"));
    ensure_writable(&bsc)?;
    let log_dir = adapters::runs_dir_for(project_id);
    std::fs::create_dir_all(&log_dir)?;
    let report = log_dir.join("import_report.json");
    let inputs = inputs_or_fail(store, &mut p, GateId::SimulationTransient, "spice import")?;
    let outcome = match spice::run_import(&sch, &bsc, &report, &log_dir) {
        Ok(o) => o,
        Err(e) => {
            return fail_and_return(
                store,
                &mut p,
                GateId::SimulationTransient,
                "spice import",
                e,
            )
        }
    };
    let s = outcome.summary.clone();
    p.sim_import = Some(s.clone());
    p.sim_import_inputs = inputs.clone();
    p.spice_bsc_relpath = Some(bsc.display().to_string());
    let counts = format!(
        "{} components: matched {}, unmatched {}, skipped {}, {} errors, {} warnings",
        s.components, s.matched, s.unmatched, s.skipped, s.errors, s.warnings
    );
    let (status, msg) = if s.blocking {
        (GateStatus::Fail, format!("import has errors ({counts})"))
    } else if s.components == 0 {
        (
            GateStatus::Fail,
            "import found 0 simulatable components; add simulation content or waive the simulation gate with a reason"
                .to_string(),
        )
    } else {
        (
            GateStatus::Unknown,
            format!("import ok ({counts}); transient not run yet"),
        )
    };
    record_with(
        store,
        &mut p,
        GateId::SimulationTransient,
        status,
        msg,
        Some(outcome.log_path.display().to_string()),
        inputs,
    )?;
    Ok(json!({
        "bsc_path": outcome.bsc_path.display().to_string(),
        "report_path": outcome.report_path.display().to_string(),
        "summary": s,
        "gate": status.as_str(),
    }))
}

fn imported_bsc(p: &BoardProject) -> Result<PathBuf> {
    let bsc = p
        .spice_bsc_relpath
        .as_ref()
        .ok_or_else(|| BoardError::InvalidInput("run spice import first".into()))?;
    Ok(PathBuf::from(bsc))
}

/// Validate and tran work on the imported `.bsc`, so their results are tied to the files
/// the import read, not to the files as they are now.
fn import_inputs(p: &BoardProject) -> Result<Vec<InputHash>> {
    if p.sim_import_inputs.is_empty() {
        return Err(BoardError::InvalidInput(
            "run spice import again (no input fingerprint recorded for the last import)".into(),
        ));
    }
    Ok(p.sim_import_inputs.clone())
}

/// `bspice validate` on the imported circuit. Diagnostics with errors record FAIL.
/// A clean validate does not record PASS.
pub fn run_spice_validate(store: &BoardStore, project_id: &str) -> Result<Value> {
    let mut p = store.get_project(project_id)?;
    if let Some(skipped) = skip_simulation_without_schematic(store, &mut p)? {
        return Ok(skipped);
    }
    let path = imported_bsc(&p)?;
    let inputs = import_inputs(&p)?;
    let log_dir = adapters::runs_dir_for(project_id);
    let outcome = match spice::run_validate(&path, &log_dir) {
        Ok(o) => o,
        Err(e) => {
            return fail_and_return(
                store,
                &mut p,
                GateId::SimulationTransient,
                "spice validate",
                e,
            )
        }
    };
    if !outcome.ok {
        let first = outcome
            .diags
            .first_error
            .clone()
            .unwrap_or_else(|| format!("bspice validate exit {:?}", outcome.exit_code));
        record_with(
            store,
            &mut p,
            GateId::SimulationTransient,
            GateStatus::Fail,
            format!(
                "validate: {} error(s); first: {first}",
                outcome.diags.errors.max(1)
            ),
            Some(outcome.log_path.display().to_string()),
            inputs,
        )?;
    }
    Ok(json!({
        "valid": outcome.ok,
        "errors": outcome.diags.errors,
        "warnings": outcome.diags.warnings,
        "first_error": outcome.diags.first_error,
        "log_path": outcome.log_path.display().to_string(),
    }))
}

/// Transient run plus limit check. The only place the simulation gate can become PASS.
pub fn run_spice_tran(store: &BoardStore, project_id: &str) -> Result<Value> {
    let mut p = store.get_project(project_id)?;
    if let Some(skipped) = skip_simulation_without_schematic(store, &mut p)? {
        return Ok(skipped);
    }
    if p.toolchain.bspice.is_none() {
        return Err(BoardError::Toolchain("bspice not installed".into()));
    }
    let path = imported_bsc(&p)?;
    let inputs = import_inputs(&p)?;
    let stop = p
        .sim_stop
        .clone()
        .unwrap_or_else(|| spice::DEFAULT_TRAN_STOP.to_string());
    let log_dir = adapters::runs_dir_for(project_id);
    let outcome = match spice::run_tran(&path, &stop, &log_dir) {
        Ok(o) => o,
        Err(e) => {
            return fail_and_return(store, &mut p, GateId::SimulationTransient, "spice tran", e)
        }
    };
    let (limits_ok, limits_msg) = if outcome.ok {
        check_tran_limits(&outcome.json_path, &p.sim_limits)?
    } else {
        (false, "bspice tran failed".to_string())
    };
    let (status, msg) = if outcome.ok && limits_ok {
        (GateStatus::Pass, format!("tran {stop} ok; {limits_msg}"))
    } else if outcome.ok {
        (
            GateStatus::Fail,
            format!("tran {stop} finished; limits fail: {limits_msg}"),
        )
    } else {
        let first = outcome
            .diags
            .first_error
            .clone()
            .unwrap_or_else(|| "no diagnostic printed".to_string());
        (
            GateStatus::Fail,
            format!(
                "bspice tran exit {:?}: {first}; see {}",
                outcome.exit_code,
                outcome.log_path.display()
            ),
        )
    };
    record_with(
        store,
        &mut p,
        GateId::SimulationTransient,
        status,
        msg,
        Some(outcome.log_path.display().to_string()),
        inputs,
    )?;
    Ok(json!({
        "tran_json": outcome.json_path.display().to_string(),
        "stop": stop,
        "limits_ok": limits_ok,
        "limits_message": limits_msg,
        "exit_code": outcome.exit_code,
        "gate": status.as_str(),
    }))
}

pub fn run_drc(store: &BoardStore, project_id: &str) -> Result<Value> {
    let mut p = store.get_project(project_id)?;
    let Some(pcb_rel) = p.board_pcb_relpath.clone() else {
        record(
            store,
            &mut p,
            GateId::LayoutDrc,
            GateStatus::Skipped,
            "no board_pcb_relpath (schematic-only project)".into(),
            None,
        )?;
        return Ok(json!({
            "skipped": true,
            "reason": "no board_pcb_relpath",
        }));
    };
    let root = resolve_project_root(&p.root_path);
    let pcb = pcb_path(&root, &pcb_rel);
    if !pcb.is_file() {
        let err = BoardError::InvalidInput(format!("PCB not found: {}", pcb.display()));
        return fail_and_return(store, &mut p, GateId::LayoutDrc, "DRC", err);
    }
    let inputs = inputs_or_fail(store, &mut p, GateId::LayoutDrc, "DRC")?;
    let log_dir = adapters::runs_dir_for(project_id);
    // A board is checked against its schematic whenever one sits beside it.
    let parity = kicad::parity_schematic(&pcb).is_some();
    let outcome = match kicad::run_drc(&pcb, &log_dir, parity) {
        Ok(o) => o,
        Err(e) => return fail_and_return(store, &mut p, GateId::LayoutDrc, "DRC", e),
    };
    let (status, msg) = if outcome.error_count == 0 {
        (
            GateStatus::Pass,
            format!(
                "DRC clean ({} warnings, 0 unconnected, {}); report {}",
                outcome.warning_count,
                if parity {
                    "matches schematic"
                } else {
                    "no schematic beside the board, parity not checked"
                },
                outcome.report_path.display()
            ),
        )
    } else {
        (
            GateStatus::Fail,
            format!(
                "DRC: {} errors, {} warnings ({} unconnected, {} schematic parity)",
                outcome.error_count,
                outcome.warning_count,
                outcome.unconnected_count,
                outcome.parity_count
            ),
        )
    };
    record_with(
        store,
        &mut p,
        GateId::LayoutDrc,
        status,
        msg,
        Some(outcome.log_path.display().to_string()),
        inputs,
    )?;
    Ok(json!({
        "skipped": false,
        "error_count": outcome.error_count,
        "warning_count": outcome.warning_count,
        "unconnected_count": outcome.unconnected_count,
        "parity_count": outcome.parity_count,
        "parity_checked": parity,
        "report_path": outcome.report_path.display().to_string(),
    }))
}

pub fn run_gerbers(store: &BoardStore, project_id: &str) -> Result<Value> {
    let mut p = store.get_project(project_id)?;
    // A DRC pass that is stale (the board changed since) does not count.
    match staleness::apply(&p).gate(GateId::LayoutDrc).status {
        GateStatus::Pass | GateStatus::Skipped => {}
        GateStatus::Stale => {
            return Err(BoardError::InvalidInput(
                "layout_drc is stale (the board changed since DRC ran); run DRC again before gerbers"
                    .into(),
            ));
        }
        _ => {
            return Err(BoardError::InvalidInput(
                "layout_drc must pass or be skipped before gerbers".into(),
            ));
        }
    }
    let Some(pcb_rel) = p.board_pcb_relpath.clone() else {
        record(
            store,
            &mut p,
            GateId::FabricationBom,
            GateStatus::Skipped,
            "no PCB path for gerber export".into(),
            None,
        )?;
        return Ok(json!({ "skipped": true }));
    };
    let root = resolve_project_root(&p.root_path);
    let pcb = pcb_path(&root, &pcb_rel);
    let log_dir = adapters::runs_dir_for(project_id);
    let out_dir = gerber_output_dir(project_id);
    ensure_writable(&out_dir)?;
    std::fs::create_dir_all(&out_dir)?;
    let inputs = inputs_or_fail(store, &mut p, GateId::FabricationBom, "fabrication pack")?;
    // Files of an earlier run must not be counted as output of this one.
    if let Err(e) = kicad::clear_output_dir(&out_dir) {
        return fail_and_return(store, &mut p, GateId::FabricationBom, "fabrication pack", e);
    }
    let outcome = match kicad::export_gerbers(&pcb, &out_dir, &log_dir) {
        Ok(o) => o,
        Err(e) => {
            return fail_and_return(store, &mut p, GateId::FabricationBom, "gerber export", e)
        }
    };
    p.gerber_dir = Some(out_dir.display().to_string());
    let gerbers_ok = outcome.exit_code == Some(0) && outcome.file_count > 0;

    // The gate is named fabrication_bom: it passes on the whole pack or not at all.
    // Gerbers with the board outline and drill files always; a placement file and a BOM
    // when the board has parts to place. Each missing part is listed.
    let mut missing: Vec<String> = Vec::new();
    let mut notes: Vec<String> = Vec::new();
    if !gerbers_ok {
        missing.push(format!(
            "gerbers (exit {:?}, {} files; log {})",
            outcome.exit_code,
            outcome.file_count,
            outcome.log_path.display()
        ));
    }
    // The board must have an outline, and the pack must carry it. Gerber files alone are
    // not a board: without Edge.Cuts no board house knows where to cut.
    let has_outline = std::fs::read_to_string(&pcb)
        .ok()
        .and_then(|text| crate::pcb_parse::board_frame_from_pcb_text(&text))
        .is_some();
    if !has_outline {
        missing.push("board outline (the board has no shape on Edge.Cuts)".to_string());
    } else if gerbers_ok && kicad::outline_gerber(&out_dir).is_none() {
        match kicad::export_outline_gerber(&pcb, &out_dir, &log_dir) {
            Ok(_) => notes.push(
                "board outline plotted separately (the board's plot settings leave Edge.Cuts out)"
                    .to_string(),
            ),
            Err(e) => missing.push(format!("board outline gerber ({e})")),
        }
    }
    let drill = kicad::export_drill(&pcb, &out_dir, &log_dir);
    if let Err(e) = &drill {
        missing.push(format!("drill files ({e})"));
    }
    let position_path = out_dir.join("position.csv");
    let position = kicad::export_position(&pcb, &position_path, &log_dir);
    if let Err(e) = &position {
        missing.push(format!("position file ({e})"));
    }
    // No parts to place (every footprint is excluded from position files, or there are
    // none): a bare board. Assembly files do not apply, so no BOM is required.
    let bare_board = matches!(&position, Ok(pos) if pos.count == 0);
    let bom_path = out_dir.join("bom.csv");
    let bom = if bare_board {
        notes.push("bare board: no parts to place, so no BOM".to_string());
        None
    } else if has_schematic(&p) && project_schematic(&p).is_file() {
        let r = kicad::export_bom(&project_schematic(&p), &bom_path, &log_dir);
        match &r {
            Err(e) => missing.push(format!("BOM ({e})")),
            Ok(b) if b.count == 0 => {
                missing.push("BOM (the schematic has no BOM lines)".to_string());
            }
            Ok(_) => {}
        }
        r.ok()
    } else {
        missing.push(
            "BOM (the project has no schematic; kicad-cli makes a BOM from the schematic only)"
                .to_string(),
        );
        None
    };
    let drill_count = drill.as_ref().map(|d| d.count).unwrap_or(0);
    let placements = position.as_ref().map(|d| d.count).ok();
    let bom_lines = bom.as_ref().map(|b| b.count);

    let mut ok = missing.is_empty();
    let mut fab_zip: Option<String> = None;
    if ok {
        match crate::fab_pack::finalize_pack(&out_dir) {
            Ok(zip) => fab_zip = Some(zip.display().to_string()),
            Err(e) => {
                missing.push(format!("fabrication zip / vendor stubs ({e})"));
                ok = false;
            }
        }
    }
    let gerber_count = crate::adapters::kicad::count_gerbers(&out_dir);
    let (status, msg) = if ok {
        let bom_text = match bom_lines {
            Some(n) => format!("bom.csv ({n} lines)"),
            None => "no BOM".to_string(),
        };
        let notes_text = if notes.is_empty() {
            String::new()
        } else {
            format!("; {}", notes.join("; "))
        };
        (
            GateStatus::Pass,
            format!(
                "fabrication pack in {}: {} gerbers with outline, {} drill file(s), position.csv ({} placements), {}, fabrication-pack.zip + JLCPCB/Aisler notes{}",
                out_dir.display(),
                gerber_count,
                drill_count,
                placements.unwrap_or(0),
                bom_text,
                notes_text
            ),
        )
    } else {
        (
            GateStatus::Fail,
            format!(
                "fabrication pack incomplete, missing: {}",
                missing.join("; ")
            ),
        )
    };
    record_with(
        store,
        &mut p,
        GateId::FabricationBom,
        status,
        msg,
        Some(outcome.log_path.display().to_string()),
        inputs,
    )?;
    Ok(json!({
        "gerber_dir": out_dir.display().to_string(),
        "fabrication_zip": fab_zip,
        "file_count": gerber_count,
        "outline": kicad::outline_gerber(&out_dir).is_some(),
        "bare_board": bare_board,
        "notes": notes,
        "drill_files": drill_count,
        "placements": placements,
        "bom_lines": bom_lines,
        "missing": missing,
        "ok": ok,
    }))
}

/// A step result, or `{ "error": ... }`. Walkthroughs report every step.
fn step(r: Result<Value>) -> Value {
    r.unwrap_or_else(|e| json!({ "error": e.to_string() }))
}

fn gates_json(store: &BoardStore, project_id: &str) -> Result<Value> {
    let gates = crate::gates::evaluate_current(&store.get_project(project_id)?);
    Ok(Value::Array(
        gates
            .iter()
            .map(|e| {
                json!({
                    "gate": e.gate.as_str(),
                    "status": e.status.as_str(),
                    "message": e.message,
                })
            })
            .collect(),
    ))
}

/// Run the simulation steps unless the gate is waived, bspice is missing or there is
/// no schematic. Returns `(import, validate, tran)`.
fn simulation_steps(store: &BoardStore, project_id: &str, with_tran: bool) -> Result<[Value; 3]> {
    let p = store.get_project(project_id)?;
    if p.gate(GateId::SimulationTransient).status == GateStatus::Skipped {
        let note = json!({ "skipped": true, "reason": "simulation gate is waived" });
        return Ok([note.clone(), note.clone(), note]);
    }
    if p.toolchain.bspice.is_none() {
        let note = json!({ "skipped": true, "reason": "bspice not installed" });
        return Ok([note.clone(), note.clone(), note]);
    }
    let import = step(run_spice_import(store, project_id));
    let import_ok =
        import.get("error").is_none() && import.get("gate").and_then(Value::as_str) != Some("fail");
    if !import_ok {
        let note = json!({ "skipped": true, "reason": "import did not succeed" });
        return Ok([import, note.clone(), note]);
    }
    let validate = step(run_spice_validate(store, project_id));
    let valid = validate.get("valid").and_then(Value::as_bool) == Some(true);
    let tran = if !with_tran {
        json!({ "skipped": true, "reason": "tier 1 does not run the transient" })
    } else if valid {
        step(run_spice_tran(store, project_id))
    } else {
        json!({ "skipped": true, "reason": "validate did not succeed" })
    };
    Ok([import, validate, tran])
}

pub fn run_tier1_walkthrough(store: &BoardStore, project_id: &str) -> Result<Value> {
    refresh_toolchain(store, project_id)?;
    let erc = step(run_erc(store, project_id));
    let [import, validate, _] = simulation_steps(store, project_id, false)?;
    Ok(json!({
        "project_id": project_id,
        "erc": erc,
        "spice_import": import,
        "spice_validate": validate,
        "gates": gates_json(store, project_id)?,
    }))
}

pub fn run_tier2_walkthrough(store: &BoardStore, project_id: &str) -> Result<Value> {
    refresh_toolchain(store, project_id)?;
    let erc = step(run_erc(store, project_id));
    let [import, validate, tran] = simulation_steps(store, project_id, true)?;
    let drc = step(run_drc(store, project_id));
    let gerbers = step(run_gerbers(store, project_id));
    Ok(json!({
        "project_id": project_id,
        "erc": erc,
        "spice_import": import,
        "spice_validate": validate,
        "spice_tran": tran,
        "drc": drc,
        "gerbers": gerbers,
        "gates": gates_json(store, project_id)?,
    }))
}
