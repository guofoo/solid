//! The triangle-mesh backend: a [`Solid`] becomes nodes of a `makepad-csg-graph` graph, the
//! graph's evaluator builds (and caches) the triangles, and `display` turns them into a [`Mesh`].

use crate::approximation::{self, settled, Approximation};
use crate::display::display_mesh_with_box;
use crate::{BoolMode, BuildError, Engine, Mesh, Plane3, Solid, P3};
use makepad_csg_graph as csg;
use makepad_csg_mesh::TriMesh;
use std::collections::{HashMap, HashSet};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;
use std::time::Duration;
use makepad_csg_brep_model::work_time::WorkTime;

/// The CPU an exact build has before a person is told that it is still being built.
pub(crate) const FIRST_ALLOWANCE: Duration = Duration::from_secs(5);
/// The CPU a display build has in all, for a build that is truly stuck (N-081): a part
/// that can be exact on a busy machine's slower cores is well inside it.
pub const LAST_ALLOWANCE: Duration = Duration::from_secs(120);

/// Facets round a cylinder, a sphere's equator and a torus's ring: 5 degrees each, which shades
/// smooth and keeps volumes within 1% of exact.
pub(crate) const ROUND_SEGMENTS: u32 = 72;
/// Facets from pole to pole of a sphere, and round a torus's tube.
pub(crate) const CROSS_SEGMENTS: u32 = 36;
/// A display mesh that this many batches in a row did not ask for is dropped.
const KEEP_BATCHES: u64 = 4;
const REVOLVE_AXIS_ERROR: &str = "The outline must lie on one side of the axis it turns about (the sketch's vertical axis)";

/// Rows of the 3x4 matrix of a placement; identical to what `Solid::Placed` does.
pub fn placement_matrix(position: P3, rotation: P3) -> [[f64; 4]; 3] {
    csg::eval::transform_matrix(position, rotation, [1.0; 3])
}

#[derive(Default)]
struct BuildPicks {
    /// Triangle Fillet whose new rails went past an end of the old edge.
    extended_round: Option<csg::NodeId>,
    tangent: crate::sweep::TangentError,
    spread: crate::finish_spread::FinishSpread,
    repaired_hole: Option<(crate::FacePick, bool)>,
    shells: Vec<PickKey>,
    /// The last cut or join as built: its result, its stock, and for each tool (one per
    /// copy) the pieces it went in as, one after another (mesh_boolean::touching_pieces).
    combination: Option<(csg::NodeId, csg::NodeId, Vec<Vec<csg::NodeId>>)>,
    hole_row: Option<crate::BuiltHoleRow>,
    /// Each Chamfer cut on the kernel's triangles, with their normals (decision N-630).
    kernel_normals: Vec<Arc<TriMesh>>,
    /// The row of the feature being lowered (the innermost `Solid::Tagged`).
    owner: Option<u64>,
    /// How far each Chamfer of the chain of N-640 runs, walked on the exact stock.
    finish_runs: Vec<crate::FinishRun>,
    /// A Chamfer was built as `main` builds it ([`chamfer_chain`], link 3).
    as_before: bool,
    /// A Chamfer was cut at Size on the kernel's triangles ([`chamfer_chain`], link 2).
    at_size: bool,
}

type PickKey = ([u64; 3], [u64; 3]);

/// Backend on makepad-csg-graph (triangle meshes).
pub struct MeshEngine {
    pub(crate) exact: Option<crate::exact::Exact>,
    preview_first: bool,
    retired_wait: Option<Arc<std::sync::atomic::AtomicBool>>,
    /// Called (perhaps more than once) when an exact build has used `first_allowance` and
    /// goes on.
    pub(crate) long_build: Option<Arc<dyn Fn() + Send + Sync>>,
    pub(crate) first_allowance: Duration,
    evaluator: csg::Evaluator,
    /// Display meshes by the key of the graph node they were made from, with the batch that last asked.
    meshes: HashMap<(csg::Key, Vec<PickKey>, Option<crate::BuiltHoleRow>, Option<(BoolMode,usize)>, bool, [u64; 5], [u64; 3]), (Arc<Mesh>, u64)>,
    /// Every graph node this batch asked for: the evaluator keeps their triangles for the next one.
    asked: HashSet<csg::Key>,
    batch: u64,
    /// Classified shell triangles, shared across downstream edits.
    /// With what the corners' place can move a directly built body's figures.
    shells: HashMap<(csg::Key, Vec<PickKey>), (Arc<TriMesh>, u64, crate::finish_spread::FinishSpread)>,
    /// Set only while the triangles stand in for a recipe with a Chamfer whose exact build
    /// ended otherwise than by time ([`chamfer_chain_entry`]): each Chamfer is then cut on its
    /// stock's exact triangles where the kernel builds that stock (decisions N-630, N-663).
    exact_stock_chamfer: bool,
    /// The last [`MeshEngine::exact_stock_preview`] built a Chamfer as `main` builds it
    /// ([`chamfer_chain`], link 3): its reason then says so ([`MeshEngine::chain_reason`]).
    as_before_built: bool,
    /// The last [`MeshEngine::exact_stock_preview`] cut a Chamfer at Size on the kernel's
    /// triangles ([`chamfer_chain`], link 2).
    at_size_built: bool,
    /// The exact build's end lets a Chamfer be built as `main` builds it ([`chamfer_chain`],
    /// link 3; [`as_before_offered`]).
    as_before_allowed: bool,
    /// Test only: the end every exact attempt of a recipe with a Chamfer comes to, and whether
    /// the chain's link 2 is passed over (decision N-663).
    #[cfg(test)]
    forced_end: Option<(Approximation, bool)>,
}

/// The exact kernel's refusals of a Chamfer it cannot keep at Size along both faces
/// (`vendor/csg_brep_model/src/ops.rs`, decisions N-445, N-477): `main` built each of these
/// exact, by the rolling-ball law, so the triangle route that stands in for it must cut
/// every edge `main` cut (N-630).
const CHAMFER_SIZE_REFUSALS: [&str; 3] = [
    "an exact chamfer needs an edge whose angle stays the same along its length",
    "an exact chamfer needs both faces to stay straight across the bevel",
    "an exact chamfer could not keep the requested size along both faces",
];

/// Whether the exact build gave up for one of [`CHAMFER_SIZE_REFUSALS`].
fn chamfer_size_refusal(reason: Option<&Approximation>) -> bool {
    match reason {
        Some(Approximation::FinishDetail(why)) => CHAMFER_SIZE_REFUSALS.iter().any(|r| why.contains(r)),
        _ => false,
    }
}

/// Whether the chain of decision N-640 ([`chamfer_chain`]) builds `solid`, whose exact build
/// ended for `reason` (decision N-663): a recipe with a Chamfer whose exact build ended with
/// any reason but time (Rebuild may finish it, as on `main`) or the mesh-only mode. At Size
/// the kernel makes another body than `main`'s rolling ball, so any check of that body (its
/// triangles, its volume, its finish) can end an attempt that `main` passed: a refusal at
/// Size ([`CHAMFER_SIZE_REFUSALS`]) and every other end are taken alike. Where the stock is
/// what failed, the chain finds no exact stock and builds as `main` does (link 4).
fn chamfer_chain_entry(solid: &Solid, reason: Option<&Approximation>) -> bool {
    let Some(reason) = reason else { return false };
    // Time, the display worker (it could not start, or stopped: workerfinal1) and mesh-only say
    // nothing of the shape: the body keeps its own words, and Rebuild may make it exact.
    if reason.given_up().is_some()
        || matches!(reason, Approximation::MeshOnly | Approximation::WorkerStart | Approximation::WorkerStopped(_))
    {
        return false;
    }
    solid.any_node(|s| matches!(s, Solid::Chamfer { .. }))
}

/// Whether the exact build's end lets a Chamfer be built as `main` builds it ([`chamfer_chain`],
/// link 3). Its allowance ([`as_before_allowance`]) is worked out from the angles inside the
/// part along the edges, for faces that stay straight across the bevel. It is offered where
/// the kernel refused for an angle that varies along an edge, and where the kernel built the
/// Chamfer at Size and measured its rails at Size before a later check refused the body (its
/// triangles, its volume, its finish, decision N-663): both say the faces are straight across
/// the bevel. Not where a face curves across it or a rail stood off Size (the other refusals
/// at Size), nor where the kernel's bevel at Size was not made (its own sentence, an error):
/// there the rolling ball stands off Size for a reason the angles do not measure.
fn as_before_offered(why: Option<&Approximation>) -> bool {
    match why {
        Some(Approximation::FinishDetail(w)) => w.contains(CHAMFER_SIZE_REFUSALS[0]),
        Some(Approximation::Triangles | Approximation::TriangleBudget | Approximation::Volume | Approximation::Finish) => true,
        _ => false,
    }
}

enum Refinement {
    Ready(Arc<Mesh>),
    Unsupported(Option<Approximation>),
    TimedOut,
}

/// Keep the first observed stop reason. Building the triangle fallback or waiting for
/// the kernel to retire can consume more time after the exact work has already stopped.
struct BuildBudget {
    clock: WorkTime,
    cause: std::cell::OnceCell<Approximation>,
    #[cfg(test)]
    late_after_attempt: Option<(std::cell::Cell<usize>, Approximation)>,
}

impl BuildBudget {
    fn new(allowance: Duration) -> Self {
        Self {
            clock: WorkTime::new(allowance),
            cause: Default::default(),
            #[cfg(test)]
            late_after_attempt: None,
        }
    }

    /// Test-only budget (N-557): stays unexpired while the exact attempt runs, then
    /// expires immediately after the attempt returns.
    #[cfg(test)]
    fn late_after_attempt(allowance: Duration, cause: Approximation) -> Self {
        Self::late_after_attempts(allowance, cause, 1)
    }

    /// Test-only budget (N-557): expires immediately after the `attempts`-th exact attempt
    /// returns (e.g. `2` for a named build that resolves one stock before the final build).
    #[cfg(test)]
    fn late_after_attempts(allowance: Duration, cause: Approximation, attempts: usize) -> Self {
        Self {
            clock: WorkTime::new(allowance),
            cause: Default::default(),
            late_after_attempt: Some((std::cell::Cell::new(attempts), cause)),
        }
    }

    /// Test-only budget (N-557): already spent before the attempt starts.
    #[cfg(test)]
    fn already_expired(allowance: Duration, cause: Approximation) -> Self {
        Self {
            clock: WorkTime::new(allowance),
            cause: std::cell::OnceCell::from(cause),
            late_after_attempt: None,
        }
    }

    #[inline]
    fn finish_attempt(&self) {
        #[cfg(test)]
        if let Some((remaining, cause)) = &self.late_after_attempt {
            let left = remaining.get().saturating_sub(1);
            remaining.set(left);
            if left == 0 {
                let _ = self.cause.set(cause.clone());
            }
        }
    }

    fn expired(&self) -> bool {
        if self.cause.get().is_some() { return true; }
        if !self.clock.expired() { return false; }
        self.cause.get_or_init(|| expired_reason(self.clock.spent(), self.clock.allowance()));
        true
    }

    fn timeout(&self) -> Approximation {
        // A first attempt can also defer while a retired worker is stopping.
        self.cause.get().cloned().unwrap_or(Approximation::TimedOut)
    }
}

fn expired_reason(spent: Duration, allowance: Duration) -> Approximation {
    if spent < allowance { Approximation::Watchdog }
    else if allowance == LAST_ALLOWANCE { Approximation::Stuck }
    else { Approximation::TimedOut }
}

fn timeout_error(cause: Approximation) -> BuildError {
    if cause == Approximation::TimedOut {
        BuildError::out_of_time()
    } else {
        cause.into()
    }
}

fn timed_out(preview: Result<Arc<Mesh>, BuildError>, cause: Approximation) -> Result<Arc<Mesh>, BuildError> {
    match preview {
        Ok(mesh) => Ok(settled(mesh, cause)),
        Err(_) => Err(timeout_error(cause)),
    }
}

impl MeshEngine {
    /// Build only with the historical mesh evaluator.
    pub fn mesh_only() -> Self { Self { exact: None, ..Self::new() } }

    /// For feature commands that need a usable body before committing the edit.
    pub fn for_command() -> Self {
        let mut engine = Self { preview_first: true, ..Self::new() };
        if let Some(exact) = &mut engine.exact { exact.reuse_kept = true; }
        engine
    }

    /// Only the named stock underneath a settled, additive Rib may supply references.
    fn inherit_rib_references(
        &mut self,
        solid: &Solid,
        mesh: &mut Arc<Mesh>,
        deadline: &BuildBudget,
        stop: &dyn Fn() -> bool,
    ) -> Result<(), BuildError> {
        if deadline.expired() {
            return Ok(());
        }
        let Some((stock, frame, thickness)) = crate::rib::references::stock(solid) else {
            return Ok(());
        };
        if let Refinement::Ready(input) = self.exact_until(&stock, stop, deadline, false)? {
            crate::rib::references::inherit(Arc::make_mut(mesh), &input, frame, thickness, &|| {
                stop() || deadline.expired()
            });
        }
        check_cancelled(stop)
    }

    fn exact_until(&mut self, solid: &Solid, stop: &dyn Fn() -> bool, deadline: &BuildBudget, extrusion_next_faces: bool) -> Result<Refinement,BuildError> {
        let Some(exact) = &mut self.exact else { return Ok(Refinement::Unsupported(None)); };
        #[cfg(test)]
        if let Some((end, _)) = self.forced_end.clone().filter(|_| solid.any_node(|s| matches!(s, Solid::Chamfer { .. }))) {
            return Ok(Refinement::Unsupported(Some(end)));
        }
        check_cancelled(stop)?;
        while self.retired_wait.as_ref().is_some_and(|waiting| waiting.load(std::sync::atomic::Ordering::Acquire)) {
            if deadline.clock.allowance() <= FIRST_ALLOWANCE || deadline.expired() { return Ok(Refinement::TimedOut); }
            check_cancelled(stop)?;
            std::thread::sleep(Duration::from_millis(5));
        }
        self.retired_wait = None;
        let long = self.long_build.clone().filter(|_| deadline.clock.allowance() > self.first_allowance);
        let first = self.first_allowance;
        let bounded_stop = || {
            if let Some(notice) = long.as_ref().filter(|_| deadline.clock.spent() >= first) { notice(); }
            stop() || deadline.expired()
        };
        #[cfg(feature = "testtime")]
        let timing = crate::testtime::Attempt::begin(&deadline.clock);
        let result = deadline.clock.run(|| attempt_exact(|| {
            let out = exact.build(solid, self.batch, &bounded_stop, extrusion_next_faces);
            deadline.finish_attempt();
            out
        }, stop));
        let expired = deadline.expired();
        let timed_out = exact.timed_out() || (expired && stopped_for_time(&result));
        #[cfg(feature = "testtime")]
        {
            let flags = [extrusion_next_faces, exact.reuse_kept, exact.exchange_steps.is_some()];
            let (mesh, kind, error) = match &result {
                _ if timed_out => (None, "timeout", None),
                Ok(Refinement::Ready(mesh)) => (Some(mesh.as_ref()), "ok", None),
                Ok(Refinement::Unsupported(Some(why))) if why.given_up().is_some() => (None, "timeout", None),
                Ok(Refinement::Unsupported(_)) => (None, "unsupported", None),
                Ok(Refinement::TimedOut) => (None, "timeout", None),
                Err(e) if matches!(e.kind, crate::BuildErrorKind::Cancelled) => (None, "cancelled", None),
                Err(e) if e.gave_up_for_time() => (None, "timeout", None),
                Err(e) => (None, "error", Some(e)),
            };
            timing.finish(&deadline.clock, solid, flags, mesh, kind, error);
        }
        if timed_out {
            self.retired_wait = Some(exact.retire());
            *exact = crate::exact::Exact::default();
            exact.reuse_kept = self.preview_first;
            check_cancelled(stop)?;
            return Ok(Refinement::TimedOut);
        }
        result
    }

    /// The triangles standing in for a recipe whose exact build refused a Chamfer at Size:
    /// every Chamfer in it cut on its stock's exact triangles where the kernel builds that
    /// stock (decision N-630).
    fn exact_stock_preview(&mut self, solid: &Solid, why: Option<&Approximation>, stop: &dyn Fn() -> bool) -> Result<Arc<Mesh>,BuildError> {
        self.exact_stock_chamfer = true;
        self.as_before_built = false;
        self.at_size_built = false;
        self.as_before_allowed = as_before_offered(why);
        let built = self.build_preview(solid, stop);
        self.exact_stock_chamfer = false;
        self.as_before_allowed = false;
        match built {
            // Link 4 of the chain of N-640 ([`chamfer_chain`]): where neither the triangles at
            // Size nor the kernel's build as `main` makes it can be made, the body is built as
            // `main` builds it where its exact build fails, all in triangles.
            Err(e) if !matches!(e.kind, crate::BuildErrorKind::Cancelled) && !stop() => {
                self.as_before_built = false;
                self.at_size_built = false;
                self.build_preview(solid, stop)
            }
            built => built,
        }
    }

    /// The reason a body [`exact_stock_preview`] built is shown with. After a refusal at Size
    /// ([`CHAMFER_SIZE_REFUSALS`]): the kernel's refusal (`why`), or [`CHAMFER_AS_BEFORE`] where
    /// a Chamfer was built as `main` builds it. After any other end of the exact build
    /// (decision N-663): why the exact body was not taken, and what was built instead
    /// ([`chain_words`]); where the chain built nothing of its own (link 4), `why` as before.
    fn chain_reason(&self, why: Option<Approximation>) -> Option<Approximation> {
        let refused = chamfer_size_refusal(why.as_ref());
        match why {
            _ if refused && self.as_before_built => Some(Approximation::FinishDetail(CHAMFER_AS_BEFORE.into())),
            Some(cause) if !refused && (self.as_before_built || self.at_size_built) => {
                Some(Approximation::Explained(chain_words(&cause, self.as_before_built).into()))
            }
            why => why,
        }
    }

