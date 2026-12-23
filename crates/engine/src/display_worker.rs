//! The mesh preview and the exact pass have independent workers and caches.
//! A long kernel operation must never sit ahead of the next pointer edit.
use crate::{approximation::{settled, Approximation}, Built, Engine, Job, MeshEngine};
use solid_worker::Exit;
use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const QUIET: Duration = Duration::from_millis(200);

struct Refinement {
    job: Job,
    preview: Built,
}

struct Outstanding {
    revision: u64,
    // Keep a published preview if only refinement fails.
    bodies: VecDeque<(u64, Option<Arc<crate::Mesh>>)>,
}

struct State {
    #[cfg(feature = "testtime")]
    context: crate::testtime::Context,
    generation: u64,
    quiet_at: Instant,
    dragging: bool,
    awaiting_preview: bool,
    preview: Option<Job>,
    exact: Option<Refinement>,
    replies: VecDeque<(Built, bool)>,
    retries: VecDeque<(u64, u64)>,
    hints: std::collections::HashMap<u64, Vec<crate::bindings::Hint>>,
    outstanding: Option<Outstanding>,
    failure: Option<String>,
    failure_reported: bool,
    stop: bool,
}

struct Shared {
    state: Mutex<State>,
    changed: Condvar,
    wake: Box<dyn Fn() + Send + Sync>,
    panic_in: std::sync::atomic::AtomicU8,
    fail_start: std::sync::atomic::AtomicBool,
}

impl Shared {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn wait_until_quiet(&self, generation: u64) -> bool {
        let mut s = self.state();
        while !s.stop && s.generation == generation {
            if s.dragging || s.awaiting_preview {
                s = self.changed.wait(s).unwrap();
            } else {
                let remaining = s.quiet_at.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    return true;
                }
                s = self.changed.wait_timeout(s, remaining).unwrap().0;
            }
        }
        false
    }

    fn cancelled(&self, generation: u64) -> bool {
        let s = self.state();
        s.stop || s.generation != generation
    }

    fn on_exit(&self, name: &str, exit: Exit) {
        let message = format!("The {name} {exit}");
        let pending = {
            let mut s = self.state();
            if s.stop { return; }
            s.stop = true;
            s.failure = Some(message.clone());
            s.preview = None;
            s.exact = None;
            s.retries.clear();
            s.outstanding.take()
        };
        self.changed.notify_all();
        if let Some(pending) = pending {
            let reason = Approximation::WorkerStopped(message.clone().into());
            let bodies = pending.bodies.into_iter().map(|(id, preview)| {
                let result = match preview {
                    Some(mesh) => Ok(settled(mesh, reason.clone())),
                    None => Err(crate::BuildError::new(message.clone())),
                };
                (id, result)
            }).collect();
            let mut s = self.state();
            s.replies.push_back((Built { revision: pending.revision, bodies }, true));
        }
        (self.wake)();
    }

    fn fail_test_job(&self, stage: u8) {
        use std::sync::atomic::Ordering::Relaxed;
        if self.panic_in.compare_exchange(stage, 0, Relaxed, Relaxed).is_ok() {
            panic!("test: display build panicked");
        }
    }
}

/// Latest submitted geometry wins. A nonfinal reply contains successful previews only.
pub struct DisplayWorker {
    shared: Arc<Shared>,
    preview: Option<JoinHandle<()>>,
    refines: bool,
    start_error: Option<String>,
}

impl DisplayWorker {
    pub fn new(wake: impl Fn() + Send + Sync + 'static) -> Self {
        Self::start(wake, |run| worker_thread("solid-preview").spawn(run))
    }

    fn start(
        wake: impl Fn() + Send + Sync + 'static,
        spawn: impl FnOnce(Box<dyn FnOnce() + Send>) -> std::io::Result<JoinHandle<()>>,
    ) -> Self {
        let shared = Arc::new(Shared {
            state: Mutex::new(State {
                #[cfg(feature = "testtime")]
                context: Default::default(),
                generation: 0,
                quiet_at: Instant::now(),
                dragging: false,
                awaiting_preview: false,
                preview: None,
                exact: None,
                replies: VecDeque::new(),
                retries: VecDeque::new(),
                hints: Default::default(),
                outstanding: None,
                failure: None,
                failure_reported: false,
                stop: false,
            }),
            changed: Condvar::new(),
            wake: Box::new(wake),
            panic_in: Default::default(),
            fail_start: Default::default(),
        });
        let exact = crate::exact::enabled();
        let preview = shared.clone();
        match spawn(Box::new(move || solid_worker::supervise(
            || preview_loop(preview.clone(), exact),
            |exit| preview.on_exit("display preview", exit),
        ))) {
            Ok(thread) => Self { shared, preview: Some(thread), refines: exact, start_error: None },
            Err(error) => Self {
                shared, preview: None, refines: false,
                start_error: Some(format!("The display worker could not start: {error}")),
            },
        }
    }

