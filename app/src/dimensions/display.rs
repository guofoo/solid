//! Compose the edited sketch from its solved pose. Only label anchors use world coordinates.
use super::*;
use solid_engine::{Profile, Solved};
use solid_model::Sketch;
use solid_viewport::{
    math::{apply, M34},
    LabelLook, SceneLabel, SceneSketch, SketchLook,
};
use std::collections::HashSet;

mod guides;

#[derive(Default)]
pub struct Display {
    pub area: Option<f64>,
    pub pieces: Vec<SceneSketch>,
    pub labels: Vec<SceneLabel>,
    pub relation_rows: Vec<Vec<u64>>,
}

fn middle(a: P2, b: P2) -> P2 {
    [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]
}
fn along(a: P2, vector: P2, step: f64) -> P2 {
    let scale = step / length(vector).max(f64::EPSILON);
    [a[0] + vector[0] * scale, a[1] + vector[1] * scale]
}

struct Curves<'a> {
    geometry: &'a SketchGeometry,
    segments: HashMap<u32, Vec<[P2; 2]>>,
    winding: HashMap<u32, f64>,
    extended_lines: HashMap<u32, [P2; 2]>,
    corners: &'a HashMap<(u32, u32), [bool; 2]>,
}
impl<'a> Curves<'a> {
    fn new(sk: &Sketch, g: &'a SketchGeometry, corners: &'a HashMap<(u32, u32), [bool; 2]>) -> Self {
        let segments: HashMap<_, _> = g
            .curves
            .iter()
            .filter_map(|(id, _)| Some((*id, g.curve_segments(*id).ok()?)))
            .collect();
        let mut winding = HashMap::new();
        for (_, ids) in &sk.outlines {
            let area: f64 = ids
                .iter()
                .filter_map(|id| segments.get(id))
                .flatten()
                .map(|[a, b]| cross(*a, *b))
                .sum();
            for id in ids {
                winding.insert(*id, area.signum());
            }
        }
        let mut extended_lines = HashMap::new();
        for (_, relation) in &g.constraints {
            if let Constraint::FilletCorner(_, side, _) = *relation {
                extended_lines.entry(side).or_insert_with(|| g.dimension_ends(side).unwrap().map(|p| point(g, p)));
            }
        }
        Self {
            extended_lines,
            geometry: g,
            corners,
            segments,
            winding,
        }
    }
    fn midpoint(&self, c: u32) -> P2 {
        let edges = &self.segments[&c];
        let mid = edges.len() / 2;
        if edges.len() % 2 == 0 {
            edges[mid][0]
        } else {
            middle(edges[mid][0], edges[mid][1])
        }
    }
    fn line(&self, c: u32) -> [P2; 2] {
        self.extended_lines.get(&c).copied().unwrap_or_else(|| self.segments[&c][0])
    }
    fn angle_anchor(&self, [[p, q], [r, s]]: [[P2; 2]; 2]) -> P2 {
        let (u, v) = (sub(q, p), sub(s, r));
        let det = cross(u, v);
        let extent = length(u).min(length(v));
        let step = (extent * 0.12).clamp(1., 6.);
        // Parallel or nearly parallel lines have no nearby corner.
        if det.abs() > 1e-10 * length(u) * length(v) {
            let t = cross(sub(r, p), v) / det;
            let at = [p[0] + t * u[0], p[1] + t * u[1]];
            if length(sub(at, middle(p, q))) < 2. * length(u) && length(sub(at, middle(r, s))) < 2. * length(v) {
                let a = along(at, sub(middle(p, q), at), step);
                return along(a, sub(middle(r, s), at), step);
            }
        }
        middle(middle(p, q), middle(r, s))
    }
    fn angle_guides(&self, a: u32, b: u32, label: P2, degrees: f64) -> Vec<[P2; 2]> {
        let mut lines = [self.line(a), self.line(b)];
        let corner = self.corners.get(&(a, b));
        if let Some(reversed) = corner {
            for (line, reverse) in lines.iter_mut().zip(reversed) {
                if *reverse { line.swap(0, 1); }
            }
        }
        guides::angular(lines[0], lines[1], label, corner.is_none().then_some(degrees))
    }

