//! Limit check against a `bspice tran --out <file>.json` result.
//!
//! Real shape (bspice 1.0.0): `{ "analysis": "tran", "series": [{ "name": "V(RECT_OUT)",
//! "unit": "V", "values": [...] }], "t": [...], "x_name": "time" }`.
//!
//! The check is fail-closed: no limits, a probe that is not in the output, a limit
//! without bounds or an output of another shape all fail. Each limit is checked against
//! the minimum and maximum of its signal over the settled window, the last 20 % of the
//! time axis, so a bound also bounds the ripple there.

use crate::manifest::SimLimit;
use crate::{BoardError, Result};
use serde_json::Value;
use std::path::Path;

/// Fraction of the time axis, counted from the end, that limits are checked over.
pub const SETTLED_WINDOW: f64 = 0.2;

pub fn check_tran_limits(report_path: &Path, limits: &[SimLimit]) -> Result<(bool, String)> {
    if limits.is_empty() {
        return Ok((
            false,
            "no sim_limits configured: nothing was checked (set limits or waive the gate)".into(),
        ));
    }
    if !report_path.is_file() {
        return Ok((false, "tran output missing for limit check".into()));
    }
    let text = std::fs::read_to_string(report_path)
        .map_err(|e| BoardError::InvalidInput(format!("read tran json: {e}")))?;
    let v: Value = serde_json::from_str(&text)
        .map_err(|e| BoardError::InvalidInput(format!("parse tran json: {e}")))?;
    let Some(series) = v.get("series").and_then(Value::as_array) else {
        return Ok((
            false,
            "unrecognized tran output: no `series` array (was it written by bspice tran?)".into(),
        ));
    };
    let t: Vec<f64> = v
        .get("t")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_f64).collect())
        .unwrap_or_default();

    let mut failures = Vec::new();
    let mut passes = Vec::new();
    for lim in limits {
        if lim.min.is_none() && lim.max.is_none() {
            failures.push(format!("{}: limit has neither min nor max", lim.probe));
            continue;
        }
        let Some((name, values)) = find_series(series, &lim.probe) else {
            failures.push(format!(
                "{}: probe not found in tran output (signals: {})",
                lim.probe,
                signal_names(series)
            ));
            continue;
        };
        let Some((lo, hi)) = window_min_max(&t, &values) else {
            failures.push(format!("{name}: no finite samples in the settled window"));
            continue;
        };
        let mut ok = true;
        if let Some(min) = lim.min {
            if lo < min {
                ok = false;
                failures.push(format!("{name} min {lo:.6} below limit {min} {}", lim.unit));
            }
        }
        if let Some(max) = lim.max {
            if hi > max {
                ok = false;
                failures.push(format!("{name} max {hi:.6} above limit {max} {}", lim.unit));
            }
        }
        if ok {
            passes.push(format!("{name} {lo:.6}..{hi:.6} {}", lim.unit));
        }
    }
    if failures.is_empty() {
        Ok((
            true,
            format!(
                "{} limit(s) hold over the last {:.0} % of the run: {}",
                limits.len(),
                SETTLED_WINDOW * 100.0,
                passes.join("; ")
            ),
        ))
    } else {
        Ok((false, failures.join("; ")))
    }
}

fn normalize(name: &str) -> String {
    name.chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_uppercase()
}

/// Exact, case-insensitive match on the signal name. A bare net name (`RECT_OUT`)
/// also matches its voltage signal (`V(RECT_OUT)`). No substring matching.
fn find_series(series: &[Value], probe: &str) -> Option<(String, Vec<f64>)> {
    let want = normalize(probe);
    let want_v = format!("V({want})");
    for s in series {
        let Some(name) = s.get("name").and_then(Value::as_str) else {
            continue;
        };
        let have = normalize(name);
        if have == want || have == want_v {
            let values = s
                .get("values")
                .and_then(Value::as_array)?
                .iter()
                .map(|x| x.as_f64().unwrap_or(f64::NAN))
                .collect();
            return Some((name.to_string(), values));
        }
    }
    None
}

fn signal_names(series: &[Value]) -> String {
    let names: Vec<&str> = series
        .iter()
        .filter_map(|s| s.get("name").and_then(Value::as_str))
        .take(12)
        .collect();
    if names.is_empty() {
        "none".into()
    } else {
        names.join(", ")
    }
}

