//! Path grammar for PCB polygons (SPEC section 5). Units are mil, y up, angles in degrees CCW.

use serde_json::Value;

/// A point in mil.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

/// One edge of a contour, starting at the end of the previous edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Segment {
    Line {
        to: Point,
    },
    /// Circular arc to `to`, sweeping `sweep_deg` degrees (CCW positive).
    Arc {
        to: Point,
        sweep_deg: f64,
    },
}

impl Segment {
    pub fn end(&self) -> Point {
        match *self {
            Segment::Line { to } | Segment::Arc { to, .. } => to,
        }
    }
}

/// A closed contour.
#[derive(Debug, Clone, PartialEq)]
pub enum Contour {
    Circle {
        center: Point,
        radius: f64,
    },
    /// Closed path: the segments always end back at `start`.
    Path {
        start: Point,
        segments: Vec<Segment>,
    },
}

/// Axis-aligned bounds in mil.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

impl Bounds {
    fn around(p: Point) -> Self {
        Self {
            min_x: p.x,
            min_y: p.y,
            max_x: p.x,
            max_y: p.y,
        }
    }

    fn add(&mut self, p: Point) {
        self.min_x = self.min_x.min(p.x);
        self.min_y = self.min_y.min(p.y);
        self.max_x = self.max_x.max(p.x);
        self.max_y = self.max_y.max(p.y);
    }

    pub fn width(&self) -> f64 {
        self.max_x - self.min_x
    }

    pub fn height(&self) -> f64 {
        self.max_y - self.min_y
    }
}

/// Why a path could not be turned into a contour.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum PathError {
    /// Valid in the format but not handled by this reader (Bezier `C`, rotated `R`).
    #[error("unsupported path: {0}")]
    Unsupported(String),
    /// Does not follow the grammar.
    #[error("malformed path: {0}")]
    Malformed(String),
}

fn malformed(msg: impl Into<String>) -> PathError {
    PathError::Malformed(msg.into())
}

/// Centre and radius of the arc from `from` to `to` sweeping `sweep_deg`, or `None` for a
/// degenerate arc (zero sweep or zero chord), which is drawn as a straight line.
fn arc_center(from: Point, to: Point, sweep_deg: f64) -> Option<(Point, f64)> {
    let (dx, dy) = (to.x - from.x, to.y - from.y);
    let chord = dx.hypot(dy);
    let half = sweep_deg.to_radians() / 2.0;
    if chord < 1e-12 || half.sin().abs() < 1e-12 {
        return None;
    }
    let radius = (chord / 2.0 / half.sin()).abs();
    // Signed distance from chord midpoint to centre, along the chord's left normal.
    let offset = (chord / 2.0) / half.tan();
    let center = Point::new(
        (from.x + to.x) / 2.0 - dy / chord * offset,
        (from.y + to.y) / 2.0 + dx / chord * offset,
    );
    Some((center, radius))
}

impl Contour {
    /// Exact axis-aligned bounds, arcs included.
    pub fn bounding_box(&self) -> Bounds {
        match self {
            Contour::Circle { center, radius } => Bounds {
                min_x: center.x - radius,
                min_y: center.y - radius,
                max_x: center.x + radius,
                max_y: center.y + radius,
            },
            Contour::Path { start, segments } => {
                let mut b = Bounds::around(*start);
                let mut from = *start;
                for seg in segments {
                    let to = seg.end();
                    b.add(to);
                    if let Segment::Arc { sweep_deg, .. } = *seg {
                        if let Some((c, r)) = arc_center(from, to, sweep_deg) {
                            let a0 = (from.y - c.y).atan2(from.x - c.x).to_degrees();
                            // Axis extremes at 0, 90, 180, 270 degrees that the sweep passes.
                            for k in -8..=8 {
                                let axis = f64::from(k) * 90.0;
                                let t = (axis - a0) / sweep_deg;
                                if t > 0.0 && t < 1.0 {
                                    let rad = axis.to_radians();
                                    b.add(Point::new(c.x + r * rad.cos(), c.y + r * rad.sin()));
                                }
                            }
                        }
                    }
                    from = to;
                }
                b
            }
        }
    }

    /// Polyline approximation, closed (last point equals the first). Arcs and circles are cut
    /// into steps of at most `max_step_deg` degrees.
    pub fn flatten(&self, max_step_deg: f64) -> Vec<Point> {
        let step = if max_step_deg > 0.0 {
            max_step_deg
        } else {
            5.0
        };
        match self {
            Contour::Circle { center, radius } => {
                let n = (360.0 / step).ceil().max(3.0) as usize;
                (0..=n)
                    .map(|i| {
                        let a = (i as f64 / n as f64 * 360.0).to_radians();
                        Point::new(center.x + radius * a.cos(), center.y + radius * a.sin())
                    })
                    .collect()
            }
            Contour::Path { start, segments } => {
                let mut pts = vec![*start];
                let mut from = *start;
                for seg in segments {
                    let to = seg.end();
                    if let Segment::Arc { sweep_deg, .. } = *seg {
                        if let Some((c, r)) = arc_center(from, to, sweep_deg) {
                            let a0 = (from.y - c.y).atan2(from.x - c.x);
                            let n = (sweep_deg.abs() / step).ceil().max(1.0) as usize;
                            for i in 1..n {
                                let a = a0 + (sweep_deg * i as f64 / n as f64).to_radians();
                                pts.push(Point::new(c.x + r * a.cos(), c.y + r * a.sin()));
                            }
                        }
                    }
                    pts.push(to);
                    from = to;
                }
                pts
            }
        }
    }
}

