//! BetterSPICE (`bspice`) subprocess adapter.
//!
//! Flags and output shapes here were checked against `bspice 1.0.0` on Windows
//! (`bspice --help`, real runs on `fixtures/demo_rectifier`). Captured outputs live in
//! `crates/boardcraft-core/tests/data/`. Nothing in this module guesses a key name:
//! an output that does not have the expected shape is an error, not a pass.

use crate::adapters::process::run_logged;
use crate::manifest::ImportReportSummary;
use crate::{BoardError, Result};
use serde_json::Value;
use std::path::{Path, PathBuf};

pub const DEFAULT_TRAN_STOP: &str = "10m";

pub fn resolve_cli_path() -> Option<String> {
    if let Ok(p) = std::env::var("BSPICE_PATH") {
        let p = p.trim().to_string();
        if !p.is_empty() && Path::new(&p).is_file() {
            return Some(p);
        }
    }
    if let Some(p) = which_on_path("bspice") {
        return Some(p);
    }
    default_install()
}

/// Per-user install location of the BetterSPICE Windows setup
/// (`%LOCALAPPDATA%\BetterSPICE`, see upstream docs/INSTALL.md "Where things live").
fn default_install() -> Option<String> {
    let base = std::env::var_os("LOCALAPPDATA")?;
    let exe = if cfg!(windows) {
        "bspice.exe"
    } else {
        "bspice"
    };
    let candidate = PathBuf::from(base).join("BetterSPICE").join(exe);
    if candidate.is_file() {
        return candidate.to_str().map(|s| s.to_string());
    }
    None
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
        .ok_or_else(|| BoardError::Toolchain("bspice not found (set BSPICE_PATH)".into()))
}

fn path_str<'a>(p: &'a Path, what: &str) -> Result<&'a str> {
    p.to_str()
        .ok_or_else(|| BoardError::InvalidInput(format!("{what} path is not valid UTF-8")))
}

pub struct ImportOutcome {
    pub bsc_path: PathBuf,
    pub report_path: PathBuf,
    pub summary: ImportReportSummary,
    pub log_path: PathBuf,
    pub exit_code: Option<i32>,
}

/// `bspice import <sch> --out <bsc> --report <json>`.
///
/// Fails when bspice writes no report or no `.bsc`. A nonzero exit code marks the
/// summary as blocking even if the report lists no errors.
pub fn run_import(
    kicad_sch: &Path,
    out_bsc: &Path,
    report_json: &Path,
    log_dir: &Path,
) -> Result<ImportOutcome> {
    let cli = cli()?;
    let sch_s = path_str(kicad_sch, "schematic")?;
    let out_s = path_str(out_bsc, "bsc output")?;
    let report_s = path_str(report_json, "import report")?;

    // A report left over from an earlier run must not be read as this run's result.
    if report_json.is_file() {
        std::fs::remove_file(report_json)?;
    }

    let args = ["import", sch_s, "--out", out_s, "--report", report_s];
    let run = run_logged(Path::new(&cli), &args, log_dir)?;

    if !report_json.is_file() {
        return Err(BoardError::Toolchain(format!(
            "bspice import wrote no report (exit {:?}); see {}",
            run.exit_code,
            run.log_path.display()
        )));
    }
    let mut summary = parse_import_report(report_json)?;
    if run.exit_code != Some(0) {
        summary.blocking = true;
    }
    if !out_bsc.is_file() {
        return Err(BoardError::Toolchain(format!(
            "bspice import wrote no .bsc (exit {:?}); see {}",
            run.exit_code,
            run.log_path.display()
        )));
    }

    Ok(ImportOutcome {
        bsc_path: out_bsc.to_path_buf(),
        report_path: report_json.to_path_buf(),
        summary,
        log_path: run.log_path,
        exit_code: run.exit_code,
    })
}

fn to_u32(n: u64) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// Read `<count_key>` as a number, or the length of the `<array_key>` array.
fn count_or_len(v: &Value, count_key: &str, array_key: &str) -> Option<u32> {
    if let Some(n) = v.get(count_key).and_then(Value::as_u64) {
        return Some(to_u32(n));
    }
    v.get(array_key)
        .and_then(Value::as_array)
        .map(|a| to_u32(a.len() as u64))
}

