//! Solved geometry in v5, plus the v3/v4 outline reader.
use super::{number, OUTLINES_SINCE};
use crate::{
    document::{valid_angle, valid_height, PatternEntities, SketchIds},
    Kind, Sketch, SketchPattern, SketchPatternLayout, SketchRowDirection,
};
use super::Value;
use solid_engine::{Constraint, Curve, Outline, Plane, RoundDistance, RoundDistanceFrom, RoundMeasure, Segment, P2};
use std::{collections::HashSet, fmt::Write};

pub(super) const PART_REFERENCES_SINCE: u64 = 23;
pub(super) const SUPPORT_SINCE: u64 = 16;

pub(super) fn needs_sketch_editing_version(sketch: &Sketch) -> bool {
    sketch.patterns.iter().any(SketchPattern::has_points) || sketch.constraints.iter().any(|&(_, constraint)| {
        match constraint {
            Constraint::HorizontalPoints(..) | Constraint::VerticalPoints(..) => true,
            Constraint::Angle(arc, _, _) | Constraint::Diameter(arc, _) => sketch.curves.iter().any(|&(id, c)| id == arc && matches!(c, Curve::Arc { .. })),
            _ => false,
        }
    })
}

pub(super) fn write_sketch(out: &mut String, s: &Sketch, next: SketchIds, version: u64) {
    let plane = match s.plane {
        Plane::Xy => "xy",
        Plane::Xz => "xz",
        Plane::Yz => "yz",
    };
    let _ = write!(out, r#"      "sketch": {{"plane": "{plane}", "#);
    if let Some(why) = s.fixed_face {
        let reason = match why { crate::FixedFace::Triangles => "triangles", crate::FixedFace::Ambiguous => "ambiguous" };
        let _ = write!(out, r#""fixed_face": "{reason}", "#);
    }
    if let Some((body, separate)) = s.fixed_stock {
        let _ = write!(out, r#""fixed_stock": {{"body": {body}, "separate": {separate}}}, "#);
    }
    let datums = s.datum_ids();
    if datums.iter().any(Option::is_some) {
        let ids = datums.map(|id| id.map_or_else(|| "null".into(), |id| id.to_string()));
        let _ = write!(out, r#""datums": [{}], "#, ids.join(", "));
    }
    if !s.patterns.is_empty() {
        write_patterns(out, &s.patterns);
    }
    if !s.part_curves.is_empty(){
        let refs = s.part_curves.iter().map(|(id, first)| {
            let first = first.map_or_else(|| "null".into(), |p| p.to_string());
            if let Some(source) = s.projected_sources.get(id) {
                let source = source.map_or_else(|| "null".into(), |p| p.to_string());
                format!("[{id},{first},{source}]")
            } else {
                format!("[{id},{first}]")
            }
        }).collect::<Vec<_>>();
        let _=write!(out,r#""part_curves":[{}], "#,refs.join(","));
    }
    if let Some(a)=&s.attachment {
        let _ = write!(out,r#""support":{{"body":{},"origin":{:?},"u":{:?},"normal":{:?},"separate":{}}}, "#,
            a.target,a.grid.origin,a.grid.u,a.grid.normal,a.separate);
    }
    let _=write!(out,r#""next_ids": {next:?}, "points": ["#);
    for (i, (id, p)) in s.points.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        let _ = write!(out, r#"{{"id": {id}, "at": {p:?}}}"#);
    }
    out.push_str(r#"], "curves": ["#);
    let drawing = s.open_drawing_curves();
    for (i, (id, c)) in s.curves.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        let _ = write!(out, r#"{{"id": {id}, "#);
        let _ = write!(out, r#""number": {}, "#, s.curve_numbers[id]);
        let _ = match c {
            Curve::Line { a, b } => write!(out, r#""type": "line", "a": {a}, "b": {b}"#),
            Curve::Circle { center, radius } => {
                write!(out, r#""type": "circle", "center": {center}, "radius": {radius:?}"#)
            }
            Curve::Arc { center, start, end, clockwise } => write!(
                out,
                r#""type": "arc", "center": {center}, "start": {start}, "end": {end}, "clockwise": {clockwise}"#
            ),
        };
        if s.is_construction(*id) {
            out.push_str(r#", "construction": true"#);
            if s.guides.contains(id) { out.push_str(r#", "guide": true"#); }
        } else if version >= OUTLINES_SINCE && drawing.contains(id) {
            out.push_str(r#", "drawing": true"#);
            if let Some(cap) = s.open_caps.get(id) {
                let _ = write!(out, r#", "cap": {cap}"#);
            }
        }
        if let Some(p) = s.arc_through.get(id) {
            let _ = write!(out, r#", "through": {p:?}"#);
        }
        out.push('}');
    }
    out.push(']');
    if s.constraints.iter().any(|(_, c)| matches!(c, Constraint::Angle(..))) {
        out.push_str(r#", "coincident_corner_angles": true"#);
    }
    out.push_str(r#", "constraints": ["#);
    for (i, (id, c)) in s.constraints.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        let _ = write!(out, r#"{{"id": {id}, "#);
        if let Some(number) = s.dimension_numbers.get(id) {
            let _ = write!(out, r#""number": {number}, "#);
        }
        write_constraint(out, *c);
        out.push('}');
    }
    out.push_str(r#"], "outlines": ["#);
    for (i, (id, curves)) in s.outlines.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        let _ = write!(out, r#"{{"id": {id}, "curves": {curves:?}"#);
        if version >= OUTLINES_SINCE && s.legacy_outlines.contains(id) {
            out.push_str(r#", "legacy": true"#);
        }
        if s.explicit_closures.contains(id) {
            out.push_str(r#", "explicit_close": true"#);
        }
        if s.rectangles.contains(id) {
            out.push_str(r#", "rectangle": true"#);
        }
        out.push('}');
    }
    out.push_str("]},\n");
}

fn write_patterns(out: &mut String, patterns: &[SketchPattern]) {
    out.push_str(r#""patterns": ["#);
    for (i, pattern) in patterns.iter().enumerate() {
        if i != 0 { out.push_str(", "); }
        out.push('{');
        match pattern.layout {
            SketchPatternLayout::Row { direction, count, spacing } => {
                let _ = write!(out, r#""kind": "row", "count": {count:?}, "spacing": {spacing:?}, "#);
                match direction {
                    SketchRowDirection::X => out.push_str(r#""direction": "x", "#),
                    SketchRowDirection::Y => out.push_str(r#""direction": "y", "#),
                    SketchRowDirection::Line(id) => { let _ = write!(out, r#""direction": {id}, "#); }
                }
            }
            SketchPatternLayout::Ring { count, pivot } => {
                let _ = write!(out, r#""kind": "ring", "count": {count}, "pivot": {pivot}, "#);
            }
        }
        let copies: Vec<_> = pattern.copies.iter().map(|c| &c.curves).collect();
        let _ = write!(out, r#""seeds": {:?}, "copies": {copies:?}, "#, pattern.seeds.curves);
        if pattern.has_points() {
            let copies: Vec<_> = pattern.copies.iter().map(|c| &c.points).collect();
            let _ = write!(out, r#""point_seeds": {:?}, "point_copies": {copies:?}, "#, pattern.seeds.points);
        }
        let _ = write!(out, r#""guides": {:?}, "relations": {:?}}}"#, pattern.guides, pattern.relations);
    }
    out.push_str("], ");
}

fn read_patterns(sketch: &mut Sketch, field: &Value, version: u64) -> Result<(), String> {
    if version < super::SKETCH_PATTERNS_SINCE {
        return Err(format!("sketch patterns require file version {}", super::SKETCH_PATTERNS_SINCE));
    }
    let mut all_copies = HashSet::new();
    let mut all_point_copies = HashSet::new();
    let mut all_guides = HashSet::new();
    let mut all_relations = HashSet::new();
    for v in field.as_arr().ok_or("needs a list of sketch patterns")? {
        let count = |v: &Value| -> Result<usize, String> {
            v.as_u64().and_then(|x| x.try_into().ok()).ok_or("needs a whole pattern count".into())
        };
        let counts = v.get("count").ok_or("needs a pattern count")?;
        let layout = match v.get("kind").and_then(Value::as_str) {
            Some("row") => {
                let [cols, rows] = counts.as_arr().ok_or("needs two row counts")? else {
                    return Err("needs two row counts".into());
                };
                let direction = v.get("direction").ok_or("needs a row direction")?;
                let direction = match direction.as_str() {
                    Some("x") => SketchRowDirection::X,
                    Some("y") => SketchRowDirection::Y,
                    _ => SketchRowDirection::Line(ids(direction)?),
                };
                SketchPatternLayout::Row { direction, count: [count(cols)?, count(rows)?], spacing: point(v, "spacing")? }
            }
            Some("ring") => SketchPatternLayout::Ring { count: count(counts)?, pivot: id(v, "pivot")? },
            _ => return Err("has an unknown sketch pattern kind".into()),
        };
        let keys = |name| list(v, name)?.iter().map(ids).collect::<Result<Vec<_>, _>>();
        let instances = |name| list(v, name)?.iter().map(|v| {
            v.as_arr().ok_or("needs a list of sketch entities")?.iter().map(ids).collect::<Result<Vec<_>, _>>()
        }).collect::<Result<Vec<_>, _>>();
        let curves = instances("copies")?;
        let (point_seeds, points) = if v.get("point_seeds").is_some() || v.get("point_copies").is_some() {
            if version < super::SKETCH_EDITING_SINCE {
                return Err(format!("point patterns require file version {}", super::SKETCH_EDITING_SINCE));
            }
            let seeds = keys("point_seeds")?;
            let points = instances("point_copies")?;
            if seeds.is_empty() || points.len() != curves.len() {
                return Err("A point pattern needs seeds and a list of their copies for each instance.".into());
            }
            (seeds, points)
        } else {
            (vec![], vec![vec![]; curves.len()])
        };
        let copies = curves.into_iter().zip(points).map(|(curves, points)| PatternEntities { curves, points }).collect();
        let pattern = SketchPattern {
            layout, seeds: PatternEntities { curves: keys("seeds")?, points: point_seeds },
            copies, guides: keys("guides")?, relations: keys("relations")?
        };
        pattern.check(sketch)?;
        if !pattern.copies.iter().flat_map(|c| &c.curves).all(|&id| all_copies.insert(id))
            || !pattern.copies.iter().flat_map(|c| &c.points).all(|&id| all_point_copies.insert(id))
            || !pattern.guides.iter().all(|&id| all_guides.insert(id))
            || !pattern.relations.iter().all(|&id| all_relations.insert(id))
        {
            return Err("two sketch patterns own the same geometry or relation".into());
        }
        sketch.patterns.push(pattern);
    }
    Ok(())
}

fn write_constraint(out: &mut String, c: Constraint) {
    use Constraint::*;
    let _ = match c {
        Fix(p) => write!(out, r#""type": "fix", "point": {p}"#),
        Coincident(a, b) => write!(out, r#""type": "coincident", "a": {a}, "b": {b}"#),
        FilletCorner(p, c, end) => write!(out, r#""type": "fillet_corner", "point": {p}, "curve": {c}, "contact": {end}"#),
        ArcContact(p,c) => write!(out,r#""type": "arc_contact", "point": {p}, "curve": {c}"#),
        PointOn(p, c) => write!(out, r#""type": "point_on", "point": {p}, "curve": {c}"#),
        Horizontal(c) => write!(out, r#""type": "horizontal", "curve": {c}"#),
        Vertical(c) => write!(out, r#""type": "vertical", "curve": {c}"#),
        Parallel(a, b) => write!(out, r#""type": "parallel", "a": {a}, "b": {b}"#),
        Perpendicular(a, b) => write!(out, r#""type": "perpendicular", "a": {a}, "b": {b}"#),
        Tangent(a, b) => write!(out, r#""type": "tangent", "a": {a}, "b": {b}"#),
        TangentAt(a, b, p) => write!(out, r#""type": "tangent_at", "a": {a}, "b": {b}, "point": {p}"#),
        Equal(a, b) => write!(out, r#""type": "equal", "a": {a}, "b": {b}"#),
        Length(c, v) => write!(out, r#""type": "length", "curve": {c}, "value": {v:?}"#),
        OffsetRadius(a,b,v) => write!(out,r#""type": "offset_radius", "a": {a}, "b": {b}, "value": {v:?}"#),
        Diameter(c,v) => write!(out,r#""type": "diameter", "curve": {c}, "value": {v:?}"#),
        Midpoint(p,l) => write!(out,r#""type": "midpoint", "point": {p}, "curve": {l}"#),
        Symmetric(a,b,l) => write!(out,r#""type": "symmetric", "a": {a}, "b": {b}, "curve": {l}"#),
        TranslationX(a,b,v) | TranslationY(a,b,v) => {
            let axis = if matches!(c, TranslationX(..)) { "translation_x" } else { "translation_y" };
            write!(out,r#""type": "{axis}", "a": {a}, "b": {b}, "value": {v:?}"#)
        }
        HorizontalPoints(a,b) | VerticalPoints(a,b) => {
            let key = if matches!(c, HorizontalPoints(..)) { "horizontal_points" } else { "vertical_points" };
            write!(out, r#""type": "{key}", "a": {a}, "b": {b}"#)
        }
        Radius(c, v) => write!(out, r#""type": "radius", "curve": {c}, "value": {v:?}"#),
        Distance(a, b, v) => write!(out, r#""type": "distance", "a": {a}, "b": {b}, "value": {v:?}"#),
        DistanceToLine(p, c, v) => {
            write!(out, r#""type": "distance_to_line", "point": {p}, "curve": {c}, "value": {v:?}"#)
        }
        DistanceToRound(spec, v) => {
            let (from, id) = match spec.from {
                RoundDistanceFrom::Point(p) => ("point", p),
                RoundDistanceFrom::Line(line) => ("line", line),
            };
            let mode = match spec.measure {
                RoundMeasure::Centre => "centre",
                RoundMeasure::Nearest if spec.inside => "nearest_inside",
                RoundMeasure::Nearest => "nearest_outside",
                RoundMeasure::Farthest => "farthest",
            };
            write!(out, r#""type": "distance_to_round", "{from}": {id}, "rim": {}, "measure": "{mode}", "value": {v:?}"#, spec.rim)
        }
        DiameterToLine(p, c, v) => {
            write!(out, r#""type": "diameter_to_line", "point": {p}, "curve": {c}, "value": {v:?}"#)
        }
        Angle(a, b, v) => write!(out, r#""type": "angle", "a": {a}, "b": {b}, "value": {v:?}"#),
    };
}

fn ids(v: &Value) -> Result<u32, String> {
    v.as_u64().and_then(|v| v.try_into().ok()).ok_or("needs a sketch id that fits in 32 bits".into())
}
fn id(v: &Value, key: &str) -> Result<u32, String> {
    ids(v.get(key).ok_or_else(|| format!("needs a {key} id"))?)
}
fn list<'a>(v: &'a Value, key: &str) -> Result<&'a [Value], String> {
    v.get(key).and_then(Value::as_arr).ok_or_else(|| format!("needs a list of sketch {key}"))
}
fn read_curve(v: &Value) -> Result<Curve, String> {
    Ok(match v.get("type").and_then(Value::as_str) {
        Some("line") => Curve::Line { a: id(v, "a")?, b: id(v, "b")? },
        Some("circle") => Curve::Circle {
            center: id(v, "center")?,
            radius: v.get("radius").and_then(number).ok_or("needs a circle radius")?,
        },
        Some("arc") => Curve::Arc {
            center: id(v, "center")?,
            start: id(v, "start")?,
            end: id(v, "end")?,
            clockwise: v.get("clockwise").and_then(Value::as_bool).ok_or("needs an arc direction")?,
        },
        _ => return Err("has an unknown curve type".into()),
    })
}
fn read_constraint(v: &Value, version: u64) -> Result<Constraint, String> {
    use Constraint::*;
    let field = |k| id(v, k);
    let value = || v.get("value").and_then(number).ok_or("needs a numeric dimension value");
    Ok(match v.get("type").and_then(Value::as_str) {
        Some("fix") => Fix(field("point")?),
        Some("coincident") => Coincident(field("a")?, field("b")?),
        Some("fillet_corner") if version >= 12 => FilletCorner(field("point")?, field("curve")?, field("contact")?),
        Some("arc_contact") if version >= super::SKETCH_MORE_SINCE => ArcContact(field("point")?,field("curve")?),
        Some("point_on") => PointOn(field("point")?, field("curve")?),
        Some("horizontal") => Horizontal(field("curve")?),
        Some("vertical") => Vertical(field("curve")?),
        Some("parallel") => Parallel(field("a")?, field("b")?),
        Some("perpendicular") => Perpendicular(field("a")?, field("b")?),
        Some("tangent") => Tangent(field("a")?, field("b")?),
        Some("tangent_at") if version >= super::TANGENT_AT_SINCE => TangentAt(field("a")?, field("b")?, field("point")?),
        Some("equal") => Equal(field("a")?, field("b")?),
        Some("length") => Length(field("curve")?, value()?),
        Some("offset_radius") if version >= super::SKETCH_MORE_SINCE => OffsetRadius(field("a")?,field("b")?,value()?),
        Some("diameter") if version >= super::SKETCH_MORE_SINCE => Diameter(field("curve")?,value()?),
        Some("midpoint") if version >= super::SKETCH_MORE_SINCE => Midpoint(field("point")?,field("curve")?),
        Some("symmetric") if version >= super::SKETCH_MORE_SINCE => Symmetric(field("a")?,field("b")?,field("curve")?),
        Some("translation_x") if version >= super::SKETCH_MORE_SINCE => TranslationX(field("a")?,field("b")?,value()?),
        Some("translation_y") if version >= super::SKETCH_MORE_SINCE => TranslationY(field("a")?,field("b")?,value()?),
        Some("horizontal_points") if version >= super::SKETCH_EDITING_SINCE => HorizontalPoints(field("a")?,field("b")?),
        Some("vertical_points") if version >= super::SKETCH_EDITING_SINCE => VerticalPoints(field("a")?,field("b")?),
        Some("radius") => Radius(field("curve")?, value()?),
        Some("distance") => Distance(field("a")?, field("b")?, value()?),
        Some("distance_to_line") => DistanceToLine(field("point")?, field("curve")?, value()?),
        Some("distance_to_round") if version >= super::ROUND_EDGE_DIMENSIONS_SINCE => {
            let from = match (v.get("point"), v.get("line")) {
                (Some(p), None) => RoundDistanceFrom::Point(ids(p)?),
                (None, Some(line)) => RoundDistanceFrom::Line(ids(line)?),
                _ => return Err("a distance to a rim needs one sketch point or one sketch line".into()),
            };
            let (measure, inside) = match v.get("measure").and_then(Value::as_str) {
                Some("centre") => (RoundMeasure::Centre, false),
                Some("nearest_inside") => (RoundMeasure::Nearest, true),
                Some("nearest_outside") => (RoundMeasure::Nearest, false),
                Some("farthest") => (RoundMeasure::Farthest, false),
                _ => return Err("a distance to a rim needs Centre, Nearest side, or Farthest side".into()),
            };
            DistanceToRound(RoundDistance { from, rim: field("rim")?, measure, inside }, value()?)
        }
        Some("diameter_to_line") if version >= super::AXIS_DIAMETER_SINCE => DiameterToLine(field("point")?, field("curve")?, value()?),
        Some("angle") => Angle(field("a")?, field("b")?, value()?),
        _ => return Err("has an unknown constraint type".into()),
    })
}

pub(super) fn read_sketch(entry: &Value, version: u64) -> Result<(Kind, f64, bool), String> {
    let plane = match entry.get("plane").and_then(Value::as_str) {
        Some("xy") => Plane::Xy,
        Some("xz") => Plane::Xz,
        Some("yz") => Plane::Yz,
        _ => return Err("needs a sketch plane of xy, xz or yz".into()),
    };
    let mut s = Sketch::new(plane);
    if version >= super::FACE_SKETCH_PLACEMENT_SINCE {
        if let Some(reason) = entry.get("fixed_face") {
            s.fixed_face = Some(match reason.as_str() {
                Some("triangles") => crate::FixedFace::Triangles,
                Some("ambiguous") => crate::FixedFace::Ambiguous,
                _ => return Err("invalid fixed sketch face".into()),
            });
        }
    }
    if version >= super::FIXED_STOCK_SINCE {
        if let Some(stock) = entry.get("fixed_stock") {
            if s.fixed_face.is_none() { return Err("only a fixed face sketch can store fixed stock".into()); }
            s.fixed_stock = Some((
                stock.get("body").and_then(Value::as_u64).ok_or("invalid fixed sketch stock")?,
                stock.get("separate").and_then(Value::as_bool).ok_or("invalid separate body setting")?,
            ));
        }
    }
    if let Some(a) = entry.get("support").filter(|_| version >= SUPPORT_SINCE) {
        let vector = |k| {
            a.get(k)
                .and_then(super::numbers)
                .ok_or("has an invalid sketch support frame")
        };
        let grid = solid_engine::FaceGrid {
            origin: vector("origin")?,
            u: vector("u")?,
            normal: vector("normal")?,
        };
        if !grid.is_valid() {
            return Err("has an invalid sketch support frame".into());
        }
        if s.fixed_face.is_some() { return Err("a fixed sketch cannot also have a support".into()); }
        s.attachment = Some(Box::new(crate::SketchAttachment {
            target: a.get("body").and_then(Value::as_u64).ok_or("needs a support body id")?,
            grid,
            separate: a
                .get("separate")
                .and_then(Value::as_bool)
                .ok_or("needs a separate body setting")?,
        }));
    }
    if let Some(refs)=entry.get("part_curves").filter(|_|version>=PART_REFERENCES_SINCE) {
        for r in refs.as_arr().ok_or("needs a list of part curves")? {
            let (curve, first, source) = match r.as_arr().ok_or("needs a referenced curve")? {
                [curve, first] => (curve, first, None),
                [curve, first, source] if version >= super::PLANE_PROJECTIONS_SINCE => (curve, first, Some(source)),
                _ => return Err("needs a referenced curve and endpoint".into()),
            };
            let id = |v: &Value| v.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or("has an invalid part curve id");
            let curve = id(curve)?;
            s.part_curves.push((curve, if first.is_null() { None } else { Some(id(first)?) }));
            if let Some(source) = source {
                let body = if source.is_null() { None } else { Some(source.as_u64().filter(|&id| id != 0).ok_or("needs a part id")?) };
                if body.is_some() == s.attachment.is_some() {
                    return Err("has a projected edge in the wrong sketch frame".into());
                }
                s.projected_sources.insert(curve, body);
            } else if s.attachment.is_none() {
                return Err("part curves need a support face or a projected part id".into());
            }
        }
    }
    let mut explicit_construction = std::collections::BTreeSet::new();
    if version >= 5 {
        for v in list(entry, "points")? {
            s.points.push((id(v, "id")?, point(v, "at")?));
        }
        for v in list(entry, "curves")? {
            let curve_id = id(v, "id")?;
            let curve = read_curve(v)?;
            if v.get("construction").and_then(Value::as_bool) == Some(true) {
                explicit_construction.insert(curve_id);
            }
            if version >= super::SKETCH_MORE_SINCE && v.get("guide").map(|v|v.as_bool().ok_or("needs a boolean guide flag")).transpose()?.unwrap_or(false) {
                if !matches!(curve,Curve::Line {..}) || !explicit_construction.contains(&curve_id) || v.get("drawing").and_then(Value::as_bool)==Some(true) {
                    return Err("a sketch guide must be a construction line".into());
                }
                s.guides.insert(curve_id);
            }
            if version < OUTLINES_SINCE || !v.get("drawing").map(|v| v.as_bool().ok_or("needs a boolean drawing flag")).transpose()?.unwrap_or(false) {
                s.construction.insert(curve_id);
            } else if let Some(cap) = v.get("cap") {
                s.open_caps.insert(curve_id, cap.as_u64().ok_or("needs an outline id for the cap")?);
            }
            if let Some(n) = v.get("number").filter(|_| version >= 8) {
                s.curve_numbers.insert(curve_id, ids(n)?);
            }
            if version >= 7 && matches!(curve, Curve::Arc { .. }) && v.get("through").is_some() {
                s.arc_through.insert(curve_id, point(v, "through")?);
            }
            s.curves.push((curve_id, curve));
        }
        for v in list(entry, "constraints")? {
            let constraint_id = id(v, "id")?;
            if let Some(n) = v.get("number").filter(|_| version >= 8) {
                s.dimension_numbers.insert(constraint_id, ids(n)?);
            }
            s.constraints.push((constraint_id, read_constraint(v, version)?));
        }
    }
    let mut outlines = HashSet::new();
    let mut next = [1; 3];
    for v in list(entry, "outlines")? {
        let id = v.get("id").and_then(Value::as_u64).ok_or("needs a whole number for the outline id")?;
        if !outlines.insert(id) {
            return Err(format!("uses outline id {id} twice"));
        }
        if version < 5 {
            s.append_outline(id, &read_outline(v)?, &[], &mut next, true)
                .map_err(|e| format!("has an invalid outline {id}: {e}"))?;
        } else {
            let curves = list(v, "curves")?.iter().map(ids).collect::<Result<Vec<_>, _>>()?;
            if version >= OUTLINES_SINCE && v.get("legacy").and_then(Value::as_bool) == Some(true) {
                s.legacy_outlines.insert(id);
            }
            if let Some(rect) = v.get("rectangle") {
                if rect.as_bool().ok_or("needs a boolean rectangle flag")? {
                    s.rectangles.insert(id);
                }
            }
            if version >= 7
                && v.get("explicit_close")
                    .map(|v| v.as_bool().ok_or("needs a boolean explicit_close flag"))
                    .transpose()?
                    .unwrap_or(false)
            {
                s.explicit_closures.insert(id);
            }
            s.outlines.push((id, curves));
        }
    }
    let mut sources = HashSet::new();
    for &(id, first) in &s.part_curves {
        let curve = s.curves.iter().find(|(k,_)| *k==id).map(|r|r.1).ok_or("references a missing sketch curve")?;
        if !sources.insert(id) || !match (curve.ends(),first) { (None,None)=>true, (Some((a,b)),Some(p))=>p==a||p==b, _=>false } {
            return Err("has an invalid referenced curve or endpoint".into())
        }
    }
    for (_, edges) in &s.outlines {
        for edge in edges {
            if s.guides.contains(edge) { return Err("a sketch guide cannot be an outline side".into()); }
            s.construction.remove(edge);
            if s.open_caps.contains_key(edge) { return Err("a closed side also carries an open cap".into()); }
        }
    }
    if let Some(field) = entry.get("datums") {
        if version < super::HABITS_SINCE { return Err(format!("sketch datums require file version {}", super::HABITS_SINCE)); }
        let fields = field.as_arr().filter(|a| a.len() == 3).ok_or("needs three sketch datum ids")?;
        let mut datums = [None; 3];
        for (id, value) in datums.iter_mut().zip(fields) {
            if !value.is_null() { *id = Some(ids(value)?); }
        }
        s.read_datums(datums)?;
    }
    if let Some(field) = entry.get("patterns") {
        read_patterns(&mut s, field, version)?;
    }
    if version < super::SKETCH_EDITING_SINCE && needs_sketch_editing_version(&s) {
        return Err(format!("these sketch edits require file version {}", super::SKETCH_EDITING_SINCE));
    }
    if version >= 8 && entry.get("coincident_corner_angles").and_then(Value::as_bool) != Some(true) {
        let geometry = s.geometry();
        for (_, constraint) in &mut s.constraints {
            if let Constraint::Angle(a, b, value) = constraint {
                let ends = |id| geometry.curves.iter().find(|(k, _)| *k == id)?.1.ends();
                if let (Some((p, q)), Some((r, t))) = (ends(*a), ends(*b)) {
                    if p != r && p != t && q != r && q != t {
                        if let Some(offset) = geometry.corner_angle_offset(*a, *b) {
                            *value = ((*value + offset + 180.).rem_euclid(360.) - 180.).abs();
                        }
                    }
                }
            }
        }
    }
    if s.constraints.iter().any(|&(_, c)|
        matches!(c, Constraint::DistanceToRound(spec, _) if !s.is_part_curve(spec.rim))) {
        return Err("a distance to a rim needs a round support edge".into());
    }
    s.upgrade_row_directions()?;
    let (movement, moved) = solve_stored(&mut s, version < 8)?;
    for (id, curves) in &s.outlines {
        if s.rectangles.contains(id)
            && (curves.len() != 4
                || !curves.iter().all(|k| s.curves.iter().any(|(id, c)| id == k && matches!(c, Curve::Line { .. }))))
        {
            return Err(format!("rectangle outline {id} needs four lines"));
        }
    }
    if version < OUTLINES_SINCE {
        let loose = s.construction.difference(&explicit_construction).copied().collect();
        for curve in s.identifiable_legacy_paths(&loose) { s.construction.remove(&curve); }
        s.keep_legacy_outlines();
    }
    Ok((Kind::Sketch(s), movement, moved))
}

/// Solve a sketch as read: the largest movement to tell (a repair; 0 when the stored pose met its
/// tolerance), and whether any stored number moved at all.
pub(super) fn solve_stored(s: &mut Sketch, legacy_angles: bool) -> Result<(f64, bool), String> {
    let points = s.points.clone();
    let curves = s.curves.clone();
    // A pose that met its tolerance is only settled (N-119): its numbers move by less than the
    // tolerance and that is no adjustment to tell.
    let repaired = std::cell::Cell::new(true);
    s.solve_with(true, |g| if legacy_angles { g.solve_legacy_angles() } else { g.solve_stored_repairing() }
        .map(|r| repaired.set(r)))?;
    let moved = points != s.points || curves != s.curves;
    if !repaired.get() { return Ok((0., moved)); }

    let point_motion = points.iter().zip(&s.points)
        .map(|((_, a), (_, b))| (a[0] - b[0]).hypot(a[1] - b[1]))
        .fold(0., f64::max);
    // A circle can resize and translate in the same repair. Their sum bounds
    // the movement of its rim.
    let radius_change = curves.iter().zip(&s.curves).filter_map(|((_, a), (_, b))| match (a, b) {
        (Curve::Circle { radius: a, .. }, Curve::Circle { radius: b, .. }) => Some((a - b).abs()),
        _ => None,
    }).fold(0., f64::max);
    // A movement within the tolerance is not one a person is told about (N-119).
    let movement = point_motion + radius_change;
    Ok((if movement > solid_engine::SMALLEST_LENGTH { movement } else { 0. }, moved))
}

pub(super) fn note_adjustment(notes: &mut Vec<String>, name: &str, movement: f64) {
    if movement > 0. {
        let upper = (movement * 1e6).ceil() / 1e6;
        notes.push(format!("{name} was adjusted to meet its dimensions. It moved by at most {upper} mm"));
    }
}


/// Older files have no high-water marks. Also accept hand-written files that omit them.
pub(super) fn next_ids(v: &Value, s: &Sketch) -> Result<SketchIds, String> {
    let mut next = s.minimum_ids();
    if let Some(value) = v.get("next_ids") {
        let fields = value.as_arr().filter(|a| a.len() == 3).ok_or("needs three next sketch ids")?;
        for (n, v) in next.iter_mut().zip(fields) {
            let saved = v.as_u64().filter(|v| *v <= u64::from(u32::MAX) + 1).ok_or("invalid next sketch id")?;
            *n = (*n).max(saved);
        }
    }
    Ok(next)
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

pub(super) fn read_feature(tag: &str, entry: &Value, version: u64) -> Result<Kind, String> {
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
        let draft_field = entry.get_if("draft", |v| version >= 9 || number(v) == Some(0.));
        let draft = if version >= 9 {
            draft_field.and_then(number).filter(|d| d.abs() < 80.).ok_or("needs a draft angle strictly between -80 and 80 degrees")?
        } else { 0. };
        Ok(Kind::Extrude { sketch, height, both, draft })
    } else {
        let angle = entry
            .get("angle")
            .and_then(number)
            .filter(|a| valid_angle(*a))
            .ok_or("needs a revolve angle greater than zero and at most 360 degrees")?;
        let axis = entry
            .get("axis")
            .filter(|_| version >= 7)
            .map(|v| ids(v).map_err(|_| "the revolve axis needs a sketch curve id"))
            .transpose()?;
        Ok(Kind::Revolve { sketch, angle, axis })
    }
}