    /// `stock`'s exact triangles, for a Chamfer on it, when [`exact_stock_preview`] asks, with
    /// what the kernel's placements of it rounded, per unit of its area (`exact.rs`'s
    /// `moved_through`, N-650, round 5 of `shellwalls1`).
    fn exact_stock(&mut self, stock: &Solid, stop: &dyn Fn() -> bool) -> Result<Option<(Arc<TriMesh>, f64)>, BuildError> {
        if !self.exact_stock_chamfer { return Ok(None); }
        let Some(exact) = &mut self.exact else { return Ok(None) };
        exact.triangles_moved(stock, stop)
    }

    /// The runs a Chamfer on `stock` picked at `edges` finishes on the exact stock.
    fn chamfer_run(&mut self, stock: &Solid, edges: &[P3], size: f64, stop: &dyn Fn() -> bool) -> Result<Option<crate::exact::ChamferRun>, BuildError> {
        let Some(exact) = &mut self.exact else { return Ok(None) };
        exact.chamfer_run(stock, edges, size, stop)
    }

    /// The Chamfer of `run` built by the kernel as `main` builds it.
    fn chamfer_as_before(&mut self, run: &crate::exact::ChamferRun, size: f64, stop: &dyn Fn() -> bool) -> Result<Option<crate::exact::ChamferAsBefore>, BuildError> {
        let Some(exact) = &mut self.exact else { return Ok(None) };
        exact.chamfer_as_before(run, size, stop)
    }

    fn build_preview(&mut self, solid: &Solid, stop: &dyn Fn() -> bool) -> Result<Arc<Mesh>,BuildError> {
        #[cfg(feature = "testtime")]
        let _phase = crate::testtime::span(crate::testtime::Phase::Mesh);
        let mut repaired_hole = None;
        let built = guarded(|| {
            let mut graph = csg::Graph::new();
            let mut picks = BuildPicks::default();
            let root = lower(&mut graph, solid, self, stop, &mut picks)?;
            repaired_hole = picks.repaired_hole;
            self.as_before_built |= picks.as_before;
            self.at_size_built |= picks.at_size;
            self.asked.extend(graph.nodes.iter().map(|node| node.key));
            let row = picks.hole_row.filter(|_| solid.is_hole_row());
            let has_copies = solid.has_feature_copies();
            // Identical triangles can come from drawn lines or from tangent legs.
            let tangent = picks.tangent;
            let tangent_key = [tangent.volume, tangent.area, tangent.centre].map(f64::to_bits);
            let key = (graph.node(root).key, picks.shells, row, solid.combination(), has_copies, picks.spread.key(), tangent_key);
            if let Some((mesh, asked)) = self.meshes.get_mut(&key) {
                *asked = self.batch;
                return Ok(mesh.clone());
            }
            let mut triangles = self.evaluator.mesh(&graph, root, Some(stop)).map_err(|e| build_error(&graph, e))?;
            if stop() {
                return Err(BuildError::cancelled());
            }
            if !picks.kernel_normals.is_empty() && triangles.exact_normals().is_none() {
                // A feature after a Chamfer cut on the kernel's triangles dropped their normals.
                crate::exact::with_kernel_normals(&picks.kernel_normals, Arc::make_mut(&mut triangles), true);
            }
            let native_box = crate::topology::rounded_box_node(&graph, root)
                .map(|id| self.evaluator.mesh(&graph, id, Some(stop)))
                .transpose()
                .map_err(|e| build_error(&graph, e))?;
            if stop() { return Err(BuildError::cancelled()); }
            let mut mesh = display_mesh_with_box(&triangles, native_box.as_deref())?;
            mesh.hole_row = row;
            mesh.finish_runs = std::mem::take(&mut picks.finish_runs);
            if let Some(facets) = &mut mesh.facets {
                facets.tangent = tangent;
                facets.finish = picks.spread;
            }
            if let (Some((mode, _)), Some((joined, base, tools))) = (solid.combination(), picks.combination) {
                let stock = self.evaluator.mesh(&graph,base,Some(stop)).map_err(|e|build_error(&graph,e))?;
                let mut volumes = vec![f64::NAN; tools.len()+1];
                volumes[0] = makepad_csg_mesh::volume::mesh_volume(&stock).abs();
                volumes[tools.len()] = makepad_csg_mesh::volume::mesh_volume(&triangles).abs();
                let mut bounds = stock.bounding_box();
                if mode == BoolMode::Union && tools.len() > 1 {
                    for (i,pieces) in tools.iter().enumerate() {
                        let mut tool_bounds = makepad_csg_math::BBox3d::empty();
                        for &piece in pieces {
                            let body = self.evaluator.mesh(&graph,piece,Some(stop)).map_err(|e|build_error(&graph,e))?;
                            tool_bounds = tool_bounds.union(body.bounding_box());
                        }
                        // A tool that extends the bounds necessarily adds material.
                        if bounds.contains(tool_bounds.min) && bounds.contains(tool_bounds.max) {
                            for count in [i,i+1] {
                                if volumes[count].is_finite() { continue; }
                                let prefix = push(&mut graph,csg::Op::Boolean {mode:csg::BoolMode::Union,a:base,b:tools[..count].concat()})?;
                                let partial = self.evaluator.mesh(&graph,prefix,Some(stop)).map_err(|e|build_error(&graph,e))?;
                                volumes[count] = makepad_csg_mesh::volume::mesh_volume(&partial).abs();
                            }
                        }
                        bounds = bounds.union(tool_bounds);
                    }
                }
                let mut report = crate::CombinationReport::measured(mode, &volumes, false);
                if mode == BoolMode::Union {
                    let result = self.evaluator.mesh(&graph, joined, Some(stop)).map_err(|e| build_error(&graph, e))?;
                    report.separate_pieces = crate::combination::loose_copies(solid, &result, || Ok(stock), |tool| {
                        let id = lower(&mut graph, tool, self, stop, &mut BuildPicks::default())?;
                        self.evaluator.mesh(&graph, id, Some(stop)).map_err(|e| build_error(&graph, e))
                    })?;
                } else {
                    report.split_pieces = crate::combination::split_pieces(&triangles, || Ok(stock))?;
                }
                if has_copies {
                    let operation = if mode == BoolMode::Union { csg::BoolMode::Union } else { csg::BoolMode::Difference };
                    report.ineffective_copy = crate::combination::ineffective_copy(
                        solid, base, volumes[0], false, |base, tool| {
                            check_cancelled(stop).ok()?;
                            let parts = lower_tool(&mut graph, tool, operation, self, stop, &mut BuildPicks::default()).ok()?;
                            let result = push(&mut graph, csg::Op::Boolean { mode: operation, a: base, b: parts }).ok()?;
                            let body = self.evaluator.mesh(&graph, result, Some(stop)).ok()?;
                            let volume = makepad_csg_mesh::volume::mesh_volume(&body).abs();
                            Some((result, volume))
                        },
                    );
                }
                mesh.combination = Some(report);
            }
            let mesh = Arc::new(mesh);
            self.meshes.insert(key, (mesh.clone(), self.batch));
            Ok(mesh)
        });
        let built = built.map(|mut m| {
            if repaired_hole.is_some() { Arc::make_mut(&mut m).repaired_hole_entry = repaired_hole; }
            m
        });
        match built {
            Ok(mesh) if !crate::exact::enabled() && matches!(solid,Solid::Tagged { .. }) => {
                let axes = solid.item_frames();
                if axes == mesh.item_frames { return Ok(mesh); }
                let mut local = (*mesh).clone();
                local.item_frames = axes;
                Ok(Arc::new(local))
            }
            Ok(mesh) => Ok(mesh),
            Err(Failed::Error(error)) => Err(error),
            Err(Failed::Panic(error)) => {
                // The kernel stopped half way: do not trust what it left behind.
                self.evaluator = evaluator();
                Err(error)
            }
        }
    }

    fn build_named(&mut self, solid: &Solid, verified_preview: Option<Arc<Mesh>>, allowance: Duration, stop: &dyn Fn() -> bool) -> Result<Arc<Mesh>,BuildError> {
        let deadline = BuildBudget::new(allowance);
        self.build_named_with_budget(solid, verified_preview, &deadline, stop)
    }

    fn build_named_with_budget(&mut self, solid: &Solid, verified_preview: Option<Arc<Mesh>>, deadline: &BuildBudget, stop: &dyn Fn() -> bool) -> Result<Arc<Mesh>,BuildError> {
        let mut prepared = solid.clone();
        let mut bindings = crate::bindings::Bindings::default();
        let mut timed_out = false;
        let mut reason = None;
        let for_command = self.preview_first;
        let mut exact = |s: &Solid, input: crate::bindings::ResolveInput<'_>| {
            if matches!(input, crate::bindings::ResolveInput::Facets) {
                return self.build_preview(s, stop).map(Some);
            }
            if let crate::bindings::ResolveInput::MaterialVolume(out) = input {
                let cancel = || stop() || deadline.expired();
                let worker = self.exact.as_ref().expect("named build has exact engine");
                let volume = deadline.clock.run(|| worker.material_volume(s, &cancel));
                check_cancelled(&cancel)?;
                out.set(volume.ok().filter(|v| v.is_finite() && *v >= 0.));
                return Ok(None);
            }
            if let crate::bindings::ResolveInput::Seat(ring, out) = input {
                let cancel = || stop() || deadline.expired();
                let worker = self.exact.as_ref().expect("named build has exact engine");
                out.set(deadline.clock.run(|| worker.seat(s, ring, &cancel))?);
                return Ok(None);
            }
            if let crate::bindings::ResolveInput::DrillLines(axes, out) = input {
                let cancel = || stop() || deadline.expired();
                let worker = self.exact.as_ref().expect("named build has exact engine");
                *out.borrow_mut() = deadline.clock.run(|| worker.drill_lines(s, axes.to_vec(), &cancel))?;
                return Ok(None);
            }
            match self.exact_until(s, stop, deadline, matches!(input, crate::bindings::ResolveInput::ExtrusionNext))? {
                Refinement::Ready(mesh) => Ok(Some(mesh)),
                Refinement::Unsupported(why) => {
                    if matches!(input, crate::bindings::ResolveInput::Bounds) {
                        return self.build_preview(s, stop).map(Some);
                    }
                    reason = why;
                    if matches!(input, crate::bindings::ResolveInput::SketchPlane | crate::bindings::ResolveInput::HoleReferences)
                        && crate::rib::references::stock(s).is_some() {
                        let mut mesh = self.build_preview(s, stop)?;
                        self.inherit_rib_references(s, &mut mesh, deadline, stop)?;
                        if mesh.has_reference_geometry() { return Ok(Some(mesh)); }
                    }
                    Ok(None)
                },
                Refinement::TimedOut => { timed_out = true; Ok(None) }
            }
        };
        let resolve = bindings.prepare(&mut prepared, &[], &|| stop() || deadline.expired(), &mut exact);
        // A command resolves its names (on the bodies already kept) and is checked on the
        // triangle preview; its exact body is the display worker's business (N-088).
        let command = resolve.is_ok() && for_command;
        let final_build = if command { Ok(None) } else {
            resolve.and_then(|()| exact(&prepared, crate::bindings::ResolveInput::Exact))
        };
        let worker_timed_out = self.exact.as_ref().is_some_and(crate::exact::Exact::timed_out);
        if worker_timed_out {
            if let Some(exact) = &mut self.exact {
                self.retired_wait = Some(exact.retire());
                *exact = crate::exact::Exact::default();
                exact.reuse_kept = self.preview_first;
            }
        }
        let resolve_timed_out = worker_timed_out || matches!(
            &final_build,
            Err(e) if e.gave_up_for_time()
                || (matches!(e.kind, crate::BuildErrorKind::Cancelled) && deadline.expired() && !stop())
        );
        timed_out |= resolve_timed_out;
        let result = match final_build {
            Ok(None) if command => match self.build_preview(&prepared, stop) {
                Ok(mesh) => mesh,
                Err(e) if matches!(e.kind, crate::BuildErrorKind::Cancelled) || stop() => return Err(e),
                // What the triangles cannot build, the kernel may.
                Err(e) => match self.exact_until(&prepared, stop, deadline, false)? {
                    Refinement::Ready(mesh) => mesh,
                    Refinement::TimedOut => return Err(timeout_error(deadline.timeout())),
                    Refinement::Unsupported(why) if chamfer_chain_entry(&prepared, why.as_ref()) => {
                        let mesh = self.exact_stock_preview(&prepared, why.as_ref(), stop).map_err(|e| approximation::finish_error(e, why.as_ref()))?;
                        reason = self.chain_reason(why);
                        mesh
                    }
                    Refinement::Unsupported(why) => return Err(approximation::finish_error(e, why.as_ref())),
                },
            },
            Ok(Some(mesh)) => mesh,
            Ok(None) if !timed_out && chamfer_chain_entry(&prepared, reason.as_ref()) => {
                let mesh = self.exact_stock_preview(&prepared, reason.as_ref(), stop).map_err(|e| approximation::finish_error(e, reason.as_ref()))?;
                reason = self.chain_reason(reason);
                mesh
            }
            Ok(None) => verified_preview
                .filter(|_| !bindings.placed_sketch && bindings.hole_counts.is_empty())
                .map_or_else(|| self.build_preview(&prepared, stop), Ok)
                .map_err(|e| {
                    if !matches!(e.kind, crate::BuildErrorKind::Cancelled) && timed_out && !stop() {
                        timeout_error(deadline.timeout())
                    } else {
                        approximation::finish_error(e, reason.as_ref())
                    }
                })?,
            Err(e) if resolve_timed_out || (!matches!(e.kind, crate::BuildErrorKind::Cancelled) && timed_out && !stop()) => {
                return verified_preview.map(|m| settled(m, deadline.timeout())).ok_or_else(|| timeout_error(deadline.timeout()))
            }
            Err(e) => return Err(e),
        };
        let mut result = result;
        if !result.exact && !timed_out {
            self.inherit_rib_references(&prepared, &mut result, deadline, stop)?;
        }
        let mut mesh = (*result).clone();
        if !mesh.exact {
            if timed_out { reason = Some(deadline.timeout()); }
            if let Some(why) = reason { mesh.approximation = std::sync::OnceLock::from(why); }
        }
        if let Some(entry) = bindings.repaired_hole_entry { mesh.repaired_hole_entry = Some(entry); }
        mesh.sketch_frame = bindings.sketch_frame;
        mesh.sketch_edges = bindings.sketch_edges;
        mesh.sketch_face_fill = bindings.sketch_face_fill;
        mesh.sketch_error = bindings.sketch_error;
        mesh.sketch_geometry = bindings.sketch_geometry;
        mesh.projected_miss = bindings.projected_miss;
        mesh.edge_pattern_axes = bindings.edge_pattern_axes;
        mesh.referenced_revolves = bindings.referenced_revolves;
        mesh.captured = bindings.captured;
        mesh.hole_command_input = bindings.hole_command_input;
        mesh.left_out = bindings.left_out;
        mesh.hole_counts = bindings.hole_counts;
        mesh.unheld_ends = bindings.unheld_ends;
        mesh.resolved = bindings.hints;
        Ok(Arc::new(mesh))
    }

    /// The exact body of `solid` with `allowance` of CPU time, or the reason it is not
    /// exact: for a command-line tool or a test that must have the exact answer and measures
    /// it in CPU time (N-078). The display worker begins with [`FIRST_ALLOWANCE`].
    pub fn build_within(&mut self, solid: &Solid, allowance: Duration) -> Result<Arc<Mesh>,BuildError> {
        #[cfg(test)]
        if let Some(mesh) = crate::final_answers::replacement() { return Ok(mesh); }
        if self.exact.is_none() { return self.build_cancellable(solid, &|| false); }
        if solid.needs_pick_resolution() {
            return self.build_named(solid,None,allowance,&|| false);
        }
        let preview = self.build_preview(solid, &|| false);
        self.refine_for(solid, preview, allowance, &|| false)
    }

    pub(crate) fn refine(&mut self, solid: &Solid, preview: Result<Arc<Mesh>,BuildError>, stop: &dyn Fn() -> bool) -> Result<Arc<Mesh>,BuildError> {
        self.refine_for(solid, preview, FIRST_ALLOWANCE, stop)
    }

    pub(crate) fn refine_for(&mut self, solid: &Solid, preview: Result<Arc<Mesh>,BuildError>, allowance: Duration, stop: &dyn Fn() -> bool) -> Result<Arc<Mesh>,BuildError> {
        let deadline = BuildBudget::new(allowance);
        self.refine_with_budget(solid, preview, &deadline, stop)
    }

    fn refine_with_budget(&mut self, solid: &Solid, preview: Result<Arc<Mesh>,BuildError>, deadline: &BuildBudget, stop: &dyn Fn() -> bool) -> Result<Arc<Mesh>,BuildError> {
        let started = trace_start();
        if self.exact.is_some() && solid.needs_pick_resolution() {
            let mesh = self.build_named_with_budget(solid, preview.ok(), deadline, stop)?;
            trace(&mesh, started);
            return Ok(mesh);
        }
        match self.exact_until(solid, stop, deadline, false)? {
            Refinement::Ready(mesh) => { trace(&mesh, started); Ok(mesh) }
            Refinement::Unsupported(Some(reason)) => {
                let chain = chamfer_chain_entry(solid, Some(&reason));
                let preview = if chain { self.exact_stock_preview(solid, Some(&reason), stop) } else { preview };
                let mut mesh = preview.map_err(|e| approximation::finish_error(e, Some(&reason)))?;
                let reason = if chain { self.chain_reason(Some(reason.clone())).unwrap_or(reason) } else { reason };
                self.inherit_rib_references(solid, &mut mesh, deadline, stop)?;
                Ok(settled(mesh, reason))
            },
            Refinement::Unsupported(None) => preview,
            Refinement::TimedOut => timed_out(preview, deadline.timeout()),
        }
    }

    pub(crate) fn named_preview(&mut self, solid: &Solid, hints: &[crate::bindings::Hint], stop: &dyn Fn() -> bool) -> Result<Arc<Mesh>, BuildError> {
        let mut prepared = solid.clone();
        let mut bindings = crate::bindings::Bindings::default();
        bindings.prepare(&mut prepared, hints, stop, &mut |source, input| {
            use crate::bindings::ResolveInput::*;
            match input {
                RadialHole => return Ok(crate::exact::kept::find(source)),
                Seat(..) | DrillLines(..) | Exact | HoleReferences | ExtrusionNext => return Err(BuildError::new("Checking the named face or edge.")),
                MaterialVolume(_) => return Ok(None),
                Bounds | Facets => return self.build_preview(source, stop).map(Some),
                SketchPlane => {}
            }
            // A composite may have several parallel faces with different owners. Wait for exact.
            let mut primitive = source;
            while let Solid::Tagged {solid,..} | Solid::Placed {solid,..} = primitive { primitive = solid; }
            if !matches!(primitive,Solid::Box {..}|Solid::Cylinder {..}|Solid::Extrude {..}) { return Ok(None); }
            let mut mesh = self.build_preview(source, stop)?;
            Arc::make_mut(&mut mesh).item_frames = source.item_frames();
            Ok(Some(mesh))
        })?;
        let mut result = self.build_preview(&prepared, stop)?;
        if bindings.sketch_frame.is_some() { Arc::make_mut(&mut result).sketch_frame = bindings.sketch_frame; }
        let mesh = Arc::make_mut(&mut result);
        mesh.hole_counts = bindings.hole_counts;
        mesh.left_out = bindings.left_out;
        Ok(result)
    }

    /// An engine with nothing built yet.
    pub fn new() -> MeshEngine {
        MeshEngine {
            exact: crate::exact::enabled().then(crate::exact::Exact::default),
            preview_first: false,
            retired_wait: None,
            long_build: None,
            first_allowance: FIRST_ALLOWANCE,
            evaluator: evaluator(),
            meshes: HashMap::new(),
            asked: HashSet::new(),
            batch: 0,
            shells: HashMap::new(),
            exact_stock_chamfer: false,
            as_before_built: false,
            at_size_built: false,
            as_before_allowed: false,
            #[cfg(test)]
            forced_end: None,
        }
    }
}

