//! A body as a watertight triangle mesh, to a chord tolerance.
//!
//! Every edge is sampled once in 3D and each face it bounds reuses those points, so
//! neighbouring faces share their vertices exactly. A face is triangulated in its surface
//! parameters: its trim loops are the constraints of a Delaunay triangulation, points
//! inside come from a quadtree that splits where the surface leaves its chord, then
//! triangles still off the surface get their centres added. All of it scales with
//! the tolerance, so a finer view asks again with a smaller one.
//! Each corner carries its face's exact surface normal.

use crate::guard::BrepError;
use crate::ops::Body;
use makepad_csg_boolean::cdt::{Point2 as CdtPoint, CDT};
use makepad_csg_brep::curve::curve::{Curve, CurveKind};
use makepad_csg_brep::geom::extent1d::Extent1d;
use makepad_csg_brep::geom::extent2d::Extent2d;
use makepad_csg_brep::geom::global_solver::SolverOperation;
use makepad_csg_brep::kernel::Kernel;
use makepad_csg_brep::limits;
use makepad_csg_brep::math::{Point2, Point3, Vec3};
use makepad_csg_brep::nurbs::b_spline_surface_n_lib::p2::OrientType;
use makepad_csg_brep::query::api_queries::{face_bounding_box, face_internal_point};
use makepad_csg_brep::surface::surface::{p4::NoObject, p5::DropPointOptions, Surface, SurfaceKind};
use makepad_csg_brep::topology::edgeuse::p1 as eu;
use makepad_csg_brep::topology::edgeuse::p3 as eu3;
use makepad_csg_brep::topology::{brep, edge, face, EdgeId, EdgeuseId, FaceId, FaceuseId, VertexId};
use makepad_csg_mesh::mesh::TriMesh;
use makepad_csg_math::{dvec3, orient2d};
use std::collections::{HashMap, HashSet};

/// What a tessellation aims for.
#[derive(Clone, Copy, Debug)]
pub struct TessOptions {
    /// Largest distance between the surface and its triangles (mm).
    pub chord: f64,
    /// Above this many triangles the chord doubles and it starts again, and the result says so.
    pub max_triangles: usize,
}

impl Default for TessOptions {
    fn default() -> TessOptions {
        TessOptions { chord: 0.02, max_triangles: 4_000_000 }
    }
}

/// A tessellated body.
#[derive(Clone, Debug)]
pub struct TessMesh {
    pub mesh: TriMesh,
    /// The face each triangle came from.
    pub tri_face: Vec<u32>,
    /// The chord it reached: larger than asked when the triangle budget ran out.
    pub chord: f64,
}

/// An edge shorter than this is a point (mm).
const COLLAPSED: f64 = 1e-7;

/// The side of a face that bounds material, and whether its outward normal is Su x Sv
/// (the material-side use runs against the surface when its orientation is `Same`).
/// A face has two uses; a boolean can leave the material on either.
pub fn material_use(b: &Body, f: FaceId) -> Result<(FaceuseId, bool), BrepError> {
    let up = face::p2::upward_faceuse(b, f)?.ok_or_else(|| BrepError::Kernel("a face without a use".into()))?;
    let mate = b.faceuse(up)?.mate.ok_or_else(|| BrepError::Kernel("a face use without a mate".into()))?;
    let is_void = |fu: FaceuseId| -> Result<bool, BrepError> {
        let shell = eu::faceuse_region(b, fu)?.ok_or_else(|| BrepError::Kernel("a face use outside any region".into()))?;
        Ok(b.region(shell)?.is_void() != 0)
    };
    let fu = if is_void(up)? && !is_void(mate)? { mate } else { up };
    Ok((fu, matches!(b.faceuse(fu)?.orientation, OrientType::Opposite)))
}

/// One loop of a face, as points in the surface's parameters with their mesh vertices.
struct LoopPoints {
    uv: Vec<[f64; 2]>,
    vertex: Vec<u32>,
}

struct Tess<'a> {
    k: &'a Kernel,
    chord: f64,
    out: TriMesh,
    vertex_of: HashMap<VertexId, u32>,
    /// An edge's samples: parameters and their mesh vertices.
    edge_samples: HashMap<EdgeId, (Vec<f64>, Vec<u32>)>,
}

fn p(a: Point3) -> makepad_csg_math::Vec3d {
    dvec3(a.x, a.y, a.z)
}

/// Parameters along `curve` within `chord`, by bisection, ends included.
fn sample_params(k: &Kernel, curve: &Curve, lo: f64, hi: f64, chord: f64) -> Result<Vec<f64>, BrepError> {
    const MAX_DEPTH: u32 = 14;
    fn dev(a: Point3, b: Point3, q: Point3) -> f64 {
        let ab = dvec3(b.x - a.x, b.y - a.y, b.z - a.z);
        let aq = dvec3(q.x - a.x, q.y - a.y, q.z - a.z);
        let t = (aq.x * ab.x + aq.y * ab.y + aq.z * ab.z) / (ab.x * ab.x + ab.y * ab.y + ab.z * ab.z).max(1e-30);
        let t = t.clamp(0.0, 1.0);
        let d = dvec3(aq.x - ab.x * t, aq.y - ab.y * t, aq.z - ab.z * t);
        (d.x * d.x + d.y * d.y + d.z * d.z).sqrt()
    }
    fn split(k: &Kernel, c: &Curve, t0: f64, a: Point3, t1: f64, b: Point3, chord: f64, depth: u32, out: &mut Vec<f64>) -> Result<(), BrepError> {
        limits::probe();
        let tm = 0.5 * (t0 + t1);
        let m = c.evaluate_point(k, tm)?;
        let q1 = c.evaluate_point(k, 0.5 * (t0 + tm))?;
        let q3 = c.evaluate_point(k, 0.5 * (tm + t1))?;
        let far = dev(a, b, m).max(dev(a, b, q1)).max(dev(a, b, q3));
        // A closed edge starts and ends at one point: it must split at the top.
        // Preserve the five-degree angular resolution of the CAD display on small radii.
        let angular_chord = (dist3(a, b) * (0.5 * (1.25_f64.to_radians()).tan())).max(COLLAPSED);
        if depth < MAX_DEPTH && (far > chord.min(angular_chord) || (depth == 0 && dist3(a, b) < COLLAPSED)) {
            split(k, c, t0, a, tm, m, chord, depth + 1, out)?;
            out.push(tm);
            split(k, c, tm, m, t1, b, chord, depth + 1, out)?;
        }
        Ok(())
    }
    let (a, b) = (curve.evaluate_point(k, lo)?, curve.evaluate_point(k, hi)?);
    let mut out = vec![lo];
    split(k, curve, lo, a, hi, b, chord, 0, &mut out)?;
    out.push(hi);
    Ok(out)
}

impl Tess<'_> {
    fn vertex(&mut self, v: Option<VertexId>, at: Point3) -> u32 {
        match v {
            Some(id) => *self.vertex_of.entry(id).or_insert_with(|| self.out.add_vertex(p(at))),
            None => self.out.add_vertex(p(at)),
        }
    }

    /// The samples of an edge in its own direction.
    fn edge(&mut self, b: &Body, e: EdgeId) -> Result<(Vec<f64>, Vec<u32>), BrepError> {
        if let Some(s) = self.edge_samples.get(&e) {
            return Ok(s.clone());
        }
        let (v0, v1) = edge::start_end_vertices(b, e)?;
        let curve = edge::curve(b, e)?.ok_or_else(|| BrepError::Kernel("an edge without a curve".into()))?;
        let interval = b.edge(e)?.interval;
        let (lo, hi) = (interval.min(), interval.max());
        let mut params = sample_params(self.k, curve, lo, hi, self.chord)?;
        let start = curve.evaluate_point(self.k, lo)?;
        let mut collapsed = true;
        for t in &params {
            collapsed &= dist3(curve.evaluate_point(self.k, *t)?, start) < COLLAPSED;
        }
        if collapsed {
            // A pole: one point in space, a line in the face's parameters.
            let id = self.vertex(v0.or(v1), start);
            params = vec![lo, 0.5 * (lo + hi), hi];
            let vertices = vec![id; 3];
            self.edge_samples.insert(e, (params.clone(), vertices.clone()));
            return Ok((params, vertices));
        }
        let mut vertices = Vec::with_capacity(params.len());
        for (i, t) in params.iter().enumerate() {
            let at = curve.evaluate_point(self.k, *t)?;
            let id = if i == 0 {
                self.vertex(v0, at)
            } else if i + 1 == params.len() {
                self.vertex(v1, at)
            } else {
                self.out.add_vertex(p(at))
            };
            vertices.push(id);
        }
        self.edge_samples.insert(e, (params.clone(), vertices.clone()));
        Ok((params, vertices))
    }

    /// One loop's points in the face's parameters.
    fn loop_points(&mut self, b: &mut Body, uses: &[EdgeuseId]) -> Result<LoopPoints, BrepError> {
        let mut out = LoopPoints { uv: Vec::new(), vertex: Vec::new() };
        let mut ends = Vec::new();
        for use_id in uses {
            let use_id = *use_id;
            let e = eu::edge(b, use_id)?.ok_or_else(|| BrepError::Kernel("an edge use without an edge".into()))?;
            let same = !matches!(eu::orientation(b, use_id)?, OrientType::Opposite);
            eu3::get_or_create_uv_trim_curve(self.k, b, use_id, false, false, true)?;
            let trim = eu::uv_trim_curve(b, use_id)?.0.cloned().ok_or_else(|| BrepError::Kernel("an edge use without a trim curve".into()))?;
            if edge::curve(b, e)?.is_none() {
                // A collapsed edge (a pole): one vertex, many parameters along the trim.
                let v = eu::vertexuse(b, use_id)?;
                let vertex = match v {
                    Some(vu) => b.vertexuse(vu)?.vertex,
                    None => None,
                };
                let range = trim.natural_interval();
                let first = trim.evaluate_point(self.k, range.min())?;
                let at = {
                    let face_id = eu::face(b, use_id)?.ok_or_else(|| BrepError::Kernel("a loop edge use without a face".into()))?;
                    let surface = b.face(face_id)?.surface.as_ref().ok_or_else(|| BrepError::Kernel("a face without a surface".into()))?;
                    surface.evaluate_point(self.k, Point2::new(first.x, first.y))?
                };
                let id = self.vertex(vertex, at);
                let n = 2;
                for i in 0..n {
                    let s = if same { i as f64 / n as f64 } else { 1.0 - i as f64 / n as f64 };
                    let q = trim.evaluate_point(self.k, range.min() + (range.max() - range.min()) * s)?;
                    out.uv.push([q.x, q.y]);
                    out.vertex.push(id);
                }
                continue;
            }
            let (params, vertices) = self.edge(b, e)?;
            let range = trim.natural_interval();
            let n = params.len();
            // Every point but the last: the next use starts where this one ends.
            for i in 0..n - 1 {
                let j = if same { i } else { n - 1 - i };
                let t = range.clamp_value(params[j]);
                let q = trim.evaluate_point(self.k, t)?;
                out.uv.push([q.x, q.y]);
                out.vertex.push(vertices[j]);
            }
            let j = if same { n - 1 } else { 0 };
            let q = trim.evaluate_point(self.k, range.clamp_value(params[j]))?;
            ends.push((out.uv.len(), [q.x, q.y], vertices[j]));
        }
        // An offset cone can end at a pole without a degenerate trim edge.
        // Both seam uses meet the same 3D vertex, but their ends are a whole
        // period apart in UV. Omitting one corner cuts the UV rectangle in half.
        let Some(&first) = uses.first() else { return Ok(out) };
        let f = eu::face(b, first)?.ok_or_else(|| BrepError::Kernel("missing face".into()))?;
        let surface = b.face(f)?.surface.as_ref().ok_or_else(|| BrepError::Kernel("missing surface".into()))?;
        // A plane has no pole. Its parameters are distances, so two trim ends this
        // close to the same vertex describe one corner, even if their last digits differ.
        if is_flat(surface) { return Ok(out); }
        for (i, q, vertex) in ends.into_iter().rev() {
            let next = i % out.uv.len();
            let r = out.uv[next];
            if vertex != out.vertex[next] || (q[0]-r[0]).abs().max((q[1]-r[1]).abs()) < 1e-8 { continue; }
            let at = self.out.vertices[vertex as usize];
            let mut collapsed = true;
            for t in [0., 0.25, 0.5, 0.75, 1.] {
                let uv = [q[0] + t*(r[0]-q[0]), q[1] + t*(r[1]-q[1])];
                collapsed &= p(eval(self.k, surface, uv)?).distance(at) < COLLAPSED;
            }
            if collapsed {
                out.uv.insert(i, q);
                out.vertex.insert(i, vertex);
            }
        }
        Ok(out)
    }

    fn face(&mut self, b: &mut Body, f: FaceId, tri_face: &mut Vec<u32>, index: u32) -> Result<(), BrepError> {
        limits::probe();
        let (fu, same) = material_use(b, f)?;
        let mut loops = Vec::new();
        for lu in eu::faceuse_loopuses(b, fu, false, None)? {
            let uses = eu::loopuse_edgeuses(b, lu)?;
            let l = self.loop_points(b, &uses)?;
            if l.uv.len() >= 2 {
                loops.push(l);
            }
        }
        if loops.is_empty() {
            return Err(BrepError::Kernel(format!("face {} has no boundary", f.index())));
        }
        let surface = b.face(f)?.surface.as_ref().ok_or_else(|| BrepError::Kernel("a face without a surface".into()))?.clone_for_evaluation()?;
        let flip = !same;
        triangulate_face(self.k, &surface, &loops, self.chord, flip, &mut self.out, tri_face, index)
    }
}

