//! Translate an entire recipe before publishing any geometry to a caller.
mod acceptance;
mod finish_width;
mod cylinder_ends;
mod chains;
mod pattern_axes;
mod drill;
mod names;
mod parallel;
mod recipe;
mod rib_contact;
mod round;
pub mod step;
pub mod import;
pub mod integral;

pub(crate) use recipe::supported_length;
pub(crate) const DISPLAY_CHORD: f64 = recipe::CHORD;

const MAX_DEPTH: usize = 64;

use crate::mesh_engine::check_cancelled;
use crate::{approximation::Approximation, BuildError, FaceInfo, Mesh, Solid};
use graph::BrepEngine;
use makepad_csg_graph as graph;
use std::collections::HashMap;
use std::sync::Arc;

pub(crate) fn enabled() -> bool {
    std::env::var_os("SOLID_ENGINE").as_deref() != Some(std::ffi::OsStr::new("mesh"))
}

/// Where one exact build's CPU goes, phase by phase, under `SOLID_ENGINE_TRACE`: this
/// thread's own time and the kernel worker's stages (`makepad_csg_brep_model::cost`).
struct PhaseTrace {
    name: String,
    last: u64,
    lines: String,
}

impl PhaseTrace {
    fn new(solid: &Solid) -> Option<Self> {
        use makepad_csg_brep_model::cost;
        if std::env::var_os("SOLID_ENGINE_TRACE").is_none() { return None; }
        cost::enable(true);
        let _ = cost::take();
        let name = match solid { Solid::Tagged { tag, .. } => tag.label.clone(), _ => "untagged".into() };
        Some(Self { name, last: cost::thread_cpu(), lines: String::new() })
    }

    fn mark(trace: &mut Option<Self>, phase: &str) {
        if let Some(t) = trace { t.phase(phase); }
    }

    fn phase(&mut self, phase: &str) {
        use makepad_csg_brep_model::cost;
        let now = cost::thread_cpu();
        let totals = cost::take();
        self.lines += &format!(" phase {phase}: engine_cpu_ms={:.1}\n{}", (now - self.last) as f64 / 1e6, cost::report(&totals));
        self.last = cost::thread_cpu();
    }
}

impl Drop for PhaseTrace {
    fn drop(&mut self) {
        self.phase("rest");
        eprint!("[solid-exact] {}\n{}", self.name, self.lines);
    }
}

/// Exact bodies already built and accepted by the engines of this process, newest last, so
/// that a command's worker finds the stock that the display worker keeps instead of
/// building it again (N-088). The key is the recipe itself: lowering a recipe can already
/// cost kernel work (a drill's entries are found on its uncut stock). A body is held here
/// only while someone else holds it (the window, or an engine's own cache).
pub(crate) mod kept {
    use super::{Arc, Mesh, Solid};
    use std::sync::{Mutex, Weak};
    const KEEP: usize = 64;
    static KEPT: Mutex<Vec<(Solid, Weak<Mesh>)>> = Mutex::new(Vec::new());

    /// A placement that moves nothing is lowered to nothing: the body is the same.
    fn core(mut solid: &Solid) -> &Solid {
        while let Solid::Placed { solid: inner, position: [0., 0., 0.], rotation: [0., 0., 0.] } = solid { solid = inner; }
        solid
    }

    pub(crate) fn find(solid: &Solid) -> Option<Arc<Mesh>> {
        let solid = core(solid);
        let kept = KEPT.lock().unwrap_or_else(|p| p.into_inner());
        kept.iter().rev().find(|(s, _)| s == solid).and_then(|(_, mesh)| mesh.upgrade())
    }

    pub(super) fn keep(solid: &Solid, mesh: &Arc<Mesh>) {
        let solid = core(solid);
        let mut kept = KEPT.lock().unwrap_or_else(|p| p.into_inner());
        kept.retain(|(s, mesh)| mesh.strong_count() > 0 && s != solid);
        if kept.len() >= KEEP { kept.remove(0); }
        kept.push((solid.clone(), Arc::downgrade(mesh)));
    }
}

#[derive(Default)]
pub(crate) struct Exact {
    /// A command's engine takes the bodies other engines have built (see `kept`).
    pub(crate) reuse_kept: bool,
    pub(crate) exchange_steps: Option<Vec<graph::BrepStep>>,
    worker: makepad_csg_brep_model::engine::Engine,
    meshes: HashMap<(graph::Key, Vec<crate::NodeTag>, Option<crate::BuiltHoleRow>, Option<(crate::BoolMode,usize)>), (Arc<Mesh>, u64)>,
}

impl From<makepad_csg_brep_model::engine::Diagnostic> for BuildError {
    fn from(error: makepad_csg_brep_model::engine::Diagnostic) -> Self {
        use makepad_csg_brep_model::guard::DiagnosticKind::*;
        let reason = match error.kind {
            Cancelled => return Self::cancelled(),
            General if error.lost.is_some() => return Self::missing_pick(error.message),
            General => return Self::new(error.message),
            TimedOut => Approximation::TimedOut,
            TriangleBudget => Approximation::TriangleBudget,
            Triangles => Approximation::Triangles,
            Volume => Approximation::Volume,
            Finish => Approximation::Finish,
            Shell => Approximation::Shell,
            ShellOffset(wall) => Approximation::Explained(format!("the exact kernel could not offset the shell walls inward by {wall}").into()),
            ShellDetail(reason) => Approximation::Explained(reason.into()),
        };
        Self::refused(error.message, reason)
    }
}

impl Exact {
    pub(crate) fn timed_out(&self) -> bool {
        self.worker.timed_out()
    }

    #[cfg(test)]
    pub(crate) fn worker(&self) -> &makepad_csg_brep_model::engine::Engine {
        &self.worker
    }

    pub(crate) fn retire(&self) -> Arc<std::sync::atomic::AtomicBool> {
        self.worker.retire();
        self.worker.waiting_for_cpu()
    }

    pub(crate) fn retain(&mut self, oldest: u64) {
        self.meshes.retain(|_, (_, batch)| *batch >= oldest);
    }

    /// The kernel's own triangles of `solid`'s exact body, at the display chord, for a
    /// Chamfer the kernel refused to be built on in triangles (decision N-630): its edges
    /// are then the exact body's edges, so a pick on a curved edge resolves and a run of
    /// tangent edges is one chain, as the kernel would have run it. None when the kernel
    /// does not build this body, notes a fault in it, or its triangles do not close.
    #[cfg(test)]
    pub(crate) fn triangles(
        &mut self,
        solid: &Solid,
        stop: &dyn Fn() -> bool,
    ) -> Result<Option<Arc<makepad_csg_graph::TriMesh>>, BuildError> {
        Ok(self.triangles_moved(solid, stop)?.map(|(mesh, _)| mesh))
    }

