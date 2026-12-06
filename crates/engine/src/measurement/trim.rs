//! True circular boundaries are needed when the nearest point is on a bore or a disk rim.
use super::*;
use crate::Mesh;
use makepad_csg_graph::BrepEntity;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub(super) enum Boundary {
    Segment(Pair),
    Circle { center: P3, radius: f64 },
}

/// A planar face whose trims can be measured without the display facets.
#[derive(Clone, Debug)]
pub(crate) struct Region {
    pub(super) origin: P3,
    pub(super) normal: P3,
    pub(super) u: P3,
    pub(super) v: P3,
    pub(super) boundaries: Vec<Boundary>,
}

#[derive(Clone, Debug)]
pub(crate) struct FaceTrim {
    pub(super) region: Option<Region>,
    seat: Option<crate::RoundGeometry>,
}

impl FaceTrim {
    /// Complete circles project as circles when the sweep is normal to this face.
    pub(crate) fn sweep_footprint(
        &self,
        project: &impl Fn(P3) -> P3,
        [lo, hi]: [crate::P2; 2],
    ) -> Option<(crate::sketch::footprint::Footprint, [crate::P2; 2])> {
        let region = self.region.as_ref()?;
        if !region.curved() {
            return None;
        }
        let project = |p| {
            let [x, y, _] = project(p);
            [x, y]
        };
        let mut bounds = [[f64::INFINITY; 2], [f64::NEG_INFINITY; 2]];
        let mut enclose = |p: crate::P2| {
            for i in 0..2 {
                bounds[0][i] = bounds[0][i].min(p[i]);
                bounds[1][i] = bounds[1][i].max(p[i]);
            }
        };
        let mut lines = Vec::new();
        let mut circles = Vec::new();
        for edge in &region.boundaries {
            match *edge {
                Boundary::Segment(pair) => {
                    let [a, b] = pair.map(project);
                    enclose(a);
                    enclose(b);
                    lines.push([a, b]);
                }
                Boundary::Circle { center, radius } => {
                    let p = project(center);
                    enclose(p.map(|v| v - radius));
                    enclose(p.map(|v| v + radius));
                    circles.push((p, radius));
                }
            }
        }
        if !circles.iter().any(|&(p, r)| (0..2).all(|i| p[i] + r >= lo[i] && p[i] - r <= hi[i])) {
            return None;
        }
        Some((crate::sketch::footprint::Footprint::from_trims(lines, circles), bounds))
    }
}

impl FaceTrim {
    /// Does a projected trim cross the open annulus of a drill seat? A boundary
    /// wholly inside the shaft does not interrupt the seat. Tangency is allowed.
    pub(crate) fn crosses_seat(&self, center: P3, axis: P3, shaft: f64, mouth: f64) -> Option<bool> {
        let region = self.region.as_ref()?;
        let project = |p| {
            let v = sub(p, center);
            at(v, axis, -dot(v, axis))
        };
        let center_of_drill = center;
        for edge in &region.boundaries {
            let (low, high) = match *edge {
                Boundary::Segment([a, b]) => {
                    let (a, b) = (project(a), project(b));
                    let ab = sub(b, a);
                    let t = if norm2(ab) == 0. { 0. } else { (-dot(a, ab) / norm2(ab)).clamp(0., 1.) };
                    (norm2(at(a, ab, t)).sqrt(), norm2(a).max(norm2(b)).sqrt())
                }
                Boundary::Circle { center, radius } => {
                    let distance = norm2(project(center)).sqrt();
                    if cross(region.normal, axis) == [0.;3] {
                        ((distance - radius).abs(), distance + radius)
                    } else {
                        let mut low = f64::INFINITY;
                        let mut high = 0.0_f64;
                        let line = Line::axis(center_of_drill, axis);
                        circle_line_extrema(center, radius, region.normal, line, |q| {
                            let d = norm2(sub(q,line.nearest(q))).sqrt();
                            low = low.min(d);
                            high = high.max(d);
                        });
                        (low, high)
                    }
                }
            };
            if low < mouth && high > shaft { return Some(true); }
        }
        Some(false)
    }

    /// Whether `q`, on this face's plane, is on the face, decided by its exact boundary
    /// (lines and full circles), the same at every azimuth. A point on the boundary is on
    /// the face. `None` when the face's boundary is not known exactly.
    pub(crate) fn contains(&self, q: P3) -> Option<bool> {
        let scale = q.iter().map(|x| x.abs()).fold(1., f64::max);
        self.contains_with_margin(q, 1e-9 + 64. * f64::EPSILON * scale)
    }

