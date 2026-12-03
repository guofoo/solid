use super::*;

const REACH: f64 = 6.;
const SCREEN_EPS: f64 = 1e-9;
type Interval = [f64; 2];

fn lerp(a: V3, b: V3, t: f64) -> V3 {
    add(a, scale(sub(b, a), t))
}

/// Intersect a segment parameter range with the half-space whose signed
/// distances at its endpoints are a and b (inside is positive).
fn clip(range: &mut Interval, a: f64, b: f64) -> bool {
    if a < 0. && b < 0. {
        return false;
    }
    if a < 0. {
        range[0] = range[0].max(a / (a - b));
    }
    if b < 0. {
        range[1] = range[1].min(a / (a - b));
    }
    range[0] <= range[1]
}

/// A square around the pointer, clipped to the viewport and Metal depth range.
/// Coordinates are relative to the eye, with x right, y down, and z forward.
struct Aperture {
    slopes: [f64; 4],
    pointer: Vec2d,
    focal: Vec2d,
    near: f64,
    far: f64,
    perspective: bool,
}

impl Aperture {
    fn new(s: &State, abs: Vec2d) -> Self {
        let fy = 1. / s.camera.units_per_point(1., s.rect.size.y);
        let focal = dvec2(
            fy * s.rect.size.x / (s.rect.size.y.max(1.) * s.aspect()),
            fy,
        );
        let half = s.rect.size * 0.5;
        let p = abs - s.rect.pos - half;
        let (near, far) = s.camera.drawable_depths();
        // Allow for roundoff when a projected point is exactly six points away.
        let r = REACH + SCREEN_EPS;
        Self {
            slopes: [
                (p.x - r).max(-half.x) / focal.x,
                (p.x + r).min(half.x) / focal.x,
                (p.y - r).max(-half.y) / focal.y,
                (p.y + r).min(half.y) / focal.y,
            ],
            pointer: p,
            focal,
            near,
            far,
            perspective: s.camera.perspective(),
        }
    }

    fn planes(&self, [x, y, z]: V3) -> [f64; 6] {
        let [l, r, t, b] = self.slopes;
        let w = if self.perspective { z } else { 1. };
        [
            x - l * w,
            r * w - x,
            y - t * w,
            b * w - y,
            z - self.near,
            self.far - z,
        ]
    }

    fn outcode(&self, p: V3) -> u8 {
        self.planes(p)
            .into_iter()
            .enumerate()
            .fold(0, |mask, (i, d)| mask | (u8::from(d < 0.) << i))
    }

    fn clip_segment(&self, [a, b]: [V3; 2]) -> Option<Interval> {
        let mut range = [0., 1.];
        self.planes(a)
            .into_iter()
            .zip(self.planes(b))
            .all(|(a, b)| clip(&mut range, a, b))
            .then_some(range)
    }

    fn screen(&self, [x, y, z]: V3) -> Vec2d {
        let w = if self.perspective { z } else { 1. };
        dvec2(x * self.focal.x / w, y * self.focal.y / w)
    }

    /// Nearest point in projection, then undo the perspective division to
    /// recover its parameter on the original mesh segment.
    fn nearest(&self, [a, b]: [V3; 2], [lo, hi]: Interval) -> (f64, f64, f64) {
        let (p, q) = (lerp(a, b, lo), lerp(a, b, hi));
        let (u, v) = (self.screen(p), self.screen(q));
        let uv = v - u;
        let len2 = uv.x * uv.x + uv.y * uv.y;
        let s = if len2 < 1e-20 {
            f64::from(p[2] > q[2])
        } else {
            (((self.pointer.x - u.x) * uv.x + (self.pointer.y - u.y) * uv.y) / len2).clamp(0., 1.)
        };
        let dist = (u + uv * s - self.pointer).length();
        let t = if self.perspective { s * p[2] / ((1. - s) * q[2] + s * p[2]) } else { s };
        (dist, p[2] + (q[2] - p[2]) * t, lo + (hi - lo) * t)
    }
}

/// A front-facing triangle's shadow. Its half-spaces retain only the part of
/// a candidate behind the triangle, including when the section trims the shadow.
struct Occluder {
    sides: [(V3, f64); 5],
    section_side: Option<(V3, f64)>,
}

