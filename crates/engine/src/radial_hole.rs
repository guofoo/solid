//! Cylindrical Hole coordinates are measured in the named surface's maker frame.
use crate::display::{cross, dot, sub, unit};
use crate::{BuildError, FacePick, HoleShape, Mesh, MeshHit, MeshPart, PickName, Solid, P3};

pub const ROUND_HOLE_HELP: &str = "A hole on this round face is drilled from a point on a plane over it: press Plane for a plane over the face, Sketch on Face with the plane selected, Point where the hole goes, Finish Sketch, then Hole";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CylinderLocation {
    pub from_end: f64,
    pub angle: f64,
    pub upper: bool,
    pub exact_end: bool,
}

impl CylinderLocation {
    pub fn is_valid(self) -> bool {
        self.from_end.is_finite() && self.from_end >= 0. && self.angle.is_finite()
    }

    pub fn rounded(mut self) -> Self {
        let round = |value: f64| {
            if value.abs() < 1e15 {
                (value * 1e6).round() / 1e6 + 0.
            } else {
                value
            }
        };
        self.from_end = round(self.from_end);
        self.angle = round(self.angle.rem_euclid(360.)).rem_euclid(360.);
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RadialHole {
    pub stock: Box<Solid>,
    pub face: PickName,
    pub location: CylinderLocation,
    pub shape: HoleShape,
    pub diameter: f64,
    pub depth: Option<f64>,
    pub label: String,
}

#[derive(Clone, Debug)]
pub struct CylinderHolePick {
    pub face: PickName,
    pub location: CylinderLocation,
    pub guide: CylinderHoleGuide,
}

#[derive(Clone, Debug)]
pub struct CylinderHoleGuide {
    pub span: f64,
    pub measured: CylinderLocation,
    pub end: String,
    pub zero_direction: &'static str,
    /// From the axis to the rim at 0 degrees and at the drill centre, respectively.
    pub rays: [[P3; 2]; 2],
    axial_room: [f64; 2],
}

impl CylinderHoleGuide {
    pub fn row_spacing(&self, diameter: f64, count: u32) -> Option<f64> {
        let steps = f64::from(count.checked_sub(1)?);
        if steps == 0. {
            return None;
        }
        let upper = self.axial_room[1] >= self.axial_room[0];
        let room = self.axial_room[usize::from(upper)] - diameter / 2. - 0.1;
        let spacing = (room / steps).min(2. * diameter);
        (spacing > diameter).then_some(if upper { spacing } else { -spacing })
    }
}

#[derive(Clone, Debug)]
pub(crate) struct CylinderFrame {
    axis: P3,
    center: P3,
    zero: P3,
    direction: &'static str,
    radius: f64,
    low: f64,
    high: f64,
    datum: [f64; 2],
    exact_datum: Option<[f64; 2]>,
    ends: [Option<usize>; 2],
}

fn orientation(frame: crate::names::Axes, mut axis: P3) -> Option<(P3, P3, &'static str)> {
    let axes: [P3; 3] = std::array::from_fn(|k| frame.map(|row| row[k]));
    let direction = axes
        .map(|local| dot(local, axis))
        .into_iter()
        .max_by(|a, b| a.abs().total_cmp(&b.abs()))?;
    if direction < 0. {
        axis = axis.map(|v| -v);
    }
    let (zero, direction) = [(axes[2].map(|v| -v), "local −Z"), (axes[0], "local +X")]
        .into_iter()
        .find_map(|(v, label)| {
            let d = dot(v, axis);
            (d.abs() < 1. - 1e-10).then(|| {
                (
                    unit(std::array::from_fn(|i| v[i] - d * axis[i])).unwrap(),
                    label,
                )
            })
        })?;
    Some((axis, zero, direction))
}

impl CylinderFrame {
    // The exact limits were measured once in the legacy axis direction.
    // A marked pick can use the other end as its lower end.
    fn for_pick(&self, mesh: &Mesh, name: &PickName) -> Option<Self> {
        let mut out = self.clone();
        if name.fixed_to.is_empty() { return Some(out); }
        let (axes, _) = mesh.datum_frame(name)?;
        (out.axis, out.zero, out.direction) = orientation(axes, self.axis)?;
        if dot(out.axis, self.axis) < 0. {
            let reverse = |[a,b]: [f64;2]| [-b,-a];
            [out.low,out.high] = reverse([self.low,self.high]);
            out.datum = reverse(self.datum);
            out.exact_datum = self.exact_datum.map(reverse);
            out.ends.reverse();
        }
        Some(out)
    }

    pub(crate) fn missing_limits(&self) -> Option<(P3, P3)> {
        self.ends.contains(&None).then_some((self.axis, self.center))
    }

    pub(crate) fn use_limits(&mut self, limits: [f64; 2]) {
        self.exact_datum = Some([0, 1].map(|i| if self.ends[i].is_some() { self.datum[i] } else { limits[i] }));
        [self.low, self.high] = limits;
    }

    fn chosen_datum(&self, location: CylinderLocation) -> [f64; 2] {
        if location.exact_end { self.exact_datum.unwrap_or(self.datum) } else { self.datum }
    }

    fn height(&self, p: P3) -> f64 {
        dot(sub(p, self.center), self.axis)
    }

    fn radial(&self, p: P3) -> P3 {
        let d = sub(p, self.center);
        let t = dot(d, self.axis);
        std::array::from_fn(|i| d[i] - t * self.axis[i])
    }

    fn entry(&self, location: CylinderLocation) -> (P3, FacePick) {
        let (sin, cos) = location.angle.to_radians().sin_cos();
        let quarter = cross(self.axis, self.zero);
        let outward = std::array::from_fn(|i| cos * self.zero[i] + sin * quarter[i]);
        let datum = self.chosen_datum(location);
        let height = if location.upper {
            datum[1] - location.from_end
        } else {
            datum[0] + location.from_end
        };
        let axis = std::array::from_fn(|i| self.center[i] + self.axis[i] * height);
        (
            axis,
            FacePick {
                point: std::array::from_fn(|i| axis[i] + self.radius * outward[i]),
                normal: outward,
            },
        )
    }

    fn guide(&self, mesh: &Mesh, location: CylinderLocation) -> CylinderHoleGuide {
        let upper = usize::from(location.upper);
        let end = self.ends[upper]
            .and_then(|i| mesh.face_description(i))
            .unwrap_or(if location.upper {
                "the positive axial extreme of the round face’s rim"
            } else {
                "the negative axial extreme of the round face’s rim"
            });
        let (axis, drill) = self.entry(location);
        let height = self.height(axis);
        let datum = self.exact_datum.unwrap_or(self.datum);
        let measured = CylinderLocation {
            from_end: if location.upper { datum[1] - height } else { height - datum[0] },
            exact_end: self.missing_limits().is_some() && self.exact_datum.is_some(),
            ..location
        }.rounded();
        CylinderHoleGuide {
            measured,
            axial_room: [height - self.low, self.high - height],
            span: datum[1] - datum[0],
            end: end.into(),
            zero_direction: self.direction,
            rays: [
                [
                    axis,
                    std::array::from_fn(|i| axis[i] + self.radius * self.zero[i]),
                ],
                [axis, drill.point],
            ],
        }
    }
}

impl Mesh {
    pub(crate) fn cylinder_axis(&self, face: usize) -> Option<P3> {
        Some(self.cylinder_frames.get(face)?.as_ref()?.axis)
    }
    /// Return a named cylindrical hit and its initial rounded fields. Flat faces
    /// return None so they continue through the existing face-hole command.
    pub fn cylinder_hole_pick(&self, hit: MeshHit) -> Result<Option<CylinderHolePick>, BuildError> {
        let MeshPart::Face(face) = hit.part else {
            return Ok(None);
        };
        let i = face as usize;
        if self.face(face).is_none_or(|f| f.normal.is_some()) {
            return Ok(None);
        }
        if !self.exact {
            return Err(BuildError::new(
                "Wait for the exact face before placing a round Hole.",
            ));
        }
        let Some(frame) = self.cylinder_frames.get(i).and_then(Option::as_ref) else {
            return Err(BuildError::new(ROUND_HOLE_HELP));
        };
        let name = self.face_name(i).ok_or_else(|| {
            BuildError::new(format!(
                "The cylinder has no lasting name. {ROUND_HOLE_HELP}"
            ))
        })?;
        let name = self.datum_name(name);
        let frame = frame.for_pick(self, &name).ok_or_else(|| BuildError::stale_pick("Pick the cylinder again."))?;
        let radial = frame.radial(hit.point);
        if dot(radial, hit.normal) <= 0. {
            return Err(BuildError::new("A Hole straight on a cylinder starts on its outside. To drill from the inside of a bore, make a plane in the bore and use Extrude Cut."));
        }
        let perpendicular = cross(frame.axis, frame.zero);
        let datum = frame.exact_datum.ok_or_else(|| BuildError::new("The exact axial limits of this cylindrical face could not be measured. Use a plane and a sketch point."))?;
        let location = CylinderLocation {
            from_end: (frame.height(hit.point) - datum[0]).max(0.),
            angle: dot(radial, perpendicular)
                .atan2(dot(radial, frame.zero))
                .to_degrees(),
            upper: false,
            exact_end: frame.missing_limits().is_some(),
        }
        .rounded();
        Ok(Some(CylinderHolePick {
            face: name,
            location,
            guide: frame.guide(self, location),
        }))
    }

    /// The lasting name of the face that ends the named round face at the end a Hole on it is
    /// measured from (`upper`: the positive axial end), on this body. `None` where that end is not
    /// one named face of its own (an exact limit, a name shared by pieces) or the face is not
    /// round here: then nobody can say which row makes it.
    pub fn cylinder_end_name(&self, face: &PickName, upper: bool) -> Option<&PickName> {
        let i = self.named_face_index(face).ok()?;
        let frame = self.cylinder_frames.get(i)?.as_ref()?.for_pick(self, face)?;
        self.face_name(frame.ends[usize::from(upper)]?)
    }

    pub fn cylinder_hole_guide(
        &self,
        face: &PickName,
        location: CylinderLocation,
    ) -> Option<CylinderHoleGuide> {
        let i = self.named_face_index(face).ok()?;
        self.cylinder_frames
            .get(i)?
            .as_ref()
            .and_then(|f| f.for_pick(self, face))
            .map(|f| f.guide(self, location))
    }
}

impl RadialHole {
    pub(crate) fn resolve(self, mesh: &Mesh) -> Result<Solid, BuildError> {
        let help = "Press Replace Reference, then click the new cylindrical face.";
        let i = mesh.face_index(&self.face, &self.label, help)?;
        let frame = mesh
            .cylinder_frames
            .get(i)
            .and_then(Option::as_ref)
            .and_then(|f| f.for_pick(mesh, &self.face))
            .ok_or_else(|| {
                BuildError::stale_pick(format!("{} is no longer cylindrical. {help}", self.face.description))
                    .with_feature(&self.label)
            })?;
        if self.shape != HoleShape::Straight {
            let seat = if matches!(self.shape, HoleShape::Counterbore { .. }) {
                "counterbore"
            } else {
                "countersink"
            };
            return Err(BuildError::about_feature(&self.label,
                format_args!("a {seat} needs a flat face to seat on. Make it a Simple or Tapped hole, or place the hole on a flat face.")));
        }
        if self.location.exact_end && frame.exact_datum.is_none() {
            return Err(BuildError::about_feature(&self.label, "the exact axial limits of the cylindrical face could not be measured."));
        }
        let datum = frame.chosen_datum(self.location);
        if !self.location.is_valid()
            || self.location.from_end > datum[1] - datum[0] + 1e-6
        {
            return Err(BuildError::about_feature(
                &self.label,
                "From end is outside the cylindrical face.",
            ));
        }
        let (axis, entry) = frame.entry(self.location);
        let height = frame.height(axis);
        let margin = self.diameter / 2.;
        if height - frame.low < margin - 1e-6 || frame.high - height < margin - 1e-6 {
            return Err(BuildError::about_feature(&self.label,
                "the drill extends past the end of the cylindrical face. Change From end or reduce the diameter."));
        }
        let miss = || {
            BuildError::about_feature(&self.label,
            "the drill centre misses its cylindrical face. Change From end or Angle, or pick another cylindrical face.")
        };
        let hit = crate::sketch_holes::first_entry(mesh, entry.point, entry.normal.map(|v| -v))
            .ok_or_else(miss)?;
        // A seam may pick either of two coincident cylinder patches. Accept the
        // same surface at the same height, but never move the entry to another wall.
        if dot(sub(hit.point, entry.point), entry.normal).abs() > crate::exact::DISPLAY_CHORD + 1e-7
            || mesh
                .round_face(hit.face as usize)
                .zip(mesh.round_face(i))
                .is_none_or(|(a, b)| {
                    (a.diameter - b.diameter).abs() > 1e-7
                        || cross(a.axis, b.axis).iter().any(|v| v.abs() > 1e-8)
                        || cross(a.axis, sub(a.center, b.center))
                            .iter()
                            .any(|v| v.abs() > 1e-7)
                })
        {
            return Err(miss());
        }
        // The regular axial Hole path verifies the entry on the exact input and
        // uses the same cutters, naming, repetition and Up to Next checks.
        Ok(Solid::Holes {
            layout: Default::default(),
            solid: self.stock,
            shape: self.shape,
            diameter: self.diameter,
            depth: self.depth,
            seed: None,
            picks: vec![entry],
            ends: vec![],
        })
    }
}

/// Collect the cylinder's axial limits while the exact mesh is being prepared.
/// Adjacent axial caps supply the names of the two ends when present.
pub(crate) fn frames(
    mesh: &Mesh,
    neighbors: &[Vec<(usize, [P3; 2])>],
    stop: &dyn Fn() -> bool,
) -> Result<Vec<Option<CylinderFrame>>, BuildError> {
    let mut frames: Vec<_> = mesh
        .round_faces
        .iter()
        .enumerate()
        .map(|(i, round)| {
            let round = (*round)?;
            if mesh.face(i as u32)?.normal.is_some() {
                return None;
            }
            let owner = mesh.face_owner(i)?;
            let (frame, _) = mesh.item_frames.get(&owner)?;
            let (axis, zero, direction) = orientation(*frame, round.axis)?;
            Some(CylinderFrame {
                axis,
                center: round.center,
                zero,
                direction,
                radius: round.diameter / 2.,
                low: f64::INFINITY,
                high: f64::NEG_INFINITY,
                datum: [0.; 2],
                exact_datum: None,
                ends: [None; 2],
            })
        })
        .collect();
    for (face, tri) in mesh.face_triangles() {
        crate::mesh_engine::check_cancelled(stop)?;
        if let Some(frame) = &mut frames[face as usize] {
            for p in tri {
                let height = frame.height(p);
                frame.low = frame.low.min(height);
                frame.high = frame.high.max(height);
            }
        }
    }
    for (i, frame) in frames.iter_mut().enumerate() {
        let Some(frame) = frame else { continue };
        let planar_height = |id: usize| {
            let normal = mesh.face_info[id].normal?;
            (dot(normal, frame.axis).abs() > 1. - 1e-9)
                .then(|| frame.height(mesh.face_boundaries[id].centroid))
        };
        let mut datum = [frame.low, frame.high];
        let mut ends = [None; 2];
        for (side, end) in datum.iter_mut().enumerate() {
            let limit = *end;
            let sign = if side == 0 { -1. } else { 1. };
            let mut distance = f64::INFINITY;
            let mut end_face = None;
            for &(neighbor, rim) in &neighbors[i] {
                if rim.iter().any(|&p| (frame.height(p) - limit).abs() > 1e-6) {
                    continue;
                }
                let mut consider = |id| {
                    let Some(h) = planar_height(id) else { return };
                    let d = sign * (h - limit);
                    if d >= -1e-6 && d < distance {
                        *end = h;
                        distance = d;
                        end_face = Some(id);
                    }
                };
                consider(neighbor);
                // A shoulder fillet or chamfer has a tangent rim on this
                // cylinder. The shoulder's plane keeps the datum at the
                // named end when the blend size changes.
                if mesh
                    .face_name(neighbor)
                    .is_some_and(|n| n.faces.iter().any(|f| f.role == "blend"))
                {
                    for &(cap, _) in &neighbors[neighbor] {
                        if cap != i {
                            consider(cap);
                        }
                    }
                }
            }
            ends[side] = end_face;
        }
        frame.datum = datum;
        frame.ends = ends;
        frame.exact_datum = ends.iter().all(Option::is_some).then_some(datum);
    }
    Ok(frames)
}
