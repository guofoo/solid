//! A Hole at every free-standing point of a sketch (N-080). The document hands over the
//! points as stored; the worker places them in the evaluated sketch frame, after any part
//! references have been solved, and checks each against the stock before drilling.
use crate::display::{cross, dot, sub};
use crate::{BuildError, FacePick, HoleShape, Mesh, SketchFrame, Solid, P2, P3};

/// One position of a sketch Hole. `id` is the sketch point id and names the hole's faces.
#[derive(Clone, Debug, PartialEq)]
pub struct HolePoint {
    pub id: u32,
    /// What a person calls it, e.g. "Point 3".
    pub label: String,
    /// Sketch coordinates as stored; replaced by the solved position when the sketch
    /// refers to the part.
    pub at: P2,
}

/// Which side of the part a Hole at the points of a sketch starts from, before Reverse
/// Direction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrillSide {
    /// From the side the sketch faces, wherever the plane is (files before version 33).
    #[default]
    SketchFacing,
    /// From the side of the part the sketch's plane is on (N-088). Where the plane is inside
    /// the part (its axis meets the part on both sides), from the side it was on when the
    /// Hole was made: `Some(true)` the side the sketch faces, `Some(false)` its back, `None`
    /// never known, which is the side the sketch faces.
    PlaneSide(Option<bool>),
}

/// A recipe node resolved on the worker into [`Solid::Holes`].
#[derive(Clone, Debug, PartialEq)]
pub struct SketchHoles {
    pub stock: Box<Solid>,
    pub shape: HoleShape,
    pub diameter: f64,
    pub depth: Option<f64>,
    /// The Hole's name, e.g. "Hole 1".
    pub feature: String,
    /// The sketch's name, e.g. "Sketch 2".
    pub sketch: String,
    pub points: Vec<HolePoint>,
    /// The sketch frame in the stock's coordinates. A sketch on a face or on a plane made
    /// from the part receives it on the worker.
    pub frame: Option<SketchFrame>,
    /// Drill from the other side of the part than `side` says.
    pub reversed: bool,
    /// Which side of the part the drill starts from.
    pub side: DrillSide,
}

impl SketchHoles {
    fn refuse(&self, reason: impl std::fmt::Display) -> BuildError {
        BuildError::about_feature(&self.feature, reason)
    }

