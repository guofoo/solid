//! Documents as files: human-readable, versioned JSON.
//!
//! ```json
//! {
//!   "format": "solid-document",
//!   "version": 1,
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
//! `next_id` is the id the next new item gets, so that the id of an item deleted before a save is
//! not handed out again after opening. Written by hand (so it is laid out for reading), read with
//! `makepad-strict-json`. Numbers are written in their shortest form that reads back as the same `f64`.

use crate::document::{Document, Item};
use crate::shape::{Shape, ShapeKind};
use makepad_strict_json::Value;
use std::collections::HashSet;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::Path;

const FORMAT: &str = "solid-document";
/// The newest file version this code writes and reads.
const VERSION: u64 = 1;
const UNITS: &str = "mm";

impl Document {
    /// The document as the text of a file.
    pub fn to_json(&self) -> String {
        let mut out = format!("{{\n  \"format\": {},\n  \"version\": {VERSION},\n  \"units\": {},\n  \"next_id\": {},\n  \"items\": [", quoted(FORMAT), quoted(UNITS), self.next_id());
        for (i, item) in self.items.iter().enumerate() {
            let (_, tag, params) = item.shape.kind().describe();
            out.push_str(if i == 0 { "\n    {\n" } else { ",\n    {\n" });
            let _ = writeln!(out, "      \"id\": {},", item.id);
            let _ = writeln!(out, "      \"name\": {},", quoted(&item.name));
            let _ = write!(out, "      \"shape\": {{\"type\": {}", quoted(tag));
            for ((_, key), value) in params.iter().zip(item.shape.values()) {
                let _ = write!(out, ", {}: {value:?}", quoted(key));
            }
            out.push_str("},\n");
            let _ = writeln!(out, "      \"position\": {:?},", item.position);
            let _ = writeln!(out, "      \"rotation\": {:?},", item.rotation);
            let _ = writeln!(out, "      \"color\": {:?},", item.color);
            let _ = write!(out, "      \"visible\": {}\n    }}", item.visible);
        }
        out.push_str(if self.items.is_empty() { "]\n}\n" } else { "\n  ]\n}\n" });
        out
    }

    /// The document in the text of a file. It has no undo history and is not modified. The error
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

    /// Reads the document saved at `path`. It has no undo history and is not modified.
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
    let root = makepad_strict_json::parse(bytes).map_err(|problem| format!("This is not a Solid document: its text is damaged or is not JSON ({problem})."))?;
    if root.get("format").and_then(Value::as_str) != Some(FORMAT) {
        return Err("This is not a Solid document.".to_string());
    }
    match root.get("version").and_then(Value::as_u64) {
        Some(version) if version > VERSION => return Err(format!("This document was saved by a newer version of Solid (file version {version}; this version of Solid reads up to version {VERSION}). Update Solid to open it.")),
        Some(version) if version >= 1 => {}
        _ => return Err(damaged("it does not say which file version it is")),
    }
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
    let mut ids = HashSet::new();
    for (index, entry) in entries.iter().enumerate() {
        let item = read_item(entry).map_err(|problem| damaged(&format!("item {} {problem}", index + 1)))?;
        if !ids.insert(item.id) {
            return Err(damaged(&format!("two items have the id {}", item.id)));
        }
        items.push(item);
    }
    Ok(Document::with_items(items, next_id))
}

fn damaged(problem: &str) -> String {
    format!("This Solid document is damaged: {problem}.")
}

/// One item of the file; the error finishes the sentence "item 3 ...".
fn read_item(entry: &Value) -> Result<Item, String> {
    let field = |key: &str| entry.get(key).ok_or_else(|| format!("has no \"{key}\""));
    let id = field("id")?.as_u64().ok_or("has an \"id\" that is not a whole number, zero or more")?;
    let name = field("name")?.as_str().ok_or("has a \"name\" that is not text")?.to_string();
    let shape = read_shape(field("shape")?)?;
    let position = numbers(field("position")?).ok_or("has a \"position\" that is not three numbers")?;
    let rotation = numbers(field("rotation")?).ok_or("has a \"rotation\" that is not three numbers")?;
    let color = numbers(field("color")?).filter(|c| c.iter().all(|v| v.fract() == 0.0 && (0.0..=255.0).contains(v))).ok_or("has a \"color\" that is not three whole numbers from 0 to 255")?;
    let visible = field("visible")?.as_bool().ok_or("has a \"visible\" that is not true or false")?;
    Ok(Item { id, name, shape, position, rotation, color: color.map(|v| v as u8), visible })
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
