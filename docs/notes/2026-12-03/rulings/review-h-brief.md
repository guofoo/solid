# Review H: command first, the sketch habits and the seam (v0.33 to v0.33.2), read and run by someone who did not write them

You are reviewing three releases of "Solid", a SolidWorks-class 3D CAD application in Rust
on the Makepad framework. Read /Users/edwardtan/git/solid-new/AGENTS.md first, the top four
entries of CHANGELOG.md (v0.33.2, v0.33.1, v0.33, v0.32.2), and decisions N-078, N-080,
N-086, N-087, N-088 and N-089 in docs/DECISIONS.md.

## What it is

Between the tags `v0.32.2` and `v0.33.2` (commit `54451ebb`, which passed its release
check: 33 of 33 demo scripts, 1,831 tests) four pieces of work were merged: 5,673 lines
added over 122 files (`git diff v0.32.2..54451ebb -- app crates tools demos`). Three were
written by one kind of engineer and one by another; you wrote none of it.

- **v0.33 "Command first"** (decision N-087; merges `c1633fed`, `d0aea4b6`): press the
  command, then pick, for the sketch commands (Trim, Sketch Fillet, Convert, Offset,
  Horizontal, Vertical, Coincident, Tangent, Sketch Mirror, Row, Ring) and the feature
  commands (Fillet, Chamfer, Mirror, Extrude Cut, patterns, Rib, Shell, Hole, Revolve's
  axis list); a command applies as soon as it has what it needs; a Linear Pattern has a
  second direction (file version 34). New: `app/src/commands/picking.rs`,
  `app/src/sketch_ui/picking.rs`, large changes in `app/src/patterns.rs`.
- **v0.33.1, sketch habits** (merge `197654d7`): a typed outline gets Horizontal and
  Vertical relations and is not over-defined; a Sketch Ring or Row copies free-standing
  points (a bolt circle in one Hole) and stays editable; a dimension's label does not take
  the click meant for what is under it; the wheel zooms at the pointer; Horizontal and
  Vertical between two points; a typed size becomes dimensions (file version 35).
  `crates/model/src/document/sketch/copies/editable.rs`, `crates/engine/src/sketch/solver.rs`.
- **v0.33.2, the seam** (decision N-089; merge `afdb9cd6`): the window asks the engine and
  the document what a pick is, what may be a mirror's plane or a pattern's direction, and
  what a command built, in types of their own; it no longer indexes a mesh's tables or
  reads a name's text. "Nothing a person can see changed." New:
  `crates/engine/src/mesh_pick.rs`, `crates/engine/src/rotation.rs` (`app/src/rotate.rs`
  is gone), `crates/model/src/document/surface_picks.rs`, a guard test
  `app/src/tests/seam.rs`.
- **v0.33.2, what the README's reader found** (merge `da969bf1`): a Hole with features
  after it is repeated where it stands (`Document::repeats_in_place`,
  `app/src/patterns/attached.rs`); an approximate body's volume, area and mass come from
  one body and all say "about" (`app/src/mass_properties.rs`); the status answers the last
  action. Its engineer checked the repeat **by unit tests only, not on the window**.

The engineers' reports are in /Users/edwardtan/git/solid-new/docs/notes/2026-12-02/reports/
and docs/notes/2026-12-03/reports/ (`habits2-*`, `sketch3-report.md`, `seam-report.md`,
`seam-list.md`, `tourfix-handback.md`).

Every demo script passes and every test passes. That is exactly the state in which seven
earlier reviews found seventy faults. A designer used this build for an hour last night
(docs/notes/2026-12-03/by-hand-6-on-v0.33.1.md): **its eight findings are known and being
repaired; do not report them again** (Sketch on Face on a face without a lasting name; an
edge on such a face lost at a resize; Up to Next refused from one side of a hub; a wrong
count of degrees of freedom and a redundant relation or dimension accepted; Sketch Mirror
refusing points; no diameter dimension; a status that says "failed" while checking, "Blind
depth" on a Mid Plane cut; a command-first Fillet's panel showing another feature's
fields, duplicate row names, Plane acting at once). What the designer did **not** try is
where you start.

