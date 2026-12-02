//! Process-wide accounting for the kernel threads. A retired thread still counts as live
//! until it leaves the worker loop, even if its engine has already been replaced.
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::thread::{self, ThreadId};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KernelThreads {
    /// Threads that have started and have yet to leave their worker loop.
    pub live: usize,
    /// The subset of live threads whose caller retired them after a deadline.
    pub retired: usize,
}

#[derive(Copy, Clone, PartialEq)]
enum Status { Active, Retired }

static THREADS: LazyLock<Mutex<HashMap<ThreadId, Status>>> = LazyLock::new(Mutex::default);

fn counts(threads: &HashMap<ThreadId, Status>) -> KernelThreads {
    KernelThreads { live: threads.len(), retired: threads.values().filter(|s| **s == Status::Retired).count() }
}

pub fn kernel_threads() -> KernelThreads {
    counts(&THREADS.lock().unwrap_or_else(|e| e.into_inner()))
}

fn trace(event: &str, threads: &HashMap<ThreadId, Status>) {
    if std::env::var_os("SOLID_ENGINE_TRACE").is_some() {
        let KernelThreads { live, retired } = counts(threads);
        eprintln!("[solid-engine] kernel {event} live={live} retired={retired}");
    }
}

pub(super) fn spawn(run: impl FnOnce() + Send + 'static) -> std::io::Result<ThreadId> {
    // The guard cannot unregister a fast-exiting thread until registration completes.
    let mut threads = THREADS.lock().unwrap_or_else(|e| e.into_inner());
    let handle = thread::Builder::new().name("brep".into()).stack_size(super::stack_size()).spawn(move || {
        let _lifetime = Running;
        run();
    })?;
    let id = handle.thread().id();
    threads.insert(id, Status::Active);
    trace("started", &threads);
    Ok(id)
}

pub(super) fn retire(id: ThreadId) {
    let mut threads = THREADS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(status @ Status::Active) = threads.get_mut(&id) {
        *status = Status::Retired;
        trace("retired", &threads);
    }
}

struct Running;

impl Drop for Running {
    fn drop(&mut self) {
        let mut threads = THREADS.lock().unwrap_or_else(|e| e.into_inner());
        threads.remove(&thread::current().id());
        trace("ended", &threads);
    }
}