impl Occluder {
    fn new(a: V3, b: V3, c: V3, section: Option<section::Plane>, aperture: &Aperture) -> Option<Self> {
        let normal = cross(sub(b, a), sub(c, a));
        let plane = dot(normal, a);
        if aperture.perspective {
            if plane >= 0. { return None; }
            // On a ray through p the triangle is at p * plane / dot(normal, p).
            let near = add(scale(normal, aperture.near), [0., 0., -plane]);
            Some(Self {
                sides: [
                    (cross(b, a), 0.), (cross(c, b), 0.), (cross(a, c), 0.),
                    (scale(normal, -1.), plane * (1. + 1e-10)), (near, 0.),
                ],
                section_side: section.map(|cut| (add(scale(cut.normal, plane), scale(normal, cut.offset)), 0.)),
            })
        } else {
            let [nx, ny, nz] = normal;
            if nz >= 0. { return None; }
            // The parallel ray uses p.x and p.y at every depth. Its depth at
            // the triangle is (plane - nx * p.x - ny * p.y) / nz.
            let side = |p: V3, q: V3| {
                let n = [q[1] - p[1], p[0] - q[0], 0.];
                // An exact ray along a shared triangle side must not see
                // the edge behind it through a numerical gap in the shadow.
                (n, -dot(n, p) + n[0].hypot(n[1]) * 1e-9)
            };
            Some(Self {
                sides: [
                    side(a, b), side(b, c), side(c, a),
                    (scale(normal, -1.), plane + nz * 1e-9),
                    ([nx, ny, 0.], aperture.near * nz - plane),
                ],
                section_side: section.map(|cut| {
                    let [x, y, z] = cut.normal;
                    ([nz * x - z * nx, nz * y - z * ny, 0.], cut.offset * nz + z * plane)
                }),
            })
        }
    }

    fn hidden(&self, [a, b]: [V3; 2], mut range: Interval) -> Option<Interval> {
        self.sides
            .iter()
            .chain(&self.section_side)
            .all(|&(n, offset)| clip(&mut range, dot(n, a) + offset, dot(n, b) + offset))
            .then_some(range)
    }
}

struct Candidate {
    body: u64,
    edge: u32,
    local: [V3; 2],
    view: [V3; 2],
    range: Interval,
    min_distance: f64,
}

/// Transform mesh coordinates straight into eye coordinates. Shared placements
/// and trigonometry are evaluated once per body, outside the primitive loops.
struct BodyView<'a> {
    body: &'a SceneBody,
    picking: &'a picking::Picking,
    section: Option<&'a section::BodySection>,
    eye: V3,
    axes: [V3; 3],
}

impl BodyView<'_> {
    fn point(&self, p: [f32; 3]) -> V3 {
        self.local_point(p.map(f64::from))
    }

    fn local_point(&self, p: V3) -> V3 {
        let v = sub(p, self.eye);
        self.axes.map(|axis| dot(axis, v))
    }

    fn overlaps(&self, aperture: &Aperture, bounds: picking::Bounds) -> bool {
        let mut common = u8::MAX;
        for i in 0..8 {
            let p = std::array::from_fn(|k| {
                if i & (1 << k) == 0 {
                    bounds.min[k]
                } else {
                    bounds.max[k]
                }
            });
            common &= aperture.outcode(self.local_point(p));
            if common == 0 {
                return true;
            }
        }
        false
    }

    fn occluders(&self, aperture: &Aperture, out: &mut Vec<Occluder>) {
        let mesh = &self.body.mesh;
        let candidates = self.picking.triangles.query(|bounds| self.overlaps(aperture, bounds));
        #[cfg(test)]
        picking::counts::TRIANGLES.set(picking::counts::TRIANGLES.get() + candidates.len());
        let section = self.section.map(|s| section::Plane {
            normal: self.axes.map(|a| dot(s.plane.normal, a)),
            offset: s.plane.distance(self.eye),
        });
        for i in candidates {
            let tri = &mesh.indices[3 * i..3 * i + 3];
            let positions = [tri[0], tri[1], tri[2]].map(|i| mesh.positions[i as usize]);
            let [a, b, c] = positions.map(|p| self.point(p));
            let [ca, cb, cc] = [a, b, c].map(|v| aperture.outcode(v));
            if ca & cb & cc == 0 {
                let mut clip_shadow = None;
                if let Some(cut) = self.section {
                    let ds = positions.map(|p| cut.plane.distance(p.map(f64::from)));
                    if ds.iter().all(|&d| d > 0.) {
                        continue;
                    }
                    if ds.iter().any(|&d| d > 0.) {
                        clip_shadow = section;
                    }
                }
                out.extend(Occluder::new(a, b, c, clip_shadow, aperture));
            }
        }
        if let Some(section) = self.section {
            let candidates = section.picking.query(|bounds| self.overlaps(aperture, bounds));
            #[cfg(test)]
            picking::counts::TRIANGLES.set(picking::counts::TRIANGLES.get() + candidates.len());
            for i in candidates {
                let [a, b, c] = section.triangles[i].map(|p| self.local_point(p));
                if aperture.outcode(a) & aperture.outcode(b) & aperture.outcode(c) == 0 {
                    out.extend(Occluder::new(a, b, c, None, aperture));
                }
            }
        }
    }
}

