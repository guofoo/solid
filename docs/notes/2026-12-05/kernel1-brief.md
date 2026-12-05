# kernel1: the kernel's own faults, repaired in the kernel

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the
Makepad framework. This is a repair inside the vendored geometry kernel
(`vendor/csg_brep`, and its facade `vendor/csg_brep_model`), which builds every exact
body, measures it and writes it to STEP. It is the first work in three days that is
allowed to change the kernel, by the owner's wish (decision N-109), and it is reviewed
by the architect in person (decision N-085). You work alone, in a worktree and on a
branch of your own. Read /Users/edwardtan/git/solid-new/AGENTS.md first; then decisions
N-085 and N-109 in docs/DECISIONS.md; then what the three engineers before you found:
/Users/edwardtan/git/solid-new/docs/notes/2026-12-03/reports/digits2-handback.md and
digits3-handback.md , and "Why this matters" in
/Users/edwardtan/git/solid-new/docs/notes/2026-12-04/measure-brief.md .

## Why this matters

For three days faults traced into the kernel were written down "for the owner: not
repaired" and steered round in the engine: a body that would be built by a mirror is
built by a half turn instead; the window writes fewer digits than it could; a second
integral, in the engine, now measures every body because the kernel's own cannot be
trusted. Each steer is right where it stands and is a trap for the next caller, who
does not know which transform not to pass. And a steer in the measure leaves the file
alone: what a designer exports to STEP and sends to a shop is what the kernel built. The
owner has now said: have the kernel itself fixed.

## The known faults (each as its finder left it; verify every one before you trust it)

1. **A face built under a non-identity scale is measured and exported wrong**, even a
   scale that is a rotation, and a mirror (scale -1). A circle of radius 10 extruded
   -10 by a mirror held 3141.5905 mm3 for 3141.5927. An L on the Right plane (applied
   as scale (-1, 1, -1)) less a slot was off by -3.69e-4 mm3, and its STEP file read
   back 4.3e-3 off: the file was wrong. The engine steers round it:
   `crates/engine/src/exact/recipe.rs` (lines 23 to 38, 257 to 265, 343) gives a half
   turn to the kernel as a turn and mirrors the profile instead.
2. **The boundary of a round face cut by a round face is fitted, and off.** A cylinder
   of radius 10 by 40 less a cylinder of radius 2 through it: the kernel's own integral,
   converged to 1e-9, misses the closed form (elliptic integrals K and E) by 2.9e-4 mm3
   with the drill along Z, 2e-7 along X, 7.2e-5 at 45 degrees.
3. **Where a plane cuts a cone, the facade calls the hyperbola a circle** of radius
   3000 to 5800 (a chamfered rim cut by a slit: the measure off by 1.5e-4 to 5.05e-3
   mm3).
4. **The mass integral is of z n_z** (`vendor/csg_brep/src/topology/face/p2.rs:1956`),
   over trim curves the kernel fitted, so its error depends on the direction of a bore.

## Stage 0, first: each fault as a smallest case (about an hour; written down before
any repair)

For each of the four, and for any other you meet on the way:
- the smallest case, as a test in the kernel's own tests that fails today, with a
  closed form worked out and checked twice;
- the cause, to the file and the line;
- **live or latent**: does any route in the engine reach it today (every exact
  recipe: Extrude and its ends, Revolve, Hole, Fillet, Chamfer, Shell, Draft, Rib,
  Sweep, Loft, Mirror, the patterns, the Booleans, a sketch on each base plane and on a
  face)? Name the route, or say none and what steers round it;
- **what a STEP file of that body carries**: export the smallest case from the command
  line (as the demos do) and read the file: the type of each edge's curve and of each
  face's surface, and how far the written curve is from the true one, in mm, measured
  at twenty points. A wrong surface or a curve further from the truth than 1e-6 mm is
  a wrong part in the file;
- what the repair is and what it could break.

## The ruling

- **Repair at the cause, in this order**: first whatever makes a wrong body or wrong
  geometry in a file reachable today; then what the engine steers round (fault 1); then
  the curves (faults 2 and 3: an edge between two exact surfaces is their true
  intersection: a conic where it is one, and a curve fitted to a stated tolerance, known
  to the measure, where it is not); then the integral (fault 4). What does not fit the
  timebox is handed back as its stage-0 entry, not half repaired.
- **Do not remove the engine's steers in this branch.** They stay until your repairs
  are merged, and come out in a branch of their own with the tests that prove they are
  no longer needed. Do not touch `crates/engine/src/exact/measure.rs` or `digits.rs`
  (another engineer's branch, `measure`, in review: the engine's own integral, which
  stays as the check on yours).
- **A body that was exact keeps its numbers.** Every line of `tools/gate/volumes.txt`
  that moves is listed with its old and new value and a closed form or an independent
  integral that says which is nearer the truth. A body that was exact and is now
  approximate, or the other way, is listed and explained. No count of faces or edges
  changes without a reason given.

## How the change comes (decision N-085: the architect reads all of it)

- **Kernel commits touch nothing but `vendor/csg_brep` and `vendor/csg_brep_model`**,
  one fault a commit, each message saying what it changes and why, with its test in the
  kernel's tests in the same commit. Tests in `crates/` and the regenerated
  `tools/gate/volumes.txt` come in commits of their own.