    pub fn submit(&self, job: Job) {
        self.submit_with_previous(job, |_| None);
    }

    /// A finishing command may have verified the edge before this display worker
    /// ever saw the part. The preview checks the entire input recipe before reuse.
    pub fn submit_with_previous<'a>(&self, job: Job, previous: impl Fn(u64) -> Option<&'a crate::Mesh>) {
        let mut s = self.shared.state();
        if let Some(message) = self.start_error.as_ref().or(s.failure.as_ref()).cloned() {
            s.replies.clear();
            s.replies.push_back((Built {
                revision: job.revision,
                bodies: job.bodies.into_iter().map(|(id, _)| {
                    (id, Err(crate::BuildError::new(message.clone())))
                }).collect(),
            }, true));
            drop(s);
            (self.shared.wake)();
            return;
        }
        s.hints.retain(|id,_| job.bodies.iter().any(|(body,_)| body==id));
        for (id, _) in &job.bodies {
            if let Some(mesh) = previous(*id).filter(|m| !m.resolved.is_empty()) {
                s.hints.insert(*id, mesh.resolved.clone());
            }
        }
        s.generation += 1;
        s.quiet_at = Instant::now() + QUIET;
        s.awaiting_preview = true;
        s.replies.clear();
        s.retries.clear();
        s.exact = None;
        s.outstanding = Some(Outstanding {
            revision: job.revision,
            bodies: job.bodies.iter().map(|(id, _)| (*id, None)).collect(),
        });
        #[cfg(feature = "testtime")]
        { s.context = crate::testtime::context(); }
        s.preview = Some(job);
        self.shared.changed.notify_all();
    }

    /// A held pointer can pause in place for longer than the debounce interval.
    pub fn set_dragging(&self, dragging: bool) {
        let mut s = self.shared.state();
        if s.dragging != dragging {
            s.dragging = dragging;
            s.quiet_at = Instant::now() + QUIET;
            self.shared.changed.notify_all();
        }
    }

    /// A still-pending body's revision and ID, when its next exact attempt begins.
    pub fn poll_retry(&self) -> Option<(u64, u64)> {
        self.shared.state().retries.pop_front()
    }

    pub fn refines(&self) -> bool {
        self.refines
    }

    pub fn stopped(&self) -> bool {
        self.start_error.is_some() || self.shared.state().stop
    }

    /// Test hook: fail the next exact-refinement worker spawn once, then allow retries to start.
    #[doc(hidden)]
    pub fn fail_next_exact_start(&self) {
        self.shared.fail_start.store(true, std::sync::atomic::Ordering::Relaxed);
    }

    /// Test hook: make the next exact-refinement stage panic once so the worker stops with its
    /// retained preview (`Approximation::WorkerStopped`).
    #[doc(hidden)]
    pub fn panic_next_exact_stage(&self) {
        self.shared.panic_in.store(2, std::sync::atomic::Ordering::Relaxed);
    }

    /// A final reply preserves any preview that made it to the screen. Report the
    /// infrastructure problem separately even when all bodies have previews.
    pub fn take_failure(&self) -> Option<String> {
        let mut s = self.shared.state();
        if s.failure_reported { return None; }
        let message = s.failure.clone()?;
        s.failure_reported = true;
        Some(message)
    }

    /// The boolean is true for a final answer, including a retained mesh preview.
    pub fn poll(&self) -> Option<(Built, bool)> {
        let mut s = self.shared.state();
        let reply = s.replies.pop_front()?;
        #[cfg(test)]
        let reply = crate::final_answers::substitute(reply);
        if !reply.1 {
            // A window opening a file may still be drawing its first frame.
            // Give it the quiet interval to present the preview before asking for exact work.
            s.awaiting_preview = false;
            s.quiet_at = Instant::now() + QUIET;
            self.shared.changed.notify_all();
        }
        Some(reply)
    }
}

impl Drop for DisplayWorker {
    fn drop(&mut self) {
        let failed = {
            let mut s = self.shared.state();
            s.stop = true;
            s.failure.is_some()
        };
        self.shared.changed.notify_all();
        // A failed stage already stopped its peer. Do not wait on that peer's last build.
        if let Some(thread) = self.preview.take().filter(|_| !failed) {
            let _ = thread.join();
        }
    }
}

