//! Resolve an end condition in the Boolean's frame, then use the ordinary extrusion and Boolean.
mod cap;
mod cylinder;
mod first_wall;
mod sphere;

#[derive(Clone, Copy, Debug)]
pub(crate) enum NextSurface {
    Plane(P3),
    Cone { center: P3, axis: P3, radius: f64, taper: f64 },
    WholeSphere { center: P3, radius: f64, outer: bool },
}
use crate::display::{dot, sub};
use crate::{BoolMode, BuildError, Mesh, P3, PickName, Profile, SketchFrame, Solid};

#[derive(Clone, Debug, PartialEq)]
pub enum ExtrusionLimit {
    ThroughAll,
    Face(Box<PickName>),
    Next,
}

/// The extrusion axis includes the sketch and tool placements in the Boolean's frame.
struct Sweep<'a> {
    frame: SketchFrame,
    profile: &'a Profile,
    signed_height: &'a mut f64,
    both: bool,
}

impl<'a> Sweep<'a> {
    fn from_tool(mut tool: &'a mut Solid) -> Result<Self, BuildError> {
        let mut pose = ([0.; 3], [0.; 3]);
        loop {
            match tool {
                Solid::Placed { position, rotation, solid } => {
                    pose = crate::compose_placements(pose, (*position, *rotation));
                    tool = solid;
                }
                Solid::Tagged { solid, .. } => tool = solid,
                Solid::Extrude { profile, plane, height, both } => return Ok(Self {
                    frame: SketchFrame { plane: *plane, position: pose.0, rotation: pose.1 },
                    profile,
                    signed_height: height,
                    both: *both,
                }),
                _ => return Err(BuildError::new("This End needs a straight extrusion without draft.")),
            }
        }
    }

    fn direction(&self) -> P3 {
        let (_, _, n) = self.frame.axes();
        n.map(|v| v * self.signed_height.signum())
    }

    fn set_depth(&mut self, depth: f64) {
        *self.signed_height = depth.copysign(*self.signed_height);
    }

    fn profile_bounds(&self) -> [[f64; 2]; 2] {
        let mut low = [f64::INFINITY; 2];
        let mut high = [f64::NEG_INFINITY; 2];
        for outline in &self.profile.outlines {
            let [a, b] = outline.bounds();
            for i in 0..2 {
                low[i] = low[i].min(a[i]);
                high[i] = high[i].max(b[i]);
            }
        }
        [low, high]
    }
}

pub(crate) fn resolve(
    stock: Box<Solid>,
    mut tool: Solid,
    mode: BoolMode,
    end: &ExtrusionLimit,
    mesh: &Mesh,
    stop: &dyn Fn() -> bool,
    mut built: impl FnMut(&Solid) -> Result<Option<std::sync::Arc<Mesh>>, BuildError>,
) -> Result<Solid, BuildError> {
    let mut sweep = Sweep::from_tool(&mut tool)?;
    if sweep.both && !matches!(end, ExtrusionLimit::ThroughAll) {
        return Err(BuildError::new("Choose one side for Up to Face or Up to Next."));
    }
    let mut first_wall = Vec::new();
    let clip = match end {
        ExtrusionLimit::ThroughAll => {
            if mode != BoolMode::Difference {
                return Err(BuildError::new("Through All is available for cuts."));
            }
            sweep.set_depth(through_all(&sweep, mesh));
            None
        }
        ExtrusionLimit::Face(name) => to_face(&mut sweep, mesh, name)?,
        ExtrusionLimit::Next => {
            let depth = if mode == BoolMode::Difference {
                layer(&sweep, mesh, mode, stop, &mut first_wall)?.depth
            } else {
                next_layer(&sweep, mesh, mode, stop)?
            };
            sweep.set_depth(depth);
            None
        }
    };
    let cap = (mode == BoolMode::Difference && matches!(end, ExtrusionLimit::Next)
        && sweep.signed_height.abs() < through_all(&sweep, mesh))
        .then(|| cap::EndCap::new(&sweep));
    if let Some(clip) = clip {
        tool = Solid::Boolean { mode: BoolMode::Intersection, a: Box::new(tool), tools: vec![clip] };
    }
    let result = Solid::Boolean { mode, a: stock, tools: vec![tool] };
    if !first_wall.is_empty() {
        // If a faceted trim gave an end still inside material, the exact difference
        // has a planar floor cut by the tool cap. It must never pass as a through wall.
        let output = built(&result)?.filter(|m| m.exact)
            .ok_or_else(|| BuildError::new("The exact build could not verify the Up to Next cut."))?;
        if let Some(cap) = cap {
            cap.check(mesh, &output, stop)?;
        }
        first_wall::check_faces(mesh, &output, &first_wall, stop)?;
    }
    Ok(result)
}

