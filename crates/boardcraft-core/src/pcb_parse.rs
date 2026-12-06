//! Pad, net and outline extraction from a KiCad `.kicad_pcb` for the Board viewport.
//!
//! Checked against files written by KiCad 10.0.3 (`fixtures/saschirob_pdu`, a routed
//! board with a rotated part) and the KiCad microwave demo:
//! - A pad's `(at x y)` is relative to its footprint's `(at X Y rot)`. KiCad rotates
//!   counter-clockwise with Y pointing down.
//! - KiCad 10 writes a pad's net as `(net "NAME")`. Older files write `(net 3 "NAME")`
//!   and carry a top-level `(net 3 "NAME")` table. All three forms are read.
//! - The outline is whatever is drawn on `Edge.Cuts`: lines, rectangles, arcs, circles,
//!   polygons or curves.
//!
//! Probe names are matched exactly (case-insensitive). No substring matching.

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct BoardFrame {
    pub width_mm: f32,
    pub height_mm: f32,
    pub thickness_mm: f32,
    /// Centre of the outline in board coordinates.
    pub center_x: f32,
    pub center_y: f32,
}

#[derive(Debug, Clone)]
pub struct PadAnchor {
    /// Pad centre in board coordinates (millimetres, Y down, as KiCad shows them).
    pub x_mm: f32,
    pub y_mm: f32,
    pub pad: String,
    pub net: Option<String>,
    pub reference: Option<String>,
}

/// The balanced s-expression that opens at `open` (which must be a `(`).
/// Parentheses inside quoted strings are skipped.
fn balanced(text: &str, open: usize) -> Option<&str> {
    let bytes = text.as_bytes();
    if bytes.get(open) != Some(&b'(') {
        return None;
    }
    let mut depth = 0i32;
    let mut in_str = false;
    let mut i = open;
    while i < bytes.len() {
        let c = bytes[i];
        if in_str {
            if c == b'\\' {
                i += 1;
            } else if c == b'"' {
                in_str = false;
            }
        } else if c == b'"' {
            in_str = true;
        } else if c == b'(' {
            depth += 1;
        } else if c == b')' {
            depth -= 1;
            if depth == 0 {
                return text.get(open..=i);
            }
        }
        i += 1;
    }
    None
}

/// Direct child expressions of a block such as `(footprint ...)`.
fn children(block: &str) -> Vec<&str> {
    let bytes = block.as_bytes();
    let mut out = Vec::new();
    let mut in_str = false;
    let mut i = 1usize; // skip the block's own opening parenthesis
    while i < bytes.len() {
        let c = bytes[i];
        if in_str {
            if c == b'\\' {
                i += 1;
            } else if c == b'"' {
                in_str = false;
            }
        } else if c == b'"' {
            in_str = true;
        } else if c == b'(' {
            if let Some(child) = balanced(block, i) {
                i += child.len();
                out.push(child);
                continue;
            }
        }
        i += 1;
    }
    out
}

/// Head word of an expression: `gr_rect` for `(gr_rect ...)`.
fn head(expr: &str) -> &str {
    let body = expr.get(1..).unwrap_or("");
    let end = body
        .find(|c: char| c.is_whitespace() || c == ')' || c == '(')
        .unwrap_or(body.len());
    &body[..end]
}

fn child<'a>(block: &'a str, name: &str) -> Option<&'a str> {
    children(block).into_iter().find(|c| head(c) == name)
}

/// Numbers of a flat expression: `(at 112 111 -90)` gives `[112, 111, -90]`.
fn numbers(expr: &str) -> Vec<f64> {
    expr.trim_start_matches('(')
        .trim_end_matches(')')
        .split_whitespace()
        .skip(1)
        .filter_map(|t| t.parse::<f64>().ok())
        .collect()
}

/// The expression's own quoted strings, in order (not those of nested children).
fn strings(expr: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_str = false;
    let mut depth = 0i32;
    let mut chars = expr.chars();
    while let Some(c) = chars.next() {
        if in_str {
            match c {
                '\\' => {
                    if let Some(n) = chars.next() {
                        cur.push(n);
                    }
                }
                '"' => {
                    in_str = false;
                    if depth == 1 {
                        out.push(std::mem::take(&mut cur));
                    } else {
                        cur.clear();
                    }
                }
                _ => cur.push(c),
            }
        } else if c == '"' {
            in_str = true;
        } else if c == '(' {
            depth += 1;
        } else if c == ')' {
            depth -= 1;
        }
    }
    out
}

