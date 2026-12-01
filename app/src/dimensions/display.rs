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
}
impl<'a> Curves<'a> {
    fn new(sk: &Sketch, g: &'a SketchGeometry) -> Self {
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
        Self {
            geometry: g,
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
        self.segments[&c][0]
    }
    fn angle_anchor(&self, a: u32, b: u32) -> P2 {
        let [p, q] = self.line(a);
        let [r, s] = self.line(b);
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
    fn angle_guides(&self, a: u32, b: u32, label: P2) -> Vec<[P2; 2]> {
        let mut lines = [a, b].map(|line| self.geometry.dimension_ends(line).unwrap().map(|p| point(self.geometry, p)));
        let corner = self.geometry.corner_angle_offset(a, b).is_some();
        if corner {
            if let Some(far) = self.geometry.angle_far_ends(a, b) {
                for ((line, id), end) in lines.iter_mut().zip([a, b]).zip(far) {
                    if self.geometry.dimension_ends(id).is_some_and(|[start, _]| start == end) {
                        line.swap(0, 1);
                    }
                }
            }
        }
        guides::angular(lines[0], lines[1], label, corner)
    }

    fn annotation(&self, c: Constraint) -> (P2, String, Vec<[P2; 2]>) {
        use Constraint::*;
        let at = |id| point(self.geometry, id);
        let distance = |a, b, v| {
            let anchor = middle(a, b);
            (anchor, show_number(v), guides::linear([a, b], anchor))
        };
        match c {
            Length(k, v) => {
                let [a, b] = self.geometry.dimension_ends(k).unwrap().map(at);
                let d = sub(b, a);
                let winding = self.winding.get(&k).copied().unwrap_or(1.);
                let anchor = along(middle(a, b), [d[1], -d[0]], winding * (v * 0.12).clamp(1., 6.));
                (anchor, show_number(v), guides::linear([a, b], anchor))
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
                (anchor, format!("R{}", show_number(v)), guides::radial(ctr, anchor, radius(self.geometry, c).unwrap()))
            }
            Distance(a, b, v) => distance(at(a), at(b), v),
            DistanceToLine(p, c, v) => distance(at(p), foot(at(p), self.line(c)), v),
            Angle(a, b, v) => {
                let anchor = self.angle_anchor(a, b);
                (anchor, format!("{}°", show_number(v)), self.angle_guides(a, b, anchor))
            }
            relation => {
                let (p, mark) = match relation {
                    Horizontal(a) => (self.midpoint(a), "H"),
                    Vertical(a) => (self.midpoint(a), "V"),
                    Parallel(a, _) => (self.midpoint(a), "Par"),
                    Perpendicular(a, _) => (self.midpoint(a), "Perp"),
                    Tangent(a, _) => (self.midpoint(a), "Tan"),
                    Equal(a, _) => (self.midpoint(a), "Eq"),
                    FilletCorner(p, _, _) => (at(p), "On"),
                    PointOn(_, a) => (self.midpoint(a), "On"),
                    Coincident(a, b) => (middle(at(a), at(b)), "On"),
                    Fix(p) => (at(p), "Fix"),
                    _ => unreachable!(),
                };
                (p, mark.into(), Vec::new())
            }
        }
    }
}
pub fn compose(id: ItemId, sk: &Sketch, g: &SketchGeometry, solved: &Solved, picks: &[Pick], matrix: M34, show_marks: bool) -> Display {
    let curves = Curves::new(sk, g);
    let (u, v, _) = solid_engine::plane_axes(sk.plane);
    let local = |p: P2| std::array::from_fn(|i| u[i] * p[0] + v[i] * p[1]);
    let vertex = |p| local(p).map(|v| v as f32);
    let free: HashSet<_> = solved.free_points.iter().copied().collect();
    let mut display = Display::default();
    let profile = Profile {
        outlines: sk.outlines.iter().filter_map(|(_, ids)| g.outline(ids).ok()).collect(),
    };
    let mesh = solid_engine::sketch_mesh(&profile, sk.plane).unwrap_or_default();
    let mut fill = Some((mesh.fill_positions, mesh.fill_indices));
    let fill_look = if solved.freedom == 0 {
        SketchLook::Defined
    } else {
        SketchLook::Active
    };
    let mut guides = vec![];
    let mut rows: Vec<(P2, Vec<u64>)> = vec![];
    for &(key, c) in &g.constraints {
        if matches!(c, Constraint::FilletCorner(..)) || (!show_marks && value(c).is_none()) { continue; }
        let (at, text, guide) = curves.annotation(c);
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
    for style in [
        SketchLook::Guide,
        SketchLook::Construction,
        SketchLook::PickedConstruction,
        SketchLook::Defined,
        SketchLook::Active,
        SketchLook::Preview,
    ] {
        let points: Vec<_> = g
            .points
            .iter()
            .filter(|(id, _)| {
                let picked = picks.contains(&Pick::Point(*id));
                let point_look = if corners.contains(id) {
                    if picked { SketchLook::PickedConstruction } else { SketchLook::Construction }
                } else { look(picked, free.contains(id)) };
                point_look == style
            })
            .map(|(_, p)| vertex(*p))
            .collect();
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
        for &(k, c) in &g.curves {
            let movable = c
                .center()
                .into_iter()
                .chain(c.ends().into_iter().flat_map(|(a, b)| [a, b]))
                .any(|p| free.contains(&p));
            let picked = picks.contains(&Pick::Curve(k));
            let curve_look = if !curves.winding.contains_key(&k) {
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