    fn annotation(&self, c: Constraint) -> (P2, String, Vec<[P2; 2]>) {
        use Constraint::*;
        let at = |id| point(self.geometry, id);
        let distance = |a, b, v| {
            let anchor = middle(a, b);
            (anchor, crate::fields::field_number(v), guides::linear([a, b], anchor))
        };
        match c {
            Length(k, v) => {
                let [a, b] = self.geometry.dimension_ends(k).unwrap().map(at);
                let d = sub(b, a);
                let winding = self.winding.get(&k).copied().unwrap_or(1.);
                let anchor = along(middle(a, b), [d[1], -d[0]], winding * (v * 0.12).clamp(1., 6.));
                (anchor, crate::fields::field_number(v), guides::linear([a, b], anchor))
            }
            Diameter(k, v) => {
                let center = at(lookup(&self.geometry.curves, k).unwrap().center().unwrap());
                let anchor = along(center, [1., 1.], v * 0.62);
                (anchor, format!("Ø{}", crate::fields::field_number(v)), guides::diameter(center, anchor, v))
            }
            Radius(k, v) => {
                let c = lookup(&self.geometry.curves, k).unwrap();
                let ctr = at(c.center().unwrap());
                let direction = if matches!(c, Curve::Arc { .. }) {
                    sub(self.midpoint(k), ctr)
                } else {
                    [1., 1.]
                };
                let anchor = along(ctr, direction, v + (v * 0.4).clamp(1., 5.));
                (anchor, format!("R{}", crate::fields::field_number(v)), guides::radial(ctr, anchor, radius(self.geometry, c).unwrap()))
            }
            Distance(a, b, v) => distance(at(a), at(b), v),
            DistanceToLine(p, c, v) => distance(at(p), foot(at(p), self.line(c)), v),
            DistanceToRound(spec, v) => {
                let [a, b] = self.geometry.round_distance_witnesses(spec).unwrap();
                distance(a, b, v)
            }
            DiameterToLine(p, axis, v) => {
                let near = at(p);
                let centre = foot(near, self.line(axis));
                let direction = sub(centre, near);
                let far = [centre[0] + direction[0], centre[1] + direction[1]];
                let anchor = along(far, direction, (v * 0.12).clamp(1., 6.));
                (anchor, format!("Ø{}", crate::fields::field_number(v)), guides::diameter(centre, anchor, 2. * length(direction)))
            }
            Angle(a, b, v) => {
                let entry = self.geometry.arc_angle_rays(a, b);
                let lines = entry.unwrap_or_else(|| [self.line(a), self.line(b)]);
                let anchor = self.angle_anchor(lines);
                let guide = if entry.is_some() {
                    guides::angular(lines[0], lines[1], anchor, None)
                } else {
                    self.angle_guides(a, b, anchor, v)
                };
                (anchor, format!("{}°", crate::fields::field_number(v)), guide)
            }
            relation => {
                let (p, mark) = match relation {
                    Horizontal(a) => (self.midpoint(a), "H"),
                    Vertical(a) => (self.midpoint(a), "V"),
                    Parallel(a, _) => (self.midpoint(a), "Par"),
                    Perpendicular(a, _) => (self.midpoint(a), "Perp"),
                    Tangent(a, _) | TangentAt(a, _, _) => (self.midpoint(a), "Tan"),
                    Equal(a, _) => (self.midpoint(a), "Eq"),
                    FilletCorner(p, _, _) => (at(p), "On"),
                    ArcContact(_,a) | PointOn(_, a) => (self.midpoint(a), "On"),
                    Coincident(a, b) => (middle(at(a), at(b)), "On"),
                    OffsetRadius(_,b,_) => (self.midpoint(b),"Off"),
                    Midpoint(p,_) => (at(p),"Mid"),
                    Symmetric(a,b,_) => (middle(at(a),at(b)),"Sym"),
                    TranslationX(a,b,_) | TranslationY(a,b,_) => (middle(at(a),at(b)),"Row"),
                    HorizontalPoints(a,b) => (middle(at(a),at(b)), "H"),
                    VerticalPoints(a,b) => (middle(at(a),at(b)), "V"),
                    Fix(p) => (at(p), "Fix"),
                    _ => unreachable!(),
                };
                (p, mark.into(), Vec::new())
            }
        }
    }
}
#[cfg(test)]
pub fn compose(id: ItemId, sk: &Sketch, g: &SketchGeometry, solved: &Solved, picks: &[Pick], matrix: M34, show_marks: bool) -> Display {
    compose_with_corners(id, sk, g, solved, picks, matrix, show_marks, &g.angle_guide_reversals(), None, None)
}