    /// The drill entries in the stock's coordinates, one per distinct point, with the ids
    /// of the points they came from, and whether every entry is on a flat face where the
    /// point lies (v0.31).
    ///
    /// A point on an outer face square to the sketch normal drills into the part from
    /// there, as in v0.31. Any other point drills to the part (N-083): its axis is the line
    /// through it square to the sketch, and the hole starts where that line first meets the
    /// part coming from the side the sketch plane faces (from the other side with Reverse
    /// Direction), on a flat face or a round one, wherever the plane lies.
    ///
    /// Whether a point is on a face, and where an axis meets the part, is decided by the
    /// faces' exact boundaries where they are known (review F, finding 4). Where only the
    /// display triangles can answer and the axis passes within their chord tolerance of a
    /// face's edge, the point is refused in words rather than guessed. An axis in the air
    /// beside a wall misses the part, even where the drill's rim would nick the wall.
    pub(crate) fn entries(&self, stock: &Mesh, stop: &dyn Fn() -> bool) -> Result<(Vec<FacePick>, Vec<u32>, bool), BuildError> {
        if self.points.is_empty() {
            return Err(self.refuse(format_args!("{} has no points.", self.sketch)));
        }
        let frame = self.frame.ok_or_else(|| self.refuse(format_args!("{} has no plane.", self.sketch)))?;
        let (u, v, n) = frame.axes();
        let faces = Faces::new(stock);
        let mut entries: Vec<FacePick> = Vec::new();
        let mut ids = Vec::new();
        let mut placed: Vec<P2> = Vec::new();
        let mut on_faces = true;
        for point in &self.points {
            crate::mesh_engine::check_cancelled(stop)?;
            #[cfg(test)]
            ENTRY_SCANS.with(|c| c.set(c.get() + 1));
            // Two points are the same point only where they are, in the sketch's own plane
            // (review F, finding 5): a length of the model, wherever the part is.
            if placed.iter().any(|q| (q[0] - point.at[0]).hypot(q[1] - point.at[1]) <= COINCIDENT) {
                continue;
            }
            let p = crate::sections::along(frame.position, u, v, point.at);
            if !p.iter().all(|x| x.is_finite()) {
                return Err(self.refuse(format_args!("{} of {} has no position.", point.label, self.sketch)));
            }
            let unsure = |face: Option<u32>| self.refuse(format_args!(
                "{} of {} is too close to the edge of {} to tell whether its axis meets it. Move it at least {:.2} mm from that edge, or onto the edge with a relation.",
                point.label, self.sketch,
                face.and_then(|f| stock.face_description(f as usize)).filter(|d| !d.is_empty()).unwrap_or("a face"),
                face.and_then(|f| faces.rims.get(&f).map(|r| r.1)).unwrap_or(faces.tolerance)));
            let on_face = match faces.on_face(p, n) {
                Ok(found) => found,
                Err(face) => return Err(unsure(face)),
            };
            let entry = match on_face {
                Some(outward) if !self.reversed => FacePick { point: p, normal: outward },
                _ => {
                    // The drill runs along `drill`; its entry faces the other way.
                    let drill = match on_face {
                        Some(outward) => outward,
                        None => {
                            let from_front = match self.side {
                                DrillSide::SketchFacing => true,
                                DrillSide::PlaneSide(known) => match faces.sides(p, n) {
                                    // The part is behind the plane: the plane is on its front.
                                    (true, false) => true,
                                    (false, true) => false,
                                    // Inside the part, or the axis misses it.
                                    _ => known.unwrap_or(true),
                                },
                            };
                            if from_front != self.reversed { n.map(|x| -x) } else { n }
                        }
                    };
                    let hit = match faces.first_entry(p, drill) {
                        Ok(Some(hit)) => hit,
                        // One point of several whose axis misses the part: its entry is where
                        // it was put, and whether its drill cuts is measured, as a copy's is
                        // (`bindings::land`): off the part it is left out and said, and one
                        // whose rim takes the part's side or that is over a narrower hole is
                        // drilled from there (`hole_copies`). A Hole of one point says so.
                        Ok(None) if self.points.len() > 1 => {
                            on_faces = false;
                            placed.push(point.at);
                            entries.push(FacePick { point: p, normal: drill.map(|x| -x) });
                            ids.push(point.id);
                            continue;
                        }
                        Ok(None) => return Err(self.refuse(format_args!(
                            "{} of {} is not over the part: its axis misses it.", point.label, self.sketch))),
                        Err(face) => return Err(unsure(face)),
                    };
                    on_faces = false;
                    let outward = drill.map(|x| -x);
                    if stock.face_info.get(hit.face as usize).is_some_and(|f| f.normal.is_some()) {
                        FacePick { point: hit.point, normal: outward }
                    } else {
                        if self.shape != HoleShape::Straight {
                            let face = stock.face_description(hit.face as usize).filter(|d| !d.is_empty())
                                .map_or_else(|| "a round face".to_owned(), |d| format!("{d}, which is round"));
                            let kind = if matches!(self.shape, HoleShape::Counterbore { .. }) { "counterbore" } else { "countersink" };
                            return Err(self.refuse(format_args!(
                                "a {kind} needs a flat face to seat on, and {} of {} meets the part on {face}. Make it a Simple or Tapped hole, or move the point over a flat face.",
                                point.label, self.sketch)));
                        }
                        // On a round face the drill starts a little outside it, so that its
                        // end never touches the surface; the backends find the surface again.
                        let lift = ROUND_ENTRY_LIFT;
                        FacePick { point: std::array::from_fn(|i| hit.point[i] + lift * outward[i]), normal: outward }
                    }
                }
            };
            placed.push(point.at);
            entries.push(entry);
            ids.push(point.id);
        }
        Ok((entries, ids, on_faces))
    }

    pub(crate) fn resolved(self, stock: &Mesh, stop: &dyn Fn() -> bool) -> Result<(Solid, Vec<u32>), BuildError> {
        let (picks, ids, on_faces) = self.entries(stock, stop)?;
        let solid = Solid::Holes {
            layout: crate::HoleLayout {
                sketch_points: true,
                points: ids.iter().map(|&id| (ids.len() > 1).then_some(id)).collect(),
                ..Default::default()
            },
            solid: self.stock,
            shape: self.shape,
            diameter: self.diameter,
            depth: self.depth,
            // N-083 locates the Hole's own points. A repeater moves those resolved starts (N-104).
            seed: on_faces.then(|| picks[0]),
            picks,
            ends: Vec::new(),
        };
        Ok((solid, ids))
    }
}

