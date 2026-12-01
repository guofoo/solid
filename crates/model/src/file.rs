//! Documents as files: human-readable, versioned JSON.
//!
//! ```json
//! {
//!   "format": "solid-document",
//!   "version": 8,
//!   "units": "mm",
//!   "next_id": 2,
//!   "items": [
//!     {
//!       "id": 1,
//!       "name": "Box 1",
//!       "shape": {"type": "box", "width": 40.0, "height": 20.0, "depth": 30.0},
//!       "position": [0.0, 10.0, 0.0],
//!       "rotation": [0.0, 0.0, 0.0],
//!       "color": [138, 160, 186],
//!       "visible": true
//!     }
//!   ]
//! }
//! ```
//!
//! A combination stores `"combine": {"mode": "cut", "inputs": [1, 2]}` in place of `"shape"`.
//! Version 1 contains primitives, version 2 also supports combinations, and version 3 adds
//! `sketch`, `extrude` and `revolve` geometry payloads. Version 4 adds the four finishing
//! features. Each stores its source body and body-local picks, with suppression on the item.
//! Version 5 stores solved points, curves, constraints and ordered loops in each sketch.
//! Version 6 adds patterns and mirrors, with parameters in the feature's frame.
//! Version 7 adds an optional sketch-local axis to a revolve. A drawn path can also retain
//! its exact through clicks and its explicitly drawn closing line. Version 8 measures a shared
//! corner angle between outgoing rays. Earlier directed angle values are converted on read.
//!
//! `next_id` is the id the next new item gets, so that the id of an item deleted before a save is
//! not handed out again after opening. Written by hand (so it is laid out for reading), read with
//! `makepad-strict-json`. Numbers are written in their shortest form that reads back as the same `f64`.

mod sketch;
mod finish;
mod patterns;

use crate::document::{CombineMode, Document, Item, ItemId, Kind};
use crate::shape::{Shape, ShapeKind};
use makepad_strict_json::Value;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::Path;

const FORMAT: &str = "solid-document";
/// The newest file version this code writes and reads.
const VERSION: u64 = 8;
const UNITS: &str = "mm";

