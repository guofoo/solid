//! Opt-in observations for the app's libtest process. Nothing here supplies a build.
//! Use the thread clock for totals. WorkTime below is a second, overlapping view of
//! coordinator + kernel CPU, solely for pricing repeated calls.
use crate::{Mesh, Solid};
use makepad_core_util::sha256::sha256_hex;
use makepad_csg_brep_model::{cost::thread_cpu, work_time::WorkTime};
use std::{
    cell::{Cell, RefCell},
    fs::File,
    io::Write,
    sync::{
        atomic::{AtomicU64, Ordering::Relaxed},
        Arc, Mutex, OnceLock,
    },
};

// Monotonic timestamps share an epoch across the test and its workers.
pub fn stamp() -> u64 {
    static EPOCH: OnceLock<std::time::Instant> = OnceLock::new();
    EPOCH
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_nanos() as u64
}

static FILE: OnceLock<Mutex<File>> = OnceLock::new();
static EVENT: AtomicU64 = AtomicU64::new(1);

type Split = fn() -> Option<(u64, u64)>;
static SPLIT: OnceLock<Split> = OnceLock::new();

pub fn open(path: std::path::PathBuf, split: Split) {
    SPLIT.set(split).unwrap();
    let file = File::create_new(path.join(format!("{}.tsv", std::process::id()))).unwrap();
    FILE.set(Mutex::new(file)).unwrap();
}

fn emit(row: std::fmt::Arguments<'_>) {
    if let Some(file) = FILE.get() {
        let line = format!("{row}\n");
        file.lock().unwrap().write_all(line.as_bytes()).unwrap();
    }
}

#[derive(Clone, Copy)]
pub enum Phase {
    Other,
    Round,
    Gate,
    Wait,
    Mesh,
    Solve,
    Json,
    Window,
    Observe,
}

#[derive(Default)]
struct Counters {
    ns: [u64; 9],
    yields: u64,
    empty: u64,
    idle: u64,
    phase: usize,
    last: u64,
}

impl Counters {
    fn switch(&mut self, next: usize) -> usize {
        let now = thread_cpu();
        self.ns[self.phase] += now.saturating_sub(self.last);
        self.last = now;
        std::mem::replace(&mut self.phase, next)
    }
}

struct Owner {
    test: Arc<str>,
    worker: String,
    start: std::time::Instant,
}

thread_local! {
    static OWNER: OnceLock<Owner> = const { OnceLock::new() };
    static COUNTERS: RefCell<Counters> = RefCell::default();
    static CONTEXT: Cell<Context> = Cell::default();
    static START: Cell<u64> = const { Cell::new(0) };
}

/// Called on the spawning thread and again (in the closure) on its child.
/// The first child of the harness is named for the test. Descendants inherit
/// the full Rust name even where the OS truncates it.
pub fn child(thread: &std::thread::Thread) -> impl FnOnce() {
    let name = thread.name().unwrap_or("-").to_owned();
    let parent = OWNER.with(|slot| slot.get().map(|owner| owner.test.clone()));
    let start = std::time::Instant::now();
    let owner = match parent {
        Some(test) => Owner {
            test,
            worker: name,
            start,
        },
        None => Owner {
            test: name.into(),
            worker: "test".into(),
            start,
        },
    };
    move || {
        // Counters must outlive the owner's TLS destructor.
        COUNTERS.with(|_| ());
        OWNER.with(|slot| {
            let _ = slot.set(owner);
        });
    }
}

impl Drop for Owner {
    fn drop(&mut self) {
        let real = self.start.elapsed().as_nanos();
        let split = SPLIT.get().and_then(|read| read());
        COUNTERS.with_borrow_mut(|c| {
            c.switch(Phase::Other as usize);
            let [other, round, gate, wait, mesh, solve, json, window, observe] = c.ns;
            emit(format_args!("T\t{}\t{}\t{}\t{other}\t{round}\t{gate}\t{wait}\t{mesh}\t{solve}\t{json}\t{window}\t{observe}\t{}\t{}\t{}",
                self.test, self.worker, c.last, c.yields, c.empty, c.idle));
        });
        if let Some((user, system)) = split {
            emit(format_args!(
                "U\t{}\t{}\t{user}\t{system}\t{real}",
                self.test, self.worker
            ));
        }
        if self.worker == "test" && self.test.starts_with("refresh::tests::") {
            emit(format_args!(
                "Q\t{}\t{}\t{:?}",
                self.test,
                makepad_cpu_budget::background_limit(),
                makepad_cpu_budget::report_string()
            ));
        }
    }
}

