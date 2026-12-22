//! KiCad (`kicad-cli`) subprocess adapter.
//!
//! Report shapes were checked against kicad-cli 10.0.3 (`erc.v1` / `drc.v1` JSON).
//! Every runner is fail-closed: a report that was not written by this run, cannot be
//! parsed or lacks the expected arrays is an error. Nothing defaults to "0 violations".

use crate::adapters::process::run_logged;
use crate::{BoardError, Result};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// Exit code of `kicad-cli ... --exit-code-violations` when violations exist.
const EXIT_VIOLATIONS: i32 = 5;

pub fn resolve_cli_path() -> Option<String> {
    if let Ok(p) = std::env::var("KICAD_CLI_PATH") {
        let p = p.trim().to_string();
        if !p.is_empty() && Path::new(&p).is_file() {
            return Some(p);
        }
    }
    if let Some(p) = which_on_path("kicad-cli") {
        return Some(p);
    }
    default_windows_install()
}

fn default_windows_install() -> Option<String> {
    if !cfg!(windows) {
        return None;
    }
    let base = Path::new(r"C:\Program Files\KiCad");
    let entries = std::fs::read_dir(base).ok()?;
    let mut candidates: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path().join("bin").join("kicad-cli.exe"))
        .filter(|c| c.is_file())
        .collect();
    // Version folders ("9.0", "10.0"): prefer the highest numeric version, not directory order.
    candidates.sort_by(|a, b| version_key(a).total_cmp(&version_key(b)));
    candidates
        .pop()
        .and_then(|c| c.to_str().map(|s| s.to_string()))
}

fn version_key(cli: &Path) -> f64 {
    cli.parent()
        .and_then(Path::parent)
        .and_then(Path::file_name)
        .and_then(|n| n.to_str())
        .and_then(|n| n.parse::<f64>().ok())
        .unwrap_or(0.0)
}

fn which_on_path(name: &str) -> Option<String> {
    let path = std::env::var_os("PATH")?;
    let exe = if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    };
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join(&exe);
        if candidate.is_file() {
            return candidate.to_str().map(|s| s.to_string());
        }
    }
    None
}

fn cli() -> Result<String> {
    resolve_cli_path()
        .ok_or_else(|| BoardError::Toolchain("kicad-cli not found (set KICAD_CLI_PATH)".into()))
}

fn path_str<'a>(p: &'a Path, what: &str) -> Result<&'a str> {
    p.to_str()
        .ok_or_else(|| BoardError::InvalidInput(format!("{what} path is not valid UTF-8")))
}

fn has_extension(p: &Path, ext: &str) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case(ext))
}

/// Remove a report left by an earlier run so it cannot be read as this run's result.
fn clear_stale(report: &Path) -> Result<()> {
    if report.is_file() {
        std::fs::remove_file(report)?;
    }
    Ok(())
}

fn check_exit(tool: &str, exit_code: Option<i32>, log_path: &Path) -> Result<()> {
    match exit_code {
        Some(0) | Some(EXIT_VIOLATIONS) => Ok(()),
        other => Err(BoardError::Toolchain(format!(
            "{tool} exited with {other:?}; see {}",
            log_path.display()
        ))),
    }
}

fn require_report(
    tool: &str,
    report: &Path,
    exit_code: Option<i32>,
    log_path: &Path,
) -> Result<()> {
    if report.is_file() {
        return Ok(());
    }
    Err(BoardError::Toolchain(format!(
        "{tool} wrote no report (exit {exit_code:?}); see {}",
        log_path.display()
    )))
}

#[derive(Debug)]
pub struct ErcOutcome {
    pub error_count: usize,
    pub warning_count: usize,
    pub report_path: PathBuf,
    pub log_path: PathBuf,
    pub exit_code: Option<i32>,
}

