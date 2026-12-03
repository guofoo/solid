# Review J: the sketch's solver, lasting names and the Hole on a round face (v0.33.4 to v0.33.10 and the first part of v0.34), read and run by someone who did not write them

You are reviewing one night's work on "Solid", a SolidWorks-class 3D CAD application in Rust
on the Makepad framework. Read /Users/edwardtan/git/solid-new/AGENTS.md first, the top
eight entries of CHANGELOG.md, and decisions N-085, N-086, N-088, N-089, N-090, N-091,
N-093 and N-094 in docs/DECISIONS.md.

## What it is

Between the tag `v0.33.3` and commit `fb7b373e` three engineers of another kind than you merged
eight pieces of work, about 5,500 lines. Each was checked by its own engineer, by tests
and by demo scripts; every test passes. A designer used half of it by hand and gave the
product 83 of 100, where 90 passes, and the mark that fell was "it tells the truth". You
wrote none of it. The pieces:

- **v0.33.4** (`sketch4`): the sketch's count of degrees of freedom worked out from the
  rank of what holds it, with one free thing named; a relation or a dimension that adds
  nothing refused; a diameter across a centreline (file version 36); Sketch Mirror of
  points; feature commands pressed in an open sketch. `crates/engine/src/sketch/solver.rs`
  and what is beside it; `app/src/dimensions.rs`.
- **v0.33.5 and v0.33.8** (`names2`, `names3`): a face keeps its lasting name through a
  cut flush with it, a Mirror and a pattern; the pieces of a divided face are told apart
  by a border and a sketch follows when they join again; a sketch on a face that cannot
  be named is "fixed" at the face's place and remembers its part, and a boss or a cut
  from it joins that part (file versions 37 and 40); an older pick stored as a point
  gains a name at the next edit. `crates/engine/src/names.rs`, `exact/names.rs`,
  `bindings.rs`, `app/src/finish/face_sketch.rs`,
  `crates/model/src/document/attachment.rs`.
- **v0.34, first part** (`v034hole`): a Hole straight on a cylinder's face, held by a
  distance from an end and an angle (file version 38), with one change in the geometry
  kernel's facade (`vendor/csg_brep_model/src/engine.rs`, commit `f5d7f02b`: a face stored
  as a surface of extrusion is now reported as a cylinder when the kernel recognises it).
  The architect has read that commit; you may probe what follows from it in the engine,
  and you do not review the kernel itself.
- **v0.33.7** (`sketch5`): a file opened and saved with no edit is the same bytes; a
  stored sketch that meets what holds it to 0.000001 mm is left as stored (decision
  N-094); a dimension from a sketch to a round edge of the part (file version 39).
- **v0.33.10** (`sketch6`): when a dimension changes, the solver first holds what it is
  measured to and the construction geometry, then lets go in steps; a Revolve says when
  an edge on its axis is not tied and when an edit gives it a bore; a sketch on a base
  plane or a reference plane snaps, converts and dimensions to the part's edges; a rim or
  a flat face seen edge on is a straight reference (file version 41).

The engineers' reports are in docs/notes/2026-12-03/reports/ (`sketch4-report.md`,
`names2-report.md`, `names2-fixed-report.md`, `names3-report.md`, `v034hole-report.md`,
`sketch5-report.md`, `sketch5-merge-report.md`, `sketch6-report.md`); the designer's two
reports are `by-hand-6-on-v0.33.1.md` and `by-hand-7-on-v0.33.5.md` beside them, with
their parts in `by-hand-6/` and `by-hand-7/` (good material for probes).

**Known, do not report again**: what the changelog's top eight entries list under "Known
problems"; the findings of review H (docs/notes/2026-12-03/review-h-v0.33-batch.md), which
another engineer is repairing (a command that builds on another command's picks; a Hole
that does not repeat along a picked reference; a round rim as a pattern's direction; the
seam's and the clocks' guard tests); Delete with what is built on it, a Fillet's edges and
Revolve Cut, which are not merged yet.

Form your own view from the code, not from its comments, tests or reports. **Break it by
running it**: a review that only reads is half a review, and I will ask what you ran.
Probes I want run at least (add your own), each as a throw-away test or on the hidden
window:

- **The solver's new order of what is held (v0.33.10).** A differential test: build the
  tag `v0.33.5` in a second folder of your scratch area (`git archive v0.33.5 | tar -x -C
  <scratch>/old`, built offline there) and, for every sketch in the tracked `.solid` files
  that is fully fixed, change each driving dimension by +10 percent and by -10 percent in
  both builds: the same points to 1e-9, or a refusal in both. Any sketch that the old
  build solved and the new one refuses, or the reverse, is a finding. For sketches that
  are not fully fixed: after an edit, does anything move that a person would not expect
  (a centreline, a fixed point, the thing measured to)? How many solves does one typed
  dimension cost now, in CPU time, on a sketch of 500 curves (v0.32.2 measured 2.3 ms on
  the UI thread and the solve on a worker)?