pub fn compose_with_corners(id: ItemId, sk: &Sketch, g: &SketchGeometry, solved: &Solved, picks: &[Pick],
    matrix: M34, show_marks: bool, corners: &HashMap<(u32, u32), [bool; 2]>, committed: Option<&Profile>,
    fill: Option<&mut solid_engine::SketchFillCache>) -> Display {
    #[cfg(test)]
    crate::dimension_edit::DRAWS.set(crate::dimension_edit::DRAWS.get() + 1);
    let _mesh = solid_engine::sketch_trace::span("drawing");
    let curves = Curves::new(sk, g, corners);
    let (u, v, _) = solid_engine::plane_axes(sk.plane);
    let local = |p: P2| std::array::from_fn(|i| u[i] * p[0] + v[i] * p[1]);
    let vertex = |p| local(p).map(|v| v as f32);
    let free: HashSet<_> = solved.free_points.iter().copied().collect();
    let mut display = Display::default();
    let preview;
    let profile = match committed {
        Some(profile) => profile,
        None => {
            preview = Profile { outlines: sk.outlines.iter().filter_map(|(_, ids)| g.outline(ids).ok()).collect() };
            &preview
        }
    };
    let mesh = match fill {
        Some(cache) => cache.mesh(profile, sk.plane),
        None => solid_engine::sketch_mesh(profile, sk.plane),
    };
    display.area = mesh.as_ref().ok().map(|mesh| mesh.area);
    let mesh = mesh.unwrap_or_default();
    let mut fill = Some((mesh.fill_positions, mesh.fill_indices));
    let fill_look = if solved.freedom == 0 {
        SketchLook::Defined
    } else {
        SketchLook::Active
    };
    let labels = solid_engine::sketch_trace::span("labels");
    let mut guides = vec![];
    let mut rows: Vec<(P2, Vec<u64>)> = vec![];
    for &(key, c) in &g.constraints {
        if sk.datum_fix(c) || matches!(c, Constraint::FilletCorner(..)) || (!show_marks && value(c).is_none()) { continue; }
        let (at, text, guide) = curves.annotation(c);
        let text = if sk.is_reference_dimension(c) { format!("({text})") } else { text };
        guides.extend(guide.into_iter().map(|line| line.map(vertex)));
        let dimension = value(c).is_some();
        let id = u64::from(key);
        if !dimension {
            if let Some((_, row)) = rows.iter_mut().find(|(p, _)| *p == at) {
                row.push(id)
            } else {
                rows.push((at, vec![id]))
            }
        }
        let look = if picks.contains(&Pick::Label(key)) {
            LabelLook::Picked
        } else if dimension {
            LabelLook::Dimension
        } else {
            LabelLook::Relation
        };
        let clear_of = if let Constraint::Radius(arc, _) = c {
            lookup(&g.curves, arc).and_then(|curve| {
                let Curve::Arc { center, start, end, .. } = curve else { return None };
                g.constraints.iter().find_map(|(_, relation)| match *relation {
                    Constraint::FilletCorner(corner, _, contact) if contact == start || contact == end =>
                        Some([center, corner].map(|p| apply(&matrix, local(point(g, p))))),
                    _ => None,
                })
            })
        } else { None };
        display.labels.push(SceneLabel {
            id,
            text,
            look,
            at: apply(&matrix, local(at)),
            clear_of,
        });
    }
    display.relation_rows = rows.into_iter().map(|(_, row)| row).collect();
    drop(labels);
    let look = |picked, free| {
        if picked {
            SketchLook::Preview
        } else if free {
            SketchLook::Active
        } else {
            SketchLook::Defined
        }
    };
    let corners: HashSet<_> = g.constraints.iter().filter_map(|(_, c)| match c {
        Constraint::FilletCorner(p, _, _) => Some(*p), _ => None,
    }).collect();
    let (ends, branches) = sk.outline_marks();
    let ends: HashSet<_> = ends.into_iter().collect();
    let branches: HashSet<_> = branches.into_iter().collect();
    for style in [
        SketchLook::Guide,
        SketchLook::Referenced,
        SketchLook::Construction,
        SketchLook::PickedConstruction,
        SketchLook::Defined,
        SketchLook::Active,
        SketchLook::Preview,
        SketchLook::OpenEnd,
        SketchLook::Junction,
    ] {
        let mut points: Vec<_> = g
            .points
            .iter()
            .filter(|(id, _)| {
                if sk.is_datum_point(*id) { return false; }
                let picked = picks.contains(&Pick::Point(*id));
                let point_look = if branches.contains(id) { SketchLook::Junction }
                    else if ends.contains(id) { SketchLook::OpenEnd } else if corners.contains(id) {
                    if picked { SketchLook::PickedConstruction } else { SketchLook::Construction }
                } else { look(picked, free.contains(id)) };
                point_look == style
            })
            .map(|(_, p)| vertex(*p))
            .collect();
        let origin = if picks.contains(&Pick::Datum(SketchDatum::Origin)) { SketchLook::Preview } else { SketchLook::Guide };
        if style == origin { points.push(vertex([0.; 2])); }
        let mut lines = if style == SketchLook::Guide {
            std::mem::take(&mut guides)
        } else {
            vec![]
        };
        if style == SketchLook::Construction {
            lines.extend(g.constraints.iter().filter_map(|(_, c)| match c {
                Constraint::FilletCorner(p, _, contact) => Some([*p, *contact].map(|id| vertex(point(g, id)))),
                _ => None,
            }));
        }
        if style == SketchLook::PickedConstruction {
            for pick in picks {
                if let Pick::Datum(datum) = pick {
                    if let Some(axis) = datum.line() {
                        let span = g.points.iter().flat_map(|(_, p)| p.map(f64::abs)).fold(10., f64::max);
                        lines.push(axis.map(|p| vertex(p.map(|x| x * span * 1.1))));
                    }
                }
            }
        }
        for &(k, c) in &g.curves {
            if sk.datum_axis(k).is_some() { continue; }
            let movable = c
                .center()
                .into_iter()
                .chain(c.ends().into_iter().flat_map(|(a, b)| [a, b]))
                .any(|p| free.contains(&p));
            let picked = picks.contains(&Pick::Curve(k));
            let curve_look = if sk.is_part_curve(k) { if picked {SketchLook::Preview} else {SketchLook::Referenced} } else if sk.is_construction(k) {
                if picked { SketchLook::PickedConstruction } else { SketchLook::Construction }
            } else {
                look(picked, movable || solved.free_radii.contains(&k))
            };
            if curve_look == style {
                lines.extend(curves.segments[&k].iter().map(|line| line.map(vertex)));
            }
        }
        let (positions, indices) = if style == fill_look {
            fill.take().unwrap()
        } else {
            Default::default()
        };
        if !(points.is_empty() && lines.is_empty() && indices.is_empty()) {
            display.pieces.push(SceneSketch {
                id,
                matrix,
                look: style,
                lines: Arc::new(lines),
                points: Arc::new(points),
                fill_positions: Arc::new(positions),
                fill_indices: Arc::new(indices),
            });
        }
    }
    display
}

