# Review N: the final tree of v0.34.1, before its tag

You are reviewing "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework, at the commit that is about to be tagged v0.34.1. You wrote none of it. This is
a read-only review: you find faults by reading and by running; you fix nothing and commit
nothing. Read /Users/edwardtan/git/solid-new/AGENTS.md first (the rules of the project),
then decisions N-099 to N-106 at the end of docs/DECISIONS.md, then the top entry of
CHANGELOG.md (`v0.34.1: repairs only`) with its known problems, and under the entry for
v0.34 below it the paragraph "Found after the tag".

## Why this matters

v0.34 was tagged ninety minutes before a review found three ways to lose work in it. Since
then nothing new was built: seventeen repairs, each read and run on its own branch by a
reviewer who did not write it, before it merged. Twenty-eight such reviews are in
docs/notes/2026-12-03/ and docs/notes/2026-12-04/ (`review-k-*.md`, `review-l-*.md`,
`review-m-*.md`); fifteen of them sent work back. Yesterday afternoon a review of the
merged whole found one more loss of work, at a place where two reviewed repairs met
(`docs/notes/2026-12-04/review-m-merged-whole.md`, finding M1), so a review of the whole is
now a condition of every tag. Two more repairs have merged since that review; this is the
review of the whole as it now stands. All of those reviewers were of the same kind as the
authors. You are of the other kind, which is why you have this: the last time a reviewer
of your kind read this code it found eighteen faults the others had not. **Your verdict
decides whether the tag is given**: it is held only for loss of work or a wrong part or
number; anything else you confirm is listed as known. Work by the method that has found
the faults so far: replay a known fault, put a fault back and see the tests fail, and go
one exit, one route or one stage to the side of what a test covers; prove a finding by
running it; list every probe you did not run.

## What you have

- A git worktree of your own, detached at `main`:
  /Users/edwardtan/git/solid-new/.worktrees/reviewB . Everything is committed there. Edit
  files only there and in OUT_DIR (tools may write where they normally write). Build
  first: `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`.
- OUT_DIR, your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/codex/reviewN
- The reviews before you, with their probes: docs/notes/2026-12-03/review-i3-second-repairs-and-revolve-cut.md
  (the third pass of a reviewer of your kind, whose verdict was "withdraw v0.34"; probes in
  `review-i3-probes/`); docs/notes/2026-12-04/review-m-merged-whole.md and the other
  `review-m-*.md` beside it (probes in `review-m-probes/`: `four.py` reads from the hidden
  window the four things that must agree: the status, the tree's lit rows, Properties,
  and what Delete removes). The designer's session the repairs answer:
  docs/notes/2026-12-03/by-hand-8-on-v0.34.md , with its parts in `by-hand-8/parts/`.
- The engineers' hand-backs and the architect's rulings: docs/notes/2026-12-03/reports/ ,
  docs/notes/2026-12-03/rulings/by-hand-8-assignments.md , docs/notes/2026-12-04/ .
- Demo scripts under `demos/` show how the hidden window is driven (`demos/lib/` has the
  helpers).

## What I want run, in this order (about seventy-five minutes by the clock; use them)

**1. The two repairs merged since the last review of the whole, where they meet each other
and the rest.**
- `visit5` (docs/notes/2026-12-04/visit5-handback.md): what the person selects while a
  tool is open is what is selected; a visit's end puts back the earlier selection only if
  the tree still lights it; a tool's picks are said "Picked: ..."; a table of 1,398 cells
  (`app/src/visit/tests.rs`) compares the screen with a model of Delete at every step.
- `hole3` (docs/notes/2026-12-03/reports/hole3-handback.md; decision N-104): a repeater
  builds every copy that has something to remove, says how many of how many cut and why
  the others did not, and fails only when it made nothing; Hole pressed first works while
  rolled back.
- They meet in `app/src/combine.rs`, `commands.rs`, `commands/picking.rs` and `refresh.rs`,
  merged by git with no conflict and read together by nobody. Probe the meeting, on the
  hidden window, by saved files: Hole pressed first (rolled back and not), a face
  picked, then a row pressed in the tree, then Delete; Hole pressed first, a refused
  face, Escape, Delete; a Linear Pattern or a Circular Pattern or a Mirror opened command
  first, its seed picked from the tree and from the view, left by each exit (Escape,
  another command, a row pressed, a click on empty space, Undo), then Delete; a pattern
  whose row reads "(3 of 4 cut)": select it, press Delete (what the bar names and what
  goes); Edges opened on a Fillet whose input is a pattern of Holes with a copy left out.
  And a typed value: type a pattern's count while its build answers and the row's caption
  changes to "(N of M cut)": is the typed count kept and committed by Return
  (docs/notes/2026-12-03/reports/draft2-handback.md: a typed draft is dropped only when a
  control it depends on changes what it means)?

