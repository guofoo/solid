# holes6: one function places a repeated Hole's copy, and one count says what was cut

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the
Makepad framework. This is a repair of what a review found tonight in repeated Holes (a
Hole under a Linear Pattern, a Circular Pattern or a Mirror). You are new to this code,
on purpose. You work alone, in a worktree and on a branch of your own, and a reviewer of
the other kind reads and runs your work before it merges. Read
/Users/edwardtan/git/solid-new/AGENTS.md first; then decisions N-083 and N-104 in
docs/DECISIONS.md; then the review,
/Users/edwardtan/git/solid-new/docs/notes/2026-12-04/review-n-final-tree.md , findings
N6, N2, N9, N3, N1 and N4 in full, and in its section 5 the paragraphs "Offsets of a
Hole over a pocket", "Overlapping rows and tangencies" and "Nested pattern".

## Why this matters

This class has been repaired in seven rounds by three engineers and read by six
reviewers of the authors' own kind, each of whom found the rule applied by a shortcut
one case to the side, and each of whom was answered at that case. Tonight a reviewer of
the other kind found six more, three of them wrong parts that a STEP file carries out of
the building: a bore drilled where the rule says none, a counterbore broken through the
side of a plate, a pad drilled or not according to how far the part is from the origin.
They hold the tag of this version. Read together they are one fault: **a copy is placed
and judged by several paths** (one for a seed picked on a face, one for a seed at the
points of a sketch, one when the axis is on the face and another when it is off it, one
when the row is built for itself and another when it is built as the input of a later
row), and each path has its own tests and its own tolerances. The repair is to have one.

## The ruling (decision N-104 stands; this makes it exact)

1. **One function decides, for one drill of one copy, where it begins and whether it is
   cut**: for every kind of seed (picked on a flat face; at the points of a sketch, one
   point or several; on a round face; an older Hole whose file has no lasting face
   name), every seat (plain, counterbore, countersink, tapped), every end (Blind, Through
   All, Up to Next), every repeater (Linear Pattern, Circular Pattern, Mirror, and a
   repeater whose seed is a repeater), and whether the row is built for itself or as the
   input of a later row. There is no second path.
2. **A copy made by a repeater is the seed's drill moved** (N-104): at the seed's level;
   over a lower face or a pocket it travels through air and drills what is left; begun
   inside higher stock it is left out, with true words. Decision N-083 ("each hole is
   drilled from the surface its point is over") is for the Hole's own points, each of
   which the person put on the sketch; it is not for a repeater's copies of that Hole.
   So in N6 the copy is left out, as the same Hole picked on a face is today.
3. **A seat that is not whole on the copy's face is left out with true words**, whatever
   its end and wherever its axis is; it does not fail the row or take another copy with
   it (Up to Next included: in N2 the whole row is refused and a good copy is lost).
4. **A tolerance compares what it measures.** Whether two faces are the same plane is
   decided by the distance between them along their normal, against a tolerance that
   comes from the size of the numbers that distance was computed from, never from how
   far the part is along another axis (N9). The shortcut "the same cut, so it removes
   nothing" is taken only when the most that copy could remove, by a closed bound from
   its own radius, depth and seat, is under the stated volume tolerance; otherwise it is
   measured (N3: at a spacing of 0.000001 a bore of radius 50 by 1000 removes 0.1 mm3 and
   is waved through). In the hand-back, list every tolerance in
   `crates/engine/src/hole_copies.rs` and in the repeat path of
   `crates/engine/src/bindings.rs` with what it compares and what it scales with.
5. **A row says only what it measured.** "Removes nothing more" is said when the
   measured removal is under the tolerance, not otherwise (N3: 0.110 mm3 said to be
   under 0.0005).
6. **One count, in one unit: holes.** A repeater of a seed with k drills at n positions
   (the seed's own position counted, as the designer's sheave reads "3 of 4 cut") has
   n times k holes; the caption, the status and Properties say how many of them were
   cut, from one function, and name each that was not by its position and, where the
   seed has several, its point: "5 of 6 holes cut: at copy 3, the hole at point 2 lands
   off the part". A seed at one sketch point counts as a seed picked on a face does (N1:
   "1 of 2" beside "2 of 3" for the same part). For a repeater of a repeater, every
   nominal drill of the seed row is moved and judged where it lands, and the count is of
   those.
