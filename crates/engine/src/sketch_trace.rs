//! Opt-in wall-clock spans for the hidden-window sketch latency probe.
use std::{sync::OnceLock, time::Instant};

fn clock() -> Option<&'static Instant> {
    static CLOCK: OnceLock<Option<Instant>> = OnceLock::new();
    CLOCK
        .get_or_init(|| std::env::var_os("SOLID_SKETCH_TRACE").map(|_| Instant::now()))
        .as_ref()
}

pub fn enabled() -> bool {
    clock().is_some()
}

// The hidden-window probe can also drive the original numerical path.
pub fn reference() -> bool {
    static FLAG: OnceLock<bool> = OnceLock::new();
    *FLAG.get_or_init(|| std::env::var_os("SOLID_SKETCH_REFERENCE").is_some())
}

pub fn mark(name: &str) {
    if let Some(clock) = clock() {
        eprintln!("[sketch-time] {} {name}", clock.elapsed().as_micros());
    }
}

pub struct Span(&'static str, Option<Instant>);
pub fn span(name: &'static str) -> Span {
    Span(name, clock().map(|_| Instant::now()))
}
impl Drop for Span {
    fn drop(&mut self) {
        if let Some(start) = self.1 {
            eprintln!(
                "[sketch-time] {} {} {}",
                clock().unwrap().elapsed().as_micros(),
                self.0,
                start.elapsed().as_micros()
            );
        }
    }
}