fn worker_thread(name: &str) -> thread::Builder {
    thread::Builder::new().name(name.into()).stack_size(32 << 20)
}

fn preview_loop(shared: Arc<Shared>, exact: bool) {
    makepad_cpu_budget::set_thread_class(makepad_cpu_budget::VISIBLE);
    let mut refiner = None;
    let mut engine = MeshEngine::mesh_only();
    loop {
        #[cfg(feature = "testtime")]
        let origin;
        let (job, gen) = {
            let s = shared.state();
            let mut s = shared
                .changed
                .wait_while(s, |s| !s.stop && s.preview.is_none())
                .unwrap();
            if s.stop {
                break;
            }
            #[cfg(feature = "testtime")]
            { origin = s.context; }
            (s.preview.take().unwrap(), s.generation)
        };
        engine.begin_batch();
        let stop = || shared.cancelled(gen);
        let mut result = Built {
            revision: job.revision,
            bodies: Vec::with_capacity(job.bodies.len()),
        };
        for (id, solid) in &job.bodies {
            if stop() {
                break;
            }
            shared.fail_test_job(1);
            #[cfg(feature = "testtime")]
            let _body = origin.enter(*id);
            let preview = if exact && solid.needs_pick_resolution() {
                let hints = shared.state().hints.get(id).cloned().unwrap_or_default();
                engine.named_preview(solid,&hints,&stop)
            } else { engine.build_cancellable(solid, &stop) };
            result.bodies.push((*id, preview));
        }
        let mut s = shared.state();
        if s.stop || s.generation != gen {
            continue;
        }
        let needs_refinement = exact && !job.bodies.is_empty();
        if needs_refinement {
            if let Some(pending) = &mut s.outstanding {
                for ((_, saved), (_, built)) in pending.bodies.iter_mut().zip(&result.bodies) {
                    *saved = built.as_ref().ok().cloned();
                }
            }
            let successes = result
                .bodies
                .iter()
                .filter(|(_, r)| r.is_ok())
                .cloned()
                .collect();
            s.replies.push_back((
                Built {
                    revision: job.revision,
                    bodies: successes,
                },
                false,
            ));
            s.exact = Some(Refinement {
                job,
                preview: result,
            });
            shared.changed.notify_all();
        } else {
            s.outstanding = None;
            s.replies.push_back((result, true));
        }
        drop(s);
        (shared.wake)();

        // Opening a file pays for the original preview worker only. A submission
        // wakes this first debounce immediately, even if the pointer is still down.
        if needs_refinement && refiner.is_none() && shared.wait_until_quiet(gen) {
            let coordinator = shared.clone();
            let spawn = || worker_thread("solid-refine").spawn(move || solid_worker::supervise(
                || exact_loop(coordinator.clone()),
                |exit| coordinator.on_exit("display refinement", exit),
            ));
            let spawn = || if shared.fail_start.swap(false, std::sync::atomic::Ordering::Relaxed) {
                Err(std::io::Error::other("test thread limit"))
            } else { spawn() };
            match spawn() {
                Ok(thread) => refiner = Some(thread),
                Err(_) => {
                    let mut s = shared.state();
                    if let Some(work) = s.exact.take() {
                        s.outstanding = None;
                        let mut preview = work.preview;
                        for (_, result) in &mut preview.bodies {
                            match result {
                                Ok(mesh) => *mesh = settled(mesh.clone(), Approximation::WorkerStart),
                                Err(e) => e.exact_failure = Some(Box::new(Approximation::WorkerStart)),
                            }
                        }
                        s.replies.push_back((preview, true));
                        drop(s);
                        (shared.wake)();
                    }
                }
            }
        }
    }
    if let Some(thread) = refiner {
        let _ = thread.join();
    }
}

