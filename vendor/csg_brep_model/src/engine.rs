//! Exact bodies for the solid graph, on a thread of their own.
//!
//! The kernel recurses deeply, so one long-lived worker with a big stack runs every job: the
//! caller never does kernel work and can cancel. The worker keeps bodies by step key.
//! An identity placement shares its input's body and keeps its own face names.
//! A drag's preview, its commit and a slice at print detail build a body once and each cut
//! their own mesh at the requested chord. Each key caches its exact measure and entities.
//! An edit rebuilds only the steps it changed.
//!
//! A body depends on its step and its inputs alone, never on what the worker did before:
//! each new body builds on a renewed kernel (`Kernel::renewed`: nothing an earlier call left on
//! it, its random draws seeded from the step's key), from copies of its inputs as their steps
//! made them. A mesh or a query reads a copy of its own on a renewed kernel too: what it works
//! out on the body it reads (a tessellation keeps its trim curves there) reaches no other.
//!
//! The worker runs under the process's CPU budget at the class of the job it serves: the
//! highest class waiting first, the oldest of a class first, with checkpoints between steps
//! and inside the kernel. A Background job gives way at its next checkpoint to a job of a
//! higher class sent meanwhile: it unwinds as a cancel does, keeps the steps it finished and
//! waits again, first of its class. A caller lends its own token while it waits. The worker
//! starts at its first body: a document without B-rep parts never pays for one.

mod threads;
pub use threads::{kernel_threads, KernelThreads};

use crate::guard::{DiagnosticKind, caught, guarded, stack_size, BrepError, CancelToken};
use crate::names::{self, Names};
use crate::ops::{self, Body};
use crate::profile::Frame;
use crate::query::{self, EdgeInfo, EdgeShape};
use crate::tess::{tessellate, TessOptions};
use makepad_csg_brep::kernel::Kernel;
use makepad_csg_brep::math::{Point3, Vec3, EFF_ZERO};
use makepad_csg_brep::query::api_queries::face_internal_point;
use makepad_csg_brep::topology::{brep, FaceId};
use makepad_csg_cad::split;
use makepad_csg_graph::edges::{EdgeFilter, EdgeKind, EdgeSel, Face, FaceName, Role};
use makepad_csg_graph::eval::plane_frame;
use makepad_csg_graph::{BoolMode, BrepAt, BrepEngine, BrepEntity, BrepFailure, BrepMeasure, BrepOp, BrepStep, BrepTaken, FilletMode, HoleKind, Key, MirrorPlane, Open, SplitPiece, SplitPins, StepNote, TriMesh};
use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

/// How many distinct bodies stay on the worker. The committed build's steps go out last.
const KEEP_BODIES: usize = 64;
/// How many meshes stay on the worker, likewise: a few bodies' display and print detail.
const KEEP_MESHES: usize = 32;
/// How many steps' notes stay, the least recently built or asked for out first: a host asks for
/// the notes of the steps it shows at each build, so theirs stay however many it made since.
const KEEP_NOTES: usize = 256;
/// Chords below this are print detail (mm): a slice's mesh, which speaks for no job (the slice
/// says its own stages).
const PRINT_DETAIL: f64 = 0.02;
/// The longest kernel work goes between two checkpoints of its CPU permit while no one waits
/// for the permit: the budget keeps account of how often its holders check in.
const CHECKPOINT_EVERY: Duration = Duration::from_millis(5);

/// The chord a point query meshes a body at when nothing meshed it yet (mm).
const AT_CHORD: f64 = 0.05;
/// The chord of the mesh a split plans its pins on (mm): their room to a tenth of a millimetre.
const SPLIT_CHORD: f64 = 0.1;

/// A failed exact request before adapting to Makepad's message-only trait.
#[derive(Debug)]
pub struct Diagnostic {
    pub step: Option<Key>,
    pub lost: Option<usize>,
    pub message: String,
    pub kind: DiagnosticKind,
}

impl Diagnostic {
    fn new(kind: DiagnosticKind, message: impl Into<String>) -> Self {
        Self { step: None, lost: None, kind, message: message.into() }
    }
}

impl std::fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(&self.message) }
}

impl std::error::Error for Diagnostic {}

impl From<Diagnostic> for BrepFailure {
    fn from(diagnostic: Diagnostic) -> Self {
        Self { step: diagnostic.step, lost: diagnostic.lost, message: diagnostic.message }
    }
}

/// Worker-owned geometry queried in one read, without tracing face names through history.
pub struct DisplayProperties {
    pub volume: f64,
    pub centre: [f64; 3],
    pub bounds: ([f64; 3], [f64; 3]),
    pub edges: Vec<BrepEntity>,
    pub faces: Vec<BrepEntity>,
    pub cylinders: HashMap<u32, ([f64; 3], [f64; 3], f64)>,
    /// Faces reported flat (`normal.is_some()`) that the kernel does not hold as a `Plane`.
    pub non_plane_flat_faces: HashSet<u32>,
    /// For each `(edge_id, face_id)` touching a face in `non_plane_flat_faces`, the largest
    /// distance (mm) between `surface(uv_trim)` and the edge's 3D curve, or `None` if unmeasured.
    pub non_plane_flat_trim_gaps: HashMap<(u32, u32), Option<f64>>,
    /// Count of chamfer targets whose rails could not be fully measured on this recipe (N-511 (d3)).
    pub chamfer_unmeasured: usize,
    /// Sweeps of corners welded by chamfers in this body (N-694).
    pub chamfer_weld: ops::ChamferWeld,
}

// A swept circular arc can be stored as a rational extrusion surface. Use
// the kernel's cylinder recognizer on its net, before meshing the face.
fn display_cylinder(k: &Kernel, surface: &makepad_csg_brep::surface::surface::Surface) -> Option<([f64; 3], [f64; 3], f64)> {
    use makepad_csg_brep::surface::{cone::Cone, surface::SurfaceKind};
    let swept;
    let cone = match surface.kind() {
        SurfaceKind::Cone(cone) if cone.is_cylinder() => cone.as_ref(),
        SurfaceKind::SurfOfExtrusion(_) => {
            let SurfaceKind::SurfOfExtrusion(extrusion) = surface.kind_with_nurb(k).ok()? else { return None };
            swept = Cone::is_nurb_surface_cylinder(k, extrusion.base(), 1.).ok()??;
            &swept
        }
        _ => return None,
    };
    let frame = cone.rev().position();
    Some((frame.origin().to_array(), frame.z_axis().to_array(), cone.base_radius()))
}

/// The sharp-edge selector needs the rails and supporting planes only.
pub struct FinishEdges {
    pub edges: Vec<BrepEntity>,
    pub planes: HashMap<u32, [f64; 3]>,
}

type BodyRead = Box<dyn Fn(&Kernel, &mut Body) -> Result<(), BrepError> + Send>;

/// A caller-owned exact generator, rebuilt by key after cache eviction on the kernel worker.
pub type BodySource = Arc<dyn Fn(&mut Kernel) -> Result<Body, BrepError> + Send + Sync>;
enum Want {
    Read(BodyRead),
    Display,
    Mesh(f64),
    Bounds,
    Centroid,
    Volume,
    Measure,
    Entities,
    FinishEdges,
    At([f64; 3], f64),
    /// The body chamfered as before the exact Chamfer kept Size ([`Engine::chamfer_as_before`]).
    ChamferAsBefore { edges: EdgeSel, size: f64, chord: f64 },
}

enum Answer {
    Read,
    Display(DisplayProperties),
    Mesh(Arc<TriMesh>),
    Bounds([f64; 3], [f64; 3]),
    Centroid([f64; 3]),
    Volume(f64),
    Measure(BrepMeasure),
    Entities(Vec<BrepEntity>, Vec<BrepEntity>),
    FinishEdges(FinishEdges),
    At(BrepAt),
    ChamferAsBefore(ChamferBuiltAsBefore),
}

/// A body chamfered as this kernel did before the exact Chamfer kept Size
/// ([`Engine::chamfer_as_before`], decision N-640).
#[derive(Clone, Debug)]
pub struct ChamferBuiltAsBefore {
    /// Its triangles, at the chord asked for, with the kernel's normals.
    pub mesh: Arc<TriMesh>,
    /// Its exact volume, mm3.
    pub volume: f64,
    /// The angles inside the part along the bevelled edges, before the bevel.
    pub angles: ops::ChamferAngles,
}

struct Job {
    cpu: Option<Arc<std::sync::atomic::AtomicU64>>,
    steps: Vec<BrepStep>,
    want: Want,
    cancel: CancelToken,
    /// The job the caller works for: the steps report on it.
    job: Option<makepad_jobs::JobReporter>,
    /// The caller's CPU budget class: the work runs at it.
    class: u8,
    reply: Sender<Result<Answer, Diagnostic>>,
}

/// The process's one engine. The thread starts here, at the first body.
pub fn engine() -> Arc<dyn BrepEngine> {
    static ENGINE: OnceLock<Arc<Engine>> = OnceLock::new();
    ENGINE.get_or_init(|| Arc::new(Engine::default())).clone()
}

/// See [`engine`]. Its worker ends with it.
#[derive(Default)]
pub struct Engine {
    timed_out: std::sync::atomic::AtomicBool,
    // A cancelled caller can leave before the worker reaches its next checkpoint.
    abandoned: Mutex<Option<Receiver<Result<Answer, Diagnostic>>>>,
    jobs: OnceLock<Mutex<Sender<Job>>>,
    thread_id: OnceLock<std::thread::ThreadId>,
    shared: Arc<Shared>,
}

/// What the worker and its callers both read.
#[derive(Default)]
struct Shared {
    sources: Mutex<HashMap<Key, BodySource>>,
    instances: Mutex<HashSet<Key>>,
    waiting_for_cpu: Arc<std::sync::atomic::AtomicBool>,
    /// The step keys of the bodies the worker keeps, with what each step's written selections
    /// took ([`BrepEngine::taken`]).
    held: Mutex<HashMap<Key, Held>>,
    /// The bed's committed step keys. The worker takes a snapshot when it needs to evict.
    committed: Mutex<Arc<HashSet<Key>>>,
    /// What steps noted when built ([`BrepEngine::note`]), with when each was last built or asked
    /// for, and the clock of those: kept past the step's body, since a mesh made from it may
    /// still show.
    notes: Mutex<(HashMap<Key, (StepNote, u64)>, u64)>,
    /// Jobs of a class above Background sent and not started: a Background job running gives way
    /// while there are any. Reserve before delivery; a failed send releases its reservation.
    ahead: AtomicUsize,
}

struct Held {
    taken: Vec<BrepTaken>,
    measure: Option<BrepMeasure>,
}

impl Shared {
    fn send_counted<E>(&self, class: u8, send: impl FnOnce() -> Result<(), E>) -> Result<(), E> {
        if class >= makepad_cpu_budget::BACKGROUND {
            return send();
        }
        self.ahead.fetch_add(1, Ordering::Release);
        let result = send();
        if result.is_err() {
            self.ahead.fetch_sub(1, Ordering::AcqRel);
        }
        result
    }

    fn committed(&self) -> MutexGuard<'_, Arc<HashSet<Key>>> {
        self.committed.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// The held keys: an insert or a removal leaves the set whole, whatever unwound meanwhile.
    fn held(&self) -> MutexGuard<'_, HashMap<Key, Held>> {
        self.held.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Step `key`'s note, as used now. O(1); O(KEEP_NOTES) when one goes out.
    fn note(&self, key: Key, note: Option<StepNote>) -> Option<StepNote> {
        let mut guard = self.notes.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let (notes, clock) = &mut *guard;
        *clock += 1;
        let now = *clock;
        if let Some(note) = note {
            notes.insert(key, (note, now));
            if notes.len() > KEEP_NOTES {
                if let Some(oldest) = notes.iter().min_by_key(|(_, (_, used))| *used).map(|(k, _)| *k) {
                    notes.remove(&oldest);
                }
            }
        }
        notes.get_mut(&key).map(|(note, used)| {
            *used = now;
            *note
        })
    }
}