/// How many times the kernel's coincidence tolerance a tool the engine is free to end reaches
/// past the part (through1). The kernel takes two faces within its intersection
/// tolerance (twice the zone tolerance, 2e-5 mm on a part of ordinary size) for one, and the
/// widest band in which it is known to misjudge a face near another is a cut up to 2e-3 mm from
/// a bore of radius 50 or 500 (`vendor/csg_brep_model/tests/kernel_close_faces.rs`, listed in
/// the changelog): a thousand zones, 1e-2 mm, is five times that band and still far inside the
/// 0.1 mm an Up to Next cut ends past its last wall and the 1 mm a Hole Through All goes past
/// the part. A Through All of 1e-6 of the part's size (the old reach) ended its walls 2e-5 mm
/// past a 20 mm part, where the kernel kept them (by-hand session 10: 23119.999 for 23120).
pub(crate) const REACH_PAST_ZONES: f64 = 1000.;

/// The largest coordinate of the part's box, at least 1 mm (mm).
fn part_size(mesh: &Mesh) -> f64 {
    let [lo, hi] = mesh.exact_bounds.unwrap_or_else(|| [mesh.min.map(f64::from), mesh.max.map(f64::from)]);
    lo.into_iter().chain(hi).map(f64::abs).fold(1., f64::max)
}

/// How far past the part a tool that the engine is free to end reaches (mm), on a part whose
/// largest coordinate is `size`: [`REACH_PAST_ZONES`] times the kernel's zone tolerance for a
/// model of that size (never less than its default), and never less than 1e-6 of the size, the
/// outward f32 rounding of a drawing's bounds. No face of such a tool can then be taken by the
/// kernel for a face of the part.
pub(crate) fn reach_past(size: f64) -> f64 {
    use makepad_csg_brep::geom::tol;
    let zone = tol::ZONE_TOL_3D.max(tol::size_estimate_to_zone_tol_3d(size.abs()));
    (REACH_PAST_ZONES * zone).max(1e-6 * size.abs())
}

fn through_all(sweep: &Sweep<'_>, mesh: &Mesh) -> f64 {
    let [lo, hi] = mesh.exact_bounds.unwrap_or_else(|| [mesh.min.map(f64::from), mesh.max.map(f64::from)]);
    let dir = sweep.direction();
    let far = std::array::from_fn(|i| if dir[i] >= 0. { hi[i] } else { lo[i] });
    let near = std::array::from_fn(|i| if dir[i] >= 0. { lo[i] } else { hi[i] });
    let length = dot(sub(far, sweep.frame.position), dir);
    // End in empty space, clear of anything the kernel could take for the part's far face.
    let clearance = reach_past(part_size(mesh));
    if sweep.both {
        2. * (length.max(-dot(sub(near, sweep.frame.position), dir)) + clearance)
    } else {
        length.max(0.) + clearance
    }
}

