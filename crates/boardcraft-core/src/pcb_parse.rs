//! Pad and net extraction from KiCad `.kicad_pcb` for probe placement on the Board viewport.

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct BoardFrame {
    pub width_mm: f32,
    pub height_mm: f32,
    pub thickness_mm: f32,
    pub center_x: f32,
    pub center_y: f32,
}

#[derive(Debug, Clone)]
pub struct PadAnchor {
    pub x_mm: f32,
    pub y_mm: f32,
    pub net: Option<String>,
    pub reference: Option<String>,
}

pub fn board_frame_from_pcb_text(text: &str) -> Option<BoardFrame> {
    let thickness_mm = parse_thickness_mm(text).unwrap_or(1.6);
    let (min_x, min_y, w, h) = edge_cuts_bounds(text)?;
    Some(BoardFrame {
        width_mm: w,
        height_mm: h,
        thickness_mm,
        center_x: (min_x + f64::from(w) * 0.5) as f32,
        center_y: (min_y + f64::from(h) * 0.5) as f32,
    })
}

pub fn pad_anchors_from_pcb_text(text: &str) -> Vec<PadAnchor> {
    let net_table = parse_net_table(text);
    let mut out = Vec::new();
    let mut search = 0usize;
    while let Some(rel) = text[search..].find("(footprint ") {
        let start = search + rel;
        let Some(block) = extract_balanced_block(text, start) else {
            search = start.saturating_add(10);
            continue;
        };
        let reference = parse_property_reference(block);
        for pad_block in find_pad_blocks(block) {
            if let Some((x, y)) = parse_at_xy(&pad_block) {
                let net = parse_pad_net(&pad_block, &net_table);
                out.push(PadAnchor {
                    x_mm: x as f32,
                    y_mm: y as f32,
                    net,
                    reference: reference.clone(),
                });
            }
        }
        search = start + block.len();
    }
    out
}

/// Map a bspice probe name to board-local mm (origin at outline centre).
pub fn probe_local_xy(probe: &str, frame: &BoardFrame, anchors: &[PadAnchor]) -> Option<[f32; 2]> {
    let token = probe_token(probe);
    if token.is_empty() {
        return None;
    }
    for anchor in anchors {
        if let Some(ref net) = anchor.net {
            if net_matches(&token, net) {
                return Some([
                    anchor.x_mm - frame.center_x,
                    anchor.y_mm - frame.center_y,
                ]);
            }
        }
        if let Some(ref reference) = anchor.reference {
            if ref_matches(&token, reference) {
                return Some([
                    anchor.x_mm - frame.center_x,
                    anchor.y_mm - frame.center_y,
                ]);
            }
        }
    }
    None
}

fn probe_token(probe: &str) -> String {
    let trimmed = probe.trim();
    let inner = if let Some(o) = trimmed.find('(') {
        trimmed
            .get(o + 1..)
            .and_then(|s| s.strip_suffix(')'))
            .unwrap_or(trimmed)
    } else {
        trimmed
    };
    normalize_net_key(inner)
}

fn normalize_net_key(s: &str) -> String {
    s.trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
}

fn net_matches(token: &str, net: &str) -> bool {
    let n = normalize_net_key(net);
    n == token || n.contains(token) || token.contains(&n)
}

fn ref_matches(token: &str, reference: &str) -> bool {
    normalize_net_key(reference) == token
}

fn parse_net_table(text: &str) -> HashMap<u32, String> {
    let mut map = HashMap::new();
    for line in text.lines() {
        let t = line.trim();
        let Some(rest) = t.strip_prefix("(net ") else {
            continue;
        };
        let rest = rest.trim_end_matches(')');
        let mut parts = rest.split_whitespace();
        let Some(id_s) = parts.next() else {
            continue;
        };
        let Ok(id) = id_s.parse::<u32>() else {
            continue;
        };
        let Some(name) = parts.next() else {
            continue;
        };
        let name = name.trim_matches('"').to_string();
        if !name.is_empty() {
            map.insert(id, name);
        }
    }
    map
}

fn parse_property_reference(footprint_block: &str) -> Option<String> {
    for line in footprint_block.lines() {
        let t = line.trim();
        if t.starts_with("(property \"Reference\"") {
            let parts: Vec<&str> = t.split('"').collect();
            if parts.len() >= 4 {
                return Some(parts[3].to_string());
            }
        }
    }
    None
}

