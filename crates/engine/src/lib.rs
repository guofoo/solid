//! solid-engine: the seam between the app and any geometry kernel.
//!
//! The app describes a body as a [`Solid`] and gets back a display [`Mesh`]; it never names a
//! kernel type. [`MeshEngine`] is the first backend (triangle meshes, on `makepad-csg-graph`), and
//! [`Worker`] runs any [`Engine`] on a background thread so the UI never blocks.
//!
//! Units are millimetres and Y is up. Rotations are degrees, applied about X, then Y, then Z, and
//! then the body is moved: exactly the convention of `makepad-csg-graph`.

#![forbid(unsafe_code)]

mod display;
mod mesh_engine;
mod sketch;
mod stl;
mod worker;

#[cfg(test)]
mod tests;

pub use mesh_engine::{placement_matrix, MeshEngine};
pub use sketch::{plane_axes, sketch_mesh, Outline, Plane, Profile, Segment, SketchMesh, P2};
pub use stl::write_stl;
pub use worker::{Built, Job, Worker};

use std::sync::Arc;

/// A point, vector or triple of angles: x, y, z.
pub type P3 = [f64; 3];

/// A solid to build, in its own local frame (mm, Y up).
#[derive(Clone, Debug, PartialEq)]
pub enum Solid {
    /// A box centred on the origin; `size` is its extent along X, Y, Z.
    Box { size: P3 },
    /// A cylinder along Y, centred on the origin. `top_radius` 0 gives a pointed cone.
    Cylinder { radius: f64, top_radius: f64, height: f64 },
    /// A sphere centred on the origin.
    Sphere { radius: f64 },
    /// A torus in the XZ plane: `radius` from its centre to the middle of the tube, `tube` the tube's radius.
    Torus { radius: f64, tube: f64 },
    /// Extrudes along the plane normal, centred on the plane when `both` is set.
    Extrude { profile: Profile, plane: Plane, height: f64, both: bool },
    /// Revolves about the plane's v axis by an angle in (0, 360] degrees.
    Revolve { profile: Profile, plane: Plane, angle: f64 },
    /// `solid` rotated about X, then Y, then Z (degrees), then moved by `position`.
    Placed { solid: Box<Solid>, position: P3, rotation: P3 },
    /// `a` combined with every tool in order.
    Boolean { mode: BoolMode, a: Box<Solid>, tools: Vec<Solid> },
}

/// How a [`Solid::Boolean`] combines its solids.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoolMode {
    /// Everything inside `a` or any tool.
    Union,
    /// `a` with every tool cut away.
    Difference,
    /// What `a` and every tool have in common.
    Intersection,
}

/// A body ready to draw: f32, indexed triangles, per-vertex unit normals (vertices are split along
/// creases so flat faces shade flat and round faces shade smooth).
#[derive(Clone, Debug)]
pub struct Mesh {
    /// One per vertex.
    pub positions: Vec<[f32; 3]>,
    /// One unit normal per vertex, pointing out of the body.
    pub normals: Vec<[f32; 3]>,
    /// Three per triangle, counter-clockwise seen from outside.
    pub indices: Vec<u32>,
    /// Sharp edges as line segments, for drawing outlines.
    pub edges: Vec<[[f32; 3]; 2]>,
    /// The smallest corner of the box around `positions`.
    pub min: [f32; 3],
    /// The largest corner of the box around `positions`.
    pub max: [f32; 3],
    /// mm^3
    pub volume: f64,
}

/// Why a solid could not be built, in words a person can read.
#[derive(Clone, Debug, PartialEq)]
pub struct BuildError {
    /// What is wrong, e.g. "the sphere radius must be greater than zero (it is -1)".
    pub message: String,
}

impl BuildError {
    pub(crate) fn new(message: impl Into<String>) -> BuildError {
        BuildError { message: message.into() }
    }
}

impl std::fmt::Display for BuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for BuildError {}

/// A geometry backend: solids in, display meshes out.
pub trait Engine: Send {
    /// Builds `solid`. Bad input and kernel failures are errors, never panics. Building a solid
    /// equal to one still cached returns the same `Arc`, so a caller can skip work with `Arc::ptr_eq`.
    fn build(&mut self, solid: &Solid) -> Result<Arc<Mesh>, BuildError>;

    /// Marks the start of one batch of builds (the bodies of one document revision), letting the
    /// backend drop cached results that the last few batches did not ask for. [`Worker`] calls it
    /// before every job; an engine that is never told keeps everything it has built.
    fn begin_batch(&mut self) {}
}