fn eval(k: &Kernel, s: &Surface, uv: [f64; 2]) -> Result<Point3, BrepError> {
    Ok(s.evaluate_point(k, Point2::new(uv[0], uv[1]))?)
}

fn dist3(a: Point3, b: Point3) -> f64 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2) + (a.z - b.z).powi(2)).sqrt()
}

fn mid3(a: Point3, b: Point3) -> Point3 {
    Point3::new(0.5 * (a.x + b.x), 0.5 * (a.y + b.y), 0.5 * (a.z + b.z))
}

/// Points inside the face: a cell splits along the directions in which the surface leaves
/// its chord, so a cylinder grows strips, not a grid.
fn interior_points(k: &Kernel, s: &Surface, lo: [f64; 2], hi: [f64; 2], chord: f64, out: &mut Vec<[f64; 2]>) -> Result<(), BrepError> {
    /// Cells deeper than this are left to the triangle refinement.
    const MAX_DEPTH: u32 = 18;
    fn cell(k: &Kernel, s: &Surface, lo: [f64; 2], hi: [f64; 2], chord: f64, depth: u32, out: &mut Vec<[f64; 2]>) -> Result<(), BrepError> {
        limits::probe();
        let (mu, mv) = (0.5 * (lo[0] + hi[0]), 0.5 * (lo[1] + hi[1]));
        let c00 = eval(k, s, lo)?;
        let c11 = eval(k, s, hi)?;
        let c10 = eval(k, s, [hi[0], lo[1]])?;
        let c01 = eval(k, s, [lo[0], hi[1]])?;
        let e0 = eval(k, s, [mu, lo[1]])?;
        let e1 = eval(k, s, [mu, hi[1]])?;
        let e2 = eval(k, s, [lo[0], mv])?;
        let e3 = eval(k, s, [hi[0], mv])?;
        let along_u = dist3(e0, mid3(c00, c10)).max(dist3(e1, mid3(c01, c11)));
        let along_v = dist3(e2, mid3(c00, c01)).max(dist3(e3, mid3(c10, c11)));
        // The mixed term: zero on a cylinder, whatever the cell's size.
        let twist = dist3(mid3(c00, c11), mid3(c10, c01));
        // The first levels always split: a full turn can look flat at its corners.
        let start = depth < 4;
        let split_u = depth < MAX_DEPTH && (start || along_u > chord || twist > chord);
        let split_v = depth < MAX_DEPTH && (start || along_v > chord || twist > chord);
        match (split_u, split_v) {
            (true, true) => {
                out.push([mu, mv]);
                out.push([mu, lo[1]]);
                out.push([mu, hi[1]]);
                out.push([lo[0], mv]);
                out.push([hi[0], mv]);
                cell(k, s, lo, [mu, mv], chord, depth + 2, out)?;
                cell(k, s, [mu, lo[1]], [hi[0], mv], chord, depth + 2, out)?;
                cell(k, s, [lo[0], mv], [mu, hi[1]], chord, depth + 2, out)?;
                cell(k, s, [mu, mv], hi, chord, depth + 2, out)
            }
            (true, false) => {
                out.push([mu, lo[1]]);
                out.push([mu, hi[1]]);
                cell(k, s, lo, [mu, hi[1]], chord, depth + 1, out)?;
                cell(k, s, [mu, lo[1]], hi, chord, depth + 1, out)
            }
            (false, true) => {
                out.push([lo[0], mv]);
                out.push([hi[0], mv]);
                cell(k, s, lo, [hi[0], mv], chord, depth + 1, out)?;
                cell(k, s, [lo[0], mv], hi, chord, depth + 1, out)
            }
            (false, false) => Ok(()),
        }
    }
    cell(k, s, lo, hi, chord, 0, out)
}

fn is_flat(s: &Surface) -> bool {
    matches!(s.kind(), SurfaceKind::Plane(_))
}

/// The trim loops as segments in triangulation space, binned so that "is this inside" and
/// "is this next to the boundary" stay cheap for faces with thousands of boundary points.
struct Boundary {
    segs: Vec<([f64; 2], [f64; 2])>,
    origin: [f64; 2],
    cell: [f64; 2],
    n: usize,
    /// For each row: the segments crossing it.
    rows: Vec<Vec<u32>>,
    /// For each grid cell: the segments near it.
    grid: Vec<Vec<u32>>,
    /// How close to a segment a point may come: half its length, up to `reach`. Closer, the
    /// point would take the segment out of the Delaunay triangulation, and enforcing it costs.
    reach: f64,
    floor: f64,
}

impl Boundary {
    fn new(segs: Vec<([f64; 2], [f64; 2])>, size: [f64; 2], floor: f64, reach: f64) -> Boundary {
        let n = ((segs.len() as f64).sqrt() as usize).clamp(4, 512);
        let cell = [size[0].max(1e-12) / n as f64, size[1].max(1e-12) / n as f64];
        let origin = [0.0, 0.0];
        let mut b = Boundary { segs: Vec::new(), origin, cell, n, rows: vec![Vec::new(); n], grid: vec![Vec::new(); n * n], reach, floor };
        for (i, (s, e)) in segs.iter().enumerate() {
            let (r0, r1) = (b.row(s[1].min(e[1])), b.row(s[1].max(e[1])));
            for r in r0..=r1 {
                b.rows[r].push(i as u32);
            }
            let near = b.near_of(*s, *e);
            let (c0, c1) = (b.col(s[0].min(e[0]) - near), b.col(s[0].max(e[0]) + near));
            let (g0, g1) = (b.row(s[1].min(e[1]) - near), b.row(s[1].max(e[1]) + near));
            for r in g0..=g1 {
                for c in c0..=c1 {
                    b.grid[r * n + c].push(i as u32);
                }
            }
        }
        b.segs = segs;
        b
    }
    fn near_of(&self, a: [f64; 2], b: [f64; 2]) -> f64 {
        (0.5 * (a[0] - b[0]).hypot(a[1] - b[1])).min(self.reach).max(self.floor)
    }
    fn row(&self, y: f64) -> usize {
        (((y - self.origin[1]) / self.cell[1]).floor().max(0.0) as usize).min(self.n - 1)
    }
    fn col(&self, x: f64) -> usize {
        (((x - self.origin[0]) / self.cell[0]).floor().max(0.0) as usize).min(self.n - 1)
    }
    /// Even-odd over the loops.
    fn inside(&self, q: [f64; 2]) -> bool {
        let mut odd = false;
        for i in &self.rows[self.row(q[1])] {
            let (a, c) = self.segs[*i as usize];
            if (a[1] > q[1]) != (c[1] > q[1]) && q[0] < a[0] + (q[1] - a[1]) / (c[1] - a[1]) * (c[0] - a[0]) {
                odd = !odd;
            }
        }
        odd
    }
    fn is_near(&self, q: [f64; 2]) -> bool {
        self.grid[self.row(q[1]) * self.n + self.col(q[0])].iter().any(|i| {
            let (b, c) = self.segs[*i as usize];
            let (dx, dy) = (c[0] - b[0], c[1] - b[1]);
            let t = (((q[0] - b[0]) * dx + (q[1] - b[1]) * dy) / (dx * dx + dy * dy).max(1e-30)).clamp(0.0, 1.0);
            (q[0] - b[0] - dx * t).hypot(q[1] - b[1] - dy * t) < self.near_of(b, c)
        })
    }
}

/// Rounds a face refines before it settles for what it has.
const REFINE_ROUNDS: usize = 8;