impl Engine {
    /// Replace the source definitions when lowering a fresh graph. Registered keys include their content.
    pub fn clear_sources(&self) {
        self.shared.sources.lock().unwrap().clear();
        self.shared.instances.lock().unwrap().clear();
    }
    /// A copied placement has its own lineage. Its key must differ from an ordinary placement.
    pub fn register_instance(&self, key: Key) {
        self.shared.instances.lock().unwrap().insert(key);
    }
    pub fn register_source(&self, key: Key, source: BodySource) {
        self.shared.sources.lock().unwrap().insert(key, source);
    }

    /// Record that the host replaced this worker after its deadline.
    pub fn retire(&self) {
        if let Some(&id) = self.thread_id.get() {
            threads::retire(id);
        }
    }

    /// Admission state outlives a retired worker. A caller can avoid adding
    /// more waiting threads while the same CPU budget is still exhausted.
    pub fn waiting_for_cpu(&self) -> Arc<std::sync::atomic::AtomicBool> {
        self.shared.waiting_for_cpu.clone()
    }
    pub fn entities_cancellable(&self, steps: Vec<BrepStep>, cancelled: Option<&dyn Fn() -> bool>) -> Result<(Vec<BrepEntity>, Vec<BrepEntity>), Diagnostic> {
        match self.ask(steps, Want::Entities, cancelled)? {
            Answer::Entities(e, f) => Ok((e, f)),
            _ => Err(gone()),
        }
    }

    /// Read an isolated copy of the final exact body on its owning thread.
    pub fn read_body<T: Send + 'static>(&self, steps: Vec<BrepStep>,
        read: impl Fn(&Kernel, &mut Body) -> Result<T, BrepError> + Send + 'static,
    ) -> Result<T, BrepFailure> {
        self.read_body_cancellable(steps, None, read).map_err(Into::into)
    }

    pub fn read_body_cancellable<T: Send + 'static>(&self, steps: Vec<BrepStep>, cancelled: Option<&dyn Fn() -> bool>,
        read: impl Fn(&Kernel, &mut Body) -> Result<T, BrepError> + Send + 'static,
    ) -> Result<T, Diagnostic> {
        let (send, receive) = channel();
        let job = Box::new(move |k: &Kernel, b: &mut Body| {
            send.send(read(k, b)?).map_err(|_| BrepError::Cancelled)
        });
        self.ask(steps, Want::Read(job), cancelled)?;
        receive.recv().map_err(|_| gone())
    }

    pub fn mesh_diagnostic(&self, steps: Vec<BrepStep>, chord: f64, cancelled: Option<&dyn Fn() -> bool>) -> Result<Arc<TriMesh>, Diagnostic> {
        match self.ask(steps, Want::Mesh(chord), cancelled)? {
            Answer::Mesh(mesh) => Ok(mesh),
            _ => Err(gone()),
        }
    }

    pub fn finish_edges(&self, steps: Vec<BrepStep>, cancelled: &dyn Fn() -> bool) -> Result<FinishEdges, Diagnostic> {
        match self.ask(steps, Want::FinishEdges, Some(cancelled))? {
            Answer::FinishEdges(data) => Ok(data),
            _ => Err(gone()),
        }
    }

    pub fn display_properties(&self, steps: Vec<BrepStep>, cancelled: &dyn Fn() -> bool) -> Result<DisplayProperties, Diagnostic> {
        match self.ask(steps, Want::Display, Some(cancelled))? {
            Answer::Display(properties) => Ok(properties),
            _ => Err(gone()),
        }
    }

    /// The body `steps` make, chamfered on `edges` by `size` as this kernel built a Chamfer
    /// before it kept Size along each face ([`ops::chamfer_as_before`]), for a Chamfer the
    /// exact build refuses at Size (decision N-640): its triangles at `chord`, its exact volume
    /// and the angles along its edges. Nothing of it is kept, here or in any step: it is the
    /// answer to this question alone, so a later ask for the Chamfer's own step never meets it.
    pub fn chamfer_as_before(&self, steps: Vec<BrepStep>, edges: EdgeSel, size: f64, chord: f64, cancelled: Option<&dyn Fn() -> bool>) -> Result<ChamferBuiltAsBefore, Diagnostic> {
        match self.ask(steps, Want::ChamferAsBefore { edges, size, chord }, cancelled)? {
            Answer::ChamferAsBefore(built) => Ok(built),
            _ => Err(gone()),
        }
    }

    /// A finish guard compares volumes without re-enumerating the body's topology.
    pub fn volume_cancellable(&self, steps: Vec<BrepStep>, cancelled: &dyn Fn() -> bool) -> Result<f64, Diagnostic> {
        match self.ask(steps, Want::Volume, Some(cancelled))? {
            Answer::Volume(v) => Ok(v),
            _ => Err(gone()),
        }
    }

    fn send(&self, job: Job) -> Result<(), String> {
        let jobs = self.jobs.get_or_init(|| {
            let (tx, rx) = channel::<Job>();
            let shared = self.shared.clone();
            match threads::spawn(move || serve(rx, shared)) {
                Ok(id) => { let _ = self.thread_id.set(id); }
                Err(e) => eprintln!("[brep] the worker thread did not start: {e}"),
            }
            Mutex::new(tx)
        });
        let jobs = jobs.lock().map_err(|_| "the B-rep worker is gone".to_string())?;
        self.shared.send_counted(job.class, || jobs.send(job))
            .map_err(|_| "the B-rep worker is gone".to_string())
    }

    /// Whether this worker was abandoned for time and can accept no more asks (N-505).
    pub fn timed_out(&self) -> bool {
        self.timed_out.load(Ordering::Acquire)
    }

    fn ask(&self, steps: Vec<BrepStep>, want: Want, cancelled: Option<&dyn Fn() -> bool>) -> Result<Answer, Diagnostic> {
        if self.timed_out.load(Ordering::Acquire) {
            return Err(gone());
        }
        let started = Instant::now();
        // Standalone kernel clients (including STEP) have no recipe clock to inherit.
        // Under the gate, account their CPU too, so waiting for admission costs no budget.
        let standalone = if crate::work_time::account().is_none() && crate::work_time::test_hang_limit().is_some() {
            Some(crate::work_time::WorkTime::new(Duration::from_secs(5)))
        } else { None };
        if let Some(budget) = standalone {
            return budget.run(|| self.ask(steps, want, cancelled));
        }
        let cpu = crate::work_time::account();
        let expired = || crate::work_time::host_expired().unwrap_or_else(|| started.elapsed() >= Duration::from_secs(5));
        {
            let mut abandoned = self.abandoned.lock().unwrap();
            if let Some(previous) = abandoned.as_ref() {
                while matches!(previous.recv_timeout(Duration::from_millis(5)), Err(RecvTimeoutError::Timeout)) {
                    if cancelled.is_some_and(|c| c()) {
                        return Err(Diagnostic::new(DiagnosticKind::Cancelled, "The previous exact operation is still stopping."));
                    }
                    if expired() {
                        return Err(Diagnostic::new(DiagnosticKind::TimedOut, "The previous exact operation is still stopping."));
                    }
                }
                *abandoned = None;
            }
        }
        let (reply, answer) = channel();
        let cancel = CancelToken::new();
        let class = makepad_cpu_budget::thread_class().unwrap_or(makepad_cpu_budget::VISIBLE);
        self.send(Job { cpu: cpu.clone(), steps, want, cancel: cancel.clone(), job: makepad_jobs::current(), class, reply }).map_err(|message| Diagnostic::new(DiagnosticKind::General, message))?;
        // Waiting is no work: the caller's token is the budget's until the answer is in.
        let _lent = Lent::new();
        loop {
            match answer.recv_timeout(Duration::from_millis(5)) {
                Ok(a) => return a,
                Err(RecvTimeoutError::Disconnected) => return Err(gone()),
                Err(RecvTimeoutError::Timeout) => {
                    if cancelled.is_some_and(|c| c()) {
                        cancel.cancel();
                        *self.abandoned.lock().unwrap() = Some(answer);
                        return Err(Diagnostic::new(DiagnosticKind::Cancelled, "cancelled"));
                    }
                    // A loop without kernel checkpoints cannot be unwound by another thread.
                    // Stop queuing work on this worker and let the host use its fallback.
                    if expired() {
                        cancel.cancel();
                        self.timed_out.store(true, Ordering::Release);
                        return Err(Diagnostic::new(DiagnosticKind::TimedOut, "exact worker timed out"));
                    }
                }
            }
        }
    }
}

fn gone() -> Diagnostic {
    Diagnostic::new(DiagnosticKind::General, "the B-rep worker is gone")
}

/// The calling thread's CPU token, lent to the budget while this lives.
struct Lent(bool);

impl Lent {
    fn new() -> Lent {
        Lent(makepad_cpu_budget::lend())
    }
}

impl Drop for Lent {
    fn drop(&mut self) {
        if self.0 {
            makepad_cpu_budget::take_back();
        }
    }
}

impl BrepEngine for Engine {
    fn mesh(&self, steps: Vec<BrepStep>, chord: f64, cancelled: Option<&dyn Fn() -> bool>) -> Result<Arc<TriMesh>, BrepFailure> {
        self.mesh_diagnostic(steps, chord, cancelled).map_err(Into::into)
    }
    fn bounds(&self, steps: Vec<BrepStep>) -> Result<([f64; 3], [f64; 3]), BrepFailure> {
        match self.ask(steps, Want::Bounds, None)? {
            Answer::Bounds(lo, hi) => Ok((lo, hi)),
            _ => Err(gone().into()),
        }
    }
    fn centroid(&self, steps: Vec<BrepStep>) -> Result<[f64; 3], BrepFailure> {
        match self.ask(steps, Want::Centroid, None)? {
            Answer::Centroid(p) => Ok(p),
            _ => Err(gone().into()),
        }
    }
    fn measured(&self, key: Key) -> Option<BrepMeasure> {
        self.shared.held().get(&key)?.measure
    }
    fn measure(&self, steps: Vec<BrepStep>) -> Result<BrepMeasure, BrepFailure> {
        match self.ask(steps, Want::Measure, None)? {
            Answer::Measure(m) => Ok(m),
            _ => Err(gone().into()),
        }
    }
    fn entities(&self, steps: Vec<BrepStep>) -> Result<(Vec<BrepEntity>, Vec<BrepEntity>), BrepFailure> {
        self.entities_cancellable(steps, None).map_err(Into::into)
    }
    fn at(&self, steps: Vec<BrepStep>, p: [f64; 3], reach: f64) -> Result<BrepAt, BrepFailure> {
        match self.ask(steps, Want::At(p, reach), None)? {
            Answer::At(a) => Ok(a),
            _ => Err(gone().into()),
        }
    }
    fn built(&self, keys: &[Key]) -> bool {
        let held = self.shared.held();
        keys.iter().all(|k| held.contains_key(k))
    }
    fn keep(&self, keys: Vec<Key>) {
        let mut next = Arc::new(keys.into_iter().collect());
        std::mem::swap(&mut *self.shared.committed(), &mut next);
    }
    fn taken(&self, key: Key) -> Option<Vec<BrepTaken>> {
        self.shared.held().get(&key).map(|held| held.taken.clone())
    }
    fn note(&self, key: Key) -> Option<StepNote> {
        self.shared.note(key, None)
    }
}

/// The worker's loop: of the jobs waiting, the one of the highest class first (the budget's
/// classes count down), the oldest of it.
fn serve(jobs: Receiver<Job>, shared: Arc<Shared>) {
    let mut w = Worker::new(shared.clone());
    let mut waiting: Vec<Job> = Vec::new();
    loop {
        if waiting.is_empty() {
            match jobs.recv() {
                Ok(job) => waiting.push(job),
                Err(_) => return,
            }
        }
        waiting.extend(jobs.try_iter());
        let Some(next) = (0..waiting.len()).min_by_key(|&i| waiting[i].class) else { continue };
        let job = waiting.remove(next);
        if job.class < makepad_cpu_budget::BACKGROUND {
            shared.ahead.fetch_sub(1, Ordering::AcqRel);
        }
        match w.serve(&job) {
            Served::Answer(answer) => {
                let _ = job.reply.send(answer);
            }
            // It goes on where it was once the jobs it gave way to are done.
            Served::GaveWay => waiting.insert(0, job),
        }
    }
}