impl Document {
    /// The document as the text of a file.
    pub fn to_json(&self) -> String {
        let mut out = format!("{{\n  \"format\": {},\n  \"version\": {VERSION},\n  \"units\": {},\n  \"next_id\": {},\n", quoted(FORMAT), quoted(UNITS), self.next_id());
        if self.next_outline_id > Self::largest_outline_id(&self.items).saturating_add(1) {
            let _ = writeln!(out, "  \"next_outline_id\": {},", self.next_outline_id);
        }
        out.push_str("  \"items\": [");
        for (i, item) in self.items.iter().enumerate() {
            out.push_str(if i == 0 { "\n    {\n" } else { ",\n    {\n" });
            let _ = writeln!(out, "      \"id\": {},", item.id);
            let _ = writeln!(out, "      \"name\": {},", quoted(&item.name));
            match &item.kind {
                Kind::Sketch(s) => sketch::write_sketch(&mut out, s, self.sketch_next_ids(item.id, s)),
                Kind::Extrude { sketch, height, both } => {
                    let _ = writeln!(out, r#"      "extrude": {{"sketch": {sketch}, "height": {height:?}, "both": {both}}},"#);
                }
                Kind::Revolve { sketch, angle, axis } => {
                    let axis = axis.map(|id| format!(r#", "axis": {id}"#)).unwrap_or_default();
                    let _ = writeln!(out, r#"      "revolve": {{"sketch": {sketch}, "angle": {angle:?}{axis}}},"#);
                }
                Kind::Fillet { .. } | Kind::Chamfer { .. } | Kind::Shell { .. } | Kind::Hole { .. } => {
                    finish::write(&mut out, &item.kind)
                }
                Kind::Pattern { .. } | Kind::Mirror { .. } => patterns::write(&mut out, &item.kind),
                Kind::Shape(shape) => {
                    let (_, tag, params) = shape.kind().describe();
                    let _ = write!(out, "      \"shape\": {{\"type\": {}", quoted(tag));
                    for ((_, key), value) in params.iter().zip(shape.values()) {
                        let _ = write!(out, ", {}: {value:?}", quoted(key));
                    }
                    out.push_str("},\n");
                }
                Kind::Combine { mode, inputs } => {
                    let _ = writeln!(
                        out,
                        "      \"combine\": {{\"mode\": {}, \"inputs\": {inputs:?}}},",
                        quoted(mode.describe().1)
                    );
                }
            }
            if item.kind.is_modifier() {
                let _ = writeln!(out, "      \"suppressed\": {},", item.suppressed);
            }
            let _ = writeln!(out, "      \"position\": {:?},", item.position);
            let _ = writeln!(out, "      \"rotation\": {:?},", item.rotation);
            let _ = writeln!(out, "      \"color\": {:?},", item.color);
            let _ = write!(out, "      \"visible\": {}\n    }}", item.visible);
        }
        out.push_str(if self.items.is_empty() { "]\n}\n" } else { "\n  ]\n}\n" });
        out
    }

    /// The document in the text of a file. Geometry adjusted on open is reported by `open_notes` and marked modified. The error
    /// is a sentence for the person who tried to open the file.
    pub fn from_json(text: &str) -> Result<Document, String> {
        read(text.as_bytes())
    }

    /// Writes the document to `path` (to a temporary file beside it, then renamed over it, so a
    /// failure never leaves half a file) and clears [`Document::is_modified`].
    pub fn save(&mut self, path: &Path) -> Result<(), String> {
        let failed = |why: String| format!("Could not save \"{}\". {why}", path.display());
        let name = path.file_name().ok_or_else(|| failed("That is not the name of a file.".into()))?;
        let mut temporary_name = std::ffi::OsString::from(".");
        temporary_name.push(name);
        temporary_name.push(format!(".{}.saving", std::process::id()));
        let temporary = path.with_file_name(temporary_name);
        let written = std::fs::File::create(&temporary)
            .and_then(|mut file| {
                file.write_all(self.to_json().as_bytes())?;
                file.sync_all()
            })
            .and_then(|()| std::fs::rename(&temporary, path));
        if let Err(error) = written {
            let _ = std::fs::remove_file(&temporary);
            return Err(failed(sentence(&error.to_string())));
        }
        self.mark_saved();
        Ok(())
    }

    /// Reads the document saved at `path`. Geometry adjusted on open is reported by `open_notes` and marked modified.
    pub fn open(path: &Path) -> Result<Document, String> {
        let failed = |why: String| format!("Could not open \"{}\". {why}", path.display());
        let bytes = std::fs::read(path).map_err(|error| failed(sentence(&error.to_string())))?;
        read(&bytes).map_err(failed)
    }
}

/// `text` as a JSON string.
fn quoted(text: &str) -> String {
    makepad_strict_json::s(text).to_json()
}

/// An operating system message as a sentence: "No such file or directory (os error 2)."
fn sentence(message: &str) -> String {
    let mut letters = message.chars();
    match letters.next() {
        Some(first) => format!("{}{}.", first.to_uppercase(), letters.as_str()),
        None => "The reason is not known.".to_string(),
    }
}

fn read(bytes: &[u8]) -> Result<Document, String> {
    // Some editors put a byte order mark in front of the text: it is not part of the document.
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    // A number in a path segment's "through" point is nine levels below the document.
    let root = makepad_strict_json::parse_depth(bytes, 9).map_err(|problem| format!("This is not a Solid document: its text is damaged or is not JSON ({problem})."))?;
    if root.get("format").and_then(Value::as_str) != Some(FORMAT) {
        return Err("This is not a Solid document.".to_string());
    }
    let version = match root.get("version").and_then(Value::as_u64) {
        Some(version) if version > VERSION => return Err(format!("This document was saved by a newer version of Solid (file version {version}; this version of Solid reads up to version {VERSION}). Update Solid to open it.")),
        Some(version) if version >= 1 => version,
        _ => return Err(damaged("it does not say which file version it is")),
    };
    match root.get("units") {
        None => {}
        Some(units) if units.as_str() == Some(UNITS) => {}
        Some(units) => return Err(format!("This document is measured in {}, and this version of Solid only reads millimetres (\"{UNITS}\").", units.to_json())),
    }
    // Files without it (written by hand) continue above the largest id they hold.
    let next_id = match root.get("next_id") {
        None => 1,
        Some(next_id) => next_id.as_u64().ok_or_else(|| damaged("its \"next_id\" is not a whole number, zero or more"))?,
    };
    let entries = root.get("items").and_then(Value::as_arr).ok_or_else(|| damaged("its list of items is missing"))?;
    let mut items = Vec::with_capacity(entries.len());
    let mut indices = HashMap::new();
    let mut sketch_ids = HashMap::new();
    let mut open_notes = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        let item = read_item(entry, version, &mut open_notes).map_err(|problem| damaged(&format!("item {} {problem}", index + 1)))?;
        if indices.insert(item.id, index).is_some() {
            return Err(damaged(&format!("two items have the id {}", item.id)));
        }
        if let Kind::Sketch(s) = &item.kind {
            if version >= 5 {
                let next = sketch::next_ids(entry.get("sketch").unwrap(), s)
                    .map_err(|e| damaged(&format!("item {} {e}", index + 1)))?;
                sketch_ids.insert(item.id, next);
            }
        }
        items.push(item);
    }
    validate_inputs(&items, &indices)?;
    let mut doc = Document::with_items(items, next_id);
    doc.sketch_ids = sketch_ids;
    doc.open_notes = open_notes;
    if let Some(v) = root.get("next_outline_id").filter(|_| version >= 5) {
        doc.next_outline_id = doc.next_outline_id.max(v.as_u64().ok_or_else(|| damaged("invalid next outline id"))?);
    }
    Ok(doc)
}

fn validate_inputs(items: &[Item], indices: &HashMap<ItemId, usize>) -> Result<(), String> {
    let mut parents = HashMap::new();
    for item in items {
        let id = item.id;
        let inputs = item.input_ids();
        let combination = matches!(item.kind, Kind::Combine { .. });
        let modifier = match &item.kind {
            Kind::Pattern { .. } => Some("pattern"),
            Kind::Mirror { .. } => Some("mirror"),
            kind if kind.is_modifier() => Some("modifier"),
            _ => None,
        };
        if combination && inputs.len() < 2 {
            return Err(damaged(&format!("combination {id} needs at least two inputs")));
        }
        for &input in inputs {
            let Some(&index) = indices.get(&input) else {
                let (label, field) = if combination { ("combination", "input") }
                    else if let Some(label) = modifier { (label, "source") }
                    else { ("feature", "sketch") };
                return Err(damaged(&format!("{label} {id}'s {field} {input} does not exist")));
            };
            let child = &items[index];
            if combination && !child.is_body() {
                return Err(damaged(&format!("combination {id}'s input {input} must be a body")));
            }
            if let Some(label) = modifier {
                if !child.is_body() {
                    return Err(damaged(&format!(
                        "{label} {id} needs a body as its source, but {input} is a sketch"
                    )));
                }
            }
            if !combination && modifier.is_none() {
                let Kind::Sketch(s) = &child.kind else {
                    return Err(damaged(&format!("feature {id}'s input {input} is not a sketch")));
                };
                if let Kind::Revolve { axis, .. } = item.kind {
                    s.check_axis(&s.profile(), axis).map_err(|e| damaged(&format!("revolve {id}: {e}")))?;
                }
            }
            match parents.insert(input, id) {
                Some(parent) if parent == id => {
                    return Err(damaged(&format!("combination {id} lists input {input} more than once")));
                }
                Some(parent) if modifier.is_some() || items[indices[&parent]].kind.is_modifier() => {
                    return Err(damaged(&format!(
                        "body {input} is used by more than one feature ({parent} and {id})"
                    )));
                }
                Some(parent) if !combination => {
                    return Err(damaged(&format!("sketch {input} is used by more than one feature ({parent} and {id})")));
                }
                Some(parent) => {
                    return Err(damaged(&format!("item {input} is used by more than one combination ({parent} and {id})")));
                }
                None => {}
            }
        }
    }

    // With at most one parent per item, every acyclic item is reachable from a root.
    let mut pending: Vec<_> = items.iter().filter(|item| !parents.contains_key(&item.id)).collect();
    let mut visited = 0;
    while let Some(item) = pending.pop() {
        visited += 1;
        pending.extend(item.input_ids().iter().map(|id| &items[indices[id]]));
    }
    if visited != items.len() {
        return Err(damaged("the feature inputs form a cycle"));
    }
    Ok(())
}

fn damaged(problem: &str) -> String {
    format!("This Solid document is damaged: {problem}.")
}

/// One item of the file; the error finishes the sentence "item 3 ...".
fn read_item(entry: &Value, version: u64, open_notes: &mut Vec<String>) -> Result<Item, String> {
    let field = |key: &str| entry.get(key).ok_or_else(|| format!("has no \"{key}\""));
    let id = field("id")?.as_u64().ok_or("has an \"id\" that is not a whole number, zero or more")?;
    let name = field("name")?.as_str().ok_or("has a \"name\" that is not text")?.to_string();
    let kind = if version == 1 {
        Kind::Shape(read_shape(field("shape")?)?)
    } else {
        const TAGS: &[(&str, u64)] = &[
            ("shape", 1), ("combine", 2), ("sketch", 3), ("extrude", 3), ("revolve", 3),
            ("fillet", 4), ("chamfer", 4), ("shell", 4), ("hole", 4),
            ("pattern", 6), ("mirror", 6),
        ];
        let mut found = TAGS.iter()
            .filter(|&&(_, since)| since <= version)
            .filter_map(|&(tag, _)| entry.get(tag).map(|value| (tag, value)));
        let (tag, value) = found.next().ok_or("has no geometry")?;
        if let Some((other, _)) = found.next() {
            return Err(format!("has both a \"{tag}\" and a \"{other}\""));
        }
        match tag {
            "shape" => Kind::Shape(read_shape(value)?),
            "combine" => read_combine(value)?,
            "sketch" => {
                let (kind, adjusted) = sketch::read_sketch(value, version)?;
                if adjusted {
                    open_notes.push(format!("{name} was adjusted to meet its dimensions"));
                }
                kind
            }
            "extrude" | "revolve" => sketch::read_feature(tag, value, version)?,
            "pattern" | "mirror" => patterns::read(tag, value)?,
            _ => finish::read(tag, value)?,
        }
    };
    let position = numbers(field("position")?).ok_or("has a \"position\" that is not three numbers")?;
    let rotation = numbers(field("rotation")?).ok_or("has a \"rotation\" that is not three numbers")?;
    let color = numbers(field("color")?).filter(|c| c.iter().all(|v| v.fract() == 0.0 && (0.0..=255.0).contains(v))).ok_or("has a \"color\" that is not three whole numbers from 0 to 255")?;
    let visible = field("visible")?.as_bool().ok_or("has a \"visible\" that is not true or false")?;
    let suppressed = if kind.is_modifier() {
        entry
            .get("suppressed")
            .map(|v| v.as_bool().ok_or("needs true or false for suppression"))
            .transpose()?
            .unwrap_or(false)
    } else {
        false
    };
    Ok(Item { id, name, kind, position, rotation, color: color.map(|v| v as u8), visible, suppressed })
}

fn read_combine(entry: &Value) -> Result<Kind, String> {
    let tag = entry.get("mode")
        .and_then(Value::as_str)
        .ok_or("has a combination without a \"mode\"")?;
    let mode = [CombineMode::Union, CombineMode::Cut, CombineMode::Intersect]
        .into_iter()
        .find(|mode| mode.describe().1 == tag)
        .ok_or_else(|| format!("has an unknown combination mode (\"{tag}\")"))?;
    let inputs = entry.get("inputs")
        .and_then(Value::as_arr)
        .ok_or("has a combination without a list of inputs")?
        .iter()
        .map(|input| input.as_u64().ok_or("has a combination input that is not a whole number, zero or more"))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Kind::Combine { mode, inputs })
}

fn read_shape(entry: &Value) -> Result<Shape, String> {
    let tag = entry.get("type").and_then(Value::as_str).ok_or("has a shape without a \"type\"")?;
    let kind = ShapeKind::ALL.into_iter().find(|kind| kind.describe().1 == tag).ok_or_else(|| format!("has a shape of a type this version of Solid does not know (\"{tag}\")"))?;
    let values = kind.describe().2.iter().map(|(_, key)| entry.get(key).and_then(number).ok_or_else(|| format!("is a {tag} without a number for \"{key}\""))).collect::<Result<Vec<f64>, String>>()?;
    Shape::from_values(kind, &values).filter(Shape::is_valid).ok_or_else(|| format!("is a {tag} with sizes that do not make a solid"))
}

/// A JSON number, written with or without a fraction.
fn number(value: &Value) -> Option<f64> {
    match value {
        Value::F64(f) => Some(*f),
        Value::Int(i) => Some(*i as f64),
        _ => None,
    }
}

fn numbers(value: &Value) -> Option<[f64; 3]> {
    match value.as_arr()? {
        [x, y, z] => Some([number(x)?, number(y)?, number(z)?]),
        _ => None,
    }
}