    /// [`Exact::triangles`], with what the kernel's placements and mirrors of the body rounded
    /// where they put it, per unit of its area ([`moved_through`]): the triangle route that cuts
    /// a Chamfer on these triangles never lowers the body's own moves, so it counts them so
    /// (N-650, round 5 of `shellwalls1`).
    pub(crate) fn triangles_moved(
        &mut self,
        solid: &Solid,
        stop: &dyn Fn() -> bool,
    ) -> Result<Option<(Arc<makepad_csg_graph::TriMesh>, f64)>, BuildError> {
        // A primitive the display draws from its own surfaces (`round`) is not asked for.
        if round::Round::identify(solid).is_some() || round::RoundShell::identify(solid).is_some() {
            return Ok(None);
        }
        let worker = &self.worker;
        let mut graph = graph::Graph::new();
        let mut origins = names::Origins::default();
        let Ok(root) = recipe::lower(&mut graph, worker, solid, stop, 0, &mut origins) else { return Ok(None) };
        let steps = graph::eval::brep_steps(&graph, root);
        let mesh = match worker.mesh_diagnostic(steps.clone(), recipe::CHORD, Some(stop)) {
            Ok(mesh) => mesh,
            Err(e) if matches!(e.kind, makepad_csg_brep_model::guard::DiagnosticKind::Cancelled) => return Err(BuildError::cancelled()),
            Err(_) => return Ok(None),
        };
        check_cancelled(stop)?;
        if steps.iter().any(|s| worker.note(s.key).is_some()) {
            return Ok(None);
        }
        // Every triangle an ordinary surface: the triangle route reads tags as its own marks
        // (a Fillet's round faces, a Shell's cavity), never as the kernel's face numbers.
        let mut mesh = mesh.as_ref().clone();
        mesh.tags = vec![0; mesh.triangles.len()];
        if !crate::shell::closed(&mesh) {
            return Ok(None);
        }
        let bounds = mesh.bounding_box();
        let moved = moved_through(&steps, [[bounds.min.x, bounds.min.y, bounds.min.z], [bounds.max.x, bounds.max.y, bounds.max.z]]);
        Ok(Some((Arc::new(mesh), moved)))
    }

    /// What a Chamfer of `size` picked at `edges` on `stock` finishes on the exact stock, for
    /// a Chamfer the kernel refused at Size (decision N-640): each picked edge's whole tangent
    /// run, as the exact build chains it. None when the kernel does not build the stock or a
    /// pick lies on no run of it.
    pub(crate) fn chamfer_run(
        &mut self,
        stock: &Solid,
        edges: &[crate::P3],
        size: f64,
        stop: &dyn Fn() -> bool,
    ) -> Result<Option<ChamferRun>, BuildError> {
        if edges.is_empty() || round::Round::identify(stock).is_some() || round::RoundShell::identify(stock).is_some() {
            return Ok(None);
        }
        let worker = &self.worker;
        let mut graph = graph::Graph::new();
        let mut origins = names::Origins::default();
        let source = match recipe::lower(&mut graph, worker, stock, stop, 0, &mut origins) {
            Ok(source) => source,
            Err(e) if matches!(e.kind, crate::BuildErrorKind::Cancelled) => return Err(e),
            Err(_) => return Ok(None),
        };
        match recipe::finish_plan(&graph, worker, stock, source, edges, size, stop) {
            Ok(plan) => Ok(Some(ChamferRun { plan, picked: edges.len() })),
            Err(e) if matches!(e.kind, crate::BuildErrorKind::Cancelled) => Err(e),
            Err(_) => Ok(None),
        }
    }

    /// The Chamfer of `run` built by the kernel as `main` builds it, by the rolling-ball law
    /// (`makepad_csg_brep_model::ops::chamfer_as_before`), and held to the checks `main`'s
    /// exact build holds it to (the cut inside its bounds; on a composite stock, a removal
    /// its size and length allow). None where that build fails: `main` then builds the
    /// Chamfer in triangles alone, and so does the caller (decision N-640, link 4).
    pub(crate) fn chamfer_as_before(
        &mut self,
        run: &ChamferRun,
        size: f64,
        stop: &dyn Fn() -> bool,
    ) -> Result<Option<ChamferAsBefore>, BuildError> {
        let worker = &self.worker;
        let plan = &run.plan;
        let cancelled = |e: &makepad_csg_brep_model::engine::Diagnostic| matches!(e.kind, makepad_csg_brep_model::guard::DiagnosticKind::Cancelled);
        let built = match worker.chamfer_as_before(plan.input_steps.clone(), plan.sel.clone(), size, recipe::CHORD, Some(stop)) {
            Ok(built) => built,
            Err(e) if cancelled(&e) => return Err(BuildError::cancelled()),
            Err(_) => return Ok(None),
        };
        let stock_volume = match worker.volume_cancellable(plan.input_steps.clone(), stop) {
            Ok(v) => v,
            Err(e) if cancelled(&e) => return Err(BuildError::cancelled()),
            Err(_) => return Ok(None),
        };
        check_cancelled(stop)?;
        if crate::finish::check_blend_bounds(&plan.input, &built.mesh, size, false).is_err() {
            return Ok(None);
        }
        if plan.composite && acceptance::finish_volume(stock_volume, built.volume, size, plan.length).is_err() {
            return Ok(None);
        }
        let mut mesh = built.mesh.as_ref().clone();
        mesh.tags = vec![0; mesh.triangles.len()];
        if !crate::shell::closed(&mesh) {
            return Ok(None);
        }
        // `main`'s body is taken only where it passes what `main` held it to as an exact body
        // (`build_once`, decision N-663): the triangles the window is given, in single
        // precision, close and agree with its volume, and none of its faces is lost. Where they
        // do not, `main` did not build it exact either, and neither is it built here.
        let area: f64 = mesh.triangles.iter().map(|t| {
            let [a, b, c] = t.map(|i| mesh.vertices[i as usize]);
            0.5 * (b - a).cross(c - a).length()
        }).sum();
        match crate::display::exact_vertices(&mesh) {
            Ok(shown) if !shown.lost_display_facets && acceptance::surface(&shown, built.volume, area, recipe::CHORD).is_ok() => {}
            _ => return Ok(None),
        }
        Ok(Some(ChamferAsBefore {
            mesh: Arc::new(mesh),
            removed: stock_volume - built.volume,
            angles: (built.angles.least, built.angles.most),
        }))
    }

    pub(crate) fn build(
        &mut self,
        solid: &Solid,
        batch: u64,
        stop: &dyn Fn() -> bool,
        extrusion_next_faces: bool,
    ) -> Result<Arc<Mesh>, BuildError> {
        // Another engine of this process built and accepted this same body: take it, unless
        // this build has to read more from the kernel than the body holds.
        if self.reuse_kept && self.exchange_steps.is_none() {
            if let Some(mesh) = kept::find(solid).filter(|m| !extrusion_next_faces || m.extrusion_next_faces.get().is_some()) {
                if std::env::var_os("SOLID_ENGINE_TRACE").is_some() { eprintln!("[solid-exact] kept body reused"); }
                return Ok(mesh);
            }
        }
        let result = self.build_uncached(solid, batch, stop, extrusion_next_faces);
        if let Ok(mesh) = &result { kept::keep(solid, mesh); }
        result
    }