#[allow(clippy::too_many_arguments)]
fn triangulate_face(
    k: &Kernel,
    s: &Surface,
    loops: &[LoopPoints],
    chord: f64,
    flip: bool,
    out: &mut TriMesh,
    tri_face: &mut Vec<u32>,
    index: u32,
) -> Result<(), BrepError> {
    let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
    for q in loops.iter().flat_map(|l| l.uv.iter()) {
        for i in 0..2 {
            lo[i] = lo[i].min(q[i]);
            hi[i] = hi[i].max(q[i]);
        }
    }
    let span = [(hi[0] - lo[0]).max(1e-12), (hi[1] - lo[1]).max(1e-12)];
    // Delaunay in about the surface's own metric: parameters may be radians against millimetres.
    let mid = [0.5 * (lo[0] + hi[0]), 0.5 * (lo[1] + hi[1])];
    let scale = {
        let c = eval(k, s, mid)?;
        let (du, dv) = (eval(k, s, [mid[0] + span[0] * 0.25, mid[1]])?, eval(k, s, [mid[0], mid[1] + span[1] * 0.25])?);
        [(dist3(c, du) / (span[0] * 0.25)).max(1e-6), (dist3(c, dv) / (span[1] * 0.25)).max(1e-6)]
    };
    let to_cdt = |q: [f64; 2]| [(q[0] - lo[0]) * scale[0], (q[1] - lo[1]) * scale[1]];
    let size = [span[0] * scale[0], span[1] * scale[1]];
    let mut segs = Vec::new();
    for l in loops {
        let n = l.uv.len();
        segs.extend((0..n).map(|i| (to_cdt(l.uv[i]), to_cdt(l.uv[(i + 1) % n]))));
    }
    let boundary = Boundary::new(segs, size, 1e-6 * (size[0] + size[1]), chord * 3.0);
    let mut extra: Vec<[f64; 2]> = Vec::new();
    if !is_flat(s) {
        interior_points(k, s, lo, hi, chord, &mut extra)?;
    }
    extra.retain(|q| {
        let a = to_cdt(*q);
        boundary.inside(a) && !boundary.is_near(a)
    });
    let mut seen: std::collections::HashSet<(u64, u64)> = std::collections::HashSet::with_capacity(extra.len());
    extra.retain(|q| seen.insert((q[0].to_bits(), q[1].to_bits())));
    // Parameters are cached between rounds: only what's new costs surface evaluations.
    let mut positions: HashMap<(u64, u64), Point3> = HashMap::with_capacity(extra.len());
    let mut passed: std::collections::HashSet<[u32; 3]> = std::collections::HashSet::new();
    let mut round = 0;
    loop {
        limits::probe();
        let mut cdt = CDT::new(CdtPoint { x: 0.0, y: 0.0 }, CdtPoint { x: size[0], y: size[1] });
        let mut uv: Vec<[f64; 2]> = Vec::new();
        let mut vertex: Vec<Option<u32>> = Vec::new();
        // One triangulation point per distinct parameter: two uses can meet at one.
        let mut point_of: HashMap<(u64, u64), (u32, u32)> = HashMap::new();
        let mut boundary_edges: Vec<(u32, u32)> = Vec::new();
        for l in loops {
            let mut ids = Vec::with_capacity(l.uv.len());
            for (q, v) in l.uv.iter().zip(&l.vertex) {
                let key = (q[0].to_bits(), q[1].to_bits());
                // (the triangulation's own id, the index its triangles use)
                let id = *point_of.entry(key).or_insert_with(|| {
                    let a = to_cdt(*q);
                    let id = cdt.insert_point(a[0], a[1]);
                    uv.push(*q);
                    vertex.push(Some(*v));
                    (id, uv.len() as u32 - 1)
                });
                ids.push(id);
            }
            let n = ids.len();
            for i in 0..n {
                let (a, b) = (ids[i], ids[(i + 1) % n]);
                if a != b {
                    cdt.add_constraint(a.0, b.0);
                    boundary_edges.push((a.1, b.1));
                }
            }
        }
        for q in &extra {
            let a = to_cdt(*q);
            cdt.insert_point(a[0], a[1]);
            uv.push(*q);
            vertex.push(None);
        }
        cdt.finalize();
        let mut on_surface: Vec<Point3> = Vec::with_capacity(uv.len());
        for q in &uv {
            let key = (q[0].to_bits(), q[1].to_bits());
            on_surface.push(match positions.get(&key) {
                Some(at) => *at,
                None => {
                    let at = eval(k, s, *q)?;
                    positions.insert(key, at);
                    at
                }
            });
        }
        let mut keep: Vec<[u32; 3]> = Vec::new();
        let mut grow: Vec<[f64; 2]> = Vec::new();
        for t in cdt.get_triangles() {
            let (ia, ib, ic) = (t[0] as usize, t[1] as usize, t[2] as usize);
            let (a, b, c) = (uv[ia], uv[ib], uv[ic]);
            let centre = [(a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0];
            let (ca, cb, cc) = (to_cdt(a), to_cdt(b), to_cdt(c));
            if !boundary.inside([(ca[0] + cb[0] + cc[0]) / 3.0, (ca[1] + cb[1] + cc[1]) / 3.0]) {
                continue;
            }
            let cross = orient2d(ca[0], ca[1], cb[0], cb[1], cc[0], cc[1]);
            if cross == 0.0 {
                continue;
            }
            keep.push(if cross > 0.0 { t } else { [t[0], t[2], t[1]] });
            let mut sorted = t;
            sorted.sort_unstable();
            if !is_flat(s) && round < REFINE_ROUNDS && !passed.contains(&sorted) {
                let (pa, pb, pc) = (on_surface[ia], on_surface[ib], on_surface[ic]);
                let flat = Point3::new((pa.x + pb.x + pc.x) / 3.0, (pa.y + pb.y + pc.y) / 3.0, (pa.z + pb.z + pc.z) / 3.0);
                let mut worst = (dist3(eval(k, s, centre)?, flat), centre);
                for (qa, qb, ma, mb) in [(a, b, pa, pb), (b, c, pb, pc), (c, a, pc, pa)] {
                    let m = [0.5 * (qa[0] + qb[0]), 0.5 * (qa[1] + qb[1])];
                    let d = dist3(eval(k, s, m)?, mid3(ma, mb));
                    if d > worst.0 {
                        worst = (d, m);
                    }
                }
                let at = to_cdt(worst.1);
                if worst.0 <= chord {
                    passed.insert(sorted);
                } else if boundary.inside(at) && !boundary.is_near(at) && seen.insert((worst.1[0].to_bits(), worst.1[1].to_bits())) {
                    grow.push(worst.1);
                }
            }
        }
        if !grow.is_empty() && round < REFINE_ROUNDS {
            extra.extend(grow);
            round += 1;
            continue;
        }
        // Two independently refined interior samples can have different parameters
        // yet land on the same display point. Retriangulate without the redundant
        // sample. Never remove a boundary vertex or merge different sheets.
        if !extra.is_empty() {
            let first_extra = uv.len() - extra.len();
            let mut remove = std::collections::HashSet::new();
            let display = |p: Point3| [p.x as f32, p.y as f32, p.z as f32];
            let tolerance = chord * 1e-4;
            for t in &keep {
                for (i, j) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                    let (i, j) = (i as usize, j as usize);
                    if i < first_extra || j < first_extra { continue; }
                    let (a, b) = (on_surface[i], on_surface[j]);
                    if display(a) == display(b) && dist3(a, b) <= tolerance
                        && (0..2).all(|k| (uv[i][k] - uv[j][k]).abs() * scale[k] <= tolerance)
                    {
                        remove.insert(i.max(j) - first_extra);
                    }
                }
            }
            if !remove.is_empty() {
                let mut index = 0;
                extra.retain(|_| {
                    let keep = !remove.contains(&index);
                    index += 1;
                    keep
                });
                passed.clear(); // CDT vertex indices change after a sample is removed.
                continue;
            }
        }
        // Every boundary edge must have survived, or the neighbour's side stays open.
        let mut present: std::collections::HashSet<(u32, u32)> = std::collections::HashSet::with_capacity(keep.len() * 3);
        for t in &keep {
            for (x, y) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                present.insert((x.min(y), x.max(y)));
            }
        }
        let missing = boundary_edges.iter().filter(|(x, y)| !present.contains(&((*x).min(*y), (*x).max(*y)))).count();
        if missing > 0 {
            return Err(BrepError::Kernel(format!("{missing} of {} boundary edges did not survive triangulation", boundary_edges.len())));
        }
        // One surface normal per triangulation point.
        let mut normals = Vec::with_capacity(uv.len());
        for q in &uv {
            let (_, du, dv) = s.evaluate_1st_derivatives(k, Point2::new(q[0], q[1]), false, false)?;
            let n = du.cross(dv);
            let len = n.length();
            let scale = du.length() * dv.length();
            normals.push(if len.is_finite() && scale.is_finite() && len > 0.0 && len >= 1e-12 * scale {
                let n = if flip { -n } else { n };
                Some(dvec3(n.x / len, n.y / len, n.z / len))
            } else {
                None
            });
        }
        let mut ids = vec![u32::MAX; uv.len()];
        for t in &keep {
            let corners = if flip { [t[0], t[2], t[1]] } else { *t };
            let mut mapped = [0u32; 3];
            for (j, c) in t.iter().enumerate() {
                let i = *c as usize;
                mapped[j] = match vertex[i] {
                    Some(v) => v,
                    None => {
                        if ids[i] == u32::MAX {
                            ids[i] = out.add_vertex(p(on_surface[i]));
                        }
                        ids[i]
                    }
                };
            }
            // A pole collapses a triangle to a line.
            if mapped[0] == mapped[1] || mapped[1] == mapped[2] || mapped[2] == mapped[0] {
                continue;
            }
            if flip {
                mapped.swap(1, 2);
            }
            let [a, b, c] = mapped.map(|i| out.vertices[i as usize]);
            let geometric = (b - a).cross(c - a);
            let len = geometric.length();
            // A sliver with no area of its own takes its corners' surface normals as they are.
            let geometric = (len.is_finite() && len > 0.0).then(|| geometric / len);
            // Triangles and their exact normals are appended together.
            out.triangles.push(mapped);
            out.corner_normals.extend(corners.map(|c| match (normals[c as usize], geometric) {
                (Some(n), Some(g)) if n.dot(g) < 0.0 => g,
                (Some(n), _) => n,
                (None, Some(g)) => g,
                (None, None) => dvec3(0.0, 0.0, 1.0),
            }));
            tri_face.push(index);
        }
        return Ok(());
    }
}

fn once(k: &Kernel, b: &mut Body, chord: f64) -> Result<TessMesh, BrepError> {
    let mut t = Tess { k, chord, out: TriMesh::new(), vertex_of: HashMap::new(), edge_samples: HashMap::new() };
    let mut tri_face = Vec::new();
    let faces = makepad_csg_brep::topology::brep::p1::faces(b, None)?;
    for f in faces {
        t.face(b, f, &mut tri_face, f.index() as u32).map_err(|e| match e {
            BrepError::Kernel(m) => BrepError::Kernel(format!("tessellating face {}: {m}", f.index())),
            other => other,
        })?;
    }
    Ok(TessMesh { mesh: t.out, tri_face, chord })
}