fn array_len(v: &Value, key: &str) -> Option<u32> {
    v.get(key)
        .and_then(Value::as_array)
        .map(|a| to_u32(a.len() as u64))
}

/// Parse a `bspice import --report` file.
///
/// The report must carry `components`, the matched rows and the `errors` array;
/// anything else is rejected so a format change upstream cannot read as "0 errors".
pub fn parse_import_report(path: &Path) -> Result<ImportReportSummary> {
    let text = std::fs::read_to_string(path)?;
    let v: Value = serde_json::from_str(&text)?;
    let bad = |what: &str| {
        BoardError::Toolchain(format!(
            "unrecognized bspice import report ({what} missing) in {}",
            path.display()
        ))
    };
    let components = v
        .get("components")
        .and_then(Value::as_u64)
        .map(to_u32)
        .ok_or_else(|| bad("components"))?;
    let matched = count_or_len(&v, "matchedCount", "matched").ok_or_else(|| bad("matched"))?;
    let errors = array_len(&v, "errors").ok_or_else(|| bad("errors"))?;
    let skipped = count_or_len(&v, "skippedCount", "skipped").unwrap_or(0);
    let unmatched = count_or_len(&v, "unmatchedCount", "unmatched").unwrap_or(0);
    let warnings = array_len(&v, "warnings").unwrap_or(0);
    let low_confidence = v
        .get("matched")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter(|r| {
                    r.get("confidence")
                        .and_then(Value::as_f64)
                        .is_some_and(|c| c < 1.0)
                })
                .count()
        })
        .map(|n| to_u32(n as u64))
        .unwrap_or(0);
    Ok(ImportReportSummary {
        matched,
        low_confidence,
        skipped,
        blocking: errors > 0,
        components,
        unmatched,
        errors,
        warnings,
    })
}

/// Diagnostics printed by `bspice validate` / a failed analysis: one JSON object per line
/// with `severity`, `code` and `message`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DiagSummary {
    pub errors: usize,
    pub warnings: usize,
    pub first_error: Option<String>,
}

pub fn parse_diag_lines(stdout: &str) -> DiagSummary {
    let mut out = DiagSummary::default();
    for line in stdout.lines() {
        let line = line.trim();
        if !line.starts_with('{') {
            continue;
        }
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let severity = v.get("severity").and_then(Value::as_str).unwrap_or("");
        if severity.eq_ignore_ascii_case("error") {
            out.errors += 1;
            if out.first_error.is_none() {
                let code = v.get("code").and_then(Value::as_str).unwrap_or("E_UNKNOWN");
                let msg = v.get("message").and_then(Value::as_str).unwrap_or("");
                out.first_error = Some(format!("{code}: {msg}"));
            }
        } else if severity.eq_ignore_ascii_case("warning") {
            out.warnings += 1;
        }
    }
    out
}

pub struct ValidateOutcome {
    pub ok: bool,
    pub diags: DiagSummary,
    pub log_path: PathBuf,
    pub exit_code: Option<i32>,
}

/// `bspice validate <bsc>`: exit 0 and no error diagnostics, or it is not valid.
pub fn run_validate(bsc: &Path, log_dir: &Path) -> Result<ValidateOutcome> {
    let cli = cli()?;
    let bsc_s = path_str(bsc, "bsc")?;
    let run = run_logged(Path::new(&cli), &["validate", bsc_s], log_dir)?;
    let diags = parse_diag_lines(&run.stdout);
    let ok = run.exit_code == Some(0) && diags.errors == 0;
    Ok(ValidateOutcome {
        ok,
        diags,
        log_path: run.log_path,
        exit_code: run.exit_code,
    })
}

pub struct TranOutcome {
    pub ok: bool,
    pub json_path: PathBuf,
    pub diags: DiagSummary,
    pub log_path: PathBuf,
    pub exit_code: Option<i32>,
}

/// A stop time is a number with an optional SI suffix (`10m`, `1u`, `2.5`).
pub fn valid_stop(stop: &str) -> bool {
    let mut chars = stop.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_digit()
        && stop.len() <= 16
        && stop.chars().all(|c| c.is_ascii_alphanumeric() || c == '.')
}