/// Which side of the part a sketch's plane is on, looking along its points' axes: `true`
/// for the side the sketch faces. `None` where every axis meets the part on both sides of
/// the plane or misses it (N-088). A Hole made at the points keeps it for when the part
/// later grows through the plane.
pub fn sketch_plane_side(stock: &Mesh, frame: SketchFrame, points: &[P2]) -> Option<bool> {
    let (u, v, n) = frame.axes();
    let faces = Faces::new(stock);
    points.iter().find_map(|&at| match faces.sides(crate::sections::along(frame.position, u, v, at), n) {
        (true, false) => Some(true),
        (false, true) => Some(false),
        _ => None,
    })
}

/// Two points of a sketch closer than this, in the sketch's plane, are one hole position.
pub(crate) const COINCIDENT: f64 = 1e-6;

#[cfg(test)]
thread_local! { pub(crate) static ENTRY_SCANS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

/// The stock's faces, asked where a line meets them: by formula where a face's boundary is
/// known exactly, otherwise by its display triangles, within their chord tolerance.
struct Faces<'a> {
    mesh: &'a Mesh,
    tolerance: f64,
    /// For each face known only by its triangles, its boundary (the triangle sides that
    /// belong to one of its triangles) and the chord tolerance of its triangles.
    rims: std::collections::HashMap<u32, (Vec<[P3; 2]>, f64)>,
}

impl<'a> Faces<'a> {
    fn new(mesh: &'a Mesh) -> Self {
        // The exact trims are drawn to a 0.05 mm chord; a preview samples circles at five
        // degrees, so its tolerance grows with the size of each face (not of the part).
        let tolerance = 0.05;
        let mut sides: std::collections::HashMap<(u32, [u64; 3], [u64; 3]), (usize, [P3; 2])> = Default::default();
        for (face, [a, b, c]) in mesh.face_triangles() {
            if mesh.measure_trims.get(&face).is_some_and(|t| t.contains(a).is_some()) {
                continue;
            }
            for (x, y) in [(a, b), (b, c), (c, a)] {
                let key = |p: P3| p.map(f64::to_bits);
                let k = if key(x) < key(y) { (face, key(x), key(y)) } else { (face, key(y), key(x)) };
                sides.entry(k).or_insert((0, [x, y])).0 += 1;
            }
        }
        let mut rims: std::collections::HashMap<u32, (Vec<[P3; 2]>, f64)> = Default::default();
        for ((face, _, _), (count, side)) in sides {
            if count == 1 {
                rims.entry(face).or_insert((Vec::new(), tolerance)).0.push(side);
            }
        }
        if !mesh.exact {
            for (rim, tol) in rims.values_mut() {
                let mut lo = [f64::INFINITY; 3];
                let mut hi = [f64::NEG_INFINITY; 3];
                for p in rim.iter().flatten() {
                    for i in 0..3 { lo[i] = lo[i].min(p[i]); hi[i] = hi[i].max(p[i]); }
                }
                *tol = crate::display::pick_tolerance((0..3).map(|i| hi[i] - lo[i]).fold(0., f64::max));
            }
        }
        Self { mesh, tolerance, rims }
    }

    fn exact(&self, face: u32) -> Option<&crate::measurement::trim::FaceTrim> {
        self.mesh.measure_trims.get(&face).filter(|t| t.contains([0.; 3]).is_some())
    }

