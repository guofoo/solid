//! A planar rail has a fixed binormal. At corners the offset lines meet
//! at a miter. On an arc the sections follow the radial normal planes.
use crate::display::{cross, dot, sub};
use crate::sections::along;
use crate::mesh_engine::check_cancelled;
use crate::{BuildError, ProfileSection, SweepPath, P2, P3};
use makepad_csg_graph::{Op, TriMesh};

const CORNER: &str = "The path corner is too sharp for this profile. Lengthen a leg or round the corner.";
fn between(a: P2, b: P2) -> P2 {
    [b[0] - a[0], b[1] - a[1]]
}
fn side(a: P2, b: P2, c: P2) -> f64 {
    let e = between(a, b);
    let v = between(a, c);
    e[0] * v[1] - e[1] * v[0]
}
fn meets(a: P2, b: P2, c: P2, d: P2) -> bool {
    (0..2).all(|i| a[i].min(b[i]) <= c[i].max(d[i]) && c[i].min(d[i]) <= a[i].max(b[i]))
        && side(a, b, c) * side(a, b, d) <= 0.
        && side(c, d, a) * side(c, d, b) <= 0.
}

// N-576. At a tangent crossing the radial scale is sec(step/2).
// Both radius and miter scale up, so allow for a relative excess of
// sec² - 1 = tan² in the swept band. Count each crossing once, even
// when one crossing serves both ends. Each arc starts a fresh pair.
pub(crate) struct TangentLegs {
    radius: f64,
    turn: f64,
    rise: f64,
}