pub fn run_erc(schematic: &Path, log_dir: &Path) -> Result<ErcOutcome> {
    if !has_extension(schematic, "kicad_sch") {
        return Err(BoardError::InvalidInput(format!(
            "ERC needs a .kicad_sch file, got {}",
            schematic.display()
        )));
    }
    let cli = cli()?;
    std::fs::create_dir_all(log_dir)?;
    let report_path = log_dir.join("erc_report.json");
    clear_stale(&report_path)?;
    let sch_s = path_str(schematic, "schematic")?;
    let report_s = path_str(&report_path, "ERC report")?;
    let args = [
        "sch",
        "erc",
        sch_s,
        "--format",
        "json",
        "-o",
        report_s,
        "--severity-error",
        "--severity-warning",
        "--exit-code-violations",
    ];
    let run = run_logged(Path::new(&cli), &args, log_dir)?;
    require_report(
        "kicad-cli sch erc",
        &report_path,
        run.exit_code,
        &run.log_path,
    )?;
    check_exit("kicad-cli sch erc", run.exit_code, &run.log_path)?;
    let (error_count, warning_count) = parse_erc_json(&report_path)?;
    Ok(ErcOutcome {
        error_count,
        warning_count,
        report_path,
        log_path: run.log_path,
        exit_code: run.exit_code,
    })
}

/// Count one report item. Anything that is not explicitly a warning counts as an error.
fn tally(items: &[Value], errors: &mut usize, warnings: &mut usize) {
    for item in items {
        let sev = item
            .get("severity")
            .and_then(Value::as_str)
            .unwrap_or("error");
        if sev == "warning" {
            *warnings += 1;
        } else {
            *errors += 1;
        }
    }
}

/// `(errors, warnings)` from a kicad-cli ERC JSON report. The `sheets` array must exist.
pub fn parse_erc_json(report_path: &Path) -> Result<(usize, usize)> {
    let text = std::fs::read_to_string(report_path)?;
    let v: Value = serde_json::from_str(&text)?;
    let sheets = v.get("sheets").and_then(Value::as_array).ok_or_else(|| {
        BoardError::Toolchain(format!(
            "unrecognized ERC report (no `sheets` array) in {}",
            report_path.display()
        ))
    })?;
    let mut errors = 0usize;
    let mut warnings = 0usize;
    for sheet in sheets {
        if let Some(violations) = sheet.get("violations").and_then(Value::as_array) {
            tally(violations, &mut errors, &mut warnings);
        }
    }
    Ok((errors, warnings))
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DrcCounts {
    pub errors: usize,
    pub warnings: usize,
    /// Items of `unconnected_items` (unrouted nets); also included in `errors`/`warnings`.
    pub unconnected: usize,
    /// Items of `schematic_parity`. Every one is counted in `errors`, whatever severity
    /// KiCad gives it: a board that does not match its schematic is not signed off.
    pub parity: usize,
}

#[derive(Debug)]
pub struct DrcOutcome {
    pub error_count: usize,
    pub warning_count: usize,
    pub unconnected_count: usize,
    pub parity_count: usize,
    pub report_path: PathBuf,
    pub log_path: PathBuf,
    pub exit_code: Option<i32>,
}

/// `schematic_parity` adds `--schematic-parity`: KiCad then compares the board with the
/// schematic beside it (missing or extra footprints, pads on the wrong net, changed values).
/// Use it whenever the project has a schematic.
pub fn run_drc(pcb: &Path, log_dir: &Path, schematic_parity: bool) -> Result<DrcOutcome> {
    if !has_extension(pcb, "kicad_pcb") {
        return Err(BoardError::InvalidInput(format!(
            "DRC needs a .kicad_pcb file, got {}",
            pcb.display()
        )));
    }
    let cli = cli()?;
    std::fs::create_dir_all(log_dir)?;
    let report_path = log_dir.join("drc_report.json");
    clear_stale(&report_path)?;
    let pcb_s = path_str(pcb, "PCB")?;
    let report_s = path_str(&report_path, "DRC report")?;
    let mut args = vec![
        "pcb",
        "drc",
        pcb_s,
        "--format",
        "json",
        "-o",
        report_s,
        "--severity-error",
        "--severity-warning",
        "--exit-code-violations",
    ];
    if schematic_parity {
        args.push("--schematic-parity");
    }
    let run = run_logged(Path::new(&cli), &args, log_dir)?;
    require_report(
        "kicad-cli pcb drc",
        &report_path,
        run.exit_code,
        &run.log_path,
    )?;
    check_exit("kicad-cli pcb drc", run.exit_code, &run.log_path)?;
    let counts = parse_drc_json(&report_path)?;
    Ok(DrcOutcome {
        error_count: counts.errors,
        warning_count: counts.warnings,
        unconnected_count: counts.unconnected,
        parity_count: counts.parity,
        report_path,
        log_path: run.log_path,
        exit_code: run.exit_code,
    })
}

/// Counts from a kicad-cli DRC JSON report (`drc.v1`): `violations`, `unconnected_items`
/// and `schematic_parity`. The `violations` array must exist.
pub fn parse_drc_json(report_path: &Path) -> Result<DrcCounts> {
    let text = std::fs::read_to_string(report_path)?;
    let v: Value = serde_json::from_str(&text)?;
    let violations = v
        .get("violations")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            BoardError::Toolchain(format!(
                "unrecognized DRC report (no `violations` array) in {}",
                report_path.display()
            ))
        })?;
    let mut counts = DrcCounts::default();
    tally(violations, &mut counts.errors, &mut counts.warnings);
    if let Some(items) = v.get("unconnected_items").and_then(Value::as_array) {
        counts.unconnected = items.len();
        tally(items, &mut counts.errors, &mut counts.warnings);
    }
    if let Some(items) = v.get("schematic_parity").and_then(Value::as_array) {
        counts.parity = items.len();
        counts.errors += items.len();
    }
    Ok(counts)
}