Form your own view from the code, not from its comments, tests or reports. **Break it by
running it**: a review that only reads is half a review, and I will ask what you ran.
Probes I want run at least (add your own), each as a throw-away test or on the hidden
window:

- **Command first, the second thing before the first is done.** For each command-first
  command: press it with nothing selected, then press another command before picking;
  press it, pick one of two things, press Escape; press it, pick, and pick again at once;
  press it with a selection of the wrong kind left over; press it, pick, Undo, Redo. Is
  anything ever applied to the earlier selection, applied twice, or left half made (a row
  in the tree, a relation in the sketch) after Escape? One Undo undoes one command.
  The ones nobody has tried on the window: **Sketch Fillet, Convert and Offset command
  first; Linear Pattern, Circular Pattern, Rib and Shell command first; a Dimension
  between two support edges.**
- **A Linear Pattern's second direction** (file version 34): counts 1 x N, N x 1, 2 x 2
  and 5 x 4, each volume against a hand figure; the second direction parallel to the
  first, and opposite to it; a spacing of 0 and a negative one; copies that leave the
  part; the edge that gives the second direction removed by a later edit, or resized;
  Roll Back, Undo and Redo; a Mirror and a pattern of that pattern; save, open, save: the
  same bytes; a file of version 33 opened and saved.
- **A ring or a row of points, edited** (file version 35; decision N-080 names each hole
  by its point): a ring of 6 points with one Hole at them; change the count 6 to 8 to 6,
  to 2, to 1 and to a hundred; delete the seed point; delete one copy; a Chamfer on the
  rim of hole 5, then the count from 6 to 4: what happens to the chamfer, and is it said?
  A dimension to a copied point. Undo through each. Every volume against a hand figure.
  A file of version 34 opened and saved.
- **A typed outline.** Typed chains with a segment that is neither horizontal nor
  vertical; one that closes on itself exactly and one that misses by 0.001; a typed chain
  continued from an existing line; each typed length then changed by its dimension; a
  typed size for a slot, a rectangle and a circle. Is the sketch ever over-defined, or
  said to be fully fixed when a drag still moves it?
- **Clicks and the wheel.** A click on a dimension's label where a point, a line and
  another label are under it: which is taken, and is it the same at two zooms? The wheel
  at the pointer far from the origin, at very large and very small zoom, and while a tool
  is active: does the point under the pointer stay under it?
