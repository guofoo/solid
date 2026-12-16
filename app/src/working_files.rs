//! One ordered queue per window. A late snapshot can never recreate a retired
//! document, and Recent from two windows merges under its own on-disk lock.
use super::*;
use crate::recovery::{Offer, Record};
use std::{
    path::Path,
    sync::mpsc::{channel, Receiver, Sender},
    thread::JoinHandle,
};

enum Work {
    Snapshot(
        u64,
        solid_model::FileSnapshot,
        Option<PathBuf>,
        Option<solid_model::FileVersion>,
        Option<PathBuf>,
        Option<(ItemId, Drawing)>,
    ),
    Suspend(u64),
    Switch(Option<Record>),
    Rebase,
    Scan(u64, Option<PathBuf>),
    Discard(Offer),
    CheckOffer(Offer),
    RecentList,
    Remember(PathBuf),
    Forget(PathBuf),
    /// Remove the working files that writers which have ended left behind.
    Sweep,
}
enum Reply {
    /// A snapshot (true) or a suspension (false) is on disk, or why not; and whether a copy
    /// that would be offered after an unclean end stands on disk after it.
    Written(u64, Result<bool, String>, bool),
    Offers(u64, Vec<Offer>),
    Discarded(Offer, Result<(), String>),
    Unavailable(Offer),
    Recent(Vec<recent::Entry>, bool),
    RecentFailed(String),
    Error(String),
}

pub(super) struct Files {
    send: Sender<Work>,
    // Recent's own queue. Its thread is never waited for at shutdown.
    recent_send: Sender<Work>,
    recent_worker: JoinHandle<()>,
    /// Ends Recent's writes at shutdown without leaving its working file (N-088).
    closing: std::sync::Arc<recent::Closing>,
    /// The scan at startup, and whether its offers were answered and the working files
    /// left by an unclean end were removed.
    startup_scan: Option<u64>,
    swept: bool,
    receive: Receiver<Reply>,
    worker: JoinHandle<()>,
    timer: Timer,
    scan: u64,
    ticket: u64,
    discarding: bool,
    startup: bool,
    busy: Option<u64>,
    observed: Option<(u64, Option<Draft>)>,
    has_copy: bool,
    /// A copy of this document that would be offered after an unclean end is on disk, as the
    /// worker last said.
    kept: bool,
    /// The recovery copy asked for at a held Quit or close, and what became of it.
    held: Option<HeldCopy>,
    warned: bool,
    warning: Option<String>,
    offers: Vec<Offer>,
    recent: Vec<recent::Entry>,
    showing_recent: bool,
    // If Open Recovered found another owner of the document, Open Anyway
    // must resume this exact recovery, not read the original instead.
    pub pending_recovery: Option<Offer>,
}

type Draft = (ItemId, solid_engine::P2, Vec<solid_engine::Segment>);

/// The recovery copy asked for when a Quit or a close is held by a Save (N-078; review F,
/// finding 1). Nothing the window says claims the copy is kept unless its write was confirmed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum HeldCopy {
    /// Its write was asked for and has not answered.
    Pending(u64),
    /// Confirmed on disk.
    Written,
    /// It could not be written, for this reason.
    Failed(String),
    /// There is nothing to write: no change since the last Save.
    NotNeeded,
}

/// Why there is no recovery copy when the window keeps none.
const NO_RECOVERY: &str = "Solid is not keeping recovery copies in this window";