/// What came of serving a job.
enum Served {
    Answer(Result<Answer, Diagnostic>),
    /// A Background job gave way to a job of a higher class: the steps it finished are kept.
    GaveWay,
}

thread_local! {
    /// The worker's CPU permit while it runs a job, and when it last checked in with it.
    static PERMIT: Cell<Option<(u32, Instant)>> = const { Cell::new(None) };
    /// While the worker runs a Background job: the count of jobs it gives way to.
    static GIVES_WAY: RefCell<Option<Arc<Shared>>> = const { RefCell::new(None) };
    /// The job running gave way: its run unwound at a checkpoint.
    static GAVE_WAY: Cell<bool> = const { Cell::new(false) };
}

/// A permit of the CPU budget at a job's class, held while the worker runs the job.
struct Permit;

impl Permit {
    fn admit(class: u8, shared: &Arc<Shared>) -> Permit {
        makepad_cpu_budget::set_thread_class(class);
        let permit = makepad_cpu_budget::admit(class, makepad_cpu_budget::APP, "B-rep");
        PERMIT.with(|p| p.set(Some((permit, Instant::now()))));
        GIVES_WAY.with(|g| *g.borrow_mut() = (class >= makepad_cpu_budget::BACKGROUND).then(|| shared.clone()));
        GAVE_WAY.with(|g| g.set(false));
        Permit
    }
}

impl Drop for Permit {
    fn drop(&mut self) {
        GIVES_WAY.with(|g| g.borrow_mut().take());
        if let Some((permit, _)) = PERMIT.with(Cell::take) {
            makepad_cpu_budget::release(permit);
        }
    }
}

/// The worker's checkpoint, between steps and from inside the kernel: a Background job gives way
/// to a job of a higher class sent meanwhile (it unwinds as a cancel does: the kernel is renewed
/// for whatever runs next); the permit goes to a higher class waiting for one and comes back when
/// there is room.
fn checkpoint() {
    if GIVES_WAY.with(|g| g.borrow().as_ref().is_some_and(|s| s.ahead.load(Ordering::Acquire) > 0)) {
        GAVE_WAY.with(|g| g.set(true));
        std::panic::resume_unwind(Box::new(makepad_csg_brep::limits::Unwound::Cancelled));
    }
    PERMIT.with(|p| {
        if let Some((permit, at)) = p.get() {
            if makepad_cpu_budget::should_yield(permit) || at.elapsed() >= CHECKPOINT_EVERY {
                crate::work_time::checkpoint();
                p.set(Some((makepad_cpu_budget::checkpoint(permit, 0, ""), Instant::now())));
            }
        }
    });
}

/// The meshes the worker keeps, by body and chord: each with the face (as the body lists its
/// faces) of every triangle, and when it was last used.
type Meshes = HashMap<(Key, u64), (Arc<TriMesh>, Arc<Vec<u32>>, u64)>;

/// A step the worker keeps.
struct Kept {
    /// A finish measures its volume; publication can reuse the same first moments.
    volume_centre: Option<(f64, [f64; 3])>,
    checked: Option<ops::BodyCheck>,
    /// Shared with identity placements. Kernel work that changes a body takes a private copy.
    body: Rc<Body>,
    used: u64,
    measure: Option<BrepMeasure>,
    entities: Option<(Vec<BrepEntity>, Vec<BrepEntity>)>,
    /// Its faces' names in the body's face order, once something asked ([`Worker::names_of`]).
    names: Option<Arc<Vec<Names>>>,
    chamfer_unmeasured: usize,
    chamfer_weld: ops::ChamferWeld,
}

struct Worker {
    shared: Arc<Shared>,
    /// The step being built: a failure belongs to it.
    failing: Option<Key>,
    /// The kernel of the step or read under way, renewed for each.
    kernel: Kernel,
    /// Copies of inputs the step being built took: each its own key domain.
    serial: u64,
    bodies: HashMap<Key, Kept>,
    /// Distinct allocations in `bodies`. Only kept keys own references between steps.
    body_count: usize,
    meshes: Meshes,
    clock: u64,
    /// The names of the first input of the step being built, when its selection names faces.
    input_names: Option<Arc<Vec<Names>>>,
    /// What the written selections of the step being built took.
    taken: Vec<BrepTaken>,
    /// What the step being built noted.
    note: Option<StepNote>,
    /// Unmeasured chamfer target count recorded by the step being built.
    chamfer_unmeasured: usize,
    chamfer_weld: ops::ChamferWeld,
}

/// The body's entity for each of a copy's: `copy` and `body` list them in the same order.
fn as_listed<T: Copy + Eq + std::hash::Hash>(copy: Vec<T>, body: Vec<T>) -> Result<impl Fn(T) -> Result<T, BrepError>, BrepError> {
    if copy.len() != body.len() {
        return Err(BrepError::Kernel("a copy lists other entities than its body".into()));
    }
    let of: HashMap<T, T> = copy.into_iter().zip(body).collect();
    Ok(move |id| of.get(&id).copied().ok_or_else(|| BrepError::Kernel("an entity the copy does not list".into())))
}

/// Body `body`'s mesh within `chord`, from `copy` (a copy of it), with the face of each
/// triangle as the body lists its faces.
fn mesh_of(k: &Kernel, copy: &mut Body, body: &Body, chord: f64) -> Result<(Arc<TriMesh>, Arc<Vec<u32>>), BrepError> {
    let mut t = tessellate(k, copy, &TessOptions { chord, ..TessOptions::default() })
        .map_err(|error| error.classify(DiagnosticKind::Triangles))?;
    if t.chord > chord {
        return Err(BrepError::Classified {
            kind: DiagnosticKind::TriangleBudget, message: "the requested chord exceeds the triangle budget".into(),
        });
    }
    let listed = brep::p1::faces(copy, None)?;
    let face = as_listed(listed.clone(), brep::p1::faces(body, None)?)?;
    let of: HashMap<u32, u32> = listed.into_iter().map(|f| Ok((f.index() as u32, face(f)?.index() as u32))).collect::<Result<_, BrepError>>()?;
    let tri_face: Vec<u32> = t.tri_face.iter().map(|f| of.get(f).copied().unwrap_or(u32::MAX)).collect();
    t.mesh.tags.clone_from(&tri_face);
    Ok((Arc::new(t.mesh), Arc::new(tri_face)))
}

/// Closed-form integrals of the single untrimmed sphere or torus. Its only
/// topological edges are periodic seams. A trimmed face takes the general path.
fn whole_round(k: &Kernel, body: &mut Body, original: &Body, op: &BrepOp) -> Result<Option<DisplayProperties>, BrepError> {
    use makepad_csg_brep::surface::surface::SurfaceKind;
    use std::f64::consts::PI;
    if !matches!(op, BrepOp::Sphere { .. } | BrepOp::Torus { .. }) { return Ok(None); }
    let ids = brep::p1::faces(body, None)?;
    let original_ids = brep::p1::faces(original, None)?;
    let ([id], [original_id]) = (ids.as_slice(), original_ids.as_slice()) else { return Ok(None) };
    let Some(surface) = &body.face(*id)?.surface else { return Ok(None) };
    let (kind, volume, area) = match surface.kind() {
        SurfaceKind::Sphere(s) => ("sphere", 4. * PI * s.radius().powi(3) / 3., 4. * PI * s.radius().powi(2)),
        SurfaceKind::Torus(t) => ("torus", 2. * PI.powi(2) * t.major_radius() * t.minor_radius().powi(2), 4. * PI.powi(2) * t.major_radius() * t.minor_radius()),
        _ => return Ok(None),
    };
    let bounds = query::bounds(k, body)?;
    let centre = std::array::from_fn(|i| 0.5 * (bounds.0[i] + bounds.1[i]));
    let face = BrepEntity { id: original_id.index(), kind, size: area, at: centre, normal: None, convex: false, smooth: false,
        radius: None, names: Vec::new(), faces: Vec::new(), points: Vec::new() };
    Ok(Some(DisplayProperties {
        volume,
        centre,
        bounds,
        edges: Vec::new(),
        faces: vec![face],
        cylinders: HashMap::new(),
        non_plane_flat_faces: HashSet::new(),
        non_plane_flat_trim_gaps: HashMap::new(),
        chamfer_unmeasured: 0,
        chamfer_weld: Default::default(),
    }))
}

/// Body `body`'s (edges, faces) from `copy` (a copy of it), named as the body names them (`names`:
/// its faces' names in its face order, when they could be worked out).
fn listed_edges(k: &Kernel, copy: &mut Body, body: &Body) -> Result<Vec<BrepEntity>, BrepError> {
    let edge = as_listed(brep::p1::edges(copy, None)?, brep::p1::edges(body, None)?)?;
    let face = as_listed(brep::p1::faces(copy, None)?, brep::p1::faces(body, None)?)?;
    query::edges(k, copy)?
        .into_iter()
        .map(|e| {
            let points = match e.shape {
                EdgeShape::Line => vec![e.start, e.end],
                _ => query::sampled(k, copy, e.id, query::OUTLINE)?.unwrap_or(e.points),
            };
            Ok(BrepEntity {
                id: edge(e.id)?.index(),
                kind: shape_name(e.shape),
                size: e.length,
                at: e.mid,
                normal: None,
                convex: e.convex,
                smooth: e.smooth,
                radius: e.radius,
                names: Vec::new(),
                faces: names::edge_faces(copy, e.id)?.into_iter().map(|f| face(f).map(|f| f.index())).collect::<Result<_, _>>()?,
                points,
            })
        })
        .collect()
}

fn entities_of(k: &Kernel, copy: &mut Body, body: &Body, names: Option<&Vec<Names>>) -> Result<(Vec<BrepEntity>, Vec<BrepEntity>), BrepError> {
    // The copy numbers its edges and faces afresh, and lists them in the body's order.
    let edges = listed_edges(k, copy, body)?;
    let face = as_listed(brep::p1::faces(copy, None)?, brep::p1::faces(body, None)?)?;
    let face_order = names::faces_of(copy)?;
    let named = |f: FaceId| -> Vec<FaceName> {
        match (names, face_order.iter().position(|g| *g == f)) {
            (Some(n), Some(i)) => n.get(i).map(|s| s.iter().cloned().collect()).unwrap_or_default(),
            _ => Vec::new(),
        }
    };
    let faces = query::faces(k, copy)?
        .into_iter()
        .map(|f| Ok(BrepEntity { id: face(f.id)?.index(), kind: f.kind, size: f.area, at: f.centroid, normal: f.normal, convex: false, smooth: false, radius: None, names: named(f.id), faces: Vec::new(), points: Vec::new() }))
        .collect::<Result<Vec<BrepEntity>, BrepError>>()?;
    Ok((edges, faces))
}

/// What of body `key` is at `p`: the face of the nearest triangle of its meshes, and the sharp
/// edge within `reach` nearest it (`edges`: its entities) with its tangent chain. A smooth edge
/// shows no line, so the face is what is there.
fn at(meshes: &Meshes, key: &Key, edges: &[BrepEntity], p: [f64; 3], reach: f64) -> BrepAt {
    let found = meshes.iter().filter(|((k, _), _)| k == key).filter_map(|(_, (mesh, faces, _))| query::nearest_face(mesh, faces, p)).filter(|(f, _)| *f != u32::MAX).min_by(|a, b| a.1.total_cmp(&b.1));
    let edge = edges.iter().filter(|e| !e.smooth).map(|e| (e.id, names::polyline_distance(&e.points, p))).filter(|(_, d)| *d <= reach).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(id, _)| id);
    let chain = match edge {
        Some(e) => {
            let sampled: Vec<(u32, &[[f64; 3]])> = edges.iter().map(|e| (e.id, &e.points[..])).collect();
            names::chain(&sampled, &[e])
        }
        None => Vec::new(),
    };
    BrepAt { face: found.map(|f| f.0), off: found.map_or(f64::MAX, |f| f.1), edge, chain }
}

/// A step's kernel draws from its key: the same step draws the same.
fn seed(key: &Key) -> u64 {
    let mut word = [0u8; 8];
    word.copy_from_slice(&key[..8]);
    u64::from_le_bytes(word)
}

