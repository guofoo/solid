//! CPU used by one recipe on its coordinator and on behalf of it on the kernel worker.
use makepad_hal::clock::thread_cpu_ns;
use std::cell::RefCell;
use std::sync::{Arc, atomic::{AtomicU64, Ordering}};
use std::time::{Duration, Instant};

thread_local! {
    static HOST: RefCell<Option<WorkTime>> = const { RefCell::new(None) };
    static WORKER: RefCell<Option<(Arc<AtomicU64>, u64)>> = const { RefCell::new(None) };
}

// Set only by test harnesses and demo drivers. Read once per process, outside checkpoints.
pub(crate) fn test_hang_limit() -> Option<Duration> {
    static LIMIT: std::sync::OnceLock<Option<Duration>> = std::sync::OnceLock::new();
    *LIMIT.get_or_init(|| std::env::var("SOLID_TEST_HANG_SECONDS").ok()?.parse::<u64>().ok()
        .filter(|seconds| *seconds > 0).map(Duration::from_secs))
}

#[derive(Clone)]
pub struct WorkTime {
    coordinator_only: std::marker::PhantomData<std::rc::Rc<()>>,
    worker_ns: Arc<AtomicU64>,
    host_start: u64,
    start: Instant,
    allowance: Duration,
    wall_limit: Duration,
}

impl WorkTime {
    pub fn new(allowance: Duration) -> Self {
        let wall_limit = test_hang_limit().unwrap_or(allowance * 3);
        Self { coordinator_only: std::marker::PhantomData, worker_ns: Arc::default(), host_start: thread_cpu_ns(), start: Instant::now(), allowance, wall_limit }
    }

    /// Read only on the coordinator thread that started this recipe. The wall
    /// watchdog also bounds a kernel that never reaches a CPU checkpoint.
    pub fn expired(&self) -> bool {
        self.spent() >= self.allowance || self.start.elapsed() >= self.wall_limit
    }

    /// The CPU this recipe has used so far, on its coordinator and on the kernel worker.
    /// Read only on the coordinator thread that started it, as [`Self::expired`].
    pub fn spent(&self) -> Duration {
        Duration::from_nanos(thread_cpu_ns().saturating_sub(self.host_start) + self.worker_ns.load(Ordering::Relaxed))
    }

    pub fn allowance(&self) -> Duration { self.allowance }

    pub fn run<T>(&self, f: impl FnOnce() -> T) -> T {
        struct Restore(Option<WorkTime>);
        impl Drop for Restore { fn drop(&mut self) { HOST.set(self.0.take()); } }
        let _restore = Restore(HOST.replace(Some(self.clone())));
        f()
    }
}

pub(crate) fn account() -> Option<Arc<AtomicU64>> { HOST.with_borrow(|h| h.as_ref().map(|time| time.worker_ns.clone())) }

pub(crate) fn host_expired() -> Option<bool> {
    HOST.with_borrow(|h| h.as_ref().map(WorkTime::expired))
}

pub(crate) fn checkpoint() {
    WORKER.with_borrow_mut(|state| {
        if let Some((total, last)) = state {
            let now = thread_cpu_ns();
            total.fetch_add(now.saturating_sub(*last), Ordering::Relaxed);
            *last = now;
        }
    });
}

pub(crate) fn on_worker<T>(account: Option<Arc<AtomicU64>>, f: impl FnOnce() -> T) -> T {
    struct Finish;
    impl Drop for Finish {
        fn drop(&mut self) { checkpoint(); WORKER.set(None); }
    }
    WORKER.set(account.map(|total| (total, thread_cpu_ns())));
    let _finish = Finish;
    f()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn waiting_for_a_processor_does_not_spend_the_builds_cpu_allowance() {
        let mut budget = WorkTime::new(Duration::from_secs(5));
        budget.wall_limit = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));
        // Move only the wall clock past the CPU allowance; no scheduling margin in the test.
        budget.start -= Duration::from_secs(20);
        assert!(!budget.expired(), "idle time was charged to the recipe");
        budget.wall_limit = budget.allowance * 3;
        assert!(budget.expired(), "the interactive watchdog must still fire");
        budget.wall_limit = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));
        budget.worker_ns.store(5_000_000_000, Ordering::Relaxed);
        assert!(budget.expired(), "gate mode must still charge kernel CPU");
    }
    #[test]
    fn spent_counts_the_coordinator_and_the_kernel_worker() {
        let budget = WorkTime::new(Duration::from_secs(5));
        budget.worker_ns.store(2_000_000_000, Ordering::Relaxed);
        let spent = budget.spent();
        assert!(spent >= Duration::from_secs(2) && spent < Duration::from_secs(5), "{spent:?}");
        assert!(!budget.expired());
        budget.worker_ns.store(5_000_000_000, Ordering::Relaxed);
        assert!(budget.spent() >= Duration::from_secs(5) && budget.expired());
    }
    #[test]
    fn cpu_from_several_kernel_calls_is_charged_to_the_same_recipe() {
        let budget = WorkTime::new(Duration::from_millis(30));
        let start = budget.worker_ns.clone();
        for _ in 0..2 {
            let account = start.clone();
            std::thread::spawn(move || on_worker(Some(account), || {
                let begin = thread_cpu_ns();
                while thread_cpu_ns() - begin < 18_000_000 { std::hint::spin_loop(); }
                checkpoint();
            })).join().unwrap();
        }
        assert!(budget.expired());
    }

}