- **The seam: nothing a person can see changed.** This was a refactor of how the window
  understands a pick. Compare `v0.32.2` with `54451ebb` where it matters: build the old
  tag in a second folder of your scratch area if you need a reference
  (`git worktree add` is not yours to run: use `git archive v0.32.2 | tar -x -C <scratch>/old`
  and build there, offline). For a set of parts (a box, `samples/` files, the designer's
  parts in docs/notes/2026-12-03/by-hand-6/): click the same points in both builds, with
  a body hidden, with a body moved and turned by its handles, on a body of triangles, on
  a mirrored copy, with Section on: the status names the same thing and the same commands
  are offered. A Mirror's plane, a pattern's direction and a Revolve's axis: the same
  things accepted and refused (the seam's engineer noticed **a cylinder's rim accepted as
  a Linear Pattern's direction and then failing**: find it and say where it is accepted).
  **Rotation**: `crates/engine/src/rotation.rs` replaced `app/src/rotate.rs`; the engineer
  noticed that at 90 degrees about one axis a drag and the placement fields read
  differently. Turn a part by its handles and by its fields through 90, 180, 270 and
  small steps about each axis and in combination; save and open; is the part ever drawn
  in one place and built, exported or measured in another? Compare the STEP export's
  volume and centre of mass with the window's.
- **The guard test.** `app/src/tests/seam.rs` is meant to fail when the window reaches
  behind the interface. Show that it does: in your worktree add one line to an `app/src`
  file that indexes a mesh's face table, or matches on a name's text, run the test, and
  remove the line. If it passes with the line in, that is a finding. Do the same for
  `tests::clocks` with a literal deadline of seconds.
- **A Hole repeated with features after it, on the window.** A plate with a Hole and then
  a Fillet and a Chamfer: Linear Pattern, Circular Pattern and Mirror of the Hole, each
  volume against a hand figure; the same with a counterbore, with a Hole at sketch points,
  with a Hole from a plane (Up to Next); a pattern of that pattern; Roll Back to before
  the Fillet and forward; delete the Fillet; suppress the Hole; Undo and Redo; save and
  open. Where does the repeat's row stand in the tree, and is that where it is built?
- **"about".** For a part that is approximate (a Loft, a bent Rib, `samples/handle-and-funnel.solid`)
  and one that becomes approximate by an edit and exact again by Undo: volume, area, mass
  and centre of mass each say "about" exactly when the body is approximate, in the status,
  in Measure, in the panel and in what an export says; none of the four is ever taken
  from another body than the others.
- **File versions.** There is a fixture or a sample of nearly every version: open files of
  versions 30 to 35 and older ones, save each under a new name from the command line or
  with Save on a document that has a path, open again: the same tree, the same volumes.

## Where things are

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/reviewB , detached at `54451ebb`.
  Work only there.
- Your scratch folder, the only other place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/reviewH
- The platform is Makepad at ../mp/makepad (read-only; never edit it).
- Three engineers are building in other worktrees and the machine is busy: a build or a
  test may be slow. A test waits for a fact (decision N-078); do not shorten a wait and do
  not report slowness under load as a fault.

## Rules that are not negotiable

- This is a read-only review of the product code. Change no file under `crates/*/src`,
  `app/src`, `vendor`, `demos`, `tools` or `docs`, and commit nothing. You may add
  throw-away test files to prove a finding (keep a copy of each under `probes/` in your
  scratch folder, say where it is, and remove it from the worktree before you finish, so
  that `git status` is clean).
- Builds are offline: `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`,
  `cargo test --release --offline ...`. No network, no installs, no new crates.
- To prove a finding on the real app, start it only with its window hidden and private
  folders: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<scratch>/data SOLID_LOCK_DIR=<scratch>/locks ./target/release/solid --remote <file>`
  (it prints `[makepad-remote] pid=N`), drive it as the demo scripts do, and stop it with
  `./target/release/solid-remote N quit`. Confirm with pgrep that it has gone. Never use
  kill or pkill. Never press Open, Import STEP, Save As or an Export button on a window, and
  never Save a document that has no path: each raises a native panel on the owner's screen.
- The main checkout and every other folder under /Users/edwardtan/git/solid-new/.worktrees/
  belong to others: never write there.
- Say how long you worked only from the clock (`date` at the start and at the end).

- Change nothing under `vendor/` and do not review it: a change there is reviewed by the
  architect (decision N-085), and there is none in this range.

## What I want back

Write the review to `review-h.md` in your scratch folder as you go (if the write is
refused, put the whole review in your final message instead), with:
1. **A verdict in its first line: the batch stands as it is; it stands after these repairs
   (list them); or a release should be withdrawn, and why.**
2. Findings, most severe first. For each: file and line, what is wrong, and a concrete
   scenario (what the user does, what happens instead of what should). Mark each CONFIRMED
   (you showed it with a test or on the window, or can show it from the code beyond doubt)
   or SUSPECTED (say what would confirm it). Severity: data loss or corruption, crash or
   hang, wrong geometry or wrong numbers shown, wrong behaviour, cosmetic.
3. For every probe above, its result in one line; a probe that passed is a result, and a
   probe you did not run is said to be not run, with the reason.
4. At most eight tests that should stay in the repository.

It is fine to say "I found nothing wrong in X". Do not pad the list, and do not report style.
Timebox: about two hours by the clock. Order: the Hole repeated on the window, the second
direction, the ring of points edited, command first, rotation, the guard test, the rest.

Your final message is a digest in at most 400 words: the verdict, how many findings by
severity, each confirmed finding in one line with its file, the suspected ones in one line
each, which probes passed and which were not run, the two clock times, and the path of
`review-h.md`.
