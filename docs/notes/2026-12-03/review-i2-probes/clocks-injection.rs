
pub(crate) fn clock_a(rx: &std::sync::mpsc::Receiver<()>) -> bool { let end = std::time::Instant::now() + std::time::Duration::from_secs(15); rx.recv_timeout(end - std::time::Instant::now()).is_ok() }
pub(crate) fn clock_b(rx: &std::sync::mpsc::Receiver<()>) -> bool {
    let limit = std::time::Duration::from_secs(15);
    rx.recv_timeout(limit).is_ok()
}
pub(crate) fn clock_c(rx: &std::sync::mpsc::Receiver<()>) -> bool { rx.recv_timeout(std::time::Duration::new(15, 0)).is_ok() }
pub(crate) fn clock_d(rx: &std::sync::mpsc::Receiver<()>) -> bool { rx.recv_timeout(std::time::Duration::from_secs_f32(1.5)).is_ok() }
pub(crate) fn clock_e(start: std::time::Instant) -> bool { start.elapsed().as_secs() > 15 }
pub(crate) fn clock_f(rx: &std::sync::mpsc::Receiver<()>) -> bool { rx.recv_timeout(std::time::Duration::from_secs(SECONDS)).is_ok() }
const SECONDS: u64 = 15;

fn gap1(rx: &Receiver<()>) { rx.recv_timeout( // NEW1
    Duration::from_millis(35)).unwrap(); }
fn gap2() { std::thread::sleep(Duration::from_millis(50)); } // NEW2
fn gap3(s: Instant) -> bool { s.elapsed() > Duration::from_secs(2) } // NEW3
fn gap4(rx: &Receiver<()>) { rx.recv_timeout(Duration::from_secs(1 + 1)).unwrap(); } // NEW4
fn gap5(s: Instant)->bool { 3 < s.elapsed().as_secs() } // NEW5
