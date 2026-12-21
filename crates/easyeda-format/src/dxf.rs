//! Board outline as an ASCII DXF drawing (R12 entities), in millimetres with y up.
//!
//! Each path contour becomes one closed `POLYLINE` on layer `BOARD_OUTLINE`, arcs carried as
//! vertex bulges (`tan(sweep / 4)`, positive counter-clockwise); circle contours become `CIRCLE`.
//! R12 `POLYLINE`/`VERTEX`/`SEQEND` is used instead of `LWPOLYLINE` because every DXF reader
//! accepts it.

use std::fmt::Write as _;

use crate::mil_to_mm;
use crate::path::{Contour, Segment};
use crate::pcb::Pcb;

/// DXF layer name for board outline entities.
pub const OUTLINE_LAYER: &str = "BOARD_OUTLINE";

/// `$INSUNITS` code for millimetres.
const INSUNITS_MM: i32 = 4;

/// Number formatted for DXF: fixed 6 decimals, trailing zeros trimmed.
fn num(v: f64) -> String {
    let s = format!("{v:.6}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" || s.is_empty() {
        "0".to_string()
    } else {
        s.to_string()
    }
}

struct Writer(String);

impl Writer {
    fn pair(&mut self, code: i32, value: &str) {
        let _ = write!(self.0, "{code:>3}\n{value}\n");
    }

    fn real(&mut self, code: i32, value: f64) {
        self.pair(code, &num(value));
    }

    fn int(&mut self, code: i32, value: i32) {
        self.pair(code, &value.to_string());
    }

    fn contour(&mut self, contour: &Contour) {
        match contour {
            Contour::Circle { center, radius } => {
                self.pair(0, "CIRCLE");
                self.pair(8, OUTLINE_LAYER);
                self.real(10, mil_to_mm(center.x));
                self.real(20, mil_to_mm(center.y));
                self.real(30, 0.0);
                self.real(40, mil_to_mm(*radius));
            }
            Contour::Path { start, segments } => {
                self.pair(0, "POLYLINE");
                self.pair(8, OUTLINE_LAYER);
                self.int(66, 1);
                self.real(10, 0.0);
                self.real(20, 0.0);
                self.real(30, 0.0);
                self.int(70, 1);
                // Vertex i starts segment i; the last segment closes back to `start`.
                let mut from = *start;
                for seg in segments {
                    let bulge = match *seg {
                        Segment::Arc { sweep_deg, .. } if sweep_deg.abs() < 360.0 => {
                            (sweep_deg / 4.0).to_radians().tan()
                        }
                        _ => 0.0,
                    };
                    self.pair(0, "VERTEX");
                    self.pair(8, OUTLINE_LAYER);
                    self.real(10, mil_to_mm(from.x));
                    self.real(20, mil_to_mm(from.y));
                    self.real(30, 0.0);
                    if bulge != 0.0 {
                        self.real(42, bulge);
                    }
                    from = seg.end();
                }
                self.pair(0, "SEQEND");
                self.pair(8, OUTLINE_LAYER);
            }
        }
    }
}

/// Writes every outline contour of `pcb` as a DXF drawing in millimetres.
/// A PCB without an outline gives a valid drawing with no entities.
pub fn outline_dxf(pcb: &Pcb) -> String {
    let mut w = Writer(String::new());
    w.pair(0, "SECTION");
    w.pair(2, "HEADER");
    w.pair(9, "$ACADVER");
    w.pair(1, "AC1009");
    w.pair(9, "$INSUNITS");
    w.int(70, INSUNITS_MM);
    w.pair(0, "ENDSEC");
    w.pair(0, "SECTION");
    w.pair(2, "ENTITIES");
    for outline in &pcb.outline {
        w.contour(&outline.contour);
    }
    w.pair(0, "ENDSEC");
    w.pair(0, "EOF");
    w.0
}