- Before your first change, on your branch as cut: run the kernel's own tests for the
  modules you will touch (`CARGO_BUILD_JOBS=6 cargo test --release --offline -p
  makepad-csg-brep <module>`, and `-p makepad-csg-brep-model` for the facade; say
  which) and `tools/gate/volumes.sh`, and keep
  both outputs in your scratch folder. After your last change: the same again. The
  hand-back gives both, and every difference.
- Keep the diff small enough to be read: no reformatting, no renames, no moves.

## Done means (decision N-103)

- Each repaired fault's smallest case fails with the repair taken out, shown in the
  hand-back.
- A table generated from lists for fault 1: transform (identity; each of the three
  half turns; each of the three mirrors; a quarter turn; a scale of 2; a scale of
  (1, 2, 1)) by kind of face (plane, cylinder, cone, sphere, torus, a fillet's face)
  by what is asked (volume, area, centre, and the STEP file read back by the importer):
  each cell against its closed form. Cells the kernel does not support are refused by
  the kernel with words, never built wrong.
- For faults 2 and 3: the crossed bores of
  `crates/model/tests/measure_table.rs` on the `measure` branch (read it there:
  `git show measure:crates/model/tests/measure_table.rs`; do not merge that branch)
  as kernel tests of the kernel's own integral against the closed forms.

## What you have

- A git worktree of your own: /Users/edwardtan/git/solid-new/.worktrees/<WORKTREE> , on
  a new branch `kernel1` cut from `main`. Commit there. Never edit the shared checkout
  /Users/edwardtan/git/solid-new in place.
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/kernel1
- The kernel's own notes, if it has any, under `vendor/csg_brep/` ; the engine's steers
  in `crates/engine/src/exact/recipe.rs` ; the tests that hold them
  (`crates/engine/tests/turned_extrusions.rs`, `crates/model/tests/mirrored_parts.rs`,
  `bracket_digits.rs`).

## Rules that are not negotiable

- `../mp/makepad`, `../mp/relax` (the platform) and `../solid` (the old project) are
  read-only. No network requests, no installs, no external crates.
- UI code reaches geometry only through `engine`; no kernel type appears in `app` or
  `viewport`. The UI thread never blocks: modeling runs on a worker.
- A saved file opens and saves as the same bytes. No file version changes for this.
- Offline builds with `CARGO_BUILD_JOBS=6`
  (`cargo build --release --offline -p solid -p solid-remote-client`).
- By hand the app is started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a
  folder of yours> SOLID_LOCK_DIR=<a folder of yours> ./target/release/solid --remote
  <a COPY of the file, in your scratch folder> > app.log 2>&1 &` , always with a file
  path; it prints `[makepad-remote] pid=N`. Drive it with `./target/release/solid-remote
  N <command>` (`help` lists them; the demo scripts under `demos/` and `demos/lib/` show
  how rows are pressed, fields typed and edges picked). Never start it by hand any other
  way: without `MAKEPAD_HIDE_WINDOWS=1` a real window appears on the owner's screen. The
  demo scripts and the tests start it their own way (command-line exports and crash
  checks included), and that is allowed: run `tools/gate/demos.sh` against
  `./target/release/solid` itself, wrapped in nothing.
- Stop every app you start with `solid-remote N quit` and confirm with pgrep that it has
  gone. Never use kill or pkill. Other `solid` processes on this machine belong to the
  owner or to other workers: never touch a process you did not start.
- Never press Open, Import STEP, Save As, Export STL or Export STEP in a window, and
  never Save a document with no path.
- A test waits for a fact (up to the seconds in `tools/gate/hang-seconds`), never on the
  clock, and takes its temporary folder from `TempPlace`.
- The machine is shared by five workers. Run the kernel's tests, the engine's and the model's tests, the
  app's whole test crate, and `tools/gate/demos.sh` on EVERY demo once at the end (about
  twelve minutes).
- Changelog: add a piece under the existing heading `## v0.34.1: repairs only` at the
  top of CHANGELOG.md, before its one list of known problems (a bold line naming the
  piece, then bullets saying what a user can now rely on; what is left goes in that one
  list). Every demo or test whose expectation changes is listed in the hand-back with
  its old and new words. Add no other document.
- Before the hand-back: `git merge main`, then build every target
  (`cargo test --release --offline --no-run`).
- Honest reporting: a failure is reported as a failure, a skipped check as skipped.
- Also run `tools/gate/volumes.sh` (about three to six minutes of CPU).

## What to hand back

Your final message, at most 350 words, leading with **"Can this be merged: Yes"** or
**"No"** and why: stage 0 as a table (fault; smallest case with its figures; cause, file
and line; live or latent and by which route; what the STEP file carries; repaired or
not); the kernel commits, one a line; the kernel's tests before and after (counts, and
which modules); the lines of `tools/gate/volumes.txt` that moved, each with the truth;
the cells of the table for fault 1; the tests that fail with each repair taken out;
engine, model and app tests and demos (N of 34); what is left, and what the engine's
steers could now lose. Timebox: about four hours, stage 0 inside the first.