impl Worker {
    fn new(shared: Arc<Shared>) -> Worker {
        Worker { shared, failing: None, kernel: ops::new_kernel(), serial: 0, bodies: HashMap::new(), body_count: 0, meshes: HashMap::new(), clock: 0, input_names: None, taken: Vec::new(), note: None, chamfer_unmeasured: 0, chamfer_weld: Default::default() }
    }

    fn serve(&mut self, job: &Job) -> Served {
        if job.cancel.is_cancelled() {
            return Served::Answer(Err(Diagnostic::new(DiagnosticKind::Cancelled, BrepError::Cancelled.to_string())));
        }
        self.shared.waiting_for_cpu.store(true, Ordering::Release);
        let _permit = Permit::admit(job.class, &self.shared);
        self.shared.waiting_for_cpu.store(false, Ordering::Release);
        self.failing = None;
        // A call that failed or unwound leaves no half-made body: a step's body is kept once
        // it is whole, and the next step or read renews the kernel it left.
        let answer = crate::work_time::on_worker(job.cpu.clone(), ||
            makepad_jobs::with_current(job.job.clone(), || guarded(stack_size(), &job.cancel, Some(checkpoint), || self.run(&job.steps, &job.want))));
        self.evict(job.steps.last().map(|s| s.key));
        if GAVE_WAY.with(Cell::take) {
            return Served::GaveWay;
        }
        Served::Answer(answer.map_err(|e| Diagnostic {
            step: self.failing,
            lost: match &e { BrepError::Lost { index, .. } => Some(*index), _ => None },
            message: e.to_string(),
            kind: e.diagnostic_kind(),
        }))
    }

    fn evict(&mut self, answer: Option<Key>) {
        if self.body_count > KEEP_BODIES {
            let committed = self.shared.committed().clone();
            let mut warned = false;
            while self.body_count > KEEP_BODIES {
                let oldest = self.bodies.iter()
                    .filter(|(key, _)| Some(**key) != answer)
                    .min_by_key(|(key, kept)| (committed.contains(*key), kept.used));
                let Some((&key, kept)) = oldest else { break };
                if !warned && committed.contains(&key) {
                    eprintln!("[brep] the committed build and current answer exceed the {KEEP_BODIES}-body budget; evicting committed steps");
                    warned = true;
                }
                if Rc::strong_count(&kept.body) == 1 {
                    self.body_count -= 1;
                }
                self.bodies.remove(&key);
                self.shared.held().remove(&key);
            }
        }
    }

    fn run(&mut self, steps: &[BrepStep], want: &Want) -> Result<Answer, BrepError> {
        let Some(last) = steps.last() else { return Err(BrepError::Input("an empty recipe".into())) };
        // What is left to build, by kind: the job says "fillets 3/7".
        let job = if matches!(want, Want::Mesh(chord) if *chord < PRINT_DETAIL) { None } else { makepad_jobs::current() };
        let mut total = 0usize;
        let mut kinds: HashMap<&'static str, (u32, u32)> = HashMap::new();
        for s in steps.iter().filter(|s| !self.bodies.contains_key(&s.key)) {
            if let Some(kind) = op_kind(&s.op) {
                kinds.entry(kind).or_default().1 += 1;
                total += 1;
            }
        }
        let mut built = 0usize;
        // A read of the recipe's own body needs no other: when that body is kept, the steps
        // before it are not built again (a recipe of more steps than the worker keeps would
        // rebuild every evicted one for each read). Entities and points read the faces'
        // names, which every step's body makes.
        let whole = !matches!(want, Want::Entities | Want::At(..)) && self.bodies.contains_key(&last.key);
        if whole {
            // The answer's body is used now, as the loop would have stamped it: a body that
            // is read again and again must not look old to `evict`.
            self.clock += 1;
            if let Some(b) = self.bodies.get_mut(&last.key) {
                b.used = self.clock;
            }
        }
        for step in steps.iter().filter(|_| !whole) {
            makepad_csg_brep::limits::probe();
            self.clock += 1;
            if let Some(b) = self.bodies.get_mut(&step.key) {
                b.used = self.clock;
                continue;
            }
            checkpoint();
            if let (Some(job), Some(kind)) = (&job, op_kind(&step.op)) {
                let count = kinds.entry(kind).or_default();
                count.0 += 1;
                let (i, n) = *count;
                job.stage(kind, (n > 1).then_some((i, n)), Some(built as f32 / total.max(1) as f32));
                built += 1;
            }
            self.failing = Some(step.key);
            // A selection that names faces reads its input's names, built first on their own kernel.
            self.input_names = match (names_by(&step.op), step.inputs.first()) {
                (true, Some(input)) => { let _stage = crate::cost::stage("names.input"); Some(self.names_of(steps, input)?) }
                _ => None,
            };
            self.taken.clear();
            self.note = None;
            self.chamfer_unmeasured = 0;
            self.chamfer_weld = Default::default();
            let mut checked = None;
            let stage = crate::cost::stage(step_stage(&step.op));
            let body = self.step(step, &mut checked)?;
            drop(stage);
            if let Some(note) = self.note.take() {
                self.shared.note(step.key, Some(note));
            }
            self.input_names = None;
            self.failing = None;
            if Rc::strong_count(&body) == 1 {
                self.body_count += 1;
            }
            let mut inherited_unmeasured = 0usize;
            let mut seen_inputs = HashSet::new();
            for key in &step.inputs {
                if let Some(prev) = self.bodies.get(key) {
                    if seen_inputs.insert(*key) {
                        inherited_unmeasured += prev.chamfer_unmeasured;
                    }
                    // Count occurrences, even when copies share the same cached source.
                    // Patterns arrive as placed operands of a Boolean. A kept mirror
                    // makes its second operand inside this step.
                    let mut weld = prev.chamfer_weld;
                    match step.op {
                        BrepOp::Mirror { keep: true, .. } => weld.add_copy(),
                        BrepOp::Place { scale, .. } => weld.scale(scale),
                        _ => {}
                    }
                    self.chamfer_weld.include(weld);
                }
            }
            let chamfer_unmeasured = inherited_unmeasured + self.chamfer_unmeasured;
            self.bodies.insert(step.key, Kept { body, checked, volume_centre: None, used: self.clock, measure: None, entities: None, names: None, chamfer_unmeasured, chamfer_weld: self.chamfer_weld });
            self.shared.held().insert(step.key, Held { taken: std::mem::take(&mut self.taken), measure: None });
        }
        // A tool reading the entities reads the faces' names too: built while every step's body
        // of the recipe is still kept. Names that cannot be worked out leave the listing without
        // them, not failed.
        let entity_names = match want {
            Want::Entities | Want::At(..) if self.bodies.get(&last.key).is_some_and(|k| k.entities.is_none()) => match caught(|| { let _stage = crate::cost::stage("names.entities"); self.names_of(steps, &last.key) }) {
                Ok(names) => Some(names),
                Err(BrepError::Cancelled) => return Err(BrepError::Cancelled),
                Err(e) => {
                    eprintln!("[brep] the faces' names: {e}; the entities are listed without them");
                    None
                }
            },
            _ => None,
        };
        let Worker { kernel, bodies, meshes, clock, .. } = self;
        let kept = bodies.get_mut(&last.key).ok_or_else(|| BrepError::Input("a recipe's body is gone".into()))?;
        let meshed = |meshes: &Meshes| meshes.keys().any(|(k, _)| *k == last.key);
        match want {
            Want::Mesh(chord) => {
                if let Some(m) = meshes.get_mut(&(last.key, chord.to_bits())) {
                    m.2 = *clock;
                    return Ok(Answer::Mesh(m.0.clone()));
                }
            }
            Want::Volume if kept.volume_centre.is_some() => return Ok(Answer::Volume(kept.volume_centre.unwrap().0)),
            Want::Volume if kept.checked.is_some() => return Ok(Answer::Volume(kept.checked.unwrap().volume)),
            Want::Read(_) | Want::FinishEdges | Want::Display | Want::Bounds | Want::Centroid | Want::Volume | Want::ChamferAsBefore { .. } => {}
            Want::Measure => {
                if let Some(m) = kept.measure {
                    return Ok(Answer::Measure(m));
                }
            }
            Want::Entities => {
                if let Some((e, f)) = &kept.entities {
                    return Ok(Answer::Entities(e.clone(), f.clone()));
                }
            }
            Want::At(p, reach) => {
                if let (Some((edges, _)), true) = (&kept.entities, meshed(meshes)) {
                    return Ok(Answer::At(at(meshes, &last.key, edges, *p, *reach)));
                }
            }
        }
        checkpoint();
        // A read of its own, like a step: what it works out reaches no other.
        *kernel = kernel.renewed(seed(&last.key));
        let copy = &mut ops::copy_body(kernel, &kept.body, 1)?;
        if let Want::ChamferAsBefore { edges, size, chord } = want {
            // The copy is bevelled and measured on this read's own kernel, and dropped: no
            // step's body is changed and nothing is kept under any key.
            let _stage = crate::cost::stage("read.chamfer_as_before");
            let picked = select_edges(kernel, copy, edges, None, &mut Vec::new())?;
            let angles = ops::chamfer_as_before(kernel, copy, &picked, *size)?;
            let k = &*kernel;
            let volume = query::volume_centre(k, copy).map(|(v, _)| v).or_else(|e| match e {
                BrepError::Cancelled => Err(e),
                _ => query::volume(k, copy, 1e-9),
            })?;
            let t = tessellate(k, copy, &TessOptions { chord: *chord, ..TessOptions::default() })
                .map_err(|error| error.classify(DiagnosticKind::Triangles))?;
            return Ok(Answer::ChamferAsBefore(ChamferBuiltAsBefore { mesh: Arc::new(t.mesh), volume, angles }));
        }
        let k = &*kernel;
        let _stage = crate::cost::stage(match want {
            Want::Read(_) => "read.body", Want::FinishEdges => "read.finish_edges", Want::Display => "read.display",
            Want::Mesh(_) => "read.mesh", Want::Bounds => "read.bounds", Want::Centroid => "read.centroid",
            Want::Volume => "read.volume", Want::Measure => "read.measure", Want::Entities => "read.entities",
            Want::At(..) => "read.at",
            Want::ChamferAsBefore { .. } => "read.chamfer_as_before",
        });
        let keep = |meshes: &mut Meshes, chord: f64, mesh: (Arc<TriMesh>, Arc<Vec<u32>>)| {
            meshes.insert((last.key, chord.to_bits()), (mesh.0, mesh.1, *clock));
            while meshes.len() > KEEP_MESHES {
                let oldest = meshes.iter().min_by_key(|(_, (_, _, used))| *used).map(|(k, _)| *k);
                if let Some(k) = oldest {
                    meshes.remove(&k);
                }
            }
        };
        let answer = match want {
            Want::Read(read) => { read(k, copy)?; Answer::Read }
            Want::FinishEdges => {
                let edges = listed_edges(k, copy, &kept.body)?;
                let ids = brep::p1::faces(copy, None)?;
                let face = as_listed(ids.clone(), brep::p1::faces(&kept.body, None)?)?;
                let mut planes = HashMap::new();
                for id in ids {
                    if let Some(n) = crate::tess::face_kind(k, copy, id)?.1 {
                        planes.insert(face(id)?.index(), n);
                    }
                }
                Answer::FinishEdges(FinishEdges { edges, planes })
            }
            Want::Display => {
                // A rigid placement preserves the two complete skins of a hollow primitive.
                let generator = steps.iter().rev().find(|s| {
                    !matches!(s.op, BrepOp::Place { scale, .. } if scale == [1.; 3] && s.inputs.len() == 1)
                });
                if generator.is_some_and(|s| matches!(s.op, BrepOp::Shell { .. })) {
                    if let Some(p) = ops::shell_round::display(k, copy, &kept.body)? {
                        return Ok(Answer::Display(DisplayProperties { chamfer_weld: kept.chamfer_weld, ..p }));
                    }
                }
                if let Some(p) = whole_round(k, copy, &kept.body, &last.op)? {
                    return Ok(Answer::Display(DisplayProperties { chamfer_weld: kept.chamfer_weld, ..p }));
                }
                let (volume, centre) = match kept.volume_centre { Some(vc) => vc, None => query::volume_centre(k, copy).map_err(|e| e.classify(DiagnosticKind::Volume))? };
                makepad_csg_brep::limits::probe();
                let bounds = match kept.checked { Some(c) => c.bounds, None => query::bounds(k, copy)? };
                let (edges, faces) = match &kept.entities {
                    Some(entities) => entities.clone(),
                    None => entities_of(k, copy, &kept.body, None)?,
                };
                let mut cylinders = HashMap::new();
                if faces.iter().any(|face| matches!(face.kind, "cone" | "extrusion")) {
                    let original = brep::p1::faces(&kept.body, None)?;
                    for (face, id) in brep::p1::faces(copy, None)?.into_iter().zip(original) {
                        if let Some(cylinder) = copy.face(face)?.surface.as_ref().and_then(|surface| display_cylinder(k, surface)) {
                            cylinders.insert(id.index(), cylinder);
                        }
                    }
                }
                let mut non_plane_flat_faces = HashSet::new();
                let mut non_plane_flat_trim_gaps = HashMap::new();
                {
                    use makepad_csg_brep::surface::surface::SurfaceKind;
                    let flat_ids: HashSet<u32> = faces.iter().filter(|f| f.normal.is_some()).map(|f| f.id).collect();
                    if !flat_ids.is_empty() {
                        let copy_faces = brep::p1::faces(copy, None)?;
                        let orig_faces = brep::p1::faces(&kept.body, None)?;
                        let mut copy_non_plane = Vec::new();
                        for (cf, of) in copy_faces.into_iter().zip(orig_faces) {
                            if flat_ids.contains(&of.index())
                                && !copy
                                    .face(cf)?
                                    .surface
                                    .as_ref()
                                    .is_some_and(|s| matches!(s.kind(), SurfaceKind::Plane(_)))
                            {
                                non_plane_flat_faces.insert(of.index());
                                copy_non_plane.push((cf, of.index()));
                            }
                        }
                        if !copy_non_plane.is_empty() {
                            for &(cf, _) in &copy_non_plane {
                                let _ = makepad_csg_brep::mass::integrator::properties::face_area(k, copy, cf, 1e-6);
                            }
                            let copy_edges = brep::p1::edges(copy, None)?;
                            let orig_edges = brep::p1::edges(&kept.body, None)?;
                            let face_map: HashMap<FaceId, u32> = copy_non_plane.into_iter().collect();
                            for (ce, oe) in copy_edges.into_iter().zip(orig_edges) {
                                for cf in names::edge_faces(copy, ce)? {
                                    if let Some(&orig_fid) = face_map.get(&cf) {
                                        let gap = query::trim_gap(k, copy, ce, cf);
                                        non_plane_flat_trim_gaps.insert((oe.index(), orig_fid), gap);
                                    }
                                }
                            }
                        }
                    }
                }
                Answer::Display(DisplayProperties {
                    volume,
                    centre,
                    bounds,
                    edges,
                    faces,
                    cylinders,
                    non_plane_flat_faces,
                    non_plane_flat_trim_gaps,
                    chamfer_unmeasured: kept.chamfer_unmeasured,
                    chamfer_weld: kept.chamfer_weld,
                })
            }
            Want::Mesh(chord) => {
                if let Some(job) = &job {
                    job.stage("meshing", None, None);
                }
                let mesh = mesh_of(k, copy, &kept.body, *chord)?;
                let out = mesh.0.clone();
                keep(meshes, *chord, mesh);
                Answer::Mesh(out)
            }
            Want::Bounds => {
                let (lo, hi) = query::bounds(k, copy)?;
                Answer::Bounds(lo, hi)
            }
            Want::Centroid => Answer::Centroid(query::centroid(k, copy)?),
            Want::Volume => {
                // Published finishes need the centre too. Share the integral, and
                // defer tight bounds until an actual consumer asks for them.
                match query::volume_centre(k, copy) {
                    Ok(vc) => { kept.volume_centre = Some(vc); Answer::Volume(vc.0) }
                    Err(BrepError::Cancelled) => return Err(BrepError::Cancelled),
                    Err(_) => Answer::Volume(query::volume(k, copy, 1e-9).map_err(|e| e.classify(DiagnosticKind::Volume))?),
                }
            }
            Want::Measure => {
                if let Some(job) = &job {
                    job.stage("measuring", None, None);
                }
                let (volume, area) = query::volume_area(k, copy, query::ACCURACY)?;
                let (min, max) = query::bounds(k, copy)?;
                let faces = brep::p1::faces(copy, None)?.len();
                let edges = brep::p1::edges(copy, None)?.len();
                let m = BrepMeasure { volume, area, min, max, faces, edges };
                if let Some(held) = self.shared.held().get_mut(&last.key) {
                    held.measure = Some(m);
                }
                kept.measure = Some(m);
                Answer::Measure(m)
            }
            Want::Entities => {
                let (edges, faces) = entities_of(k, copy, &kept.body, entity_names.as_deref())?;
                kept.entities = Some((edges.clone(), faces.clone()));
                Answer::Entities(edges, faces)
            }
            Want::At(p, reach) => {
                if kept.entities.is_none() {
                    kept.entities = Some(entities_of(k, copy, &kept.body, entity_names.as_deref())?);
                }
                // A point is found on a mesh of the body: the one the view shows when there is one.
                if !meshed(meshes) {
                    let mesh = mesh_of(k, copy, &kept.body, AT_CHORD)?;
                    keep(meshes, AT_CHORD, mesh);
                }
                let edges = kept.entities.as_ref().map(|e| &e.0[..]).unwrap_or_default();
                Answer::At(at(meshes, &last.key, edges, *p, *reach))
            }
            // Answered above, before the read's kernel was lent out.
            Want::ChamferAsBefore { .. } => return Err(BrepError::Input("a chamfer read was not answered".into())),
        };
        Ok(answer)
    }