    // A seat whose open annulus crosses no edge needs only a strict interior witness.
    pub(crate) fn contains_with_margin(&self, q: P3, on: f64) -> Option<bool> {
        let region = self.region.as_ref()?;
        let q = at(q, region.normal, -dot(sub(q, region.origin), region.normal));
        let mut inside = false;
        for edge in &region.boundaries {
            match *edge {
                Boundary::Segment([a, b]) => {
                    let (a_rel, b_rel) = (sub(a, q), sub(b, q));
                    let (ay, by) = (dot(a_rel, region.v), dot(b_rel, region.v));
                    if (ay > 0.) != (by > 0.) {
                        let (ax, bx) = (dot(a_rel, region.u), dot(b_rel, region.u));
                        if ax + (bx - ax) * (-ay / (by - ay)) > 0. {
                            inside = !inside;
                        }
                    }
                    if norm2(sub(Line::edge(a, b).nearest(q), q)) <= on * on {
                        return Some(true);
                    }
                }
                Boundary::Circle { center, radius } => {
                    let delta = sub(q, center);
                    let radial = at(delta, region.normal, -dot(delta, region.normal));
                    let r = norm2(radial).sqrt();
                    if (r - radius).abs() <= on {
                        return Some(true);
                    }
                    if r < radius {
                        inside = !inside;
                    }
                }
            }
        }
        Some(inside)
    }
}

impl Mesh {
    /// A counterbore seat can supply its hole axis or its bounded planar face.
    pub fn counterbore_axis(&self, face: u32) -> Option<crate::RoundGeometry> {
        self.measure_trims.get(&face)?.seat
    }
}

pub(crate) fn collect(
    mesh: &Mesh,
    ids: &HashMap<u32, u32>,
    edges: &[BrepEntity],
) -> HashMap<u32, FaceTrim> {
    let mut by_face = HashMap::<u32, Vec<&BrepEntity>>::new();
    for edge in edges {
        if edge.faces.len() == 2 && edge.faces[0] == edge.faces[1] {
            continue; // A periodic seam does not bound a face.
        }
        for id in &edge.faces {
            if let Some(&idx) = ids.get(id) {
                if mesh.face_info[idx as usize].normal.is_some() {
                    by_face.entry(idx).or_default().push(edge);
                }
            }
        }
    }
    by_face
        .into_iter()
        .filter_map(|(idx, edges)| {
            let face = &mesh.face_info[idx as usize];
            let region = Region::from_edges(face.middle, face.normal?, &edges);
            let seat = counterbore_axis(mesh, ids, idx, &edges);
            Some((idx, FaceTrim { region, seat }))
        })
        .collect()
}

/// A counterbore changes from a wider cylinder above its floor to a coaxial
/// narrower one below. Use the adjacent surfaces, so trimmed seats, imported
/// solids and copies have the same rule even without document names.
fn counterbore_axis(
    mesh: &Mesh,
    ids: &HashMap<u32, u32>,
    face: u32,
    edges: &[&BrepEntity],
) -> Option<crate::RoundGeometry> {
    let floor = &mesh.face_info[face as usize];
    let n = floor.normal?;
    let mut walls = Vec::new();
    for edge in edges {
        if edge.kind != "circle" { continue; }
        let Some(side) = edge.faces.iter().filter_map(|id| ids.get(id)).find(|&&i| i != face) else { continue };
        let Some(cylinder) = mesh.round_face(*side as usize) else { continue };
        if norm2(cross(cylinder.axis, n)) > 1e-20 { continue; }
        let above = dot(sub(mesh.face_info[*side as usize].middle, floor.middle), n) > 0.;
        walls.push((cylinder, above));
    }
    let mut axes = walls.iter().filter_map(|&(outer, above)| {
        if !above { return None; }
        walls.iter().any(|&(inner, higher)| {
            !higher && inner.diameter < outer.diameter
                && norm2(cross(sub(inner.center, outer.center), n)) < 1e-14
        }).then_some(outer)
    });
    let axis = axes.next()?;
    axes.all(|other| other == axis).then_some(axis)
}