    fn build_uncached(
        &mut self,
        solid: &Solid,
        batch: u64,
        stop: &dyn Fn() -> bool,
        extrusion_next_faces: bool,
    ) -> Result<Arc<Mesh>, BuildError> {
        use crate::BuildErrorKind::*;
        match self.build_once(solid, batch, stop, extrusion_next_faces, false) {
            // The kernel could not fuse a feature repeat's copies into one tool. Combine
            // the part with each copy in turn: the same body, through the same checks.
            Err(fused) if match &fused.kind {
                // A split, a stale pick and an empty result were General before they had kinds
                // of their own: they keep the retry.
                General | SplitPick | StalePick | EmptyResult => true,
                Refused(reason) => *reason != Approximation::TimedOut,
                InvalidFeature(_) | MissingPick | LostCurve | Cancelled | MeshFinish => false,
            } && solid.any_node(|s| matches!(s, Solid::Boolean { .. }) && s.has_feature_copies())
                && !stop() => match self.build_once(solid, batch, stop, extrusion_next_faces, true) {
                Err(e) if !matches!(e.kind, Cancelled) => Err(fused),
                separate => separate,
            },
            fused => fused,
        }
    }

    fn build_once(
        &mut self,
        solid: &Solid,
        batch: u64,
        stop: &dyn Fn() -> bool,
        extrusion_next_faces: bool,
        separate_copies: bool,
    ) -> Result<Arc<Mesh>, BuildError> {
        let mut trace = PhaseTrace::new(solid);
        let worker = &self.worker;
        worker.clear_sources();
        let mut graph = graph::Graph::new();
        let mut origins = names::Origins::default();
        origins.separate_copies = separate_copies;
        let round = round::Round::identify(solid);
        let root = match &round {
            Some(primitive) => {
                let id = primitive.node(&mut graph)?;
                if let Some(tag) = &primitive.tag { origins.claim(&graph, 0, tag); }
                id
            }
            None => recipe::lower(&mut graph, worker, solid, stop, 0, &mut origins)?,
        };
        PhaseTrace::mark(&mut trace, "lower");
        let row = origins.hole_row.filter(|_| solid.is_hole_row());
        let key = (graph.node(root).key, origins.tags.clone(), row, solid.combination());
        if let Some((mesh, last)) = self.meshes.get_mut(&key) {
            if extrusion_next_faces && mesh.extrusion_next_faces.get().is_none() {
                let steps = graph::eval::brep_steps(&graph, root);
                let properties = worker.display_properties(steps.clone(), stop)?;
                read_next_faces(mesh, worker, steps, &properties.faces, &properties.edges, stop)?;
            }
            if self.exchange_steps.is_some() { self.exchange_steps = Some(graph::eval::brep_steps(&graph, root)); }
            *last = batch;
            PhaseTrace::mark(&mut trace, "cached");
            return Ok(mesh.clone());
        }
        let steps = graph::eval::brep_steps(&graph, root);
        if self.exchange_steps.is_some() { self.exchange_steps = Some(steps.clone()); }
        // A named entity read caches the geometry as well. Display can reuse it for
        // the measurements, picking and drawing of this same accepted body.
        let face_origins = if round.is_none() && !origins.tags.is_empty() {
            let (_, faces) = worker.entities_cancellable(steps.clone(), Some(stop))?;
            origins.record_face_origins(&faces)
        } else { HashMap::new() };
        PhaseTrace::mark(&mut trace, "build+entities+names");
        let properties = worker.display_properties(steps.clone(), stop)?;
        PhaseTrace::mark(&mut trace, "display_properties");
        check_cancelled(stop)?;
        let source = if let Some(primitive) = &round {
            Arc::new(primitive.mesh(&properties.faces)?)
        } else if let Some(shell) = round::RoundShell::identify(solid) {
            Arc::new(shell.mesh(&properties.faces)?)
        } else {
            worker.mesh_diagnostic(steps.clone(), recipe::CHORD, Some(stop))?
        };
        check_cancelled(stop)?;
        PhaseTrace::mark(&mut trace, "mesh");
        if steps.iter().any(|s| worker.note(s.key).is_some()) {
            return Err(BuildError::new("Exact body failed validation."));
        }
        let area: f64 = properties.faces.iter().map(|face| face.size).sum();
        let (lo, hi) = properties.bounds;
        let volume = properties.volume;
        let centre = properties.centre;
        if !(volume.is_finite() && volume > 0. && area.is_finite() && area > 0.)
            || !centre.into_iter().all(f64::is_finite)
        {
            return Err(BuildError::refused("Invalid exact mass properties.", Approximation::Volume));
        }
        let mut mesh = crate::display::exact_vertices(&source)?;
        acceptance::surface(&mesh, volume, area, recipe::CHORD)?;
        if mesh.lost_display_facets {
            return Err(BuildError::refused("Exact tessellation lost a display facet.", Approximation::Triangles));
        }
        if (0..3).any(|i| {
            let extent = hi[i] - lo[i];
            !extent.is_finite() || extent <= 0.
                || extent < 0.5 * (f64::from(mesh.max[i]) - f64::from(mesh.min[i]))
                || (f64::from(mesh.min[i]) - lo[i]).abs() > recipe::CHORD * 2.
                || (f64::from(mesh.max[i]) - hi[i]).abs() > recipe::CHORD * 2.
        }) {
            return Err(BuildError::refused(
                "Exact tessellation misses the body's bounds.", Approximation::Triangles,
            ));
        }
        PhaseTrace::mark(&mut trace, "acceptance");
        mesh.exact_bounds = Some([lo, hi]);
        mesh.hole_row = row;
        mesh.finish_runs = origins.finish_runs.clone();
        if let Some((mode, _)) = solid.combination() {
            let mut volumes = Vec::new();
            for &id in &origins.combination_steps[..origins.combination_steps.len()-1] {
                volumes.push(worker.volume_cancellable(graph::eval::brep_steps(&graph,id),stop)?);
                if mode == crate::BoolMode::Difference { break; }
            }
            volumes.push(volume);
            let mut report = crate::CombinationReport::measured(mode, &volumes, true);
            if mode == crate::BoolMode::Union {
                // Compare in the Boolean's own frame, before any enclosing placement.
                let joined = *origins.combination_steps.last().unwrap();
                let result = if joined == root { source.clone() } else {
                    worker.mesh_diagnostic(graph::eval::brep_steps(&graph, joined), recipe::CHORD, Some(stop))?
                };
                let stock = graph::eval::brep_steps(&graph, origins.combination_steps[0]);
                let stock = || Ok(worker.mesh_diagnostic(stock, recipe::CHORD, Some(stop))?);
                report.separate_pieces = crate::combination::loose_copies(solid, &result, stock, |tool| {
                    let id = recipe::lower(&mut graph, worker, tool, stop, 0, &mut names::Origins::default())?;
                    Ok(worker.mesh_diagnostic(graph::eval::brep_steps(&graph, id), recipe::CHORD, Some(stop))?)
                })?;
            } else {
                // The root is the cut up to placements and tags, which move no piece: its
                // mesh counts them, and the stock is meshed only when the result has two.
                let stock = graph::eval::brep_steps(&graph, origins.combination_steps[0]);
                report.split_pieces = crate::combination::split_pieces(&source, || Ok(worker.mesh_diagnostic(stock, recipe::CHORD, Some(stop))?))?;
            }
            PhaseTrace::mark(&mut trace, "combination");
            if solid.has_feature_copies() {
                let operation = if mode == crate::BoolMode::Union {
                    graph::BoolMode::Union
                } else {
                    graph::BoolMode::Difference
                };
                let effects = copy_effects(&mut graph, worker, solid, origins.combination_steps[0], mode, stop);
                PhaseTrace::mark(&mut trace, "copy effects");
                report.copies_cut = effects.as_ref().map(|effects| crate::combination::copies_cut(solid, mode, volumes[0], effects));
                report.ineffective_copy = match effects {
                    Some(effects) => crate::combination::ineffective_by_effects(solid, mode, volumes[0], &effects),
                    None => crate::combination::ineffective_copy(
                    solid, origins.combination_steps[0], volumes[0], true, |base, tool| {
                        check_cancelled(stop).ok()?;
                        let part = recipe::lower(&mut graph, worker, tool, stop, 0, &mut names::Origins::default()).ok()?;
                        let result = recipe::node(&mut graph, graph::BrepOp::Boolean { mode: operation }, &[base, part]).ok()?;
                        let volume = worker.volume_cancellable(graph::eval::brep_steps(&graph, result), stop).ok()?;
                        Some((result, volume))
                    },
                    ),
                };
            }
            mesh.combination = Some(report);
            PhaseTrace::mark(&mut trace, "ineffective_copy");
        }
        mesh.min = lo.map(|v| v as f32);
        mesh.max = hi.map(|v| v as f32);
        let named_faces = if let Some(round) = &round { round.names(&properties.faces) } else {
            origins.lasting_faces(&properties.faces, &face_origins)
        };
        if !named_faces.is_empty() { mesh.item_frames = solid.item_frames(); }
        mesh.named_root = match solid { Solid::Tagged {tag,..}=>Some(tag.item), _=>None };
        let up = solid.display_up();
        mesh.makers = Some(Arc::new(crate::edge_match::Makers::from_build(
            &origins.tags,
            &face_origins,
            std::mem::take(&mut origins.merged_originals),
        )));
        let owners: HashMap<_,_> = origins.tags.iter().map(|t| (t.item,t)).collect();
        let mut vertical = HashMap::new();
        for face in &properties.faces {
            if let Some(normal) = face.normal {
                for n in named_faces.get(&face.id).into_iter().chain(face_origins.get(&face.id).into_iter().flatten()) {
                    vertical.insert(n.faces[0].clone(), crate::display::dot(up,normal));
                }
            }
        }
        let curve_labels: HashMap<_, _> = named_faces.values().filter_map(|p| {
            Some((p.faces.first()?, p.curve_labels.first()?.as_deref()?))
        }).collect();
        let face_words = |f: &crate::SurfaceName, curve: Option<&str>| Some(crate::FaceWords::new(
            f, &owners.get(&f.item)?.label, curve.or_else(|| curve_labels.get(f).copied()).map(str::to_owned),
            vertical.get(f).copied(), |repeat| owners.get(&repeat).map(|t| crate::RepeatName { label: t.label.clone(), kind: t.repeat }),
        ));
        let explain = |name: &mut crate::PickName| {
            if let Some(words) = name.words(face_words) { name.description = words; }
        };
        let mut ids = HashMap::new();
        if extrusion_next_faces {
            read_next_faces(&mesh, worker, steps.clone(), &properties.faces, &properties.edges, stop)?;
        }
        if !named_faces.is_empty() {
            mesh.surface_axes = pattern_axes::read(worker, &steps, &properties.faces, &properties.cylinders, stop)?;
        }
        mesh.chamfer_unmeasured = properties.chamfer_unmeasured;
        mesh.fitted = crate::digits::fitted_trims(
            &properties.edges,
            &properties.faces,
            &properties.cylinders,
            &properties.non_plane_flat_faces,
            &properties.non_plane_flat_trim_gaps,
            [lo, hi],
        );
        mesh.fitted.standing = moved_through(&steps, [lo, hi]);
        let weld = properties.chamfer_weld;
        if mesh.fitted.standing > 0. || weld.distance > 0. {
            mesh.fitted.edges = crate::finish_spread::area_and_edges(&source)[1];
        }
        if weld.distance > 0. {
            // N-694. Keep all the stock sweeps, including copies. A later
            // feature (notably a Shell) can expose more skin. Allow for the
            // entire final skin too, at the largest local displacement.
            mesh.fitted.volume += weld.volume.max(area * weld.distance);
            // Add the final triangles to the strips on vanished boundaries.
            // Moving the ends of a side by d sweeps a strip at most d wide
            // along a side at most 2d longer. Include the internal diagonals.
            let d = weld.distance;
            mesh.fitted.area += weld.area + d * (mesh.fitted.edges + 6. * d * source.triangle_count() as f64);
        }
        for face in properties.faces {
            mesh.face_boundaries.push(crate::FaceBoundary {
                centroid: face.at,
                edges: 0,
                kernel_plane: face.normal.is_some() && !properties.non_plane_flat_faces.contains(&face.id),
                curved_trims: Vec::new(),
                straight_trims: Vec::new(),
            });
            mesh.quadric.push(matches!(face.kind, "cone" | "sphere") || properties.cylinders.contains_key(&face.id));
            mesh.round_faces.push(properties.cylinders.get(&face.id).map(|&(center, axis, radius)| crate::RoundGeometry {
                center, axis, diameter: 2. * radius,
            }));
            mesh.face_names.push(named_faces.get(&face.id).cloned());
            ids.insert(face.id, mesh.face_info.len() as u32);
            mesh.face_info.push(FaceInfo {
                area: face.size,
                middle: face.at,
                normal: face
                    .normal
                    .map(|n| n.map(|v| if v.abs() < 1e-14 { 0. } else { v })),
            });
        }
        // A centroid can lie outside a concave face or in the air inside a tube.
        // Keep the first interior triangle point as the representative pick.
        let mut found = vec![false; mesh.face_info.len()];
        for (id, tri) in mesh.face_of.iter_mut().zip(mesh.indices.chunks_exact(3)) {
            *id = *ids
                .get(id)
                .ok_or_else(|| BuildError::refused("Missing exact triangle face.", Approximation::Triangles))?;
            let idx = *id as usize;
            if !found[idx] {
                mesh.face_info[idx].middle = std::array::from_fn(|axis| {
                    tri.iter()
                        .map(|&i| mesh.source_positions[i as usize][axis])
                        .sum::<f64>()
                        / 3.
                });
                found[idx] = true;
            }
        }
        if found.contains(&false) {
            return Err(BuildError::refused("An exact face has no triangles.", Approximation::Triangles));
        }
        mesh.measure_trims = crate::measurement::trim::collect(&mesh, &ids, &properties.edges);
        let edge_origins = names::EdgeOrigins::new(&properties.edges, &named_faces, &face_origins);
        let mut named_members = HashMap::new();
        if !named_faces.is_empty() {
            for (member, edge) in properties.edges.iter().enumerate() {
                if edge.smooth || edge.faces.len() != 2 || edge.points.len() < 2 {
                    continue;
                }
                let pair = [edge.faces[0], edge.faces[1]];
                let closed = edge.points.first() == edge.points.last() || {
                    let d = crate::display::sub(edge.points[0], edge.points[edge.points.len() - 1]);
                    crate::display::dot(d, d) < 1e-18
                };
                let sides = pair.map(|id| ids[&id]);
                if let Some((name, ends, first_is_primary)) = edge_origins.edge(pair, &edge.points, closed) {
                    // The intersection of two planes has a direction fixed by the two
                    // outward normals. Trimming, growth and a rotated placement preserve it.
                    let direction = sides.map(|i| mesh.face_info[i as usize].normal);
                    let reverse = if let ("line", [Some(a), Some(b)]) = (edge.kind.as_ref(), direction) {
                        let tangent = crate::display::cross(a, b);
                        let d = crate::display::sub(*edge.points.last().unwrap(), edge.points[0]);
                        (crate::display::dot(tangent, d) < 0.) == first_is_primary
                    } else {
                        ends.reverse_endpoints(&edge.points)
                    };
                    let curve = crate::part_reference::SpatialCurve::from_entity(edge, reverse);
                    let mut corners =
                        [edge.points[0], *edge.points.last().unwrap()].map(|p| ends.other_surfaces(p, &name));
                    if reverse {
                        corners.swap(0, 1);
                    }
                    named_members.insert(member, mesh.part_edges.len());
                    mesh.part_edges.push(crate::part_reference::PartEdge {
                        display_edge: None,
                        unique: true,
                        name,
                        shape: curve,
                        points: edge.points.clone().into(),
                        faces: sides,
                        corner_faces: Arc::new(corners),
                    });
                } else {
                    mesh.incomplete_reference_faces.extend(sides);
                }
            }
        }
        // Two nonparallel planes intersect in one line. Persist its bounding faces alone
        // when there is only one piece. New or removed end faces then change its length
        // without losing the reference. A later split requires a fresh pick.
        let mut multiplicity = HashMap::new();
        for edge in &mesh.part_edges {
            *multiplicity.entry(edge.name.faces.clone()).or_insert(0) += 1;
        }
        names::qualify_shared_edges(worker, &steps, stop, &mut mesh, &named_members, &properties.edges, &multiplicity)?;
        // Distinct trimmed members occasionally have the same adjacent and end faces.
        // Keep them for diagnosing a split, but a fresh pick cannot name either uniquely.
        let ambiguous = {
            let mut names = HashMap::new();
            let mut duplicates = Vec::new();
            for (i, edge) in mesh
                .part_edges
                .iter()
                .enumerate()
                .filter(|(_, e)| multiplicity[&e.name.faces] > 1)
            {
                if let Some(first) = names.insert((&edge.name.faces, &edge.name.ends), i) {
                    duplicates.extend([first, i]);
                }
            }
            duplicates
        };
        for i in ambiguous {
            mesh.part_edges[i].unique = false;
            mesh.incomplete_reference_faces.extend(mesh.part_edges[i].faces);
        }
        for edge in &mut mesh.part_edges {
            if multiplicity[&edge.name.faces] == 1
                && matches!(edge.shape, crate::part_reference::SpatialCurve::Line(..))
                && edge
                    .faces
                    .iter()
                    .all(|&i| mesh.face_info[i as usize].normal.is_some())
            {
                edge.name.ends.clear();
            }
        }
        // Display, Measure, patterns and sketch references share the individual
        // topological edge. The finish selector alone expands it to a tangent chain.
        let mut shown_members = Vec::new();
        for (member, edge) in properties.edges.iter().enumerate() {
            let straight = crate::repeat::straight_edge(edge);
            for (side, id) in edge.faces.iter().enumerate() {
                if edge.faces[..side].contains(id) { continue; }
                if let Some(&i) = ids.get(id) {
                    let boundary = &mut mesh.face_boundaries[i as usize];
                    boundary.edges += 1;
                    if !straight && (edge.faces.len() != 2 || edge.faces[0] != edge.faces[1]) {
                        let plane = edge.faces.iter().filter(|other| *other != id)
                            .filter_map(|other| ids.get(other)).find_map(|&j| {
                                let f = &mesh.face_info[j as usize];
                                f.normal.map(|n| (f.middle, n))
                            });
                        boundary.curved_trims.push(plane);
                    } else if straight {
                        boundary.straight_trims.push([edge.points[0], *edge.points.last().unwrap()]);
                    }
                }
            }
            if edge.smooth || edge.points.len() < 2 || edge.faces.len() != 2 || edge.faces[0] == edge.faces[1] {
                continue;
            }
            check_cancelled(stop)?;
            let id = mesh.edge_info.len();
            let name = named_members.get(&member).map(|&index| {
                let part = &mut mesh.part_edges[index];
                part.display_edge = Some(id);
                part.name.clone()
            });
            for pair in edge.points.windows(2) {
                mesh.edges.push([pair[0], pair[1]].map(|p| p.map(|v| v as f32)));
                mesh.edge_of.push(id as u32);
            }
            let first = edge.points[0];
            let last = *edge.points.last().unwrap();
            let delta = crate::display::sub(first,last);
            let closed = crate::display::dot(delta,delta) < 1e-12;
            let straight = straight && !closed;
            let segment = straight.then(|| {
                let mut segment = [first, last];
                let direction = named_members.get(&member).and_then(|&i| mesh.part_edges[i].repeat_direction());
                if direction.is_some_and(|dir| crate::display::dot(dir, crate::display::sub(last, first)) < 0.) {
                    segment.swap(0, 1);
                }
                segment
            });
            mesh.straight_edges.push(segment.and_then(|[a,b]| crate::display::unit(crate::display::sub(b,a))));
            mesh.straight_segments.push(segment);
            mesh.round_edges.push(crate::repeat::circular_edge(&edge.points, std::iter::once(edge)));
            mesh.edge_names.push(name);
            mesh.edge_info.push(crate::EdgeInfo { length:edge.size, middle:edge.at, closed });
            shown_members.push(member);
        }
        mesh.tangent_runs = chains::runs(&properties.edges, &shown_members);
        // An original, unqualified face still reports a split. A new pick on a
        // piece can distinguish it by the generating surfaces along its boundary.
        let borders = names::piece_borders(&properties.edges, &named_faces, &face_origins);
        let mut uses = HashMap::new();
        for (id, border) in &borders {
            for side in border {
                *uses.entry((&named_faces[id].faces, side)).or_insert(0usize) += 1;
            }
        }
        for name in mesh.face_names.iter_mut().chain(&mut mesh.edge_names).flatten() { explain(name); }
        for (id, border) in &borders {
            if let Some(n) = &mut mesh.face_names[ids[id] as usize] {
                // For display prefer one border of the original stock unique to this piece.
                // Matching always uses the complete border, regardless of its description.
                let side = border.iter().filter(|f| uses[&(&n.faces, *f)] == 1)
                    .min_by_key(|f| f.item != n.faces[0].item);
                n.piece_beside = side.and_then(|f| border.binary_search(f).ok());
                n.ends = vec![border.clone()];
                explain(n);
            }
        }
        for edge in &mut mesh.part_edges { explain(&mut edge.name); }
        if mesh.round_faces.iter().any(Option::is_some) && !mesh.item_frames.is_empty() {
            let mut adjacent = vec![Vec::new(); mesh.face_info.len()];
            for edge in &properties.edges {
                if let [a,b] = edge.faces.as_slice() {
                    if let (Some(&a), Some(&b), Some(rim)) = (ids.get(a), ids.get(b),
                        edge.points.first().zip(edge.points.get(edge.points.len() / 2)).map(|(a, b)| [*a, *b]))
                    {
                        if a != b {
                            adjacent[a as usize].push((b as usize, rim));
                            adjacent[b as usize].push((a as usize, rim));
                        }
                    }
                }
            }
            mesh.cylinder_frames = crate::radial_hole::frames(&mesh, &adjacent, stop)?;
            cylinder_ends::complete(&mut mesh.cylinder_frames, worker, steps, stop)?;
        }
        mesh.volume = volume;
        mesh.area = area;
        mesh.centre = centre;
        let mesh = Arc::new(mesh);
        self.meshes.insert(key, (mesh.clone(), batch));
        PhaseTrace::mark(&mut trace, "names");
        Ok(mesh)
    }
}