fn top_level(text: &str) -> Vec<&str> {
    match text.find('(').and_then(|i| balanced(text, i)) {
        Some(root) => children(root),
        None => Vec::new(),
    }
}

fn net_table(top: &[&str]) -> HashMap<u32, String> {
    let mut map = HashMap::new();
    for expr in top.iter().filter(|e| head(e) == "net") {
        let nums = numbers(expr);
        let names = strings(expr);
        if let (Some(id), Some(name)) = (nums.first(), names.first()) {
            if !name.is_empty() && *id >= 0.0 {
                map.insert(*id as u32, name.clone());
            }
        }
    }
    map
}

/// Net of a pad from `(net "NAME")`, `(net 3 "NAME")` or `(net 3)` plus the table.
fn pad_net(pad: &str, table: &HashMap<u32, String>) -> Option<String> {
    let expr = child(pad, "net")?;
    if let Some(name) = strings(expr).into_iter().next() {
        return if name.is_empty() { None } else { Some(name) };
    }
    let id = *numbers(expr).first()?;
    if id < 0.0 {
        return None;
    }
    table.get(&(id as u32)).cloned()
}

fn reference_of(footprint: &str) -> Option<String> {
    for c in children(footprint) {
        if head(c) != "property" {
            continue;
        }
        let s = strings(c);
        if s.first().map(String::as_str) == Some("Reference") {
            return s.get(1).cloned();
        }
    }
    // KiCad 5/6 style: (fp_text reference "R1" ...)
    for c in children(footprint) {
        if head(c) == "fp_text" && c.contains("fp_text reference") {
            return strings(c).into_iter().next();
        }
    }
    None
}

/// Board position of a point given in footprint coordinates.
fn to_board(fx: f64, fy: f64, rot_deg: f64, px: f64, py: f64) -> (f64, f64) {
    let r = rot_deg.to_radians();
    (
        fx + px * r.cos() + py * r.sin(),
        fy - px * r.sin() + py * r.cos(),
    )
}

pub fn pad_anchors_from_pcb_text(text: &str) -> Vec<PadAnchor> {
    let top = top_level(text);
    let table = net_table(&top);
    let mut out = Vec::new();
    for footprint in top
        .iter()
        .filter(|e| matches!(head(e), "footprint" | "module"))
    {
        let at = child(footprint, "at").map(numbers).unwrap_or_default();
        let (Some(fx), Some(fy)) = (at.first().copied(), at.get(1).copied()) else {
            continue;
        };
        let rot = at.get(2).copied().unwrap_or(0.0);
        let reference = reference_of(footprint);
        for pad in children(footprint).into_iter().filter(|c| head(c) == "pad") {
            let p = child(pad, "at").map(numbers).unwrap_or_default();
            let (Some(px), Some(py)) = (p.first().copied(), p.get(1).copied()) else {
                continue;
            };
            let (x, y) = to_board(fx, fy, rot, px, py);
            out.push(PadAnchor {
                x_mm: x as f32,
                y_mm: y as f32,
                pad: strings(pad).into_iter().next().unwrap_or_default(),
                net: pad_net(pad, &table),
                reference: reference.clone(),
            });
        }
    }
    out
}

#[derive(Debug, Clone, Copy)]
struct Bounds {
    min_x: f64,
    min_y: f64,
    max_x: f64,
    max_y: f64,
}

impl Bounds {
    fn empty() -> Self {
        Self {
            min_x: f64::INFINITY,
            min_y: f64::INFINITY,
            max_x: f64::NEG_INFINITY,
            max_y: f64::NEG_INFINITY,
        }
    }

    fn add(&mut self, x: f64, y: f64) {
        self.min_x = self.min_x.min(x);
        self.min_y = self.min_y.min(y);
        self.max_x = self.max_x.max(x);
        self.max_y = self.max_y.max(y);
    }

    fn is_set(&self) -> bool {
        self.min_x.is_finite() && self.max_x.is_finite()
    }
}

fn on_edge_cuts(expr: &str) -> bool {
    child(expr, "layer")
        .is_some_and(|l| strings(l).first().map(String::as_str) == Some("Edge.Cuts"))
}

