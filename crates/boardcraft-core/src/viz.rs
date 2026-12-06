//! Visualization helpers: bspice transient plots and PCB layer stack metadata.

use crate::adapters;
use crate::manifest::SimLimit;
use crate::{BoardError, Result};
use serde_json::Value;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct TranSeries {
    pub name: String,
    pub unit: String,
    pub values: Vec<f64>,
}

#[derive(Debug, Clone)]
pub struct TranPlot {
    pub t: Vec<f64>,
    pub series: Vec<TranSeries>,
}

#[derive(Debug, Clone, Copy)]
pub struct Rgb8 {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Debug, Clone)]
pub struct StackLayer {
    pub label: &'static str,
    pub color: Rgb8,
    /// Nominal thickness in millimetres (exploded view exaggerates Z).
    pub thickness_mm: f32,
}

#[derive(Debug, Clone)]
pub struct PcbStackModel {
    pub width_mm: f32,
    pub height_mm: f32,
    pub board_thickness_mm: f32,
    pub layers: Vec<StackLayer>,
}

pub fn default_tran_json_path(project_id: &str) -> PathBuf {
    adapters::runs_dir_for(project_id).join("tran.json")
}

pub fn load_tran_plot(path: &Path) -> Result<TranPlot> {
    if !path.is_file() {
        return Err(BoardError::InvalidInput(format!(
            "tran json not found: {}",
            path.display()
        )));
    }
    let text = std::fs::read_to_string(path)
        .map_err(|e| BoardError::InvalidInput(format!("read tran json: {e}")))?;
    let v: Value = serde_json::from_str(&text)
        .map_err(|e| BoardError::InvalidInput(format!("parse tran json: {e}")))?;
    let t = v
        .get("t")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_f64).collect())
        .unwrap_or_default();
    let Some(raw) = v.get("series").and_then(Value::as_array) else {
        return Err(BoardError::InvalidInput(
            "tran json has no series array".into(),
        ));
    };
    let mut series = Vec::new();
    for s in raw {
        let Some(name) = s.get("name").and_then(Value::as_str) else {
            continue;
        };
        let unit = s
            .get("unit")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let values = s
            .get("values")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_f64).collect())
            .unwrap_or_default();
        series.push(TranSeries {
            name: name.to_string(),
            unit,
            values,
        });
    }
    Ok(TranPlot { t, series })
}

/// Colourful fab-style stack (top to bottom order for drawing back-to-front).
pub fn colorful_layer_stack(board_thickness_mm: f32) -> Vec<StackLayer> {
    let core = board_thickness_mm.max(0.8);
    let foil = 0.035_f32;
    let mask = 0.02;
    let silk = 0.015;
    vec![
        StackLayer {
            label: "F.SilkS",
            color: Rgb8 {
                r: 245,
                g: 248,
                b: 255,
            },
            thickness_mm: silk,
        },
        StackLayer {
            label: "F.Mask",
            color: Rgb8 {
                r: 34,
                g: 120,
                b: 72,
            },
            thickness_mm: mask,
        },
        StackLayer {
            label: "F.Cu",
            color: Rgb8 {
                r: 232,
                g: 168,
                b: 56,
            },
            thickness_mm: foil,
        },
        StackLayer {
            label: "Core (FR4)",
            color: Rgb8 {
                r: 160,
                g: 110,
                b: 62,
            },
            thickness_mm: core,
        },
        StackLayer {
            label: "B.Cu",
            color: Rgb8 {
                r: 184,
                g: 115,
                b: 51,
            },
            thickness_mm: foil,
        },
        StackLayer {
            label: "B.Mask",
            color: Rgb8 {
                r: 28,
                g: 96,
                b: 64,
            },
            thickness_mm: mask,
        },
        StackLayer {
            label: "B.SilkS",
            color: Rgb8 {
                r: 250,
                g: 204,
                b: 21,
            },
            thickness_mm: silk,
        },
    ]
}

pub fn stack_model_from_pcb(
    width_mm: f32,
    height_mm: f32,
    board_thickness_mm: f32,
) -> PcbStackModel {
    PcbStackModel {
        width_mm: width_mm.max(20.0),
        height_mm: height_mm.max(20.0),
        board_thickness_mm: board_thickness_mm.max(0.8),
        layers: colorful_layer_stack(board_thickness_mm),
    }
}

/// Sample every series at normalized time in `[0, 1]`.
pub fn sample_tran_at(plot: &TranPlot, norm_t: f64) -> Vec<(String, f64, String)> {
    if plot.t.is_empty() {
        return Vec::new();
    }
    let norm_t = norm_t.clamp(0.0, 1.0);
    let t_max = plot.t.last().copied().unwrap_or(1.0);
    let target = norm_t * t_max;
    let idx = plot
        .t
        .iter()
        .position(|&tv| tv >= target)
        .unwrap_or(plot.t.len().saturating_sub(1));
    plot.series
        .iter()
        .filter_map(|s| {
            let v = *s.values.get(idx)?;
            Some((s.name.clone(), v, s.unit.clone()))
        })
        .collect()
}

pub fn limit_bands(limits: &[SimLimit]) -> Vec<(String, Option<f64>, Option<f64>, String)> {
    limits
        .iter()
        .map(|l| (l.probe.clone(), l.min, l.max, l.unit.clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn fixture_tran() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/bspice_tran_rectifier.json")
    }

    type TestResult = std::result::Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn loads_rectifier_tran_fixture() -> TestResult {
        let plot = load_tran_plot(&fixture_tran())?;
        assert!(!plot.t.is_empty());
        assert!(plot.series.iter().any(|s| s.name == "V(RECT_OUT)"));
        assert!(plot.series.iter().all(|s| s.values.len() == plot.t.len()));
        Ok(())
    }

    #[test]
    fn sample_at_midpoint() -> TestResult {
        let plot = load_tran_plot(&fixture_tran())?;
        let samples = sample_tran_at(&plot, 0.5);
        assert_eq!(samples.len(), plot.series.len());
        assert!(samples.iter().all(|(_, v, _)| v.is_finite()));
        Ok(())
    }

    #[test]
    fn stack_has_seven_layers() {
        let layers = colorful_layer_stack(1.6);
        assert_eq!(layers.len(), 7);
    }
}