/// The body's mesh. Over the triangle budget the chord doubles: coarser, never a failure.
pub fn tessellate(k: &Kernel, b: &mut Body, options: &TessOptions) -> Result<TessMesh, BrepError> {
    let mut chord = options.chord.max(1e-5);
    loop {
        let m = once(k, b, chord)?;
        if m.mesh.triangle_count() <= options.max_triangles {
            return Ok(m);
        }
        chord *= 2.0;
    }
}

/// The outward normal of a face at parameters.
pub fn oriented_normal(k: &Kernel, b: &Body, f: FaceId, uv: Point2) -> Result<Vec3, BrepError> {
    let surface = b.face(f)?.surface.as_ref().ok_or_else(|| BrepError::Kernel("a face without a surface".into()))?;
    let (_, du, dv) = surface.evaluate_1st_derivatives(k, uv, false, false)?;
    let n = du.cross(dv);
    Ok(if material_use(b, f)?.1 { n } else { -n })
}

/// How tightly a face rounds outward at the middle of its domain: the radius of the round it
/// is there (a fillet, a sphere's patch, the outside of a torus) and that point, or `None` for a
/// face flat there or curving inward (a hole's wall, a cove). Read from the normal's turn over a
/// small step along each parameter: two surface evaluations more than the point's own.
pub fn convex_radius(k: &Kernel, b: &Body, f: FaceId) -> Result<Option<(f64, [f64; 3])>, BrepError> {
    let surface = b.face(f)?.surface.as_ref().ok_or_else(|| BrepError::Kernel("a face without a surface".into()))?;
    if matches!(surface.kind(), SurfaceKind::Plane(_)) {
        return Ok(None);
    }
    let outward = material_use(b, f)?.1;
    let at = |uv: Point2| -> Result<(Vec3, Vec3), BrepError> {
        let (p, du, dv) = surface.evaluate_1st_derivatives(k, uv, false, false)?;
        let n = du.cross(dv);
        let n = if outward { n } else { -n };
        Ok((p, n * (1.0 / n.length().max(1e-30))))
    };
    let domain = b.face(f)?.uv_domain;
    let (mid, span) = (domain.mid(), domain.max() - domain.min());
    let (p0, n0) = at(mid)?;
    let mut tightest: Option<f64> = None;
    for (su, sv) in [(1e-4, 0.0), (0.0, 1e-4)] {
        let (p1, n1) = at(Point2::new(mid.x + su * span.x, mid.y + sv * span.y))?;
        let (dp, dn) = (p1 - p0, n1 - n0);
        let step = dp.dot(dp);
        if step < 1e-24 {
            continue;
        }
        // the normal turns with the step on a round (outward), against it in a cove
        let curvature = dn.dot(dp) / step;
        if curvature > 1e-9 {
            tightest = Some(tightest.map_or(1.0 / curvature, |r: f64| r.min(1.0 / curvature)));
        }
    }
    Ok(tightest.map(|r| (r, [p0.x, p0.y, p0.z])))
}

/// Whether the solid's angle across an edge is under 180 degrees, and whether it is smooth.
pub fn edge_is_convex(k: &Kernel, b: &mut Body, e: EdgeId) -> Result<(bool, bool), BrepError> {
    let uses = edge::edgeuses(b, e, None, None)?;
    // Each face holds an edge through two uses (its two sides): only the outward side's.
    let mut loop_uses: Vec<EdgeuseId> = Vec::new();
    for u in uses {
        if !eu::is_loop_edgeuse(b, u)? {
            continue;
        }
        let Some(f) = eu::face(b, u)? else { continue };
        if eu::faceuse(b, u)? == Some(material_use(b, f)?.0) {
            loop_uses.push(u);
        }
    }
    let interval = b.edge(e)?.interval;
    let t = interval.mid();
    let curve = edge::curve(b, e)?.ok_or_else(|| BrepError::Kernel("an edge without a curve".into()))?.clone();
    let tangent = curve.evaluate(k, t, 1, false, true)?;
    let tangent = tangent.get(1).copied().ok_or_else(|| BrepError::Kernel("an edge without a tangent".into()))?;
    let mut seen: Vec<(Vec3, bool)> = Vec::new();
    for u in loop_uses {
        let Some(f) = eu::face(b, u)? else { continue };
        if seen.len() == 2 {
            break;
        }
        eu3::get_or_create_uv_trim_curve(k, b, u, false, false, true)?;
        let Some(trim) = eu::uv_trim_curve(b, u)?.0.cloned() else { continue };
        let q = trim.evaluate_point(k, trim.natural_interval().clamp_value(t))?;
        let n = oriented_normal(k, b, f, Point2::new(q.x, q.y))?;
        seen.push((n, !matches!(eu::orientation(b, u)?, OrientType::Opposite)));
    }
    let [(n1, same1), (n2, _)] = seen[..] else { return Ok((true, false)) };
    let (l1, l2) = (n1.length().max(1e-30), n2.length().max(1e-30));
    let cos = n1.dot(n2) / (l1 * l2);
    let smooth = cos > 1.0 - 1e-6;
    let dir = if same1 { tangent } else { -tangent };
    // The material-side use keeps its face on the right of n x t, so into the face is
    // t x n. On a convex edge going that way dips under the other face.
    Ok((dir.cross(n1).dot(n2) < 0.0, smooth))
}

/// Snapshot of one face of the pre-blend body, for geometric matching and post-blend rail
/// verification (decision N-477). `FaceId`s are not stable across `blend`, so surviving faces
/// are matched geometrically against these snapshots by interior point and outward normal.
pub(crate) struct ChamferOldFace {
    pub surface: Surface,
    pub uv_domain: Extent2d,
    pub outward: bool,
    pub plane: Option<(Point3, Vec3)>,
    pub p_int: Point3,
    pub bbox_min: [f64; 3],
    pub bbox_max: [f64; 3],
}

/// Snapshot of one selected edge before `blend`, referencing its two adjacent faces in
/// `ChamferSnapshot::faces` (decision N-477, N-511).
pub(crate) struct ChamferTarget {
    pub curve: Curve,
    pub interval: Extent1d,
    pub knots: Vec<f64>,
    pub v_start: Option<VertexId>,
    pub v_end: Option<VertexId>,
    pub p_start: Point3,
    pub p_end: Point3,
    pub tan_start: Option<Vec3>,
    pub tan_end: Option<Vec3>,
    pub f1_id: FaceId,
    pub f2_id: FaceId,
    pub f1_idx: usize,
    pub f2_idx: usize,
    /// Every sample [`inspect_chamfer_edge`] takes along the edge was read: false when a
    /// zero-length normal ended them early, so the angles handed to `accept` cover only the
    /// part of the edge before it (decision N-640: `chamfer_as_before` builds only on edges
    /// read whole; `chamfer_prepare` measures the built rails afterwards and keeps going).
    pub read_whole: bool,
}