fn evaluator() -> csg::Evaluator {
    let mut evaluator = csg::Evaluator::new();
    evaluator.tolerance = crate::sketch::tolerance();
    evaluator
}

impl Default for MeshEngine {
    fn default() -> MeshEngine {
        MeshEngine::new()
    }
}

impl Engine for MeshEngine {
    fn build(&mut self, solid: &Solid) -> Result<Arc<Mesh>, BuildError> {
        self.build_cancellable(solid, &|| false)
    }

    fn build_cancellable(&mut self, solid: &Solid, stop: &dyn Fn() -> bool) -> Result<Arc<Mesh>, BuildError> {
        if self.exact.is_none() && solid.any_node(|s| matches!(s, Solid::Holes { picks,seed,layout,.. } if layout.needs_placement(*seed,picks)) || matches!(s,Solid::DeferredRepeat { .. } | Solid::OnPlane(_) | Solid::OnFace(_) | Solid::SketchHoles(_) | Solid::RadialHole(_) | Solid::HoleToNext(_) | Solid::ExtrudeUntil { .. })) {
            return self.named_preview(solid, &[], stop);
        }
        let started = trace_start();
        if self.exact.is_some() && solid.needs_pick_resolution() {
            let mut answer = self.build_named(solid, None, self.first_allowance, stop);
            // The display has a separate refinement stage. A caller of build
            // needs that same final measurement before using the drilled part.
            let unfinished = match &answer {
                Ok(mesh) => mesh.exact_given_up().is_some(),
                Err(error) => error.gave_up_for_time(),
            };
            if unfinished && !stop()
                && solid.any_node(|s| matches!(s, Solid::Hole { .. } | Solid::Holes { .. }
                    | Solid::SketchHoles(_) | Solid::RadialHole(_))) {
                answer = self.build_named(solid, None, LAST_ALLOWANCE, stop);
            }
            let mesh = answer?;
            trace(&mesh,started);
            return Ok(mesh);
        }
        let deadline = BuildBudget::new(FIRST_ALLOWANCE);
        let refinement = if self.preview_first { Refinement::Unsupported(None) } else { self.exact_until(solid, stop, &deadline, false)? };
        if let Refinement::Ready(mesh) = refinement {
            trace(&mesh, started);
            return Ok(mesh);
        }
        let preview = match &refinement {
            Refinement::Unsupported(why) if chamfer_chain_entry(solid, why.as_ref()) => self.exact_stock_preview(solid, why.as_ref(), stop),
            _ => self.build_preview(solid, stop),
        };
        let refinement = match refinement {
            Refinement::Unsupported(why) if chamfer_chain_entry(solid, why.as_ref()) && preview.is_ok() => Refinement::Unsupported(self.chain_reason(why)),
            refinement => refinement,
        };
        match preview {
            Ok(mut mesh) => {
                let mesh = match refinement {
                    Refinement::Unsupported(Some(reason)) => {
                        self.inherit_rib_references(solid, &mut mesh, &deadline, stop)?;
                        settled(mesh, reason)
                    },
                    Refinement::TimedOut => settled(mesh, deadline.timeout()),
                    _ if !crate::exact::enabled() => settled(mesh, Approximation::MeshOnly),
                    _ => mesh,
                };
                trace(&mesh, started);
                Ok(mesh)
            }
            Err(e) if !matches!(e.kind, crate::BuildErrorKind::Cancelled) && matches!(refinement, Refinement::TimedOut) && !stop() => Err(timeout_error(deadline.timeout())),
            Err(e) if self.preview_first => self.refine(solid, Err(e), stop),
            Err(e) if let Refinement::Unsupported(why) = refinement => Err(approximation::finish_error(e, why.as_ref())),
            Err(e) => Err(e),
        }
    }

    fn begin_batch(&mut self) {
        self.batch += 1;
        let oldest = self.batch.saturating_sub(KEEP_BATCHES);
        if let Some(exact) = &mut self.exact { exact.retain(oldest); }
        self.shells.retain(|_, (_, asked, _)| *asked >= oldest);
        self.meshes.retain(|_, (_, asked)| *asked >= oldest);
        // The evaluator keeps what the last batch asked for, and anything else for a few rounds.
        self.evaluator.keep(std::mem::take(&mut self.asked));
        self.evaluator.begin();
    }
}

/// An unwinding exact call and a reported failure both restart the whole recipe.
fn attempt_exact(build: impl FnOnce() -> Result<Arc<Mesh>, BuildError>, stop: &dyn Fn() -> bool)
    -> Result<Refinement, BuildError>
{
    match guarded(build) {
        Ok(mesh) => Ok(Refinement::Ready(mesh)),
        Err(Failed::Error(e)) if matches!(e.kind, crate::BuildErrorKind::Cancelled) => Err(BuildError::cancelled()),
        Err(Failed::Error(e)) if e.feature_refusal().is_some() => Err(e),
        Err(failure) => {
            check_cancelled(stop)?;
            let (e, reason) = match failure {
                Failed::Error(e) => { let why = approximation::checked_error(&e); (e, why) }
                Failed::Panic(e) => (e, Approximation::Panicked),
            };
            if std::env::var_os("SOLID_ENGINE_TRACE").is_some() {
                eprintln!("[solid-engine] mesh fallback: {e}");
            }
            Ok(Refinement::Unsupported(Some(reason)))
        }
    }
}

/// Whether `result` from an exact attempt gave up for time or was cancelled, rather than
/// returning a finished exact body, a refusal with a reason, or an input error (N-475, T(a)).
fn stopped_for_time(result: &Result<Refinement, BuildError>) -> bool {
    match result {
        Ok(Refinement::TimedOut) => true,
        Ok(Refinement::Unsupported(Some(why))) => why.given_up().is_some(),
        Err(e) => matches!(e.kind, crate::BuildErrorKind::Cancelled) || e.gave_up_for_time(),
        _ => false,
    }
}

fn trace_start() -> Option<(std::time::Instant, u64)> {
    std::env::var_os("SOLID_ENGINE_TRACE").map(|_| (std::time::Instant::now(), makepad_csg_brep_model::cost::process_cpu()))
}

fn trace(mesh: &Mesh, started: Option<(std::time::Instant, u64)>) {
    if let Some((started, cpu)) = started {
        let backend = if mesh.exact { "exact" } else { "mesh" };
        let cpu = makepad_csg_brep_model::cost::process_cpu().saturating_sub(cpu);
        eprintln!("[solid-engine] {backend} volume={:.3} triangles={} time_ms={:.3} process_cpu_ms={:.1}",
            mesh.volume, mesh.indices.len()/3, started.elapsed().as_secs_f64()*1000., cpu as f64 / 1e6);
    }
}

/// Describe a failed operation in the app's terms, including failures inside another operation.
fn build_error(graph: &csg::Graph, failure: csg::Failure) -> BuildError {
    if let csg::Op::Boolean { mode, .. } = &graph.node(failure.node).op {
        if failure.message == format!("the {} is empty", failure.op) {
            let message = match mode {
                csg::BoolMode::Union => "The union is empty.",
                csg::BoolMode::Difference => "The cut removes the entire base body.",
                csg::BoolMode::Intersection => "The intersection is empty because the bodies share no volume.",
            };
            return BuildError::empty_result(message);
        }
    }
    if failure.message == "cancelled" {
        return BuildError::cancelled();
    }
    match &graph.node(failure.node).op {
        csg::Op::Shell { thickness, .. } => {
            if let Some(extent) = failure.message.split("thinnest extent is ").nth(1) {
                return BuildError::new(format!(
                    "A {thickness} mm wall fills the body. Its narrowest dimension is {} mm.",
                    extent.trim_end_matches(')')
                ));
            }
            return BuildError::new(format!(
                "The body could not be hollowed with {thickness} mm walls. Try a thinner wall."
            ));
        }
        csg::Op::Hole { diameter, depth, .. } => {
            return BuildError::new(format!(
                "The {} mm diameter hole {} could not be drilled in this body.",
                diameter,
                depth.map_or_else(|| "through the body".into(), |d| format!("{d} mm deep"))
            ))
        }
        _ => {}
    }
    let message = match failure.message.as_str() {
        "a revolve sketch must stay on the +X side of its axis" => REVOLVE_AXIS_ERROR,
        "a cap of the sketch could not be triangulated" => "The sketch outline could not be filled to form a solid face.",
        reason if reason.ends_with("use a coarser cell or fewer segments") => "The body is too complex to build.",
        reason => reason,
    };
    BuildError::new(message)
}

/// How a guarded build failed.
#[derive(Debug)]
pub(crate) enum Failed {
    /// It reported an error.
    Error(BuildError),
    /// It panicked.
    Panic(BuildError),
}

/// Runs `build`, turning a panic inside it into an error.
pub(crate) fn guarded<T>(build: impl FnOnce() -> Result<T, BuildError>) -> Result<T, Failed> {
    match catch_unwind(AssertUnwindSafe(build)) {
        Ok(result) => result.map_err(Failed::Error),
        Err(_) => Err(Failed::Panic(BuildError::new("An unexpected error stopped the body from being built."))),
    }
}

pub(super) fn push(graph: &mut csg::Graph, op: csg::Op) -> Result<csg::NodeId, BuildError> {
    graph.push(op).map_err(|_| BuildError::new("A feature needs an earlier step that has not been built."))
}

pub(crate) fn check_cancelled(stop: &dyn Fn() -> bool) -> Result<(), BuildError> {
    if stop() { Err(BuildError::cancelled()) } else { Ok(()) }
}