impl Region {
    fn from_edges(origin: P3, normal: P3, edges: &[&BrepEntity]) -> Option<Self> {
        let mut boundaries = Vec::with_capacity(edges.len());
        for &edge in edges {
            let first = *edge.points.first()?;
            let last = *edge.points.last()?;
            boundaries.push(if crate::repeat::straight_edge(edge) {
                Boundary::Segment([first, last])
            } else if edge.kind == "circle" && norm2(sub(first, last)) < 1e-18 {
                let circle = crate::repeat::circular_edge(&edge.points, std::iter::once(edge))?;
                Boundary::Circle {
                    center: circle.center,
                    radius: circle.diameter / 2.,
                }
            } else {
                return None;
            });
        }
        let reference = if normal[0].abs() < 0.8 {
            [1., 0., 0.]
        } else {
            [0., 1., 0.]
        };
        let u = unit(cross(normal, reference))?;
        let v = cross(normal, u);
        Some(Self {
            origin,
            normal,
            u,
            v,
            boundaries,
        })
    }

    pub(super) fn placed(&self, place: impl Fn(P3) -> P3) -> Option<Self> {
        let origin = place(self.origin);
        let u = unit(sub(place(at(self.origin, self.u, 1.)), origin))?;
        let v = unit(sub(place(at(self.origin, self.v, 1.)), origin))?;
        let normal = unit(cross(u, v))?;
        let boundaries = self
            .boundaries
            .iter()
            .map(|edge| match *edge {
                Boundary::Segment(pair) => Boundary::Segment(pair.map(&place)),
                Boundary::Circle { center, radius } => Boundary::Circle {
                    center: place(center),
                    radius,
                },
            })
            .collect();
        Some(Self {
            origin,
            normal,
            u,
            v: cross(normal, u),
            boundaries,
        })
    }

    pub(super) fn curved(&self) -> bool {
        self.boundaries
            .iter()
            .any(|b| matches!(b, Boundary::Circle { .. }))
    }

    pub(super) fn nearest(&self, p: P3) -> P3 {
        let q = at(p, self.normal, -dot(sub(p, self.origin), self.normal));
        let mut inside = false;
        let mut best = None::<Best>;
        for edge in &self.boundaries {
            let candidate = match *edge {
                Boundary::Segment([a, b]) => {
                    // Cross a ray from q in the local u direction. The half-open
                    // y interval counts a shared vertex once, even at a corner.
                    let a_rel = sub(a, q);
                    let b_rel = sub(b, q);
                    let ay = dot(a_rel, self.v);
                    let by = dot(b_rel, self.v);
                    if (ay > 0.) != (by > 0.) {
                        let ax = dot(a_rel, self.u);
                        let bx = dot(b_rel, self.u);
                        if ax + (bx - ax) * (-ay / (by - ay)) > 0. {
                            inside = !inside;
                        }
                    }
                    Line::edge(a, b).nearest(q)
                }
                Boundary::Circle { center, radius } => {
                    let delta = sub(q, center);
                    let radial = at(delta, self.normal, -dot(delta, self.normal));
                    if norm2(radial) < radius * radius {
                        inside = !inside;
                    }
                    let dir = if norm2(radial) < radius * radius * 1e-26 {
                        self.u
                    } else {
                        unit(radial).unwrap_or(self.u)
                    };
                    at(center, dir, radius)
                }
            };
            match &mut best {
                Some(b) => b.consider([q, candidate]),
                None => best = Some(Best::new([q, candidate])),
            }
        }
        if inside {
            q
        } else {
            best.unwrap().points[1]
        }
    }

    pub(super) fn to_line(&self, line: Line) -> Pair {
        let slope = dot(line.along, self.normal);
        let t = if slope == 0. {
            0.
        } else {
            dot(sub(self.origin, line.at), self.normal) / slope
        };
        let p = line.place(t);
        let q = self.nearest(p);
        let projection = at(p, self.normal, -dot(sub(p, self.origin), self.normal));
        if norm2(sub(q, projection)) < 1e-22 || norm2(cross(line.along, self.normal)) < 1e-28 {
            return [q, p]; // Nearest in the plane, or constant projection down a bore.
        }
        let mut best = Best::new([q, p]);
        if let Some(end) = line.extent {
            for p in [line.at, line.place(end)] {
                best.consider([self.nearest(p), p]);
            }
        }
        for boundary in &self.boundaries {
            match *boundary {
                Boundary::Segment([a, b]) => best.consider(Line::edge(a, b).closest(line)),
                Boundary::Circle { center, radius } => {
                    circle_to_line(center, radius, self.normal, line, &mut best)
                }
            }
        }
        best.points
    }

