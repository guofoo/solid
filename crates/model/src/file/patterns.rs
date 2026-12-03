//! Geometry payloads introduced in version 6.
use super::{number, numbers};
use crate::{Axis, Kind, PatternKind, Plane3};
use super::Value;
use std::fmt::Write as _;

const AXES: [(Axis, &str); 3] = [(Axis::X, "x"), (Axis::Y, "y"), (Axis::Z, "z")];
const PLANES: [(Plane3, &str); 3] = [(Plane3::Yz, "yz"), (Plane3::Xz, "xz"), (Plane3::Xy, "xy")];

pub(super) fn write(out: &mut String, kind: &Kind, named: bool) {
    let axis_tag = |axis| AXES.iter().find(|&&(value, _)| axis == value).unwrap().1;
    // Whole-body copies retain their original payload. Only feature mode needs a flag.
    let mode = if kind.whole_body() == Some(false) { r#""whole_body": false, "# } else { "" };
    let _ = match kind {
        Kind::Pattern {
            source,
            pattern:
                PatternKind::Linear {
                    axis,
                    spacing,
                    count,
                },
            ..
        } => {
            writeln!(
                out,
                r#"      "pattern": {{"source": {source}, {mode}"type": "linear", "axis": "{}", "spacing": {spacing:?}, "count": {count}}},"#,
                axis_tag(*axis)
            )
        }
        Kind::Pattern { source, pattern: PatternKind::LinearGrid { axis, spacing, count, second }, .. } => {
            let first = axis.map_or("edge", axis_tag);
            let other = axis_tag(second.axis);
            writeln!(out,
                r#"      "pattern": {{"source": {source}, {mode}"type": "linear_grid", "axis": "{first}", "spacing": {spacing:?}, "count": {count}, "second_axis": "{other}", "second_spacing": {:?}, "second_count": {}}},"#,
                second.spacing, second.count)
        }
        Kind::Pattern { source, pattern: PatternKind::LinearEdge { spacing, count }, .. } => writeln!(
            out,
            r#"      "pattern": {{"source": {source}, {mode}"type": "linear_edge", "spacing": {spacing:?}, "count": {count}}},"#,
        ),
        Kind::Pattern { source, pattern: PatternKind::LinearCylinder { spacing, count }, .. } => writeln!(
            out,
            r#"      "pattern": {{"source": {source}, {mode}"type": "linear_cylinder", "spacing": {spacing:?}, "count": {count}}},"#,
        ),
        Kind::Pattern { source, pattern: PatternKind::CircularPick { angle, count }, .. } => writeln!(
            out,
            r#"      "pattern": {{"source": {source}, {mode}"type": "circular_pick", "angle": {angle:?}, "count": {count}}},"#,
        ),
        Kind::Pattern {
            source,
            pattern:
                PatternKind::Circular {
                    axis,
                    center,
                    angle,
                    count,
                },
            ..
        } => {
            writeln!(
                out,
                r#"      "pattern": {{"source": {source}, {mode}"type": "circular", "axis": "{}", "center": {center:?}, "angle": {angle:?}, "count": {count}}},"#,
                axis_tag(*axis)
            )
        }
        Kind::Mirror {
            source,
            plane,
            offset,
            keep,
            ..
        } => {
            let tag = PLANES
                .iter()
                .find(|&&(value, _)| *plane == value)
                .unwrap()
                .1;
            let tag = if named { "face" } else { tag };
            writeln!(
                out,
                r#"      "mirror": {{"source": {source}, {mode}"plane": "{tag}", "offset": {offset:?}, "keep": {keep}}},"#
            )
        }
        _ => unreachable!("only pattern and mirror payloads"),
    };
}

pub(super) fn read(tag: &str, v: &Value, version: u64) -> Result<Kind, String> {
    let whole_body = match v.get("whole_body").filter(|_| version >= 10) {
        Some(value) => value.as_bool().ok_or("needs true or false for whole_body")?,
        None => true,
    };
    let source = v
        .get("source")
        .and_then(Value::as_u64)
        .ok_or_else(|| format!("needs a source body id for its {tag}"))?;
    let text = |field| v.get(field).and_then(Value::as_str);
    let size = |field| v.get(field).and_then(number);
    if tag == "mirror" {
        let plane = if text("plane") == Some("face") && version >= 15 { Plane3::Yz } else { PLANES
            .into_iter()
            .find(|&(_, name)| text("plane") == Some(name))
            .map(|(plane, _)| plane)
            .ok_or("needs a mirror plane of yz, xz or xy")? };
        let offset = size("offset")
            .filter(|x| x.is_finite())
            .ok_or("needs a finite mirror offset")?;
        let keep = v
            .get("keep")
            .and_then(Value::as_bool)
            .ok_or("needs true or false for mirror keep")?;
        return Ok(Kind::Mirror {
            whole_body,
            source,
            plane,
            offset,
            keep,
        });
    }

    let axis = || AXES
        .into_iter()
        .find(|&(_, name)| text("axis") == Some(name))
        .map(|(axis, _)| axis)
        .ok_or("needs a pattern axis of x, y or z");
    let count = v
        .get("count")
        .and_then(Value::as_u64)
        .and_then(|n| u32::try_from(n).ok())
        .ok_or("needs a whole number from 2 to 200 for pattern count")?;
    let pattern = match text("type") {
        Some("linear_grid") if version >= super::LINEAR_GRID_SINCE => PatternKind::LinearGrid {
            axis: if text("axis") == Some("edge") { None } else { Some(axis()?) },
            spacing: size("spacing").ok_or("needs a number for pattern spacing")?,
            count,
            second: crate::PatternDirection {
                axis: AXES.into_iter().find(|&(_, name)| text("second_axis") == Some(name)).map(|(axis, _)| axis)
                    .ok_or("needs a second pattern axis of x, y or z")?,
                spacing: size("second_spacing").ok_or("needs a number for second pattern spacing")?,
                count: v.get("second_count").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok())
                    .ok_or("needs a whole number from 2 to 200 for second pattern count")?,
            },
        },
        Some("linear_edge") if version >= 15 => PatternKind::LinearEdge {
            spacing: size("spacing").ok_or("needs a number for pattern spacing")?,
            count,
        },
        Some("linear_cylinder") if version >= super::CYLINDER_HOLE_SINCE => PatternKind::LinearCylinder {
            spacing: size("spacing").ok_or("needs a number for pattern spacing")?,
            count,
        },
        Some("linear_cylinder") => return Err(format!("needs file version {} for a pattern along a cylinder", super::CYLINDER_HOLE_SINCE)),
        Some("linear") => PatternKind::Linear {
            axis: axis()?,
            spacing: size("spacing").ok_or("needs a number for pattern spacing")?,
            count,
        },
        Some("circular_pick") if version >= 15 => PatternKind::CircularPick {
            angle: size("angle").ok_or("needs a number for pattern angle")?, count,
        },
        Some("circular") => PatternKind::Circular {
            axis: axis()?,
            center: v
                .get("center")
                .and_then(numbers)
                .ok_or("needs three numbers for the pattern center")?,
            angle: size("angle").ok_or("needs a number for pattern angle")?,
            count,
        },
        _ => return Err("needs a pattern type of linear, linear_edge, linear_grid or circular".into()),
    };
    if let Some(property) = pattern.invalid_property() {
        return Err(format!("has an invalid pattern {property}"));
    }
    Ok(Kind::Pattern { source, whole_body, pattern })
}