/// Adds `solid` to `graph`, inputs first, and returns its node. Refuses input that cannot be a solid.
fn lower(
    graph: &mut csg::Graph,
    solid: &Solid,
    engine: &mut MeshEngine,
    stop: &dyn Fn() -> bool,
    picks: &mut BuildPicks,
) -> Result<csg::NodeId, BuildError> {
    if stop() { return Err(BuildError::cancelled()); }
    let op = match solid {
        Solid::Embedded(source) => csg::Op::Mesh { mesh: source.body().map_err(BuildError::new)?.preview_mesh() },
        Solid::Imported(source) => csg::Op::Mesh { mesh:source.preview_mesh() },
        Solid::DeferredRepeat { .. } => return Err(BuildError::new("The pattern needs its named edge on an exact input.")),
        Solid::Tagged { tag, solid } => {
            if tag.capture {
                let faces = match solid.as_ref() {
                    Solid::Hole { solid, at, .. } => Some((solid, std::slice::from_ref(at))),
                    Solid::Shell { solid, open, .. } if !open.is_empty() => Some((solid, open.as_slice())),
                    _ => None,
                };
                if let Some((source, entries)) = faces {
                    let input = engine.build_preview(source, stop)?;
                    for (index, pick) in entries.iter().enumerate() {
                        let face = input.flat_face_at(tag.edge_hit(index, pick.point), pick.normal)
                            .ok_or_else(|| BuildError::stale_pick("The face is no longer at the stored point. Pick it again."))?;
                        if let (Some(prior), Solid::Hole { shape, diameter, depth, at, .. }) = (tag.prior_hole(), solid.as_ref()) {
                            let at = input.replacement_entry(face as usize, Some(prior), *at);
                            picks.repaired_hole = Some(at);
                            let hole = Solid::Hole { solid: source.clone(), shape: *shape, diameter: *diameter, depth: *depth, at: at.0 };
                            return lower(graph, &hole, engine, stop, picks);
                        }
                    }
                }
            }
            let outer = picks.owner.replace(tag.item);
            let lowered = lower(graph, solid, engine, stop, picks);
            picks.owner = outer;
            return lowered;
        }
        Solid::ExtrudeUntil { .. } => return Err(BuildError::new("The extrusion end has not been resolved.")),
        Solid::OnPlane(_) | Solid::OnFace(_) => return Err(BuildError::new("The sketch plane has not been resolved.")),
        Solid::SketchHoles(_) | Solid::RadialHole(_) => return Err(BuildError::new("The hole positions have not been resolved.")),
        Solid::HoleToNext(_) => return Err(BuildError::new("Up to Next for a Hole needs an exact body.")),
        Solid::Rib { solid, path, thickness, flipped, include_stock } => {
            let stock = lower(graph, solid, engine, stop, picks)?;
            let mesh = engine.evaluator.mesh(graph, stock, Some(stop)).map_err(|e|build_error(graph,e))?;
            let tool = crate::rib::tool(&mesh, path, *thickness, *flipped, None)?;
            let prism = lower(graph, &tool.solid, engine, stop, picks)?;
            if !include_stock { return Ok(prism); }
            csg::Op::Boolean {mode:csg::BoolMode::Union, a:stock, b:vec![prism]}
        }
        Solid::Invalid(reason) => return Err(BuildError::new(reason)),
        Solid::Box { size } => {
            positive("box width (X)", size[0])?;
            positive("box height (Y)", size[1])?;
            positive("box depth (Z)", size[2])?;
            csg::Op::Box { size: *size, radius: 0.0 }
        }
        Solid::Cylinder { radius, top_radius, height } => {
            positive("cylinder radius", *radius)?;
            positive("cylinder height", *height)?;
            finite("cylinder top radius", *top_radius)?;
            if *top_radius < 0.0 {
                return Err(BuildError::new(format!("the cylinder top radius must not be negative (it is {top_radius})")));
            }
            csg::Op::Cylinder { radius: *radius, top_radius: *top_radius, height: *height, segments: ROUND_SEGMENTS }
        }
        Solid::Sphere { radius } => {
            positive("sphere radius", *radius)?;
            csg::Op::Sphere { radius: *radius, segments: ROUND_SEGMENTS, rings: CROSS_SEGMENTS }
        }
        Solid::Torus { radius, tube } => {
            positive("torus radius", *radius)?;
            positive("torus tube radius", *tube)?;
            if tube >= radius {
                return Err(BuildError::new(format!("the torus tube radius ({tube}) must be smaller than the torus radius ({radius})")));
            }
            csg::Op::Torus { radius: *radius, tube: *tube, segments: ROUND_SEGMENTS, sides: CROSS_SEGMENTS }
        }
        Solid::Sweep { profile, path } => crate::sweep::sweep(profile, path, stop, &mut picks.tangent)?,
        Solid::Loft { sections } => return crate::sections::loft(graph, sections, stop),
        Solid::Extrude { profile, plane, height, both } | Solid::DraftedExtrude { profile, plane, height, both, .. } => {
            if !height.is_finite() || *height == 0.0 {
                return Err(BuildError::new("The extrusion height must be a valid number other than zero."));
            }
            let sketch = profile.sketch_cancellable(stop)?;
            let draft = match solid {
                Solid::DraftedExtrude { draft, .. } => {
                    crate::draft::validate(&sketch, *height, *draft, stop)?;
                    *draft
                }
                _ => 0.,
            };
            let extrude = csg::Op::Extrude { sketch, plane: plane.kernel(), height: height.abs(), both: *both, draft };
            let mut scale = plane.kernel_frame_scale();
            if *height < 0. {
                let normal = crate::plane_axes(*plane).2;
                for i in 0..3 {
                    if normal[i] != 0. { scale[i] = -scale[i]; }
                }
            }
            if scale == [1.; 3] { extrude } else {
                let source = push(graph, extrude)?;
                csg::Op::Transform { source, at: [0.; 3], rotate: [0.; 3], scale }
            }
        }
        Solid::RevolveAbout { profile, plane, angle, .. } | Solid::Revolve { profile, plane, angle } => {
            if !(*angle > 0. && *angle <= 360.) {
                return Err(BuildError::new("revolve angle must be greater than zero and at most 360 degrees"));
            }
            let axis = match solid {
                Solid::RevolveAbout { axis, .. } => *axis,
                _ => [[0., 0.], [0., 1.]],
            };
            let (sketch, at, rotate, _) = profile.revolve_sketch(*plane, axis, stop)?;
            let source = push(graph, csg::Op::Revolve { sketch, angle: *angle })?;
            if at == [0.; 3] && rotate == [0.; 3] {
                return Ok(source);
            }
            // Turned about the origin and put on its axis: its corners are worked out again there.
            count_moves(graph, engine, &mut picks.spread, &[(source, placement_matrix(at, rotate), rotate != [0.; 3])], stop)?;
            csg::Op::Transform { source, at, rotate, scale: [1.; 3] }
        }
        Solid::Placed { solid, position, rotation } => {
            for (axis, (at, turn)) in ["X", "Y", "Z"].iter().zip(position.iter().zip(rotation)) {
                finite(&format!("position {axis}"), *at)?;
                finite(&format!("rotation about {axis}"), *turn)?;
            }
            let before = picks.spread;
            let normals = picks.kernel_normals.len();
            let source = lower(graph, solid, engine, stop, picks)?;
            picks.spread.turn(before, *rotation, false);
            // N-650: the body's corners are worked out again where it lands.
            if *position != [0.; 3] || *rotation != [0.; 3] {
                let body = engine.evaluator.mesh(graph, source, Some(stop)).map_err(|e| build_error(graph, e))?;
                picks.spread.moved(&body, [(placement_matrix(*position, *rotation), *rotation != [0.; 3])]);
            }
            let rows = placement_matrix(*position, *rotation);
            for kept in &mut picks.kernel_normals[normals..] { *kept = moved(kept, rows); }
            csg::Op::Transform { source, at: *position, rotate: *rotation, scale: [1.0; 3] }
        }
        Solid::Fillet { solid: body, radius: size, edges } | Solid::Chamfer { solid: body, size, edges } => {
            let round = matches!(solid, Solid::Fillet { .. });
            positive(if round { "fillet radius" } else { "chamfer size" }, *size)?;
            if !edges.iter().flatten().all(|v| v.is_finite()) {
                return Err(BuildError::new("Each edge pick needs three finite coordinates."));
            }
            if let Some(stock) = if round { None } else { engine.exact_stock(body, stop)? } {
                return chamfer_chain(graph, engine, stop, picks, body, &stock, edges, *size);
            }
            let source = lower(graph, body, engine, stop, picks)?;
            // A placed Fillet may have joined the straight pick to a round.
            let mut base = source;
            for _ in 0..graph.nodes.len() {
                if picks.extended_round == Some(base) { break; }
                let csg::Op::Transform { source: child, .. } = graph.node(base).op else { break };
                base = child;
            }
            let joined_round = !round && picks.extended_round == Some(base);
            // A finish saved on a side edge of a Loft as it was joined before stands (N-482).
            let mesh = engine.evaluator.mesh(graph, source, Some(stop)).map_err(|e| build_error(graph, e))?;
            let edges = crate::finish::carried_picks(graph, source, &mesh, body, edges, stop);
            let cut = blend_checked(graph, engine, stop, source, &edges, *size, round, joined_round)?;
            if round && cut.extended { picks.extended_round = Some(cut.node); }
            count_moves(graph, engine, &mut picks.spread, &cut.moves, stop)?;
            if cut.uncertain { picks.spread.blend(&cut.stock, &cut.result, cut.change); }
            return Ok(cut.node);
        }
        Solid::Hole { solid: body, shape, diameter, depth, .. } | Solid::Holes { solid: body, shape, diameter, depth, .. } => {
            positive("hole diameter", *diameter)?;
            if let Some(d) = depth {
                positive("hole depth", *d)?;
            }
            if let Solid::Holes { ref layout, .. } = solid {
                if let Some(passed) = &layout.passed_body { return lower(graph, passed, engine, stop, picks); }
            }
            let entries = match solid {
                Solid::Hole { at, .. } => std::slice::from_ref(at),
                Solid::Holes { picks, .. } if (1..=4096).contains(&picks.len()) => picks,
                _ => return Err(BuildError::new("A hole pattern needs 1 to 4096 entries.")),
            };
            let source = lower(graph, body, engine, stop, picks)?;
            let tools = match solid {
                Solid::Holes { layout, .. } if layout.count.is_some() => layout.cutters(*shape, *diameter)?,
                _ => {
                    let [at] = entries else { return Err(BuildError::new("The Hole row is waiting for its drill placements.")) };
                    let input = engine.evaluator.mesh(graph,source,Some(stop)).map_err(|e|build_error(graph,e))?;
                    let face = crate::finish::hole_start(&input,at.point,crate::finish::normal(*at)?)?;
                    let bounds = input.bounding_box();
                    shape.single(*diameter,*depth,*at,face,(bounds.max-bounds.min).length())?
                }
            };
            // Each cutter is built about the origin and put at its hole (N-650, round 5).
            let mut tool_moves = Vec::new();
            let mut round_tools = |parts: &[crate::hole_shape::RoundCutter]| -> Result<Vec<csg::NodeId>,BuildError> {
                if let Some(profile) = crate::hole_shape::parallel::profile(parts, stop)? {
                    let prism = push(graph, csg::Op::Extrude { sketch:profile.sketch, plane:csg::Plane::Xz,
                        height:profile.height, both:true, draft:0. })?;
                    tool_moves.push((prism, placement_matrix(profile.center, profile.rotation), profile.rotation != [0.; 3]));
                    let tool = push(graph, csg::Op::Transform { source:prism, at:profile.center, rotate:profile.rotation, scale:[1.;3] })?;
                    return Ok(vec![tool]);
                }
                parts.iter().map(|part| {
                    let node = push(graph, csg::Op::Cylinder {radius:part.bottom, top_radius:part.top,
                        height:part.height, segments:ROUND_SEGMENTS})?;
                    let rotate = part.rotation();
                    tool_moves.push((node, placement_matrix(part.center, rotate), rotate != [0.; 3]));
                    push(graph, csg::Op::Transform {source:node, at:part.center, rotate, scale:[1.;3]})
                }).collect()
            };
            let cutters = round_tools(&tools.shafts)?;
            let heads = round_tools(&tools.heads)?;
            count_moves(graph, engine, &mut picks.spread, &tool_moves, stop)?;
            let source = if heads.is_empty() {source} else {
                let seated = boolean_in_stock_frame(graph, engine, csg::BoolMode::Difference, source, &heads, &mut picks.spread, stop)?;
                check_boolean(graph, engine, csg::BoolMode::Difference, source, &heads, seated, stop)?;
                seated
            };
            picks.hole_row = Some(tools.row);
            if cutters.is_empty() { return Ok(source); }
            let drilled = boolean_in_stock_frame(graph, engine, csg::BoolMode::Difference, source, &cutters, &mut picks.spread, stop)?;
            check_boolean(graph, engine, csg::BoolMode::Difference, source, &cutters, drilled, stop)?;
            return Ok(drilled);
        }
        Solid::Shell { solid, thickness, open } => {
            crate::shell::check_cavity(solid, *thickness, open)?;
            positive("wall thickness", *thickness)?;
            let source = lower(graph, solid, engine, stop, picks)?;
            let input = engine.evaluator.mesh(graph, source, Some(stop)).map_err(|e| build_error(graph, e))?;
            let mut openings = open.iter().map(|&p| {
                crate::finish::outer_face(&input, p.point, crate::finish::normal(p)?)
            }).collect::<Result<Vec<_>, _>>()?;
            // Resolve display picks and check the wall at its destination first. Every
            // construction below (including the sampled opening union) needs the same
            // local coordinates. A world-sized weld can leave an entire cap in place.
            let stock_rounding = crate::shell::check_resolution(solid, &input, *thickness)?;
            let bounds = input.bounding_box();
            // On a displaced axis use the centre the plane solver itself uses.
            // Taking a different origin there would round those corners twice.
            let centre = (bounds.min + bounds.max) * 0.5;
            let nearest = stock_origin(&input);
            let origin = std::array::from_fn(|k| {
                if nearest[k] == 0. { 0. } else { [centre.x, centre.y, centre.z][k] }
            });
            let (source, input) = if origin == [0.; 3] {
                (source, input)
            } else {
                let at = origin.map(|x| -x);
                count_moves(graph, engine, &mut picks.spread, &[(source, placement_matrix(at, [0.; 3]), false)], stop)?;
                let local = push(graph, csg::Op::Transform { source, at, rotate: [0.; 3], scale: [1.; 3] })?;
                let body = engine.evaluator.mesh(graph, local, Some(stop)).map_err(|e| build_error(graph, e))?;
                for (_, pick) in &mut openings {
                    pick.point = std::array::from_fn(|i| pick.point[i] - origin[i]);
                }
                (local, body)
            };
            let mut turns = Vec::new();
            let shell = if let [(_, p)] = openings.as_slice() {
                crate::finish::open_shell(graph, source, *thickness, p.normal, &mut turns)?
            } else {
                push(graph, csg::Op::Shell { source, thickness: *thickness, open: csg::Open::Closed, cell: None })?
            };
            let pick: Vec<_> = open.iter().map(|p| (p.point.map(f64::to_bits), p.normal.map(f64::to_bits))).collect();
            picks.shells.extend_from_slice(&pick);
            let key = (graph.node(shell).key, pick);
            let (mesh, placed) = if let Some((mesh, last, placed)) = engine.shells.get_mut(&key) {
                *last = engine.batch;
                (mesh.clone(), *placed)
            } else {
                use crate::shell::Construction;
                let construction = crate::shell::exact_shell(
                    graph, &mut engine.evaluator, source, solid, &input, stock_rounding, *thickness, &openings, stop,
                )?;
                let mesh = match construction {
                    Construction::Direct(node) | Construction::Difference(node) | Construction::Unverified(node) => {
                        engine.evaluator.mesh(graph, node, Some(stop)).map_err(|e| crate::shell::shell_error(e, *thickness))?
                    }
                    Construction::Sampled => {
                        if openings.len() > 1 { return Err(BuildError::new("This curved multi-opening shell needs the exact kernel.")); }
                        let raw = engine.evaluator.mesh(graph, shell, Some(stop)).map_err(|e| build_error(graph, e))?;
                        Arc::new(crate::topology::tag_shell(&input, (*raw).clone(), *thickness, stop)?)
                    }
                };
                if !matches!(construction, Construction::Direct(_)) {
                    crate::shell::verify::fallback(
                        solid, &input, &mesh, *thickness, &openings, matches!(construction, Construction::Sampled), stop,
                    )?;
                }
                // A failed difference can leave the entire cap on an open skin.
                // Only a closed boundary can establish a covered opening.
                if !crate::shell::closed(&mesh) {
                    return Err(BuildError::new(crate::shell::NOT_CLOSED));
                }
                crate::shell::aperture::check(&input, &mesh, &openings, stop)?;
                crate::shell::check_volume(&input, &mesh)?;
                let placed = match construction {
                    Construction::Unverified(_) => return Err(crate::shell::unverified_corners()),
                    Construction::Direct(_) => crate::shell::placement_spread(&mesh),
                    // Turned so that its opening looks up, and back (N-650, round 5).
                    Construction::Sampled => {
                        let mut turned = Default::default();
                        count_moves(graph, engine, &mut turned, &turns, stop)?;
                        turned
                    }
                    _ => Default::default(),
                };
                engine.shells.insert(key, (mesh.clone(), engine.batch, placed));
                (mesh, placed)
            };
            picks.spread.add(placed);
            // A sampled cavity may have a straight lip through an opening
            // on a taper. Allow a band one wall wide round the opening,
            // in addition to the wall mismatch measured on the final mesh.
            if !open.is_empty() && mesh.tags.iter().any(|&tag| crate::topology::sampled_wall(tag)) {
                let bb = input.bounding_box();
                let band = 2. * (bb.max - bb.min).length() * thickness;
                picks.spread.area += band;
                // The taper leaves a wedge, from zero at the start of
                // the straight lip to at most a wall at the rim.
                picks.spread.volume += band * thickness / 2.;
            }
            let source = push(graph, csg::Op::Mesh { mesh })?;
            if origin == [0.; 3] { return Ok(source); }
            // The cached result is local. Count both translations on cache hits too.
            count_moves(graph, engine, &mut picks.spread, &[(source, placement_matrix(origin, [0.; 3]), false)], stop)?;
            csg::Op::Transform { source, at: origin, rotate: [0.; 3], scale: [1.; 3] }
        }
        Solid::Mirror { solid, plane, offset, keep } => {
            finite("mirror offset", *offset)?;
            let (plane, center) = match plane {
                Plane3::Yz => (csg::MirrorPlane::Yz, [*offset, 0., 0.]),
                Plane3::Xz => (csg::MirrorPlane::Xz, [0., *offset, 0.]),
                Plane3::Xy => (csg::MirrorPlane::Xy, [0., 0., *offset]),
            };
            let before = picks.spread;
            let normals = picks.kernel_normals.len();
            let source = lower(graph, solid, engine, stop, picks)?;
            if *keep { picks.spread.repeat(before, 2); }
            // N-650: the image's corners are worked out where it lands, 2 c - x (in a plane
            // through the origin that is - x, which rounds nothing).
            let k = match plane { csg::MirrorPlane::Yz => 0, csg::MirrorPlane::Xz => 1, csg::MirrorPlane::Xy => 2 };
            if center[k] != 0. {
                let body = engine.evaluator.mesh(graph, source, Some(stop)).map_err(|e| build_error(graph, e))?;
                let mut image = [[1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., 0.]];
                image[k][k] = -1.;
                image[k][3] = 2. * center[k];
                picks.spread.moved(&body, [(image, false)]);
            }
            let mut rows = [[1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., 0.]];
            let axis = match &plane { csg::MirrorPlane::Yz => 0, csg::MirrorPlane::Xz => 1, csg::MirrorPlane::Xy => 2 };
            rows[axis][axis] = -1.;
            rows[axis][3] = 2. * center[axis];
            let images: Vec<_> = picks.kernel_normals[normals..].iter().map(|kept| moved(kept, rows)).collect();
            if !*keep { picks.kernel_normals.truncate(normals); }
            picks.kernel_normals.extend(images);
            csg::Op::Mirror { source, plane, center, keep: *keep }
        }
        Solid::Pattern { solid, step, count } => {
            step.check_grid(*count)?;
            let limit = if matches!(step, crate::PatternStep::Grid { .. }) { 4096 } else { 200 };
            if !(2..=limit).contains(count) { return Err(BuildError::new(format!("Pattern count must be from 2 to {limit}."))); }
            let before = picks.spread;
            let normals = picks.kernel_normals.len();
            let source = lower(graph, solid, engine, stop, picks)?;
            picks.spread.repeat(before, *count);
            let seeds = picks.kernel_normals[normals..].to_vec();
            for i in 1..*count {
                let (at, rotate) = step.placement(i);
                let rows = placement_matrix(at, rotate);
                picks.kernel_normals.extend(seeds.iter().map(|kept| moved(kept, rows)));
            }
            let seed = picks.spread;
            let mut copies = Vec::new();
            for i in 1..*count {
                if stop() { return Err(BuildError::cancelled()); }
                let (at, rotate) = step.placement(i);
                let mut moved = seed;
                moved.turn(before, rotate, true);
                for (span, copy) in picks.spread.span.iter_mut().zip(moved.span) { *span = span.max(copy); }
                copies.push(push(graph, csg::Op::Transform { source, at, rotate, scale: [1.; 3] })?);
            }
            // N-650, round 5: each copy's corners are worked out again where it lands, whatever
            // later stays of the copies: a copy brought back by a second Pattern after a Cut took
            // the seed away was written 7677.776 at a step of 0.001 where it is 7677.6 (review DE).
            let body = engine.evaluator.mesh(graph, source, Some(stop)).map_err(|e| build_error(graph, e))?;
            picks.spread.moved(&body, (1..*count).map(|i| {
                let (at, rotate) = step.placement(i);
                (placement_matrix(at, rotate), rotate != [0.; 3])
            }));
            let joined = push(graph, csg::Op::Boolean { mode: csg::BoolMode::Union, a: source, b: copies.clone() })?;
            check_boolean(graph, engine, csg::BoolMode::Union, source, &copies, joined, stop)?;
            return Ok(joined);
        }
        Solid::Boolean { mode, a, tools } => {
            let mode = match mode {
                BoolMode::Union => csg::BoolMode::Union,
                BoolMode::Difference => csg::BoolMode::Difference,
                BoolMode::Intersection => csg::BoolMode::Intersection,
            };
            let a = lower(graph, a, engine, stop, picks)?;
            let pieces = tools.iter().map(|tool| lower_tool(graph, tool, mode, engine, stop, picks)).collect::<Result<Vec<_>, _>>()?;
            let b = pieces.concat();
            let joined = boolean_in_stock_frame(graph, engine, mode, a, &b, &mut picks.spread, stop)?;
            check_boolean(graph, engine, mode, a, &b, joined, stop)?;
            picks.combination = Some((joined, a, pieces));
            return Ok(joined);
        }
    };
    push(graph, op)
}

// Nearest point of the stock box to zero. Leave axes already straddling zero alone.
fn stock_origin(input: &TriMesh) -> P3 {
    let bounds = input.bounding_box();
    let nearest = |lo: f64, hi: f64| lo.max(0.) + hi.min(0.);
    [nearest(bounds.min.x,bounds.max.x), nearest(bounds.min.y,bounds.max.y), nearest(bounds.min.z,bounds.max.z)]
}