#[derive(Debug)]
pub struct GerberOutcome {
    pub output_dir: PathBuf,
    pub file_count: usize,
    pub log_path: PathBuf,
    pub exit_code: Option<i32>,
}

pub fn export_gerbers(pcb: &Path, output_dir: &Path, log_dir: &Path) -> Result<GerberOutcome> {
    let cli = cli()?;
    std::fs::create_dir_all(output_dir)?;
    let pcb_s = path_str(pcb, "PCB")?;
    let out_s = path_str(output_dir, "gerber dir")?;
    let args = [
        "pcb",
        "export",
        "gerbers",
        pcb_s,
        "-o",
        out_s,
        "--board-plot-params",
    ];
    let run = run_logged(Path::new(&cli), &args, log_dir)?;
    let file_count = count_gerbers(output_dir);
    Ok(GerberOutcome {
        output_dir: output_dir.to_path_buf(),
        file_count,
        log_path: run.log_path,
        exit_code: run.exit_code,
    })
}

/// Gerber plot files in `dir` (`.gbr`, or Protel style such as `.gtl` and `.gm1`). The
/// folder also holds drill, position and BOM files and the job file; those do not count.
pub fn count_gerbers(dir: &Path) -> usize {
    count_files(dir, |ext| {
        ext.starts_with('g') && ext != "gbrjob" && ext.len() <= 3
    })
}

fn count_files(dir: &Path, keep: impl Fn(&str) -> bool) -> usize {
    std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .filter(|e| e.path().is_file())
                .filter(|e| {
                    e.path()
                        .extension()
                        .and_then(|x| x.to_str())
                        .is_some_and(|x| keep(&x.to_ascii_lowercase()))
                })
                .count()
        })
        .unwrap_or(0)
}

/// Remove the files (not folders) in an output folder, so that only what this run writes
/// is counted afterwards.
pub fn clear_output_dir(dir: &Path) -> Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    for entry in std::fs::read_dir(dir)?.flatten() {
        if entry.path().is_file() {
            std::fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}

/// The board-outline gerber in `dir`, if there is one. KiCad names plot files
/// `<board>-<layer>.<ext>` whatever extension style is chosen, so the layer name
/// `Edge_Cuts` is in the file name (`.gbr`, or `.gm1` with Protel extensions).
pub fn outline_gerber(dir: &Path) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| {
            p.is_file()
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.contains("-Edge_Cuts."))
        })
}

/// Plot only the Edge.Cuts layer into `output_dir`. Used when the board's own plot
/// settings leave the outline out: a board house cannot cut a board without it.
pub fn export_outline_gerber(pcb: &Path, output_dir: &Path, log_dir: &Path) -> Result<PathBuf> {
    let cli = cli()?;
    let pcb_s = path_str(pcb, "PCB")?;
    let out_s = path_str(output_dir, "gerber dir")?;
    let run = run_logged(
        Path::new(&cli),
        &[
            "pcb",
            "export",
            "gerbers",
            pcb_s,
            "-o",
            out_s,
            "--layers",
            "Edge.Cuts",
        ],
        log_dir,
    )?;
    match outline_gerber(output_dir) {
        Some(path) if run.exit_code == Some(0) => Ok(path),
        _ => Err(fab_step_failed(
            "board outline",
            run.exit_code,
            &run.log_path,
        )),
    }
}

