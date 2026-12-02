//! Geometry payloads introduced in version 4.
use super::{number, numbers};
use crate::{FacePick, Kind};
use makepad_strict_json::Value;

fn pick_text(p: FacePick) -> String {
    format!(r#"{{"point": {:?}, "normal": {:?}}}"#, p.point, p.normal)
}

pub(super) fn write(out: &mut String, kind: &Kind) {
    let (tag, fields) = match kind {
        Kind::Fillet { source, radius, edges } => {
            ("fillet", format!(r#""source": {source}, "radius": {radius:?}, "edges": {edges:?}"#))
        }
        Kind::Chamfer { source, size, edges } => {
            ("chamfer", format!(r#""source": {source}, "size": {size:?}, "edges": {edges:?}"#))
        }
        Kind::Shell { source, thickness, open } => (
            "shell",
            format!(
                r#""source": {source}, "thickness": {thickness:?}, "open": {}"#,
                match open.as_slice() {
                    [] => "null".into(),
                    [one] => pick_text(*one),
                    many => format!("[{}]", many.iter().copied().map(pick_text).collect::<Vec<_>>().join(", ")),
                }
            ),
        ),
        Kind::Hole { source, diameter, depth, at } => (
            "hole",
            format!(
                r#""source": {source}, "diameter": {diameter:?}, "depth": {}, "at": {}"#,
                depth.map_or_else(|| "null".into(), |d| format!("{d:?}")),
                pick_text(*at)
            ),
        ),
        _ => unreachable!("only modifier payloads"),
    };
    out.push_str(&format!("      \"{tag}\": {{{fields}}},\n"));
}

pub(super) fn read(tag: &str, v: &Value, version: u64) -> Result<Kind, String> {
    let source =
        v.get("source").and_then(Value::as_u64).ok_or_else(|| format!("needs a source body id for its {tag}"))?;
    let field = |k: &str| v.get(k).ok_or_else(|| format!("has a {tag} without a {k}"));
    let size = |k: &str| number(field(k)?).ok_or_else(|| format!("needs a number for {k}"));
    let edges = || {
        field("edges")?
            .as_arr()
            .ok_or("needs a list of edge points".to_string())?
            .iter()
            .map(|e| numbers(e).ok_or("needs three numbers per edge point".to_string()))
            .collect::<Result<Vec<_>, _>>()
    };
    let pick = |v: &Value| {
        Ok::<_, String>(FacePick {
            point: v.get("point").and_then(numbers).ok_or("needs three numbers for the picked point")?,
            normal: v.get("normal").and_then(numbers).ok_or("needs three numbers for the picked normal")?,
        })
    };
    let kind = match tag {
        "fillet" => Kind::Fillet { source, radius: size("radius")?, edges: edges()? },
        "chamfer" => Kind::Chamfer { source, size: size("size")?, edges: edges()? },
        "shell" => Kind::Shell {
            source,
            thickness: size("thickness")?,
            open: match field("open")? {
                Value::Null => vec![],
                Value::Arr(_) if version < super::MULTI_SHELL_SINCE => return Err(format!("needs file version {} for multiple shell openings", super::MULTI_SHELL_SINCE)),
                Value::Arr(list) if list.len() >= 2 => list.iter().map(pick).collect::<Result<_, _>>()?,
                Value::Arr(_) => return Err("needs at least two faces in its shell opening list".into()),
                v => vec![pick(v)?],
            },
        },
        "hole" => Kind::Hole {
            source,
            diameter: size("diameter")?,
            depth: match field("depth")? {
                Value::Null => None,
                _ => Some(size("depth")?),
            },
            at: pick(field("at")?)?,
        },
        _ => unreachable!("only modifier payloads"),
    };
    if !kind.valid_modifier() {
        return Err(format!("has invalid {tag} dimensions or pick coordinates. Sizes must be positive and the face normal must have a direction"));
    }
    Ok(kind)
}