7. **A row builds the same whether it is shown or is the input of a later row** (N4: an
   older Hole's pattern reads "failed" under a Fillet though it built three holes, and
   Properties then reads "building" for fifteen minutes). A row whose build has ended
   says how it ended.

The digit N3 shows wrong (82146018.5 written for 82146017.4) is the measure's, and
another engineer has it; yours is the shortcut and the words. If a ruling here cannot be
held, say which and why in a hand-back of "No"; do not approximate it silently.

## Done means (decision N-103)

- **One table, generated from the lists that define the class**, replacing or absorbing
  the tables there are (`crates/model/tests/hole_copies.rs` and beside it): kind of seed
  (picked on a face; one sketch point; two sketch points; a file with no lasting face
  name) by seat (plain, counterbore, countersink) by end (Blind, Through All, Up to
  Next) by repeater (Linear, Circular, Mirror) by where the copy lands (on its face;
  over a lower step; over a higher step; over a pocket; its seat over an outside edge;
  its seat over a slot; over a larger hole; over a smaller hole; off the part; on the
  seed), and each of those built for itself and as the input of a Fillet. Each cell is a
  real document, and asserts the built volume against a hand figure and the count the
  row says. Cells that cannot exist are skipped by a rule, not by a list of names. Mind
  its time: the present table takes about four minutes of CPU; say what yours takes.
- **The reviewer's cases, as rows with their figures**: N6 (47796.602, under Linear,
  Mirror and a half-turn Circular Pattern); N2 (17742.389; the slot; the Up to Next row
  at 26142.389; a countersink); N9 (the pad whole at X = 201000 and at 1000000, with a
  step of 0.0002 and of 0.002); N3 (spacing 0.00001, 0.0000011 and 0.000001 on the bore
  of radius 50 by 1000, and the 30 x 200 x 30 part: what is cut and what the row says);
  N1 (Count 3 and Count 4 at spacing 14, Count 3 at spacing 20: the words); N4. The
  reviewer's scripts are in
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-04/review-n-probes/ (`terraces.py`,
  `terrace_ui.py`, `seat.py`, `seat_matrix.py`, `placed_step.py`, `placed_profile.py`,
  `tolerance.py`, `tolerance_ui.py`, `side.py`, `nested.py`, `partial_build.py`,
  `overlap_row.py`, `covered_floor.py`) and its parts and logs in
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-04/review-n-work/ .
- **Each fault put back, one at a time, and the cells that fail**: a sketch-point seed's
  copy on the along-axis path; the seat test skipped for an axis on the face; the
  same-plane tolerance scaled by the largest coordinate; the shortcut's fixed tolerance;
  the count of owned drill entries; the untagged solid for a nested recipe.
- **What held before still holds**: every case of the six earlier reviews (they are rows
  of the present tables: none is dropped), the designer's sheave ("3 of 4 cut",
  53772.33), `tools/gate/volumes.sh` with every line as recorded (or each changed line
  listed with its reason and a hand figure).

## What you have