/// One file of the fabrication pack that is not a gerber.
#[derive(Debug)]
pub struct FabFileOutcome {
    pub log_path: PathBuf,
    /// Drill files written, or data rows in the position file or BOM.
    pub count: usize,
}

fn fab_step_failed(what: &str, run_exit: Option<i32>, log: &Path) -> BoardError {
    BoardError::Toolchain(format!(
        "{what} export failed (exit {run_exit:?}); log {}",
        log.display()
    ))
}

/// Data rows of a CSV written by kicad-cli (header line not counted).
fn csv_rows(path: &Path) -> Result<usize> {
    let text = std::fs::read_to_string(path)?;
    Ok(text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .count()
        .saturating_sub(1))
}

/// `kicad-cli pcb export drill`: Excellon files into `output_dir`. KiCad writes a drill
/// file even for a board without holes; no file at all is a failure.
pub fn export_drill(pcb: &Path, output_dir: &Path, log_dir: &Path) -> Result<FabFileOutcome> {
    let cli = cli()?;
    std::fs::create_dir_all(output_dir)?;
    let pcb_s = path_str(pcb, "PCB")?;
    // kicad-cli treats the drill output as a folder only when it ends in a separator.
    let out = format!(
        "{}{}",
        path_str(output_dir, "drill dir")?,
        std::path::MAIN_SEPARATOR
    );
    let run = run_logged(
        Path::new(&cli),
        &["pcb", "export", "drill", pcb_s, "-o", &out],
        log_dir,
    )?;
    let count = count_files(output_dir, |ext| ext == "drl");
    if run.exit_code != Some(0) || count == 0 {
        return Err(fab_step_failed("drill", run.exit_code, &run.log_path));
    }
    Ok(FabFileOutcome {
        log_path: run.log_path,
        count,
    })
}

/// `kicad-cli pcb export pos`: placement CSV in millimetres. `count` is the number of
/// placed footprints (0 is valid for a board without parts).
pub fn export_position(pcb: &Path, output_csv: &Path, log_dir: &Path) -> Result<FabFileOutcome> {
    let cli = cli()?;
    clear_stale(output_csv)?;
    let pcb_s = path_str(pcb, "PCB")?;
    let out_s = path_str(output_csv, "position file")?;
    let run = run_logged(
        Path::new(&cli),
        &[
            "pcb", "export", "pos", pcb_s, "--format", "csv", "--units", "mm", "-o", out_s,
        ],
        log_dir,
    )?;
    if run.exit_code != Some(0) || !output_csv.is_file() {
        return Err(fab_step_failed(
            "position file",
            run.exit_code,
            &run.log_path,
        ));
    }
    Ok(FabFileOutcome {
        log_path: run.log_path,
        count: csv_rows(output_csv)?,
    })
}

/// `kicad-cli sch export bom`: BOM CSV from the schematic. `count` is the number of BOM
/// lines.
pub fn export_bom(schematic: &Path, output_csv: &Path, log_dir: &Path) -> Result<FabFileOutcome> {
    let cli = cli()?;
    clear_stale(output_csv)?;
    let sch_s = path_str(schematic, "schematic")?;
    let out_s = path_str(output_csv, "BOM file")?;
    let run = run_logged(
        Path::new(&cli),
        &["sch", "export", "bom", sch_s, "-o", out_s],
        log_dir,
    )?;
    if run.exit_code != Some(0) || !output_csv.is_file() {
        return Err(fab_step_failed("BOM", run.exit_code, &run.log_path));
    }
    Ok(FabFileOutcome {
        log_path: run.log_path,
        count: csv_rows(output_csv)?,
    })
}

