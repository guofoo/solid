//! A Hole at every free-standing point of a sketch (N-080). The document hands over the
//! points as stored; the worker places them in the evaluated sketch frame, after any part
//! references have been solved, and checks each against the stock before drilling.
use crate::display::{cross, dot, sub, unit};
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
    /// Drill from the other side of the part: along the sketch normal instead of against it.
    pub reversed: bool,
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
    pub(crate) fn entries(&self, stock: &Mesh) -> Result<(Vec<FacePick>, Vec<u32>, bool), BuildError> {
        if self.points.is_empty() {
            return Err(self.refuse(format_args!("{} has no points.", self.sketch)));
        }
        let frame = self.frame.ok_or_else(|| self.refuse(format_args!("{} has no plane.", self.sketch)))?;
        let (u, v, n) = frame.axes();
        let mut entries: Vec<FacePick> = Vec::new();
        let mut ids = Vec::new();
        let mut on_faces = true;
        for point in &self.points {
            let p = crate::sections::along(frame.position, u, v, point.at);
            if !p.iter().all(|x| x.is_finite()) {
                return Err(self.refuse(format_args!("{} of {} has no position.", point.label, self.sketch)));
            }
            let on_face = [n, n.map(|x| -x)].into_iter().find(|&outward| surface_at(stock, p, outward).is_some());
            let entry = match on_face {
                Some(outward) if !self.reversed => FacePick { point: p, normal: outward },
                _ => {
                    // The drill runs along `drill`; its entry faces the other way.
                    let drill = match on_face {
                        Some(outward) => outward,
                        None if self.reversed => n,
                        None => n.map(|x| -x),
                    };
                    let Some(hit) = first_entry(stock, p, drill) else {
                        return Err(self.refuse(format_args!(
                            "{} of {} is not over the part: its axis misses it.",
                            point.label, self.sketch)));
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
            // Two points in the same place make the same hole once.
            let scale = entry.point.iter().map(|x| x.abs()).fold(1., f64::max);
            if entries.iter().any(|e| {
                let d = sub(e.point, entry.point);
                dot(d, d).sqrt() <= 1e-9 * scale && dot(e.normal, entry.normal) > 0.
            }) {
                continue;
            }
            entries.push(entry);
            ids.push(point.id);
        }
        Ok((entries, ids, on_faces))
    }

    pub(crate) fn resolved(self, stock: &Mesh) -> Result<(Solid, Vec<u32>), BuildError> {
        let (picks, ids, on_faces) = self.entries(stock)?;
        let solid = Solid::Holes {
            solid: self.stock,
            shape: self.shape,
            diameter: self.diameter,
            depth: self.depth,
            // Entries found along their axes start on whatever surface each meets, and so do
            // their mirrored and patterned copies.
            seed: on_faces.then(|| picks[0]),
            picks,
            ends: Vec::new(),
        };
        Ok((solid, ids))
    }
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

/// The face of `mesh` that `p` lies on, with an outward normal equal to `outward`.
/// The point may be on the boundary of that face, but not off it.
fn surface_at(mesh: &Mesh, p: P3, outward: P3) -> Option<()> {
    let scale = p.iter().map(|x| x.abs()).fold(1., f64::max);
    let tolerance = 1e-7 * scale;
    mesh.face_triangles().find_map(|(_, [a, b, c])| {
        let face = cross(sub(b, a), sub(c, a));
        let normal = unit(face)?;
        if dot(normal, outward) < 1. - 1e-9 {
            return None;
        }
        if dot(normal, sub(p, a)).abs() > tolerance {
            return None;
        }
        let inside = [(a, b), (b, c), (c, a)].iter().all(|&(x, y)| {
            let edge = sub(y, x);
            let length = dot(edge, edge).sqrt();
            dot(cross(edge, sub(p, x)), normal) >= -tolerance * length
        });
        inside.then_some(())
    })
}