- **The count of degrees of freedom and what is refused as redundant (v0.33.4).** Find a
  relation that is needed and refused, or redundant and accepted: tangent arcs at exactly
  horizontal and vertical touching points; three circles tangent in a ring; equal lengths
  round a square; a symmetric profile about a centreline; a relation added between
  things that Sketch Mirror, Ring or Row already link. Is the thing the status names as
  free really free (drag it)? Does the count agree with what a drag can still do?
- **A stored sketch kept as stored (v0.33.7).** Edit a saved file by hand so that one
  point is 5e-7 mm off its dimension, and another file 2e-6 off: what is said, what is
  built, what the window writes for the volume, what a save holds, and a second open. An
  arc whose stored radius and stored ends disagree by 1e-7; a full circle. Is any digit
  the window writes for a size or a volume then untrue (decision N-088)?
- **Lasting names (v0.33.5, v0.33.8).** Try to get a wrong face under a right name, which
  is worse than no name: two coplanar faces of one maker; a face divided in three whose
  pieces join again in another order; a piece that a later cut removes whole; a Mirror of
  a Mirror; a pattern whose count goes from 4 to 2 with a sketch on copy 3; the seed
  changed so that a copy's face is no longer flat. For each: where does a sketch made on
  it lie after the change, what do the status and the row say, and what does a Hole from
  it do. **An older pick that gains a name**: a stored point where two edges meet, on a
  vertex, on an edge shared by two candidate faces: can it take the wrong name, and is
  the file changed without an edit by the person?
- **A fixed sketch and its part (v0.33.8).** A boss, a cut and a Hole from a "(fixed)"
  sketch on an approximate part and on one piece that cannot be told apart; the Separate
  body tick; the part moved and turned by its handles afterwards (does the boss go with
  it; is the fixed plane where the panel says); Replace Reference to a face of another
  part; a version-37 file opened, saved and opened.
- **A Hole on a round face (v0.34).** Every volume against a closed form you work out
  (a round hole square through a cylinder into a concentric bore): on a cylinder made by
  Revolve, by an Extrude of a circle and of an arc (the facade's change), on a Fillet's
  face; near an end, where half the drill misses; From end larger than the cylinder is
  long, zero and negative; Angle at 0, 90, 359.999 and 720; **Other end**; the part moved
  and turned by its placement and then the cylinder resized: is the hole still where its
  two numbers say; a Circular Pattern of 3, 4 and 6 about the cylinder's own axis; Up to
  Next into a bore with a keyway under the drill; Replace Reference to a cylinder of
  another radius; a version-38 file opened, saved, opened; the STEP export's volume
  (`solid --export-step out.step part.solid`, then `solid out.step` with `--remote`)
  against the window's. And what else changed when extruded arcs became "cylinders" for
  the engine: an obround slot's round end as the first wall of an Up to Next; what the
  status calls such a face; the commands offered on it.
- **A sketch on a plane that refers to the part (v0.33.10).** A reference to an edge that
  a later feature makes, or that is made from this very sketch (a cycle): refused in
  words, or does the build loop, hang or use a stale edge? A reference lost by an edit;
  the same through Roll Back; a rim seen edge on that is tilted by 0.001 degree; two
  parts referred to and one deleted; a version-41 file opened by this build after a
  save, the same bytes (v0.33.7's rule).
- **A dimension to a round edge (v0.33.7)**: Nearest side and Farthest side when the
  point is inside the circle, on it, and at its centre; the edge's radius changed so
  that the nearer side becomes the farther.
- **The Revolve's notices (v0.33.10)**: a notice when no bore appeared, or none when one
  did: a profile that touches its axis at one point only; one that crosses it.
- **File versions 36 to 41**: each is written only when the document needs it; each file
  saves, opens and saves to the same bytes; the tag `v0.33.3`'s build refuses each in
  words.

## Where things are

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/reviewB , detached at `fb7b373e`. Work
  only there.
- Your scratch folder, the only other place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/reviewJ
- The platform is Makepad at ../mp/makepad (read-only; never edit it).
- Other engineers are building in other worktrees and the machine is busy: a build or a
  test may be slow. A test waits for a fact (decision N-078); do not shorten a wait and do
  not report slowness under load as a fault. A throw-away test takes its temporary folder
  from the helper `TempPlace` (a guard test fails otherwise).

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

- Change nothing under `vendor/`.

## What I want back

Write the review to `review-j.md` in your scratch folder as you go (if the write is
refused, put the whole review in your final message instead), with:
1. **A verdict in its first line: the work stands as it is; it stands after these repairs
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
Timebox: about two hours by the clock, and use them: the last reviewer stopped after 37
minutes with eight probes not run. Order: the solver's differential test, lasting names,
the Hole on a round face, a sketch that refers to the part, the stored sketch, the rest.

Your final message is a digest in at most 400 words: the verdict, how many findings by
severity, each confirmed finding in one line with its file, the suspected ones in one line
each, which probes passed and which were not run, the two clock times read with `date`,
and the path of `review-j.md`.