/// What a Chamfer the exact kernel refused at Size finishes on the exact stock
/// ([`Exact::chamfer_run`]).
pub(crate) struct ChamferRun {
    plan: recipe::FinishPlan,
    /// How many points the Chamfer was picked at.
    pub picked: usize,
}

impl ChamferRun {
    /// Each run's points along it, in order, in the stock's frame.
    pub(crate) fn runs(&self) -> &[Vec<crate::P3>] {
        &self.plan.runs
    }

    /// The exact edges the runs hold.
    pub(crate) fn edges(&self) -> usize {
        self.plan.selected_edges.len()
    }

    /// The runs' length in all, mm.
    pub(crate) fn length(&self) -> f64 {
        self.plan.length
    }
}

/// A Chamfer built by the kernel as `main` builds it ([`Exact::chamfer_as_before`]).
pub(crate) struct ChamferAsBefore {
    /// Its triangles, with the kernel's normals; every tag 0.
    pub mesh: Arc<makepad_csg_graph::TriMesh>,
    /// The volume it removed from the stock, exact, mm3.
    pub removed: f64,
    /// The least and the most angle inside the part along its edges, radians.
    pub angles: (f64, f64),
}

/// The kernel's corner normals given back to a body cut from its triangles (decision N-630):
/// a mesh Boolean drops every corner normal, and the display then works them out round each
/// point, which on the kernel's long, unevenly fanned facets of a round face makes points
/// look like tips and facets look as if they stood off by tens of cubic millimetres
/// (`display::facet_shortfall`: the reviewer's Loft, its Fillet on the bottom edge, read 42
/// mm3 under; with the Fillet on its side edge, 581). A
/// triangle of `cut` lying on a triangle of one of `kernel` (meshes that have the kernel's
/// normals; its corners within a millionth of the body's size of it) takes those normals,
/// interpolated across that triangle; any other takes, when `smooth`, the display's own
/// ([`crate::display::smooth_corner_normals`]: a later feature's face, which can be round)
/// and otherwise its own as flat (a Chamfer tool's face: the display's own, averaged with the
/// kernel's facets round its corners, read the Loft with its Fillet on the side edge 1.6
/// mm3 over where flat reads 0.3).
pub(crate) fn with_kernel_normals(kernel: &[Arc<makepad_csg_graph::TriMesh>], cut: &mut makepad_csg_graph::TriMesh, smooth: bool) {
    use makepad_csg_math::Vec3d;
    let kernel: Vec<_> = kernel.iter().filter_map(|m| m.exact_normals().map(|n| (m, n, makepad_csg_mesh::bvh::Bvh::build(m)))).collect();
    if kernel.is_empty() || cut.triangles.is_empty() { return; }
    let bounds = cut.bounding_box();
    let near = 1e-6 * (bounds.max - bounds.min).length().max(1.);
    let mut out: Vec<Vec3d> = if smooth {
        crate::display::smooth_corner_normals(cut).into_iter().map(|[x, y, z]| Vec3d { x, y, z }).collect()
    } else {
        (0..cut.triangles.len()).flat_map(|t| {
            let (a, b, c) = cut.triangle_vertices(t);
            let twice = (b - a).cross(c - a);
            // A sliver the Boolean left has no direction of its own (the display drops it).
            [if twice.length() > 0. { twice.normalize() } else { Vec3d { x: 0., y: 0., z: 1. } }; 3]
        }).collect()
    };
    for t in 0..cut.triangles.len() {
        let (a, b, c) = cut.triangle_vertices(t);
        let middle = a + ((b - a) + (c - a)) / 3.;
        let on = kernel.iter().find_map(|(mesh, normals, tree)| {
            let (d, _, s) = tree.closest(middle)?;
            let s = s as usize;
            let (p, q, r) = mesh.triangle_vertices(s);
            let plane = (q - p).cross(r - p);
            if d > near || !(plane.length() > 0.) { return None; }
            let plane = plane.normalize();
            [a, b, c].iter().all(|v| (*v - p).dot(plane).abs() <= near).then_some((p, q, r, &normals[s * 3..s * 3 + 3]))
        });
        let Some((p, q, r, normals)) = on else { continue };
        let at = |v: Vec3d| -> Option<Vec3d> {
            let (e0, e1, e2) = (q - p, r - p, v - p);
            let (d00, d01, d11, d20, d21) = (e0.dot(e0), e0.dot(e1), e1.dot(e1), e2.dot(e0), e2.dot(e1));
            let det = d00 * d11 - d01 * d01;
            if !(det.abs() > 0.) { return None; }
            let (u, w) = ((d11 * d20 - d01 * d21) / det, (d00 * d21 - d01 * d20) / det);
            let weights = [1. - u - w, u, w].map(|x: f64| x.max(0.));
            let total: f64 = weights.iter().sum();
            let n = normals[0] * (weights[0] / total) + normals[1] * (weights[1] / total) + normals[2] * (weights[2] / total);
            (n.length() > 0.5).then(|| n.normalize())
        };
        if let (Some(na), Some(nb), Some(nc)) = (at(a), at(b), at(c)) {
            out[t * 3..t * 3 + 3].copy_from_slice(&[na, nb, nc]);
        }
    }
    cut.corner_normals = out;
}