/// `bspice tran <bsc> --stop <stop> --out <log_dir>/tran.json`.
///
/// `ok` needs exit 0 and a JSON file written by this run.
pub fn run_tran(bsc: &Path, stop: &str, log_dir: &Path) -> Result<TranOutcome> {
    if !valid_stop(stop) {
        return Err(BoardError::InvalidInput(format!(
            "invalid tran stop time: {stop:?} (expected e.g. 10m)"
        )));
    }
    let cli = cli()?;
    let bsc_s = path_str(bsc, "bsc")?;
    std::fs::create_dir_all(log_dir)?;
    let json_path = log_dir.join("tran.json");
    if json_path.is_file() {
        std::fs::remove_file(&json_path)?;
    }
    let out_s = path_str(&json_path, "tran output")?;
    let args = ["tran", bsc_s, "--stop", stop, "--out", out_s];
    let run = run_logged(Path::new(&cli), &args, log_dir)?;
    let diags = parse_diag_lines(&run.stdout);
    let ok = run.exit_code == Some(0) && json_path.is_file();
    Ok(TranOutcome {
        ok,
        json_path,
        diags,
        log_path: run.log_path,
        exit_code: run.exit_code,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = std::result::Result<(), Box<dyn std::error::Error>>;

    fn data(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("data")
            .join(name)
    }

    #[test]
    fn parses_real_rectifier_import_report() -> TestResult {
        let s = parse_import_report(&data("bspice_import_report_rectifier.json"))?;
        assert_eq!(s.components, 5);
        assert_eq!(s.matched, 5);
        assert_eq!(s.skipped, 0);
        assert_eq!(s.unmatched, 0);
        assert_eq!(s.errors, 0);
        assert!(!s.blocking);
        assert!(s.low_confidence >= 1, "R1 is matched at confidence 0.8");
        Ok(())
    }

    #[test]
    fn import_report_with_errors_is_blocking() -> TestResult {
        let dir = std::env::temp_dir().join("boardcraft-import-errors");
        std::fs::create_dir_all(&dir)?;
        let path = dir.join("import.json");
        std::fs::write(
            &path,
            r#"{"components": 2, "matched": [], "matchedCount": 0, "errors": ["missing model"]}"#,
        )?;
        let s = parse_import_report(&path)?;
        assert!(s.blocking);
        assert_eq!(s.errors, 1);
        Ok(())
    }

    #[test]
    fn import_report_of_unknown_shape_is_rejected() -> TestResult {
        let dir = std::env::temp_dir().join("boardcraft-import-unknown");
        std::fs::create_dir_all(&dir)?;
        let path = dir.join("import.json");
        std::fs::write(&path, r#"{"ok": 10, "approx": 2}"#)?;
        assert!(parse_import_report(&path).is_err());
        Ok(())
    }

    #[test]
    fn diag_lines_count_errors_from_real_validate_output() {
        let stdout = concat!(
            r#"{"at":[[99,74]],"code":"E_MODEL","file":"x.bsc","fix":"Pick the model again","message":"D1: model file diode.mod (p.lib) was not found.","parts":["D1"],"severity":"Error"}"#,
            "\n",
            "validated 1 file(s): 1 with errors, 1 error(s), 0 warning(s)\n"
        );
        let d = parse_diag_lines(stdout);
        assert_eq!(d.errors, 1);
        assert_eq!(d.warnings, 0);
        assert!(d
            .first_error
            .as_deref()
            .is_some_and(|m| m.starts_with("E_MODEL")));
    }

    #[test]
    fn stop_time_validation() {
        assert!(valid_stop("10m"));
        assert!(valid_stop("2.5"));
        assert!(!valid_stop(""));
        assert!(!valid_stop("--out"));
        assert!(!valid_stop("10m; del"));
    }

    #[test]
    fn env_override_must_point_at_a_file() {
        std::env::set_var("BSPICE_PATH", r"Z:\no\such\bspice.exe");
        let p = resolve_cli_path();
        std::env::remove_var("BSPICE_PATH");
        assert_ne!(p.as_deref(), Some(r"Z:\no\such\bspice.exe"));
    }
}
