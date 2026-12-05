# Review R: the branch `holes6` before it merges

You are a reviewer on "Solid", a SolidWorks-class 3D CAD application in Rust on the
Makepad framework. You review one branch that you did not write, read-only, before it
merges: you find faults by reading and by running; you fix nothing and commit nothing.
Its author is an engineer of another kind (a Codex agent); you start without its
context, which is the point.

Read first, in this order: /Users/edwardtan/git/solid-new/AGENTS.md ; decisions N-083
and N-104 in docs/DECISIONS.md ; the review that the branch answers,
/Users/edwardtan/git/solid-new/docs/notes/2026-12-04/review-n-final-tree.md (findings N6,
N2, N9, N3, N1 and N4 in full) ; the brief the engineer was given,
/Users/edwardtan/git/solid-new/docs/notes/2026-12-04/holes6-brief.md (its seven-point
ruling is what the branch is held to) ; its hand-back with the architect's reading,
/Users/edwardtan/git/solid-new/docs/notes/2026-12-05/holes6-handback.md , and the four
logs in `holes6-logs/` beside it (`tolerances.log` and `changed-expectations.diff`
above all).

## Why this matters

A repeated Hole (a Hole under a Linear Pattern, a Circular Pattern or a Mirror) has been
repaired in eight rounds by four engineers. Six reviews by engineers of the authors'
kind passed it; then one review by the other kind found six faults in an hour, three
of them wrong parts that a STEP file carries out of the building: a bore drilled into
higher stock, a counterbore broken through the side of a plate, a pad drilled or not
by how far the part is from the origin. They hold the tag of this version. This branch
is a fresh engineer's answer: one function that places and judges every drill. It is
51 files, 3,316 lines in and 926 out: `crates/engine/src/bindings.rs` (857 lines
changed), `hole_copies.rs` (729), a new closed form for the overlap of parallel bores
(`exact/parallel.rs` and `hole_shape/parallel.rs`, 617 lines), and files that have
nothing in their names to do with Holes (the mesh engine, the measurement's trim, the
display, the model's document). Its author is new to the code, changed the
expectations of six demos, saw 31 of 34 demos pass "at first", and built a table of
3,639 cells that it wrote itself. Every earlier round of this class also passed its
own table.

## What you have

- A git worktree of your own, detached at the branch's head, commit `1307bfba`:
  /Users/edwardtan/git/solid-new/.worktrees/tester . `git diff main...HEAD` is the
  change. Edit nothing there except throw-away tests and scripts, which you remove
  before you finish; the worktree ends clean (`git status --short` prints nothing).
  Build first: `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p
  solid-remote-client`.
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewR . Write
  your report there as `review-r-holes6.md`, as you go; your scripts under `probes/`.
- A binary of `main` before this change, already built, read-only (do not build there):
  /Users/edwardtan/git/solid-new/.worktrees/gate/target/release/solid .
- The first reviewer's scripts and parts:
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-04/review-n-probes/ (`terraces.py`,
  `terrace_ui.py`, `seat.py`, `seat_matrix.py`, `placed_step.py`, `placed_profile.py`,
  `tolerance.py`, `tolerance_ui.py`, `side.py`, `nested.py`, `partial_build.py`,
  `overlap_row.py`, `covered_floor.py`) and `review-n-work/` beside it.
- **One thing is known and has its ruling; confirm it in a line and spend no more on
  it**: three bores 0.000001 mm apart fail or go approximate (the one failing test of
  `hole_copies`). The kernel makes two bores closer than about 3e-5 mm into one; the
  ruling the engineer will get with your findings is that such a copy is not built and
  is said.

## What I want, in this order (about ninety minutes by the clock; use them)

**1. The six findings, replayed by you on the hidden window**, each with a hand figure
you work out yourself, twice, and the words the row, the status and Properties say: N6
(under Linear, Mirror and a half-turn Circular Pattern), N2 (the outside edge, the
slot, Up to Next, a countersink), N9 (X = 201000 and 1000000, steps of 0.0002 and
0.002: the hand-back says the meshes are approximate there, 47924.710 for a hand
47924.615: what does the window WRITE, and does it claim digits it does not have?), N3
(spacings 0.00001, 0.0000011 and 0.000001 on both parts: what is cut, what the row
says, what volume is written), N1 (Count 3 and 4 at spacing 14, Count 3 at 20), N4.

**2. The six faults put back, by your own hand** (in a copy of the branch under your
scratch folder, its own target folder): a sketch-point seed's copy drilled from the
surface under it; the seat test skipped for an axis on the face; the same-plane
tolerance scaled by the largest coordinate; the shortcut's fixed tolerance; the count
of owned drill entries; the untagged solid for a nested recipe. For each, the cells of
the table and the tests that fail.

**3. Is it one function?** Read `HoleRow::place_drill` and everything that calls it.
Then look for a second path: every place in `crates/engine/src` that begins a drill,
decides whether a copy is cut, or counts holes, and does not go through it (the Hole's
own points; a seed on a round face; a Mirror; a repeater whose seed is a repeater; a
row built as the input of a later row; a file with no lasting face name; the display's
preview against the exact build: do the preview and the exact body agree on which
copies are cut?). `tolerances.log` says an older Hole "attaches within 2 mm along the
axis, or up to 10 mm inside contiguous stock": two fixed distances. Build older Holes
at 1.9, 2.1, 9.9 and 10.1 mm, on a 1 mm plate and on a 500 mm block: what is drilled
and what is said?

**4. One step to the side of the table.** Read its lists
(`crates/model/tests/hole_copies.rs`): which kinds of seed, seat, end, repeater and
landing are in them, and which are not? Then build what is not, each against a hand
figure and the count said:
- a tapped Hole; a seed on a round face; a seed at three sketch points of which one is
  off the part; a Circular Pattern of a whole turn (its last copy on the seed: the
  axes are parallel but not the same bits, and `tolerances.log` says "exact equality is
  used to dispatch" to the closed form) and of 37 degrees; a Linear Pattern in two
  directions; a Mirror about a plane through the hole's own axis; a repeater of a
  repeater, three deep;
- spacing equal to the diameter (tangent bores), less than it (a lens between two
  bores), zero, negative; Count 1; Count 60 (and its CPU time);
- a plain copy half off an outside edge; a copy over a pocket deeper than its Blind
  depth; Up to Next with nothing next; Through All on a stepped part; a countersink
  wider than the plate is thick; a counterbore's seat exactly tangent to an edge
  (`tolerances.log`: "a mere tangency leaves the open annulus whole"); a seat over a
  fillet;
- the new closed form itself (`exact/parallel.rs`, `hole_shape/parallel.rs`): parallel
  bores of equal and unequal radii, of unequal depths, a counterbore's step over a
  plain bore, two countersinks: its figure against a closed form of your own and
  against the built body's volume;
- the same part saved, reopened, exported to STEP from the command line and read back:
  the same count and volume?

**5. What else it touched.** For each file outside the Hole's own
(`crates/engine/src/mesh_engine.rs`, `measurement/trim.rs`, `display.rs`, `finish.rs`
(66 lines out), `extrusion_end.rs`, `exact/recipe.rs`, `exact/names.rs`, `names.rs`;
`crates/model/src/document.rs`, `document/history.rs`, `document/patterns.rs`;
`app/src/selection.rs`, `history.rs`, `replies.rs`, `mass_properties.rs`, `combine.rs`):
why was it touched, and what does the change do to a part that has no Hole in it?
`tools/gate/volumes.sh`: every line as the branch records it; and the one line of
`tools/gate/volumes.txt` that the branch changed: which, old and new, and which is
right by hand? A saved file opens and saves as the same bytes?

**6. The expectations that were changed** (`holes6-logs/changed-expectations.diff`, 642
lines): for each demo (v0.11, v0.16, v0.19, v0.20, v0.26, v0.31 and
`demos/lib/v034-cylinder-hole.py`) and each test, the old and the new, and whether the
new is right by the ruling. The brief says every case of the six earlier reviews is
kept: is one dropped or weakened? Then **run `tools/gate/demos.sh` on EVERY demo,
twice** (about twelve minutes each; it is the sanctioned way to run them, against
`./target/release/solid` itself, wrapped in nothing): the hand-back says 31 of 34
passed at first and that demos were then made to wait; a demo that fails in either
run is a finding, with its log.

**7. Run**: the engine's tests; the model's `hole_copies`, `patterns`,
`holes_from_planes`, `review_h_grid` and the tests beside them, with the table's CPU
time (the hand-back says 863 s: say which lists could lose a member without losing a
kind of cell); the app's whole test crate.

## Rules that are not negotiable

- Read-only for the product: change no file under `app/`, `crates/`, `vendor/`,
  `demos/`, `tools/` or `docs/` in the worktree, and commit nothing. Faults are put back
  only in your copy under your scratch folder. `../mp/makepad`, `../mp/relax` and
  `../solid` are read-only. No network requests, no installs, no external crates.
- Offline builds with `CARGO_BUILD_JOBS=6`. The machine is shared with four other
  workers.
- By hand the app is started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<your
  scratch>/data SOLID_LOCK_DIR=<your scratch>/locks <path to>/solid --remote <a COPY of
  the file, in your scratch folder> > app.log 2>&1 &` , always with a file path; it
  prints `[makepad-remote] pid=N`. Drive it with the `solid-remote` beside it:
  `solid-remote N <command>` (`help` lists them; the first reviewer's scripts show how
  a Hole and a pattern are made on the window). Never start it by hand any other way:
  without `MAKEPAD_HIDE_WINDOWS=1` a real window appears on the owner's screen. The demo
  scripts and the tests start it their own way, and that is allowed.
- Stop every app you start with `solid-remote N quit` and confirm with pgrep that it has
  gone. Never use kill or pkill. Other `solid` processes on this machine belong to the
  owner or to other workers: never touch a process you did not start.
- Never press Open, Import STEP, Save As, Export STL or Export STEP in a window, and
  never Save a document with no path. Open copies, never the repository's own files.
- Honest reporting: a probe you did not run is reported as not run, with why.

## What I want back

Your report, written as you go. **Its first line says whether `holes6` can merge:
"Clean" if you confirmed no wrong part, no wrong number or count and no loss of work
(the one known case apart), or what holds it.** Then: findings worst first, each with
file and line, a part an engineer can build again (saved under your scratch folder),
the figure built against the figure by hand, the words said, CONFIRMED or SUSPECTED,
and its severity (wrong geometry, wrong number, wrong behaviour, cosmetic); parts 1 to
7 in the order above; every probe you did not run.

Your final message is a digest of at most 300 words: the first line as above; the
findings in a line each with severity and figures; the six replays, a line; the six
faults put back with the cells failing for each; the count of parts you built in
parts 3 and 4 and how many matched their hand figures; the two runs of the demos
(N of 34 each); the tests; the two clock times read with `date` at the start and the
end; the full path of your report.
