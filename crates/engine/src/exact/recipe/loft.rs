//! Two parallel drawings in one grid. The first drawing owns the curve order,
//! even when the second grid faces the other way or starts off to one side.
use super::{explain, loft_rectangle, supported_length};
use crate::display::{dot, sub};
use crate::{BuildError, Outline, ProfileSection, Segment, SketchFrame, P2};
use makepad_csg_graph as g;

enum Reason {
    Count,
    Gap,
    RoundAndStraight,
    RectangleSides,
    DifferentOutlines,
}

impl Reason {
    fn error(self) -> BuildError {
        explain(match self {
            Self::Count => "an exact loft needs two sections",
            Self::Gap => "an exact loft needs a gap from 0.05 to 100000 mm",
            Self::RoundAndStraight => {
                "a loft between a round and a straight-sided section uses triangles"
            }
            Self::RectangleSides => {
                "an exact loft needs the sides of the rectangles to be parallel"
            }
            Self::DifferentOutlines => {
                "an exact loft needs identical outlines here, directly in line"
            }
        })
    }
}

pub(super) enum Join {
    Prism,
    Skin {
        sections: Vec<g::LoftSection>,
        sides: Vec<Option<usize>>,
        turn: f64,
    },
}

// Only discard round-off in the rigid change of coordinates, not a modelling tolerance.
fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 128. * f64::EPSILON * (1. + a.abs().max(b.abs()))
}

fn conversion(a: SketchFrame, b: SketchFrame) -> (f64, impl Fn(P2) -> P2) {
    let (u, v, n) = a.axes();
    let (x, y, _) = b.axes();
    let delta = sub(b.position, a.position);
    // Cancellation in a dot product can leave a small in-plane residue
    // even when two distant origins are exactly one normal apart.
    let scale = delta.into_iter().map(f64::abs).fold(1., f64::max);
    let row = |axis| {
        let component = |e| {
            let c = dot(axis, e);
            if close(c, c.round()) {
                c.round()
            } else {
                c
            }
        };
        let shift = dot(axis, delta);
        [
            component(x),
            component(y),
            if shift.abs() <= 8. * f64::EPSILON * scale { 0. } else { shift },
        ]
    };
    let rows = [row(u), row(v)];
    (dot(n, delta), move |[s, t]| {
        rows.map(|[i, j, k]| s * i + t * j + k)
    })
}

pub(super) fn prepare(
    sections: &[ProfileSection],
) -> Result<(&ProfileSection, f64, Join), BuildError> {
    let [a, b] = sections else {
        return Err(Reason::Count.error());
    };
    crate::validate_loft_sections(sections)?;
    let (height, map) = conversion(a.frame, b.frame);
    if !supported_length(height.abs()) {
        return Err(Reason::Gap.error());
    }
    let first = &a.profile.outlines[0];
    let second = &b.profile.outlines[0];
    let (lo, hi, sides, turn) = match (first, second) {
        (
            Outline::Circle {
                center: p,
                radius: r,
            },
            Outline::Circle {
                center: q,
                radius: s,
            },
        ) => {
            let center = map(*q);
            if r == s && (0..2).all(|i| close(p[i], center[i])) {
                return Ok((a, height, Join::Prism));
            }
            (
                first.clone(),
                Outline::Circle { center, radius: *s },
                vec![Some(0)],
                0.,
            )
        }
        (Outline::Circle { .. }, other) | (other, Outline::Circle { .. }) => {
            return Err(if rectangle(other).is_some() {
                Reason::RoundAndStraight
            } else {
                Reason::DifferentOutlines
            }
            .error());
        }
        _ => {
            if first.same_trace(second, &map, close) {
                return Ok((a, height, Join::Prism));
            }
            let Some((lo, sides, axis)) = rectangle(first) else {
                return Err(Reason::DifferentOutlines.error());
            };
            let Some(mapped) = corners(second).and_then(|points| aligned(points.map(map), axis))
            else {
                return Err(if rectangle(second).is_some() {
                    Reason::RectangleSides
                } else {
                    Reason::DifferentOutlines
                }
                .error());
            };
            (lo, mapped.0, sides, axis[1].atan2(axis[0]).to_degrees())
        }
    };
    let section = |outline: Outline, at| {
        Ok::<_, BuildError>(g::LoftSection {
            sketch: g::Sketch::new(vec![outline.shape()?]),
            at,
            frame: None,
        })
    };
    let sections = vec![section(lo, 0.)?, section(hi, height)?];
    Ok((
        a,
        height,
        Join::Skin {
            sections,
            sides,
            turn,
        },
    ))
}

fn corners(outline: &Outline) -> Option<[P2; 4]> {
    match outline {
        Outline::Rect { .. } => {
            let [lo, hi] = outline.bounds();
            Some([lo, [hi[0], lo[1]], hi, [lo[0], hi[1]]])
        }
        Outline::Path { start, segments } => {
            let [Segment::Line { to: a }, Segment::Line { to: b }, Segment::Line { to: c }, rest @ ..] =
                segments.as_slice()
            else {
                return None;
            };
            if !(rest.is_empty() || matches!(rest, [Segment::Line {to}] if to==start)) {
                return None;
            }
            Some([*start, *a, *b, *c])
        }
        Outline::Circle { .. } => None,
    }
}

// Preserve the existing kernel orientation wherever possible. For an oblique
// first rectangle, express both in axes along its sides, then turn the skin back.
fn rectangle(outline: &Outline) -> Option<(Outline, Vec<Option<usize>>, P2)> {
    if let Some((rect, sides)) = loft_rectangle(outline) {
        return Some((rect, sides, [1., 0.]));
    }
    let points = corners(outline)?;
    let [x, y] = std::array::from_fn(|i| points[1][i] - points[0][i]);
    let len = x.hypot(y);
    let axis = [x / len, y / len];
    let (rect, sides) = aligned(points, axis)?;
    Some((rect, sides, axis))
}

fn aligned(points: [P2; 4], [x, y]: P2) -> Option<(Outline, Vec<Option<usize>>)> {
    let mut p = points.map(|[a, b]| [x * a + y * b, x * b - y * a]);
    // Collapse round-off on corresponding coordinates before the strict
    // four-corners check. Keep curve order for the side-to-line translation.
    for i in 1..4 {
        for j in 0..2 {
            if let Some(k) = (0..i).find(|&k| close(p[k][j], p[i][j])) {
                p[i][j] = p[k][j];
            }
        }
    }
    loft_rectangle(&Outline::Path {
        start: p[0],
        segments: p[1..].iter().map(|&to| Segment::Line { to }).collect(),
    })
}