    pub(super) fn to_piece(&self, other: Piece) -> Option<Pair> {
        match other {
            Piece::Point(p) => Some([self.nearest(p), p]),
            Piece::Line(l) => Some(self.to_line(l)),
            _ => None,
        }
    }

    pub(super) fn plane_distance(&self, plane: FacePick) -> f64 {
        let signed = |p| dot(sub(p, plane.point), plane.normal);
        let mut low = f64::INFINITY;
        let mut high = f64::NEG_INFINITY;
        for boundary in &self.boundaries {
            let (a, b) = match *boundary {
                Boundary::Segment([a, b]) => (signed(a), signed(b)),
                Boundary::Circle { center, radius } => {
                    let spread = radius * norm2(cross(self.normal, plane.normal)).sqrt();
                    (signed(center) - spread, signed(center) + spread)
                }
            };
            low = low.min(a.min(b));
            high = high.max(a.max(b));
        }
        low.max(-high).max(0.)
    }
}

/// Interior minima on the rim occur where its tangent is perpendicular to
/// the separation from the infinite line. Segment endpoints are tested above.
fn circle_to_line(center: P3, radius: f64, normal: P3, line: Line, best: &mut Best) {
    circle_line_extrema(center, radius, normal, line, |q| { best.consider([q,line.nearest(q)]); });
}