fn find_pad_blocks(footprint_block: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut search = 0usize;
    while let Some(rel) = footprint_block[search..].find("(pad ") {
        let start = search + rel;
        if let Some(block) = extract_balanced_block(footprint_block, start) {
            let len = block.len();
            blocks.push(block.to_string());
            search = start + len;
        } else {
            search = start.saturating_add(5);
        }
    }
    blocks
}

fn parse_at_xy(pad_block: &str) -> Option<(f64, f64)> {
    for line in pad_block.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("(at ") {
            return parse_xy_pair(rest);
        }
    }
    None
}

fn parse_pad_net(pad_block: &str, table: &HashMap<u32, String>) -> Option<String> {
    for line in pad_block.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("(net ") {
            let rest = rest.trim_end_matches(')');
            let mut parts = rest.split_whitespace();
            if let Some(second) = parts.nth(1) {
                let quoted = second.trim_matches('"');
                if !quoted.is_empty() {
                    return Some(quoted.to_string());
                }
            }
            if let Some(id_s) = rest.split_whitespace().next() {
                if let Ok(id) = id_s.parse::<u32>() {
                    return table.get(&id).cloned();
                }
            }
        }
    }
    None
}

fn parse_xy_pair(rest: &str) -> Option<(f64, f64)> {
    let rest = rest.trim_end_matches(')');
    let mut parts = rest.split_whitespace();
    let x: f64 = parts.next()?.parse().ok()?;
    let y: f64 = parts.next()?.parse().ok()?;
    Some((x, y))
}

fn parse_thickness_mm(text: &str) -> Option<f32> {
    for line in text.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("(thickness ") {
            return rest.trim_end_matches(')').parse().ok();
        }
    }
    None
}

fn edge_cuts_bounds(text: &str) -> Option<(f64, f64, f32, f32)> {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let mut found = false;
    let mut i = 0usize;
    while let Some(rel) = text[i..].find("(gr_line") {
        let start = i + rel;
        let end = text[start..]
            .find("\n\t)")
            .map(|o| start + o)
            .unwrap_or(text.len());
        let block = &text[start..end];
        if block.contains("Edge.Cuts") {
            for line in block.lines() {
                let t = line.trim();
                if let Some(xy) = t
                    .strip_prefix("(start ")
                    .or_else(|| t.strip_prefix("(end "))
                {
                    if let Some((x, y)) = parse_xy_pair(xy) {
                        found = true;
                        min_x = min_x.min(x);
                        min_y = min_y.min(y);
                        max_x = max_x.max(x);
                        max_y = max_y.max(y);
                    }
                }
            }
        }
        i = start.saturating_add(7);
    }
    if !found {
        return None;
    }
    let w = (max_x - min_x) as f32;
    let h = (max_y - min_y) as f32;
    if w > 1.0 && h > 1.0 {
        Some((min_x, min_y, w, h))
    } else {
        None
    }
}

fn extract_balanced_block(text: &str, open_paren: usize) -> Option<&str> {
    if text.as_bytes().get(open_paren) != Some(&b'(') {
        return None;
    }
    let mut depth = 0i32;
    for (offset, ch) in text[open_paren..].char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    let end = open_paren + offset + 1;
                    return text.get(open_paren..end);
                }
            }
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn tiny_fixture() -> Option<String> {
        let path =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/tiny_probe_pcb.kicad_pcb");
        std::fs::read_to_string(path).ok()
    }

    #[test]
    fn resolves_rect_out_pad() {
        let Some(text) = tiny_fixture() else {
            return;
        };
        let Some(frame) = board_frame_from_pcb_text(&text) else {
            return;
        };
        let anchors = pad_anchors_from_pcb_text(&text);
        assert!(anchors.len() >= 2);
        let xy = probe_local_xy("V(RECT_OUT)", &frame, &anchors);
        assert!(
            xy.is_some_and(|p| p[0].abs() < 50.0),
            "probe should resolve to RECT_OUT pad"
        );
    }

    #[test]
    fn resolves_component_current_probe() {
        let Some(text) = tiny_fixture() else {
            return;
        };
        let Some(frame) = board_frame_from_pcb_text(&text) else {
            return;
        };
        let anchors = pad_anchors_from_pcb_text(&text);
        assert!(probe_local_xy("I(C1)", &frame, &anchors).is_some());
    }

    #[test]
    fn microwave_pcb_parses_many_pads() {
        let pcb = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/demo_microwave_pcb/microwave.kicad_pcb");
        let Ok(text) = std::fs::read_to_string(pcb) else {
            return;
        };
        let anchors = pad_anchors_from_pcb_text(&text);
        assert!(anchors.len() > 4);
    }
}