impl TangentLegs {
    pub(crate) fn new(radius: f64, step: f64, count: usize) -> Self {
        let half = step / 2.;
        Self {
            radius,
            turn: step.abs() * count.min(2) as f64 * half.tan().powi(2),
            rise: 1. / half.cos() - 1.,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct TangentError {
    pub volume: f64,
    pub area: f64,
    pub centre: f64,
}

impl TangentError {
    fn include(&mut self, arcs: &[TangentLegs], region: &makepad_csg_cad::Region) {
        if arcs.is_empty() { return; }
        let (lo, hi) = region.bounds();
        let offset = lo[0].abs().max(hi[0].abs());
        let mut length = 0.;
        for arc in arcs {
            // Use the outermost possible path of a strip of this section.
            let radius = arc.radius + offset;
            length += radius * arc.turn;
            // A short, thin bend can shift almost bodily. Its own box
            // diagonal in shown_centre need not reach the bend radius.
            self.centre = self.centre.max(radius * arc.rise);
        }
        self.volume += length * region.area();
        for ring in region.loops() {
            for (a, b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
                self.area += length * (b[0] - a[0]).hypot(b[1] - a[1]);
            }
        }
    }
}

struct Rail {
    legs: Vec<TangentLegs>,
    points: Vec<P2>,
    closed: bool,
    directions: Vec<P2>,
    miters: Vec<P2>,
    // Map the profile's (u,v) to (left of the first leg, out of the path plane).
    origin: P2,
    u: P2,
    v: P2,
}
impl Rail {
    fn new(profile: &ProfileSection, path: &SweepPath, stop: &dyn Fn() -> bool) -> Result<Self, BuildError> {
        let mut legs = Vec::new();
        let stations = path.stations(stop, &mut legs)?;
        let minimum = if path.closed { 3 } else { 2 };
        if stations.len() < minimum || !path.frame.valid() || !profile.frame.valid() {
            return Err(BuildError::new("Sweep needs a placed path with distinct points."));
        }
        let count = stations.len() - usize::from(!path.closed);
        // Form the frame and miters from the drawn tangents, including
        // where a tangent end leg meets the inscribed part of an arc.
        let mut directions = Vec::with_capacity(count);
        for i in 0..count {
            if i % 256 == 0 { check_cancelled(stop)?; }
            let [x, y] = between(stations[i].crossing, stations[(i + 1) % stations.len()].crossing);
            let len = x.hypot(y);
            if !(len.is_finite() && len > 1e-9) {
                return Err(BuildError::new("A sweep path leg has no usable length."));
            }
            directions.push([x / len, y / len]);
        }
        let mut miters = Vec::with_capacity(stations.len());
        for (i, station) in stations.iter().enumerate() {
            if i % 256 == 0 { check_cancelled(stop)?; }
            let before = directions[if i == 0 && !path.closed {
                0
            } else {
                (i + count - 1) % count
            }];
            let after = directions[i.min(count - 1)];
            let denom = 1. + before[0] * after[0] + before[1] * after[1];
            if denom < 1e-12 {
                return Err(BuildError::new(CORNER));
            }
            let miter = [-(before[1] + after[1]) / denom, (before[0] + after[0]) / denom];
            miters.push(miter.map(|x| x * station.miter_scale));
        }
        let (pu, pv, mut pn) = profile.frame.axes();
        let (a, b, up) = path.frame.axes();
        let tangent = along([0.; 3], a, b, directions[0]);
        let left = cross(up, tangent);
        // The profile plane is unoriented. Take its nearer normal and rotate
        // it the shortest way onto the rail; an exactly square start stays put.
        if dot(pn, tangent) < -1e-12 {
            pn = pn.map(|x| -x);
        }
        let k = cross(pn, tangent);
        let rotate = |p: P3| {
            let v = cross(k, p);
            let w = cross(k, v);
            std::array::from_fn(|i| p[i] + v[i] + w[i] / (1. + dot(pn, tangent)))
        };
        let convert = |p: P3| {
            let q = rotate(p);
            [dot(q, left), dot(q, up)]
        };
        let u = convert(pu);
        let v = convert(pv);
        let delta = along(sub(path.frame.position, profile.frame.position), a, b, stations[0].centre);
        let anchor = [dot(delta, pu), dot(delta, pv)];
        let origin = std::array::from_fn(|i| -anchor[0] * u[i] - anchor[1] * v[i]);
        Ok(Self {
            legs,
            points: stations.into_iter().map(|s| s.centre).collect(),
            closed: path.closed,
            directions,
            miters,
            origin,
            u,
            v,
        })
    }
    fn section(&self, p: P2) -> P2 {
        std::array::from_fn(|i| self.origin[i] + self.u[i] * p[0] + self.v[i] * p[1])
    }
    fn offset(&self, i: usize, d: f64) -> P2 {
        std::array::from_fn(|k| self.points[i][k] + self.miters[i][k] * d)
    }
    fn check(&self, lo: f64, hi: f64, stop: &dyn Fn() -> bool) -> Result<(), BuildError> {
        let pts = &self.points;
        let mut bands: Vec<[P2; 4]> = Vec::new();
        for (i, &dir) in self.directions.iter().enumerate() {
            check_cancelled(stop)?;
            let j = (i + 1) % pts.len();
            let band = [
                self.offset(i, lo),
                self.offset(j, lo),
                self.offset(j, hi),
                self.offset(i, hi),
            ];
            for (k, other) in bands.iter().enumerate() {
                if k % 256 == 0 { check_cancelled(stop)?; }
                if k + 1 == i || (self.closed && k == 0 && j == 0) {
                    continue;
                }
                if meets(pts[k], pts[k + 1], pts[i], pts[j]) {
                    return Err(BuildError::new("The sweep path crosses itself."));
                }
                if (0..4).any(|s| (0..4).any(|t| meets(band[s], band[(s + 1) % 4], other[t], other[(t + 1) % 4]))) {
                    return Err(BuildError::new("The swept profile crosses another leg of the path."));
                }
            }
            for (a, b) in [(0, 1), (3, 2)] {
                let step = between(band[a], band[b]);
                if step[0] * dir[0] + step[1] * dir[1] <= 1e-9 {
                    return Err(BuildError::new(CORNER));
                }
            }
            bands.push(band);
        }
        Ok(())
    }
}

/// Conservative placement bounds without building the mesh or its caps.
pub fn sweep_bounds(profile: &ProfileSection, path: &SweepPath) -> Option<[P3; 2]> {
    let rail = Rail::new(profile, path, &|| false).ok()?;
    let (a, b, n) = path.frame.axes();
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for outline in &profile.profile.outlines {
        let [min, max] = outline.bounds();
        for u in [min[0], max[0]] {
            for v in [min[1], max[1]] {
                let [side, z] = rail.section([u, v]);
                for i in 0..rail.points.len() {
                    let p = along(path.frame.position, a, b, rail.offset(i, side));
                    for k in 0..3 {
                        let x = p[k] + z * n[k];
                        lo[k] = lo[k].min(x);
                        hi[k] = hi[k].max(x);
                    }
                }
            }
        }
    }
    (!profile.profile.outlines.is_empty()).then_some([lo, hi])
}

fn prepare(
    profile: &ProfileSection,
    path: &SweepPath,
    stop: &dyn Fn() -> bool,
) -> Result<(Rail, Vec<makepad_csg_cad::Region>), BuildError> {
    let rail = Rail::new(profile, path, stop)?;
    let regions = profile
        .profile
        .sketch_cancellable(stop)?
        .regions(&crate::sketch::tolerance())
        .map_err(BuildError::new)?;
    let regions: Vec<_> = regions.iter().map(|r| r.transformed(|p| rail.section(p))).collect();
    let (lo, hi) = regions
        .iter()
        .map(|r| r.bounds())
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), (a, b)| {
            (lo.min(a[0]), hi.max(b[0]))
        });
    rail.check(lo, hi, stop)?;
    Ok((rail, regions))
}

/// Check the sketch sections and the path's offset boundaries without building triangles.
pub fn validate_sweep(profile: &ProfileSection, path: &SweepPath) -> Result<(), BuildError> {
    prepare(profile, path, &|| false).map(|_| ())
}

pub(crate) fn sweep(
    profile: &ProfileSection,
    path: &SweepPath,
    stop: &dyn Fn() -> bool,
    tangent: &mut TangentError,
) -> Result<Op, BuildError> {
    let (rail, regions) = prepare(profile, path, stop)?;
    let mut mesh = TriMesh::new();
    let (u, v, n) = path.frame.axes();
    let (x, y, z) = makepad_csg_graph::eval::plane_frame(makepad_csg_graph::Plane::Xy);
    for region in regions {
        tangent.include(&rail.legs, &region);
        let size: usize = region.loops().map(|l| l.len()).sum();
        if size
            .checked_mul(rail.points.len())
            .and_then(|count| count.checked_add(mesh.vertices.len()))
            .is_none_or(|v| v > u32::MAX as usize)
        {
            return Err(BuildError::new("The sweep has too many vertices to build."));
        }
        let base = mesh.vertices.len() as u32;
        let vertex = |i: usize, j: usize| base + (i * size + j) as u32;
        for i in 0..rail.points.len() {
            check_cancelled(stop)?;
            for (j, &[side, height]) in region.loops().flatten().enumerate() {
                if j % 256 == 0 { check_cancelled(stop)?; }
                let q = along(path.frame.position, u, v, rail.offset(i, side));
                let p: P3 = std::array::from_fn(|k| q[k] + n[k] * height);
                mesh.add_vertex(x * p[0] + y * p[1] + z * p[2]);
            }
        }
        let mut first = 0;
        for ring in region.loops() {
            for i in 0..rail.directions.len() {
                let j = (i + 1) % rail.points.len();
                for k in 0..ring.len() {
                    if k % 256 == 0 { check_cancelled(stop)?; }
                    let next = first + (k + 1) % ring.len();
                    let k = first + k;
                    mesh.add_triangle(vertex(i, k), vertex(i, next), vertex(j, next));
                    mesh.add_triangle(vertex(i, k), vertex(j, next), vertex(j, k));
                }
            }
            first += ring.len();
        }
        if !path.closed {
            check_cancelled(stop)?;
            let (_, cap) = region.triangulate();
            if cap.is_empty() {
                return Err(BuildError::new("The sweep profile could not be filled."));
            }
            let end = vertex(rail.points.len() - 1, 0);
            for (i, [a, b, c]) in cap.into_iter().enumerate() {
                if i % 256 == 0 { check_cancelled(stop)?; }
                mesh.add_triangle(base + a, base + c, base + b);
                mesh.add_triangle(end + a, end + b, end + c);
            }
        }
    }
    Ok(Op::Mesh {
        mesh: std::sync::Arc::new(mesh),
    })
}
