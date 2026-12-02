//! A thread's exit becomes a terminal result and wakes the owner of its work.

use std::{
    fmt, io,
    panic::{catch_unwind, AssertUnwindSafe},
    sync::mpsc::{self, Receiver},
    thread::Builder,
};

/// An unexpected exit, before the worker could complete all its work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exit {
    Stopped,
    Panicked,
}

impl fmt::Display for Exit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Stopped => "worker stopped",
            Self::Panicked => "worker panicked",
        })
    }
}

fn run<T>(work: impl FnOnce() -> T) -> Result<T, Exit> {
    catch_unwind(AssertUnwindSafe(work)).map_err(|_| Exit::Panicked)
}

/// Supervise a persistent loop. The owner settles outstanding work and wakes its caller
/// in the exit callback. A caller that asked its worker to shut down can ignore the exit.
pub fn supervise(work: impl FnOnce(), exited: impl FnOnce(Exit)) {
    exited(run(work).err().unwrap_or(Exit::Stopped));
}

pub type Reply<T> = Receiver<Result<T, Exit>>;

/// A one-shot worker replies and wakes on success, refusal or panic alike.
pub fn spawn_reply<T: Send + 'static>(
    thread: Builder,
    work: impl FnOnce() -> T + Send + 'static,
    wake: impl FnOnce() + Send + 'static,
) -> io::Result<Reply<T>> {
    let (send, receive) = mpsc::channel();
    thread.spawn(move || {
        let _ = send.send(run(work));
        wake();
    })?;
    Ok(receive)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_one_shot_panic_publishes_the_failure_before_waking() {
        let (wake, awoke) = mpsc::channel();
        let reply = spawn_reply::<()>(
            Builder::new(),
            || panic!("test job panic"),
            move || wake.send(()).unwrap(),
        )
        .unwrap();
        awoke.recv_timeout(crate::GATE_WAIT).unwrap();
        assert_eq!(reply.try_recv().unwrap(), Err(Exit::Panicked));
    }

    #[test]
    fn a_return_without_an_answer_is_also_a_terminal_exit() {
        supervise(|| {}, |exit| assert_eq!(exit, Exit::Stopped));
    }
}

#[cfg(test)]
const GATE_WAIT: std::time::Duration = std::time::Duration::from_secs(include!("../../../tools/gate/hang-seconds"));