/// What each tool of a feature repeat does on its own, in tool order (see
/// [`crate::combination::ineffective_by_effects`]): for a cut, the volume of the part's stock
/// inside the tool less the tools before it that can reach it; for a boss, the volume of the
/// tool outside the stock less those tools. These are small bodies, where applying the tools
/// one by one integrates the whole part once per copy. Tools whose boxes cannot meet do not
/// change each other's effect; a tool whose box cannot meet the stock's removes nothing.
/// `None` when the kernel cannot build one of the pieces: the caller then applies the
/// tools one by one.
fn copy_effects(
    graph: &mut graph::Graph, worker: &makepad_csg_brep_model::engine::Engine, solid: &Solid,
    stock: graph::NodeId, mode: crate::BoolMode, stop: &dyn Fn() -> bool,
) -> Option<Vec<f64>> {
    // Kernel bounds are tight to modelling tolerance; this margin only widens the
    // neighbourhood that is subtracted, which never changes a piece's volume.
    const MARGIN: f64 = 1e-3;
    let bounds = |graph: &graph::Graph, id| BrepEngine::bounds(worker, graph::eval::brep_steps(graph, id)).ok();
    let stock_box = bounds(graph, stock)?;
    let mut tools: Vec<(graph::NodeId, ([f64; 3], [f64; 3]))> = Vec::new();
    let mut effects = Vec::new();
    for (tool, _) in solid.feature_copy_tools() {
        check_cancelled(stop).ok()?;
        let id = recipe::lower(graph, worker, &tool, stop, 0, &mut names::Origins::default()).ok()?;
        let tool_box = bounds(graph, id)?;
        let reaches = crate::combination::boxes_meet(stock_box, tool_box, MARGIN);
        let effect = if !reaches && mode == crate::BoolMode::Difference { 0. } else {
            let (op, inputs) = match mode {
                crate::BoolMode::Union if !reaches => (None, [id, id]),
                crate::BoolMode::Union => (Some(graph::BoolMode::Difference), [id, stock]),
                _ => (Some(graph::BoolMode::Intersection), [stock, id]),
            };
            let mut piece = match op {
                Some(mode) => recipe::node(graph, graph::BrepOp::Boolean { mode }, &inputs).ok()?,
                None => id,
            };
            for &(earlier, earlier_box) in &tools {
                if crate::combination::boxes_meet(earlier_box, tool_box, MARGIN) {
                    piece = recipe::node(graph, graph::BrepOp::Boolean { mode: graph::BoolMode::Difference }, &[piece, earlier]).ok()?;
                }
            }
            worker.volume_cancellable(graph::eval::brep_steps(graph, piece), stop).ok()?
        };
        effects.push(effect);
        tools.push((id, tool_box));
    }
    Some(effects)
}

