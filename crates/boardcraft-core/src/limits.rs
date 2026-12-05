use crate::manifest::SimLimit;
use crate::{BoardError, Result};
use serde_json::Value;
use std::path::Path;

/// Best-effort limit check against a bspice tran JSON export (when probes appear in the file).
pub fn check_tran_limits(report_path: &Path, limits: &[SimLimit]) -> Result<(bool, String)> {
    if limits.is_empty() {
        return Ok((true, "no sim_limits configured".into()));
    }
    if !report_path.is_file() {
        return Ok((false, "tran output missing for limit check".into()));
    }
    let text = std::fs::read_to_string(report_path)
        .map_err(|e| BoardError::InvalidInput(format!("read tran json: {e}")))?;
    let v: Value = serde_json::from_str(&text)
        .map_err(|e| BoardError::InvalidInput(format!("parse tran json: {e}")))?;
    let mut failures = Vec::new();
    let mut checked = 0u32;
    for lim in limits {
        if let Some(val) = final_probe_value(&v, &lim.probe) {
            checked += 1;
            if let Some(min) = lim.min {
                if val < min {
                    failures.push(format!(
                        "{}={val} below min {min} {}",
                        lim.probe, lim.unit
                    ));
                }
            }
            if let Some(max) = lim.max {
                if val > max {
                    failures.push(format!(
                        "{}={val} above max {max} {}",
                        lim.probe, lim.unit
                    ));
                }
            }
        }
    }
    if failures.is_empty() {
        Ok((
            true,
            format!(
                "limits: {} configured, {} probes found in tran output",
                limits.len(),
                checked
            ),
        ))
    } else {
        Ok((false, failures.join("; ")))
    }
}

fn final_probe_value(v: &Value, probe: &str) -> Option<f64> {
    let key = probe.to_uppercase();
    if let Some(n) = v.get(&key).and_then(Value::as_f64) {
        return Some(n);
    }
    if let Some(n) = v.get(probe).and_then(Value::as_f64) {
        return Some(n);
    }
    if let Some(traces) = v.get("traces").and_then(Value::as_array) {
        for trace in traces {
            let name = trace
                .get("name")
                .or_else(|| trace.get("label"))
                .and_then(Value::as_str)
                .unwrap_or("");
            if name.eq_ignore_ascii_case(probe) || name.to_uppercase().contains(&key) {
                if let Some(last) = trace
                    .get("y")
                    .or_else(|| trace.get("values"))
                    .and_then(Value::as_array)
                    .and_then(|a| a.last())
                    .and_then(Value::as_f64)
                {
                    return Some(last);
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::SimLimit;

    #[test]
    fn empty_limits_passes() {
        let dir = std::env::temp_dir().join("boardcraft-limits-empty");
        let path = dir.join("tran.json");
        let _ = std::fs::create_dir_all(&dir);
        std::fs::write(&path, r#"{}"#).ok();
        if let Ok((ok, msg)) = check_tran_limits(&path, &[]) {
            assert!(ok);
            assert!(msg.contains("no sim_limits"));
        }
    }

    #[test]
    fn scalar_probe_in_root() {
        let dir = std::env::temp_dir().join("boardcraft-limits-scalar");
        let path = dir.join("tran.json");
        let _ = std::fs::create_dir_all(&dir);
        std::fs::write(&path, r#"{"VOUT": 12.0}"#).ok();
        let limits = vec![SimLimit {
            probe: "VOUT".into(),
            min: Some(11.5),
            max: Some(12.5),
            unit: "V".into(),
        }];
        if let Ok((ok, _)) = check_tran_limits(&path, &limits) {
            assert!(ok);
        }
    }
}