fn add_point(bounds: &mut Bounds, expr: Option<&str>) -> Option<(f64, f64)> {
    let n = numbers(expr?);
    let (x, y) = (*n.first()?, *n.get(1)?);
    bounds.add(x, y);
    Some((x, y))
}

/// Bounding box of everything drawn on `Edge.Cuts`. An arc is bounded by its start,
/// mid and end points, which can fall slightly short of the true extent.
fn edge_cuts_bounds(top: &[&str]) -> Option<Bounds> {
    let mut b = Bounds::empty();
    for expr in top {
        let kind = head(expr);
        if !kind.starts_with("gr_") || !on_edge_cuts(expr) {
            continue;
        }
        match kind {
            "gr_line" | "gr_rect" => {
                add_point(&mut b, child(expr, "start"));
                add_point(&mut b, child(expr, "end"));
            }
            "gr_arc" => {
                add_point(&mut b, child(expr, "start"));
                add_point(&mut b, child(expr, "mid"));
                add_point(&mut b, child(expr, "end"));
            }
            "gr_circle" => {
                let c = child(expr, "center").map(numbers).unwrap_or_default();
                let e = child(expr, "end").map(numbers).unwrap_or_default();
                if let (Some(cx), Some(cy), Some(ex), Some(ey)) =
                    (c.first(), c.get(1), e.first(), e.get(1))
                {
                    let r = ((ex - cx).powi(2) + (ey - cy).powi(2)).sqrt();
                    b.add(cx - r, cy - r);
                    b.add(cx + r, cy + r);
                }
            }
            "gr_poly" | "gr_curve" => {
                if let Some(pts) = child(expr, "pts") {
                    for xy in children(pts).into_iter().filter(|c| head(c) == "xy") {
                        add_point(&mut b, Some(xy));
                    }
                }
            }
            _ => {}
        }
    }
    if b.is_set() && (b.max_x - b.min_x) > 0.5 && (b.max_y - b.min_y) > 0.5 {
        Some(b)
    } else {
        None
    }
}

fn thickness_mm(top: &[&str]) -> Option<f32> {
    let general = top.iter().find(|e| head(e) == "general")?;
    let n = numbers(child(general, "thickness")?);
    n.first().map(|v| *v as f32)
}

/// Outline size, centre and thickness. `None` when nothing is drawn on `Edge.Cuts`:
/// there is no default size.
pub fn board_frame_from_pcb_text(text: &str) -> Option<BoardFrame> {
    let top = top_level(text);
    let b = edge_cuts_bounds(&top)?;
    Some(BoardFrame {
        width_mm: (b.max_x - b.min_x) as f32,
        height_mm: (b.max_y - b.min_y) as f32,
        thickness_mm: thickness_mm(&top).unwrap_or(1.6),
        center_x: ((b.min_x + b.max_x) * 0.5) as f32,
        center_y: ((b.min_y + b.max_y) * 0.5) as f32,
    })
}

#[derive(Debug, PartialEq, Eq)]
enum ProbeTarget {
    Net(String),
    Reference(String),
}

fn norm(s: &str) -> String {
    s.trim().trim_start_matches('/').to_ascii_uppercase()
}

fn last_segment(s: &str) -> &str {
    s.rsplit('/').next().unwrap_or(s)
}

/// `V(NET)` names a net, `I(R1)` a part. A bare name is taken as a net.
fn probe_target(probe: &str) -> Option<ProbeTarget> {
    let p = probe.trim();
    if p.is_empty() {
        return None;
    }
    if let (Some(open), true) = (p.find('('), p.ends_with(')')) {
        let kind = p[..open].trim().to_ascii_uppercase();
        let inner = norm(&p[open + 1..p.len() - 1]);
        if inner.is_empty() {
            return None;
        }
        return match kind.as_str() {
            "I" => Some(ProbeTarget::Reference(last_segment(&inner).to_string())),
            _ => Some(ProbeTarget::Net(inner)),
        };
    }
    Some(ProbeTarget::Net(norm(p)))
}

/// Exact match, or the same last path segment (`/power_arch/VBAT` and `S1/VBAT`:
/// KiCad and bspice prefix sheet-local nets differently).
fn net_matches(want: &str, net: &str) -> bool {
    let have = norm(net);
    have == want || last_segment(&have) == last_segment(want)
}