#[cfg(test)]
#[test]
fn a_negative_right_angle_spans_one_clockwise_quadrant_and_a_reflex_angle_spans_three() {
    let sk = Sketch::new(solid_engine::Plane::Xy);
    let mut g = SketchGeometry::default();
    g.points.extend([(1, [0., 0.]), (2, [10., 0.]), (3, [2., 3.]), (4, [2., -7.])]);
    g.curves.extend([(1, Curve::Line { a: 1, b: 2 }), (2, Curve::Line { a: 3, b: 4 })]);
    let corners = g.angle_guide_reversals();
    let curves = Curves::new(&sk, &g, &corners);
    for (degrees, count, direction) in [(-90., 12, -1.), (270., 36, 1.)] {
        let (_, _, guide) = curves.annotation(Constraint::Angle(1, 2, degrees));
        assert_eq!(guide.len(), count + 4);
        assert!((guide[0][1][1] - guide[0][0][1]) * direction > 0.);
    }
}

#[cfg(test)]
#[test]
fn three_hundred_angle_guides_share_one_set_of_corner_directions() {
    let mut g = SketchGeometry::default();
    for j in 1..=300 {
        let (p, c) = (4*j, 2*j);
        g.points.extend([(p, [4.*j as f64, 10.]), (p+1, [4.*j as f64+1., 10.]),
            (p+2, [4.*j as f64, 11.]), (p+3, [0., 0.])]);
        g.curves.extend([(c, Curve::Line { a:p, b:p+1 }), (c+1, Curve::Line { a:p, b:p+2 }),
            (601+j, Curve::Circle { center:p+3, radius:20.+f64::from(j) })]);
        if j > 1 { g.constraints.push((c+1, Constraint::Coincident(p-1, p+3))); }
        g.constraints.push((c, Constraint::Angle(c, c+1, 90.)));
    }
    let sk = Sketch::new(solid_engine::Plane::Xy);
    let corners = g.angle_guide_reversals();
    let curves = Curves::new(&sk, &g, &corners);
    use makepad_widgets::makepad_draw::makepad_platform::makepad_hal::clock::thread_cpu_ns;
    let start = thread_cpu_ns();
    for j in 1..=300 {
        let guide = curves.angle_guides(j*2, j*2+1, [4.*j as f64,10.], 90.);
        assert_eq!(guide.len(), 16);
    }
    let cpu = std::time::Duration::from_nanos(thread_cpu_ns() - start);
    println!("300 angle guides including strokes: {cpu:?} CPU");
    assert!(cpu < std::time::Duration::from_millis(40));
}

