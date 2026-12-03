//! Geometry payloads introduced in version 4.
use super::{number, numbers};
use crate::{FacePick, Kind};
use solid_engine::DrillSide;
use super::Value;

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
        Kind::Hole { source, spec, diameter, depth, at, sketch, reversed, to_next, side, radial } => (
            "hole",
            format!(
                r#""source": {source}, "diameter": {diameter:?}, "depth": {}{}, {}{}"#,
                depth.map_or_else(|| "null".into(), |d| format!("{d:?}")),
                if *to_next { r#", "end": "next""# } else { "" },
                match sketch {
                    // The holes are where the sketch's points are; no coordinates are stored.
                    Some(sketch) => format!(r#""sketch": {sketch}{}{}"#,
                        if *reversed { r#", "reversed": true"# } else { "" },
                        match side {
                            // Version 33 (N-088): from the side of the part the plane is on.
                            DrillSide::SketchFacing => "",
                            DrillSide::PlaneSide(None) => r#", "from": "plane""#,
                            DrillSide::PlaneSide(Some(true)) => r#", "from": "front""#,
                            DrillSide::PlaneSide(Some(false)) => r#", "from": "back""#,
                        }),
                    None => match radial {
                        Some(place) => format!(r#""cylinder": {{"from_end": {:?}, "angle": {:?}, "upper": {}{}}}"#,
                            place.from_end, place.angle, place.upper, if place.exact_end { r#", "exact_end": true"# } else { "" }),
                        None => format!(r#""at": {}"#, pick_text(*at)),
                    },
                },
                write_spec(*spec)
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
                v if v.is_null() => vec![],
                Value::Arr(_) if version < super::MULTI_SHELL_SINCE => return Err(format!("needs file version {} for multiple shell openings", super::MULTI_SHELL_SINCE)),
                Value::Arr(list) if list.len() >= 2 => list.iter().map(pick).collect::<Result<_, _>>()?,
                Value::Arr(_) => return Err("needs at least two faces in its shell opening list".into()),
                v => vec![pick(v)?],
            },
        },
        "hole" => Kind::Hole {
            source,
            spec: read_spec(v, version)?,
            diameter: size("diameter")?,
            depth: match field("depth")? {
                v if v.is_null() => None,
                _ => Some(size("depth")?),
            },
            sketch: match v.get("sketch") {
                None => None,
                Some(_) if version < super::SKETCH_HOLES_SINCE => return Err(format!("needs file version {} for a hole at the points of a sketch", super::SKETCH_HOLES_SINCE)),
                Some(id) => Some(id.as_u64().ok_or("needs a sketch id for its hole positions")?),
            },
            to_next: match v.get("end") {
                None => false,
                Some(_) if version < super::HOLE_DIRECTION_SINCE => return Err(format!("needs file version {} for a hole Up to Next", super::HOLE_DIRECTION_SINCE)),
                Some(end) if end.as_str() == Some("next") => true,
                Some(_) => return Err("has a hole end that is not \"next\"".into()),
            },
            reversed: match v.get("reversed") {
                None => false,
                Some(_) if version < super::HOLE_DIRECTION_SINCE => return Err(format!("needs file version {} for a hole drilled from the other side", super::HOLE_DIRECTION_SINCE)),
                Some(value) if v.get("sketch").is_some() => value.as_bool().ok_or("needs true or false for the hole's direction")?,
                Some(_) => return Err("has a direction for a hole that is placed on a face".into()),
            },
            // A file before version 33 drills from the side the sketch faces (N-088).
            side: match v.get("from") {
                None => DrillSide::SketchFacing,
                Some(_) if version < super::PLANE_SIDE_SINCE => return Err(format!("needs file version {} for a hole drilled from the side its plane is on", super::PLANE_SIDE_SINCE)),
                Some(_) if v.get("sketch").is_none() => return Err("has a drilling side for a hole that is placed on a face".into()),
                Some(from) => match from.as_str() {
                    Some("plane") => DrillSide::PlaneSide(None),
                    Some("front") => DrillSide::PlaneSide(Some(true)),
                    Some("back") => DrillSide::PlaneSide(Some(false)),
                    _ => return Err("has a hole side that is not \"plane\", \"front\" or \"back\"".into()),
                },
            },
            radial: match v.get("cylinder") {
                None => None,
                Some(_) if version < super::CYLINDER_HOLE_SINCE => return Err(format!(
                    "needs file version {} for a Hole on a cylinder", super::CYLINDER_HOLE_SINCE)),
                Some(_) if v.get("sketch").is_some() || v.get("at").is_some() =>
                    return Err("has two placements for one Hole".into()),
                Some(c) => {
                    let location = solid_engine::CylinderLocation {
                        exact_end: match c.get("exact_end") {
                            None => false,
                            Some(_) if version < super::EXACT_CYLINDER_END_SINCE => return Err(format!("needs file version {} for the exact cylindrical end", super::EXACT_CYLINDER_END_SINCE)),
                            Some(v) => v.as_bool().ok_or("needs true or false for the exact cylindrical end")?,
                        },
                        from_end: c.get("from_end").and_then(number).ok_or("needs a number for From end")?,
                        angle: c.get("angle").and_then(number).ok_or("needs a number for Angle")?,
                        upper: c.get("upper").and_then(Value::as_bool).ok_or("needs the chosen end of the cylinder")?,
                    };
                    if !location.is_valid() || !(0. ..360.).contains(&location.angle) {
                        return Err("has invalid coordinates for a Hole on a cylinder".into());
                    }
                    Some(location)
                }
            },
            at: if v.get("cylinder").is_some() || v.get("sketch").is_some() && version >= super::SKETCH_HOLES_SINCE {
                crate::document::UNUSED_ENTRY
            } else { pick(field("at")?)? },
        },
        _ => unreachable!("only modifier payloads"),
    };
    if !kind.valid_modifier() {
        return Err(format!("has invalid {tag} dimensions or pick coordinates. Sizes must be positive and the face normal must have a direction"));
    }
    Ok(kind)
}

fn write_spec(spec: crate::HoleSpec) -> String {
    use crate::HoleShape;
    let mut fields = String::new();
    if let Some(size) = spec.size { fields.push_str(&format!(r#", "size": "{}""#, size.name)); }
    if spec.kind() != crate::HoleKind::Simple {
        fields.push_str(&format!(r#", "kind": "{}""#, spec.kind().label()));
    }
    match spec.shape {
        HoleShape::Straight => {}
        HoleShape::Counterbore { diameter, depth } => fields.push_str(&format!(r#", "bore_diameter": {diameter:?}, "bore_depth": {depth:?}"#)),
        HoleShape::Countersink { diameter, angle } => fields.push_str(&format!(r#", "sink_diameter": {diameter:?}, "angle": {angle:?}"#)),
    }
    fields
}

fn read_spec(v: &Value, version: u64) -> Result<crate::HoleSpec, String> {
    use crate::{HoleKind, HoleShape, HoleSpec, Metric};
    let kind = v.get("kind").map(|k| k.as_str().and_then(HoleKind::parse).ok_or("has an unknown hole kind")).transpose()?.unwrap_or(HoleKind::Simple);
    if kind != HoleKind::Simple && version < super::HOLES_AND_RIBS_SINCE { return Err("needs a newer document version for this hole kind".into()); }
    let size = v.get("size").map(|s| s.as_str().and_then(Metric::named).ok_or("has an unknown metric screw size")).transpose()?;
    let field = |key| v.get(key).and_then(number).ok_or_else(|| format!("needs a number for {key}"));
    let shape = match kind {
        HoleKind::Counterbore => HoleShape::Counterbore { diameter: field("bore_diameter")?, depth: field("bore_depth")? },
        HoleKind::Countersink => HoleShape::Countersink { diameter: field("sink_diameter")?, angle: field("angle")? },
        HoleKind::Tapped if size.is_none() => return Err("needs a thread size for its tapped hole".into()),
        _ => HoleShape::Straight,
    };
    Ok(HoleSpec { size, shape, tapped: kind == HoleKind::Tapped })
}