    /// The outward normal of a flat face that `p` lies on, among those square to `n`.
    /// `Err` when only triangles can answer and `p` is within their tolerance of an edge.
    fn on_face(&self, p: P3, n: P3) -> Result<Option<P3>, Option<u32>> {
        for (face, info) in self.mesh.face_info.iter().enumerate() {
            let face = face as u32;
            let Some(normal) = info.normal else { continue };
            let outward = if dot(normal, n) > 1. - 1e-9 { n } else if dot(normal, n) < -1. + 1e-9 { n.map(|x| -x) } else { continue };
            if dot(normal, sub(p, info.middle)).abs() > crate::hole_copies::plane_tolerance(p, info.middle, normal) {
                continue;
            }
            let inside = match self.exact(face) {
                Some(trim) => trim.contains(p).unwrap_or(false),
                None => {
                    if self.near_rim(face, p, n) { return Err(Some(face)); }
                    self.mesh.face_triangles().filter(|(f, _)| *f == face).any(|(_, t)| triangle_contains(t, p, normal))
                }
            };
            if inside {
                return Ok(Some(outward));
            }
        }
        Ok(None)
    }

    /// Whether the line through `p` along `n` crosses the part's surface behind `p` (against
    /// `n`) and ahead of it (along `n`). Decides only which side to drill from; where the
    /// drill enters is found by [`Faces::first_entry`].
    fn sides(&self, p: P3, n: P3) -> (bool, bool) {
        let (mut behind, mut ahead) = (false, false);
        for (_, [a, b, c]) in self.mesh.face_triangles() {
            let normal = cross(sub(b, a), sub(c, a));
            let denom = dot(normal, n);
            if denom.abs() < 1e-12 * dot(normal, normal).sqrt() { continue; }
            let t = dot(normal, sub(a, p)) / denom;
            let hit: P3 = std::array::from_fn(|i| p[i] + t * n[i]);
            if triangle_contains([a, b, c], hit, normal) {
                if t < 0. { behind = true } else if t > 0. { ahead = true }
            }
        }
        (behind, ahead)
    }

    /// Where the line through `p` along `drill` first enters the part from outside.
    fn first_entry(&self, p: P3, drill: P3) -> Result<Option<Hit>, Option<u32>> {
        let mut best: Option<(f64, Hit, bool)> = None;
        let mut consider = |t: f64, hit: Hit, exact: bool| {
            if best.as_ref().is_none_or(|b| t < b.0) { best = Some((t, hit, exact)); }
        };
        // Flat faces with exact boundaries, by formula.
        for (face, info) in self.mesh.face_info.iter().enumerate() {
            let face = face as u32;
            let (Some(normal), Some(trim)) = (info.normal, self.exact(face)) else { continue };
            let denom = dot(normal, drill);
            if denom >= -1e-12 { continue; }
            let t = dot(normal, sub(info.middle, p)) / denom;
            let q: P3 = std::array::from_fn(|i| p[i] + t * drill[i]);
            if trim.contains(q) == Some(true) {
                consider(t, Hit { face, point: q }, true);
            }
        }
        // Every other face by its triangles. A round face whose axis runs along the drill
        // cannot be entered by it.
        for (face, [a, b, c]) in self.mesh.face_triangles() {
            if self.exact(face).is_some() { continue; }
            if self.mesh.round_face(face as usize).is_some_and(|r| cross(r.axis, drill).iter().all(|x| x.abs() < 1e-9)) { continue; }
            let normal = cross(sub(b, a), sub(c, a));
            let denom = dot(normal, drill);
            if denom >= 0. { continue; }
            let t = dot(normal, sub(a, p)) / denom;
            let hit: P3 = std::array::from_fn(|i| p[i] + t * drill[i]);
            if triangle_contains([a, b, c], hit, normal) {
                consider(t, Hit { face, point: hit }, false);
            }
        }
        // A face known only by its triangles whose edge the axis passes close to, ahead of
        // the entry found, cannot be told from them.
        let limit = best.as_ref().map_or(f64::INFINITY, |b| b.0);
        for (&face, (rim, tolerance)) in &self.rims {
            if self.mesh.round_face(face as usize).is_some_and(|r| cross(r.axis, drill).iter().all(|x| x.abs() < 1e-9)) { continue; }
            if self.mesh.face_info[face as usize].normal.is_some_and(|nf| dot(nf, drill) >= 0.) { continue; }
            for &[a, b] in rim {
                if let Some((t, d)) = line_to_segment(p, drill, a, b) {
                    if d < *tolerance && t <= limit + tolerance {
                        return Err(Some(face));
                    }
                }
            }
        }
        Ok(best.map(|(_, hit, _)| hit))
    }

