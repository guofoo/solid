# Review M: one hour on the merged whole of v0.34.1, before its tag

You are reviewing one night's repairs to "Solid", a SolidWorks-class 3D CAD application in
Rust on the Makepad framework, as they stand together on `main`, before the version is
tagged. You wrote none of it. Read /Users/edwardtan/git/solid-new/AGENTS.md first (the
rules of the project), then decisions N-099 to N-103 at the end of docs/DECISIONS.md, then
the top entry of CHANGELOG.md (`v0.34.1: repairs only`) and, under the entry for v0.34
below it, the paragraph "Found after the tag".

## Why this matters

The tag of the version before this one was given ninety minutes before a review found
three ways to lose work in it. The owner then ruled that a repair is reviewed before it
merges, and the architect that no tag is given before a review of what is in it. Each of
the sixteen repairs now on `main` was read and run on its own branch by a reviewer who
did not write it; nineteen of those reviews are in docs/notes/2026-12-03/
(`review-k-repairs-before-merge.md`, `review-l-*.md`), and thirteen sent work back. What
nobody has read is the whole: sixteen branches by nine engineers, merged over eight
hours, several of them meeting in the same files (the window's history and status, the
Delete paths, the picking of a tool, how a name of a face is read). **You are the review
of the whole. Your verdict decides whether the tag is given**: it is held only for loss
of work or a wrong part or number; anything else you find is listed as known. You are
the same kind of engineer as the authors, so work from the method of the reviewers
before you, not from the authors' claims: replay a known fault, put a fault back and see
the tests fail, and go one step to the side of what a test covers; prove a finding by
running it. Their habit of listing every probe they did not run is yours too.

## What you have

- A git worktree of your own, detached at `main`:
  /Users/edwardtan/git/solid-new/.worktrees/v018 . Everything is committed there. Work only
  in it and in your scratch folder. The machine was restarted today: build first
  (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`).
- Your scratch folder, called OUT_DIR below: /private/tmp/claude-501/s/283008210176/scratchpad/reviewM
- The reviews before you, with their probes: docs/notes/2026-12-03/review-i3-second-repairs-and-revolve-cut.md
  (the review whose verdict was "withdraw v0.34", probes in `review-i3-probes/`),
  `review-k-repairs-before-merge.md` (probes in `review-k-probes/`), `review-l-*.md` (probes
  in `review-l-probes/`). The designer's session that the repairs answer:
  docs/notes/2026-12-03/by-hand-8-on-v0.34.md , with its parts in `by-hand-8/parts/`.
- The engineers' hand-backs and the architect's rulings: docs/notes/2026-12-03/reports/ and
  `rulings/by-hand-8-assignments.md`.
- Demo scripts under `demos/` show how the hidden window is driven (`demos/lib/` has the
  helpers).
- One branch is not on `main` and is not yours: `hole3` (a pattern's copies), in work.

## What I want run, in this order (one hour by the clock; use it)

**1. The faults that held the last tag, on the merged tree, on the hidden window** (not in
the test harness: on the window, by the saved file). Each from a clean document:
- Press Plane, Shift-click the first of two faces, press Escape; press Delete. And with
  Cancel Plane. (The box must stay.)
- Press Revolve, then Revolve Cut, click an unused sketch, leave the list of axes by
  Escape, by another command, by Undo; press Delete. (The sketch must stay.)
- Select a sketch, press Use Pick, click a face, press Plane. (No Plane on that face.)
- Delete a Loft, and a Sweep: what the status says went.
- Open another file from the recent list while a tool waits for a pick; press Delete in
  the new document. (Nothing of it goes.)
- "Delete ... only" on a boss's Union of the designer's plate
  (`by-hand-8/parts/plate-built.solid`): the part keeps a body, the view shows it, the
  rows fail with a reason that says where to press, and the repair it names works.
- Revolve Cut on the designer's sheave (`sheave-built.solid`): takes its part, asks for
  its axis, 57,009.435 mm3; the rim to 100: "2 pieces".
- The designer's clamp (`clamp-built.solid`): each step's volume; Edges on its Chamfer
  after the bore goes 20 to 24: two edges, none lost; its STEP file written from the
  command line and read back.

**2. Where the repairs meet.** These pairs touch the same code and were each reviewed
alone:
- *A tool's visit and Edges*: Edges is a visit that `end_visit` ends, and Edges refuses
  clicks while the body is not the exact current one. Enter Edges, change the part
  upstream by Undo while it is open, click, Finish; leave Edges by each exit while it is
  "checking"; then Delete. Saved bytes.
- *A tool's visit and a typed value*: type into a field, open a tool, cancel it: is the
  typed value still there and committed by Return? A draft dropped by a control that
  changes its meaning, then Undo: what is restored?
- *Delete and the names of faces*: the fallback that lets a name find a whole face again
  when a Fillet is deleted, with Edges on another Fillet of the same part open; with a
  Hole on a round face whose end the Fillet shaped.
- *Delete and Revolve Cut's commit* (`adopt_staged` in the two Delete paths, with the
  notes about names): delete a Revolve Cut whose sketch has the sketch's own axis as its
  axis, Undo, edit the sketch at once; delete an Intersect whose operand comes back under
  a name that is taken.
- *The count of waiting rows and Delete only*: after "Delete ... only" leaves rows failed,
  does the status count what the tree shows?
- *The Right plane's turn and everything drawn on Right*: a part sketched on Right with a
  Hole, a pattern, a Mirror and a Revolve Cut: volumes against hand figures, STEP out and
  in.
- *The sketch's ties and the notice*: a point clicked on a projected edge of the part
  that the part then moves: is the notice silent about the projection, the point still
  tied?

**3. The tables, on the merged tree.** Run, and say counts and times: the visit table
(`app/src/visit/tests.rs`), the typed-value table (`app/src/refresh/tests/meanings.rs`),
Delete's table (`crates/model/tests/delete_table.rs`, about eight minutes), the Edges
tables (`app/src/edge_edit/tests.rs`), the ties' table, the plane table
(`crates/engine/tests/plane_frames.rs`), the facets' tables
(`crates/engine/tests/facet_table.rs`). Then put back three faults of your choosing from
three different classes, each by a small change you revert (a visit that does not end on
Escape; Delete moving a body that stays; "lost" said on a preview), and say which tables
fail.

**4. Ten minutes on anything that looks wrong to you.**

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

OUT_DIR/review-m.md, written as you go. **Its first line says whether the tag can be
given: "Clean" if you confirmed no loss of work and no wrong part or number, or what
holds it.** Then: part 1 in a line per case (held, or what happened); new findings worst
first, each with file and line, a scenario an engineer can repeat, CONFIRMED or SUSPECTED,
and its severity (loss of work, wrong geometry or numbers, wrong behaviour, cosmetic);
part 2 in a line per pair; part 3's counts, times and which tables failed with each fault
put back; every probe you did not run.

Your final message is a digest of at most 300 words: the first line as above, the
findings in a line each, the pairs in a line each, the tables, the two clock times read
with `date` at the start and the end, and the full path of your report. Timebox: one
hour by the clock.