fn read_next_faces(
    mesh: &Mesh, worker: &makepad_csg_brep_model::engine::Engine,
    steps: Vec<graph::BrepStep>, faces: &[graph::BrepEntity], edges: &[graph::BrepEntity], stop: &dyn Fn() -> bool,
) -> Result<(), BuildError> {
    use makepad_csg_brep::{surface::surface::SurfaceKind, topology::brep};
    let curved: Vec<_> = faces.iter().map(|f| f.normal.is_none().then_some((f.id,f.size))).collect();
    if curved.iter().all(Option::is_none) {
        let _ = mesh.extrusion_next_faces.set(Arc::default());
        return Ok(());
    }
    // A sphere bounded only by periodic seams has both complete hemispheres.
    // A trimmed spherical face retains the conservative facet treatment.
    let bordered: std::collections::HashSet<_> = edges.iter().filter(|e|
        e.faces.len() > 1 && e.faces.iter().any(|f| f != &e.faces[0]))
        .flat_map(|e| e.faces.iter().copied()).collect();
    let shapes = worker.read_body_cancellable(steps, Some(stop), move |kernel, body| {
        // Display uses the kept body's ids; read_body gives us an isolated
        // copy. Its faces are listed in the same order but numbered afresh.
        let listed = brep::p1::faces(body, None)?;
        if listed.len() != curved.len() {
            return Err(makepad_csg_brep_model::BrepError::Kernel("The exact copy lists different stock faces.".into()));
        }
        Ok(curved.iter().zip(listed).map(|(original, face)| {
            let (id, area) = original.as_ref()?;
            makepad_csg_brep::limits::probe();
            let data = body.face(face).ok()?;
            let mut surface = data.surface.as_ref()?;
            use crate::extrusion_end::NextSurface;
            if let SurfaceKind::Sphere(s) = surface.kind() {
                let full_area = 4. * std::f64::consts::PI * s.radius().powi(2);
                if !bordered.contains(id) && (*area - full_area).abs() <= full_area * 1e-8 {
                    let uv = data.uv_domain.mid();
                    let (point, _, _) = surface.evaluate_1st_derivatives(kernel, uv, false, false).ok()?;
                    let center = s.base().position().origin();
                    let normal = makepad_csg_brep_model::tess::oriented_normal(kernel, body, face, uv).ok()?;
                    return Some(NextSurface::WholeSphere { center: center.to_array(), radius: s.radius(),
                        outer: normal.dot(point-center) > 0. });
                }
            }
            let recognised;
            let cone = match surface.kind() {
                SurfaceKind::Cone(c) => Some(c.as_ref()),
                SurfaceKind::SurfOfRevolution(_) => {
                    let SurfaceKind::SurfOfRevolution(rev) = surface.kind_with_nurb(kernel).ok()? else { return None };
                    recognised = makepad_csg_brep::surface::cone::Cone::is_nurb_surface_cone(kernel, rev.base(), 1.).ok()?;
                    recognised.as_ref()
                }
                _ => None,
            };
            if let Some(c) = cone.filter(|c| !c.is_cylinder()) {
                let frame = c.rev().position();
                return Some(NextSurface::Cone { center: frame.origin().to_array(), axis: frame.z_axis().to_array(),
                    radius: c.base_radius(), taper: c.semi_angle_deg().to_radians().tan() });
            }
            while let SurfaceKind::OffsetSurface(offset) = surface.kind() {
                surface = offset.base_surface();
            }
            // Shell can represent a flat wall as an offset of a plane.
            if matches!(surface.kind(), SurfaceKind::Plane(_)) {
                let n = makepad_csg_brep_model::tess::oriented_normal(kernel, body, face, data.uv_domain.mid()).ok()?;
                return crate::display::unit(n.to_array()).map(NextSurface::Plane);
            }
            None
        }).collect::<Vec<_>>())
    })?;
    let _ = mesh.extrusion_next_faces.set(shapes.into());
    Ok(())
}