    /// The names of a kept step's faces, in its body's face order (`steps`: the recipe it is in).
    /// Built once and kept with the body, on a kernel of their own: never the one a step is
    /// being built in, whose input copies live there. Every body of the recipe is kept while it
    /// runs.
    fn names_of(&mut self, steps: &[BrepStep], key: &Key) -> Result<Arc<Vec<Names>>, BrepError> {
        if let Some(n) = self.bodies.get(key).and_then(|k| k.names.clone()) {
            return Ok(n);
        }
        let step = steps.iter().find(|s| s.key == *key).ok_or_else(|| BrepError::Input("names: a step outside its recipe".into()))?;
        let in_names: Vec<Arc<Vec<Names>>> = step.inputs.iter().map(|i| self.names_of(steps, i)).collect::<Result<_, _>>()?;
        checkpoint();
        fn body<'a>(w: &'a Worker, key: &Key) -> Result<&'a Body, BrepError> {
            w.bodies.get(key).map(|k| k.body.as_ref()).ok_or_else(|| BrepError::Input("names: a step's body is gone".into()))
        }
        let mut k = self.kernel.renewed(seed(key));
        let mut out = ops::copy_body(&mut k, body(self, key)?, 1)?;
        let (is_instance, placed_instance) = {
            let registered = self.shared.instances.lock().unwrap();
            (registered.contains(key), step.inputs.first().is_some_and(|input| registered.contains(input)))
        };
        // FaceName has recursive roles. At a registered instance key this single-parent
        // record denotes the image of a specific source face, including any earlier copies.
        let image_names = |input: &[Names]| -> Vec<Names> {
            input.iter().map(|set| set.iter().map(|parent| FaceName {
                origin: *key, role: Role::Inner(Some(Box::new(parent.clone()))),
            }).collect()).collect()
        };
        let names = match &step.op {
            BrepOp::Place { .. } if step.inputs.is_empty() => {
                // Immutable source faces keep the order of their authored surface records.
                names::faces_of(&out)?.iter().enumerate().map(|(i, _)| {
                    [FaceName { origin: *key, role: Role::Side(i as u32) }].into_iter().collect()
                }).collect()
            }
            BrepOp::Box { .. } | BrepOp::Sphere { .. } | BrepOp::Cylinder { .. } | BrepOp::Torus { .. } | BrepOp::Extrude { .. } | BrepOp::Revolve { .. } | BrepOp::Sweep { .. } | BrepOp::Loft { .. } => {
                names::classify(&k, &mut out, *key, &step.op)?
            }
            // The faces keep their order and names. The placement also names its input's own roles.
            BrepOp::Place { .. } | BrepOp::Mirror { keep: false, .. } => {
                let input = in_names.first().ok_or_else(|| BrepError::Input("names: a step without its input".into()))?;
                if names::faces_of(&out)?.len() != input.len() {
                    return Err(BrepError::Kernel("names: a moved body lists other faces than its input".into()));
                }
                let input_key = step.inputs[0];
                let mut moved = if is_instance { image_names(input) } else { (**input).clone() };
                for (before, after) in input.iter().zip(&mut moved) {
                    for name in before {
                        if name.origin == input_key && !is_instance && !placed_instance {
                            after.insert(FaceName { origin: *key, role: name.role.clone() });
                        }
                    }
                }
                moved
            }
            op => {
                let mut inputs = Vec::new();
                let mut lists: Vec<Vec<Names>> = Vec::new();
                for (n, i) in step.inputs.iter().enumerate() {
                    inputs.push(ops::copy_body(&mut k, body(self, i)?, 2 + n as u64)?);
                    lists.push((*in_names[n]).clone());
                }
                let picked: Vec<names::Picked>;
                let mut rec = names::Step { key: *key, offset: 0.0, shell: 0.0, blend: None };
                match op {
                    // Preserve each operand's provenance through the union of the original and image.
                    BrepOp::Mirror { plane, center, .. } => {
                        let mut image = ops::copy_body(&mut k, body(self, &step.inputs[0])?, 2 + step.inputs.len() as u64)?;
                        ops::mirrored(&mut k, &mut image, *center, mirror_normal(*plane))?;
                        inputs.push(image);
                        if is_instance {
                            lists[0] = in_names[0].iter().map(|set| set.iter().map(|parent| FaceName {
                                origin: *key, role: Role::Corner(vec![parent.clone()]),
                            }).collect()).collect();
                            lists.push(image_names(&in_names[0]));
                        } else {
                            lists.push((*in_names[0]).clone());
                        }
                    }
                    BrepOp::Fillet { radius: size, edges, .. } | BrepOp::Chamfer { size, edges } => {
                        refuse_unmade(op)?;
                        let ids = select_edges(&k, &mut inputs[0], edges, Some(&lists[0]), &mut Vec::new())?;
                        picked = names::picked(&k, &mut inputs[0], &lists[0], &ids)?;
                        rec.blend = Some((&picked[..], *size, matches!(op, BrepOp::Fillet { .. })));
                    }
                    BrepOp::Shell { thickness, .. } => rec.shell = *thickness,
                    BrepOp::Offset { distance } => rec.offset = *distance,
                    // The moved face lies on its prism's far cap: the cap carries the pulled
                    // face's names; the prism's sides are the pull's own and go unnamed (where
                    // they lie on a face beside it, that face's names hold).
                    BrepOp::Pull { face, by } => {
                        let found = names::faces_named(&lists[0], face);
                        let order = names::faces_of(&inputs[0])?;
                        let faces: Vec<FaceId> = found.iter().map(|i| order[*i]).collect();
                        let pulled: Names = found.iter().flat_map(|i| lists[0][*i].iter().cloned()).collect();
                        let prisms = ops::pull_prisms(&mut k, &mut inputs[0], &faces, *by)?;
                        for (mut prism, normal, on) in prisms {
                            lists.push(names::pull_caps(&k, &mut prism, normal, on, *by, &pulled)?);
                            inputs.push(prism);
                        }
                    }
                    BrepOp::Hole { diameter, depth, at, dir, on, .. } => {
                        let (points, axis) = hole_starts(&k, &mut inputs[0], Some(&lists[0]), on.as_ref(), at, *dir, None)?;
                        let shafts = ops::hole_cutters(&mut k, &inputs[0], HoleKind::Simple, *diameter, *depth, &points, axis)?;
                        for mut shaft in shafts {
                            lists.push(names::hole_faces(&k, &mut shaft, *key, axis, depth.is_some())?);
                            inputs.push(shaft);
                        }
                    }
                    // The cut's faces lie on the slab's face on the plane: the slab's names, `cut`.
                    // A pin's faces, and a hole's, are the split's own and go unnamed.
                    BrepOp::Split { center, normal, pins, .. } => {
                        let plan = split_plan(&mut k, body(self, &step.inputs[0])?, 2 + step.inputs.len() as u64, *center, *normal, pins)?;
                        let slab = split_slab(&mut k, &plan)?;
                        let cut = Names::from([FaceName { origin: *key, role: Role::Named(Face::Cut) }]);
                        lists.push(vec![cut; names::faces_of(&slab)?.len()]);
                        inputs.push(slab);
                    }
                    BrepOp::BevelVertex { .. } => refuse_unmade(op)?,
                    // The rest carry their inputs' names as they are; the generators and the
                    // moves are named above.
                    BrepOp::Boolean { .. }
                    | BrepOp::Box { .. }
                    | BrepOp::Sphere { .. }
                    | BrepOp::Cylinder { .. }
                    | BrepOp::Torus { .. }
                    | BrepOp::Extrude { .. }
                    | BrepOp::Revolve { .. }
                    | BrepOp::Sweep { .. }
                    | BrepOp::Loft { .. }
                    | BrepOp::Place { .. } => {}
                }
                names::carry(&k, &mut out, &mut inputs, &lists, &rec)?
            }
        };
        let names = Arc::new(names);
        if let Some(kept) = self.bodies.get_mut(key) {
            kept.names = Some(names.clone());
        }
        Ok(names)
    }

    /// A private copy of an input, in a key domain of its own within the step.
    fn input_check(&mut self, key: &Key, copy: &mut Body) -> Result<ops::BodyCheck, BrepError> {
        let kept = self.bodies.get_mut(key).ok_or_else(|| BrepError::Input("a step's input is missing".into()))?;
        if let Some(checked) = kept.checked { return Ok(checked); }
        let checked = match kept.volume_centre {
            Some((volume, _)) => ops::BodyCheck { volume, bounds: query::bounds(&self.kernel, copy)? },
            None => ops::BodyCheck::read(&self.kernel, copy)?,
        };
        kept.checked = Some(checked);
        Ok(checked)
    }

    fn input(&mut self, key: &Key) -> Result<Body, BrepError> {
        self.serial += 1;
        let kept = self.bodies.get(key).ok_or_else(|| BrepError::Input("a step's input is missing".into()))?;
        ops::copy_body(&mut self.kernel, &kept.body, self.serial)
    }

    fn step(&mut self, step: &BrepStep, checked: &mut Option<ops::BodyCheck>) -> Result<Rc<Body>, BrepError> {
        let body = if identity_place(&step.op) {
            match step.inputs.first() {
                Some(key) => self.bodies.get(key)
                    .map(|kept| { *checked = kept.checked; Rc::clone(&kept.body) })
                    .ok_or_else(|| BrepError::Input("a step's input is missing".into())),
                None => {
                    let build = self.shared.sources.lock().unwrap().get(&step.key).cloned()
                        .ok_or_else(|| BrepError::Input("Missing exact source body".into()))?;
                    self.kernel = self.kernel.renewed(seed(&step.key));
                    build(&mut self.kernel).map(Rc::new)
                }
            }
        } else {
            // A kernel of its own: what the step builds depends on its inputs alone.
            self.kernel = self.kernel.renewed(seed(&step.key));
            self.serial = 0;
            self.build(step, checked).map(Rc::new)
        };
        let name = op_name(&step.op);
        body.map_err(|e| {
            let kind = match &step.op {
                BrepOp::Fillet { .. } | BrepOp::Chamfer { .. } | BrepOp::BevelVertex { .. } => DiagnosticKind::Finish,
                BrepOp::Shell { .. } | BrepOp::Offset { .. } => DiagnosticKind::Shell,
                BrepOp::Box { .. }
                | BrepOp::Sphere { .. }
                | BrepOp::Cylinder { .. }
                | BrepOp::Torus { .. }
                | BrepOp::Extrude { .. }
                | BrepOp::Revolve { .. }
                | BrepOp::Sweep { .. }
                | BrepOp::Loft { .. }
                | BrepOp::Boolean { .. }
                | BrepOp::Pull { .. }
                | BrepOp::Hole { .. }
                | BrepOp::Place { .. }
                | BrepOp::Mirror { .. }
                | BrepOp::Split { .. } => DiagnosticKind::General,
            };
            let e = if kind == DiagnosticKind::General { e } else { e.classify(kind) };
            match e {
                BrepError::Kernel(m) => BrepError::Kernel(format!("{name}: {m}")),
                BrepError::Input(m) => BrepError::Input(format!("{name}: {m}")),
                BrepError::Lost { index, message } => BrepError::Lost { index, message: format!("{name}: {message}") },
                BrepError::Classified { kind, message } =>
                    BrepError::Classified { kind, message: format!("{name}: {message}") },
                other => other,
            }
        })
    }

    fn build(&mut self, step: &BrepStep, checked: &mut Option<ops::BodyCheck>) -> Result<Body, BrepError> {
        let first = |w: &mut Worker| -> Result<Body, BrepError> {
            let key = step.inputs.first().ok_or_else(|| BrepError::Input("needs a body".into()))?;
            w.input(key)
        };
        match &step.op {
            BrepOp::Box { size } => ops::make_box(&mut self.kernel, *size),
            BrepOp::Sphere { radius } => ops::make_sphere(&mut self.kernel, *radius),
            BrepOp::Cylinder { radius, top_radius, height } if radius == top_radius => ops::make_cylinder(&mut self.kernel, *radius, *height),
            BrepOp::Cylinder { radius, top_radius, height } => ops::make_cone(&mut self.kernel, *radius, *top_radius, *height),
            BrepOp::Torus { radius, tube } => ops::make_torus(&mut self.kernel, *radius, *tube),
            BrepOp::Extrude { sketch, plane, height, both } => {
                let (u, v, w) = plane_frame(*plane);
                let start = if *both { -height * 0.5 } else { 0.0 };
                let frame = Frame { origin: [w.x * start, w.y * start, w.z * start], u: [u.x, u.y, u.z], v: [v.x, v.y, v.z] };
                let b = ops::extrude(&mut self.kernel, sketch, &frame, [w.x, w.y, w.z], *height)?;
                ops::check_solid(&b, "extrude")?;
                Ok(b)
            }
            BrepOp::Revolve { sketch, angle } => {
                let b = ops::revolve(&mut self.kernel, sketch, *angle)?;
                ops::check_solid(&b, "revolve")?;
                Ok(b)
            }
            BrepOp::Sweep { sketch, path, scale } => {
                let b = ops::sweep(&mut self.kernel, sketch, path, scale)?;
                ops::check_solid(&b, "sweep")?;
                Ok(b)
            }
            BrepOp::Loft { sections, plane } => {
                refuse_unmade(&step.op)?;
                let (u, v, w) = plane_frame(*plane);
                let list: Vec<_> = sections
                    .iter()
                    .map(|s| (s.sketch.clone(), Frame { origin: [w.x * s.at, w.y * s.at, w.z * s.at], u: [u.x, u.y, u.z], v: [v.x, v.y, v.z] }))
                    .collect();
                let b = ops::loft(&mut self.kernel, &list, 3.min(list.len() - 1).max(1))?;
                ops::check_solid(&b, "loft")?;
                Ok(b)
            }
            BrepOp::Boolean { mode } => {
                let mode = match mode {
                    BoolMode::Union => ops::BoolMode::Union,
                    BoolMode::Difference => ops::BoolMode::Difference,
                    BoolMode::Intersection => ops::BoolMode::Intersection,
                };
                let mut out = first(self)?;
                let mut ca = self.input_check(&step.inputs[0], &mut out)?;
                for key in &step.inputs[1..] {
                    let mut b = self.input(key)?;
                    let cb = self.input_check(key, &mut b)?;
                    (out, ca) = ops::checked_boolean(&mut self.kernel, mode, out, ca, b, cb)?;
                }
                *checked = Some(ca);
                Ok(out)
            }
            BrepOp::Fillet { radius, edges, .. } => {
                refuse_unmade(&step.op)?;
                let mut b = first(self)?;
                let picked = select_edges(&self.kernel, &mut b, edges, self.input_names.as_deref().map(|n| &n[..]), &mut self.taken)?;
                ops::fillet(&mut self.kernel, &mut b, &picked, *radius)?;
                Ok(b)
            }
            BrepOp::Chamfer { size, edges } => {
                let mut b = first(self)?;
                let picked = select_edges(&self.kernel, &mut b, edges, self.input_names.as_deref().map(|n| &n[..]), &mut self.taken)?;
                (self.chamfer_unmeasured, self.chamfer_weld) = ops::chamfer_with_weld(&mut self.kernel, &mut b, &picked, *size)?;
                Ok(b)
            }
            BrepOp::BevelVertex { .. } => {
                refuse_unmade(&step.op)?;
                Err(BrepError::Input("a vertex bevel is not made".into()))
            }
            BrepOp::Shell { thickness, open } => {
                let mut b = first(self)?;
                let faces = open_faces(&self.kernel, &mut b, open, self.input_names.as_deref().map(|n| &n[..]), &mut self.taken)?;
                ops::shell(&mut self.kernel, &b, *thickness, &faces)
            }
            BrepOp::Offset { distance } => {
                let mut b = first(self)?;
                ops::offset(&mut self.kernel, &mut b, *distance)
            }
            BrepOp::Pull { face, by } => {
                let mut b = first(self)?;
                let faces = select_faces(&self.kernel, &mut b, self.input_names.as_deref().map(Vec::as_slice), face, "pull", Some(&mut self.taken))?;
                ops::pull(&mut self.kernel, b, &faces, *by)
            }
            BrepOp::Hole { kind, diameter, depth, at, dir, on } => {
                let mut b = first(self)?;
                let (points, dir) = hole_starts(&self.kernel, &mut b, self.input_names.as_deref().map(Vec::as_slice), on.as_ref(), at, *dir, Some(&mut self.taken))?;
                ops::hole(&mut self.kernel, b, *kind, *diameter, *depth, &points, dir)
            }
            BrepOp::Place { at, rotate, scale } => {
                let mut b = first(self)?;
                if *scale != [1.0; 3] {
                    ops::scale(&mut self.kernel, &mut b, *scale)?;
                }
                ops::place(&mut self.kernel, &mut b, *at, *rotate)?;
                Ok(b)
            }
            BrepOp::Mirror { plane, center, keep } => {
                let mut image = first(self)?;
                ops::mirrored(&mut self.kernel, &mut image, *center, mirror_normal(*plane))?;
                if !*keep {
                    return Ok(image);
                }
                let original = first(self)?;
                ops::boolean(&mut self.kernel, ops::BoolMode::Union, original, image)
            }
            BrepOp::Split { center, normal, piece, pins } => {
                let key = step.inputs.first().ok_or_else(|| BrepError::Input("needs a body".into()))?;
                self.serial += 1;
                let input = &self.bodies.get(key).ok_or_else(|| BrepError::Input("a step's input is missing".into()))?.body;
                let plan = split_plan(&mut self.kernel, input, self.serial, *center, *normal, pins)?;
                if *piece == SplitPiece::Pins && plan.spots.is_empty() {
                    return Err(BrepError::Input("no place on the cut has room for a pin: a smaller 'pin' radius fits a thinner cut".into()));
                }
                self.note = plan.no_room.map(StepNote::SplitWithoutPins);
                let mut out = match piece {
                    SplitPiece::Below | SplitPiece::Above => {
                        let b = first(self)?;
                        let slab = split_slab(&mut self.kernel, &plan)?;
                        let mode = if *piece == SplitPiece::Below { ops::BoolMode::Difference } else { ops::BoolMode::Intersection };
                        Some(ops::boolean(&mut self.kernel, mode, b, slab)?)
                    }
                    SplitPiece::Pins => None,
                };
                let (gain, lose) = plan.rods(*piece);
                for rod in &gain {
                    let r = split_rod(&mut self.kernel, rod)?;
                    out = Some(match out {
                        Some(o) => ops::boolean(&mut self.kernel, ops::BoolMode::Union, o, r)?,
                        None => r,
                    });
                }
                let mut out = out.ok_or_else(|| BrepError::Input("a split's pins piece needs pins".into()))?;
                for rod in &lose {
                    let r = split_rod(&mut self.kernel, rod)?;
                    out = ops::boolean(&mut self.kernel, ops::BoolMode::Difference, out, r)?;
                }
                Ok(out)
            }
        }
    }
}