    fn near_rim(&self, face: u32, p: P3, n: P3) -> bool {
        self.rims.get(&face).is_some_and(|(rim, tolerance)| rim.iter().any(|&[a, b]| {
            line_to_segment(p, n, a, b).is_some_and(|(_, d)| d < *tolerance)
        }))
    }
}

fn triangle_contains([a, b, c]: [P3; 3], p: P3, normal: P3) -> bool {
    let scale = dot(normal, normal);
    [(a, b), (b, c), (c, a)].iter().all(|&(x, y)| dot(cross(sub(y, x), sub(p, x)), normal) >= -1e-12 * scale)
}

/// The parameter along the line through `p` along unit `d` of its closest approach to the
/// segment `ab`, and that distance.
fn line_to_segment(p: P3, d: P3, a: P3, b: P3) -> Option<(f64, f64)> {
    let e = sub(b, a);
    let w = sub(a, p);
    let (ee, de, dw, ew) = (dot(e, e), dot(d, e), dot(d, w), dot(e, w));
    let det = ee - de * de;
    let s = if det.abs() < 1e-18 * ee.max(1.) { 0. } else { ((de * dw - ew) / det).clamp(0., 1.) };
    let q: P3 = std::array::from_fn(|i| a[i] + s * e[i]);
    let t = dot(sub(q, p), d);
    let r = sub(q, std::array::from_fn(|i| p[i] + t * d[i]));
    Some((t, dot(r, r).sqrt()))
}

/// How far outside a round entry the drill's end is put. Less than the tolerance within
/// which both backends find a remembered entry again (`finish::DRILL_AXIAL_TOLERANCE`).
pub(crate) const ROUND_ENTRY_LIFT: f64 = 0.5;

pub(crate) struct Hit {
    pub face: u32,
    pub point: P3,
}