/// `kicad-cli sch export bom`, one row per symbol with the order and mating fields that
/// the JLC assembly rules read (`crate::jlc::PART_FIELDS`). `count` is the number of rows.
pub fn export_parts(schematic: &Path, output_csv: &Path, log_dir: &Path) -> Result<FabFileOutcome> {
    let cli = cli()?;
    clear_stale(output_csv)?;
    let sch_s = path_str(schematic, "schematic")?;
    let out_s = path_str(output_csv, "parts list")?;
    let fields = crate::jlc::PART_FIELDS.join(",");
    let labels = crate::jlc::PART_LABELS.join(",");
    let run = run_logged(
        Path::new(&cli),
        &[
            "sch",
            "export",
            "bom",
            sch_s,
            "-o",
            out_s,
            "--fields",
            &fields,
            "--labels",
            &labels,
            "--group-by",
            "",
        ],
        log_dir,
    )?;
    if run.exit_code != Some(0) || !output_csv.is_file() {
        return Err(fab_step_failed("parts list", run.exit_code, &run.log_path));
    }
    Ok(FabFileOutcome {
        log_path: run.log_path,
        count: csv_rows(output_csv)?,
    })
}

#[derive(Debug)]
pub struct CadExportOutcome {
    pub output_path: PathBuf,
    pub log_path: PathBuf,
    pub exit_code: Option<i32>,
}

/// A CAD export counts only when this run exits 0 and writes the file. A file left by an
/// earlier run is removed first so it cannot stand in for a failed export.
fn run_cad_export(
    what: &str,
    args: &[&str],
    output: &Path,
    log_dir: &Path,
) -> Result<CadExportOutcome> {
    let cli = cli()?;
    if let Some(parent) = output.parent() {
        std::fs::create_dir_all(parent)?;
    }
    clear_stale(output)?;
    let run = run_logged(Path::new(&cli), args, log_dir)?;
    if run.exit_code != Some(0) || !output.is_file() {
        return Err(BoardError::Toolchain(format!(
            "{what} export failed (exit {:?}, file written: {}); log {}",
            run.exit_code,
            output.is_file(),
            run.log_path.display()
        )));
    }
    Ok(CadExportOutcome {
        output_path: output.to_path_buf(),
        log_path: run.log_path,
        exit_code: run.exit_code,
    })
}

/// `kicad-cli sch export netlist --format spice` for ngspice review (not a gated sim path).
pub fn export_spice_netlist(
    schematic: &Path,
    output_cir: &Path,
    log_dir: &Path,
) -> Result<CadExportOutcome> {
    let sch_s = path_str(schematic, "schematic")?;
    let out_s = path_str(output_cir, "spice netlist")?;
    run_cad_export(
        "spice netlist",
        &[
            "sch", "export", "netlist", sch_s, "--format", "spice", "-o", out_s,
        ],
        output_cir,
        log_dir,
    )
}

/// `kicad-cli pcb export glb` for the Board workbench mesh preview.
pub fn export_glb(pcb: &Path, output_glb: &Path, log_dir: &Path) -> Result<CadExportOutcome> {
    let pcb_s = path_str(pcb, "PCB")?;
    let out_s = path_str(output_glb, "GLB output")?;
    run_cad_export(
        "glb",
        // Copper and silkscreen are off by default in kicad-cli; without them the preview
        // is a bare green slab with parts on it. The soldermask stays off: it is exported
        // as an opaque sheet and would hide the tracks again.
        &[
            "pcb",
            "export",
            "glb",
            pcb_s,
            "--output",
            out_s,
            "--subst-models",
            "--include-tracks",
            "--include-pads",
            "--include-zones",
            "--include-silkscreen",
        ],
        output_glb,
        log_dir,
    )
}

/// `kicad-cli pcb export step` for CAD interchange (viewport uses GLB).
pub fn export_step(pcb: &Path, output_step: &Path, log_dir: &Path) -> Result<CadExportOutcome> {
    let pcb_s = path_str(pcb, "PCB")?;
    let out_s = path_str(output_step, "STEP output")?;
    run_cad_export(
        "step",
        &["pcb", "export", "step", pcb_s, "--output", out_s],
        output_step,
        log_dir,
    )
}

/// `kicad-cli sch export svg`: one SVG per schematic sheet, written into `out_dir`.
pub fn export_sch_svg(schematic: &Path, out_dir: &Path, log_dir: &Path) -> Result<Vec<PathBuf>> {
    let cli = cli()?;
    std::fs::create_dir_all(out_dir)?;
    clear_svg_files(out_dir)?;
    let sch_s = path_str(schematic, "schematic")?;
    let out_s = path_str(out_dir, "schematic SVG folder")?;
    let run = run_logged(
        Path::new(&cli),
        &[
            "sch",
            "export",
            "svg",
            sch_s,
            "--output",
            out_s,
            "--exclude-drawing-sheet",
        ],
        log_dir,
    )?;
    if run.exit_code != Some(0) {
        return Err(BoardError::Toolchain(format!(
            "schematic SVG export failed (exit {:?}); log {}",
            run.exit_code,
            run.log_path.display()
        )));
    }
    let mut files = svg_files_in(out_dir)?;
    if files.is_empty() {
        return Err(BoardError::Toolchain(format!(
            "schematic SVG export wrote no files; log {}",
            run.log_path.display()
        )));
    }
    files.sort();
    Ok(files)
}