fn exact_loop(shared: Arc<Shared>) {
    makepad_cpu_budget::set_thread_class(makepad_cpu_budget::BACKGROUND);
    let mut engine = MeshEngine::new();
    loop {
        #[cfg(feature = "testtime")]
        let origin;
        let (work, gen) = {
            let mut s = shared.state();
            while !s.stop && s.exact.is_none() {
                s = shared.changed.wait(s).unwrap();
            }
            if s.stop {
                return;
            }
            #[cfg(feature = "testtime")]
            { origin = s.context; }
            (s.exact.take().unwrap(), s.generation)
        };
        engine.begin_batch();
        for ((id, solid), (_, preview)) in work.job.bodies.iter().zip(work.preview.bodies) {
            if !shared.wait_until_quiet(gen) {
                break;
            }
            shared.fail_test_job(2);
            #[cfg(feature = "testtime")]
            let _body = origin.enter(*id);
            let result = refine_body(&mut engine, solid, preview, &|| shared.cancelled(gen), {
                let shared = shared.clone();
                let (revision, id) = (work.job.revision, *id);
                move || {
                    let mut state = shared.state();
                    if state.stop || state.generation != gen { return; }
                    state.retries.push_back((revision, id));
                    drop(state);
                    (shared.wake)();
                }
            });
            let mut s = shared.state();
            if s.stop || s.generation != gen {
                break;
            }
            if let Ok(mesh) = &result {
                if !mesh.resolved.is_empty() {
                    s.hints.insert(*id,mesh.resolved.clone());
                } else if !solid.needs_pick_resolution() {
                    s.hints.remove(id);
                }
            }
            if let Some(pending) = &mut s.outstanding {
                pending.bodies.pop_front();
                if pending.bodies.is_empty() { s.outstanding = None; }
            }
            s.replies.push_back((
                Built {
                    revision: work.job.revision,
                    bodies: vec![(*id, result)],
                },
                true,
            ));
            drop(s);
            (shared.wake)();
        }
    }
}

type BodyResult = Result<Arc<crate::Mesh>, crate::BuildError>;

/// One exact build of a body, with [`crate::mesh_engine::LAST_ALLOWANCE`] of CPU. When it has
/// used the first allowance and goes on, `still_building` is called once: the row says that
/// the exact body is still being built, and the exact body replaces the preview when it is
/// done. A build that is cut off at the last allowance says so and what to do.
pub(crate) fn refine_body(
    engine: &mut MeshEngine, solid: &crate::Solid, preview: BodyResult,
    cancelled: &dyn Fn() -> bool, still_building: impl Fn() + Send + Sync + 'static,
) -> BodyResult {
    let told = std::sync::atomic::AtomicBool::new(false);
    let trace = std::env::var_os("SOLID_ENGINE_TRACE").is_some();
    engine.long_build = Some(Arc::new(move || {
        if !told.swap(true, std::sync::atomic::Ordering::Relaxed) {
            if trace { eprintln!("[solid-engine] the first allowance is used; the exact build goes on"); }
            still_building();
        }
    }));
    let result = engine.refine_for(solid, preview, crate::mesh_engine::LAST_ALLOWANCE, cancelled);
    engine.long_build = None;
    result
}