impl State {
    fn edge_candidates(&self, abs: Vec2d) -> (Aperture, Vec<BodyView<'_>>, Vec<Candidate>) {
        let aperture = Aperture::new(self, abs);
        let (right, up, forward) = self.camera.basis();
        let eye = self.camera.eye();
        let mut nearby = Vec::new();
        let mut edges = Vec::new();
        for shown in &self.shown {
            let body = &shown.body;
            let view = BodyView {
                body,
                picking: &shown.render.picking,
                section: self.sections.get(&body.id),
                eye: to_local_point(&body.matrix, eye),
                axes: [right, scale(up, -1.), forward].map(|a| to_local_dir(&body.matrix, a)),
            };
            let bounds = picking::Bounds { min: body.mesh.min.map(f64::from), max: body.mesh.max.map(f64::from) };
            if !view.overlaps(&aperture, bounds) {
                continue;
            }
            let candidates = view.picking.edges.query(|bounds| view.overlaps(&aperture, bounds));
            #[cfg(test)]
            picking::counts::EDGES.set(picking::counts::EDGES.get() + candidates.len());
            for i in candidates {
                let segment = body.mesh.edges[i];
                let edge = body.mesh.edge_of[i];
                let ends = segment.map(|p| view.point(p));
                if let Some(mut range) = aperture.clip_segment(ends) {
                    let local = segment.map(|p| p.map(f64::from));
                    if let Some(section) = view.section {
                        let [a, b] = local.map(|p| -section.plane.distance(p));
                        if !clip(&mut range, a, b) {
                            continue;
                        }
                    }
                    let (min_distance, _, _) = aperture.nearest(ends, range);
                    if min_distance > REACH + SCREEN_EPS {
                        continue;
                    }
                    edges.push(Candidate {
                        min_distance,
                        body: body.id,
                        edge,
                        local,
                        view: ends,
                        range,
                    });
                }
            }
            nearby.push(view);
        }
        (aperture, nearby, edges)
    }

    /// One screen-nearest point per logical edge, including edges behind a face.
    pub(super) fn edges_under_pointer(&self, abs: Vec2d) -> Vec<(f64, PartHit)> {
        let (aperture, _, edges) = self.edge_candidates(abs);
        let mut nearest = HashMap::new();
        for edge in edges {
            let (distance, depth, t) = aperture.nearest(edge.view, edge.range);
            let key = (edge.body, edge.edge);
            if nearest.get(&key).is_some_and(|&(d,z,_)| (d,z) <= (distance,depth)) { continue; }
            nearest.insert(key, (distance,depth,lerp(edge.local[0],edge.local[1],t)));
        }
        nearest.into_iter().map(|((body,edge),(_,depth,point))| {
            (depth,PartHit { body,part:Part::Edge(edge),point,normal:[0.;3] })
        }).collect()
    }

    pub(super) fn edge_at(&self, abs: Vec2d) -> Option<PartHit> {
        let (aperture, nearby, mut edges) = self.edge_candidates(abs);
        if edges.is_empty() {
            return None;
        }

        let mut occluders = Vec::new();
        if self.display != Display::Wireframe {
            for view in nearby { view.occluders(&aperture, &mut occluders); }
        }

        // Occlusion can only increase screen distance. Once a visible edge
        // wins, skip the remaining segments whose closest point is farther.
        edges.sort_unstable_by(|a, b| a.min_distance.total_cmp(&b.min_distance));
        let mut best = None;
        let mut distance = f64::INFINITY;
        let mut depth = f64::INFINITY;
        let mut hidden = Vec::new();
        'edge: for e in edges {
            if e.min_distance > distance + SCREEN_EPS {
                break;
            }
            hidden.clear();
            for occluder in &occluders {
                if let Some(interval) = occluder.hidden(e.view, e.range) {
                    if interval == e.range {
                        continue 'edge;
                    }
                    hidden.push(interval);
                }
            }
            hidden.sort_unstable_by(|a, b| a[0].total_cmp(&b[0]));
            let mut consider = |range| {
                let (d, z, t) = aperture.nearest(e.view, range);
                if d <= REACH + SCREEN_EPS
                    && (d < distance - SCREEN_EPS
                        || ((d - distance).abs() <= SCREEN_EPS && z < depth))
                {
                    distance = d;
                    depth = z;
                    best = Some(PartHit {
                        body: e.body,
                        part: Part::Edge(e.edge),
                        point: lerp(e.local[0], e.local[1], t),
                        normal: [0.; 3],
                    });
                }
            };
            let [mut start, end] = e.range;
            for &[lo, hi] in &hidden {
                if start < lo {
                    consider([start, lo]);
                }
                start = start.max(hi);
            }
            if hidden.is_empty() || start < end {
                consider([start, end]);
            }
        }
        best
    }
}
