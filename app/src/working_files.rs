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
}
enum Reply {
    Written(u64, Result<bool, String>),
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
                reply(Reply::Written(revision, result.map(|()| true)));
                continue;
            }
            Work::Suspend(revision) => {
                let result = active.as_ref().map_or(Ok(()), Record::suspend);
                reply(Reply::Written(
                    revision,
                    result.map(|()| false).map_err(|e| e.to_string()),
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
            Work::RecentList | Work::Remember(_) | Work::Forget(_) => unreachable!("Recent has its own thread"),
        };
        if let Err(e) = result {
            reply(Reply::Error(e.to_string()));
        }
    }
}

/// The Recent list is a convenience. Its updates run on their own thread, so a list
/// that another live copy of Solid keeps locked never delays a recovery copy or Quit.
fn run_recent(root: PathBuf, jobs: Receiver<Work>, answers: Sender<Reply>) {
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
                match recent::update(&root, change) {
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
        let recent_worker = std::thread::Builder::new()
            .name("solid-recent".into())
            .spawn(move || run_recent(recent_root, recent_jobs, recent_answers))?;
        let worker = std::thread::Builder::new()
            .name("solid-recovery".into())
            .spawn(move || run(root, jobs, answers))?;
        Ok(Self {
            send,
            recent_send,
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
        self.queue(Work::Switch(adopted));
        self.busy = None;
        self.observed = None;
    }

    fn snapshot(&mut self, state: &State) {
        if self.busy.is_some() {
            return;
        }
        let revision = state.doc.revision();
        let draft = state.editor.as_ref().and_then(|e| {
            let (start, segments) = e.drawing.recoverable_path()?;
            Some((e.id, start, segments.to_vec()))
        });
        let key = (revision, draft);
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

    fn scan(&mut self, opened: Option<&Path>) {
        self.scan += 1;
        self.offers.clear();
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
        // convenience, and nothing else can be done for it as the process ends.
        drop(self.recent_send);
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
            cx.stop_timer(self.files.take().unwrap().timer);
            self.ui
                .view(cx, ids!(recovery_offer))
                .set_visible(cx, false);
            self.ui.view(cx, ids!(recent_files)).set_visible(cx, false);
            self.status(
                cx,
                "Recovery stopped. Save your document to keep your changes.",
            );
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

    /// Write the recovery copy of the document as it is now, without waiting for the timer.
    pub(super) fn update_working_copy(&mut self) {
        if let Some(files) = &mut self.files {
            files.busy = None;
            files.snapshot(&self.s);
        }
    }

    pub(super) fn finish_working_files(&mut self, discard: bool, wait: bool) {
        if !discard { self.update_working_copy(); }
        if let Some(files) = self.files.take() {
            files.finish(discard, wait);
        }
    }

    pub(super) fn file_notifications(&mut self, cx: &mut Cx) {
        let Some(files) = &mut self.files else { return };
        let mut status = None;
        let mut refresh = false;
        for answer in files.receive.try_iter() {
            match answer {
                Reply::Written(revision, result) if files.busy == Some(revision) => {
                    files.busy = None;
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
        if self.s.file.is_none() && self.s.open_elsewhere.is_none() {
            status = files.warning.take().or(status);
        }
        if refresh {
            self.refresh_working_files(cx);
        }
        if let Some(message) = status {
            self.status(cx, &message);
        }
    }

    fn refresh_working_files(&self, cx: &mut Cx) {
        let Some(files) = &self.files else { return };
        let offer = files.offers.first();
        self.ui
            .view(cx, ids!(recovery_offer))
            .set_visible(cx, offer.is_some());
        if let Some(offer) = offer {
            self.ui
                .label(cx, ids!(recovery_text))
                .set_text(cx, &offer.label(&files.offers));
        }
        let list = self.ui.view(cx, ids!(recent_files));
        list.set_visible(cx, files.showing_recent && !files.recent.is_empty());
        if files.showing_recent {
            let mut list = list.borrow_mut().unwrap();
            list.children.clear();
            for (index, entry) in files.recent.iter().enumerate() {
                let row = cx.with_vm(|vm| {
                    WidgetRef::script_from_value(vm, self.constraint_row.as_object().into())
                });
                row.set_text(cx, &entry.label(&files.recent));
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
        self.s.selection.clear();
        self.s.added.clear();
        self.s.clear_builds();
        self.ui
            .solid_viewport(cx, ids!(viewport))
            .reset_camera(cx, true, true);
        self.refresh_working_files(cx);
        let mut message = "Opened recovered document with unsaved changes".to_owned();
        if self.s.path.is_some() { self.note_missing_lease(&mut message); }
        self.status(cx, &message);
    }
}

#[cfg(test)]
pub(super) mod tests;

thread_local! { static CRASH: std::cell::Cell<Option<Timer>> = const { std::cell::Cell::new(None) }; }