#[cfg(test)]
#[test]
fn angle_guides_start_at_the_retained_corner_in_both_pick_orders() {
    let mut g = SketchGeometry::default();
    g.points.extend([(1, [-10., 0.]), (2, [0., 0.]), (3, [0., 10.]), (4, [-2., 0.]), (5, [0., 2.])]);
    g.curves.extend([(1, Curve::Line { a: 1, b: 4 }), (2, Curve::Line { a: 5, b: 3 })]);
    g.constraints.extend([(1, Constraint::FilletCorner(2, 1, 4)), (2, Constraint::FilletCorner(2, 2, 5))]);
    for (a, b) in [(1, 2), (2, 1)] {
        g.constraints.push((3, Constraint::Angle(a, b, 90.)));
        let corners = g.angle_guide_reversals();
        let sk = Sketch::new(solid_engine::Plane::Xy);
        let curves = Curves::new(&sk, &g, &corners);
        let guide = curves.angle_guides(a, b, [-3., 3.], 90.);
        let radius = length(guide[0][0]);
        for point in guide[..12].iter().flatten() {
            assert!((length(*point) - radius).abs() < 1e-8);
            assert!(point[0] <= 1e-8 && point[1] >= -1e-8);
        }
        g.constraints.pop();
    }
}

/// Driving dimensions in the same sketch frame as their labels in Edit Sketch.
pub(crate) fn feature_labels(sk: &Sketch, g: &SketchGeometry, matrix: M34) -> Vec<(u32, [f64; 3], String, f64)> {
    if !g.constraints.iter().any(|(_, c)| value(*c).is_some()) { return Vec::new(); }
    let corners = g.angle_guide_reversals();
    let curves = Curves::new(sk, g, &corners);
    let (u,v,_) = solid_engine::plane_axes(sk.plane);
    g.constraints.iter().filter_map(|&(key,c)| {
        if sk.is_reference_dimension(c) { return None; }
        let number = value(c)?;
        let (at,text,_) = curves.annotation(c);
        Some((key, apply(&matrix, std::array::from_fn(|i| u[i]*at[0]+v[i]*at[1])), text, number))
    }).collect()
}