fn run(root: PathBuf, jobs: Receiver<Work>, answers: Sender<Reply>) {
    let mut active = None;
    let mut rebase = false;
    let reply = |value| {
        let _ = answers.send(value);
        SignalToUI::set_ui_signal();
    };
    for job in jobs {
        let result = match job {
            Work::Snapshot(revision, snapshot, path, baseline, link_target, draft) => {
                let mut doc = snapshot.into_document();
                if let Some((id, mut drawing)) = draft {
                    // Already on the working-files worker, off the window thread.
                    #[cfg(test)]
                    sketch_tools::closework::on_worker();
                    drawing.finish_chain(&mut doc, id);
                }
                let mut next = None;
                let target = if rebase { &mut next } else { &mut active };
                let result =
                    Record::snapshot(target, &root, path.as_deref(), baseline.as_ref(), link_target.as_deref(), doc);
                if rebase && result.is_ok() {
                    rebase = false;
                    if let Some(old) = std::mem::replace(&mut active, next) {
                        if let Err(e) = old.remove() {
                            reply(Reply::Error(e.to_string()));
                        }
                    }
                } else if let Some(incomplete) = next {
                    let _ = incomplete.remove();
                }
                let kept = active.as_ref().is_some_and(Record::holds_copy);
                reply(Reply::Written(revision, result.map(|()| true), kept));
                continue;
            }
            Work::Suspend(revision) => {
                let result = active.as_ref().map_or(Ok(()), Record::suspend);
                let kept = active.as_ref().is_some_and(Record::holds_copy);
                reply(Reply::Written(
                    revision,
                    result.map(|()| false).map_err(|e| e.to_string()),
                    kept,
                ));
                continue;
            }
            // Save As (or a save of an older revision) changes the origin. Retain
            // the last good snapshot until its replacement is durable.
            Work::Rebase => {
                rebase = true;
                Ok(())
            }
            Work::Switch(record) => {
                rebase = false;
                std::mem::replace(&mut active, record).map_or(Ok(()), Record::remove)
            }
            Work::Scan(epoch, path) => recovery::offers(&root, path.as_deref()).map(|scan| {
                reply(Reply::Offers(epoch, scan.offers));
                if let Some(e) = scan.unreadable {
                    reply(Reply::Error(e));
                }
            }),
            Work::CheckOffer(offer) => {
                // Validate the displayed entry only. Multiple windows can discover
                // the same orphan before one of them chooses to open or discard it.
                if !offer.available() {
                    reply(Reply::Unavailable(offer));
                }
                Ok(())
            }
            Work::Discard(offer) => {
                let result = offer
                    .claim()
                    .and_then(Record::remove)
                    .map_err(|e| e.to_string());
                reply(Reply::Discarded(offer, result));
                Ok(())
            }
            Work::Sweep => sweep(&root).map(|_| ()),
            Work::RecentList | Work::Remember(_) | Work::Forget(_) => unreachable!("Recent has its own thread"),
        };
        if let Err(e) = result {
            reply(Reply::Error(e.to_string()));
        }
    }
}

/// The process that wrote a working file `.solid.<pid>.<n>.saving`, from its name.
fn working_file_writer(name: &std::ffi::OsStr) -> Option<u32> {
    let name = name.to_str()?.strip_prefix(".solid.")?.strip_suffix(".saving")?;
    let (pid, attempt) = name.split_once('.')?;
    attempt.parse::<u64>().ok()?;
    pid.parse().ok()
}

/// Whether a process with this id is running. Where that cannot be told, it is taken to be.
fn writer_alive(pid: u32) -> bool {
    #[cfg(unix)]
    {
        unsafe extern "C" { fn kill(pid: i32, signal: i32) -> i32; }
        let Ok(id) = i32::try_from(pid) else { return true };
        // Signal 0 checks that the process exists and sends nothing. Only "no such
        // process" says it has ended; a process of another user is alive.
        if unsafe { kill(id, 0) } == 0 { return true; }
        std::io::Error::last_os_error().raw_os_error() != Some(3)
    }
    #[cfg(not(unix))]
    {
        let _ = pid;
        true
    }
}