/// The pad a probe points at, as an offset from the outline centre (millimetres, Y down).
/// `None` when no pad carries that net or reference.
pub fn probe_local_xy(probe: &str, frame: &BoardFrame, anchors: &[PadAnchor]) -> Option<[f32; 2]> {
    let target = probe_target(probe)?;
    let hit = anchors.iter().find(|a| match &target {
        ProbeTarget::Net(want) => a.net.as_deref().is_some_and(|n| net_matches(want, n)),
        ProbeTarget::Reference(want) => a
            .reference
            .as_deref()
            .is_some_and(|r| r.eq_ignore_ascii_case(want)),
    })?;
    Some([hit.x_mm - frame.center_x, hit.y_mm - frame.center_y])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    type TestResult = std::result::Result<(), Box<dyn std::error::Error>>;

    fn fixture(rel: &str) -> std::io::Result<String> {
        std::fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../fixtures")
                .join(rel),
        )
    }

    fn pdu() -> std::io::Result<String> {
        fixture("saschirob_pdu/saschirob-pdu.kicad_pcb")
    }

    fn pad<'a>(anchors: &'a [PadAnchor], reference: &str, num: &str) -> Option<&'a PadAnchor> {
        anchors
            .iter()
            .find(|a| a.reference.as_deref() == Some(reference) && a.pad == num)
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.001
    }

    #[test]
    fn real_board_pads_are_in_board_coordinates() -> TestResult {
        let anchors = pad_anchors_from_pcb_text(&pdu()?);
        assert_eq!(anchors.len(), 6);
        // R1 at (110, 108), 0603 pads at -0.825 / +0.825.
        let r1_2 = pad(&anchors, "R1", "2").ok_or("R1.2 missing")?;
        assert!(close(r1_2.x_mm, 110.825) && close(r1_2.y_mm, 108.0));
        Ok(())
    }

    #[test]
    fn rotated_footprint_pads_follow_the_rotation() -> TestResult {
        // C1 at (112, 111) rotated -90: its pads sit above and below the centre.
        let anchors = pad_anchors_from_pcb_text(&pdu()?);
        let c1_1 = pad(&anchors, "C1", "1").ok_or("C1.1 missing")?;
        let c1_2 = pad(&anchors, "C1", "2").ok_or("C1.2 missing")?;
        assert!(close(c1_1.x_mm, 112.0) && close(c1_1.y_mm, 110.225));
        assert!(close(c1_2.x_mm, 112.0) && close(c1_2.y_mm, 111.775));
        Ok(())
    }

    #[test]
    fn kicad_10_pad_nets_are_read() -> TestResult {
        let anchors = pad_anchors_from_pcb_text(&pdu()?);
        let net = |r: &str, n: &str| pad(&anchors, r, n).and_then(|a| a.net.clone());
        assert_eq!(net("R1", "1").as_deref(), Some("VBAT"));
        assert_eq!(net("R1", "2").as_deref(), Some("VBAT_SENSE"));
        assert_eq!(net("R2", "2").as_deref(), Some("GND"));
        assert_eq!(net("C1", "1").as_deref(), Some("VBAT_SENSE"));
        Ok(())
    }

    #[test]
    fn older_numbered_nets_are_read() {
        let text = r#"(kicad_pcb (net 0 "") (net 3 "OUT")
            (footprint "X" (at 10 20) (property "Reference" "U1")
              (pad "1" smd rect (at 1 0) (net 3 "OUT"))
              (pad "2" smd rect (at -1 0) (net 3))))"#;
        let anchors = pad_anchors_from_pcb_text(text);
        assert_eq!(anchors.len(), 2);
        assert!(anchors.iter().all(|a| a.net.as_deref() == Some("OUT")));
        assert!(close(anchors[0].x_mm, 11.0) && close(anchors[1].x_mm, 9.0));
    }

    #[test]
    fn outline_from_a_rectangle() -> TestResult {
        let frame = board_frame_from_pcb_text(&pdu()?).ok_or("no outline")?;
        assert!(close(frame.width_mm, 30.0) && close(frame.height_mm, 20.0));
        assert!(close(frame.center_x, 115.0) && close(frame.center_y, 110.0));
        assert!(close(frame.thickness_mm, 1.6));
        Ok(())
    }

    #[test]
    fn outline_from_lines_on_the_microwave_demo() -> TestResult {
        let text = fixture("demo_microwave_pcb/microwave.kicad_pcb")?;
        let frame = board_frame_from_pcb_text(&text).ok_or("no outline")?;
        assert!(frame.width_mm > 200.0 && frame.height_mm > 100.0);
        // Every pad lies inside the outline once footprint positions are applied.
        let anchors = pad_anchors_from_pcb_text(&text);
        assert_eq!(anchors.len(), 8);
        for a in &anchors {
            assert!((a.x_mm - frame.center_x).abs() <= frame.width_mm * 0.5 + 0.01);
            assert!((a.y_mm - frame.center_y).abs() <= frame.height_mm * 0.5 + 0.01);
        }
        Ok(())
    }

    #[test]
    fn no_outline_means_no_frame() {
        let text = r#"(kicad_pcb (general (thickness 1.6))
            (gr_line (start 0 0) (end 80 0) (layer "F.SilkS")))"#;
        assert!(board_frame_from_pcb_text(text).is_none());
    }

    #[test]
    fn circle_and_polygon_outlines() {
        let circle = r#"(kicad_pcb (gr_circle (center 50 50) (end 60 50) (layer "Edge.Cuts")))"#;
        let f = board_frame_from_pcb_text(circle);
        assert!(f.is_some_and(|f| close(f.width_mm, 20.0) && close(f.center_x, 50.0)));
        let poly = r#"(kicad_pcb (gr_poly (pts (xy 0 0) (xy 40 0) (xy 40 25) (xy 0 25)) (layer "Edge.Cuts")))"#;
        let f = board_frame_from_pcb_text(poly);
        assert!(f.is_some_and(|f| close(f.width_mm, 40.0) && close(f.height_mm, 25.0)));
    }

    #[test]
    fn voltage_probe_lands_on_a_pad_of_that_net() -> TestResult {
        let text = pdu()?;
        let frame = board_frame_from_pcb_text(&text).ok_or("no outline")?;
        let anchors = pad_anchors_from_pcb_text(&text);
        let xy = probe_local_xy("V(VBAT_SENSE)", &frame, &anchors).ok_or("not found")?;
        // First VBAT_SENSE pad in the file is R1.2 at (110.825, 108); centre is (115, 110).
        assert!(close(xy[0], -4.175) && close(xy[1], -2.0), "{xy:?}");
        Ok(())
    }

    #[test]
    fn current_probe_lands_on_the_part() -> TestResult {
        let text = pdu()?;
        let frame = board_frame_from_pcb_text(&text).ok_or("no outline")?;
        let anchors = pad_anchors_from_pcb_text(&text);
        // bspice prefixes parts of a sub-sheet: I(S1/R2).
        let xy = probe_local_xy("I(S1/R2)", &frame, &anchors).ok_or("not found")?;
        assert!(
            close(xy[0], 113.175 - 115.0) && close(xy[1], -2.0),
            "{xy:?}"
        );
        Ok(())
    }

    #[test]
    fn part_of_a_net_name_does_not_match() -> TestResult {
        let text = pdu()?;
        let frame = board_frame_from_pcb_text(&text).ok_or("no outline")?;
        let anchors = pad_anchors_from_pcb_text(&text);
        assert!(probe_local_xy("V(SENSE)", &frame, &anchors).is_none());
        assert!(probe_local_xy("V(VBAT_SENS)", &frame, &anchors).is_none());
        assert!(probe_local_xy("I(R9)", &frame, &anchors).is_none());
        // VBAT is its own net, not a prefix match of VBAT_SENSE: it is R1.1.
        let xy = probe_local_xy("V(VBAT)", &frame, &anchors).ok_or("VBAT not found")?;
        assert!(close(xy[0], 109.175 - 115.0), "{xy:?}");
        Ok(())
    }

    #[test]
    fn parentheses_inside_strings_do_not_break_blocks() {
        let text = r#"(kicad_pcb (footprint "A(1)" (at 5 5) (property "Reference" "J(1)")
            (pad "1" smd rect (at 0 0) (net "N(x)"))))"#;
        let anchors = pad_anchors_from_pcb_text(text);
        assert_eq!(anchors.len(), 1);
        assert_eq!(anchors[0].net.as_deref(), Some("N(x)"));
        assert_eq!(anchors[0].reference.as_deref(), Some("J(1)"));
    }
}
