//! Additional fields follow the original diameter, depth and two placement fields.
use super::*;
use solid_model::{HoleKind, HoleShape, HoleSpec, Metric};

pub(crate) fn fields(spec: HoleSpec, drill: f64) -> Vec<(&'static str, String)> {
    let mut out = vec![
        ("Kind", spec.kind().label().into()),
        ("Size", spec.size_label(drill)),
    ];
    match spec.shape {
        HoleShape::Counterbore { diameter, depth } => {
            out.extend([
                ("Bore diameter", crate::fields::field_number(diameter)),
                ("Bore depth", crate::fields::field_number(depth)),
            ]);
        }
        HoleShape::Countersink { diameter, angle } => {
            out.extend([
                ("Sink diameter", crate::fields::field_number(diameter)),
                ("Angle (deg)", crate::fields::field_number(angle)),
            ]);
        }
        _ => {}
    }
    out
}

pub(super) fn edit(doc: &mut Document, id: ItemId, index: usize, text: &str, face: Option<&solid_engine::HolePlacement>) -> String {
    let solid_model::Kind::Hole {
        mut spec,
        mut diameter,
        depth,
        ..
    } = doc.item(id).unwrap().kind
    else {
        unreachable!()
    };
    match index {
        4 => {
            let Some(kind) = HoleKind::parse(text) else {
                return "Choose Simple, Counterbore, Countersink or Tapped".into();
            };
            if kind != spec.kind() {
                (spec, diameter) =
                    HoleSpec::preset(kind, spec.size.unwrap_or_else(|| Metric::named("M6").unwrap()));
            }
        }
        5 => {
            let Some(size) = Metric::named(text) else {
                return "Enter a metric coarse screw size from M2 to M12".into();
            };
            (spec, diameter) = HoleSpec::preset(spec.kind(), size);
        }
        6 | 7 => {
            let angle = index == 7 && matches!(spec.shape, HoleShape::Countersink { .. });
            let value = match read_value(text, if angle { Quantity::Angle } else { Quantity::Length }) {
                Ok(v) => v,
                Err(e) => return e.message(text),
            };
            match (&mut spec.shape, index) {
                (HoleShape::Counterbore { diameter, .. } | HoleShape::Countersink { diameter, .. }, 6) => {
                    *diameter = value
                }
                (HoleShape::Counterbore { depth, .. }, 7) => *depth = value,
                (HoleShape::Countersink { angle, .. }, 7) => *angle = value,
                _ => return "This hole has no recess".into(),
            }
        }
        _ => return "Unknown hole field".into(),
    }
    if let Err(e) = spec.shape.validate(diameter, depth) {
        return e.message;
    }
    if doc.cylinder_hole(id).is_some() && spec.shape != HoleShape::Straight {
        let kind = spec.kind().label().to_lowercase();
        return format!("A {kind} needs a flat face to seat on. Make it a Simple or Tapped hole, or place the hole on a flat face.");
    }
    doc.set_hole_spec_on_face(id, spec, diameter, depth, face);
    spec.description(diameter)
}