fn record(row: std::fmt::Arguments<'_>) {
    OWNER.with(|slot| {
        if let Some(owner) = slot.get() {
            emit(format_args!("{}\t{}\t{row}", owner.test, owner.worker));
        }
    });
}

pub struct Span(usize);
pub fn span(phase: Phase) -> Span {
    Span(COUNTERS.with_borrow_mut(|c| {
        // Serialization performed solely for a fingerprint belongs to Observe.
        if c.phase == Phase::Observe as usize {
            c.phase
        } else {
            c.switch(phase as usize)
        }
    }))
}
impl Drop for Span {
    fn drop(&mut self) {
        COUNTERS.with_borrow_mut(|c| c.switch(self.0));
    }
}

pub fn yielded() {
    COUNTERS.with_borrow_mut(|c| c.yields += 1);
}

/// CPU of a nonterminal round iteration in which no take changed the window.
pub fn poll_start() -> u64 {
    thread_cpu()
}
pub fn unchanged(since: u64) {
    COUNTERS.with_borrow_mut(|c| {
        c.empty += 1;
        c.idle += thread_cpu().saturating_sub(since);
    });
}

/// Preserve the raw strings so a digest mismatch can be traced to its first take.
pub fn observation(kind: &str, index: usize, status: &str, rows: &[String]) {
    record(format_args!("O\t{kind}\t{index}\t{status:?}\t{rows:?}"));
}

pub fn delivery(index: usize, kind: &str, id: Option<u64>, name: Option<&str>, last: bool) {
    record(format_args!("R\t{index}\t{kind}\t{id:?}\t{name:?}\t{last}"));
}

/// The sender is the coordinator that just published a reply. Its submission
/// and thread identify the serial work leading to this wake, even if the
/// harness was also waiting on other coordinators.
pub struct Notice {
    at: u64,
    submitted: u64,
    thread: std::thread::ThreadId,
}

pub fn notice() -> Notice {
    let at = stamp();
    let ctx = context();
    let thread = std::thread::current().id();
    record(format_args!(
        "P\t{at}\t{}\t{}\t{}\t{thread:?}",
        ctx.submitted, ctx.source, ctx.body
    ));
    Notice {
        at,
        submitted: ctx.submitted,
        thread,
    }
}

pub fn received(from: u64, notice: Notice) {
    record(format_args!(
        "W\t{from}\t{}\t{}\t{}\t{:?}",
        stamp(),
        notice.at,
        notice.submitted,
        notice.thread
    ));
}

pub fn gate(held: [bool; 3], withheld: &std::collections::HashSet<u64>) {
    record(format_args!("G\t{}\t{held:?}\t{withheld:?}", stamp()));
}

pub fn history_wait(from: u64) {
    record(format_args!("H\t{from}\t{}", stamp()));
}

pub fn count(cells: usize) {
    record(format_args!("C\t{cells}"));
}

pub struct Fixture<'a> {
    name: &'a str,
    cpu: u64,
    idle: u64,
}
pub fn fixture(name: &str) -> Fixture<'_> {
    START.set(EVENT.fetch_add(1, Relaxed));
    Fixture {
        name,
        cpu: thread_cpu(),
        idle: COUNTERS.with_borrow(|c| c.idle),
    }
}
impl Drop for Fixture<'_> {
    fn drop(&mut self) {
        let cpu = thread_cpu().saturating_sub(self.cpu);
        let idle = COUNTERS.with_borrow(|c| c.idle - self.idle);
        record(format_args!(
            "S\t{}\t{cpu}\t{idle}\t{:?}",
            START.replace(0),
            self.name
        ));
    }
}

/// Capture at submission. A display thread lives through many edits.
#[derive(Clone, Copy, Default)]
pub struct Context {
    document: Option<[u8; 32]>,
    rollback: Option<u64>,
    source: &'static str,
    start: u64,
    body: u64,
    submitted: u64,
}

pub struct Restore(Context);
impl Drop for Restore {
    fn drop(&mut self) {
        CONTEXT.set(self.0);
    }
}

