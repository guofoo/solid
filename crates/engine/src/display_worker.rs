//! The mesh preview and the exact pass have independent workers and caches.
//! A long kernel operation must never sit ahead of the next pointer edit.
use crate::{Built, Engine, Job, MeshEngine};
use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const QUIET: Duration = Duration::from_millis(200);

struct Refinement {
    job: Job,
    preview: Built,
}

struct State {
    generation: u64,
    quiet_at: Instant,
    dragging: bool,
    awaiting_preview: bool,
    preview: Option<Job>,
    exact: Option<Refinement>,
    replies: VecDeque<(Built, bool)>,
    retries: VecDeque<(u64, u64)>,
    hints: std::collections::HashMap<u64, Vec<crate::bindings::Hint>>,
    stop: bool,
}

struct Shared {
    state: Mutex<State>,
    changed: Condvar,
    wake: Box<dyn Fn() + Send + Sync>,
}

impl Shared {
    fn wait_until_quiet(&self, generation: u64) -> bool {
        let mut s = self.state.lock().unwrap();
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
        let s = self.state.lock().unwrap();
        s.stop || s.generation != generation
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
                generation: 0,
                quiet_at: Instant::now(),
                dragging: false,
                awaiting_preview: false,
                preview: None,
                exact: None,
                replies: VecDeque::new(),
                retries: VecDeque::new(),
                hints: Default::default(),
                stop: false,
            }),
            changed: Condvar::new(),
            wake: Box::new(wake),
        });
        let exact = crate::exact::enabled();
        let preview = shared.clone();
        match spawn(Box::new(move || preview_loop(preview, exact))) {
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
        let mut s = self.shared.state.lock().unwrap();
        if let Some(message) = &self.start_error {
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
        s.preview = Some(job);
        self.shared.changed.notify_all();
    }

    /// A held pointer can pause in place for longer than the debounce interval.
    pub fn set_dragging(&self, dragging: bool) {
        let mut s = self.shared.state.lock().unwrap();
        if s.dragging != dragging {
            s.dragging = dragging;
            s.quiet_at = Instant::now() + QUIET;
            self.shared.changed.notify_all();
        }
    }

    /// A still-pending body's revision and ID, when its next exact attempt begins.
    pub fn poll_retry(&self) -> Option<(u64, u64)> {
        self.shared.state.lock().unwrap().retries.pop_front()
    }

    pub fn refines(&self) -> bool {
        self.refines
    }

    /// The boolean is true for a final answer, including a retained mesh preview.
    pub fn poll(&self) -> Option<(Built, bool)> {
        let mut s = self.shared.state.lock().unwrap();
        let reply = s.replies.pop_front()?;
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
        self.shared.state.lock().unwrap().stop = true;
        self.shared.changed.notify_all();
        if let Some(thread) = self.preview.take() {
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
        let (job, gen) = {
            let s = shared.state.lock().unwrap();
            let mut s = shared
                .changed
                .wait_while(s, |s| !s.stop && s.preview.is_none())
                .unwrap();
            if s.stop {
                break;
            }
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
            let preview = if exact && solid.needs_pick_resolution() {
                let hints = shared.state.lock().unwrap().hints.get(id).cloned().unwrap_or_default();
                engine.named_preview(solid,&hints,&stop)
            } else { engine.build_cancellable(solid, &stop) };
            result.bodies.push((*id, preview));
        }
        let mut s = shared.state.lock().unwrap();
        if s.stop || s.generation != gen {
            continue;
        }
        let needs_refinement = exact && !job.bodies.is_empty();
        if needs_refinement {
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
            s.replies.push_back((result, true));
        }
        drop(s);
        (shared.wake)();

        // Opening a file pays for the original preview worker only. A submission
        // wakes this first debounce immediately, even if the pointer is still down.
        if needs_refinement && refiner.is_none() && shared.wait_until_quiet(gen) {
            let coordinator = shared.clone();
            match worker_thread("solid-refine").spawn(move || exact_loop(coordinator)) {
                Ok(thread) => refiner = Some(thread),
                Err(_) => {
                    let mut s = shared.state.lock().unwrap();
                    if let Some(work) = s.exact.take() {
                        let mut preview = work.preview;
                        for (_, result) in &mut preview.bodies {
                            if let Ok(mesh) = result {
                                *mesh = crate::approximation::settled(mesh.clone(), crate::approximation::Approximation::Explained("the exact worker could not start".into()));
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
        let (work, gen) = {
            let mut s = shared.state.lock().unwrap();
            while !s.stop && s.exact.is_none() {
                s = shared.changed.wait(s).unwrap();
            }
            if s.stop {
                return;
            }
            (s.exact.take().unwrap(), s.generation)
        };
        engine.begin_batch();
        for ((id, solid), (_, preview)) in work.job.bodies.iter().zip(work.preview.bodies) {
            if !shared.wait_until_quiet(gen) {
                break;
            }
            let result = refine_while_quiet(
                |allowance| {
                    if allowance > crate::mesh_engine::FIRST_ALLOWANCE && std::env::var_os("SOLID_ENGINE_TRACE").is_some() {
                        eprintln!("[solid-engine] retry revision={} body={} cpu_seconds={}", work.job.revision, id, allowance.as_secs());
                    }
                    engine.refine_for(solid, preview.clone(), allowance, &|| shared.cancelled(gen))
                },
                || {
                    if !shared.wait_until_quiet(gen) { return false; }
                    let mut state = shared.state.lock().unwrap();
                    if state.stop || state.generation != gen { return false; }
                    state.retries.push_back((work.job.revision, *id));
                    drop(state);
                    (shared.wake)();
                    true
                },
            );
            let mut s = shared.state.lock().unwrap();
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

pub(crate) fn refine_while_quiet(
    mut run: impl FnMut(Duration) -> BodyResult,
    mut retry: impl FnMut() -> bool,
) -> BodyResult {
    let first = crate::mesh_engine::FIRST_ALLOWANCE;
    let mut result = run(first);
    for multiple in [2, 3] {
        let timed_out = match &result {
            Ok(mesh) => mesh.exact_build_timed_out(),
            Err(e) => matches!(e.kind, crate::BuildErrorKind::Refused(crate::approximation::Approximation::TimedOut)),
        };
        if !timed_out || !retry() { break; }
        result = run(first * multiple);
    }
    result
}

#[cfg(test)]
mod retry_tests {
    use super::*;
    #[test]
    fn a_retained_preview_can_refine_on_the_second_attempt() {
        let solid = crate::Solid::Box { size: [4., 5., 6.] };
        let preview = MeshEngine::mesh_only().build(&solid).unwrap();
        let mut engine = MeshEngine::new();
        let mut notices = 0;
        let answer = refine_while_quiet(|allowance| {
            if allowance == crate::mesh_engine::FIRST_ALLOWANCE {
                Ok(crate::approximation::settled(preview.clone(), crate::approximation::Approximation::TimedOut))
            } else {
                engine.build(&solid)
            }
        }, || { notices += 1; true }).unwrap();
        assert!(answer.exact);
        assert_eq!(notices, 1);
        let fallback = MeshEngine::mesh_only().build(&solid).unwrap();
        let _ = refine_while_quiet(|_| Ok(fallback.clone()), || panic!("permanent fallback retried"));
    }

    #[test]
    fn only_timeouts_retry_with_more_cpu_and_a_superseding_edit_stops_them() {
        let timeout = || Err(crate::mesh_engine::timeout_error());
        let mut limits = Vec::new();
        let mut notices = 0;
        let result = refine_while_quiet(|limit| { limits.push(limit.as_secs()); timeout() },
            || { notices += 1; true });
        assert!(result.is_err());
        assert_eq!(limits, [5, 10, 15]);
        assert_eq!(notices, 2);
        limits.clear();
        let _ = refine_while_quiet(|limit| { limits.push(limit.as_secs()); timeout() }, || false);
        assert_eq!(limits.len(), 1);
        let err = crate::BuildError::new("Invalid outline.");
        let _ = refine_while_quiet(|_| Err(err.clone()), || panic!("permanent failure retried"));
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
