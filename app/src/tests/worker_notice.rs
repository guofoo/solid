//! The windowless harness has no UI event loop. Keep one mailbox per test
//! thread, shared by its windows, including workers started before a wait.
use std::{fmt, sync::mpsc, time::Instant};

#[cfg(feature = "testtime")]
type Notice = solid_engine::testtime::Notice;
#[cfg(not(feature = "testtime"))]
type Notice = ();

thread_local! {
    static MAILBOX: (mpsc::Sender<Notice>, mpsc::Receiver<Notice>) = mpsc::channel();
}

/// Capture on the window's thread. A notice arriving between the poll and
/// recv_timeout stays queued. A stale notice just causes another poll.
pub(crate) fn notifier() -> impl Fn() + Send + Sync + 'static {
    let send = MAILBOX.with(|(send, _)| send.clone());
    move || {
        #[cfg(feature = "testtime")]
        let notice = solid_engine::testtime::notice();
        #[cfg(not(feature = "testtime"))]
        let notice = ();
        let _ = send.send(notice);
    }
}

pub(crate) fn wake_ui() -> impl Fn() + Send + Sync + 'static {
    let notify = notifier();
    move || {
        notify();
        super::SignalToUI::set_ui_signal();
    }
}

/// The caller always rechecks the original condition and owns its deadline.
pub(crate) fn wait(end: Instant, what: fmt::Arguments<'_>) {
    MAILBOX.with(|(_, receive)| {
        #[cfg(feature = "testtime")]
        let from = solid_engine::testtime::stamp();
        let _notice = receive
            .recv_timeout(end.saturating_duration_since(Instant::now()))
            .unwrap_or_else(|_| panic!("timed out waiting for {what}"));
        #[cfg(feature = "testtime")]
        solid_engine::testtime::received(from, _notice);
    });
}
