//! Builds on a background thread so the UI never blocks. Latest job wins.

use crate::{BuildError, Engine, Mesh, Solid};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread::JoinHandle;

/// The bodies of one document revision to build, each with the caller's id for it.
#[derive(Clone, Debug, PartialEq)]
pub struct Job {
    /// The caller's number for this state of the document; it comes back in [`Built`].
    pub revision: u64,
    /// Each body's id (the caller's) and the solid to build for it.
    pub bodies: Vec<(u64, Solid)>,
}

/// A finished [`Job`]: its revision and each body's mesh or error, in the job's order.
#[derive(Clone, Debug)]
pub struct Built {
    /// The revision of the job this is the result of.
    pub revision: u64,
    /// Each body's id and its mesh, or why it could not be built.
    pub bodies: Vec<(u64, Result<Arc<Mesh>, BuildError>)>,
}

/// An [`Engine`] on its own thread. Dropping a live worker stops it and waits for it.
pub struct Worker {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

struct Shared {
    state: Mutex<State>,
    /// Signalled when a job is queued or the worker is dropped.
    changed: Condvar,
}

type Task = Box<dyn FnOnce(&mut dyn Engine, &dyn Fn() -> bool) -> Built + Send>;

enum Queued {
    Bodies(Job, bool),
    Task(Task),
}

#[derive(Default)]
struct State {
    queued: Option<Queued>,
    finished: Option<Built>,
    stop: bool,
    exit: Option<solid_worker::Exit>,
    cancellation: u64,
}

impl Shared {
    /// The state, also after a thread panicked while holding it (every update is a single assignment).
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl Worker {
    /// `wake` is called on the worker thread each time a result becomes available.
    pub fn new(engine: Box<dyn Engine>, wake: Box<dyn Fn() + Send>) -> std::io::Result<Self> {
        Self::start(engine, wake, |run| std::thread::Builder::new()
            .name("solid-engine".into())
            // Graph lowering and the platform evaluator recurse through feature history.
            .stack_size(32 * 1024 * 1024)
            .spawn(run))
    }

    fn start(
        engine: Box<dyn Engine>, wake: Box<dyn Fn() + Send>,
        spawn: impl FnOnce(Box<dyn FnOnce() + Send>) -> std::io::Result<JoinHandle<()>>,
    ) -> std::io::Result<Self> {
        let shared = Arc::new(Shared { state: Mutex::new(State::default()), changed: Condvar::new() });
        let thread = spawn({
            let shared = shared.clone();
            Box::new(move || solid_worker::supervise(
                || run(&shared, engine, wake.as_ref()),
                |reason| {
                    let mut state = shared.state();
                    if state.stop { return; }
                    state.exit = Some(reason);
                    let discarded = state.queued.take();
                    drop(state);
                    drop(discarded);
                    wake();
                },
            ))
        })?;
        Ok(Self { shared, thread: Some(thread) })
    }

    /// Queues a job; a queued job that has not started is replaced by a newer one.
    pub fn submit(&self, job: Job) {
        self.submit_job(job, false);
    }

    /// Try alternatives in order and return the attempted prefix, ending at the first success.
    pub fn submit_first(&self, job: Job) {
        self.submit_job(job, true);
    }

    fn submit_job(&self, job: Job, first_success: bool) {
        self.queue(Queued::Bodies(job, first_success));
    }

    /// Queue a build whose input depends on inspecting another body's mesh.
    pub fn submit_task(&self, task: impl FnOnce(&mut dyn Engine, &dyn Fn() -> bool) -> Built + Send + 'static) {
        self.queue(Queued::Task(Box::new(task)));
    }

    fn queue(&self, job: Queued) {
        let mut state = self.shared.state();
        if state.exit.is_some() { return; }
        state.finished = None;
        state.queued = Some(job);
        self.shared.changed.notify_one();
    }

    /// Discard queued and completed replies and ask any active build to stop.
    pub fn cancel(&self) {
        let mut state = self.shared.state();
        state.queued = None;
        state.finished = None;
        state.cancellation = state.cancellation.wrapping_add(1);
    }

    /// Non-blocking: the newest finished result since the last call, if any.
    pub fn poll(&self) -> Option<Built> {
        self.shared.state().finished.take()
    }

    /// An unexpected exit. The owner fails the pending command and creates a fresh worker.
    pub fn failure(&self) -> Option<solid_worker::Exit> {
        self.shared.state().exit
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        let failed = {
            let mut state = self.shared.state();
            state.stop = true;
            state.exit.is_some()
        };
        self.shared.changed.notify_one();
        if let Some(thread) = self.thread.take().filter(|_| !failed) {
            let _ = thread.join();
        }
    }
}

/// The worker thread: build the queued job, publish it, wake the caller, wait for the next.
fn run(shared: &Shared, mut engine: Box<dyn Engine>, wake: &dyn Fn()) {
    'jobs: loop {
        let (task, cancellation) = {
            let mut state = shared.state();
            loop {
                if state.stop {
                    return;
                }
                if let Some(job) = state.queued.take() {
                    break (job, state.cancellation);
                }
                state = shared.changed.wait(state).unwrap_or_else(|poisoned| poisoned.into_inner());
            }
        };
        engine.begin_batch();
        let stop = || {
            let state = shared.state();
            state.stop || state.cancellation != cancellation || state.queued.is_some()
        };
        let built = match task {
            Queued::Task(task) => task(engine.as_mut(), &stop),
            Queued::Bodies(job, first_success) => {
                let mut bodies = Vec::with_capacity(job.bodies.len());
                for (id, solid) in &job.bodies {
                    if stop() { continue 'jobs; }
                    let result = engine.build_cancellable(solid, &stop);
                    let done = first_success && result.is_ok();
                    bodies.push((*id, result));
                    if done { break; }
                }
                Built { revision: job.revision, bodies }
            }
        };
        {
            let mut state = shared.state();
            if state.stop { return; }
            if state.cancellation != cancellation || state.queued.is_some() { continue; }
            state.finished = Some(built);
        }
        wake();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MeshEngine;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    const WAIT: Duration = Duration::from_secs(20);

    fn cuboid(x: f64, y: f64, z: f64) -> Solid {
        Solid::Box { size: [x, y, z] }
    }

    /// An engine that records what it is asked to do and waits for a go-ahead before each build.
    struct Gated {
        log: Arc<Mutex<Vec<String>>>,
        go: mpsc::Receiver<()>,
        inner: MeshEngine,
    }

    impl Engine for Gated {
        fn build(&mut self, solid: &Solid) -> Result<Arc<Mesh>, BuildError> {
            self.log.lock().unwrap().push(format!("{solid:?}"));
            // Never forever: a test that goes wrong must fail, not hang.
            self.go.recv_timeout(WAIT).map_err(|_| BuildError::new("the test gave no go-ahead"))?;
            self.inner.build(solid)
        }

        fn begin_batch(&mut self) {
            self.log.lock().unwrap().push("batch".into());
        }
    }

    /// Waits until `done` holds, failing the test if it never does.
    fn until(what: &str, done: impl Fn() -> bool) {
        let deadline = Instant::now() + WAIT;
        while !done() {
            assert!(Instant::now() < deadline, "timed out waiting until {what}");
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn superseded_batch_skips_its_remaining_bodies() {
        let log = Arc::new(Mutex::new(Vec::new()));
        let (go, gate) = mpsc::channel();
        let (wake, ready) = mpsc::channel();
        let worker = Worker::new(Box::new(Gated { log: log.clone(), go: gate, inner: MeshEngine::new() }),
            Box::new(move || wake.send(()).unwrap())).unwrap();
        worker.submit(Job { revision: 1, bodies: vec![(1, cuboid(1., 1., 1.)), (2, cuboid(2., 2., 2.))] });
        until("first build", || log.lock().unwrap().len() == 2);
        worker.submit(Job { revision: 2, bodies: vec![(3, cuboid(3., 3., 3.))] });
        for _ in 0..3 { go.send(()).unwrap(); }
        loop {
            ready.recv_timeout(WAIT).unwrap();
            if worker.poll().is_some_and(|reply| reply.revision == 2) { break; }
        }
        assert!(log.lock().unwrap().iter().all(|s| !s.contains("[2.0")));
    }

    #[test]
    fn builds_in_the_background_and_wakes() {
        let (woke, wakes) = mpsc::channel();
        let worker = Worker::new(Box::new(MeshEngine::new()), Box::new(move || woke.send(()).unwrap())).unwrap();
        assert!(worker.poll().is_none(), "nothing to report before any job");

        let good = Solid::Placed { solid: Box::new(cuboid(40.0, 20.0, 30.0)), position: [0.0, 10.0, 0.0], rotation: [0.0; 3] };
        worker.submit(Job { revision: 7, bodies: vec![(11, good.clone()), (12, Solid::Sphere { radius: -1.0 }), (13, good.clone())] });
        wakes.recv_timeout(WAIT).expect("the worker wakes the caller when the job is done");
        let built = worker.poll().expect("a result after the wake");
        assert_eq!(built.revision, 7);
        assert_eq!(built.bodies.iter().map(|(id, _)| *id).collect::<Vec<_>>(), [11, 12, 13], "the job's bodies, in order");
        let first = built.bodies[0].1.clone().unwrap();
        assert!((first.volume - 24000.0).abs() < 1e-3);
        assert!(built.bodies[1].1.as_ref().unwrap_err().message.contains("sphere radius"), "one bad body does not stop the others");
        assert!(Arc::ptr_eq(&first, built.bodies[2].1.as_ref().unwrap()), "equal solids in one job share a mesh");
        assert!(worker.poll().is_none(), "a result is handed over once");

        // An unchanged body keeps its mesh from one revision to the next.
        worker.submit(Job { revision: 8, bodies: vec![(11, good), (14, Solid::Sphere { radius: 5.0 })] });
        wakes.recv_timeout(WAIT).unwrap();
        let built = worker.poll().unwrap();
        assert_eq!(built.revision, 8);
        assert!(Arc::ptr_eq(&first, built.bodies[0].1.as_ref().unwrap()));
        assert!(built.bodies[1].1.is_ok());

        // An empty job is a result too: the document has no bodies.
        worker.submit(Job { revision: 9, bodies: Vec::new() });
        wakes.recv_timeout(WAIT).unwrap();
        let built = worker.poll().unwrap();
        assert_eq!((built.revision, built.bodies.len()), (9, 0));
    }

    #[test]
    fn latest_job_wins() {
        let log = Arc::new(Mutex::new(Vec::new()));
        let (go, gate) = mpsc::channel();
        let (woke, wakes) = mpsc::channel();
        let wake_count = Arc::new(AtomicUsize::new(0));
        let worker = Worker::new(Box::new(Gated { log: log.clone(), go: gate, inner: MeshEngine::new() }), {
            let wake_count = wake_count.clone();
            Box::new(move || {
                wake_count.fetch_add(1, Ordering::SeqCst);
                woke.send(()).unwrap();
            })
        }).unwrap();
        let job = |revision: u64| Job { revision, bodies: vec![(1, Solid::Sphere { radius: revision as f64 })] };
        let started = |text: &str| until(text, || log.lock().unwrap().iter().any(|entry| entry.contains(text)));

        // Job 1 is being built (held at the gate) while 2, 3 and 4 arrive: only 4 is built after it.
        worker.submit(job(1));
        started("radius: 1.0");
        worker.submit(job(2));
        worker.submit(job(3));
        worker.submit(job(4));
        assert!(worker.poll().is_none(), "nothing has finished yet");
        go.send(()).unwrap();
        started("radius: 4.0");
        assert!(worker.poll().is_none(), "the superseded last body was published");
        assert!(wakes.try_recv().is_err(), "the superseded job woke the caller");
        go.send(()).unwrap();
        wakes.recv_timeout(WAIT).unwrap();
        let built = worker.poll().expect("the newest finished result");
        assert_eq!(built.revision, 4);
        let exact = 4.0 / 3.0 * std::f64::consts::PI * 64.0;
        assert!((built.bodies[0].1.as_ref().unwrap().volume - exact).abs() < 0.01 * exact);
        assert!(worker.poll().is_none(), "the older result was replaced, not queued");
        assert_eq!(wake_count.load(Ordering::SeqCst), 1, "one wake per finished job");
        assert_eq!(*log.lock().unwrap(), ["batch", "Sphere { radius: 1.0 }", "batch", "Sphere { radius: 4.0 }"], "jobs 2 and 3 were never built");
    }

    #[test]
    fn submitting_bodies_discards_an_unpolled_result() {
        let (go, gate) = mpsc::channel();
        let (woke, wakes) = mpsc::channel();
        let worker = Worker::new(Box::new(Gated {
            log: Default::default(), go: gate, inner: MeshEngine::mesh_only(),
        }), Box::new(move || woke.send(()).unwrap())).unwrap();
        worker.submit(Job { revision: 1, bodies: vec![] });
        wakes.recv_timeout(WAIT).unwrap();
        worker.submit_first(Job { revision: 2, bodies: vec![(2, cuboid(1., 2., 3.))] });
        assert!(worker.poll().is_none(), "a prior reply survived the new submission");
        go.send(()).unwrap();
        wakes.recv_timeout(WAIT).unwrap();
        assert_eq!(worker.poll().unwrap().revision, 2);
    }

    #[test]
    fn dropping_the_worker_stops_its_thread() {
        // Only the worker holds the sending end. Joining it releases the wake callback,
        // whether it has delivered a result or has been idle its entire life.
        for submitted in [false, true] {
            let (woke, wakes) = mpsc::channel();
            let worker = Worker::new(Box::new(MeshEngine::mesh_only()), Box::new(move || woke.send(()).unwrap())).unwrap();
            if submitted {
                worker.submit(Job { revision: 1, bodies: vec![(1, cuboid(1., 1., 1.))] });
                wakes.recv_timeout(WAIT).unwrap();
            }
            drop(worker);
            assert_eq!(wakes.try_recv(), Err(mpsc::TryRecvError::Disconnected));
        }

        // A worker in the middle of a job, with another queued: it finishes the body it is on and stops.
        let log = Arc::new(Mutex::new(Vec::new()));
        let (go, gate) = mpsc::channel();
        let worker = Worker::new(Box::new(Gated { log: log.clone(), go: gate, inner: MeshEngine::new() }), Box::new(|| {})).unwrap();
        worker.submit(Job { revision: 1, bodies: vec![(1, cuboid(1.0, 1.0, 1.0)), (2, cuboid(2.0, 2.0, 2.0))] });
        until("the first body is being built", || log.lock().unwrap().len() == 2);
        worker.submit(Job { revision: 2, bodies: vec![(1, cuboid(3.0, 3.0, 3.0))] });
        let shared = worker.shared.clone();
        let dropper = std::thread::spawn(move || drop(worker));
        until("the worker is told to stop", || shared.state().stop);
        go.send(()).unwrap();
        // With the gate gone, a worker that wrongly went on would not wait at it: it would show in the log.
        drop(go);
        dropper.join().unwrap();
        assert_eq!(*log.lock().unwrap(), ["batch", "Box { size: [1.0, 1.0, 1.0] }"], "nothing more is built once the worker is dropped");
    }
}

#[cfg(test)]
#[test]
fn an_engine_thread_that_cannot_start_reports_a_failure_without_panicking() {
    let result = Worker::start(
        Box::new(crate::MeshEngine::new()), Box::new(|| {}),
        |_| Err(std::io::Error::other("test thread limit")),
    );
    assert_eq!(result.err().unwrap().to_string(), "test thread limit");
}

#[cfg(test)]
#[test]
fn a_panicking_command_wakes_the_caller_with_a_failure() {
    use std::sync::mpsc;
    use std::time::Duration;

    let (wake, ready) = mpsc::channel();
    let worker = Worker::new(Box::new(crate::MeshEngine::mesh_only()), Box::new(move || {
        let _ = wake.send(());
    })).unwrap();
    worker.submit_task(|_, _| panic!("test: command panicked"));
    assert_eq!(ready.recv_timeout(Duration::from_secs(2)), Ok(()),
        "a dead command worker left the window waiting for the job");
    assert_eq!(worker.failure(), Some(solid_worker::Exit::Panicked));
    assert!(worker.poll().is_none());
}