pub fn document(
    json: impl FnOnce() -> String,
    rollback: Option<u64>,
    source: &'static str,
) -> Context {
    let _observing = span(Phase::Observe);
    let document = FILE
        .get()
        .map(|_| makepad_core_util::sha256::sha256(json().as_bytes()));
    Context {
        document,
        rollback,
        source,
        start: START.get(),
        body: 0,
        submitted: stamp(),
    }
}

impl Context {
    pub fn enter(mut self, body: u64) -> Restore {
        self.body = body;
        Restore(CONTEXT.replace(self))
    }
}

pub(crate) fn context() -> Context {
    CONTEXT.get()
}

/// Sequence numbers separate builds actually finished before this request
/// from simultaneous requests. A hash here is a measurement, never a cache key.
pub(crate) struct Attempt {
    begin: u64,
    spent: u64,
    from: u64,
}
impl Attempt {
    pub(crate) fn begin(clock: &WorkTime) -> Self {
        Self {
            from: stamp(),
            begin: EVENT.fetch_add(1, Relaxed),
            spent: clock.spent().as_nanos() as u64,
        }
    }

    pub(crate) fn finish(
        self,
        clock: &WorkTime,
        solid: &Solid,
        flags: [bool; 3],
        mesh: Option<&Mesh>,
        result: &str,
        error: Option<&crate::BuildError>,
    ) {
        let to = stamp();
        let cpu = (clock.spent().as_nanos() as u64).saturating_sub(self.spent);
        let end = EVENT.fetch_add(1, Relaxed);
        if FILE.get().is_none() {
            return;
        }
        let _observing = span(Phase::Observe);
        let ctx = context();
        let doc = ctx
            .document
            .map(|bytes| makepad_core_util::sha256::to_hex(&bytes))
            .unwrap_or_else(|| "-".into());
        // Imported solids abbreviate their source in Debug. Include its actual text.
        let mut recipe = format!("{flags:?} {:?} {solid:?}", clock.allowance());
        let extra = RefCell::new(String::new());
        solid.any_node(|s| {
            match s {
                Solid::Imported(body) => extra
                    .borrow_mut()
                    .push_str(&sha256_hex(body.step().as_bytes())),
                Solid::Embedded(step) => extra
                    .borrow_mut()
                    .push_str(&sha256_hex(step.step().as_bytes())),
                _ => {}
            }
            false
        });
        recipe.push_str(&extra.into_inner());
        let input = sha256_hex(recipe.as_bytes());
        let answer = match (mesh, error) {
            (Some(body), _) => body_signature(body),
            (_, Some(e)) => sha256_hex(format!("{e:?}").as_bytes()),
            _ => "-".into(),
        };
        record(format_args!(
            "B\t{}\t{end}\t{cpu}\t{}\t{}\t{doc}\t{:?}\t{}\t{input}\t{result}\t{answer}\t{}\t{to}\t{}\t{:?}",
            self.begin, ctx.start, ctx.source, ctx.rollback, ctx.body, self.from, ctx.submitted, std::thread::current().id()
        ));
    }
}

fn body_signature(mesh: &Mesh) -> String {
    let mut bytes = format!(
        "{:?}",
        (
            mesh.exact,
            mesh.exact_bounds,
            mesh.min,
            mesh.max,
            mesh.centre,
            mesh.volume,
            mesh.area,
            &mesh.face_names,
            &mesh.edge_names,
            &mesh.captured
        )
    )
    .into_bytes();
    for array in [&mesh.positions, &mesh.normals] {
        bytes.extend(array.len().to_le_bytes());
        for v in array.iter().flatten() {
            bytes.extend(v.to_le_bytes());
        }
    }
    for array in [&mesh.indices, &mesh.face_of, &mesh.edge_of] {
        bytes.extend(array.len().to_le_bytes());
        for v in array {
            bytes.extend(v.to_le_bytes());
        }
    }
    for v in mesh.edges.iter().flatten().flatten() {
        bytes.extend(v.to_le_bytes());
    }
    format!(
        "{}\t{}\t{}\t{:?}",
        sha256_hex(&bytes),
        mesh.volume,
        mesh.indices.len() / 3,
        mesh.exact_bounds
    )
}