fn to_face(sweep: &mut Sweep<'_>, mesh: &Mesh, name: &PickName) -> Result<Option<Solid>, BuildError> {
    let i = mesh.face_index(name, "Up to Face", "Pick a flat face and set End to Up to Face again.")?;
    let face = &mesh.face_info[i];
    let mut normal = face.normal.ok_or_else(|| BuildError::stale_pick(format!("{} is no longer flat.", name.description)))?;
    let direction = sweep.direction();
    let across = dot(normal, direction);
    if across.abs() < 1e-9 {
        return Err(BuildError::new(format!("The extrusion runs parallel to {}.", name.description)));
    }
    if across < 0. { normal = normal.map(|v| -v); }
    let origin = sweep.frame.position;
    let offset = dot(sub(face.middle, origin), normal);
    let (u, v, _) = sweep.frame.axes();
    let [lo, hi] = sweep.profile_bounds();
    let mut depths = [f64::INFINITY, f64::NEG_INFINITY];
    for x in [lo[0], hi[0]] {
        for y in [lo[1], hi[1]] {
            let start = x * dot(u, normal) + y * dot(v, normal);
            let depth = (offset - start) / across.abs();
            depths = [depths[0].min(depth), depths[1].max(depth)];
        }
    }
    if depths[0] <= 1e-7 || !depths[1].is_finite() {
        return Err(BuildError::new(format!("{} must be ahead of the whole profile.", name.description)));
    }
    if across.abs() > 1. - 1e-14 && (depths[1] - depths[0]) < 1e-8 {
        sweep.set_depth(offset / across.abs());
        return Ok(None);
    }

    // For a slanted face, intersect the sweep with the start side of the plane.
    // This finite box covers the entire swept profile, leaving only its far face active.
    // Past the face's plane by as much as a Through All reaches past the part (through1).
    let depth = depths[1] + reach_past(part_size(mesh).max(depths[1]));
    sweep.set_depth(depth);
    let reach = depth + offset.abs() + lo.into_iter().chain(hi).map(f64::abs).sum::<f64>() + 1.;
    let point = std::array::from_fn(|i| origin[i] + normal[i] * (offset - reach / 2.));
    let (plane, position, rotation) = crate::sketch_placement_on_face(crate::FacePick { point, normal });
    let (x, y, z) = SketchFrame { plane, position, rotation }.axes();
    let (position, rotation) = crate::placement_from_matrix(std::array::from_fn(|i| [x[i], y[i], z[i], point[i]]));
    Ok(Some(Solid::Placed { solid: Box::new(Solid::Box { size: [2. * reach, 2. * reach, reach] }), position, rotation }))
}

fn next_layer(sweep: &Sweep<'_>, mesh: &Mesh, mode: BoolMode, stop: &dyn Fn() -> bool) -> Result<f64, BuildError> {
    Ok(layer(sweep, mesh, mode, stop, &mut Vec::new())?.depth)
}

fn layer(sweep: &Sweep<'_>, mesh: &Mesh, mode: BoolMode, stop: &dyn Fn() -> bool, first: &mut Vec<bool>) -> Result<first_wall::WallEnd, BuildError> {
    if !mesh.exact {
        return Err(BuildError::new("Up to Next needs an exact body."));
    }
    let (u, v, _) = sweep.frame.axes();
    let axes = [u, v, sweep.direction()];
    let origin = sweep.frame.position;
    let scale = mesh.exact_bounds.into_iter().flatten().flatten().chain(origin)
        .map(f64::abs).fold(1., f64::max);
    let tolerance = (128. * f64::EPSILON * scale).max(1e-8);
    let project = |p| axes.map(|axis| dot(sub(p, origin), axis));
    first_wall::depth_and_faces(sweep, mesh, mode, project, tolerance, stop, first)
}

/// The words for a drill that leaves the part without meeting a void.
pub(crate) const NO_VOID: &str = "Up to Next finds no void: the drill would go through the part. Choose Through All, or Blind with a depth.";

