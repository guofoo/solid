//! The geometry payloads added in file version 3.
use super::number;
use crate::{
    document::{valid_angle, valid_height},
    Kind, Sketch,
};
use makepad_strict_json::Value;
use solid_engine::{Outline, Plane, Segment, P2};
use std::collections::HashSet;
use std::fmt::Write;

pub(super) fn write_sketch(out: &mut String, sketch: &Sketch) {
    let plane = match sketch.plane {
        Plane::Xy => "xy",
        Plane::Xz => "xz",
        Plane::Yz => "yz",
    };
    let _ = write!(out, r#"      "sketch": {{"plane": "{plane}", "outlines": ["#);
    for (index, (id, outline)) in sketch.outlines.iter().enumerate() {
        if index != 0 {
            out.push_str(", ");
        }
        let _ = write!(out, r#"{{"id": {id}, "#);
        match outline {
            Outline::Rect { center, size } => {
                let _ = write!(out, r#""type": "rect", "center": {center:?}, "size": {size:?}"#);
            }
            Outline::Circle { center, radius } => {
                let _ = write!(out, r#""type": "circle", "center": {center:?}, "radius": {radius:?}"#);
            }
            Outline::Path { start, segments } => {
                let _ = write!(out, r#""type": "path", "start": {start:?}, "segments": ["#);
                for (i, segment) in segments.iter().enumerate() {
                    if i != 0 {
                        out.push_str(", ");
                    }
                    match segment {
                        Segment::Line { to } => {
                            let _ = write!(out, r#"{{"type": "line", "to": {to:?}}}"#);
                        }
                        Segment::Arc { through, to } => {
                            let _ = write!(out, r#"{{"type": "arc", "through": {through:?}, "to": {to:?}}}"#);
                        }
                    }
                }
                out.push(']');
            }
        }
        out.push('}');
    }
    out.push_str("]},\n");
}

pub(super) fn read_sketch(entry: &Value) -> Result<Kind, String> {
    let plane = match entry.get("plane").and_then(Value::as_str) {
        Some("xy") => Plane::Xy,
        Some("xz") => Plane::Xz,
        Some("yz") => Plane::Yz,
        _ => return Err("needs a sketch plane of xy, xz or yz".into()),
    };
    let entries = entry.get("outlines").and_then(Value::as_arr).ok_or("needs a list of sketch outlines")?;
    let mut outlines = Vec::with_capacity(entries.len());
    let mut ids = HashSet::new();
    for entry in entries {
        let id = entry.get("id").and_then(Value::as_u64).ok_or("needs a whole number for the outline id")?;
        if !ids.insert(id) {
            return Err(format!("uses outline id {id} twice"));
        }
        let outline = read_outline(entry)?;
        outline.validate().map_err(|e| format!("has an invalid outline {id}: {e}"))?;
        outlines.push((id, outline));
    }
    Ok(Kind::Sketch(Sketch { plane, outlines }))
}

fn point(entry: &Value, key: &str) -> Result<P2, String> {
    if let Some([a, b]) = entry.get(key).and_then(Value::as_arr) {
        if let (Some(a), Some(b)) = (number(a), number(b)) {
            return Ok([a, b]);
        }
    }
    Err(format!("needs two numbers for \"{key}\""))
}

fn read_outline(entry: &Value) -> Result<Outline, String> {
    Ok(match entry.get("type").and_then(Value::as_str) {
        Some("rect") => Outline::Rect { center: point(entry, "center")?, size: point(entry, "size")? },
        Some("circle") => Outline::Circle {
            center: point(entry, "center")?,
            radius: entry.get("radius").and_then(number).ok_or("needs a circle radius")?,
        },
        Some("path") => {
            let start = point(entry, "start")?;
            let entries = entry.get("segments").and_then(Value::as_arr).ok_or("needs a list of path segments")?;
            let mut segments = Vec::with_capacity(entries.len());
            for seg in entries {
                let to = point(seg, "to")?;
                segments.push(match seg.get("type").and_then(Value::as_str) {
                    Some("line") => Segment::Line { to },
                    Some("arc") => Segment::Arc { through: point(seg, "through")?, to },
                    _ => return Err("has an unknown path segment type".into()),
                });
            }
            Outline::Path { start, segments }
        }
        _ => return Err("has an unknown outline type".into()),
    })
}

pub(super) fn read_feature(tag: &str, entry: &Value) -> Result<Kind, String> {
    let sketch = entry.get("sketch").and_then(Value::as_u64).ok_or("needs a whole number for its sketch id")?;
    if tag == "extrude" {
        let height = entry
            .get("height")
            .and_then(number)
            .filter(|h| valid_height(*h))
            .ok_or("needs a finite, nonzero extrusion height")?;
        let both = entry
            .get("both")
            .and_then(Value::as_bool)
            .ok_or("needs true or false for the extrusion's \"both\" field")?;
        Ok(Kind::Extrude { sketch, height, both })
    } else {
        let angle = entry
            .get("angle")
            .and_then(number)
            .filter(|a| valid_angle(*a))
            .ok_or("needs a revolve angle greater than zero and at most 360 degrees")?;
        Ok(Kind::Revolve { sketch, angle })
    }
}