fn circle_line_extrema(center: P3, radius: f64, normal: P3, line: Line, mut visit: impl FnMut(P3)) {
    let in_plane = at(line.along, normal, -dot(line.along, normal));
    let Some(mut u) = unit(in_plane) else { return };
    let mut v = cross(normal, u);
    let delta = sub(line.at, center);
    let offset = at(delta, line.along, -dot(delta, line.along));
    // Apart from a constant the squared distance is proportional to
    // F sin²(t) - 2D cos(t) - 2E sin(t), where t runs around the rim.
    let mut d = dot(offset, u);
    let mut e = dot(offset, v);
    let mut f = radius * norm2(in_plane);
    if d.abs() > e.abs() {
        std::mem::swap(&mut u, &mut v);
        std::mem::swap(&mut d, &mut e);
        f = -f;
    }
    let mut consider = |x: f64, y: f64| {
        let q = at(at(center, u, radius * x), v, radius * y);
        visit(q);
    };
    for (x, y) in [(1., 0.), (-1., 0.), (0., 1.), (0., -1.)] {
        consider(x, y);
    }
    // tan(t/2) turns the zero derivative into a quartic. The four
    // axis points above include the pole t=pi and the constant case.
    let coefficients = [-e, 2. * (f + d), 0., 2. * (d - f), e];
    let scale = coefficients.iter().fold(0.0_f64, |a, b| a.max(b.abs()));
    if scale > 0. {
        let roots = makepad_csg_brep::geom::polynomial::solve_quartic(
            &coefficients.map(|x| x / scale),
            1e-13,
        );
        for &t in roots.as_slice() {
            let (y, x) = (2. * t.atan()).sin_cos();
            consider(x, y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn disk() -> Region {
        Region {
            origin: [0.; 3],
            normal: [0., 0., 1.],
            u: [1., 0., 0.],
            v: [0., 1., 0.],
            boundaries: vec![Boundary::Circle {
                center: [0.; 3],
                radius: 5.,
            }],
        }
    }

    #[test]
    fn skew_disks_measure_between_rims_or_to_the_face_interior() {
        let a = disk();
        for (x, want) in [(9., 65f64.sqrt()), (0., 7.), (5., 7.)] {
            let t = 0.37_f64;
            let b = a
                .placed(|[x0, y0, z0]| {
                    [
                        x + z0,
                        x0 * t.cos() + y0 * t.sin(),
                        12. + y0 * t.cos() - x0 * t.sin(),
                    ]
                })
                .unwrap();
            for gap in [a.measure_region(&b), b.measure_region(&a)] {
                assert!(!gap.approximate, "{x} {gap:?}");
                assert!((norm2(sub(gap.points[0], gap.points[1])).sqrt() - want).abs() < 1e-7);
            }
            assert!(
                (b.plane_distance(FacePick {
                    point: [0.; 3],
                    normal: a.normal
                }) - 7.)
                    .abs()
                    < 1e-10
            );
        }
    }

    #[test]
    fn rotating_oblique_axis_has_its_nearest_point_on_the_true_rim() {
        let disk = disk();
        // p-q points radially out and above the disk, and is normal to the
        // line. That certifies q as the unique closest point on the convex disk.
        for i in 0..72 {
            let theta = (0.15 + i as f64) * std::f64::consts::TAU / 72.;
            let (s, c) = theta.sin_cos();
            let q = [5. * c, 5. * s, 0.];
            let p = [8. * c, 8. * s, 2.];
            let axis = Line::axis(p, [2. * c - 1.5 * s, 2. * s + 1.5 * c, -3.]);
            let [on_disk, on_axis] = disk.to_line(axis);
            assert!(
                norm2(sub(on_disk, q)).sqrt() < 1e-8 && norm2(sub(on_axis, p)).sqrt() < 1e-8,
                "{i} {on_disk:?}"
            );
        }
    }

    #[test]
    fn lines_and_segments_find_the_nearest_point_on_the_true_disk_and_its_rim() {
        let disk = disk();
        for (l, distance) in [
            (Line::axis([6., 8., 5.], [5., 0., -3.]), 50f64.sqrt()),
            (Line::axis([-6., -8., -5.], [5., 0., -3.]), 50f64.sqrt()),
            (Line::edge([4., 0., 3.], [4., 0., 1.]), 1.),
            (Line::edge([6., 0., 2.], [9., 0., 3.]), 5f64.sqrt()),
            (Line::edge([-9., 5., 4.], [9., 5., 4.]), 4.),
            (Line::axis([9., 0., 0.], [1., 0., 0.]), 0.),
        ] {
            let [q, p] = disk
                .to_piece(Piece::Line(l))
                .expect("line to a circular disk");
            assert!(
                (norm2(sub(q, p)).sqrt() - distance).abs() < 1e-7,
                "{l:?} {q:?} {p:?} expected {distance}"
            );
            assert!(q[2].abs() < 1e-10 && norm2(q) <= 25. + 1e-10);
        }
    }
}

#[cfg(test)]
#[test]
fn parallel_disk_faces_measure_to_their_true_circular_boundaries() {
    use crate::{Engine, MeshEngine, Solid};
    let mesh = MeshEngine::new()
        .build(&Solid::Cylinder {
            radius: 5.,
            top_radius: 5.,
            height: 8.,
        })
        .unwrap();
    let cap = mesh.face_at([1., 4., 0.], [0., 1., 0.]).unwrap();
    let face = MeasureShape::face(&mesh, cap, |p| p).unwrap();
    for (offset, want) in [
        ([12., 3., 16.], 109f64.sqrt()),
        ([3., -4., 4.], 4.),
        ([0., 2., 0.], 2.),
    ] {
        let other =
            MeasureShape::face(&mesh, cap, |p| std::array::from_fn(|i| p[i] + offset[i])).unwrap();
        for pair in [face.measure(&other), other.measure(&face)] {
            assert!(!pair.approximate);
            assert!((norm2(sub(pair.points[0], pair.points[1])).sqrt() - want).abs() < 1e-9);
        }
    }
}

impl FaceTrim {
    pub(crate) fn convex_limits(&self) -> Option<Vec<(P3, P3)>> {
        self.region.as_ref()?.convex_limits()
    }
}

impl Region {
    /// Inward half-planes of a convex polygon with only straight trims.
    /// Checking every vertex against every trim excludes holes and re-entrant corners.
    pub(crate) fn convex_limits(&self) -> Option<Vec<(P3, P3)>> {
        let mut limits = Vec::new();
        for edge in &self.boundaries {
            let Boundary::Segment([a,b]) = *edge else {return None;};
            let mut inward=unit(cross(self.normal,sub(b,a)))?;
            if dot(inward,sub(self.origin,a))<0. {inward=inward.map(|v|-v);}
            if self.boundaries.iter().any(|edge| match edge {
                Boundary::Segment(ends)=>ends.iter().any(|&p|dot(inward,sub(p,a))< -1e-7),
                Boundary::Circle{..}=>true,
            }) {return None;}
            limits.push((a,inward));
        }
        (limits.len()>=3).then_some(limits)
    }
}