**2. The losses of work that have held a tag, on this tree, on the hidden window, by the
saved file.** One line each, held or what happened: Plane, Shift-click the first of two
faces, Escape (and Cancel Plane), Delete; Revolve and Revolve Cut, an unused sketch
clicked, the axis list left by Escape, by another command, by Undo, then Delete; Use
Pick on a sketch, a face clicked, then Plane; Use Pick waiting, a click on empty space,
then Delete; Edges open on one Fillet, another row pressed in the tree (and another
part's heading, with Shift+Delete), then Delete; a recent file opened while a tool waits,
then Delete in the new document; Delete of a Loft and of a Sweep (what the status says
went); "Delete ... only" on the designer's plate (`by-hand-8/parts/plate-built.solid`):
the part keeps a body and the repair the reason names works; a size typed while the part
rebuilds, Return, Save, reopen (what the file holds).

**3. The class each table holds, one step past the table.** For three of these of your
choosing, read the table, find what it does not walk, and walk it on the window or in a
throw-away test: a tool's visit (`app/src/visit/tests.rs`: the review before you says it
compares with a model of Delete and does not press Delete, and does not check states
whose status reads "Picked: ..."); Delete (`crates/model/tests/delete_table.rs`, 186
cells; 133 cells are named as not built); a repeater's copies
(`crates/model/tests/hole_copies.rs` and beside it); Edges (`app/src/edge_edit/tests.rs`);
a typed value (`app/src/refresh/tests/meanings.rs`); the digits written for a body
(`crates/engine/tests/facet_table.rs`, `plane_frames.rs`; the app's
`the_volume_the_window_writes_is_true_to_its_last_digit`).

**4. Three new parts, as a designer would build them**, with volumes worked by hand first
(state the closed form; check it twice): a flanged bushing sketched on the Right plane
with an O-ring groove by Revolve Cut and a bolt circle one of whose copies lands in a
notch; a block with two bores that cross and a row of holes one of which is over a
pocket; a lever of two bosses joined by a web, mirrored features, a Fillet whose edges
are changed afterwards. Every written volume against your figure; every count a row
states against the holes you can count; STEP out and in from the command line.

**5. Ten minutes on anything that looks wrong to you.**

## Rules that are not negotiable

- Read-only for the product code: change no file under `app/`, `crates/`, `vendor/`,
  `demos/`, `tools/` or `docs/`, and commit nothing. Throw-away tests are allowed: keep a
  copy of each under OUT_DIR/probes and remove it from the worktree before you finish;
  the worktree ends clean (`git status --short` prints nothing).
- Edit files only in your worktree and in OUT_DIR. `../mp/makepad`, `../mp/relax` and
  `../solid` are read-only. No network requests, no installs, no external crates.
- Offline builds with `CARGO_BUILD_JOBS=6` (`cargo build --release --offline -p solid -p
  solid-remote-client`). The machine is shared by five engineers and is busy: run the
  tests of what you are reading, not the whole suite.
- The app only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<OUT_DIR>/data
  SOLID_LOCK_DIR=<OUT_DIR>/locks ./target/release/solid --remote <file.solid> > app.log
  2>&1 &` , always with a file path; it prints `[makepad-remote] pid=N`. Drive it with
  `./target/release/solid-remote N <command>` (`help` lists them). Never start it any
  other way: without `MAKEPAD_HIDE_WINDOWS=1` a real window appears on the owner's screen.
- Stop every app you start with `solid-remote N quit` and confirm with pgrep that it has
  gone. Never use kill or pkill. Another `solid` process on this machine is the owner's
  own (`./target/release/solid samples/...`): never touch it.
- Never press Open, Import STEP, Save As, Export STL or Export STEP in a window, and
  never Save a document with no path: they raise the system's file panel on the owner's
  screen.
- A test waits for a fact (up to the seconds in `tools/gate/hang-seconds`) and takes its
  temporary folder from `TempPlace`.
- Honest reporting: a probe you did not run is reported as not run, with why.

## What I want back

OUT_DIR/review-n.md, written as you go. **Its first line says whether the tag can be
given: "Clean" if you confirmed no loss of work and no wrong part or number, or what
holds it.** Then: new findings worst first, each with file and line, a scenario an
engineer can repeat, CONFIRMED or SUSPECTED, and its severity (loss of work, wrong
geometry or numbers, wrong behaviour, cosmetic); part 1 and part 2 in a line per case;
part 3 per table; part 4 per part with its volumes; every probe you did not run. Keep a
copy of each throw-away test under OUT_DIR/probes and remove it from the worktree; the
worktree ends clean.

Your final message is a digest of at most 350 words: the first line as above, the
findings in a line each with their severity, the two clock times read with `date` at the
start and the end, and the full path of your report.