/// A split's plan, from a mesh of its input (`body`, copied into key domain `serial`): every
/// piece of the split, and the names of each, plan on the same mesh. O(the input's faces) to
/// mesh, then the plan's section and pin search.
fn split_plan(k: &mut Kernel, body: &Body, serial: u64, center: [f64; 3], normal: [f64; 3], pins: &SplitPins) -> Result<split::Plan, BrepError> {
    let mut copy = ops::copy_body(k, body, serial)?;
    let t = tessellate(k, &mut copy, &TessOptions { chord: SPLIT_CHORD, ..TessOptions::default() })?;
    split::plan(&t.mesh, center, normal, pins).map_err(BrepError::Input)
}

/// The cube on the plan's normal side, one face on its plane.
fn split_slab(k: &mut Kernel, plan: &split::Plan) -> Result<Body, BrepError> {
    let [u, n, _] = plan.turn();
    let mut b = ops::make_box(k, [plan.slab; 3])?;
    let c = plan.slab_center;
    ops::place_frame(k, &mut b, [c.x, c.y, c.z], [u.x, u.y, u.z], [n.x, n.y, n.z])?;
    Ok(b)
}

/// A pin's or a hole's rod.
fn split_rod(k: &mut Kernel, rod: &split::Rod) -> Result<Body, BrepError> {
    let n = (rod.b - rod.a).normalize();
    let u = if n.y.abs() < 0.9 { makepad_csg_math::dvec3(0.0, 1.0, 0.0).cross(n).normalize() } else { makepad_csg_math::dvec3(1.0, 0.0, 0.0).cross(n).normalize() };
    // the cylinder stands along Y: Y to the rod, X square to it
    let mut b = ops::make_cylinder(k, rod.radius, rod.length())?;
    let c = rod.middle();
    ops::place_frame(k, &mut b, [c.x, c.y, c.z], [u.x, u.y, u.z], [n.x, n.y, n.z])?;
    Ok(b)
}