- A git worktree of your own: /Users/edwardtan/git/solid-new/.worktrees/v017 , on a new
  branch `holes6` cut from `main`. Commit there. Never edit the shared checkout
  /Users/edwardtan/git/solid-new in place.
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/holes6
- Where the review points: `crates/engine/src/bindings.rs` (about lines 676, 1004, 1048,
  1085, 1091, 1183, 1245), `crates/engine/src/hole_copies.rs` (104 to 107, 294),
  `crates/engine/src/names.rs:249`, `crates/engine/src/finish.rs:145`,
  `crates/engine/src/exact/recipe.rs:704`, and in the window `app/src/patterns.rs:616`
  (the caption's arithmetic) and `app/src/combine.rs:1004` (the nested recipe).
- The history of the class, if you want to know why a line is there:
  docs/notes/2026-12-03/rulings/hole3-brief.md , hole4-brief.md , hole5-brief.md ,
  docs/notes/2026-12-03/reports/hole3-handback.md , and the six reviews
  (`review-l-hole3-*.md` in docs/notes/2026-12-03/, `review-m-hole3-*.md` in
  docs/notes/2026-12-04/).
- **Another engineer is rewriting how the window's tools hold their picks**, in almost
  every file of `app/src`. Keep your change in the window to the least it can be: the
  caption's count belongs in the engine's one function, and the window calls it.

## Rules that are not negotiable

- `../mp/makepad`, `../mp/relax` (the platform) and `../solid` (the old project) are
  read-only. No network requests, no installs, no external crates.
- Nothing under `vendor/csg_brep` or `vendor/csg_brep_model` changes in this branch. If
  the work cannot be done without it, that is a hand-back of "No" saying what is needed.
- UI code reaches geometry only through `engine`; no kernel type appears in `app` or
  `viewport`. The UI thread never blocks: modeling runs on a worker.
- A saved file opens and saves as the same bytes. No file version changes for this.
- Offline builds with `CARGO_BUILD_JOBS=6`
  (`cargo build --release --offline -p solid -p solid-remote-client`).
- By hand the app is started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a
  folder of yours> SOLID_LOCK_DIR=<a folder of yours> ./target/release/solid --remote
  <file.solid> > app.log 2>&1 &` , always with a file path; it prints
  `[makepad-remote] pid=N`. Drive it with `./target/release/solid-remote N <command>`
  (`help` lists them). Never start it by hand any other way: without
  `MAKEPAD_HIDE_WINDOWS=1` a real window appears on the owner's screen. The demo scripts
  and the tests start it their own way (command-line exports and crash checks included),
  and that is allowed: run `tools/gate/demos.sh` against `./target/release/solid` itself,
  wrapped in nothing.
- Stop every app you start with `solid-remote N quit` and confirm with pgrep that it has
  gone. Never use kill or pkill. Other `solid` processes on this machine belong to the
  owner or to other workers: never touch a process you did not start.
- Never press Open, Import STEP, Save As, Export STL or Export STEP in a window, and
  never Save a document with no path.
- A test waits for a fact (up to the seconds in `tools/gate/hang-seconds`), never on the
  clock, and takes its temporary folder from `TempPlace`. Speed is measured in CPU time
  or in counts.
- The machine is shared by five workers. Run the engine's tests, the model's Hole and
  pattern tests, the app's whole test crate, `tools/gate/volumes.sh`, and
  `tools/gate/demos.sh` on EVERY demo once at the end (about twelve minutes).
- Changelog: add a piece under the existing heading `## v0.34.1: repairs only` at the
  top of CHANGELOG.md, before its one list of known problems (a bold line naming the
  piece, then bullets saying what a user can now rely on, with figures; what is left
  goes in that one list). Three demos or tests whose expectation changes are listed in
  the hand-back with their old and new words. Add no other document.
- Before the hand-back: `git merge main`, then build every target
  (`cargo test --release --offline --no-run`).
- Honest reporting: a failure is reported as a failure, a skipped check as skipped.

## What to hand back

Your final message, at most 300 words, leading with **"Can this be merged: Yes"** or
**"No"** and why: the commit; the one function and what was removed in its favour; the
table's cells and its CPU time; N6, N2, N9, N3, N1 and N4 a line each with the figure
built against the figure by hand and the words the row says; the six faults put back
with the cells that fail for each; the list of tolerances; volumes, demos (N of 34) and
tests; every changed expectation, old and new; what is left. Timebox: about three hours.
