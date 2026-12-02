//! A validated, millimetre solid can keep its authored curves and local parameter origins.
//! Extract only entities reachable from that solid, in file order. Treat all other STEP
//! representations (units, seam wrappers, etc.) through the normal kernel writer first.
use super::part21::*;
use crate::exact::step::{number, string};
use std::collections::{BTreeSet, HashMap};

pub(super) fn visit(v: &Value, f: &mut impl FnMut(Id)) {
    match v {
        Value::Ref(i) => f(*i),
        Value::Typed(_, values) | Value::List(values) => {
            for v in values {
                visit(v, f)
            }
        }
        _ => {}
    }
}

fn parameter(v: &Value, ids: &HashMap<Id, usize>) -> String {
    match v {
        Value::Ref(i) => format!("#{}", ids[i]),
        Value::Text(s) => string(s),
        Value::Enum(s) => format!(".{s}."),
        Value::Integer(n) => n.to_string(),
        Value::Number(n) => number(*n),
        Value::Typed(tag, args) => format!("{tag}{}", params(args, ids)),
        Value::List(args) => params(args, ids),
        Value::Omitted => "$".into(),
    }
}
fn params(a: &[Value], ids: &HashMap<Id, usize>) -> String {
    format!(
        "({})",
        a.iter()
            .map(|v| parameter(v, ids))
            .collect::<Vec<_>>()
            .join(",")
    )
}

pub(super) fn reachable(file: &File, id: Id) -> R<BTreeSet<Id>> {
    let mut seen = BTreeSet::new();
    let mut pending = vec![id];
    while let Some(i) = pending.pop() {
        if seen.insert(i) {
            for (_, args) in file.row(i)? {
                for v in args {
                    visit(v, &mut |j| pending.push(j));
                }
            }
        }
    }
    Ok(seen)
}

pub(super) fn records(
    file: &File,
    id: Id,
    base: usize,
    name: &str,
) -> R<Option<(Vec<String>, usize)>> {
    // Check every transitive reference even when an unsupported wrapper must be
    // rewritten by the kernel (e.g. a seam with two associated pcurves).
    let reachable = reachable(file, id)?;
    for &i in &reachable {
        for (tag, args) in file.row(i)? {
            let count = match tag.as_str() {
                "MANIFOLD_SOLID_BREP"
                | "CLOSED_SHELL"
                | "EDGE_LOOP"
                | "VERTEX_POINT"
                | "CARTESIAN_POINT"
                | "DIRECTION"
                | "PLANE" => 2,
                "BREP_WITH_VOIDS"
                | "FACE_OUTER_BOUND"
                | "FACE_BOUND"
                | "LINE"
                | "VECTOR"
                | "CIRCLE"
                | "CYLINDRICAL_SURFACE"
                | "SPHERICAL_SURFACE" => 3,
                "ORIENTED_CLOSED_SHELL"
                | "ADVANCED_FACE"
                | "ELLIPSE"
                | "AXIS2_PLACEMENT_3D"
                | "CONICAL_SURFACE"
                | "TOROIDAL_SURFACE" => 4,
                "EDGE_CURVE" | "ORIENTED_EDGE" => 5,
                "B_SPLINE_CURVE_WITH_KNOTS" => {
                    if file.row(i)?.len() == 1 {
                        9
                    } else {
                        3
                    }
                }
                "B_SPLINE_SURFACE_WITH_KNOTS" => {
                    if file.row(i)?.len() == 1 {
                        13
                    } else {
                        5
                    }
                }
                "B_SPLINE_CURVE" => 5,
                "B_SPLINE_SURFACE" => 7,
                "RATIONAL_B_SPLINE_CURVE" | "RATIONAL_B_SPLINE_SURFACE" | "REPRESENTATION_ITEM" => {
                    1
                }
                "BOUNDED_CURVE"
                | "BOUNDED_SURFACE"
                | "CURVE"
                | "SURFACE"
                | "GEOMETRIC_REPRESENTATION_ITEM" => 0,
                _ => return Ok(None),
            };
            if args.len() != count {
                return Ok(None);
            }
        }
    }
    let ids = reachable
        .iter()
        .enumerate()
        .map(|(n, &i)| (i, base + n + 1))
        .collect();
    let mut out = Vec::new();
    for i in reachable {
        let row = file.row(i)?;
        let mut components = vec![];
        for (tag, args) in row {
            let mut params = args.iter().map(|v| parameter(v, &ids)).collect::<Vec<_>>();
            if i == id {
                params[0] = string(name)
            }
            // Part 21 uses * specifically for inherited, re-declared derived attributes.
            if tag == "ORIENTED_EDGE" {
                params[1] = "*".into();
                params[2] = "*".into()
            }
            if tag == "ORIENTED_CLOSED_SHELL" {
                params[1] = "*".into()
            }
            components.push(format!("{tag}({})", params.join(",")));
        }
        out.push(if components.len() == 1 {
            components.pop().unwrap()
        } else {
            format!("({})", components.join(" "))
        });
    }
    Ok(Some((out, ids[&id])))
}