/// The pieces left of a named face, recording the selection when building the body.
fn select_faces(k: &Kernel, b: &mut Body, names: Option<&[Names]>, face: &FaceName, verb: &str, taken: Option<&mut Vec<BrepTaken>>) -> Result<Vec<FaceId>, BrepError> {
    let names = names.ok_or_else(|| BrepError::Input(format!("the face to {verb} has no names to be found by")))?;
    let order = names::faces_of(b)?;
    let faces: Vec<_> = names::faces_named(names, face).into_iter().map(|i| order[i]).collect();
    if faces.is_empty() {
        return Err(BrepError::Lost { index: 0, message: format!("no face named {} is left on this body to {verb}", names::describe(face)) });
    }
    if let Some(taken) = taken {
        let mut kinds = Vec::with_capacity(faces.len());
        for &f in &faces {
            kinds.push(crate::tess::face_kind(k, b, f)?.0);
        }
        kinds.sort_unstable();
        taken.push(BrepTaken { named: names::describe(face), kinds });
    }
    Ok(faces)
}

/// A named face supplies one starting plane even when the face has split into pieces.
fn hole_starts<'a>(
    k: &Kernel, b: &mut Body, names: Option<&[Names]>, on: Option<&FaceName>,
    at: &'a [[f64; 3]], dir: Option<[f64; 3]>, taken: Option<&mut Vec<BrepTaken>>,
) -> Result<(Cow<'a, [[f64; 3]]>, [f64; 3]), BrepError> {
    let Some(face) = on else { return Ok((Cow::Borrowed(at), dir.unwrap_or([0.0, -1.0, 0.0]))) };
    let faces = select_faces(k, b, names, face, "drill", taken)?;
    let mut plane = |f| {
        let (_, n) = crate::tess::face_kind(k, b, f)?;
        let n = n.ok_or_else(|| BrepError::Input("a hole starts on a flat face: the selected face is curved".into()))?;
        Ok::<_, BrepError>((face_internal_point(k, b, f)?, Vec3::from_array(n)))
    };
    let (origin, normal) = plane(faces[0])?;
    for &f in &faces[1..] {
        let (p, n) = plane(f)?;
        let coplanar = normal.cross(n).length() <= EFF_ZERO && (p - origin).dot(normal).abs() <= k.tolerances.zone_tol_3d;
        if !coplanar || (dir.is_none() && n.dot(normal) < 0.0) {
            return Err(BrepError::Input("the named faces do not give this hole one starting plane and direction".into()));
        }
    }
    let axis = ops::drill_direction(dir.unwrap_or((-normal).to_array()))?;
    let along = axis.dot(normal);
    if along.abs() <= EFF_ZERO {
        return Err(BrepError::Input("the hole direction is parallel to its starting face".into()));
    }
    let points = at.iter().map(|p| {
        let p = Point3::from_array(*p);
        (p + axis * ((origin - p).dot(normal) / along)).to_array()
    }).collect();
    Ok((Cow::Owned(points), axis.to_array()))
}

fn mirror_normal(plane: MirrorPlane) -> [f64; 3] {
    match plane {
        MirrorPlane::Yz => [1.0, 0.0, 0.0],
        MirrorPlane::Xz => [0.0, 1.0, 0.0],
        MirrorPlane::Xy => [0.0, 0.0, 1.0],
    }
}

/// The step's selection names faces: its first input's names are built before it.
fn names_by(op: &BrepOp) -> bool {
    match op {
        BrepOp::Fillet { edges, .. } | BrepOp::Chamfer { edges, .. } => !edges.named.is_empty(),
        BrepOp::Shell { open: Open::Faces(_), .. } => true,
        BrepOp::Pull { .. } | BrepOp::Hole { on: Some(_), .. } => true,
        BrepOp::Shell { open: Open::Closed | Open::Top | Open::Bottom, .. }
        | BrepOp::Hole { on: None, .. }
        | BrepOp::BevelVertex { .. }
        | BrepOp::Box { .. }
        | BrepOp::Sphere { .. }
        | BrepOp::Cylinder { .. }
        | BrepOp::Torus { .. }
        | BrepOp::Extrude { .. }
        | BrepOp::Revolve { .. }
        | BrepOp::Sweep { .. }
        | BrepOp::Loft { .. }
        | BrepOp::Boolean { .. }
        | BrepOp::Offset { .. }
        | BrepOp::Place { .. }
        | BrepOp::Mirror { .. }
        | BrepOp::Split { .. } => false,
    }
}

/// What the kernel here cannot make is refused in words, before an edge is selected or anything
/// is built; it never makes something else in its place (decision N-187). It makes the round
/// rolling-ball fillet and no other: `FilletMode::Round` without a tension, the platform's
/// default, takes the path it always took. It bevels no vertex, and lofts only sections on
/// planes along the loft's own plane.
fn refuse_unmade(op: &BrepOp) -> Result<(), BrepError> {
    match op {
        BrepOp::Fillet { mode: FilletMode::Round, tension: None, .. } => Ok(()),
        BrepOp::Fillet { mode: FilletMode::Round, tension: Some(t), .. } => {
            Err(BrepError::Input(format!("fillet tension {t}: only round fillets are made, with no tension")))
        }
        BrepOp::Fillet { mode, tension, .. } => Err(BrepError::Input(format!(
            "fillet mode {}{}: only round fillets are made",
            mode.splash_name(),
            tension.map(|t| format!(", tension {t}")).unwrap_or_default()
        ))),
        BrepOp::BevelVertex { size, round, vertices } => Err(BrepError::Input(format!(
            "{} vertex bevel of {size} mm on {} named and {} picked corner(s): corner vertices are not bevelled on an exact part",
            if *round { "round" } else { "flat" },
            vertices.named.len(),
            vertices.near.len()
        ))),
        BrepOp::Loft { sections, .. } => match sections.iter().position(|s| s.frame.is_some()) {
            Some(i) => Err(BrepError::Input(format!(
                "loft section {i} on a 3D frame of its own: only sections on planes along the loft's plane are made"
            ))),
            None => Ok(()),
        },
        BrepOp::Box { .. }
        | BrepOp::Sphere { .. }
        | BrepOp::Cylinder { .. }
        | BrepOp::Torus { .. }
        | BrepOp::Extrude { .. }
        | BrepOp::Revolve { .. }
        | BrepOp::Sweep { .. }
        | BrepOp::Boolean { .. }
        | BrepOp::Chamfer { .. }
        | BrepOp::Shell { .. }
        | BrepOp::Offset { .. }
        | BrepOp::Pull { .. }
        | BrepOp::Hole { .. }
        | BrepOp::Place { .. }
        | BrepOp::Mirror { .. }
        | BrepOp::Split { .. } => Ok(()),
    }
}

fn identity_place(op: &BrepOp) -> bool {
    matches!(op, BrepOp::Place { at, rotate, scale } if *at == [0.0; 3] && *rotate == [0.0; 3] && *scale == [1.0; 3])
}

/// A step's visible job stage. An identity placement shares an existing body.
fn op_kind(op: &BrepOp) -> Option<&'static str> {
    Some(match op {
        BrepOp::Box { .. } | BrepOp::Sphere { .. } | BrepOp::Cylinder { .. } | BrepOp::Torus { .. } => "primitives",
        BrepOp::Extrude { .. } => "extrusions",
        BrepOp::Revolve { .. } => "revolves",
        BrepOp::Sweep { .. } => "sweeps",
        BrepOp::Loft { .. } => "lofts",
        BrepOp::Boolean { .. } => "booleans",
        BrepOp::Fillet { .. } => "fillets",
        BrepOp::Chamfer { .. } => "chamfers",
        BrepOp::BevelVertex { .. } => "vertex bevels",
        BrepOp::Shell { .. } => "shells",
        BrepOp::Offset { .. } => "offsets",
        BrepOp::Pull { .. } => "pulls",
        BrepOp::Hole { .. } => "drills",
        BrepOp::Place { .. } if identity_place(op) => return None,
        BrepOp::Place { .. } => "placements",
        BrepOp::Mirror { .. } => "mirrors",
        BrepOp::Split { .. } => "splits",
    })
}

/// The cost stage of building a step (`crate::cost`).
fn step_stage(op: &BrepOp) -> &'static str {
    match op {
        BrepOp::Boolean { mode: BoolMode::Union } => "step.union",
        BrepOp::Boolean { mode: BoolMode::Difference } => "step.difference",
        BrepOp::Boolean { mode: BoolMode::Intersection } => "step.intersection",
        BrepOp::Place { .. } => "step.place",
        BrepOp::Extrude { .. } => "step.extrude",
        BrepOp::Fillet { .. } | BrepOp::Chamfer { .. } => "step.blend",
        BrepOp::Hole { .. } => "step.hole",
        BrepOp::Mirror { .. } => "step.mirror",
        BrepOp::BevelVertex { .. }
        | BrepOp::Box { .. }
        | BrepOp::Sphere { .. }
        | BrepOp::Cylinder { .. }
        | BrepOp::Torus { .. }
        | BrepOp::Revolve { .. }
        | BrepOp::Sweep { .. }
        | BrepOp::Loft { .. }
        | BrepOp::Shell { .. }
        | BrepOp::Offset { .. }
        | BrepOp::Pull { .. }
        | BrepOp::Split { .. } => "step.other",
    }
}

fn op_name(op: &BrepOp) -> &'static str {
    match op {
        BrepOp::Box { .. } => "box",
        BrepOp::Sphere { .. } => "sphere",
        BrepOp::Cylinder { .. } => "cylinder",
        BrepOp::Torus { .. } => "torus",
        BrepOp::Extrude { .. } => "extrude",
        BrepOp::Revolve { .. } => "revolve",
        BrepOp::Sweep { .. } => "sweep",
        BrepOp::Loft { .. } => "loft",
        BrepOp::Boolean { .. } => "boolean",
        BrepOp::Fillet { .. } => "fillet",
        BrepOp::Chamfer { .. } => "chamfer",
        BrepOp::BevelVertex { .. } => "vertex bevel",
        BrepOp::Shell { .. } => "shell",
        BrepOp::Offset { .. } => "offset",
        BrepOp::Pull { .. } => "pull",
        BrepOp::Hole { .. } => "hole",
        BrepOp::Place { .. } => "placement",
        BrepOp::Mirror { .. } => "mirror",
        BrepOp::Split { .. } => "split",
    }
}

