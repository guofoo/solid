//! Where an exact build spends its CPU: counts and thread CPU time by stage, kept only while
//! a host asks for them (`SOLID_ENGINE_TRACE`). Stages nest: an outer stage's time includes
//! its inner stages'. A count is a count of calls; `items` is what the stage worked over
//! (faces integrated, tools fused).

use makepad_hal::clock::{process_cpu_ns, thread_cpu_ns};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

static ON: AtomicBool = AtomicBool::new(false);
static TOTALS: Mutex<BTreeMap<&'static str, Tally>> = Mutex::new(BTreeMap::new());

/// One stage's totals.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub calls: u64,
    pub cpu_ns: u64,
    pub items: u64,
}

/// Starts or stops the accounting. Off, a stage costs one relaxed load.
pub fn enable(on: bool) {
    ON.store(on, Ordering::Relaxed);
}

pub fn enabled() -> bool {
    ON.load(Ordering::Relaxed)
}

/// A stage that is being timed: its CPU time on this thread is added when it is dropped.
pub struct Stage {
    name: &'static str,
    start: u64,
    items: u64,
}

impl Stage {
    /// What the stage works over (faces, tools): added to its `items`.
    pub fn items(&mut self, n: usize) {
        self.items += n as u64;
    }
}

/// Times the stage `name` until the returned guard drops; `None` when accounting is off.
pub fn stage(name: &'static str) -> Option<Stage> {
    enabled().then(|| Stage { name, start: thread_cpu_ns(), items: 0 })
}

impl Drop for Stage {
    fn drop(&mut self) {
        let spent = thread_cpu_ns().saturating_sub(self.start);
        let mut totals = TOTALS.lock().unwrap_or_else(|p| p.into_inner());
        let tally = totals.entry(self.name).or_default();
        tally.calls += 1;
        tally.cpu_ns += spent;
        tally.items += self.items;
    }
}

/// Adds `n` items to `stage` without timing it.
pub fn count(name: &'static str, n: usize) {
    if enabled() {
        let mut totals = TOTALS.lock().unwrap_or_else(|p| p.into_inner());
        let tally = totals.entry(name).or_default();
        tally.calls += 1;
        tally.items += n as u64;
    }
}

/// This thread's CPU time (ns), for a host that times its own stages.
pub fn thread_cpu() -> u64 {
    thread_cpu_ns()
}

/// The CPU time (ns) of every thread of this process.
pub fn process_cpu() -> u64 {
    process_cpu_ns()
}

/// Every stage's totals since the last take, which clears them.
pub fn take() -> BTreeMap<&'static str, Tally> {
    std::mem::take(&mut *TOTALS.lock().unwrap_or_else(|p| p.into_inner()))
}

/// The totals as lines for a log, one stage a line.
pub fn report(totals: &BTreeMap<&'static str, Tally>) -> String {
    totals.iter().map(|(name, t)| format!(
        "  {name}: calls={} cpu_ms={:.1} items={}\n", t.calls, t.cpu_ns as f64 / 1e6, t.items,
    )).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_stage_counts_its_calls_items_and_cpu_only_while_enabled() {
        let _ = take();
        drop(stage("test.off"));
        enable(true);
        {
            let mut s = stage("test.on").unwrap();
            s.items(3);
            let begin = thread_cpu_ns();
            while thread_cpu_ns() - begin < 2_000_000 { std::hint::spin_loop(); }
        }
        count("test.count", 2);
        enable(false);
        let totals = take();
        assert!(!totals.contains_key("test.off"));
        let on = totals["test.on"];
        assert_eq!((on.calls, on.items), (1, 3));
        assert!(on.cpu_ns >= 2_000_000);
        assert_eq!(totals["test.count"].items, 2);
        assert!(!take().contains_key("test.on"), "a take clears the totals");
    }
}