impl ChamferTarget {
    /// True when two selected edges meet smoothly at a shared pre-blend vertex (so `blend`
    /// can merge them into one bevel face, decision N-511 (d2)).
    fn shares_smooth_vertex(&self, other: &Self) -> bool {
        const VERT_TOL: f64 = 1e-6;
        const TAN_COS: f64 = 0.9999;
        let a_ends = [
            (self.v_start, self.p_start, self.tan_start),
            (self.v_end, self.p_end, self.tan_end),
        ];
        let b_ends = [
            (other.v_start, other.p_start, other.tan_start),
            (other.v_end, other.p_end, other.tan_end),
        ];
        for (va, pa, ta) in a_ends {
            for (vb, pb, tb) in b_ends {
                let same_v = match (va, vb) {
                    (Some(x), Some(y)) => x == y,
                    _ => false,
                };
                if same_v || dist3(pa, pb) <= VERT_TOL {
                    if let (Some(ta), Some(tb)) = (ta, tb) {
                        if ta.dot(tb).abs() >= TAN_COS {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }
}

/// Pre-blend snapshot of all faces on a body plus the selected chamfer targets.
pub(crate) struct ChamferSnapshot {
    pub faces: Vec<ChamferOldFace>,
    pub targets: Vec<ChamferTarget>,
}

/// Finite statistics from measured samples on one rail.
#[derive(Clone, Debug)]
pub(crate) struct RailStats {
    pub min_d: f64,
    pub max_d: f64,
    pub max_mid_gap: f64,
}

/// Outcome of measuring a rail (edge(s) or shrunk vertex) against its pre-chamfer target
/// (decision N-511 (d3)). Unmeasured samples or non-finite values are never silently merged
/// into a clean measurement.
#[derive(Clone, Debug, Default)]
pub(crate) struct RailMeasure {
    pub stats: Option<RailStats>,
    pub has_unmeasured: bool,
}

impl RailMeasure {
    pub(crate) fn is_fully_measured(&self) -> bool {
        self.stats.is_some() && !self.has_unmeasured
    }
}

/// Result of measuring both rails of one chamfered edge on the built body.
#[derive(Clone, Debug, Default)]
pub(crate) struct TargetRailStats {
    pub rail1: RailMeasure,
    pub rail2: RailMeasure,
}

impl TargetRailStats {
    pub(crate) fn is_fully_measured(&self) -> bool {
        self.rail1.is_fully_measured() && self.rail2.is_fully_measured()
    }
}

/// Whether a surface is a single analytic piece with no local features between samples
/// (N-465 (a), N-477 (b): plane or planar as `face_kind` finds it, cylinder/cone, sphere, torus).
fn is_simple_surface(k: &Kernel, surface: &Surface) -> bool {
    matches!(
        surface.kind(),
        SurfaceKind::Plane(_)
            | SurfaceKind::Cone(_)
            | SurfaceKind::Sphere(_)
            | SurfaceKind::Torus(_)
    ) || surface.is_planar(k, 1e-9).is_ok_and(|p| p.is_planar)
}

/// Interior breaks (knots) of `curve` strictly inside `interval`.
/// Returns `None` when the kernel reports a failing status or fewer than two knots.
fn curve_breaks(k: &Kernel, curve: &Curve, interval: Extent1d) -> Option<Vec<f64>> {
    let nat = curve.natural_interval();
    let (a, b) = (nat.clamp_value(interval.min()), nat.clamp_value(interval.max()));
    let query_ivl = Extent1d::from_min_max(a, b);
    let ks = curve.knots_with_status(k, Some(&query_ivl)).ok()?;
    if ks.status.is_err() || ks.knots.len() < 2 || !ks.knots.iter().all(|v| v.is_finite()) {
        return None;
    }
    let (lo, hi) = (interval.min(), interval.max());
    Some(ks.knots.into_iter().filter(|&v| v > lo && v < hi).collect())
}

fn sort_dedup_breaks(breaks: &mut Vec<f64>, lo: f64, hi: f64) {
    let tol = 1e-12 * (hi - lo).abs().max(1.0);
    breaks.retain(|&v| v.is_finite() && v >= lo && v <= hi);
    breaks.push(lo);
    breaks.push(hi);
    breaks.sort_by(f64::total_cmp);
    let mut out = Vec::with_capacity(breaks.len());
    for v in breaks.drain(..) {
        if out.last().is_none_or(|&prev: &f64| v - prev > tol) {
            out.push(v);
        }
    }
    if let Some(last) = out.last_mut() {
        *last = hi;
    }
    if let Some(first) = out.first_mut() {
        *first = lo;
    }
    *breaks = out;
}

fn edge_material_faces(b: &Body, e: EdgeId) -> Result<Vec<(EdgeuseId, FaceId)>, BrepError> {
    let uses = edge::edgeuses(b, e, None, None)?;
    let mut loop_uses: Vec<(EdgeuseId, FaceId)> = Vec::new();
    for u in uses {
        if !eu::is_loop_edgeuse(b, u)? {
            continue;
        }
        let Some(f) = eu::face(b, u)? else { continue };
        if eu::faceuse(b, u)? == Some(material_use(b, f)?.0)
            && !loop_uses.iter().any(|&(_, prev)| prev == f)
        {
            loop_uses.push((u, f));
        }
    }
    Ok(loop_uses)
}

/// Early-refusal dihedral-angle check and pre-blend snapshot for one edge (decisions N-477 (b), N-497).
///
/// Uses 17 evenly spaced samples when both faces are simple, or every span of the edge curve
/// and both trim curves (ignoring any curve whose knots are unavailable; never refuses for
/// unknown pieces). Stops at the first sample that fails `accept`. A zero-length normal at
/// a sample ends the early angle check and nothing else, keeping the target for measurement,
/// and says so in the target (`read_whole` false). Returns `Ok(None)` when the edge does not separate two distinct faces with trim curves
/// and surfaces (refused by `chamfer_prepare`).
pub(crate) fn inspect_chamfer_edge<F>(
    k: &Kernel,
    b: &mut Body,
    e: EdgeId,
    mut accept: F,
) -> Result<Option<ChamferTarget>, BrepError>
where
    F: FnMut(f64, Option<bool>) -> Result<(), BrepError>,
{
    const SIMPLE_SAMPLES: usize = 17;
    const SPAN_INTERIOR: usize = 8;

    let loop_uses = edge_material_faces(b, e)?;
    if loop_uses.len() != 2 {
        return Ok(None);
    }
    let interval = b.edge(e)?.interval;
    let Some(curve) = edge::curve(b, e)?.cloned() else {
        return Ok(None);
    };
    let mut trims = Vec::with_capacity(2);
    for &(u, f) in &loop_uses {
        eu3::get_or_create_uv_trim_curve(k, b, u, false, false, true)?;
        let Some(trim) = eu::uv_trim_curve(b, u)?.0.cloned() else {
            return Ok(None);
        };
        let same = !matches!(eu::orientation(b, u)?, OrientType::Opposite);
        trims.push((f, trim, same));
    }
    let [(f1, ref trim1, same1), (f2, ref trim2, _)] = trims[..] else {
        return Ok(None);
    };
    let (Some(s1), Some(s2)) = (b.face(f1)?.surface.as_ref(), b.face(f2)?.surface.as_ref()) else {
        return Ok(None);
    };
    let orig_knots = curve_breaks(k, &curve, interval).unwrap_or_default();
    let (v_start, v_end) = edge::start_end_vertices(b, e)?;
    let p_start = curve.evaluate_point(k, interval.min())?;
    let p_end = curve.evaluate_point(k, interval.max())?;
    let unit_tan = |t: f64| -> Option<Vec3> {
        let eval = curve.evaluate(k, t, 1, false, true).ok()?;
        let v = *eval.get(1)?;
        let l = v.length();
        (l > 1e-30).then(|| v * (1.0 / l))
    };
    let tan_start = unit_tan(interval.min());
    let tan_end = unit_tan(interval.max());
    let mut target = ChamferTarget {
        curve: curve.clone(),
        interval,
        knots: orig_knots.clone(),
        v_start,
        v_end,
        p_start,
        p_end,
        tan_start,
        tan_end,
        f1_id: f1,
        f2_id: f2,
        f1_idx: 0,
        f2_idx: 0,
        read_whole: true,
    };

    let ts: Vec<f64> = if is_simple_surface(k, s1) && is_simple_surface(k, s2) {
        (0..SIMPLE_SAMPLES)
            .map(|i| {
                let frac = i as f64 / (SIMPLE_SAMPLES - 1) as f64;
                interval.min() + (interval.max() - interval.min()) * frac
            })
            .collect()
    } else {
        let mut breaks = orig_knots;
        if let Some(t1b) = curve_breaks(k, trim1, interval) {
            breaks.extend_from_slice(&t1b);
        }
        if let Some(t2b) = curve_breaks(k, trim2, interval) {
            breaks.extend_from_slice(&t2b);
        }
        sort_dedup_breaks(&mut breaks, interval.min(), interval.max());
        let spans = breaks.len().saturating_sub(1).max(1);
        let interior = if spans == 1 { SIMPLE_SAMPLES - 2 } else { SPAN_INTERIOR };
        let steps = interior + 1;
        let mut ts = Vec::with_capacity(spans * steps + 1);
        for (idx, span) in breaks.windows(2).enumerate() {
            let (a, b_end) = (span[0], span[1]);
            let start_j = usize::from(idx > 0);
            for j in start_j..=steps {
                ts.push(a + (b_end - a) * (j as f64 / steps as f64));
            }
        }
        ts
    };

    for t in ts {
        let q1 = trim1.evaluate_point(k, trim1.natural_interval().clamp_value(t))?;
        let q2 = trim2.evaluate_point(k, trim2.natural_interval().clamp_value(t))?;
        let n1 = oriented_normal(k, b, f1, Point2::new(q1.x, q1.y))?;
        let n2 = oriented_normal(k, b, f2, Point2::new(q2.x, q2.y))?;
        let (l1, l2) = (n1.length(), n2.length());
        if l1 <= 1e-30 || l2 <= 1e-30 {
            target.read_whole = false;
            break;
        }
        let cos = (n1.dot(n2) / (l1 * l2)).clamp(-1.0, 1.0);
        let ext = cos.acos();
        let angle = std::f64::consts::PI - ext;
        let convex = if ext > 1e-6 {
            let eval = curve.evaluate(k, t, 1, false, true)?;
            eval.get(1).map(|&tangent| {
                let dir = if same1 { tangent } else { -tangent };
                dir.cross(n1).dot(n2) < 0.0
            })
        } else {
            None
        };
        accept(angle, convex)?;
    }
    Ok(Some(target))
}

fn drop_point_on_curve(
    k: &Kernel,
    curve: &Curve,
    ivl: &Extent1d,
    pt: Point3,
    guess: Option<f64>,
    size_hint: f64,
) -> Result<Option<(f64, Point3, f64)>, BrepError> {
    if let Some(g) = guess {
        if let Ok(d) = curve.drop_point(k, ivl, pt, None, 1e-9, Some(g), SolverOperation::Minimize) {
            if d.success && d.distance <= size_hint * 1.15 {
                let q = curve.evaluate_point(k, d.parameter)?;
                return Ok(Some((d.parameter, q, d.distance)));
            }
        }
    }
    let d = curve.drop_point(k, ivl, pt, None, 1e-9, None, SolverOperation::Minimize)?;
    if !d.success {
        return Ok(None);
    }
    let q = curve.evaluate_point(k, d.parameter)?;
    Ok(Some((d.parameter, q, d.distance)))
}

fn closest_on_extended_carrier(curve: &Curve, p: Point3) -> Option<(Point3, f64)> {
    match curve.kind() {
        CurveKind::Line(l) => {
            let c = l.canonical_unit();
            let q = c.point + c.vector * (p - c.point).dot(c.vector);
            Some((q, (p - q).length()))
        }
        CurveKind::Ellipse(e) => {
            let c = e.canonical();
            if (c.radius_x - c.radius_y).abs() <= 1e-12 * c.radius_x.max(1.0) {
                let rel = p - c.position.origin();
                let ux = rel.dot(c.position.x_axis());
                let uy = rel.dot(c.position.y_axis());
                let rad = ux.hypot(uy);
                if rad > 1e-12 {
                    let q = c.position.origin()
                        + c.position.x_axis() * (c.radius_x * ux / rad)
                        + c.position.y_axis() * (c.radius_x * uy / rad);
                    return Some((q, (p - q).length()));
                }
            }
            None
        }
        _ => None,
    }
}

fn distance_to_old_face(
    k: &Kernel,
    face: &ChamferOldFace,
    pt: Point3,
    guess_uv: &mut Option<Point2>,
) -> Result<Option<f64>, BrepError> {
    if let Some((p0, n)) = face.plane {
        let d = (pt - p0).dot(n).abs();
        return Ok(d.is_finite().then_some(d));
    }
    let opts = DropPointOptions { guess_uv: *guess_uv, ..Default::default() };
    if let Ok(d) = face.surface.drop_point::<NoObject>(k, pt, &face.uv_domain, &opts) {
        if d.success && d.gap.is_finite() && d.gap < 1e-4 {
            *guess_uv = Some(d.result_uv);
            return Ok(Some(d.gap));
        }
    }
    let d = face
        .surface
        .drop_point::<NoObject>(k, pt, &face.uv_domain, &DropPointOptions::default())?;
    if d.success && d.gap.is_finite() {
        *guess_uv = Some(d.result_uv);
        Ok(Some(d.gap))
    } else {
        Ok(None)
    }
}

fn old_face_outward_normal(
    k: &Kernel,
    face: &ChamferOldFace,
    uv: Point2,
) -> Result<Option<Vec3>, BrepError> {
    if let Some((_, n)) = face.plane {
        return Ok(Some(n));
    }
    let (_, du, dv) = face.surface.evaluate_1st_derivatives(k, uv, false, false)?;
    let n = du.cross(dv);
    let nl = n.length();
    if nl <= 1e-30 {
        return Ok(None);
    }
    let unit = n * (1.0 / nl);
    Ok(Some(if face.outward { unit } else { -unit }))
}

/// Snapshot all faces of `b` before `blend` and bind each `ChamferTarget`'s `f1_idx`/`f2_idx`.
pub(crate) fn snapshot_chamfer_faces(
    k: &Kernel,
    b: &mut Body,
    mut targets: Vec<ChamferTarget>,
) -> Result<ChamferSnapshot, BrepError> {
    let face_ids = brep::p1::faces(b, None)?;
    let mut faces = Vec::with_capacity(face_ids.len());
    let mut id_to_idx: HashMap<FaceId, usize> = HashMap::with_capacity(face_ids.len());
    for f in face_ids {
        let Some(surface) = b.face(f)?.surface.clone() else { continue };
        let uv_domain = b.face(f)?.uv_domain;
        let outward = material_use(b, f)?.1;
        let plane = if matches!(surface.kind(), SurfaceKind::Plane(_)) {
            let (p0, du, dv) =
                surface.evaluate_1st_derivatives(k, uv_domain.mid(), false, false)?;
            let n = du.cross(dv);
            let nl = n.length();
            if nl > 1e-30 {
                let unit = n * (1.0 / nl);
                Some((p0, if outward { unit } else { -unit }))
            } else {
                None
            }
        } else {
            None
        };
        let p_int = match face_internal_point(k, b, f) {
            Ok(p) => p,
            Err(_) => surface.evaluate_point(k, uv_domain.mid())?,
        };
        let bb = face_bounding_box(k, b, f, false)?;
        let (lo, hi) = (bb.min(), bb.max());
        let idx = faces.len();
        faces.push(ChamferOldFace {
            surface,
            uv_domain,
            outward,
            plane,
            p_int,
            bbox_min: [lo.x, lo.y, lo.z],
            bbox_max: [hi.x, hi.y, hi.z],
        });
        id_to_idx.insert(f, idx);
    }
    for t in &mut targets {
        let (Some(&i1), Some(&i2)) = (id_to_idx.get(&t.f1_id), id_to_idx.get(&t.f2_id)) else {
            return Err(BrepError::Kernel(crate::ops::CHAMFER_UNTARGETED_REFUSAL.into()));
        };
        t.f1_idx = i1;
        t.f2_idx = i2;
    }
    Ok(ChamferSnapshot { faces, targets })
}

fn face_sample_and_normal(
    k: &Kernel,
    b: &mut Body,
    f: FaceId,
) -> Result<Option<(Point3, Vec3)>, BrepError> {
    let Some(surface) = b.face(f)?.surface.clone() else { return Ok(None) };
    let uv_domain = b.face(f)?.uv_domain;
    let p_int = match face_internal_point(k, b, f) {
        Ok(p) => p,
        Err(_) => surface.evaluate_point(k, uv_domain.mid())?,
    };
    let uv = if matches!(surface.kind(), SurfaceKind::Plane(_)) {
        uv_domain.mid()
    } else if let Ok(d) =
        surface.drop_point::<NoObject>(k, p_int, &uv_domain, &DropPointOptions::default())
    {
        if d.success { d.result_uv } else { uv_domain.mid() }
    } else {
        uv_domain.mid()
    };
    let n = oriented_normal(k, b, f, uv)?;
    let nl = n.length();
    if nl <= 1e-30 {
        return Ok(None);
    }
    Ok(Some((p_int, n * (1.0 / nl))))
}

fn point_in_box(p: Point3, lo: [f64; 3], hi: [f64; 3], tol: f64) -> bool {
    p.x >= lo[0] - tol
        && p.x <= hi[0] + tol
        && p.y >= lo[1] - tol
        && p.y <= hi[1] + tol
        && p.z >= lo[2] - tol
        && p.z <= hi[2] + tol
}

fn matches_old_face(
    k: &Kernel,
    old: &ChamferOldFace,
    p_int: Point3,
    n_after: Vec3,
    after_min: [f64; 3],
    after_max: [f64; 3],
) -> Result<bool, BrepError> {
    const MATCH_DIST: f64 = 1e-5;
    const MATCH_COS: f64 = 0.99999; // ~0.25 degrees; survives blend unchanged (<1e-10), never matches a bevel

    if !point_in_box(p_int, old.bbox_min, old.bbox_max, MATCH_DIST)
        && !point_in_box(old.p_int, after_min, after_max, MATCH_DIST)
    {
        return Ok(false);
    }
    if let Some((p0, n_old)) = old.plane {
        return Ok((p_int - p0).dot(n_old).abs() <= MATCH_DIST && n_old.dot(n_after) >= MATCH_COS);
    }
    let mut drop_uv: Option<Point2> = None;
    if let Ok(d) = old
        .surface
        .drop_point::<NoObject>(k, p_int, &old.uv_domain, &DropPointOptions::default())
    {
        if d.success && d.gap <= MATCH_DIST {
            drop_uv = Some(d.result_uv);
        }
    }
    if drop_uv.is_none() {
        if let Ok(nat) = old.surface.natural_uv_domain_with_nurb(k) {
            if let Ok(d) =
                old.surface.drop_point::<NoObject>(k, p_int, &nat, &DropPointOptions::default())
            {
                if d.success && d.gap <= MATCH_DIST {
                    drop_uv = Some(d.result_uv);
                }
            }
        }
    }
    let Some(uv) = drop_uv else { return Ok(false) };
    let Some(n_old) = old_face_outward_normal(k, old, uv)? else { return Ok(false) };
    Ok(n_old.dot(n_after) >= MATCH_COS)
}

/// Combine two optional `RailStats`, refusing to merge any non-finite value into a
/// measurement (decision N-511 (d3)). Returns `(combined_finite, saw_nonfinite)`.
fn merge_finite_stats(acc: Option<RailStats>, next: Option<RailStats>) -> (Option<RailStats>, bool) {
    let mut saw_nonfinite = false;
    let clean = |s: Option<RailStats>, flag: &mut bool| -> Option<RailStats> {
        let s = s?;
        if s.min_d.is_finite() && s.max_d.is_finite() && s.max_mid_gap.is_finite() {
            Some(s)
        } else {
            *flag = true;
            None
        }
    };
    let a = clean(acc, &mut saw_nonfinite);
    let b = clean(next, &mut saw_nonfinite);
    let combined = match (a, b) {
        (Some(a), Some(b)) => Some(RailStats {
            min_d: a.min_d.min(b.min_d),
            max_d: a.max_d.max(b.max_d),
            max_mid_gap: a.max_mid_gap.max(b.max_mid_gap),
        }),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    };
    (combined, saw_nonfinite)
}

pub(crate) fn merge_rail_measure(acc: RailMeasure, next: RailMeasure) -> RailMeasure {
    let (stats, saw_nonfinite) = merge_finite_stats(acc.stats, next.stats);
    RailMeasure {
        stats,
        has_unmeasured: acc.has_unmeasured || next.has_unmeasured || saw_nonfinite,
    }
}

/// Measure one sample point `p` against `target` and `old_face`, updating `out`.
/// Returns `Ok(true)` when positive curved-face evidence (`gap > gap_stop_tol`) is found.
pub(crate) fn measure_sample_point(
    k: &Kernel,
    p: Point3,
    target: &ChamferTarget,
    old_face: &ChamferOldFace,
    size: f64,
    gap_stop_tol: f64,
    prev_t: &mut Option<f64>,
    prev_uv: &mut Option<Point2>,
    out: &mut RailMeasure,
) -> Result<bool, BrepError> {
    let Some((tq, q_bounded, d_bounded)) =
        drop_point_on_curve(k, &target.curve, &target.interval, p, *prev_t, size)?
    else {
        out.has_unmeasured = true;
        return Ok(false);
    };
    *prev_t = Some(tq);

    let orig_span = (target.interval.max() - target.interval.min()).abs().max(1.0);
    let end_eps = 1e-7 * orig_span;
    let at_min = (tq - target.interval.min()).abs() <= end_eps;
    let at_max = (tq - target.interval.max()).abs() <= end_eps;
    let (q_use, d_use) = if at_min || at_max {
        if let Some((qe, de)) = closest_on_extended_carrier(&target.curve, p) {
            (qe, de)
        } else {
            let tan = target
                .curve
                .evaluate(k, tq, 1, false, true)
                .ok()
                .and_then(|e| e.get(1).copied());
            let Some(tan) = tan else {
                out.has_unmeasured = true;
                return Ok(false);
            };
            let tl = tan.length();
            if tl <= 1e-30 {
                out.has_unmeasured = true;
                return Ok(false);
            }
            let u_tan = tan * (1.0 / tl);
            let proj = (p - q_bounded).dot(u_tan);
            let overhang_tol = 1e-6 * size.max(1.0);
            if (at_min && proj < -overhang_tol) || (at_max && proj > overhang_tol) {
                // Rail overhangs past an end whose carrier the measure does not know (N-511 (d3)).
                out.has_unmeasured = true;
                return Ok(false);
            }
            (q_bounded, d_bounded)
        }
    } else {
        (q_bounded, d_bounded)
    };

    if !d_use.is_finite() {
        out.has_unmeasured = true;
        return Ok(false);
    }

    let mid = Point3::new(
        0.5 * (p.x + q_use.x),
        0.5 * (p.y + q_use.y),
        0.5 * (p.z + q_use.z),
    );
    let Some(gap) = distance_to_old_face(k, old_face, mid, prev_uv)? else {
        out.has_unmeasured = true;
        let st = RailStats { min_d: d_use, max_d: d_use, max_mid_gap: 0.0 };
        let (merged, nonfinite) = merge_finite_stats(out.stats.take(), Some(st));
        out.stats = merged;
        if nonfinite {
            out.has_unmeasured = true;
        }
        return Ok(false);
    };

    let st = RailStats { min_d: d_use, max_d: d_use, max_mid_gap: gap };
    let (merged, nonfinite) = merge_finite_stats(out.stats.take(), Some(st));
    out.stats = merged;
    if nonfinite {
        out.has_unmeasured = true;
    }
    Ok(gap > gap_stop_tol)
}

/// Measure a rail that has shrunk to a single vertex `p` against `target` and `old_face`
/// (decision N-511 (d1)).
fn measure_vertex_rail(
    k: &Kernel,
    p: Point3,
    target: &ChamferTarget,
    old_face: &ChamferOldFace,
    size: f64,
    gap_stop_tol: f64,
) -> Result<RailMeasure, BrepError> {
    let mut out = RailMeasure::default();
    let mut prev_t = None;
    let mut prev_uv = None;
    if let CurveKind::Ellipse(e) = target.curve.kind() {
        let c = e.canonical();
        if (c.radius_x - c.radius_y).abs() <= 1e-12 * c.radius_x.max(1.0) {
            let rel = p - c.position.origin();
            let ux = rel.dot(c.position.x_axis());
            let uy = rel.dot(c.position.y_axis());
            if ux.hypot(uy) <= 1e-9 * c.radius_x.max(1.0) {
                let q_mid = target.curve.evaluate_point(k, target.interval.mid())?;
                let d_mid = (p - q_mid).length();
                if d_mid.is_finite() {
                    let mid = Point3::new(
                        0.5 * (p.x + q_mid.x),
                        0.5 * (p.y + q_mid.y),
                        0.5 * (p.z + q_mid.z),
                    );
                    if let Some(gap) = distance_to_old_face(k, old_face, mid, &mut prev_uv)? {
                        out.stats = Some(RailStats { min_d: d_mid, max_d: d_mid, max_mid_gap: gap });
                    } else {
                        out.has_unmeasured = true;
                        out.stats = Some(RailStats { min_d: d_mid, max_d: d_mid, max_mid_gap: 0.0 });
                    }
                    return Ok(out);
                }
            }
        }
    }
    let _ = measure_sample_point(
        k,
        p,
        target,
        old_face,
        size,
        gap_stop_tol,
        &mut prev_t,
        &mut prev_uv,
        &mut out,
    )?;
    Ok(out)
}

fn measure_one_rail(
    k: &Kernel,
    b: &Body,
    rail_edge: EdgeId,
    target: &ChamferTarget,
    old_face: &ChamferOldFace,
    size: f64,
    gap_stop_tol: f64,
) -> Result<RailMeasure, BrepError> {
    const PER_SPAN: usize = 33;
    let rail_ivl = b.edge(rail_edge)?.interval;
    let Some(rail_curve) = edge::curve(b, rail_edge)?.cloned() else {
        return Ok(RailMeasure { stats: None, has_unmeasured: true });
    };

    let mut breaks = curve_breaks(k, &rail_curve, rail_ivl).unwrap_or_default();
    sort_dedup_breaks(&mut breaks, rail_ivl.min(), rail_ivl.max());

    let steps = PER_SPAN - 1;
    let mut ts = Vec::with_capacity(breaks.len() * steps + target.knots.len() + 2);
    for (idx, span) in breaks.windows(2).enumerate() {
        let (a, b_end) = (span[0], span[1]);
        let start_j = usize::from(idx > 0);
        for j in start_j..=steps {
            ts.push(a + (b_end - a) * (j as f64 / steps as f64));
        }
    }
    // Also bring the old edge's interior knots onto the rail curve.
    for &tk in &target.knots {
        let qk = target.curve.evaluate_point(k, tk)?;
        if let Ok(d) = rail_curve.drop_point(
            k,
            &rail_ivl,
            qk,
            None,
            1e-9,
            None,
            SolverOperation::Minimize,
        ) {
            if d.success && d.parameter >= rail_ivl.min() && d.parameter <= rail_ivl.max() {
                ts.push(d.parameter);
            }
        }
    }
    ts.sort_by(f64::total_cmp);

    let mut out = RailMeasure::default();
    let mut prev_t: Option<f64> = None;
    let mut prev_uv: Option<Point2> = None;

    for &t in &ts {
        let p = rail_curve.evaluate_point(k, t)?;
        if measure_sample_point(
            k,
            p,
            target,
            old_face,
            size,
            gap_stop_tol,
            &mut prev_t,
            &mut prev_uv,
            &mut out,
        )? {
            break;
        }
    }

    Ok(out)
}

/// Measure one merged rail edge spanning multiple smooth targets that `blend` combined into
/// one bevel face (decision N-511 (d2)). Each target's ends are added as breaks so every
/// piece gets 33 samples, and each sample is measured against its nearest target.
fn measure_merged_rail(
    k: &Kernel,
    b: &Body,
    rail_edge: EdgeId,
    matching: &[(usize, bool)],
    snap: &ChamferSnapshot,
    size: f64,
    gap_stop_tol: f64,
    results: &mut [TargetRailStats],
) -> Result<(), BrepError> {
    const PER_SPAN: usize = 33;
    let rail_ivl = b.edge(rail_edge)?.interval;
    let Some(rail_curve) = edge::curve(b, rail_edge)?.cloned() else {
        for &(ti, is_r1) in matching {
            let slot = if is_r1 { &mut results[ti].rail1 } else { &mut results[ti].rail2 };
            slot.has_unmeasured = true;
        }
        return Ok(());
    };

    let mut breaks = curve_breaks(k, &rail_curve, rail_ivl).unwrap_or_default();
    // Drop each target's endpoints onto the rail curve as span breaks so even a short
    // segment in a merged bevel receives full 33-point sampling.
    for &(ti, _) in matching {
        let t = &snap.targets[ti];
        for end_pt in [t.p_start, t.p_end] {
            if let Ok(d) = rail_curve.drop_point(
                k,
                &rail_ivl,
                end_pt,
                None,
                1e-9,
                None,
                SolverOperation::Minimize,
            ) {
                if d.success && d.parameter > rail_ivl.min() && d.parameter < rail_ivl.max() {
                    breaks.push(d.parameter);
                }
            }
        }
    }
    sort_dedup_breaks(&mut breaks, rail_ivl.min(), rail_ivl.max());

    let steps = PER_SPAN - 1;
    let mut ts = Vec::with_capacity(breaks.len() * steps + 8);
    for (idx, span) in breaks.windows(2).enumerate() {
        let (a, b_end) = (span[0], span[1]);
        let start_j = usize::from(idx > 0);
        for j in start_j..=steps {
            ts.push(a + (b_end - a) * (j as f64 / steps as f64));
        }
    }
    for &(ti, _) in matching {
        let t = &snap.targets[ti];
        for &tk in &t.knots {
            let qk = t.curve.evaluate_point(k, tk)?;
            if let Ok(d) = rail_curve.drop_point(
                k,
                &rail_ivl,
                qk,
                None,
                1e-9,
                None,
                SolverOperation::Minimize,
            ) {
                if d.success && d.parameter >= rail_ivl.min() && d.parameter <= rail_ivl.max() {
                    ts.push(d.parameter);
                }
            }
        }
    }
    ts.sort_by(f64::total_cmp);

    let mut per_target: Vec<RailMeasure> = vec![RailMeasure::default(); matching.len()];
    let mut prev_ts: Vec<Option<f64>> = vec![None; matching.len()];
    let mut prev_uvs: Vec<Option<Point2>> = vec![None; matching.len()];

    for &t in &ts {
        let p = rail_curve.evaluate_point(k, t)?;
        let mut best_mi: Option<(usize, f64)> = None;
        for (mi, &(ti, _)) in matching.iter().enumerate() {
            let target = &snap.targets[ti];
            if let Some((_, _, d)) =
                drop_point_on_curve(k, &target.curve, &target.interval, p, prev_ts[mi], size)?
            {
                if best_mi.is_none_or(|(_, best_d)| d < best_d) {
                    best_mi = Some((mi, d));
                }
            }
        }
        let Some((mi, _)) = best_mi else {
            for m in &mut per_target {
                m.has_unmeasured = true;
            }
            continue;
        };
        let (ti, is_r1) = matching[mi];
        let target = &snap.targets[ti];
        let old_face = &snap.faces[if is_r1 { target.f1_idx } else { target.f2_idx }];
        if measure_sample_point(
            k,
            p,
            target,
            old_face,
            size,
            gap_stop_tol,
            &mut prev_ts[mi],
            &mut prev_uvs[mi],
            &mut per_target[mi],
        )? {
            break;
        }
    }

    for (&(ti, is_r1), meas) in matching.iter().zip(per_target) {
        if meas.stats.is_some() || meas.has_unmeasured {
            let slot = if is_r1 { &mut results[ti].rail1 } else { &mut results[ti].rail2 };
            *slot = merge_rail_measure(std::mem::take(slot), meas);
        }
    }
    Ok(())
}

/// Partition candidate target indices into smooth-vertex connected components (decision N-511 (d2)).
fn smooth_target_components(cands: &[usize], targets: &[ChamferTarget]) -> Vec<Vec<usize>> {
    let mut visited = vec![false; cands.len()];
    let mut comps = Vec::new();
    for start in 0..cands.len() {
        if visited[start] {
            continue;
        }
        visited[start] = true;
        let mut comp = vec![cands[start]];
        let mut stack = vec![start];
        while let Some(i) = stack.pop() {
            let ti = cands[i];
            for j in 0..cands.len() {
                if !visited[j] && targets[ti].shares_smooth_vertex(&targets[cands[j]]) {
                    visited[j] = true;
                    comp.push(cands[j]);
                    stack.push(j);
                }
            }
        }
        comps.push(comp);
    }
    comps
}

/// Score a target component against a new face's adjacent rail edges (lower is closer).
fn score_component_for_edges(
    k: &Kernel,
    b: &Body,
    comp: &[usize],
    adj: &[(EdgeId, FaceId)],
    matched_old: &HashMap<FaceId, Vec<usize>>,
    targets: &[ChamferTarget],
    size: f64,
) -> Result<f64, BrepError> {
    let mut sum_d = 0.0;
    let mut cnt = 0usize;
    for &(re, rf) in adj {
        let Some(ms) = matched_old.get(&rf) else { continue };
        let relevant: Vec<usize> = comp
            .iter()
            .copied()
            .filter(|&ti| ms.contains(&targets[ti].f1_idx) || ms.contains(&targets[ti].f2_idx))
            .collect();
        if relevant.is_empty() {
            continue;
        }
        if let Some(rc) = edge::curve(b, re)? {
            let mid_p = rc.evaluate_point(k, b.edge(re)?.interval.mid())?;
            let mut min_d = f64::INFINITY;
            for ti in relevant {
                let t = &targets[ti];
                if let Ok(Some((_, _, d))) =
                    drop_point_on_curve(k, &t.curve, &t.interval, mid_p, None, size)
                {
                    if d < min_d {
                        min_d = d;
                    }
                }
            }
            if min_d.is_finite() {
                sum_d += min_d;
                cnt += 1;
            }
        }
    }
    Ok(if cnt > 0 { sum_d / cnt as f64 } else { f64::INFINITY })
}

/// Measure both built rails of every chamfered edge against its pre-chamfer edge and faces
/// (decisions N-477 (a), N-511 (d1)-(d3)).
pub(crate) fn measure_chamfer_rails(
    k: &Kernel,
    b: &mut Body,
    snap: &ChamferSnapshot,
    size: f64,
    gap_stop_tol: f64,
) -> Result<(Vec<TargetRailStats>, HashSet<usize>), BrepError> {
    let mut results: Vec<TargetRailStats> = vec![TargetRailStats::default(); snap.targets.len()];

    // Classify every post-blend face geometrically against the pre-blend faces.
    let after_faces = brep::p1::faces(b, None)?;
    let mut matched_old: HashMap<FaceId, Vec<usize>> = HashMap::with_capacity(after_faces.len());
    let mut surviving_old: HashSet<usize> = HashSet::new();
    for f in after_faces {
        let mut hits = Vec::new();
        if let Some((p_int, n_after)) = face_sample_and_normal(k, b, f)? {
            let bb = face_bounding_box(k, b, f, false)?;
            let (lo, hi) = (bb.min(), bb.max());
            let after_min = [lo.x, lo.y, lo.z];
            let after_max = [hi.x, hi.y, hi.z];
            for (idx, old) in snap.faces.iter().enumerate() {
                if matches_old_face(k, old, p_int, n_after, after_min, after_max)? {
                    hits.push(idx);
                    surviving_old.insert(idx);
                }
            }
        }
        matched_old.insert(f, hits);
    }
    let is_new = |f: FaceId| matched_old.get(&f).is_some_and(Vec::is_empty);

    // Map every new face to its edges shared with surviving pre-blend faces, and record
    // per-face vertices so Pass 2 can find rails that shrunk to a vertex (N-511 (d1)).
    let mut new_face_edges: HashMap<FaceId, Vec<(EdgeId, FaceId)>> = HashMap::new();
    let mut face_vertices: HashMap<FaceId, HashSet<VertexId>> = HashMap::new();
    for e in brep::p1::edges(b, None)? {
        let (v0, v1) = edge::start_end_vertices(b, e)?;
        let uses = edge_material_faces(b, e)?;
        for &(_, f) in &uses {
            let entry = face_vertices.entry(f).or_default();
            if let Some(v) = v0 {
                entry.insert(v);
            }
            if let Some(v) = v1 {
                entry.insert(v);
            }
        }
        if uses.len() != 2 {
            continue;
        }
        let (fa, fb) = (uses[0].1, uses[1].1);
        match (is_new(fa), is_new(fb)) {
            (true, false) => new_face_edges.entry(fa).or_default().push((e, fb)),
            (false, true) => new_face_edges.entry(fb).or_default().push((e, fa)),
            _ => {}
        }
    }

    let mut vertex_old_faces: HashMap<VertexId, HashSet<usize>> = HashMap::new();
    for (&rf, ms) in &matched_old {
        if ms.is_empty() {
            continue;
        }
        if let Some(vs) = face_vertices.get(&rf) {
            for &v in vs {
                vertex_old_faces.entry(v).or_default().extend(ms.iter().copied());
            }
        }
    }

    // Helper: measure all rail edges of `adj` belonging to `comp`.
    let measure_comp_edges = |comp: &[usize],
                              adj: &[(EdgeId, FaceId)],
                              results: &mut [TargetRailStats]|
     -> Result<(), BrepError> {
        for &(re, rf) in adj {
            let Some(ms) = matched_old.get(&rf) else { continue };
            let mut matching: Vec<(usize, bool)> = Vec::new();
            for &ti in comp {
                let t = &snap.targets[ti];
                if ms.contains(&t.f1_idx) {
                    matching.push((ti, true));
                } else if ms.contains(&t.f2_idx) {
                    matching.push((ti, false));
                }
            }
            if matching.len() == 1 {
                let (ti, is_r1) = matching[0];
                let t = &snap.targets[ti];
                let old_face = &snap.faces[if is_r1 { t.f1_idx } else { t.f2_idx }];
                let st = measure_one_rail(k, b, re, t, old_face, size, gap_stop_tol)?;
                let slot = if is_r1 { &mut results[ti].rail1 } else { &mut results[ti].rail2 };
                *slot = merge_rail_measure(std::mem::take(slot), st);
            } else if matching.len() > 1 {
                measure_merged_rail(k, b, re, &matching, snap, size, gap_stop_tol, results)?;
            }
        }
        Ok(())
    };

    let mut claimed_new: HashSet<FaceId> = HashSet::new();

    // Pass 1: new faces that bound both of a target's surviving pre-blend faces via edges.
    // Smoothly connected targets merged into one bevel face are measured together (N-511 (d2)).
    for (&nf, adj) in &new_face_edges {
        let mut edge_old_set: HashSet<usize> = HashSet::new();
        for &(_, rf) in adj {
            if let Some(ms) = matched_old.get(&rf) {
                edge_old_set.extend(ms.iter().copied());
            }
        }
        let cands: Vec<usize> = snap
            .targets
            .iter()
            .enumerate()
            .filter(|(_, t)| edge_old_set.contains(&t.f1_idx) && edge_old_set.contains(&t.f2_idx))
            .map(|(ti, _)| ti)
            .collect();
        if cands.is_empty() {
            continue;
        }
        let comps = smooth_target_components(&cands, &snap.targets);
        let mut best_comp: Option<(usize, f64)> = None;
        for (ci, comp) in comps.iter().enumerate() {
            let score =
                score_component_for_edges(k, b, comp, adj, &matched_old, &snap.targets, size)?;
            if best_comp.is_none_or(|(_, best)| score < best) {
                best_comp = Some((ci, score));
            }
        }
        let Some((ci, _)) = best_comp else { continue };
        claimed_new.insert(nf);
        measure_comp_edges(&comps[ci], adj, &mut results)?;
    }

    // Pass 2: unclaimed new faces where one rail is an edge and the other rail shrunk to a
    // vertex shared with the target's other surviving pre-blend face (decision N-511 (d1)).
    for (&nf, adj) in &new_face_edges {
        if claimed_new.contains(&nf) {
            continue;
        }
        let mut edge_old_set: HashSet<usize> = HashSet::new();
        let mut edge_old_verts: HashMap<usize, HashSet<VertexId>> = HashMap::new();
        for &(re, rf) in adj {
            let (v0, v1) = edge::start_end_vertices(b, re)?;
            if let Some(ms) = matched_old.get(&rf) {
                for &idx in ms {
                    edge_old_set.insert(idx);
                    let vs = edge_old_verts.entry(idx).or_default();
                    if let Some(v) = v0 {
                        vs.insert(v);
                    }
                    if let Some(v) = v1 {
                        vs.insert(v);
                    }
                }
            }
        }
        let mut vert_only_old: HashMap<usize, Vec<VertexId>> = HashMap::new();
        if let Some(nf_vs) = face_vertices.get(&nf) {
            for &v in nf_vs {
                if let Some(olds) = vertex_old_faces.get(&v) {
                    for &old_idx in olds {
                        if !edge_old_set.contains(&old_idx) {
                            vert_only_old.entry(old_idx).or_default().push(v);
                        }
                    }
                }
            }
        }
        let shrunk_verts_for = |edge_side: usize, vert_side: usize| -> Vec<VertexId> {
            let Some(vs) = vert_only_old.get(&vert_side) else { return Vec::new() };
            let excl = edge_old_verts.get(&edge_side);
            vs.iter()
                .copied()
                .filter(|v| excl.is_none_or(|s| !s.contains(v)))
                .collect()
        };
        let cands: Vec<usize> = snap
            .targets
            .iter()
            .enumerate()
            .filter(|&(ti, t)| {
                if results[ti].is_fully_measured() {
                    return false;
                }
                (edge_old_set.contains(&t.f1_idx) && !shrunk_verts_for(t.f1_idx, t.f2_idx).is_empty())
                    || (edge_old_set.contains(&t.f2_idx)
                        && !shrunk_verts_for(t.f2_idx, t.f1_idx).is_empty())
            })
            .map(|(ti, _)| ti)
            .collect();
        if cands.is_empty() {
            continue;
        }
        let comps = smooth_target_components(&cands, &snap.targets);
        let mut best_comp: Option<(usize, f64)> = None;
        for (ci, comp) in comps.iter().enumerate() {
            let score =
                score_component_for_edges(k, b, comp, adj, &matched_old, &snap.targets, size)?;
            if best_comp.is_none_or(|(_, best)| score < best) {
                best_comp = Some((ci, score));
            }
        }
        let Some((ci, _)) = best_comp else { continue };
        claimed_new.insert(nf);
        measure_comp_edges(&comps[ci], adj, &mut results)?;
        for &ti in &comps[ci] {
            let t = &snap.targets[ti];
            if edge_old_set.contains(&t.f1_idx) {
                for v in shrunk_verts_for(t.f1_idx, t.f2_idx) {
                    let p = b.vertex(v)?.point;
                    let st = measure_vertex_rail(k, p, t, &snap.faces[t.f2_idx], size, gap_stop_tol)?;
                    results[ti].rail2 =
                        merge_rail_measure(std::mem::take(&mut results[ti].rail2), st);
                }
            }
            if edge_old_set.contains(&t.f2_idx) {
                for v in shrunk_verts_for(t.f2_idx, t.f1_idx) {
                    let p = b.vertex(v)?.point;
                    let st = measure_vertex_rail(k, p, t, &snap.faces[t.f1_idx], size, gap_stop_tol)?;
                    results[ti].rail1 =
                        merge_rail_measure(std::mem::take(&mut results[ti].rail1), st);
                }
            }
        }
    }

    // Pass 3: unclaimed new faces for targets whose other pre-blend face was completely
    // consumed (0 surviving faces match it). Measure the surviving rail so positive evidence
    // on a curved or off-Size surviving face still refuses, while the consumed side remains
    // unmeasured without refusing (decision N-511 (d3)).
    for (&nf, adj) in &new_face_edges {
        if claimed_new.contains(&nf) {
            continue;
        }
        let mut edge_old_set: HashSet<usize> = HashSet::new();
        for &(_, rf) in adj {
            if let Some(ms) = matched_old.get(&rf) {
                edge_old_set.extend(ms.iter().copied());
            }
        }
        let cands: Vec<usize> = snap
            .targets
            .iter()
            .enumerate()
            .filter(|&(ti, t)| {
                if results[ti].is_fully_measured() {
                    return false;
                }
                (edge_old_set.contains(&t.f1_idx) && !surviving_old.contains(&t.f2_idx))
                    || (edge_old_set.contains(&t.f2_idx) && !surviving_old.contains(&t.f1_idx))
            })
            .map(|(ti, _)| ti)
            .collect();
        if cands.is_empty() {
            continue;
        }
        let comps = smooth_target_components(&cands, &snap.targets);
        let mut best_comp: Option<(usize, f64)> = None;
        for (ci, comp) in comps.iter().enumerate() {
            let score =
                score_component_for_edges(k, b, comp, adj, &matched_old, &snap.targets, size)?;
            if best_comp.is_none_or(|(_, best)| score < best) {
                best_comp = Some((ci, score));
            }
        }
        let Some((ci, _)) = best_comp else { continue };
        claimed_new.insert(nf);
        measure_comp_edges(&comps[ci], adj, &mut results)?;
    }

    Ok((results, surviving_old))
}

/// A face's surface kind, and its outward normal when it is flat.
pub fn face_kind(k: &Kernel, b: &mut Body, f: FaceId) -> Result<(&'static str, Option<[f64; 3]>), BrepError> {
    let surface = b.face(f)?.surface.as_ref().ok_or_else(|| BrepError::Kernel("a face without a surface".into()))?;
    let kind = match surface.kind() {
        SurfaceKind::Plane(_) => "plane",
        SurfaceKind::Cone(_) => "cone",
        SurfaceKind::Sphere(_) => "sphere",
        SurfaceKind::Torus(_) => "torus",
        SurfaceKind::SurfOfRevolution(_) => "revolution",
        SurfaceKind::SurfOfExtrusion(_) => "extrusion",
        SurfaceKind::OffsetSurface(_) => "offset",
        _ => "nurbs",
    };
    if kind != "plane" && !surface.is_planar(k, 1e-9).is_ok_and(|plane| plane.is_planar) {
        return Ok((kind, None));
    }
    let domain = b.face(f)?.uv_domain;
    let n = oriented_normal(k, b, f, domain.mid())?;
    let l = n.length().max(1e-30);
    Ok(("plane", Some([n.x / l, n.y / l, n.z / l])))
}
