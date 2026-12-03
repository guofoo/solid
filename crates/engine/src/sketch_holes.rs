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
}

impl SketchHoles {
    fn refuse(&self, reason: impl std::fmt::Display) -> BuildError {
        BuildError::about_feature(&self.feature, reason)
    }

    /// The drill entries in the stock's coordinates, one per distinct point, with the ids
    /// of the points they came from. Each point must lie on an outer face of the stock that
    /// is square to the sketch normal; the hole goes into the part from there.
    pub(crate) fn entries(&self, stock: &Mesh) -> Result<(Vec<FacePick>, Vec<u32>), BuildError> {
        if self.points.is_empty() {
            return Err(self.refuse(format_args!("{} has no points.", self.sketch)));
        }
        let frame = self.frame.ok_or_else(|| self.refuse(format_args!("{} has no plane.", self.sketch)))?;
        let (u, v, n) = frame.axes();
        let mut entries: Vec<FacePick> = Vec::new();
        let mut ids = Vec::new();
        for point in &self.points {
            let p = crate::sections::along(frame.position, u, v, point.at);
            if !p.iter().all(|x| x.is_finite()) {
                return Err(self.refuse(format_args!("{} of {} has no position.", point.label, self.sketch)));
            }
            let entry = [n, n.map(|x| -x)].into_iter().find_map(|outward| {
                surface_at(stock, p, outward).map(|_| FacePick { point: p, normal: outward })
            });
            let Some(entry) = entry else {
                return Err(self.refuse(format_args!("{} of {} is not on the part.", point.label, self.sketch)));
            };
            // Two points in the same place make the same hole once.
            let scale = p.iter().map(|x| x.abs()).fold(1., f64::max);
            if entries.iter().any(|e| {
                let d = sub(e.point, entry.point);
                dot(d, d).sqrt() <= 1e-9 * scale && dot(e.normal, entry.normal) > 0.
            }) {
                continue;
            }
            entries.push(entry);
            ids.push(point.id);
        }
        Ok((entries, ids))
    }

    pub(crate) fn resolved(self, stock: &Mesh) -> Result<(Solid, Vec<u32>), BuildError> {
        let (picks, ids) = self.entries(stock)?;
        let solid = Solid::Holes {
            solid: self.stock,
            shape: self.shape,
            diameter: self.diameter,
            depth: self.depth,
            seed: picks[0],
            picks,
        };
        Ok((solid, ids))
    }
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
