//! Expand the knot distributions implicit in the Part 42 spline subtype.
//! Use the ordinary explicit-knot reader and writer for all subsequent operations.
use super::part21::{Id, Record, Value};
use std::collections::BTreeSet;

enum Distribution {
    Bezier,
    QuasiUniform,
    Uniform,
}

impl Distribution {
    fn axis(&self, degree: &Value, count: usize) -> Option<(Value, Value)> {
        let d = degree.num().ok()?;
        if d.fract() != 0. || !(1.0..=32.).contains(&d) || count <= d as usize {
            return None;
        }
        let d = d as usize;
        let spans = count - d;
        let (mults, knots): (Vec<_>, Vec<_>) = match self {
            Self::Bezier if spans != 1 => return None,
            Self::Bezier | Self::QuasiUniform => (0..=spans)
                .map(|i| {
                    (
                        if i == 0 || i == spans { d + 1 } else { 1 },
                        i as f64 / spans as f64,
                    )
                })
                .unzip(),
            // Single knots. The active interval lies between knots d and count.
            Self::Uniform => (0..=count + d)
                .map(|i| (1, (i as f64 - d as f64) / spans as f64))
                .unzip(),
        };
        Some((
            Value::List(
                mults
                    .into_iter()
                    .map(|m| Value::Integer(m as i64))
                    .collect(),
            ),
            Value::List(knots.into_iter().map(Value::Number).collect()),
        ))
    }
}

// Leave a malformed implicit record in place: its own face/edge will be refused,
// while an independent solid elsewhere in the exchange file can still be read.
pub(super) fn expand(row: &mut Record, id: Id, normalized_uv: &mut BTreeSet<Id>) -> Option<()> {
    let (index, distribution, surface) = row.iter().enumerate().find_map(|(i, (tag, _))| {
        let (form, kind) = tag.rsplit_once('_')?;
        let surface = match kind {
            "CURVE" => false,
            "SURFACE" => true,
            _ => return None,
        };
        let distribution = match form {
            "BEZIER" => Distribution::Bezier,
            "QUASI_UNIFORM" => Distribution::QuasiUniform,
            "UNIFORM" => Distribution::Uniform,
            _ => return None,
        };
        Some((i, distribution, surface))
    })?;
    let base = if surface {
        "B_SPLINE_SURFACE"
    } else {
        "B_SPLINE_CURVE"
    };
    let simple = row.len() == 1;
    let fields = if simple {
        row[index].1.get(1..)?
    } else {
        row.iter().find(|(tag, _)| tag == base)?.1.as_slice()
    };
    if fields.len() != (if surface { 7 } else { 5 }) || (!simple && !row[index].1.is_empty()) {
        return None;
    }
    let mut parameters = if surface {
        let net = fields.get(2)?.list().ok()?;
        let (mu, u) = distribution.axis(fields.first()?, net.len())?;
        let (mv, v) = distribution.axis(fields.get(1)?, net.first()?.list().ok()?.len())?;
        vec![mu, mv, u, v]
    } else {
        let poles = fields.get(1)?.list().ok()?;
        let (m, t) = distribution.axis(fields.first()?, poles.len())?;
        vec![m, t]
    };
    parameters.push(Value::Enum("UNSPECIFIED".into()));
    // These equally spaced knots define the geometry up to affine reparameterization.
    // Record where our chart was chosen, so a preferred authored UV trim cannot be
    // reinterpreted in that chart without an explicit parameter range in the file.
    if surface && !matches!(distribution, Distribution::Bezier) {
        normalized_uv.insert(id);
    }
    row[index].0 = format!("{base}_WITH_KNOTS");
    row[index].1.extend(parameters);
    if !simple {
        row.sort_by(|a, b| a.0.cmp(&b.0));
    }
    Some(())
}