/// The mesh Boolean welds vertices in the coordinates it receives. Evaluate it in
/// the stock's frame so translating a thin pad cannot merge its top with the plate. The stock
/// and every tool are taken there and the result is taken back, each worked out again where it
/// lands, and each is counted in `spread` (N-650, round 5): a Shell at the origin joined to a
/// small cube far out, taken to the cube's frame and back, was written 7677.48 at a step of 0.01
/// where it is 7677.6 once a Cut took the cube away (review DE).
fn boolean_in_stock_frame(graph: &mut csg::Graph, engine: &mut MeshEngine, mode: csg::BoolMode,
    stock: csg::NodeId, tools: &[csg::NodeId], spread: &mut crate::finish_spread::FinishSpread,
    stop: &dyn Fn() -> bool) -> Result<csg::NodeId, BuildError> {
    let input = engine.evaluator.mesh(graph, stock, Some(stop)).map_err(|e| build_error(graph,e))?;
    let origin = stock_origin(&input);
    if origin == [0.;3] {
        return push(graph, csg::Op::Boolean { mode, a: stock, b: tools.to_vec() });
    }
    let translate = |g: &mut csg::Graph, source, at| push(g, csg::Op::Transform {source, at, rotate:[0.;3], scale:[1.;3]});
    let local = origin.map(|v| -v);
    let there = placement_matrix(local, [0.; 3]);
    let taken: Vec<_> = std::iter::once(stock).chain(tools.iter().copied()).map(|n| (n, there, false)).collect();
    count_moves(graph, engine, spread, &taken, stop)?;
    let a = translate(graph, stock, local)?;
    let b = tools.iter().map(|&t| translate(graph,t,local)).collect::<Result<Vec<_>,_>>()?;
    let joined = push(graph, csg::Op::Boolean { mode, a, b })?;
    count_moves(graph, engine, spread, &[(joined, placement_matrix(origin, [0.; 3]), false)], stop)?;
    translate(graph, joined, origin)
}

/// N-650, round 5 of `shellwalls1`: a step that takes a body somewhere else has its corners
/// worked out again where it lands, and each counts where it put the body
/// ([`crate::finish_spread::FinishSpread::moved`]), whatever box a later step makes. A step that
/// leaves the body where it is counts nothing.
fn count_moves(graph: &csg::Graph, engine: &mut MeshEngine, spread: &mut crate::finish_spread::FinishSpread,
    moves: &[crate::finish::Moved], stop: &dyn Fn() -> bool) -> Result<(), BuildError> {
    const STILL: [[f64; 4]; 3] = [[1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., 0.]];
    for &(node, matrix, turned) in moves {
        if matrix == STILL {
            continue;
        }
        let body = engine.evaluator.mesh(graph, node, Some(stop)).map_err(|e| build_error(graph, e))?;
        spread.moved(&body, [(matrix, turned)]);
    }
    Ok(())
}

/// A Fillet or a Chamfer cut in triangles on the triangles of `source`, with the checks every
/// such cut is held to: what it built, before anything of it is counted ([`BuildPicks`]).
struct CheckedBlend {
    extended: bool,
    node: csg::NodeId,
    stock: Arc<TriMesh>,
    result: Arc<TriMesh>,
    change: P3,
    uncertain: bool,
    /// Every body the blend took somewhere else, and where: counted by the caller that takes
    /// the cut (N-650, round 5 of `shellwalls1`).
    moves: Vec<crate::finish::Moved>,
}

fn blend_checked(
    graph: &mut csg::Graph, engine: &mut MeshEngine, stop: &dyn Fn() -> bool,
    source: csg::NodeId, edges: &[P3], size: f64, round: bool, joined_round: bool,
) -> Result<CheckedBlend, BuildError> {
    let mesh = engine.evaluator.mesh(graph, source, Some(stop)).map_err(|e| build_error(graph, e))?;
    let blend = crate::finish::blend(graph, source, &mesh, edges, size, round, stop, joined_round)?;
    let result = engine.evaluator.mesh(graph, blend.node, Some(stop)).map_err(|e| build_error(graph, e))?;
    crate::finish::check_blend_body(&result, &blend, size, round)?;
    for step in &blend.steps {
        let stock_m = engine.evaluator.mesh(graph, step.stock, Some(stop)).map_err(|e| build_error(graph, e))?;
        let res_m = engine.evaluator.mesh(graph, step.result, Some(stop)).map_err(|e| build_error(graph, e))?;
        // Law A1 (c) (N-602): measure stock, tools and result of one step about the
        // same body-local origin, and never refuse on a volume inside its own rounding
        // noise (`1e-12 * abs_sum`, ~580x above the 1.72e-15 max error measured against
        // exact arithmetic).
        let origin = crate::finish::bbox_mid(&stock_m);
        let (stock_v, stock_abs) = crate::finish::volume_about(&stock_m, origin);
        let (res_v, res_abs) = crate::finish::volume_about(&res_m, origin);
        let mut tool_vols = Vec::with_capacity(step.tools.len());
        let mut tool_abs_sum = 0.0;
        for &t in &step.tools {
            let tm = engine.evaluator.mesh(graph, t, Some(stop)).map_err(|e| build_error(graph, e))?;
            let (v, abs_sum) = crate::finish::volume_about(&tm, origin);
            let noise = 1e-12 * abs_sum;
            if !v.is_finite() || (v <= 0. && (abs_sum == 0. || v.abs() > noise)) {
                let tool = if round { "fillet" } else { "chamfer" };
                return Err(crate::finish::mesh_finish_error(format!(
                    "The {size} mm {tool} cutter did not form a valid solid."
                )));
            }
            tool_vols.push(v);
            tool_abs_sum += abs_sum;
        }
        let step_noise = 1e-12 * (stock_abs + tool_abs_sum + res_abs);
        crate::mesh_boolean::check_volume_with_noise(
            step.mode,
            stock_v,
            &tool_vols,
            res_v,
            step_noise,
        )
        .map_err(|e| crate::finish::mesh_finish_error(e.message))?;
    }
    let change = crate::finish::check_blend_bounds(&mesh, &result, size, round)?;
    Ok(CheckedBlend { extended: blend.extended(), node: blend.node, stock: mesh, result, change, uncertain: blend.uncertain, moves: blend.moves })
}

/// The words a body built by the chain of N-640 after an end of the exact build other than a
/// refusal at Size is shown with (decision N-663): why the exact body was not taken (`cause`,
/// the end's own words), and how the Chamfer was built instead: at Size in triangles on the
/// exact body before it (link 2), or as `main` builds it (link 3, `as_before`).
pub(crate) fn chain_words(cause: &Approximation, as_before: bool) -> String {
    let built = if as_before {
        "the Chamfer is built as before: set back by less than its size where its faces meet at more than a right angle, and by more where they meet at less"
    } else {
        "the Chamfer is cut at its size in triangles on the exact body before it"
    };
    format!("The exact body was not taken ({}), so {built}.", cause.reason().trim_end_matches('.'))
}

/// The words a Chamfer built as `main` builds it is shown with ([`chamfer_chain`], link 3).
pub(crate) const CHAMFER_AS_BEFORE: &str = "The exact kernel cannot keep this Chamfer at its size along both faces, so it is built as before: set back by less than its size where its faces meet at more than a right angle, and by more where they meet at less.";

/// The chain of a Chamfer the exact kernel refused at Size (decision N-640), on `stock`, the
/// kernel's own triangles of the body before it. The first that can of:
///
/// 1. (the kernel, exact at Size: tried before this, by the exact build);
/// 2. triangles at Size on the kernel's triangles, every edge of each picked run cut along
///    its length ([`cuts_whole_run`]): a cut on fewer edges is not returned (N-630);
/// 3. the kernel's own build as `main` makes it, by the rolling-ball law, shown "about" with
///    [`CHAMFER_AS_BEFORE`] and an allowance that holds the run cut at Size
///    ([`as_before_allowance`]);
/// 4. a failure: then the caller builds the body in triangles alone, as `main` does where its
///    exact build fails.
#[allow(clippy::too_many_arguments)]
fn chamfer_chain(
    graph: &mut csg::Graph, engine: &mut MeshEngine, stop: &dyn Fn() -> bool, picks: &mut BuildPicks,
    body: &Solid, (stock, moved): &(Arc<TriMesh>, f64), edges: &[P3], size: f64,
) -> Result<csg::NodeId, BuildError> {
    let moved = *moved;
    let run = engine.chamfer_run(body, edges, size, stop)?;
    let finished = |picks: &mut BuildPicks, run: Option<&crate::exact::ChamferRun>| {
        if let (Some(owner), Some(run)) = (picks.owner, run) {
            picks.finish_runs.retain(|r| r.owner != owner);
            picks.finish_runs.push(crate::FinishRun { owner, picked: run.picked, edges: run.edges(), length: run.length() });
        }
    };
    // Link 2.
    let source = push(graph, csg::Op::Mesh { mesh: stock.clone() })?;
    #[cfg(test)]
    let passed_over = engine.forced_end.as_ref().is_some_and(|(_, over)| *over);
    #[cfg(not(test))]
    let passed_over = false;
    let failure = match blend_checked(graph, engine, stop, source, edges, size, false, false) {
        Ok(_) if passed_over => BuildError::new("Link 2 passed over (test)."),
        // Only a cut whose whole run it can check: without the run walked on the exact stock
        // it cannot say every edge is cut, and goes on to link 4 as `main` would.
        Ok(cut) if run.as_ref().is_some_and(|run| cuts_whole_run(&cut.result, run.runs(), size)) => {
            // The kernel's stock as it stands, with what its own placements rounded, and every
            // move of the cut to the stock's frame and back (N-650, round 5 of `shellwalls1`).
            picks.spread.rounded(moved, crate::finish_spread::area_and_edges(&cut.result));
            count_moves(graph, engine, &mut picks.spread, &cut.moves, stop)?;
            if cut.uncertain { picks.spread.blend(&cut.stock, &cut.result, cut.change); }
            // Cut from the kernel's triangles: give its corner normals back, here and on
            // whatever a later feature makes of it (`build_preview`, decision N-630).
            let mut result = cut.result.as_ref().clone();
            crate::exact::with_kernel_normals(std::slice::from_ref(stock), &mut result, false);
            let result = Arc::new(result);
            picks.kernel_normals.push(result.clone());
            picks.at_size = true;
            finished(picks, run.as_ref());
            return push(graph, csg::Op::Mesh { mesh: result });
        }
        Ok(_) => BuildError::new(format!("The {size} mm chamfer could not be checked to cut every edge it runs on.")),
        Err(e) if matches!(e.kind, crate::BuildErrorKind::Cancelled) || stop() => return Err(e),
        Err(e) => e,
    };
    // Link 3.
    if let Some(run) = run.as_ref().filter(|_| engine.as_before_allowed) {
        if let Some(before) = engine.chamfer_as_before(run, size, stop)? {
            picks.spread.volume += as_before_allowance(before.removed, before.angles);
            // Built by the kernel on the same stock where it stands: what the stock's own
            // placements rounded (N-650, round 5 of `shellwalls1`).
            picks.spread.rounded(moved, crate::finish_spread::area_and_edges(&before.mesh));
            picks.kernel_normals.push(before.mesh.clone());
            picks.as_before = true;
            finished(picks, Some(run));
            return push(graph, csg::Op::Mesh { mesh: before.mesh });
        }
    }
    // Link 4.
    Err(failure)
}

/// Whether `result` leaves every point of each run (`runs`, in order along each) at least a
/// tenth of `size` inside what was cut away, away from a run's two open ends: the check
/// `crates/model/tests/chamfer_runs.rs` makes of a built body, made here of the cut itself.
fn cuts_whole_run(result: &TriMesh, runs: &[Vec<P3>], size: f64) -> bool {
    use makepad_csg_math::Vec3d;
    let tree = makepad_csg_mesh::bvh::Bvh::build(result);
    let v = |p: P3| Vec3d { x: p[0], y: p[1], z: p[2] };
    runs.iter().filter(|run| run.len() >= 2).all(|run| {
        let lengths: Vec<f64> = run.windows(2).map(|w| (v(w[1]) - v(w[0])).length()).collect();
        let total: f64 = lengths.iter().sum();
        let closed = (v(run[0]) - v(run[run.len() - 1])).length() <= 1e-9 * total.max(1.);
        // Where a run ends its tool ends too, in the plane of the face it ends on.
        let margin = if closed { 0. } else { (0.3 * size).min(0.45 * total) };
        let step = (0.25 * size).max(total / 400.);
        let mut along = 0.;
        let mut next = margin;
        for (w, len) in run.windows(2).zip(&lengths) {
            while next <= along + len && next <= total - margin {
                let t = if *len > 0. { (next - along) / len } else { 0. };
                let p = v(w[0]) + (v(w[1]) - v(w[0])) * t;
                match tree.closest(p) {
                    Some((d, _, _)) if d >= 0.1 * size => {}
                    _ => return false,
                }
                next += step;
            }
            along += len;
        }
        true
    })
}

/// How far the volume of a Chamfer built by the rolling-ball law ([`chamfer_chain`], link 3)
/// can stand from the volume of the same run cut at Size along each face, given what it
/// removed and the least and most angle inside the part along its edges (radians).
///
/// In the plane normal to an edge where two flat faces meet at angle `a`, a ball of radius
/// Size sets each rail back Size / tan(a/2), so the bevel is the triangle with legs
/// Size / tan(a/2) along the faces; the bevel at Size is the triangle with legs Size, the
/// same shape (the same angle between the legs), so it is tan(a/2)^2 times its area: more
/// past a right angle, less short of one. Along the run that ratio lies between
/// T_lo = tan(least/2)^2 and T_hi = tan(most/2)^2. Two things move the run's ratio off its
/// sections': the run's own bend, where a section sweeps A (1 - kappa c) along it (c its
/// centroid from the edge, larger in the larger section), and the ends, where the bevel runs
/// on to the face it ends on, A times a distance proportional to c, which takes a further
/// factor of tan(a/2). Both are taken as moving the run at Size by up to half again of the
/// ratio, either way: R_size lies inside [T_lo R / 2, 3 T_hi R / 2] (R this build's removal).
/// The allowance is the farther of those from R, and never under the whole removal, which is
/// what the triangle routes allow (`FinishSpread::blend`): R max(1, 3/2 T_hi - 1,
/// 1 - T_lo / 2). Where every angle is past about 109.5 degrees (T > 2) the whole removal
/// does not hold the run at Size, and this does.
pub(crate) fn as_before_allowance(removed: f64, angles: (f64, f64)) -> f64 {
    let ratio = |a: f64| (0.5 * a).tan().powi(2);
    let (least, most) = (ratio(angles.0), ratio(angles.1));
    removed.abs() * (1.5 * most - 1.).max(1. - 0.5 * least).max(1.)
}

/// A Chamfer's triangles cut on the kernel's ([`BuildPicks::kernel_normals`]) moved as a
/// copy moves them (`rows`, the 3x4 matrix of a placement or a mirror): their corners and
/// their normals with them, so that the copy finds its normals too.
fn moved(mesh: &Arc<TriMesh>, rows: [[f64; 4]; 3]) -> Arc<TriMesh> {
    use makepad_csg_math::Vec3d;
    let mut out = mesh.as_ref().clone();
    let apply = |v: Vec3d, w: f64| Vec3d {
        x: rows[0][0] * v.x + rows[0][1] * v.y + rows[0][2] * v.z + rows[0][3] * w,
        y: rows[1][0] * v.x + rows[1][1] * v.y + rows[1][2] * v.z + rows[1][3] * w,
        z: rows[2][0] * v.x + rows[2][1] * v.y + rows[2][2] * v.z + rows[2][3] * w,
    };
    for v in &mut out.vertices { *v = apply(*v, 1.); }
    // A placement turns and a mirror reflects: both keep lengths, so a normal moves as a
    // direction does.
    for n in &mut out.corner_normals { *n = apply(*n, 0.); }
    Arc::new(out)
}

/// A cut's or a join's tool as the pieces the mesh boolean takes one after another
/// ([`crate::mesh_boolean::touching_pieces`]); an intersection takes its tool whole.
fn lower_tool(
    graph: &mut csg::Graph,
    tool: &Solid,
    mode: csg::BoolMode,
    engine: &mut MeshEngine,
    stop: &dyn Fn() -> bool,
    picks: &mut BuildPicks,
) -> Result<Vec<csg::NodeId>, BuildError> {
    let pieces = if mode == csg::BoolMode::Intersection { None } else { crate::mesh_boolean::touching_pieces(tool, stop)? };
    match pieces {
        Some(pieces) => pieces.iter().map(|piece| lower(graph, piece, engine, stop, picks)).collect(),
        None => Ok(vec![lower(graph, tool, engine, stop, picks)?]),
    }
}

/// Fails a cut or a join of triangles whose volume its stock and tools cannot explain
/// ([`crate::mesh_boolean::check_volume`]). The meshes are the ones the result is built from,
/// kept by the evaluator, so this costs one pass over their triangles.
fn check_boolean(
    graph: &csg::Graph,
    engine: &mut MeshEngine,
    mode: csg::BoolMode,
    stock: csg::NodeId,
    tools: &[csg::NodeId],
    result: csg::NodeId,
    stop: &dyn Fn() -> bool,
) -> Result<(), BuildError> {
    // Every volume about one origin at the stock, and the window widened by the rounding of
    // those sums (Law A1 (c), N-602): read about the model's origin, the volumes of a Pattern's
    // copies 5.5e12 mm out kept fewer digits than the window allows, and a join of a Shell
    // that holds 15,360 mm3 was refused where its stock and tools allow up to 15,359 (round 4
    // of `shellwalls1`).
    let mut mesh = |id| engine.evaluator.mesh(graph, id, Some(stop)).map_err(|e| build_error(graph, e));
    let stock = mesh(stock)?;
    let origin = crate::finish::bbox_mid(&stock);
    let mut abs_sum = 0.;
    let mut volume = |m: &TriMesh| {
        let (v, abs) = crate::finish::volume_about(m, origin);
        abs_sum += abs;
        v
    };
    let stock = volume(&stock);
    let mut tool_volumes = Vec::with_capacity(tools.len());
    for &t in tools {
        tool_volumes.push(volume(&*mesh(t)?));
    }
    let result = volume(&*mesh(result)?);
    crate::mesh_boolean::check_volume_with_noise(mode, stock, &tool_volumes, result, 1e-12 * abs_sum)
}

fn finite(what: &str, value: f64) -> Result<(), BuildError> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(BuildError::new(format!("the {what} must be finite (it is {value})")))
    }
}