/// Where the line through `p` along `drill` first enters `mesh`, coming from far away on
/// the side `drill` comes from: the entering hit with the least parameter along the line.
pub(crate) fn first_entry(mesh: &Mesh, p: P3, drill: P3) -> Option<Hit> {
    mesh.face_triangles().filter_map(|(face, [a, b, c])| {
        let normal = cross(sub(b, a), sub(c, a));
        let denom = dot(normal, drill);
        // An entering face looks against the drill.
        if denom >= 0. { return None; }
        let t = dot(normal, sub(a, p)) / denom;
        let hit: P3 = std::array::from_fn(|i| p[i] + t * drill[i]);
        let scale = dot(normal, normal);
        [(a, b), (b, c), (c, a)].iter().all(|&(x, y)| dot(cross(sub(y, x), sub(hit, x)), normal) >= -1e-12 * scale)
            .then_some((t, Hit { face, point: hit }))
    }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, hit)| hit)
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Engine, MeshEngine, Plane};

    /// The entry of one hole whose point is on a Right plane at `x`, facing +X.
    fn entry(stock: &Mesh, x: f64, side: DrillSide, reversed: bool) -> Result<FacePick, BuildError> {
        let holes = SketchHoles {
            stock: Box::new(Solid::Box { size: [40., 10., 20.] }),
            shape: HoleShape::Straight, diameter: 2., depth: Some(3.),
            feature: "Hole 1".into(), sketch: "Sketch 2".into(),
            points: vec![HolePoint { id: 1, label: "Point 1".into(), at: [0., 0.] }],
            frame: Some(SketchFrame { plane: Plane::Yz, position: [x, 0., 0.], rotation: [0.; 3] }),
            reversed, side,
        };
        holes.entries(stock, &|| false).map(|(entries, _, _)| entries[0])
    }

    #[test]
    fn a_hole_from_a_plane_drills_from_the_side_of_the_part_the_plane_is_on() {
        // Finding N6 of the fifth by-hand session: a plane 30 to the right of the part and one
        // 30 to the left both drilled from the right. Now each drills from its own side.
        let stock = MeshEngine::mesh_only().build(&Solid::Box { size: [40., 10., 20.] }).unwrap();
        let (_, _, n) = SketchFrame { plane: Plane::Yz, position: [0.; 3], rotation: [0.; 3] }.axes();
        assert!(n[0] > 0.99, "the Right plane faces +X");
        let from = |pick: FacePick| (pick.point[0].round(), pick.normal[0].round());
        let plane = DrillSide::PlaneSide(None);
        assert_eq!(from(entry(&stock, 30., plane, false).unwrap()), (20., 1.), "a plane on the right drills from the right");
        assert_eq!(from(entry(&stock, -30., plane, false).unwrap()), (-20., -1.), "a plane on the left drills from the left");
        // Reverse Direction drills from the other side in every case.
        assert_eq!(from(entry(&stock, 30., plane, true).unwrap()), (-20., -1.));
        assert_eq!(from(entry(&stock, -30., plane, true).unwrap()), (20., 1.));
        // A plane inside the part keeps the side it was on when the Hole was made; never
        // known, the side the sketch faces.
        assert_eq!(from(entry(&stock, 5., DrillSide::PlaneSide(Some(false)), false).unwrap()), (-20., -1.));
        assert_eq!(from(entry(&stock, 5., DrillSide::PlaneSide(Some(true)), false).unwrap()), (20., 1.));
        assert_eq!(from(entry(&stock, 5., plane, false).unwrap()), (20., 1.));
        assert_eq!(from(entry(&stock, 5., DrillSide::PlaneSide(Some(false)), true).unwrap()), (20., 1.));
        // An older file's Hole keeps drilling from the side the sketch faces.
        assert_eq!(from(entry(&stock, -30., DrillSide::SketchFacing, false).unwrap()), (20., 1.));
        assert_eq!(from(entry(&stock, -30., DrillSide::SketchFacing, true).unwrap()), (-20., -1.));
        // What a new Hole keeps of where its plane is.
        let side = |x| sketch_plane_side(&stock, SketchFrame { plane: Plane::Yz, position: [x, 0., 0.], rotation: [0.; 3] }, &[[0., 0.]]);
        assert_eq!((side(30.), side(-30.), side(5.)), (Some(true), Some(false), None));
        // A point whose axis misses the part is still named.
        let holes = |x| SketchHoles {
            stock: Box::new(Solid::Box { size: [40., 10., 20.] }),
            shape: HoleShape::Straight, diameter: 2., depth: Some(3.),
            feature: "Hole 1".into(), sketch: "Sketch 2".into(),
            points: vec![HolePoint { id: 1, label: "Point 1".into(), at: [50., 0.] }],
            frame: Some(SketchFrame { plane: Plane::Yz, position: [x, 0., 0.], rotation: [0.; 3] }),
            reversed: false, side: plane,
        };
        let err = holes(-30.).entries(&stock, &|| false).unwrap_err();
        assert!(err.message.contains("Point 1 of Sketch 2 is not over the part"), "{}", err.message);
    }

    #[test]
    fn a_replaced_build_stops_scanning_the_points_at_the_next_one() {
        // Review F, suspected: the scan did not see the caller's cancellation. Counted, not timed.
        let stock = MeshEngine::mesh_only().build(&Solid::Box { size: [100., 10., 60.] }).unwrap();
        let holes = SketchHoles {
            stock: Box::new(Solid::Box { size: [100., 10., 60.] }),
            shape: HoleShape::Straight, diameter: 1., depth: None,
            feature: "Hole 1".into(), sketch: "Sketch 1".into(),
            points: (0..1000).map(|i| HolePoint { id: i, label: format!("Point {}", i + 1), at: [f64::from(i % 40) - 20., f64::from(i / 40) - 12.] }).collect(),
            frame: Some(SketchFrame { plane: Plane::Xz, position: [0., 5., 0.], rotation: [0.; 3] }),
            reversed: false,
            side: Default::default(),
        };
        let polls = std::cell::Cell::new(0);
        ENTRY_SCANS.with(|c| c.set(0));
        let stop = || { polls.set(polls.get() + 1); polls.get() > 3 };
        let err = holes.entries(&stock, &stop).unwrap_err();
        assert!(matches!(err.kind, crate::BuildErrorKind::Cancelled), "{}", err.message);
        assert_eq!(ENTRY_SCANS.with(|c| c.get()), 3, "three points scanned, then it gave way");
        // Not replaced: every point is scanned.
        ENTRY_SCANS.with(|c| c.set(0));
        let (entries, _, _) = holes.entries(&stock, &|| false).unwrap();
        assert_eq!(entries.len(), 1000);
        assert_eq!(ENTRY_SCANS.with(|c| c.get()), 1000);
    }
}
