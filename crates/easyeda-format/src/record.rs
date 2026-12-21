//! Record framing and append-only replay (SPEC sections 2 and 3).
//!
//! A source file is a log of `OUTER||INNER|` lines grouped into documents by `DOCHEAD` lines.
//! [`parse_documents`] replays the log: per document and per (`type`, `id`) key the line with the
//! larger `ticket` wins (on equal tickets the later line), empty payloads delete the atom, and
//! documents whose `DELETE_DOC` atom says `isDelete: true` are dropped.

use std::collections::HashMap;

use serde_json::{Map, Value};

use crate::{Error, Result};

/// JSON object payload of a record.
pub type Payload = Map<String, Value>;

/// One live atom after replay.
#[derive(Debug, Clone, PartialEq)]
pub struct Atom {
    /// The record `type`, e.g. `COMPONENT`.
    pub kind: String,
    /// The record `id` as an opaque string (empty when the line has none).
    pub id: String,
    pub ticket: i64,
    pub payload: Payload,
    /// 1-based line number of the winning line.
    pub line: usize,
}

/// One live document (PCB, FOOTPRINT, DEVICE, ...) after replay.
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    /// `docType` from the DOCHEAD payload.
    pub doc_type: String,
    /// `uuid` from the DOCHEAD payload.
    pub uuid: String,
    /// The whole DOCHEAD payload.
    pub head: Payload,
    /// 1-based line number of the DOCHEAD.
    pub line: usize,
    /// Live atoms ordered by ticket, then line.
    atoms: Vec<Atom>,
}

impl Document {
    /// Payload of the live atom with this type and id.
    pub fn get(&self, kind: &str, id: &str) -> Option<&Payload> {
        self.atoms
            .iter()
            .find(|a| a.kind == kind && a.id == id)
            .map(|a| &a.payload)
    }

    /// All live atoms of one type, in ticket order.
    pub fn records(&self, kind: &str) -> Vec<&Atom> {
        self.atoms.iter().filter(|a| a.kind == kind).collect()
    }

    /// All live atoms, in ticket order.
    pub fn atoms(&self) -> &[Atom] {
        &self.atoms
    }
}

/// Winning line for one key while replaying.
struct Slot {
    ticket: i64,
    line: usize,
    payload: Option<Payload>,
}

struct Builder {
    head: Payload,
    line: usize,
    slots: HashMap<(String, String), Slot>,
}

impl Builder {
    fn finish(self) -> Option<Document> {
        let deleted = self
            .slots
            .get(&("DELETE_DOC".to_string(), String::new()))
            .and_then(|s| s.payload.as_ref())
            .and_then(|p| p.get("isDelete"))
            .and_then(Value::as_bool)
            .unwrap_or(false);
        if deleted {
            return None;
        }
        let mut atoms: Vec<Atom> = self
            .slots
            .into_iter()
            .filter(|((kind, _), _)| kind != "DELETE_DOC")
            .filter_map(|((kind, id), slot)| {
                slot.payload.map(|payload| Atom {
                    kind,
                    id,
                    ticket: slot.ticket,
                    payload,
                    line: slot.line,
                })
            })
            .collect();
        atoms.sort_by_key(|a| (a.ticket, a.line));
        let text = |k: &str| {
            self.head
                .get(k)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string()
        };
        Some(Document {
            doc_type: text("docType"),
            uuid: text("uuid"),
            head: self.head,
            line: self.line,
            atoms,
        })
    }
}

fn framing(line: usize, reason: impl Into<String>) -> Error {
    Error::Framing {
        line,
        reason: reason.into(),
    }
}

/// One framed line split into its parts.
struct RawLine {
    kind: String,
    id: Option<String>,
    ticket: Option<i64>,
    payload: Option<Payload>,
}

fn split_line(text: &str, line: usize) -> Result<RawLine> {
    let (outer, inner) = text
        .split_once("||")
        .ok_or_else(|| framing(line, "missing `||` between header and payload"))?;
    let outer: Value = serde_json::from_str(outer)
        .map_err(|e| framing(line, format!("header is not JSON: {e}")))?;
    let outer = outer
        .as_object()
        .ok_or_else(|| framing(line, "header is not a JSON object"))?;
    let kind = outer
        .get("type")
        .and_then(Value::as_str)
        .ok_or_else(|| framing(line, "header has no string `type`"))?
        .to_string();
    let id = match outer.get("id") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) => Some(s.clone()),
        Some(other) => Some(other.to_string()),
    };
    let ticket = match outer.get("ticket") {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_i64()
                .ok_or_else(|| framing(line, format!("ticket {v} is not an integer")))?,
        ),
    };
    let inner = inner.strip_suffix('|').unwrap_or(inner).trim();
    let payload = if inner.is_empty() {
        None
    } else {
        match serde_json::from_str::<Value>(inner) {
            Ok(Value::Object(map)) => Some(map),
            Ok(Value::Null) => None,
            Ok(_) => return Err(framing(line, "payload is not a JSON object")),
            Err(e) => return Err(framing(line, format!("payload is not JSON: {e}"))),
        }
    };
    Ok(RawLine {
        kind,
        id,
        ticket,
        payload,
    })
}

/// Parses and replays one source file (`.epcb2`, `.esch2`, `.epan2`) into its live documents,
/// in file order. Deleted documents are left out.
pub fn parse_documents(text: &str) -> Result<Vec<Document>> {
    let mut done = Vec::new();
    let mut current: Option<Builder> = None;
    for (index, raw) in text.lines().enumerate() {
        let line = index + 1;
        let raw = raw.trim_end_matches('\r');
        if raw.trim().is_empty() {
            continue;
        }
        let rec = split_line(raw, line)?;
        if rec.kind == "DOCHEAD" {
            if let Some(doc) = current.take().and_then(Builder::finish) {
                done.push(doc);
            }
            current = Some(Builder {
                head: rec.payload.unwrap_or_default(),
                line,
                slots: HashMap::new(),
            });
            continue;
        }
        let builder = current
            .as_mut()
            .ok_or_else(|| framing(line, format!("`{}` record before any DOCHEAD", rec.kind)))?;
        let ticket = rec
            .ticket
            .ok_or_else(|| framing(line, format!("`{}` record has no ticket", rec.kind)))?;
        let key = (rec.kind, rec.id.unwrap_or_default());
        let replace = builder
            .slots
            .get(&key)
            .is_none_or(|old| ticket >= old.ticket);
        if replace {
            builder.slots.insert(
                key,
                Slot {
                    ticket,
                    line,
                    payload: rec.payload,
                },
            );
        }
    }
    if let Some(doc) = current.and_then(Builder::finish) {
        done.push(doc);
    }
    Ok(done)
}
