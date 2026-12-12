//! The windowless harness has no UI event loop. Keep one mailbox per test
//! thread, shared by its windows, including workers started before a wait.
use std::{fmt, sync::mpsc, time::Instant};

thread_local! {
    static MAILBOX: (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
}

/// Capture on the window's thread. A notice arriving between the poll and
/// recv_timeout stays queued. A stale notice just causes another poll.
pub(crate) fn notifier() -> impl Fn() + Send + Sync + 'static {
    let send = MAILBOX.with(|(send, _)| send.clone());
    move || {
        let _ = send.send(());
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
        receive
            .recv_timeout(end.saturating_duration_since(Instant::now()))
            .unwrap_or_else(|_| panic!("timed out waiting for {what}"));
    });
}