fn number(v: &Value, what: &str) -> Result<f64, PathError> {
    v.as_f64()
        .ok_or_else(|| malformed(format!("{what}: expected a number, found {v}")))
}

fn numbers<const N: usize>(items: &[Value], what: &str) -> Result<[f64; N], PathError> {
    if items.len() < N {
        return Err(malformed(format!(
            "{what}: needs {N} numbers, found {}",
            items.len()
        )));
    }
    let mut out = [0.0; N];
    for (slot, v) in out.iter_mut().zip(items) {
        *slot = number(v, what)?;
    }
    Ok(out)
}

fn rectangle(items: &[Value]) -> Result<Contour, PathError> {
    let [x, y, w, h, rot, radius] = numbers::<6>(items, "R")?;
    if rot.abs() > 1e-9 {
        return Err(PathError::Unsupported(format!(
            "rotated rectangle ({rot} deg): pivot not documented"
        )));
    }
    let r = radius.max(0.0).min(w.abs() / 2.0).min(h.abs() / 2.0);
    let (x0, x1, y0, y1) = (x, x + w, y - h, y);
    let mut segments = Vec::new();
    let mut edge = |to: Point, corner: Point| {
        segments.push(Segment::Line { to });
        if r > 0.0 {
            segments.push(Segment::Arc {
                to: corner,
                sweep_deg: 90.0,
            });
        }
    };
    // Counter-clockwise from the bottom edge.
    edge(Point::new(x1 - r, y0), Point::new(x1, y0 + r));
    edge(Point::new(x1, y1 - r), Point::new(x1 - r, y1));
    edge(Point::new(x0 + r, y1), Point::new(x0, y1 - r));
    edge(Point::new(x0, y0 + r), Point::new(x0 + r, y0));
    Ok(Contour::Path {
        start: Point::new(x0 + r, y0),
        segments,
    })
}

fn instructions(items: &[Value]) -> Result<Contour, PathError> {
    let [x0, y0] = numbers::<2>(items, "start point")?;
    let start = Point::new(x0, y0);
    let mut segments = Vec::new();
    let mut rest = &items[2..];
    while let Some((head, tail)) = rest.split_first() {
        let cmd = head
            .as_str()
            .ok_or_else(|| malformed(format!("expected an instruction, found {head}")))?;
        let args_len = tail.iter().position(Value::is_string).unwrap_or(tail.len());
        let (args, next) = tail.split_at(args_len);
        match cmd {
            "L" => {
                if args.is_empty() || args.len() % 2 != 0 {
                    return Err(malformed("L: needs x, y pairs"));
                }
                for pair in args.chunks(2) {
                    let [x, y] = numbers::<2>(pair, "L")?;
                    segments.push(Segment::Line {
                        to: Point::new(x, y),
                    });
                }
            }
            "ARC" | "CARC" => {
                if args.is_empty() || args.len() % 3 != 0 {
                    return Err(malformed(format!("{cmd}: needs angle, x, y")));
                }
                for triple in args.chunks(3) {
                    let [sweep_deg, x, y] = numbers::<3>(triple, cmd)?;
                    segments.push(Segment::Arc {
                        to: Point::new(x, y),
                        sweep_deg,
                    });
                }
            }
            "C" => return Err(PathError::Unsupported("cubic Bezier `C`".into())),
            other => return Err(malformed(format!("unknown instruction `{other}`"))),
        }
        rest = next;
    }
    if segments.is_empty() {
        return Err(malformed("path has no segments"));
    }
    let last = segments.last().map(Segment::end).unwrap_or(start);
    if (last.x - start.x).abs() > 1e-9 || (last.y - start.y).abs() > 1e-9 {
        segments.push(Segment::Line { to: start });
    }
    Ok(Contour::Path { start, segments })
}

/// Parses a single polygon (instruction, `R` or `CIRCLE` form).
pub fn parse_single(value: &Value) -> Result<Contour, PathError> {
    let items = value
        .as_array()
        .ok_or_else(|| malformed("path is not an array"))?;
    match items.first().and_then(Value::as_str) {
        Some("R") => rectangle(&items[1..]),
        Some("CIRCLE") => {
            let [cx, cy, radius] = numbers::<3>(&items[1..], "CIRCLE")?;
            Ok(Contour::Circle {
                center: Point::new(cx, cy),
                radius,
            })
        }
        Some(other) => Err(malformed(format!("path starts with `{other}`"))),
        None if items.is_empty() => Err(malformed("empty path")),
        None => instructions(items),
    }
}

/// Parses a complex polygon: outer contour first, then holes. Any bad contour fails the whole
/// polygon so callers can warn once per record.
pub fn parse_complex(value: &Value) -> Result<Vec<Contour>, PathError> {
    let items = value
        .as_array()
        .ok_or_else(|| malformed("complex polygon is not an array"))?;
    if items.is_empty() {
        return Err(malformed("complex polygon is empty"));
    }
    items.iter().map(parse_single).collect()
}