/// How far a corner of an exact body can stand from where its recipe asked it to be, for the
/// doubles at the places the recipe moved it through (mm; none when nothing moves it): the
/// kernel works each corner out again where a placement or a mirror puts it, and a Shell taken
/// 4.6e10 mm out and mirrored back was written 6238.888 mm3 at a step of 0.001 where it is
/// 6238.8 (round 4 of `shellwalls1`, N-650).
///
/// What the move rounds, and only that (round 5, N-666): the kernel's move (`p5::transform`,
/// `mirror::mirror` under `csg_brep`) works out every vertex, every curve's points and every
/// surface's frame or control points at the place it puts them, one at a time. The out-and-back
/// cases in `crates/model/tests/shell_documents/moves.rs` check the finished body's volume
/// after the kernel has rebuilt the moved geometry. A translation by `at` rounds only the
/// coordinates it changes, each by half a unit in the last place of where it lands: at most
/// `ε/2` times the length of the corner's coordinates on those axes. A mirror in a plane at `c`
/// along axis k works out `2 (x - c)`, twice half a unit of `x - c` (at most where it lands and
/// `c` together), and then `x - 2 (x - c)`, half a unit of where it lands; in a plane through the
/// origin both are exact and it rounds nothing. A turn rounds the turn's entries, three products
/// and two sums of each coordinate: six units in the last place of the corner's distance from
/// the origin before it, besides where it lands.
///
/// [`Mesh::volume_error`] charges the exact measurement separately (N-657): four epsilons
/// of the final reach times the area, plus the size-dependent integration error on faces
/// that need it. Charging every move four epsilons of the size cost a 4 m Box moved
/// 100 mm a digit (review DE, finding 4). A Chamfer cut on the stock's triangles carries
/// the move distance from [`Exact::triangles_moved`] into its own triangle allowance.
///
/// Where a corner stands at each step is bounded from where it ends: the body's box, and every
/// move after that step on the way to the end, axis by axis where no turn follows and as a
/// distance from the origin where one does. A corner goes through the steps of one path of the
/// recipe; the charge is the largest sum of the steps' roundings along any path.
fn moved_through(steps: &[makepad_csg_graph::BrepStep], [lo, hi]: [[f64; 3]; 2]) -> f64 {
    use makepad_csg_graph::BrepOp;
    let half = f64::EPSILON / 2.;
    let norm = |v: [f64; 3]| v.iter().map(|c| c * c).sum::<f64>().sqrt();
    // What each step does to a corner: how far it can take it on each axis, which axes it works
    // out again, whether it turns it, and a mirror's axis and plane.
    struct Move { far: [f64; 3], axes: [bool; 3], turn: bool, mirror: Option<(usize, f64)> }
    let moves: Vec<Option<Move>> = steps.iter().map(|step| match &step.op {
        BrepOp::Place { at, rotate, scale } => {
            let turn = *rotate != [0.; 3] || *scale != [1.; 3];
            let axes = std::array::from_fn(|k| turn || at[k] != 0.);
            (axes != [false; 3]).then(|| Move { far: at.map(f64::abs), axes, turn, mirror: None })
        }
        // An offset works out new corners where the stock stands, even
        // when the sketch itself was drawn there (no Place in the history).
        // One landing, with no travel. This also follows the exact stock
        // through triangles_moved when a later cut uses its facets.
        BrepOp::Shell { .. } => Some(Move {
            far: [0.; 3], axes: [true; 3], turn: false, mirror: None,
        }),
        BrepOp::Mirror { plane, center, .. } => {
            let k = match plane {
                makepad_csg_graph::MirrorPlane::Yz => 0,
                makepad_csg_graph::MirrorPlane::Xz => 1,
                makepad_csg_graph::MirrorPlane::Xy => 2,
            };
            let mut far = [0.; 3];
            far[k] = 2. * center[k].abs();
            (center[k] != 0.).then(|| Move { far, axes: std::array::from_fn(|j| j == k), turn: false, mirror: Some((k, center[k])) })
        }
        _ => None,
    }).collect();
    if moves.iter().all(Option::is_none) {
        return 0.;
    }
    let index: std::collections::HashMap<_, _> = steps.iter().enumerate().map(|(i, s)| (s.key, i)).collect();
    let end = [0, 1, 2].map(|k| lo[k].abs().max(hi[k].abs()));
    // From the end back (the steps come inputs first): how much farther than at the end a
    // corner can stand at each step's output, axis by axis and as a distance, and whether a turn
    // follows it.
    let n = steps.len();
    let (mut after, mut apart, mut turned) = (vec![[0_f64; 3]; n], vec![0_f64; n], vec![false; n]);
    for s in (0..n).rev() {
        let (far, turn) = moves[s].as_ref().map_or(([0.; 3], false), |m| (m.far, m.turn));
        for input in &steps[s].inputs {
            let Some(&i) = index.get(input) else { continue };
            for k in 0..3 {
                after[i][k] = after[i][k].max(after[s][k] + far[k]);
            }
            apart[i] = f64::max(apart[i], apart[s] + norm(far));
            turned[i] |= turned[s] || turn;
        }
    }
    // From the start on: the largest sum of roundings along a path to each step.
    let mut sum = vec![0.; n];
    for s in 0..n {
        let before = steps[s].inputs.iter().filter_map(|k| index.get(k)).map(|&i| sum[i]).fold(0., f64::max);
        let here = moves[s].as_ref().map_or(0., |m| {
            // Where the corner lands: each axis, or (a turn following) its distance.
            let out: [f64; 3] = std::array::from_fn(|k| end[k] + after[s][k]);
            let distance = norm(end) + apart[s];
            let landed = |axes: [bool; 3]| if turned[s] {
                distance
            } else {
                norm(std::array::from_fn(|k| if axes[k] { out[k] } else { 0. }))
            };
            match m.mirror {
                Some((k, c)) => {
                    let to = if turned[s] { distance } else { out[k] };
                    half * (to + 2. * c.abs() + 2. * to)
                }
                None if m.turn => {
                    let from = if turned[s] { distance } else { norm(out) } + norm(m.far);
                    half * landed(m.axes) + 6. * f64::EPSILON * from
                }
                None => half * landed(m.axes),
            }
        });
        sum[s] = before + here;
    }
    sum.iter().copied().fold(0., f64::max)
}