fn positive(what: &str, value: f64) -> Result<(), BuildError> {
    finite(what, value)?;
    if value > 0.0 {
        Ok(())
    } else {
        Err(BuildError::new(format!("the {what} must be greater than zero (it is {value})")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Link 2 of a Chamfer's chain (decision N-640) returns its cut only where every edge of
    /// the run is cut along its length: a cube's top face bevelled on its front edge alone, or
    /// not at all, does not cut the run of its front and right edges; bevelled on both, it does.
    #[test]
    fn a_cut_on_fewer_edges_than_its_run_is_not_the_runs_cut() {
        let mut engine = MeshEngine::new();
        let cube = || Box::new(Solid::Box { size: [20.; 3] });
        let (front, right) = ([0., 10., 10.], [10., 10., 0.]);
        let runs = vec![vec![[-10., 10., 10.], [10., 10., 10.]], vec![[10., 10., 10.], [10., 10., -10.]]];
        let mut triangles = |solid: &Solid| engine.exact.as_mut().unwrap().triangles(solid, &|| false).unwrap().unwrap();
        let stock = triangles(&cube());
        let one = triangles(&Solid::Chamfer { solid: cube(), size: 2., edges: vec![front] });
        let both = triangles(&Solid::Chamfer { solid: cube(), size: 2., edges: vec![front, right] });
        assert!(!cuts_whole_run(&stock, &runs, 2.), "the stock is not cut");
        assert!(!cuts_whole_run(&one, &runs, 2.), "the front edge alone is not the run");
        assert!(cuts_whole_run(&one, &runs[..1], 2.), "the front edge alone is its own run");
        assert!(cuts_whole_run(&both, &runs, 2.), "both edges are the run");
    }

    /// Every end an exact attempt of a Chamfer can come to (decision N-663), forced on a cube's
    /// top front edge bevelled 2 mm, through both ways a body is asked for: the ends for time
    /// and the mesh-only mode keep their own words and the triangle route, as on `main`; every
    /// other end is built by the chain of N-640. With link 2 let through it builds, at Size on
    /// the kernel's triangles; passed over, link 3 builds where the end says the kernel made
    /// the bevel at Size (or refused it for a varying angle), and link 4 everywhere else. The
    /// figure holds the cube less the bevel at Size (8000 - 40) every time.
    #[test]
    fn every_end_of_a_chamfers_exact_attempt_is_taken_by_the_chain_or_kept_as_on_main() {
        use Approximation::*;
        let sentence = |s: &str| FinishDetail(format!("The exact kernel reports that {s}.").into());
        let ends = [
            General, CurvedRibContact, TriangleBudget, Triangles, Volume, Finish,
            sentence(CHAMFER_SIZE_REFUSALS[0]), sentence(CHAMFER_SIZE_REFUSALS[1]), sentence(CHAMFER_SIZE_REFUSALS[2]),
            sentence("the 2 mm chamfer runs into a neighbouring face it cannot trim against (often too large for the material beside the edge: try a smaller size)"),
            Shell, TimedOut, Watchdog, Stuck, MeshOnly, Panicked, Explained("the exact kernel could not offset the shell walls inward by 1".into()),
            // `main`'s workerfinal1: a worker that could not start or stopped gives up, as time does.
            WorkerStart, WorkerStopped("the exact worker stopped".into()),
        ];
        // The list is the enum's: a variant added without its row here does not compile.
        for end in &ends {
            match end {
                General | CurvedRibContact | TriangleBudget | Triangles | Volume | Finish | FinishDetail(_) | Shell
                | TimedOut | Watchdog | Stuck | MeshOnly | Panicked | Explained(_) | WorkerStart | WorkerStopped(_) => {}
            }
        }
        let chamfer = Solid::Chamfer { solid: Box::new(Solid::Box { size: [20.; 3] }), size: 2., edges: vec![[0., 10., 10.]] };
        let truth = 8000. - 40.;
        let mut wrong = vec![];
        for end in &ends {
            for passed_over in [false, true] {
                let refused = chamfer_size_refusal(Some(end));
                // Not entered where the build gave up for time or for its worker, or is mesh-only:
                // written out, not asked of `chamfer_chain_entry`.
                let chain = !matches!(end, TimedOut | Watchdog | Stuck | MeshOnly | WorkerStart | WorkerStopped(_));
                // Link 3 where the kernel refused for a varying angle, or built the bevel at
                // Size before a later check refused the body: written out, not asked of
                // `as_before_offered`.
                let offered = matches!(end, Triangles | TriangleBudget | Volume | Finish) || *end == sentence(CHAMFER_SIZE_REFUSALS[0]);
                let words = match () {
                    _ if !chain => end.reason().to_owned(),
                    _ if !passed_over && refused => end.reason().to_owned(),
                    _ if !passed_over => chain_words(end, false),
                    _ if offered && refused => CHAMFER_AS_BEFORE.to_owned(),
                    _ if offered => chain_words(end, true),
                    _ => end.reason().to_owned(),
                };
                for way in ["build_within", "build"] {
                    let mut engine = MeshEngine::new();
                    engine.forced_end = Some((end.clone(), passed_over));
                    let built = if way == "build" { engine.build(&chamfer) } else { engine.build_within(&chamfer, LAST_ALLOWANCE) };
                    let label = format!("{end:?} passed_over={passed_over} {way}");
                    match built {
                        Err(e) => wrong.push(format!("{label}: failed: {}", e.message)),
                        Ok(m) => {
                            let shown = m.shown_volume(0.);
                            if m.exact || m.approximation_reason() != Some(words.as_str()) {
                                wrong.push(format!("{label}: exact = {}, words {:?}, not {words:?}", m.exact, m.approximation_reason()));
                            }
                            if (shown.value - truth).abs() > shown.error + 1e-9 {
                                wrong.push(format!("{label}: shows {} +- {}, the truth {truth} outside", shown.value, shown.error));
                            }
                        }
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{} of {} rows:\n{}", wrong.len(), ends.len() * 4, wrong.join("\n"));
    }

    #[test]
    fn a_command_waits_for_the_measurement_after_the_first_allowance_is_used() {
        let hole = Solid::Hole {
            solid: Box::new(Solid::Box { size: [20.; 3] }),
            at: crate::FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] },
            shape: Default::default(), diameter: 3., depth: Some(4.),
        };
        let row = crate::Repeat {
            operation: crate::RepeatOperation::Pattern { step: crate::PatternStep::Linear([30., 0., 0.]), count: 2 },
            position: [0.; 3], rotation: [0.; 3], whole_body: false, seed: Some(6),
            name: crate::RepeatName { label: "Linear Pattern 1".into(), kind: crate::RepeatKind::LinearRow },
        }.solid_for(hole.tagged(crate::NodeTag::new(6, "Hole 1")), Some(7)).unwrap();
        for mut engine in [MeshEngine::for_command(), MeshEngine::new()] {
            engine.first_allowance = Duration::ZERO;
            let answer = engine.build(&row).unwrap();
            let count = answer.hole_counts.iter().find(|c| c.owner == 7).unwrap();
            assert_eq!((count.cut, count.of), (1, 2));
        }
    }

    #[test]
    fn elapsed_time_and_cpu_exhaustion_give_distinct_final_answers() {
        let preview = MeshEngine::mesh_only().build(&Solid::Box { size: [4.; 3] }).unwrap();
        for (spent, allowance, expected) in [
            (LAST_ALLOWANCE / 10, LAST_ALLOWANCE, Approximation::Watchdog),
            (LAST_ALLOWANCE, LAST_ALLOWANCE, Approximation::Stuck),
            (LAST_ALLOWANCE * 2, LAST_ALLOWANCE, Approximation::Stuck),
            (FIRST_ALLOWANCE / 2, FIRST_ALLOWANCE, Approximation::Watchdog),
            (FIRST_ALLOWANCE, FIRST_ALLOWANCE, Approximation::TimedOut),
        ] {
            let reason = expired_reason(spent, allowance);
            assert_eq!(reason, expected);
            let result = timed_out(Ok(preview.clone()), reason.clone()).unwrap();
            assert!(!result.exact);
            assert_eq!(result.approximation_reason(), Some(expected.reason()));
            let error = timed_out(Err(BuildError::new("no preview")), reason).unwrap_err();
            match expected {
                Approximation::Watchdog => assert!(error.message.contains("elapsed") && error.message.contains("Rebuild")),
                Approximation::Stuck => assert!(error.message.contains("processor time") && error.message.contains("Suppress")),
                _ => assert!(error.message.contains("timed out")),
            }
        }
    }

    #[test]
    fn a_retired_exact_worker_keeps_a_verified_named_preview() {
        let mut engine = MeshEngine::new();
        let plate = Solid::Box { size: [60.,10.,40.] }.tagged(crate::NodeTag::new(1, "Plate"));
        let mut tag = crate::NodeTag::new(2, "Fillet");
        let at = [30.,5.,0.];
        let source = engine.build(&plate).unwrap();
        tag.picks = vec![source.edge_name(source.edge_at(at).unwrap() as usize)];
        let recipe = Solid::Fillet { solid: plate.into(), radius: 1., edges: vec![at] }.tagged(tag);
        let preview = MeshEngine::mesh_only().build(&recipe).unwrap();
        engine.retired_wait = Some(Arc::new(std::sync::atomic::AtomicBool::new(true)));
        let reply = engine.refine(&recipe, Ok(preview.clone()), &|| false).unwrap();
        assert!(Arc::ptr_eq(&preview, &reply));
        assert_eq!(reply.approximation_reason(), Some(approximation::TIMEOUT));
        let no_preview = Err(BuildError::new("Checking the named edge."));
        assert_eq!(engine.refine(&recipe, no_preview, &|| false).unwrap_err().message, timeout_error(Approximation::TimedOut).message);
    }

    #[test]
    fn a_retry_waits_for_the_retired_workers_cpu_slot_then_returns_exact() {
        use std::sync::atomic::{AtomicBool, Ordering};
        let mut engine = MeshEngine::new();
        let solid = Solid::Box { size: [2., 3., 4.] };
        let preview = MeshEngine::mesh_only().build(&solid);
        let waiting = Arc::new(AtomicBool::new(true));
        engine.retired_wait = Some(waiting.clone());
        std::thread::scope(|scope| {
            scope.spawn(|| {
                std::thread::sleep(Duration::from_millis(30));
                waiting.store(false, Ordering::Release);
            });
            let mesh = engine.refine_for(&solid, preview, FIRST_ALLOWANCE * 2, &|| false).unwrap();
            assert!(mesh.exact, "the retry exhausted its allowance without trying the available worker");
        });
    }

    #[test]
    fn an_exact_panic_hands_the_whole_recipe_back_for_mesh_evaluation() {
        let result = attempt_exact(|| panic!("injected kernel panic"), &|| false).unwrap();
        assert!(matches!(result, Refinement::Unsupported(Some(why)) if why == Approximation::Panicked));
    }

    #[test]
    fn a_drag_rebuilds_only_what_moved_and_old_steps_are_forgotten() {
        let cut = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(Solid::Box { size: [40.0, 20.0, 30.0] }), tools: vec![Solid::Cylinder { radius: 6.0, top_radius: 6.0, height: 60.0 }] };
        let at = |x: f64| Solid::Placed { solid: Box::new(cut.clone()), position: [x, 0.0, 0.0], rotation: [0.0; 3] };
        let mut engine = MeshEngine::mesh_only();
        engine.begin_batch();
        engine.build(&at(0.0)).unwrap();
        assert_eq!(engine.evaluator.built, 4, "the box, the cylinder, the cut and its placement");
        for step in 1..40 {
            engine.begin_batch();
            engine.build(&at(f64::from(step))).unwrap();
            assert_eq!(engine.evaluator.built, 1, "step {step}: only the placement is new, the cut is kept");
            assert!(engine.meshes.len() <= KEEP_BATCHES as usize + 1, "step {step}: {} display meshes held", engine.meshes.len());
        }
        // A recent step is still held by the evaluator (nothing to build); the first is not.
        engine.begin_batch();
        engine.meshes.clear();
        engine.build(&at(39.0)).unwrap();
        assert_eq!(engine.evaluator.built, 0);
        engine.build(&at(0.0)).unwrap();
        assert_eq!(engine.evaluator.built, 1);

        // A body left alone for many batches is answered from the display meshes, without the
        // evaluator. Its parts are kept all the same, so the first move after that is cheap too.
        for _ in 0..20 {
            engine.begin_batch();
            engine.build(&at(39.0)).unwrap();
            assert_eq!(engine.evaluator.built, 0);
        }
        engine.begin_batch();
        engine.build(&at(40.0)).unwrap();
        assert_eq!(engine.evaluator.built, 1, "only the placement: the cut was kept");
    }

    #[test]
    fn late_exact_answers_table_keeps_body_refusal_and_input_error_across_allowances() {
        use std::f64::consts::PI;

        let hang = Duration::from_secs(
            include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap(),
        );
        let torus = Solid::Torus { radius: 50., tube: 15. };
        let torus_vol = 2.0 * PI * PI * 50.0 * 15.0 * 15.0;
        let chamfer_25 = Solid::Chamfer {
            solid: Box::new(Solid::Box { size: [40., 20., 30.] }),
            size: 25.,
            edges: vec![[20., 10., 0.]],
        };
        let counterbore_bad = Solid::Hole {
            solid: Box::new(Solid::Box { size: [40., 20., 30.] }),
            at: crate::FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] },
            shape: crate::HoleShape::Counterbore { diameter: 6., depth: 4. },
            diameter: 8.,
            depth: Some(10.),
        };
        let loft_round_rect = Solid::Loft {
            sections: vec![
                crate::ProfileSection {
                    frame: crate::SketchFrame { plane: crate::Plane::Xz, position: [0.; 3], rotation: [0.; 3] },
                    profile: crate::Profile {
                        outlines: vec![crate::Outline::Circle { center: [0., 0.], radius: 10. }],
                    },
                },
                crate::ProfileSection {
                    frame: crate::SketchFrame { plane: crate::Plane::Xz, position: [0., 20., 0.], rotation: [0.; 3] },
                    profile: crate::Profile {
                        outlines: vec![crate::Outline::Rect { center: [0., 0.], size: [16., 16.] }],
                    },
                },
            ],
        };

        // 1. Cached torus exact body and volume kept when returning after an already-expired
        //    budget at BOTH allowances (first allowance = TimedOut, last allowance = Stuck).
        let allowances = [
            ("first", FIRST_ALLOWANCE, Approximation::TimedOut),
            ("last", LAST_ALLOWANCE, Approximation::Stuck),
        ];
        for (label, allowance, cause) in &allowances {
            let mut engine = MeshEngine::new();
            let warm = engine.build_within(&torus, hang).unwrap();
            assert!(warm.exact);
            assert!((warm.volume - torus_vol).abs() < 1e-3);
            let expired = BuildBudget::already_expired(*allowance, cause.clone());
            assert!(expired.expired());
            let late = engine.exact_until(&torus, &|| false, &expired, false).unwrap();
            let Refinement::Ready(mesh) = late else {
                panic!("torus at {label} allowance discarded finished exact body");
            };
            assert!(mesh.exact);
            assert!((mesh.volume - torus_vol).abs() < 1e-3, "{label}: {}", mesh.volume);
            assert!(engine.retired_wait.is_none(), "{label}: worker must not retire on Ready");
        }

        // 1b. Repeated named Hole: when its kept exact body returns under an already-expired
        //     budget at either allowance, T(a) keeps the body and reuses the same Arc<Mesh>
        //     without retiring the worker or rebuilding (no clock ratio; N-078, N-557).
        let hole_stock = Solid::Box { size: [40., 20., 30.] };
        let hole_seed = Solid::Hole {
            solid: Box::new(hole_stock),
            at: crate::FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] },
            shape: crate::HoleShape::Straight,
            diameter: 6.,
            depth: Some(10.),
        };
        let repeated_hole = crate::Repeat {
            operation: crate::RepeatOperation::Pattern {
                step: crate::PatternStep::Linear([15., 0., 0.]),
                count: 2,
            },
            position: [0.; 3],
            rotation: [0.; 3],
            whole_body: false,
            seed: Some(6),
            name: crate::RepeatName { label: "Linear Pattern 1".into(), kind: crate::RepeatKind::LinearRow },
        }
        .solid_for(hole_seed.tagged(crate::NodeTag::new(6, "Hole 1")), Some(7))
        .unwrap();
        let repeated_hole_vol = 40. * 20. * 30. - 2. * PI * 9. * 10.;
        for (label, allowance, cause) in &allowances {
            let mut engine = MeshEngine::new();
            let warm = engine.build_within(&repeated_hole, hang).unwrap();
            assert!(warm.exact);
            assert!((warm.volume - repeated_hole_vol).abs() < 1e-3);
            let mut prepared = repeated_hole.clone();
            let mut bindings = crate::bindings::Bindings::default();
            let budget_prep = BuildBudget::new(hang);
            let mut resolve_exact = |s: &Solid, input: crate::bindings::ResolveInput<'_>| {
                if let crate::bindings::ResolveInput::DrillLines(axes, out) = input {
                    let worker = engine.exact.as_ref().unwrap();
                    *out.borrow_mut() = worker.drill_lines(s, axes.to_vec(), &|| false)?;
                    return Ok(None);
                }
                match engine.exact_until(s, &|| false, &budget_prep, false)? {
                    Refinement::Ready(m) => Ok(Some(m)),
                    _ => Ok(None),
                }
            };
            bindings.prepare(&mut prepared, &[], &|| false, &mut resolve_exact).unwrap();
            let expired = BuildBudget::already_expired(*allowance, cause.clone());
            assert!(expired.expired());
            let mut cmd_engine = MeshEngine::for_command();
            let late = cmd_engine.exact_until(&prepared, &|| false, &expired, false).unwrap();
            let Refinement::Ready(mesh) = late else {
                panic!("repeated named Hole at {label} allowance discarded finished exact body");
            };
            assert!(mesh.exact);
            assert!((mesh.volume - repeated_hole_vol).abs() < 1e-3, "{label}: {}", mesh.volume);
            assert!(cmd_engine.retired_wait.is_none(), "{label}: repeated named Hole retired worker");
            let reuse_budget = BuildBudget::new(hang);
            let Refinement::Ready(reused) = cmd_engine.exact_until(&prepared, &|| false, &reuse_budget, false).unwrap() else {
                panic!("repeated named Hole follow-up was not Ready");
            };
            assert!(reused.exact);
            assert!(Arc::ptr_eq(&mesh, &reused), "{label}: expected kept repeated Hole Arc reuse without rebuild");
            drop(warm);
        }

        // 2. Fresh uncached builds with lateness placed by construction (N-557):
        //    - `late_after_attempt`: budget is unexpired while `exact.build` runs, then
        //      expires immediately after the attempt returns -> every recipe returns its
        //      own exact truth and never retires the worker.
        //    - `already_expired`: budget is spent before the attempt starts -> every fresh
        //      recipe returns TimedOut.
        let hole_off_body = Solid::Hole {
            solid: Box::new(Solid::Box { size: [40., 20., 30.] }),
            at: crate::FacePick { point: [100., 10., 0.], normal: [0., 1., 0.] },
            shape: crate::HoleShape::Straight,
            diameter: 6.,
            depth: Some(10.),
        };
        enum Expected {
            ExactBody { volume: f64 },
            Refusal { kind: crate::FeatureRefusal, message: &'static str },
            UnsupportedReason { message_part: &'static str },
            InputError { message_part: &'static str },
        }
        let table: [(&str, Solid, Expected); 5] = [
            ("torus_50_15", torus.clone(), Expected::ExactBody { volume: torus_vol }),
            (
                "chamfer_width_box_25mm",
                chamfer_25.clone(),
                Expected::Refusal {
                    kind: crate::FeatureRefusal::FinishWidth,
                    message: "The face is 20 mm wide beside this edge. A 25 mm chamfer needs 25 mm.",
                },
            ),
            (
                "hole_counterbore_inverted",
                counterbore_bad,
                Expected::Refusal {
                    kind: crate::FeatureRefusal::RecessDiameter,
                    message: "The recess diameter must be larger than the drill diameter.",
                },
            ),
            (
                "loft_circle_to_rect",
                loft_round_rect,
                Expected::UnsupportedReason { message_part: "round and a straight-sided" },
            ),
            (
                "hole_off_body",
                hole_off_body,
                Expected::InputError { message_part: "no longer meets" },
            ),
        ];

        for (name, solid, expected) in &table {
            for (label, allowance, cause) in &allowances {
                let mut engine = MeshEngine::new();
                let late_budget = BuildBudget::late_after_attempt(hang, cause.clone());
                let answer = engine.exact_until(solid, &|| false, &late_budget, false);
                assert!(late_budget.expired(), "{name} ({label}): late budget must be expired after attempt");
                match (expected, answer) {
                    (Expected::ExactBody { volume }, Ok(Refinement::Ready(mesh))) => {
                        assert!(mesh.exact, "{name} ({label}): body must be exact");
                        assert!((mesh.volume - volume).abs() < 1e-3, "{name} ({label}): vol={}", mesh.volume);
                        assert_eq!(mesh.approximation_reason(), None, "{name} ({label}): unexpected reason");
                        assert!(engine.retired_wait.is_none(), "{name} ({label}): worker retired on Ready");
                    }
                    (Expected::Refusal { kind, message }, Err(err)) => {
                        assert_eq!(err.feature_refusal(), Some(*kind), "{name} ({label}): {err}");
                        assert_eq!(err.message, *message, "{name} ({label}): wrong refusal words");
                        assert!(!err.gave_up_for_time(), "{name} ({label}): refusal marked gave_up_for_time");
                        assert!(engine.retired_wait.is_none(), "{name} ({label}): worker retired on Refusal");
                    }
                    (Expected::UnsupportedReason { message_part }, Ok(Refinement::Unsupported(Some(why)))) => {
                        assert!(why.given_up().is_none(), "{name} ({label}): unsupported marked given_up");
                        assert!(
                            why.reason().contains(message_part),
                            "{name} ({label}): expected {message_part:?} in {:?}",
                            why.reason()
                        );
                        assert!(engine.retired_wait.is_none(), "{name} ({label}): worker retired on Unsupported");
                    }
                    (Expected::InputError { message_part }, Ok(Refinement::Unsupported(Some(why)))) => {
                        assert!(why.given_up().is_none(), "{name} ({label}): input error marked given_up");
                        assert!(engine.retired_wait.is_none(), "{name} ({label}): worker retired on InputError");
                        let preview_err = engine.build_preview(solid, &|| false).unwrap_err();
                        let reported = approximation::finish_error(preview_err, Some(&why));
                        assert!(
                            reported.message.contains(message_part),
                            "{name} ({label}): expected {message_part:?} in {:?}",
                            reported.message
                        );
                        assert!(!reported.gave_up_for_time(), "{name} ({label}): input error marked gave_up_for_time");
                    }
                    (_, other) => {
                        panic!(
                            "{name} ({label}) late_after_attempt: unexpected answer {:?}",
                            other.map(|r| match r {
                                Refinement::Ready(m) => format!("Ready(vol={:.3})", m.volume),
                                Refinement::Unsupported(w) => format!("Unsupported({:?})", w.as_ref().map(|a| a.reason())),
                                Refinement::TimedOut => "TimedOut".to_string(),
                            })
                        );
                    }
                }

                // The other end: a budget already spent before the fresh attempt gives TimedOut.
                let mut early_engine = MeshEngine::new();
                let expired = BuildBudget::already_expired(*allowance, cause.clone());
                let early = early_engine.exact_until(solid, &|| false, &expired, false).unwrap();
                assert!(
                    matches!(early, Refinement::TimedOut),
                    "{name} ({label}) already_expired: expected TimedOut"
                );
            }
        }
    }

    #[test]
    fn fresh_torus_late_after_attempt_keeps_exact_body_and_already_expired_times_out() {
        use std::f64::consts::PI;

        let hang = Duration::from_secs(
            include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap(),
        );
        let torus = Solid::Torus { radius: 50., tube: 15. };
        let torus_vol = 2.0 * PI * PI * 50.0 * 15.0 * 15.0;
        let allowances = [
            ("first", FIRST_ALLOWANCE, Approximation::TimedOut),
            ("last", LAST_ALLOWANCE, Approximation::Stuck),
        ];
        for (label, allowance, cause) in &allowances {
            let mut engine = MeshEngine::new();
            let preview = engine.build_preview(&torus, &|| false);
            let late_budget = BuildBudget::late_after_attempt(hang, cause.clone());
            let mesh = engine.refine_with_budget(&torus, preview, &late_budget, &|| false).unwrap();
            assert!(late_budget.expired(), "torus refine ({label}): budget must expire after attempt");
            assert!(mesh.exact, "torus refine ({label}): expected exact body, got {:?}", mesh.approximation_reason());
            assert!((mesh.volume - torus_vol).abs() < 1e-3, "torus refine ({label}): vol={}", mesh.volume);
            assert_eq!(mesh.approximation_reason(), None);
            assert!(engine.retired_wait.is_none());

            let mut early_engine = MeshEngine::new();
            let early_preview = early_engine.build_preview(&torus, &|| false);
            let early_budget = BuildBudget::already_expired(*allowance, cause.clone());
            let timed_out_mesh = early_engine.refine_with_budget(&torus, early_preview, &early_budget, &|| false).unwrap();
            assert!(!timed_out_mesh.exact, "torus already_expired ({label}): expected approximate timeout");
            assert!(timed_out_mesh.exact_given_up().is_some(), "torus already_expired ({label}): {:?}", timed_out_mesh.approximation_reason());
        }
    }

    #[test]
    fn chamfer_refusal_late_after_attempt_keeps_own_words_and_already_expired_times_out() {
        let hang = Duration::from_secs(
            include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap(),
        );
        let chamfer_25 = Solid::Chamfer {
            solid: Box::new(Solid::Box { size: [40., 20., 30.] }),
            size: 25.,
            edges: vec![[20., 10., 0.]],
        };
        let allowances = [
            ("first", FIRST_ALLOWANCE, Approximation::TimedOut),
            ("last", LAST_ALLOWANCE, Approximation::Stuck),
        ];
        for (label, allowance, cause) in &allowances {
            let mut engine = MeshEngine::new();
            let preview = engine.build_preview(&chamfer_25, &|| false);
            let late_budget = BuildBudget::late_after_attempt(hang, cause.clone());
            let err = engine.refine_with_budget(&chamfer_25, preview, &late_budget, &|| false).unwrap_err();
            assert!(late_budget.expired(), "chamfer refine ({label}): budget must expire after attempt");
            assert_eq!(err.message, "The face is 20 mm wide beside this edge. A 25 mm chamfer needs 25 mm.");
            assert!(!err.gave_up_for_time(), "chamfer refine ({label}): refusal marked gave_up_for_time");
            assert_eq!(err.feature_refusal(), Some(crate::FeatureRefusal::FinishWidth));
            assert!(engine.retired_wait.is_none());

            let mut early_engine = MeshEngine::new();
            let early_preview = early_engine.build_preview(&chamfer_25, &|| false);
            let early_budget = BuildBudget::already_expired(*allowance, cause.clone());
            let timeout_err = early_engine.refine_with_budget(&chamfer_25, early_preview, &early_budget, &|| false).unwrap_err();
            assert!(timeout_err.gave_up_for_time(), "chamfer already_expired ({label}): {timeout_err}");
        }
    }

    #[test]
    fn named_chamfer_refusal_late_after_attempt_keeps_own_words_and_already_expired_times_out() {
        let hang = Duration::from_secs(
            include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap(),
        );
        let mut warm = MeshEngine::new();
        let plate = Solid::Box { size: [40., 20., 30.] }.tagged(crate::NodeTag::new(1, "Plate"));
        let source = warm.build(&plate).unwrap();
        let at = [20., 10., 0.];
        let mut tag = crate::NodeTag::new(2, "Chamfer");
        tag.picks = vec![source.edge_name(source.edge_at(at).unwrap() as usize)];
        let named_chamfer = Solid::Chamfer { solid: plate.into(), size: 25., edges: vec![at] }.tagged(tag);
        assert!(named_chamfer.needs_pick_resolution());
        let expected_named = "The face of Plate is 20 mm wide beside this edge. A 25 mm chamfer needs 25 mm.";
        let allowances = [
            ("first", FIRST_ALLOWANCE, Approximation::TimedOut),
            ("last", LAST_ALLOWANCE, Approximation::Stuck),
        ];
        for (label, allowance, cause) in &allowances {
            let mut engine = MeshEngine::new();
            let late_budget = BuildBudget::late_after_attempts(hang, cause.clone(), 2);
            let err = engine.build_named_with_budget(&named_chamfer, None, &late_budget, &|| false).unwrap_err();
            assert!(late_budget.expired(), "named chamfer ({label}): budget must expire after final attempt");
            assert_eq!(err.message, expected_named, "named chamfer ({label}): wrong refusal words");
            assert!(!err.gave_up_for_time(), "named chamfer ({label}): refusal marked gave_up_for_time");
            assert_eq!(err.feature_refusal(), Some(crate::FeatureRefusal::FinishWidth));
            assert!(engine.retired_wait.is_none());

            let mut early_engine = MeshEngine::new();
            let early_budget = BuildBudget::already_expired(*allowance, cause.clone());
            let early_err = early_engine.build_named_with_budget(&named_chamfer, None, &early_budget, &|| false).unwrap_err();
            assert!(early_err.gave_up_for_time(), "named chamfer already_expired ({label}): {early_err}");
        }
    }

    #[test]
    fn superseded_graph_construction_stays_cancelled_after_exact_timeout() {
        use std::cell::Cell;
        use std::sync::atomic::AtomicBool;

        // 1. Unnamed cached boolean (the recipe of superseded_graph_construction_stops_inside_a_cached_boolean,
        //    crates/engine/tests/finish.rs) under a timed-out exact stage (line 556).
        let block = Solid::Box { size: [10., 10., 10.] };
        let solid = Solid::Boolean {
            mode: BoolMode::Union,
            a: Box::new(block.clone()),
            tools: vec![block; 8],
        };
        let mut engine = MeshEngine::new();
        engine.build(&solid).unwrap();
        for limit in [1, 5] {
            engine.retired_wait = Some(Arc::new(AtomicBool::new(true)));
            let polls = Cell::new(0);
            let err = engine
                .build_cancellable(&solid, &|| {
                    polls.set(polls.get() + 1);
                    polls.get() == limit
                })
                .unwrap_err();
            assert!(
                matches!(err.kind, crate::BuildErrorKind::Cancelled),
                "unnamed limit={limit}: expected Cancelled, got {err}"
            );
            assert!(!err.gave_up_for_time());
            assert_eq!(polls.get(), limit, "unnamed limit={limit}: extra stop poll after cancellation");
        }

        // 2. Named body after an exact timeout in build_named (line 378: build_preview cancelled
        //    when final_build returns Ok(None) with timed_out=true).
        let stock = Solid::Box { size: [40., 20., 30.] };
        let hole = Solid::Hole {
            solid: Box::new(stock),
            at: crate::FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] },
            shape: crate::HoleShape::Straight,
            diameter: 6.,
            depth: Some(10.),
        };
        let named = Solid::Boolean {
            mode: BoolMode::Union,
            a: Box::new(hole.tagged(crate::NodeTag::new(1, "Hole 1"))),
            tools: vec![Solid::Box { size: [10., 10., 10.] }; 6],
        };
        // First pass: find the poll count inside build_preview after exact_until timed out.
        let mut probe = MeshEngine::new();
        probe.retired_wait = Some(Arc::new(AtomicBool::new(true)));
        let total_polls = Cell::new(0);
        let _ = probe.build_cancellable(&named, &|| {
            total_polls.set(total_polls.get() + 1);
            false
        });
        assert!(total_polls.get() >= 4, "expected multiple stop polls inside build_named preview: {}", total_polls.get());
        let target = total_polls.get() - 1;
        let mut fresh = MeshEngine::new();
        fresh.retired_wait = Some(Arc::new(AtomicBool::new(true)));
        let polls = Cell::new(0);
        let err = fresh
            .build_cancellable(&named, &|| {
                polls.set(polls.get() + 1);
                polls.get() == target
            })
            .unwrap_err();
        assert!(
            matches!(err.kind, crate::BuildErrorKind::Cancelled),
            "named target={target}: expected Cancelled, got {err}"
        );
        assert!(!err.gave_up_for_time());
        assert_eq!(polls.get(), target, "named target={target}: extra stop poll after cancellation");
    }

    #[test]
    fn dead_exact_worker_is_retired_and_subsequent_builds_stay_exact() {
        use makepad_csg_graph::BrepEngine;
        use std::f64::consts::PI;

        let hang = Duration::from_secs(
            include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap(),
        );
        let torus = Solid::Torus { radius: 50., tube: 15. };
        let torus_vol = 2.0 * PI * PI * 50.0 * 15.0 * 15.0;
        let block = Solid::Box { size: [10., 20., 30.] };

        // Capture real BrepSteps for a filleted 6x30x6 box (the same slow `bounds` tool as
        // Review CF's `mine_feature_pattern_rounded_cut_on_coned_x5`), then call `BrepEngine::bounds`
        // under an expired WorkTime so `Engine::ask` misses its 5 ms wait and marks `timed_out`
        // through the real facade path (N-505, c1).
        let heavy_steps = {
            let mut helper = MeshEngine::new();
            helper.exact.as_mut().unwrap().exchange_steps = Some(Vec::new());
            let mut heavy = Solid::Fillet {
                solid: Box::new(Solid::Box { size: [6., 30., 6.] }),
                radius: 1.,
                edges: vec![],
            };
            let mut steps = Vec::new();
            for copies in [1u32, 3, 6] {
                let recipe = if copies == 1 {
                    heavy.clone()
                } else {
                    Solid::Boolean {
                        mode: BoolMode::Union,
                        a: Box::new(Solid::Box { size: [60., 12., 12.] }),
                        tools: (0..copies)
                            .map(|i| Solid::Placed {
                                solid: Box::new(heavy.clone()),
                                position: [-20. + 9. * f64::from(i), 0., 0.],
                                rotation: [0.; 3],
                            })
                            .collect(),
                    }
                };
                helper.exact.as_mut().unwrap().exchange_steps = Some(Vec::new());
                helper.build_within(&recipe, hang).unwrap();
                steps = helper.exact.as_mut().unwrap().exchange_steps.take().unwrap();
                let probe = MeshEngine::new();
                let ex = probe.exact.as_ref().unwrap();
                let _ = WorkTime::new(Duration::ZERO).run(|| BrepEngine::bounds(ex.worker(), steps.clone()));
                if ex.timed_out() {
                    break;
                }
                heavy = recipe;
            }
            steps
        };
        let poison_worker = |engine: &mut MeshEngine| {
            let exact = engine.exact.as_ref().expect("exact engine");
            let _ = WorkTime::new(Duration::ZERO).run(|| BrepEngine::bounds(exact.worker(), heavy_steps.clone()));
            assert!(exact.timed_out(), "expected real bounds ask under zero WorkTime to set timed_out");
        };

        // 1. Direct `build_within` door: poisoned worker is retired on the timed-out attempt,
        //    and the very next builds on the same engine are exact again.
        let mut engine = MeshEngine::new();
        poison_worker(&mut engine);
        let first = engine.build_within(&torus, hang).unwrap();
        assert!(
            first.exact_given_up().is_some(),
            "dead worker must report timed out, not {:?}",
            first.approximation_reason()
        );
        assert!(!engine.exact.as_ref().unwrap().timed_out(), "dead worker must be replaced");
        let after_torus = engine.build_within(&torus, hang).unwrap();
        assert!(after_torus.exact, "next torus after dead worker was not exact: {:?}", after_torus.approximation_reason());
        assert!((after_torus.volume - torus_vol).abs() < 1e-3);
        let after_box = engine.build_within(&block, hang).unwrap();
        assert!(after_box.exact, "next box after dead worker was not exact: {:?}", after_box.approximation_reason());
        assert!((after_box.volume - 6000.).abs() < 1e-3);

        // 2. Kept display engine (`display_worker::refine_body`, as `exact_loop` keeps one engine):
        //    after poisoning, the kept engine recovers exactness for torus and box.
        let mut display = MeshEngine::new();
        poison_worker(&mut display);
        let preview_torus = MeshEngine::mesh_only().build(&torus);
        let disp_first = crate::display_worker::refine_body(&mut display, &torus, preview_torus, &|| false, || {}).unwrap();
        assert!(
            disp_first.exact_given_up().is_some(),
            "kept display engine must report timed out on dead worker, not {:?}",
            disp_first.approximation_reason()
        );
        let preview_torus2 = MeshEngine::mesh_only().build(&torus);
        let disp_torus = crate::display_worker::refine_body(&mut display, &torus, preview_torus2, &|| false, || {}).unwrap();
        assert!(disp_torus.exact, "kept display engine lost exact torus: {:?}", disp_torus.approximation_reason());
        assert!((disp_torus.volume - torus_vol).abs() < 1e-3);
        let preview_box = MeshEngine::mesh_only().build(&block);
        let disp_box = crate::display_worker::refine_body(&mut display, &block, preview_box, &|| false, || {}).unwrap();
        assert!(disp_box.exact, "kept display engine lost exact box: {:?}", disp_box.approximation_reason());
        assert!((disp_box.volume - 6000.).abs() < 1e-3);
    }

    #[test]
    fn draft_validate_stop_inside_exact_attempt_reports_timeout_not_unsupported() {
        // Circular DraftedExtrude inside a Boolean bypasses `Round::identify` and reaches
        // `exact/recipe.rs:365 -> crate::draft::validate` (N-505, c3).
        let solid = Solid::Boolean {
            mode: BoolMode::Union,
            a: Box::new(Solid::Box { size: [40., 40., 10.] }),
            tools: vec![Solid::DraftedExtrude {
                profile: crate::Profile {
                    outlines: vec![crate::Outline::Circle { center: [0., 0.], radius: 10. }],
                },
                plane: crate::Plane::Xy,
                height: 15.,
                both: false,
                draft: 4.,
            }],
        };
        // Trip the budget on each early `stop()` poll inside `exact_until` (covering
        // `recipe::lower`, `sketch_cancellable`, and `draft::validate` before any worker
        // thread starts): every stop must yield `TimedOut`, never `Unsupported("could not verify")`.
        let mut saw_timed_out = 0usize;
        for trigger in 1..=16 {
            let mut engine = MeshEngine::new();
            let deadline = BuildBudget::new(LAST_ALLOWANCE);
            let polls = std::cell::Cell::new(0usize);
            let stop = || {
                let n = polls.get();
                polls.set(n + 1);
                if n == trigger {
                    let _ = deadline.cause.set(Approximation::TimedOut);
                }
                false
            };
            let refinement = engine.exact_until(&solid, &stop, &deadline, false).unwrap();
            match refinement {
                Refinement::TimedOut => saw_timed_out += 1,
                Refinement::Ready(_) => break,
                Refinement::Unsupported(why) => panic!(
                    "clock expiry at poll {trigger} yielded Unsupported({:?}) instead of TimedOut",
                    why.as_ref().map(|a| a.reason())
                ),
            }
        }
        assert!(saw_timed_out >= 10, "expected early lowering and draft::validate polls to trip the budget, got {saw_timed_out}");
        let unstopped = MeshEngine::new().build_within(&solid, LAST_ALLOWANCE).unwrap();
        assert!(unstopped.exact, "control drafted extrude must be exact: {:?}", unstopped.approximation_reason());
    }

    #[test]
    fn build_named_cancelled_preview_and_final_build_stay_cancelled_after_timeout() {
        use std::cell::Cell;
        use std::sync::atomic::AtomicBool;

        // 1. Holds the `Cancelled` guard at `build_named` line 378 (`build_preview` cancelled
        //    with an edge-triggered stop after `exact(&prepared, Exact)` returned TimedOut).
        let block = Solid::Box { size: [10., 10., 10.] };
        let mut cap = crate::NodeTag::new(1, "Union 1");
        cap.capture = true;
        let named_union = Solid::Boolean {
            mode: BoolMode::Union,
            a: Box::new(block.clone()),
            tools: vec![block; 8],
        }
        .tagged(cap);
        assert!(named_union.needs_pick_resolution());

        let mut probe = MeshEngine::new();
        probe.retired_wait = Some(Arc::new(AtomicBool::new(true)));
        let total_union = Cell::new(0);
        let _ = probe.build_cancellable(&named_union, &|| {
            total_union.set(total_union.get() + 1);
            false
        });
        assert!(total_union.get() >= 4, "expected preview stop polls: {}", total_union.get());
        let mut saw_preview_cancel = false;
        for target in 1..=total_union.get() {
            let mut engine = MeshEngine::new();
            engine.retired_wait = Some(Arc::new(AtomicBool::new(true)));
            let polls = Cell::new(0);
            let res = engine.build_cancellable(&named_union, &|| {
                polls.set(polls.get() + 1);
                polls.get() == target
            });
            if let Err(err) = res {
                assert!(
                    matches!(err.kind, crate::BuildErrorKind::Cancelled),
                    "build_named preview target={target}/{}: expected Cancelled, got {err}",
                    total_union.get()
                );
                assert!(!err.gave_up_for_time());
                if target > 2 {
                    saw_preview_cancel = true;
                }
            }
        }
        assert!(saw_preview_cancel, "never exercised build_preview cancellation after exact timeout");

        // 2. Holds the `Cancelled` guard at `build_named` line 384 (`final_build` returns
        //    `Err(Cancelled)` via an edge-triggered stop after `bindings.prepare` already set
        //    `timed_out = true` without `deadline.expired()`). A `tag.capture = true` Fillet
        //    resolves `bindings.prepare` to `Ok(())` even when its stock timed out (`bindings.rs:786`),
        //    then enters `exact(&prepared, ResolveInput::Exact)` where poll 2 cancels `final_build`.
        let plate = Solid::Box { size: [60., 10., 40.] }.tagged(crate::NodeTag::new(1, "Plate"));
        let at = [30., 5., 0.];
        let mut tag = crate::NodeTag::new(2, "Fillet");
        tag.capture = true;
        let named_fillet = Solid::Fillet { solid: plate.into(), radius: 1., edges: vec![at] }.tagged(tag);
        assert!(named_fillet.needs_pick_resolution());

        let mut engine = MeshEngine::new();
        engine.retired_wait = Some(Arc::new(AtomicBool::new(true)));
        let polls = Cell::new(0);
        let err = engine
            .build_named(&named_fillet, None, FIRST_ALLOWANCE, &|| {
                polls.set(polls.get() + 1);
                polls.get() == 2
            })
            .unwrap_err();
        assert!(
            matches!(err.kind, crate::BuildErrorKind::Cancelled),
            "build_named final_build poll=2: expected Cancelled, got {err}"
        );
        assert!(!err.gave_up_for_time());
    }

    #[test]
    fn named_repeated_holes_budget_expiring_before_final_attempt_report_timeout_not_cancelled() {
        use std::f64::consts::PI;

        let hang = Duration::from_secs(
            include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap(),
        );
        let hole_seed = |shape: crate::HoleShape| Solid::Hole {
            solid: Box::new(Solid::Box { size: [40., 20., 30.] }),
            at: crate::FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] },
            shape,
            diameter: 6.,
            depth: Some(10.),
        };
        let repeat = |shape| {
            crate::Repeat {
                operation: crate::RepeatOperation::Pattern {
                    step: crate::PatternStep::Linear([15., 0., 0.]),
                    count: 2,
                },
                position: [0.; 3],
                rotation: [0.; 3],
                whole_body: false,
                seed: Some(6),
                name: crate::RepeatName { label: "Linear Pattern 1".into(), kind: crate::RepeatKind::LinearRow },
            }
            .solid_for(hole_seed(shape).tagged(crate::NodeTag::new(6, "Hole 1")), Some(7))
            .unwrap()
        };
        let cases = [
            ("repeated_straight_hole", repeat(crate::HoleShape::Straight), true),
            (
                "repeated_counterbore",
                repeat(crate::HoleShape::Counterbore { diameter: 10., depth: 3. }),
                false,
            ),
            (
                "repeated_countersink",
                repeat(crate::HoleShape::Countersink { diameter: 10., angle: 90. }),
                false,
            ),
        ];
        let straight_vol = 40. * 20. * 30. - 2. * PI * 9. * 10.;
        let timeout_words =
            "Exact geometry timed out. Choose Rebuild in the row's menu (right button) to build it again.";
        let stuck_words = timeout_error(Approximation::Stuck).message;

        for (name, solid, expect_exact) in &cases {
            assert!(solid.needs_pick_resolution(), "{name}");
            // Expiring right after attempt 1 (the stock resolution) causes `bindings.prepare`
            // to stop with `Err(Cancelled)` before the final attempt. Law T(c)'s
            // `Cancelled && deadline.expired() && !stop()` clause in `resolve_timed_out` must
            // report a timeout with Rebuild, never `Err(Cancelled)` ("Build cancelled.").
            for (label, cause, expected_words) in [
                ("first", Approximation::TimedOut, timeout_words),
                ("last", Approximation::Stuck, stuck_words.as_str()),
            ] {
                let mut engine = MeshEngine::new();
                let budget = BuildBudget::late_after_attempts(hang, cause.clone(), 1);
                let err = engine
                    .build_named_with_budget(solid, None, &budget, &|| false)
                    .unwrap_err();
                assert!(budget.expired(), "{name} ({label}): budget must expire after stock attempt");
                assert_eq!(
                    err.kind,
                    crate::BuildErrorKind::Refused(cause.clone()),
                    "{name} ({label}): expected Refused({cause:?}), got {err:?}"
                );
                assert!(err.gave_up_for_time(), "{name} ({label}): must report gave_up_for_time");
                assert_eq!(err.message, expected_words, "{name} ({label}): wrong timeout words");
            }

            // Control: expiring after attempt 2 (after the final attempt) keeps the truth.
            let mut engine = MeshEngine::new();
            let late_final = BuildBudget::late_after_attempts(hang, Approximation::TimedOut, 2);
            let mesh = engine
                .build_named_with_budget(solid, None, &late_final, &|| false)
                .unwrap_or_else(|e| panic!("{name}: late final attempt failed: {e}"));
            assert!(late_final.expired(), "{name}: budget must expire after final attempt");
            assert!(mesh.exact_given_up().is_none(), "{name}: late truth must not say timed out");
            if *expect_exact {
                assert!(mesh.exact, "{name}: expected exact body");
                assert!((mesh.volume - straight_vol).abs() < 1e-3, "{name}: vol={}", mesh.volume);
            }
        }
    }

    #[test]
    fn late_truth_runs_a_single_exact_pass_by_kernel_counts() {
        const NAME: &str = "mesh_engine::tests::late_truth_runs_a_single_exact_pass_by_kernel_counts";
        if std::env::var_os("SOLID_SINGLE_PASS_CHILD").is_none() {
            // `exact_cost` reads process-global kernel counters; run alone in a child process
            // so sibling lib test threads never perturb the counts.
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .arg("--exact")
                .arg(NAME)
                .arg("--test-threads=1")
                .env("SOLID_SINGLE_PASS_CHILD", "1")
                .output()
                .unwrap();
            let out = String::from_utf8_lossy(&output.stdout);
            let err = String::from_utf8_lossy(&output.stderr);
            assert!(
                output.status.success() && out.contains("running 1 test") && out.contains("test result: ok. 1 passed"),
                "child test did not run {NAME} alone and pass ({}):\n{out}\n{err}",
                output.status,
            );
            return;
        }
        let hang = Duration::from_secs(
            include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap(),
        );
        let fillet = Solid::Fillet {
            solid: Box::new(Solid::Box { size: [40., 20., 30.] }),
            radius: 3.,
            edges: vec![[20., 10., 0.]],
        };
        let cut = Solid::Boolean {
            mode: BoolMode::Difference,
            a: Box::new(Solid::Box { size: [40., 20., 30.] }),
            tools: vec![Solid::Cylinder { radius: 4., top_radius: 4., height: 40. }],
        };
        let recipes = [("fillet3", &fillet, false), ("cut", &cut, true)];
        let allowances = [
            ("first", Approximation::TimedOut),
            ("last", Approximation::Stuck),
        ];

        for (name, solid, expects_boolean) in recipes {
            let (in_time, in_time_cost) = crate::exact_cost(|| {
                let mut engine = MeshEngine::new();
                let preview = engine.build_preview(solid, &|| false);
                let budget = BuildBudget::new(hang);
                engine.refine_with_budget(solid, preview, &budget, &|| false).unwrap()
            });
            assert!(in_time.exact, "{name}: in-time build must be exact");
            assert!(in_time_cost.volume_integrals > 0, "{name}: expected non-zero volume integrals");
            assert!(in_time_cost.faces_integrated > 0, "{name}: expected non-zero faces integrated");
            if expects_boolean {
                assert!(in_time_cost.booleans > 0, "{name}: expected non-zero kernel booleans");
            }

            for (label, cause) in &allowances {
                let mut retired = false;
                let mut expired = false;
                let (late, late_cost) = crate::exact_cost(|| {
                    let mut engine = MeshEngine::new();
                    let preview = engine.build_preview(solid, &|| false);
                    let budget = BuildBudget::late_after_attempt(hang, cause.clone());
                    let mesh = engine.refine_with_budget(solid, preview, &budget, &|| false).unwrap();
                    expired = budget.expired();
                    retired = engine.retired_wait.is_some();
                    mesh
                });
                assert!(expired, "{name} ({label}): late budget must expire after attempt");
                assert!(!retired, "{name} ({label}): worker must not retire on late Ready");
                assert!(late.exact, "{name} ({label}): late body must be exact");
                assert_eq!(late.approximation_reason(), None, "{name} ({label})");
                assert!((late.volume - in_time.volume).abs() < 1e-6, "{name} ({label}): {} vs {}", late.volume, in_time.volume);
                assert_eq!(
                    late_cost.booleans, in_time_cost.booleans,
                    "{name} ({label}): booleans must match single pass (late={}, in_time={})",
                    late_cost.booleans, in_time_cost.booleans
                );
                assert_eq!(
                    late_cost.volume_integrals, in_time_cost.volume_integrals,
                    "{name} ({label}): volume_integrals must match single pass (late={}, in_time={})",
                    late_cost.volume_integrals, in_time_cost.volume_integrals
                );
                assert_eq!(
                    late_cost.faces_integrated, in_time_cost.faces_integrated,
                    "{name} ({label}): faces_integrated must match single pass (late={}, in_time={})",
                    late_cost.faces_integrated, in_time_cost.faces_integrated
                );
            }
        }
    }

    #[test]
    fn build_named_retires_timed_out_worker_without_exact_until() {
        use makepad_csg_graph::BrepEngine;

        let hang = Duration::from_secs(
            include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap(),
        );
        // Poison a command engine's exact worker via a real zero-WorkTime `bounds` ask, then
        // call `build_named_with_budget` on a `tag.capture = true` Box: `bindings.prepare`
        // completes without calling `exact_until` and `for_command` skips `exact(&prepared, Exact)`,
        // so only `build_named`'s own `worker_timed_out` guard (lines 411-418) can retire it.
        let mut helper = MeshEngine::new();
        helper.exact.as_mut().unwrap().exchange_steps = Some(Vec::new());
        let heavy = Solid::Fillet {
            solid: Box::new(Solid::Box { size: [6., 30., 6.] }),
            radius: 1.,
            edges: vec![],
        };
        helper.build_within(&heavy, hang).unwrap();
        let mut steps = helper.exact.as_mut().unwrap().exchange_steps.take().unwrap();
        let mut engine = MeshEngine::for_command();
        for copies in [1u32, 3, 6] {
            if copies > 1 {
                let recipe = Solid::Boolean {
                    mode: BoolMode::Union,
                    a: Box::new(Solid::Box { size: [60., 12., 12.] }),
                    tools: (0..copies)
                        .map(|i| Solid::Placed {
                            solid: Box::new(heavy.clone()),
                            position: [-20. + 9. * f64::from(i), 0., 0.],
                            rotation: [0.; 3],
                        })
                        .collect(),
                };
                helper.exact.as_mut().unwrap().exchange_steps = Some(Vec::new());
                helper.build_within(&recipe, hang).unwrap();
                steps = helper.exact.as_mut().unwrap().exchange_steps.take().unwrap();
            }
            let exact = engine.exact.as_ref().expect("exact engine");
            let _ = WorkTime::new(Duration::ZERO).run(|| BrepEngine::bounds(exact.worker(), steps.clone()));
            if exact.timed_out() {
                break;
            }
        }
        assert!(
            engine.exact.as_ref().unwrap().timed_out(),
            "expected real bounds ask under zero WorkTime to set timed_out"
        );

        let mut cap = crate::NodeTag::new(1, "Block");
        cap.capture = true;
        let named_box = Solid::Box { size: [10., 20., 30.] }.tagged(cap);
        assert!(named_box.needs_pick_resolution());

        let budget = BuildBudget::new(hang);
        let first = engine
            .build_named_with_budget(&named_box, None, &budget, &|| false)
            .unwrap();
        assert!(
            !engine.exact.as_ref().unwrap().timed_out(),
            "build_named must retire and replace a timed-out worker even when exact_until did not run"
        );
        assert!(
            engine.retired_wait.is_some(),
            "build_named must record the retired worker wait"
        );
        assert!(
            first.exact_given_up().is_some(),
            "build_named must mark the preview timed out when worker_timed_out fired, got {:?}",
            first.approximation_reason()
        );
        // The replacement worker is healthy and builds exact bodies again.
        engine.preview_first = false;
        let next = engine.build_within(&Solid::Box { size: [10., 20., 30.] }, hang).unwrap();
        assert!(next.exact, "subsequent build after build_named retire was not exact: {:?}", next.approximation_reason());
        assert!((next.volume - 6000.).abs() < 1e-3);
    }
}