/// Remove the working files in the data folder and its recovery records whose writer has
/// ended (N-088, finding N13): decided on that fact, never on a file's age, and never for
/// a writer that lives, this one included. Returns how many went.
fn sweep(root: &Path) -> std::io::Result<usize> {
    let mut dirs = vec![root.to_owned()];
    match std::fs::read_dir(root.join("recovery")) {
        Ok(entries) => {
            for entry in entries {
                let entry = entry?;
                if entry.file_type()?.is_dir() { dirs.push(entry.path()); }
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    let mut removed = 0;
    for dir in dirs {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
        };
        for entry in entries {
            let entry = entry?;
            let Some(pid) = working_file_writer(&entry.file_name()) else { continue };
            if pid == std::process::id() || writer_alive(pid) || !entry.file_type()?.is_file() { continue; }
            match std::fs::remove_file(entry.path()) {
                Ok(()) => removed += 1,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e),
            }
        }
    }
    Ok(removed)
}

/// The Recent list is a convenience. Its updates run on their own thread, so a list
/// that another live copy of Solid keeps locked never delays a recovery copy or Quit.
fn run_recent(root: PathBuf, jobs: Receiver<Work>, answers: Sender<Reply>, closing: std::sync::Arc<recent::Closing>) {
    let mut recent_warned = false;
    let reply = |value| {
        let _ = answers.send(value);
        SignalToUI::set_ui_signal();
    };
    for job in jobs {
        let result = match job {
            other @ (Work::RecentList | Work::Remember(_) | Work::Forget(_)) => {
                let change = match &other {
                    Work::RecentList => recent::Change::List,
                    Work::Remember(path) => recent::Change::Remember(path),
                    Work::Forget(path) => recent::Change::Remove(path),
                    _ => unreachable!(),
                };
                // An update waits for its turn at the list (N-078). Only a list that
                // cannot be written at all (no permission, no space) loses a Remember;
                // the Open or Save itself succeeded, so say so once, until the list
                // works again. An explicit Recent request reports its own failure.
                match recent::update_until(&root, change, &closing) {
                    Ok(entries) => {
                        if matches!(other, Work::Remember(_)) {
                            recent_warned = false;
                        }
                        reply(Reply::Recent(entries, matches!(other, Work::Forget(_))));
                        Ok(())
                    }
                    Err(e) => match &other {
                        Work::Remember(path) => {
                            if !std::mem::replace(&mut recent_warned, true) {
                                let name = path.file_name().unwrap_or(path.as_os_str()).to_string_lossy();
                                reply(Reply::RecentFailed(format!("Could not add {name} to Recent. {e}")));
                            }
                            Ok(())
                        }
                        _ => Err(e),
                    },
                }
            }
            _ => unreachable!("only Recent work reaches the Recent thread"),
        };
        if let Err(e) = result {
            reply(Reply::Error(e.to_string()));
        }
    }
}

impl Files {
    fn start(root: PathBuf, timer: Timer) -> std::io::Result<Self> {
        let (send, jobs) = channel();
        let (recent_send, recent_jobs) = channel();
        let (answers, receive) = channel();
        let recent_answers = answers.clone();
        let recent_root = root.clone();
        let closing = std::sync::Arc::new(recent::Closing::default());
        let recent_closing = closing.clone();
        let recent_worker = std::thread::Builder::new()
            .name("solid-recent".into())
            .spawn(move || run_recent(recent_root, recent_jobs, recent_answers, recent_closing))?;
        let worker = std::thread::Builder::new()
            .name("solid-recovery".into())
            .spawn(move || run(root, jobs, answers))?;
        Ok(Self {
            send,
            recent_send,
            closing,
            startup_scan: None,
            swept: true,
            recent_worker,
            receive,
            worker,
            timer,
            scan: 0,
            ticket: 0,
            discarding: false,
            startup: true,
            busy: None,
            observed: None,
            has_copy: false,
            kept: false,
            held: None,
            warned: false,
            warning: None,
            offers: vec![],
            recent: vec![],
            showing_recent: false,
            pending_recovery: None,
        })
    }

    fn queue(&self, op: Work) {
        let _ = match op {
            Work::RecentList | Work::Remember(_) | Work::Forget(_) => self.recent_send.send(op),
            op => self.send.send(op),
        };
    }

    fn switch(&mut self, adopted: Option<Record>) {
        self.has_copy = adopted.is_some();
        self.kept = adopted.is_some();
        self.queue(Work::Switch(adopted));
        self.busy = None;
        self.observed = None;
    }

    fn snapshot(&mut self, state: &State) {
        if self.busy.is_some() {
            return;
        }
        let key = Self::key(state);
        if self.observed.as_ref() == Some(&key) {
            return;
        }
        self.ticket += 1;
        if key.1.is_some() || state.doc.is_modified() {
            let drawing = key
                .1
                .as_ref()
                .and(state.editor.as_ref())
                .map(|e| (e.id, e.drawing.clone()));
            self.queue(Work::Snapshot(
                self.ticket,
                state.doc.file_snapshot(),
                state.path.clone(),
                state.disk_version.clone(),
                state.initial_link_target.clone(),
                drawing,
            ));
            self.busy = Some(self.ticket);
            self.has_copy = true;
        } else if self.has_copy {
            self.queue(Work::Suspend(self.ticket));
            self.busy = Some(self.ticket);
        }
        self.observed = Some(key);
    }

    fn key(state: &State) -> (u64, Option<Draft>) {
        let draft = state.editor.as_ref().and_then(|e| {
            let (start, segments) = e.drawing.recoverable_path()?;
            Some((e.id, start, segments.to_vec()))
        });
        (state.doc.revision(), draft)
    }

    /// Ask for a recovery copy of the document as it is now, at a held Quit or close, and
    /// follow that one write: a write of this state already under way is followed instead.
    fn request(&mut self, state: &State) {
        let under_way = self.busy.is_some() && self.observed == Some(Self::key(state));
        if !under_way {
            self.busy = None;
            self.observed = None;
            self.snapshot(state);
        }
        self.held = Some(match self.busy {
            Some(ticket) => HeldCopy::Pending(ticket),
            None => HeldCopy::NotNeeded,
        });
    }

    fn scan(&mut self, opened: Option<&Path>) {
        self.scan += 1;
        self.offers.clear();
        if self.startup {
            self.startup_scan = Some(self.scan);
        }
        if self.startup || opened.is_some() {
            self.queue(Work::Scan(
                self.scan,
                if self.startup {
                    None
                } else {
                    opened.map(Path::to_owned)
                },
            ));
        }
        self.startup = false;
    }

    /// `wait` is false only when the person asked to quit again without waiting.
    fn finish(self, discard: bool, wait: bool) {
        if discard {
            self.queue(Work::Switch(None));
        }
        drop(self.send);
        // A Recent update still waiting for its turn is given up: the list is a
        // convenience, and nothing else can be done for it as the process ends. One that
        // is writing finishes first, so its working file does not stay (N-088).
        drop(self.recent_send);
        self.closing.close();
        // Tests join it before removing their folder; Solid lets it go.
        #[cfg(test)]
        tests::DETACHED_RECENT.with(|d| d.borrow_mut().push(self.recent_worker));
        #[cfg(not(test))]
        drop(self.recent_worker);
        // Shutdown has already left the event loop. The recovery worker finishes its
        // queue (the last recovery copy, a retirement) and ends; the wait ends on that
        // fact, not on a clock (N-078). A panic ends it too. Without the wait, an
        // unfinished retirement leaves a recoverable copy.
        if wait {
            let _ = self.worker.join();
        } else {
            // Tests join it before removing their folder; Solid lets it go.
            #[cfg(test)]
            tests::DETACHED_RECENT.with(|d| d.borrow_mut().push(self.worker));
        }
    }
}

impl App {
    pub(super) fn start_working_files(&mut self, cx: &mut Cx) {
        // Controller tests that exercise recovery start Files with their own fixture.
        if cfg!(test) { return; }
        let remote = std::env::args_os().any(|s| s == "--remote");
        if remote {
            makepad_widgets::makepad_platform::remote::register_app_command(
                "crash",
                "",
                "end without saving or cleanup",
                |_| "",
                |cx, _, _| {
                    // Return the remote acknowledgement before ending the event loop.
                    CRASH.with(|timer| timer.set(Some(cx.start_timeout(0.05))));
                    vec![r#"{"ending":true}"#.into()]
                },
            );
        }
        let scripted =
            remote || std::env::var_os("MAKEPAD_REMOTE").is_some_and(|v| v == "1");
        if let Some(root) = recovery::data_dir(scripted, std::env::var_os("SOLID_DATA_DIR")) {
            match Files::start(root, cx.start_interval(3.0)) {
                Ok(files) => self.files = Some(files),
                Err(e) => self.status(cx, &format!("Recovery is unavailable. {e}")),
            }
        }
    }

    pub(super) fn working_timer(&mut self, cx: &mut Cx, event: &Event) {
        if !matches!(event, Event::Timer(_)) {
            return;
        }
        if CRASH.with(|t| t.get().is_some_and(|timer| timer.is_event(event).is_some())) {
            std::process::exit(0);
        }
        if self
            .files
            .as_ref()
            .is_some_and(|f| f.timer.is_event(event).is_some() && f.worker.is_finished())
        {
            self.recovery_stopped(cx);
            return;
        }
        if let Some(files) = &mut self.files {
            if files.timer.is_event(event).is_some() {
                files.snapshot(&self.s);
                if self.s.file.is_none() && !files.discarding && files.pending_recovery.is_none() {
                    if let Some(offer) = files.offers.first() {
                        let label = self.ui.label(cx, ids!(recovery_text));
                        let text = offer.label(&files.offers);
                        if label.text() != text {
                            label.set_text(cx, &text);
                        }
                        files.queue(Work::CheckOffer(offer.clone()));
                    }
                }
            }
        }
    }

    /// The recovery worker has ended. Its last answers are taken first; a recovery copy asked
    /// for at a held Quit that it did not answer is a copy that was not written.
    pub(super) fn recovery_stopped(&mut self, cx: &mut Cx) {
        self.file_notifications(cx);
        let files = self.files.take().unwrap();
        let unanswered = matches!(files.held, Some(HeldCopy::Pending(_)));
        cx.stop_timer(files.timer);
        self.ui
            .view(cx, ids!(recovery_offer))
            .set_visible(cx, false);
        self.ui.view(cx, ids!(recent_files)).set_visible(cx, false);
        self.status(
            cx,
            "Recovery stopped. Save your document to keep your changes.",
        );
        if unanswered {
            self.held_copy_answered(cx);
        }
    }

    pub(super) fn saved_working_file(&mut self, path: &Path) {
        if let Some(files) = &mut self.files {
            if self.s.doc.is_modified()
                || self
                    .s
                    .editor
                    .as_ref()
                    .is_some_and(|e| e.drawing.recoverable_path().is_some())
            {
                files.queue(Work::Rebase);
                files.observed = None;
                files.busy = None;
                files.snapshot(&self.s);
            } else {
                files.switch(None);
            }
            files.queue(Work::Remember(path.to_owned()));
        }
    }

    pub(super) fn switched_working_file(&mut self, cx: &mut Cx, path: Option<&Path>, recent: bool) {
        if let Some(files) = &mut self.files {
            files.switch(None);
            if recent {
                if let Some(path) = path {
                    files.queue(Work::Remember(path.to_owned()));
                }
            }
            files.scan(path);
            files.showing_recent = false;
            self.refresh_working_files(cx);
        }
    }

    pub(super) fn failed_working_open(&mut self, cx: &mut Cx, path: &Path) {
        if let Some(files) = &mut self.files {
            // An unreadable original may itself be the reason a recovery is needed.
            if files.pending_recovery.take().is_none() {
                files.scan(Some(path));
                self.refresh_working_files(cx);
            }
        }
    }

    pub(super) fn scan_first_files(&mut self) {
        if let Some(files) = &mut self.files {
            if files.startup {
                files.scan(None);
            }
        }
    }

    /// Ask for the recovery copy at a held Quit or close (see `HeldCopy`).
    pub(super) fn request_held_copy(&mut self) {
        if let Some(files) = &mut self.files {
            files.request(&self.s);
        }
    }

    /// What became of the recovery copy asked for at a held Quit or close.
    pub(crate) fn held_copy(&self) -> HeldCopy {
        match self.files.as_ref().and_then(|f| f.held.clone()) {
            Some(held) => held,
            None if !self.s.is_modified() => HeldCopy::NotNeeded,
            None => HeldCopy::Failed(NO_RECOVERY.into()),
        }
    }

    /// What quitting now, with no new recovery copy, loses.
    pub(crate) fn lost_without_copy(&self) -> &'static str {
        if self.files.as_ref().is_some_and(|f| f.kept) {
            "the changes since the last recovery copy"
        } else if self.s.disk_version.is_some() {
            "the changes since the last Save"
        } else {
            "this document, which has never been saved"
        }
    }

    /// The held copy has answered (or its writer has gone): a close that waits for it ends
    /// once it is written, and stays to say so when it is not.
    fn held_copy_answered(&mut self, cx: &mut Cx) {
        match (self.closing, self.held_copy()) {
            (Closing::AfterCopy(_), HeldCopy::Written | HeldCopy::NotNeeded) => {
                self.closing = Closing::Now;
                cx.quit();
            }
            (Closing::AfterCopy(kind), HeldCopy::Failed(_)) => self.closing = Closing::AfterSave(kind),
            (Closing::AfterSave(_) | Closing::AfterCopy(_), _) => {}
            (Closing::No | Closing::Now, _) => return,
        }
        if self.s.file.is_some() {
            self.show_status(cx, "");
        }
    }

    /// Write the recovery copy of the document as it is now, without waiting for the timer.
    pub(super) fn update_working_copy(&mut self) {
        if let Some(files) = &mut self.files {
            files.busy = None;
            files.snapshot(&self.s);
        }
    }

    pub(super) fn finish_working_files(&mut self, discard: bool, wait: bool) {
        // Without the wait (the person asked again), the copy asked for at the held Quit is
        // the last: a write that would not be waited for is not started.
        if !discard && wait { self.update_working_copy(); }
        if let Some(files) = self.files.take() {
            files.finish(discard, wait);
        }
    }

    pub(super) fn file_notifications(&mut self, cx: &mut Cx) {
        let Some(files) = &mut self.files else { return };
        let mut status = None;
        let mut refresh = false;
        let mut held_answered = false;
        for answer in files.receive.try_iter() {
            match answer {
                Reply::Written(revision, result, kept) if files.busy == Some(revision) => {
                    files.busy = None;
                    files.kept = kept;
                    // The held copy, or a later retry of one that failed (no edit can come
                    // between them while the Save is held).
                    if matches!(files.held, Some(HeldCopy::Pending(t)) if t == revision)
                        || matches!(files.held, Some(HeldCopy::Failed(_)))
                    {
                        files.held = Some(match &result {
                            Ok(true) => HeldCopy::Written,
                            Ok(false) => HeldCopy::NotNeeded,
                            Err(e) => HeldCopy::Failed(e.clone()),
                        });
                        held_answered = true;
                    }
                    if matches!(result, Ok(true)) {
                        files.warned = false;
                    }
                    if let Err(e) = result {
                        files.observed = None; // retry at the next interval
                        if !files.warned {
                            files.warning = Some(format!("Could not write the recovery copy. {e}. You can still save your document."));
                            files.warned = true;
                        }
                    }
                }
                Reply::Unavailable(offer) if files.pending_recovery.as_ref() != Some(&offer) => {
                    files.offers.retain(|o| *o != offer);
                    if matches!(
                        self.s.confirm_discard,
                        Some(Discard::Backup | Discard::Recover)
                    ) {
                        self.s.confirm_discard = None;
                    }
                    refresh = true;
                }
                Reply::Discarded(offer, result) => {
                    files.discarding = false;
                    if matches!(
                        self.s.confirm_discard,
                        Some(Discard::Backup | Discard::Recover)
                    ) {
                        self.s.confirm_discard = None;
                    }
                    if result.is_ok() {
                        files.offers.retain(|o| *o != offer);
                    }
                    status = Some(match result {
                        Ok(()) => "Discarded the recovery copy".into(),
                        Err(e) => format!("Could not discard the recovery copy. {e}"),
                    });
                    refresh = true;
                }
                Reply::Offers(epoch, offers) if epoch == files.scan => {
                    if files.startup_scan == Some(epoch) {
                        files.startup_scan = None;
                        files.swept = false;
                    }
                    if files.offers.first() != offers.first()
                        && matches!(
                            self.s.confirm_discard,
                            Some(Discard::Backup | Discard::Recover)
                        )
                    {
                        self.s.confirm_discard = None;
                    }
                    files.offers = offers;
                    refresh = true;
                }
                Reply::Recent(entries, removed) => {
                    if removed {
                        status = Some("Removed the missing document from Recent".into());
                    }
                    if files.showing_recent {
                        if matches!(self.s.confirm_discard, Some(Discard::Recent(_))) {
                            self.s.confirm_discard = None;
                        }
                        if entries.is_empty() {
                            files.showing_recent = false;
                            if !removed {
                                status = Some("No recent documents".into());
                            }
                        }
                        refresh = true;
                    }
                    files.recent = entries;
                    refresh |= files.showing_recent;
                }
                // Shown like a recovery warning: not over a file operation's own messages.
                Reply::RecentFailed(message) => files.warning = Some(message),
                Reply::Error(e) => {
                    status = Some(format!("Could not access Solid's working files. {e}"))
                }
                _ => {}
            }
        }
        // Once the recovery offered at startup is answered, the working files that a
        // writer which has ended left behind go (N-088, finding N13).
        if files.startup_scan.is_none() && !files.swept && files.offers.is_empty() && !files.discarding {
            files.swept = true;
            files.queue(Work::Sweep);
        }
        if self.s.file.is_none() && self.s.open_elsewhere.is_none() {
            status = files.warning.take().or(status);
        }
        if refresh {
            self.refresh_working_files(cx);
        }
        if let Some(message) = status {
            self.status(cx, &message);
        }
        if held_answered {
            self.held_copy_answered(cx);
        }
    }

    fn refresh_working_files(&self, cx: &mut Cx) {
        let Some(files) = &self.files else { return };
        let offer = files.offers.first().map(|offer| offer.label(&files.offers));
        let recent: Option<Vec<String>> = files
            .showing_recent
            .then(|| files.recent.iter().map(|e| e.label(&files.recent)).collect());
        self.show_working_files(cx, offer.as_deref(), recent.as_deref());
    }

    /// The recovery offer's strip with these words, and the Recent list with these rows when
    /// it is showing (toolwrap1, N-383: the toolbar table draws both at a named content).
    pub(super) fn show_working_files(&self, cx: &mut Cx, offer: Option<&str>, recent: Option<&[String]>) {
        self.ui
            .view(cx, ids!(recovery_offer))
            .set_visible(cx, offer.is_some());
        if let Some(offer) = offer {
            self.ui.label(cx, ids!(recovery_text)).set_text(cx, offer);
        }
        let list = self.ui.view(cx, ids!(recent_files));
        list.set_visible(cx, recent.is_some_and(|r| !r.is_empty()));
        if let Some(recent) = recent {
            let mut list = list.borrow_mut().unwrap();
            list.children.clear();
            for (index, label) in recent.iter().enumerate() {
                let row = cx.with_vm(|vm| {
                    WidgetRef::script_from_value(vm, self.constraint_row.as_object().into())
                });
                row.set_text(cx, label);
                list.children.push((LiveId(index as u64 + 1), row));
            }
            cx.widget_tree_mark_dirty(list.widget_uid());
        }
        self.ui.redraw(cx);
    }

    pub(super) fn recent_hit(&self, cx: &Cx, hit: &dyn Fn(WidgetRef) -> bool) -> Option<Discard> {
        let files = self.files.as_ref().filter(|f| f.showing_recent)?;
        let list = self.ui.view(cx, ids!(recent_files));
        let list = list.borrow()?;
        list.children
            .iter()
            .find(|(_, row)| hit(row.clone()))
            .and_then(|(key, _)| {
                files
                    .recent
                    .get(key.0 as usize - 1)
                    .filter(|e| !e.missing)
                    .map(|_| Discard::Recent(key.0 as usize - 1))
            })
    }

    pub(super) fn working_actions(&mut self, cx: &mut Cx, actions: &Actions) -> bool {
        if self.ui.button(cx, ids!(recent_doc)).clicked(actions) {
            if let Some(file) = &self.s.file {
                self.status(cx, file.operation.message());
                return true;
            }
            if self.s.begin_interaction(Interaction::Command) {
                self.sync_section(cx);
            }
            let Some(files) = &mut self.files else {
                let disabled = std::env::args_os().any(|s| s == "--remote")
                    && std::env::var_os("SOLID_DATA_DIR").is_none_or(|p| p.is_empty());
                self.status(
                    cx,
                    if disabled {
                        "Recent is off for this remote window"
                    } else {
                        "Recent is unavailable"
                    },
                );
                return true;
            };
            files.showing_recent = !files.showing_recent;
            if files.showing_recent {
                files.queue(Work::RecentList);
                self.status(cx, "Recent documents");
            }
            self.refresh_working_files(cx);
            return true;
        }
        for (key, cmd) in [
            (ids!(recover_open), Discard::Recover),
            (ids!(recover_discard), Discard::Backup),
        ] {
            if self.ui.button(cx, key).clicked(actions) {
                self.command(cx, Command::Discard(cmd));
                return true;
            }
        }
        let mut clicked = None;
        self.ui
            .widget(cx, ids!(recent_files))
            .children(&mut |key, row| {
                if row.as_button().clicked(actions) {
                    clicked = Some(key.0 as usize - 1);
                }
            });
        if let Some(index) = clicked {
            if let Some(entry) = self.files.as_ref().and_then(|f| f.recent.get(index)) {
                if entry.missing {
                    let path = entry.path.clone();
                    if self.s.begin_interaction(Interaction::Command) {
                        self.sync_section(cx);
                    }
                    self.files.as_ref().unwrap().queue(Work::Forget(path));
                } else {
                    self.command(cx, Command::Discard(Discard::Recent(index)));
                }
            }
            return true;
        }
        false
    }

    pub(super) fn open_recent(&mut self, cx: &mut Cx, index: usize) {
        let Some(files) = &mut self.files else { return };
        let Some(entry) = files.recent.get(index) else {
            return;
        };
        let path = entry.path.clone();
        files.showing_recent = false;
        self.refresh_working_files(cx);
        self.open_from(cx, path);
    }

    pub(super) fn discard_offer(&mut self, cx: &mut Cx) {
        let Some(files) = &mut self.files else { return };
        if files.discarding {
            return;
        }
        if let Some(offer) = files.offers.first().cloned() {
            files.discarding = true;
            files.queue(Work::Discard(offer));
            self.status(cx, "Discarding the recovery copy ...");
        }
    }

    pub(super) fn open_recovered(&mut self, cx: &mut Cx, approved: Option<PathBuf>) {
        let Some(files) = &mut self.files else { return };
        if files.discarding {
            return;
        }
        let Some(offer) = (if approved.is_some() {
            files.pending_recovery.take()
        } else {
            files.offers.first().cloned()
        }) else {
            return;
        };
        let path = offer
            .original
            .clone()
            .unwrap_or_else(|| PathBuf::from("Untitled"));
        let registry = disk::Registry::current();
        let current = self.s.open_document.clone();
        files.pending_recovery = Some(offer.clone());
        self.start_file(cx, path, FileOperation::Open, move |_| {
            let record = offer
                .claim()
                .map_err(|e| format!("Could not open the recovery copy. {e}"))?;
            let lease = if let Some(target) = offer.original.as_ref().and_then(|p| WriteMode::Replace.destination(p).ok()) {
                let anyway = approved.as_ref() == Some(&target);
                match disk::claim_target(&registry, target.clone(), current, anyway) {
                    Ok(disk::OpenClaim::Elsewhere) => return Ok(FileResult::Elsewhere(Elsewhere::Open(target))),
                    Ok(disk::OpenClaim::Held(lease)) => Some(lease),
                    Err(_) => None,
                }
            } else {
                None
            };
            let (doc, version) = record.read()?;
            Ok(FileResult::Recovered(
                doc,
                version,
                lease,
                record,
                offer.original,
            ))
        });
    }

    pub(super) fn accept_recovery(&mut self, cx: &mut Cx, record: Record, path: Option<PathBuf>) {
        let files = self.files.as_mut().unwrap();
        files.switch(Some(record));
        if let Some(offer) = files.pending_recovery.take() {
            self.s.initial_link_target = offer.link_target.clone();
            files.offers.retain(|o| *o != offer);
        }
        files.observed = Some((self.s.doc.revision(), None));
        files.showing_recent = false;
        self.s.path = path;
        self.s.select_result(Vec::new());
        self.s.added.clear();
        self.s.clear_builds();
        self.ui
            .solid_viewport(cx, ids!(viewport))
            .reset_camera(cx, true, true);
        self.refresh_working_files(cx);
        let mut message = "Opened recovered document with unsaved changes".to_owned();
        // Two rows of one name are said once, as on any open (N-090).
        if let Some(note) = crate::file_commands::repeated_names_note(&self.s.doc) {
            message.push_str(". ");
            message.push_str(&note);
        }
        if self.s.path.is_some() { self.note_missing_lease(&mut message); }
        self.status(cx, &message);
    }
}

#[cfg(test)]
pub(super) mod tests;

thread_local! { static CRASH: std::cell::Cell<Option<Timer>> = const { std::cell::Cell::new(None) }; }