/// `kicad-cli pcb export svg --mode-single` for one layer plot.
pub fn export_pcb_layer_svg(
    pcb: &Path,
    layers: &str,
    output_svg: &Path,
    log_dir: &Path,
) -> Result<CadExportOutcome> {
    let pcb_s = path_str(pcb, "PCB")?;
    let out_s = path_str(output_svg, "PCB SVG output")?;
    run_cad_export(
        "pcb svg",
        &[
            "pcb",
            "export",
            "svg",
            pcb_s,
            "--mode-single",
            "--layers",
            layers,
            "--fit-page-to-board",
            "--exclude-drawing-sheet",
            "--page-size-mode",
            "2",
            "--output",
            out_s,
        ],
        output_svg,
        log_dir,
    )
}

fn clear_svg_files(dir: &Path) -> Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("svg"))
        {
            std::fs::remove_file(path)?;
        }
    }
    Ok(())
}

fn svg_files_in(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_file()
            && path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("svg"))
        {
            files.push(path);
        }
    }
    Ok(files)
}

/// The schematic KiCad compares a board with: same folder, same file stem.
/// `None` for a board that has no schematic beside it (parity cannot be checked).
pub fn parity_schematic(pcb: &Path) -> Option<std::path::PathBuf> {
    let sch = pcb.with_extension("kicad_sch");
    sch.is_file().then_some(sch)
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = std::result::Result<(), Box<dyn std::error::Error>>;

    fn write_tmp(dir: &str, name: &str, body: &str) -> std::io::Result<PathBuf> {
        let dir = std::env::temp_dir().join(dir);
        std::fs::create_dir_all(&dir)?;
        let path = dir.join(name);
        std::fs::write(&path, body)?;
        Ok(path)
    }

    #[test]
    fn env_override_must_point_at_a_file() {
        std::env::set_var("KICAD_CLI_PATH", r"Z:\no\such\kicad-cli.exe");
        let p = resolve_cli_path();
        std::env::remove_var("KICAD_CLI_PATH");
        assert_ne!(p.as_deref(), Some(r"Z:\no\such\kicad-cli.exe"));
    }

    #[test]
    fn parse_erc_counts_severities() -> TestResult {
        let path = write_tmp(
            "boardcraft-erc-sev",
            "erc.json",
            r#"{"sheets":[{"violations":[{"severity":"error"},{"severity":"warning"}]}]}"#,
        )?;
        assert_eq!(parse_erc_json(&path)?, (1, 1));
        Ok(())
    }

    #[test]
    fn parse_erc_empty_sheets_is_zero() -> TestResult {
        let path = write_tmp(
            "boardcraft-erc-empty",
            "erc.json",
            r#"{"sheets":[{"violations":[]}]}"#,
        )?;
        assert_eq!(parse_erc_json(&path)?, (0, 0));
        Ok(())
    }

    #[test]
    fn erc_report_missing_is_an_error_not_zero() {
        let path = std::env::temp_dir()
            .join("boardcraft-erc-missing")
            .join("nope.json");
        assert!(parse_erc_json(&path).is_err());
    }

    #[test]
    fn erc_report_without_sheets_is_rejected() -> TestResult {
        let path = write_tmp("boardcraft-erc-shape", "erc.json", r#"{"violations":[]}"#)?;
        assert!(parse_erc_json(&path).is_err());
        Ok(())
    }

    #[test]
    fn erc_refuses_a_pcb_file() {
        let pcb = Path::new("board.kicad_pcb");
        let log_dir = std::env::temp_dir().join("boardcraft-erc-refuse");
        let err = run_erc(pcb, &log_dir);
        assert!(matches!(err, Err(BoardError::InvalidInput(_))));
    }

    #[test]
    fn parse_drc_counts_violations() -> TestResult {
        let path = write_tmp(
            "boardcraft-drc-viol",
            "drc.json",
            r#"{"violations":[{"severity":"error"},{"severity":"warning"}],"unconnected_items":[],"schematic_parity":[]}"#,
        )?;
        let c = parse_drc_json(&path)?;
        assert_eq!(
            (c.errors, c.warnings, c.unconnected, c.parity),
            (1, 1, 0, 0)
        );
        Ok(())
    }

    #[test]
    fn unrouted_nets_fail_drc_even_with_zero_violations() -> TestResult {
        // Top-level keys as written by kicad-cli 10.0.3 (drc.v1).
        let path = write_tmp(
            "boardcraft-drc-unconnected",
            "drc.json",
            r#"{"$schema":"https://schemas.kicad.org/drc.v1.json","violations":[],"unconnected_items":[{"severity":"error","type":"unconnected_items"},{"severity":"error","type":"unconnected_items"}],"schematic_parity":[{"severity":"warning"}]}"#,
        )?;
        let c = parse_drc_json(&path)?;
        assert_eq!(c.unconnected, 2);
        assert_eq!(c.parity, 1);
        // The parity item counts as an error although KiCad rates it a warning.
        assert_eq!(c.errors, 3);
        assert_eq!(c.warnings, 0);
        Ok(())
    }

    #[test]
    fn outline_gerber_is_found_by_layer_name_in_either_extension_style() -> TestResult {
        let dir = std::env::temp_dir().join("boardcraft-outline-name");
        if dir.exists() {
            std::fs::remove_dir_all(&dir)?;
        }
        std::fs::create_dir_all(&dir)?;
        std::fs::write(dir.join("amp-F_Cu.gtl"), "G04*")?;
        std::fs::write(dir.join("amp-job.gbrjob"), "{}")?;
        assert_eq!(outline_gerber(&dir), None);
        assert_eq!(count_gerbers(&dir), 1);
        std::fs::write(dir.join("amp-Edge_Cuts.gm1"), "G04*")?;
        assert_eq!(outline_gerber(&dir), Some(dir.join("amp-Edge_Cuts.gm1")));
        assert_eq!(count_gerbers(&dir), 2);
        std::fs::remove_file(dir.join("amp-Edge_Cuts.gm1"))?;
        std::fs::write(dir.join("amp-Edge_Cuts.gbr"), "G04*")?;
        assert_eq!(outline_gerber(&dir), Some(dir.join("amp-Edge_Cuts.gbr")));
        Ok(())
    }

    #[test]
    fn a_parity_warning_alone_fails_drc() -> TestResult {
        let path = write_tmp(
            "boardcraft-drc-parity",
            "drc.json",
            r#"{"violations":[],"unconnected_items":[],"schematic_parity":[{"severity":"warning","type":"footprint_symbol_mismatch"}]}"#,
        )?;
        let c = parse_drc_json(&path)?;
        assert_eq!(c.parity, 1);
        assert_eq!(c.errors, 1);
        Ok(())
    }

    #[test]
    fn parity_schematic_is_the_sibling_with_the_board_name() -> TestResult {
        let dir = std::env::temp_dir().join("boardcraft-parity-sibling");
        std::fs::create_dir_all(&dir)?;
        let pcb = dir.join("amp.kicad_pcb");
        let sch = dir.join("amp.kicad_sch");
        std::fs::write(&pcb, "(kicad_pcb)")?;
        if sch.exists() {
            std::fs::remove_file(&sch)?;
        }
        assert_eq!(parity_schematic(&pcb), None);
        std::fs::write(&sch, "(kicad_sch)")?;
        assert_eq!(parity_schematic(&pcb), Some(sch));
        Ok(())
    }

    #[test]
    fn drc_report_without_violations_array_is_rejected() -> TestResult {
        let path = write_tmp("boardcraft-drc-shape", "drc.json", r#"{"unresolved":[]}"#)?;
        assert!(parse_drc_json(&path).is_err());
        Ok(())
    }

    #[cfg(windows)]
    #[test]
    fn version_folders_sort_numerically() {
        let nine = Path::new(r"C:\Program Files\KiCad\9.0\bin\kicad-cli.exe");
        let ten = Path::new(r"C:\Program Files\KiCad\10.0\bin\kicad-cli.exe");
        assert!(version_key(ten) > version_key(nine));
    }
}