#[cfg(test)]
mod retry_tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn a_build_past_its_first_allowance_says_so_once_and_ends_exact() {
        let solid = crate::Solid::Boolean {
            mode: crate::BoolMode::Difference,
            a: Box::new(crate::Solid::Box { size: [40., 10., 30.] }),
            tools: vec![crate::Solid::Cylinder { radius: 4., top_radius: 4., height: 30. }],
        };
        let preview = MeshEngine::mesh_only().build(&solid);
        let mut engine = MeshEngine::new();
        engine.first_allowance = Duration::ZERO;
        let told = Arc::new(AtomicUsize::new(0));
        let count = told.clone();
        let mesh = refine_body(&mut engine, &solid, preview, &|| false, move || { count.fetch_add(1, Ordering::Relaxed); }).unwrap();
        assert!(mesh.exact, "{:?}", mesh.approximation_reason());
        assert_eq!(told.load(Ordering::Relaxed), 1, "one notice, however often the build polls");
        assert!(engine.long_build.is_none());
        // Inside its first allowance a build says nothing.
        let mut engine = MeshEngine::new();
        let quiet = Arc::new(AtomicUsize::new(0));
        let count = quiet.clone();
        let box_solid = crate::Solid::Box { size: [4., 5., 6.] };
        let mesh = refine_body(&mut engine, &box_solid, Err(crate::BuildError::new("no preview")), &|| false,
            move || { count.fetch_add(1, Ordering::Relaxed); }).unwrap();
        assert!(mesh.exact);
        assert_eq!(quiet.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn a_refused_outline_keeps_its_error_at_the_last_allowance() {
        let invalid = crate::Solid::Invalid("Invalid outline.".into());
        let mut engine = MeshEngine::new();
        let preview = MeshEngine::mesh_only().build(&invalid);
        let error = refine_body(&mut engine, &invalid, preview, &|| false, || {}).unwrap_err();
        assert_eq!(error.message, "Invalid outline.");
    }
}

#[cfg(test)]
#[test]
fn a_display_worker_that_cannot_start_finalizes_each_requested_body_with_an_error() {
    let worker = DisplayWorker::start(|| {}, |_| Err(std::io::Error::other("test thread limit")));
    worker.submit(Job { revision: 5, bodies: vec![(23, crate::Solid::Box { size: [10.; 3] })] });
    let (reply, final_answer) = worker.poll().unwrap();
    assert!(final_answer);
    assert_eq!(reply.revision, 5);
    assert_eq!(reply.bodies[0].0, 23);
    assert_eq!(reply.bodies[0].1.as_ref().unwrap_err().message, "The display worker could not start: test thread limit");
    assert!(worker.poll().is_none());
}

#[cfg(test)]
#[test]
fn a_failed_refiner_start_marks_the_batch_and_allows_the_next_start() {
    let (wake, ready) = std::sync::mpsc::channel();
    let worker = DisplayWorker::new(move || { let _ = wake.send(()); });
    worker.shared.fail_start.store(true, std::sync::atomic::Ordering::Relaxed);
    let block = crate::Solid::Box { size: [3.; 3] };
    worker.submit(Job { revision: 1, bodies: vec![
        (1, block.clone()), (2, crate::Solid::Invalid("Invalid outline.".into())),
    ] });
    let poll = || {
        ready.recv_timeout(crate::GATE_WAIT).expect("waiting for the display batch");
        worker.poll().unwrap()
    };
    assert!(!poll().1);
    let (reply, done) = poll();
    assert!(done);
    let why = Some("the exact worker could not start");
    let mesh = reply.bodies[0].1.as_ref().unwrap();
    assert_eq!(mesh.approximation_reason(), why);
    assert_eq!(mesh.exact_build_failure(), why);
    let error = reply.bodies[1].1.as_ref().unwrap_err();
    assert_eq!(error.message, "Invalid outline.");
    assert_eq!(error.exact_build_failure(), why);
    assert!(worker.take_failure().is_none() && !worker.stopped());
    worker.submit(Job { revision: 2, bodies: vec![(1, block)] });
    assert!(!poll().1);
    let (reply, done) = poll();
    assert!(done && reply.bodies[0].1.as_ref().unwrap().exact);
}

#[cfg(test)]
#[test]
fn a_lost_display_stage_finalizes_the_batch_and_keeps_any_published_preview() {
    use std::sync::{atomic::Ordering, mpsc};
    let job = || Job { revision: 17, bodies: vec![
        (3, crate::Solid::Box { size: [2.; 3] }),
        (4, crate::Solid::Box { size: [3.; 3] }),
    ] };
    let worker = |stage| {
        let (wake, ready) = mpsc::channel();
        let worker = DisplayWorker::new(move || { let _ = wake.send(()); });
        worker.shared.panic_in.store(stage, Ordering::Relaxed);
        (worker, ready)
    };
    for stage in [1, 2] {
        let (display, ready) = worker(stage);
        let has_preview = stage == 2;
        if has_preview && !display.refines() { continue; }
        display.submit(job());
        ready.recv_timeout(crate::GATE_WAIT).unwrap();
        if has_preview {
            let (preview, final_answer) = display.poll().unwrap();
            assert!(!final_answer);
            assert_eq!(preview.bodies.len(), 2);
            ready.recv_timeout(crate::GATE_WAIT).unwrap();
        }
        let (reply, final_answer) = display.poll().unwrap();
        assert!(final_answer && display.stopped());
        assert_eq!(reply.revision, 17);
        assert_eq!(reply.bodies.iter().map(|b| b.0).collect::<Vec<_>>(), [3, 4]);
        for (_, result) in reply.bodies {
            if has_preview {
                let mesh = result.unwrap();
                assert!(!mesh.exact);
                assert_eq!(mesh.approximation_reason(), Some("The display refinement worker panicked"));
                assert_eq!(mesh.exact_build_failure(), mesh.approximation_reason());
            } else {
                assert_eq!(result.unwrap_err().message, "The display preview worker panicked");
            }
        }
        assert!(display.take_failure().unwrap().ends_with("worker panicked"));
        assert!(display.take_failure().is_none());
        let (fresh, ready) = worker(0);
        fresh.submit(job());
        ready.recv_timeout(crate::GATE_WAIT).unwrap();
        assert!(fresh.poll().unwrap().0.bodies.iter().all(|(_, result)| result.is_ok()));
    }
}