/// Minimum and maximum over the last `SETTLED_WINDOW` of the time axis. When the time
/// axis does not line up with the samples, the last `SETTLED_WINDOW` of the samples.
fn window_min_max(t: &[f64], values: &[f64]) -> Option<(f64, f64)> {
    if values.is_empty() {
        return None;
    }
    let start = if t.len() == values.len() && t.len() >= 2 {
        let t_first = t[0];
        let t_last = t[t.len() - 1];
        let t0 = t_last - SETTLED_WINDOW * (t_last - t_first);
        t.iter().position(|x| *x >= t0).unwrap_or(0)
    } else {
        let keep = ((values.len() as f64) * SETTLED_WINDOW).ceil() as usize;
        values.len().saturating_sub(keep.max(1))
    };
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    let mut seen = false;
    for v in &values[start..] {
        if v.is_finite() {
            seen = true;
            lo = lo.min(*v);
            hi = hi.max(*v);
        }
    }
    if seen {
        Some((lo, hi))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    type TestResult = std::result::Result<(), Box<dyn std::error::Error>>;

    fn real_tran() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("data")
            .join("bspice_tran_rectifier.json")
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
    fn no_limits_is_not_a_pass() -> TestResult {
        let (ok, msg) = check_tran_limits(&real_tran(), &[])?;
        assert!(!ok);
        assert!(msg.contains("no sim_limits"));
        Ok(())
    }

    #[test]
    fn real_rectifier_output_within_limits() -> TestResult {
        // Settled window of V(RECT_OUT) in the captured run: 0.368 V .. 0.398 V.
        let (ok, msg) =
            check_tran_limits(&real_tran(), &[limit("V(RECT_OUT)", Some(0.3), Some(0.5))])?;
        assert!(ok, "{msg}");
        Ok(())
    }

    #[test]
    fn bare_net_name_matches_voltage_signal() -> TestResult {
        let (ok, msg) =
            check_tran_limits(&real_tran(), &[limit("rect_out", Some(0.3), Some(0.5))])?;
        assert!(ok, "{msg}");
        Ok(())
    }

    #[test]
    fn ripple_above_max_fails() -> TestResult {
        let (ok, msg) = check_tran_limits(&real_tran(), &[limit("V(RECT_OUT)", None, Some(0.38))])?;
        assert!(!ok);
        assert!(msg.contains("above limit"), "{msg}");
        Ok(())
    }

    #[test]
    fn missing_probe_fails() -> TestResult {
        let (ok, msg) = check_tran_limits(&real_tran(), &[limit("VOUT", Some(0.0), Some(1.0))])?;
        assert!(!ok);
        assert!(msg.contains("probe not found"), "{msg}");
        Ok(())
    }

    #[test]
    fn substring_of_a_signal_name_does_not_match() -> TestResult {
        let (ok, _) = check_tran_limits(&real_tran(), &[limit("RECT", Some(0.0), Some(1.0))])?;
        assert!(!ok);
        Ok(())
    }

    #[test]
    fn limit_without_bounds_fails() -> TestResult {
        let (ok, msg) = check_tran_limits(&real_tran(), &[limit("V(RECT_OUT)", None, None)])?;
        assert!(!ok);
        assert!(msg.contains("neither min nor max"), "{msg}");
        Ok(())
    }

    #[test]
    fn output_of_another_shape_fails() -> TestResult {
        let dir = std::env::temp_dir().join("boardcraft-limits-shape");
        std::fs::create_dir_all(&dir)?;
        let path = dir.join("tran.json");
        std::fs::write(&path, r#"{"VOUT": 12.0}"#)?;
        let (ok, msg) = check_tran_limits(&path, &[limit("VOUT", Some(11.5), Some(12.5))])?;
        assert!(!ok);
        assert!(msg.contains("unrecognized tran output"), "{msg}");
        Ok(())
    }

    #[test]
    fn missing_output_fails() -> TestResult {
        let path = std::env::temp_dir()
            .join("boardcraft-limits-none")
            .join("nope.json");
        let (ok, _) = check_tran_limits(&path, &[limit("VOUT", Some(0.0), None)])?;
        assert!(!ok);
        Ok(())
    }
}