fn shape_name(s: EdgeShape) -> &'static str {
    match s {
        EdgeShape::Line => "line",
        EdgeShape::Circle => "circle",
        EdgeShape::Curve => "curve",
    }
}

/// The faces a shell leaves open: the flat ones at the body's top or bottom, or the faces named
/// (what each name took goes in `taken`).
fn open_faces(k: &Kernel, b: &mut Body, open: &Open, names: Option<&[Names]>, taken: &mut Vec<BrepTaken>) -> Result<Vec<FaceId>, BrepError> {
    let want = match open {
        Open::Closed => return Ok(Vec::new()),
        Open::Top => 1.0,
        Open::Bottom => -1.0,
        Open::Faces(list) => {
            let names = names.ok_or_else(|| BrepError::Input("the faces to leave open have no names to be found by".into()))?;
            let order = names::faces_of(b)?;
            let mut out = Vec::new();
            for (index, n) in list.iter().enumerate() {
                let found = names::faces_named(names, n);
                if found.is_empty() {
                    return Err(BrepError::Lost { index, message: format!("no face named {} is left on this body to leave open", names::describe(n)) });
                }
                let mut kinds = Vec::with_capacity(found.len());
                for i in &found {
                    kinds.push(crate::tess::face_kind(k, b, order[*i])?.0);
                }
                kinds.sort_unstable();
                taken.push(BrepTaken { named: names::describe(n), kinds });
                for i in found {
                    if !out.contains(&order[i]) {
                        out.push(order[i]);
                    }
                }
            }
            return Ok(out);
        }
    };
    let faces = query::faces(k, b)?;
    let side: Vec<_> = faces.iter().filter(|f| f.normal.is_some_and(|n| n[1] * want > 0.999)).collect();
    let extreme = side.iter().map(|f| f.centroid[1] * want).fold(f64::MIN, f64::max);
    let picked: Vec<FaceId> = side.iter().filter(|f| (f.centroid[1] * want - extreme).abs() < 1e-6).map(|f| f.id).collect();
    if picked.is_empty() {
        return Err(BrepError::Input(format!("no flat face at the {} to leave open", if want > 0.0 { "top" } else { "bottom" })));
    }
    Ok(picked)
}

fn matches_filter(e: &EdgeInfo, f: &EdgeFilter, lo_y: f64, hi_y: f64) -> bool {
    const EPS: f64 = 1e-6;
    if f.top && e.points.iter().any(|p| (p[1] - hi_y).abs() > EPS) {
        return false;
    }
    if f.bottom && e.points.iter().any(|p| (p[1] - lo_y).abs() > EPS) {
        return false;
    }
    if let Some((a, b)) = f.y {
        if e.points.iter().any(|p| p[1] < a - EPS || p[1] > b + EPS) {
            return false;
        }
    }
    if let Some((a, b)) = f.within {
        if e.points.iter().any(|p| (0..3).any(|i| p[i] < a[i] - EPS || p[i] > b[i] + EPS)) {
            return false;
        }
    }
    if let Some(d) = f.dir {
        if e.shape != EdgeShape::Line {
            return false;
        }
        let t = [e.end[0] - e.start[0], e.end[1] - e.start[1], e.end[2] - e.start[2]];
        let (lt, ld) = ((t[0] * t[0] + t[1] * t[1] + t[2] * t[2]).sqrt(), (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt());
        let cos = (t[0] * d[0] + t[1] * d[1] + t[2] * d[2]) / (lt * ld).max(1e-30);
        if cos.abs() < 2f64.to_radians().cos() {
            return false;
        }
    }
    if let Some(kind) = f.kind {
        let same = matches!((kind, e.shape), (EdgeKind::Line, EdgeShape::Line) | (EdgeKind::Circle, EdgeShape::Circle) | (EdgeKind::Curve, EdgeShape::Curve));
        if !same {
            return false;
        }
    }
    if f.convex && !e.convex {
        return false;
    }
    if f.concave && e.convex {
        return false;
    }
    if f.min_length.is_some_and(|m| e.length < m) {
        return false;
    }
    true
}

/// The edges of `b` that `sel` picks: by its rules among the sharp edges, and by its names (a
/// body's face names, `names`, in its face order) among all. What each name took goes in `taken`.
pub fn select_edges(k: &Kernel, b: &mut Body, sel: &EdgeSel, names: Option<&[Names]>, taken: &mut Vec<BrepTaken>) -> Result<Vec<makepad_csg_brep::EdgeId>, BrepError> {
    // The seams between a boolean's operands are found by the operand each face came from,
    // which the facade does not record: refused in words, never another set of edges.
    if let Some(i) = sel.any.iter().position(|f| f.seam) {
        return Err(BrepError::Input(format!(
            "edge filter {i} picks the seams between a boolean's operands: seam edges are not picked on an exact part"
        )));
    }
    let all = query::edges(k, b)?;
    let mut out = Vec::new();
    for (index, n) in sel.named.iter().enumerate() {
        let names = names.ok_or_else(|| BrepError::Input("edges named by their faces need the body's names".into()))?;
        let mut pieces = names::edges_named(b, names, &n.a, &n.b)?;
        if pieces.is_empty() {
            return Err(BrepError::Lost { index, message: format!("no edge between {} and {} is left on this body (the faces no longer meet)", names::describe(&n.a), names::describe(&n.b)) });
        }
        if let Some(q) = n.near {
            let d = |id: &makepad_csg_brep::EdgeId| all.iter().find(|e| e.id == *id).map_or(f64::MAX, |e| e.points.iter().map(|p| (0..3).map(|i| (p[i] - q[i]).powi(2)).sum::<f64>()).fold(f64::MAX, f64::min));
            pieces.sort_by(|a, b| d(a).total_cmp(&d(b)));
            pieces.truncate(1);
        }
        if n.chain {
            let sampled: Vec<_> = all.iter().map(|e| (e.id, &e.points[..])).collect();
            pieces = names::chain(&sampled, &pieces);
        }
        let mut kinds: Vec<&'static str> = pieces.iter().filter_map(|id| all.iter().find(|e| e.id == *id)).map(|e| shape_name(e.shape)).collect();
        kinds.sort_unstable();
        let how = if n.chain { " chain" } else if n.near.is_some() { " near" } else { "" };
        taken.push(BrepTaken { named: format!("edge({}, {}){how}", names::describe(&n.a), names::describe(&n.b)), kinds });
        for e in pieces {
            if !out.contains(&e) {
                out.push(e);
            }
        }
    }
    let edges: Vec<EdgeInfo> = all.into_iter().filter(|e| !e.smooth).collect();
    if sel.is_all() {
        return Ok(edges.iter().map(|e| e.id).collect());
    }
    let ys = edges.iter().flat_map(|e| e.points.iter().map(|p| p[1]));
    let (lo, hi) = ys.fold((f64::MAX, f64::MIN), |(l, h), y| (l.min(y), h.max(y)));
    for f in &sel.any {
        let hits: Vec<&EdgeInfo> = edges.iter().filter(|e| matches_filter(e, f, lo, hi)).collect();
        let picked: Vec<&EdgeInfo> = match f.near {
            Some(q) => {
                let d = |e: &EdgeInfo| names::polyline_distance(&e.points, q);
                hits.iter().copied().min_by(|a, b| d(a).total_cmp(&d(b))).into_iter().collect()
            }
            None => hits,
        };
        for e in picked {
            if !out.contains(&e.id) {
                out.push(e.id);
            }
        }
    }
    if out.is_empty() {
        return Err(BrepError::Input(format!("no edge matches this selection ({} sharp edges on the body)", edges.len())));
    }
    Ok(out)
}

#[cfg(test)]
mod deadline_tests {
    use super::*;

    #[test]
    fn priority_is_reserved_at_delivery_and_restored_on_send_failure() {
        use makepad_cpu_budget::{BACKGROUND, VISIBLE};
        let shared = Shared::default();
        // Another visible job is already waiting. A failed send must preserve its reservation.
        shared.ahead.store(1, Ordering::Release);
        for (class, expected) in [(VISIBLE, 2), (BACKGROUND, 1)] {
            let result = shared.send_counted(class, || {
                assert_eq!(shared.ahead.load(Ordering::Acquire), expected);
                Err("disconnected")
            });
            assert_eq!(result, Err("disconnected"));
            assert_eq!(shared.ahead.load(Ordering::Acquire), 1);
        }
        shared.send_counted(VISIBLE, || {
            // The receiver may take the new job before send returns.
            assert_eq!(shared.ahead.fetch_sub(1, Ordering::AcqRel), 2);
            Ok::<_, ()>(())
        }).unwrap();
        assert_eq!(shared.ahead.load(Ordering::Acquire), 1);
    }

    #[test]
    fn a_cancelled_kernel_call_cannot_accumulate_jobs_behind_an_endless_loop() {
        let engine = Engine::default();
        let (sender, receiver) = channel();
        assert!(engine.jobs.set(Mutex::new(sender)).is_ok());
        assert!(engine.ask(Vec::new(), Want::Display, Some(&|| true)).is_err());
        let stuck = receiver.recv().unwrap();
        for _ in 0..2 {
            assert!(engine.ask(Vec::new(), Want::Display, Some(&|| true)).is_err());
            assert!(receiver.try_recv().is_err());
        }
        drop(stuck);
        assert!(engine.ask(Vec::new(), Want::Display, Some(&|| true)).is_err());
        assert!(receiver.try_recv().is_ok());
    }

    #[test]
    fn a_worker_that_never_replies_times_out_and_receives_no_more_jobs() {
        let engine = Engine::default();
        // Keep the receive end alive, as if its worker were inside a call with no probes.
        let (sender, receiver) = channel();
        assert!(engine.jobs.set(Mutex::new(sender)).is_ok());
        let first = engine.ask(Vec::new(), Want::Display, None).err().unwrap();
        assert_eq!(first.message, "exact worker timed out");
        assert!(receiver.recv().unwrap().cancel.is_cancelled());
        let second = engine.ask(Vec::new(), Want::Display, None).err().unwrap();
        assert_eq!(second.message, gone().message);
        assert!(receiver.try_recv().is_err());
    }

    #[test]
    fn still_stopping_carries_stop_kind_and_timed_out_tracks_abandoned_worker() {
        let engine = Engine::default();
        let (sender, receiver) = channel();
        assert!(engine.jobs.set(Mutex::new(sender)).is_ok());
        assert!(!engine.timed_out());

        // Cancel a first ask so its job remains in `abandoned`.
        let cancelled = engine.ask(Vec::new(), Want::Display, Some(&|| true)).err().unwrap();
        assert_eq!(cancelled.kind, DiagnosticKind::Cancelled);
        let stuck = receiver.recv().unwrap();

        // While the abandoned job is still stopping, a cancelled ask returns Cancelled
        // and an expired ask with no cancel closure returns TimedOut (not General).
        let still_cancelled = engine.ask(Vec::new(), Want::Display, Some(&|| true)).err().unwrap();
        assert_eq!(still_cancelled.kind, DiagnosticKind::Cancelled);
        assert_eq!(still_cancelled.message, "The previous exact operation is still stopping.");

        let expired_clock = crate::work_time::WorkTime::new(Duration::ZERO);
        let still_timed_out = expired_clock
            .run(|| engine.ask(Vec::new(), Want::Display, None))
            .err()
            .unwrap();
        assert_eq!(still_timed_out.kind, DiagnosticKind::TimedOut);
        assert_eq!(still_timed_out.message, "The previous exact operation is still stopping.");
        assert!(!engine.timed_out());

        drop(stuck);
        // An expired ask with no cancel closure times out and marks the worker timed_out.
        let timed_out = expired_clock
            .run(|| engine.ask(Vec::new(), Want::Display, None))
            .err()
            .unwrap();
        assert_eq!(timed_out.kind, DiagnosticKind::TimedOut);
        assert!(engine.timed_out());
        let _ = receiver.recv().unwrap();
    }
}