/// Up to Next for a round drill (N-082, N-083): the depth, from `start` along `drill`, at
/// which a drill of `radius` has left the first wall it enters. The question is the one a
/// cut's Up to Next answers, for a circle swept from outside the part along the drill's axis.
/// A drill that leaves the part altogether found no void: it is refused, since Through All
/// says that.
pub(crate) fn drill_next_depth(mesh: &Mesh, start: P3, drill: P3, radius: f64, stop: &dyn Fn() -> bool, check: &mut DrillCheck) -> Result<f64, BuildError> {
    let [lo, hi] = mesh.exact_bounds.unwrap_or_else(|| [mesh.min.map(f64::from), mesh.max.map(f64::from)]);
    // Back along the axis to outside the part's bounds, so the first wall is the one entered.
    let corners = (0..8).map(|k: usize| std::array::from_fn::<f64, 3, _>(|i| if k >> i & 1 == 1 { hi[i] } else { lo[i] }));
    let back = corners.clone().map(|c| -dot(sub(c, start), drill)).fold(0., f64::max) + 1.;
    let far = corners.map(|c| dot(sub(c, start), drill)).fold(0., f64::max);
    let origin: P3 = std::array::from_fn(|i| start[i] - back * drill[i]);
    let (plane, position, rotation) = crate::sketch_placement_on_face(crate::FacePick { point: origin, normal: drill });
    let frame = SketchFrame { plane, position, rotation };
    let (u, v, _) = frame.axes();
    let center = [dot(sub(origin, position), u), dot(sub(origin, position), v)];
    let profile = Profile { outlines: vec![crate::Outline::Circle { center, radius }] };
    let mut height = 1.;
    let mut sweep = Sweep { frame, profile: &profile, signed_height: &mut height, both: false };
    let mut first = Vec::new();
    let end = layer(&sweep, mesh, BoolMode::Difference, stop, &mut first)?;
    let reach = end.depth;
    let depth = reach - back;
    // The drill leaves the part: past its far side along the axis there is nothing.
    let leaves = !end.has_reentry && (depth >= far - 1e-6 * (1. + far.abs())
        || crate::sketch_holes::first_entry(mesh, start, drill.map(|x| -x)).is_some_and(|exit|
            depth >= dot(sub(exit.point, start), drill) - 1e-6 && !opens_into_bore(mesh, exit, drill)));
    if leaves {
        return Err(BuildError::new(NO_VOID));
    }
    // The cut's own checks after the exact drill (N-082): no floor left inside material,
    // and every face of the stock outside the first wall unchanged.
    sweep.set_depth(reach);
    check.include(DrillCheck { caps: vec![cap::EndCap::new(&sweep)], first });
    Ok(depth)
}

/// What a Hole Up to Next is checked against once its drills are cut exactly, as a cut's
/// Up to Next is: the stock faces each drill's first wall may change, and each drill's end.
#[derive(Default)]
pub(crate) struct DrillCheck {
    first: Vec<bool>,
    caps: Vec<cap::EndCap>,
}

impl DrillCheck {
    pub(crate) fn include(&mut self, other: Self) {
        self.caps.extend(other.caps);
        if self.first.is_empty() {
            self.first = other.first;
        } else {
            for (face, allowed) in self.first.iter_mut().zip(other.first) { *face |= allowed; }
        }
    }

    pub(crate) fn check(&self, stock: &Mesh, result: &Mesh, stop: &dyn Fn() -> bool) -> Result<(), BuildError> {
        if !result.exact {
            return Err(BuildError::new("The exact build could not verify the Up to Next hole."));
        }
        for cap in &self.caps {
            cap.check(stock, result, stop)?;
        }
        if !self.first.is_empty() {
            first_wall::check_faces(stock, result, &self.first, stop)?;
        }
        Ok(())
    }
}

/// A clearance hole or a slot can open the entire far wall under the new drill.
/// At an inward-facing cylindrical exit the rest of the bore still identifies
/// the cavity: at the same axial station its surface continues onto the far
/// half. A half-revolved shell opening straight to the outside has no such rim.
fn opens_into_bore(mesh: &Mesh, exit: crate::sketch_holes::Hit, drill: P3) -> bool {
    let Some(bore) = mesh.round_face(exit.face as usize) else { return false };
    let along = dot(drill, bore.axis);
    let across = std::array::from_fn(|i| drill[i] - along * bore.axis[i]);
    let station = dot(sub(exit.point, bore.center), bore.axis);
    if dot(sub(exit.point, bore.center), across) >= -1e-8 { return false; }
    mesh.face_triangles().any(|(id, tri)| {
        let Some(face) = mesh.round_face(id as usize) else { return false };
        if (face.diameter - bore.diameter).abs() > 1e-8
            || dot(face.axis, bore.axis).abs() < 1. - 1e-12
            || crate::display::cross(sub(face.center, bore.center), bore.axis).iter().any(|v| v.abs() > 1e-8)
        { return false; }
        // Intersect each edge of this bore patch with the drill's axial station.
        (0..3).any(|i| {
            let a = sub(tri[i], bore.center);
            let b = sub(tri[(i+1)%3], bore.center);
            let u = dot(a, bore.axis) - station;
            let v = dot(b, bore.axis) - station;
            if u.abs() <= 1e-9 { return dot(a, across) > 1e-8; }
            if u * v > 0. || u == v { return false; }
            dot(a, across) + (u / (u - v)) * dot(sub(b, a), across) > 1e-8
        })
    })
}
