# A profile is tied to what it was drawn on (decision N-093)

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework. Read /Users/edwardtan/git/solid-new/AGENTS.md first, and decisions N-086, N-087,
N-088 and N-093 in docs/DECISIONS.md.

## Why

A designer with ten years of SolidWorks built a stepped shaft on Solid an hour ago. They
drew half a profile beside a centreline, dimensioned its diameters, revolved it, and later
changed one diameter from 20 to 30. The shaft silently became a tube: 25,132.741 mm3 where
a solid cylinder is 28,274.334. The product's mark for "it tells the truth" fell from 21
to 19 of 25 on that one thing, and the whole stands at 83 of 100 where 90 passes.

The report: /Users/edwardtan/git/solid-new/docs/notes/2026-12-03/by-hand-7-on-v0.33.5.md
(finding 1, and the small things of finding 7). The two sketches, before and after:
docs/notes/2026-12-03/by-hand-7/axis-drift-before.solid and `axis-drift-after.solid`.
Read them: the profile's corners at (-20, 0) and (20, 0) were clicked onto a centreline
that runs from (-40, 0) to (40, 0), and the file holds no relation between them. The
only relations are Horizontal and Vertical on the lines and one diameter from the top
line to the centreline. When the diameter went to 30 the solver moved the centreline to
y = -5 and left the profile, so the profile's bottom is 5 mm off the axis: a bore of 10.
A profile started at the origin does get coincident relations; one started anywhere else
on a line does not. In SolidWorks a point dropped on a line is coincident with it.

## What must be true (the rulings; they say what, not how)

1. **A point placed where the snap shows it on a curve is tied to that curve.** On a
   line, a centreline, the sketch's own Horizontal or Vertical axis, an arc or a circle:
   a relation (point on curve) is made with the point, in the same step, so that one
   Undo takes both. For every tool that places a point: Line (each click of a chain, and
   a typed chain's start), Point, Rectangle and its kinds, Circle and Arc (centre and
   ends), Slot, and a point **dragged** onto a curve and let go. As a point placed on a
   point is tied today.
2. **What will be tied is shown before the click**: the curve lit and a word in the
   status ("on Line 3", "on the centreline Line 1", "on the Horizontal axis"), as the
   status names what is under the pointer in a pick tool (v0.33.3). A person who does not
   want the relation holds a key that you name in the status (find the one the window
   uses today to switch a snap off, if there is one).
3. **A relation that adds nothing is not made**, and nothing is said (v0.33.4 refuses a
   redundant relation in words when a person asks for it; one that the tool would add by
   itself is simply left out). A relation that would clash with what is there is left
   out too, and the status says so once.
4. **The designer's steps give a solid.** New document, Sketch on Front; a centreline from
   (-40, 0) to (40, 0); Line (-20, 0), (-20, 10), (20, 10), (20, 0), back to (-20, 0);
   Dimension the top line to the centreline, label across the axis: 20; Revolve:
   12,566.371. Edit Sketch, the diameter to 30, Finish: **28,274.334**, no bore. The same
   with the centreline drawn somewhere else than through the origin; at a slant; with
   the profile drawn first and the centreline after it through two of its corners; with
   the sketch's own Horizontal axis as the Revolve's axis.
5. **Older files are not changed**: a sketch saved without these relations opens as it
   was. Say whether a person can add them afterwards in one step (Coincident, a point
   and a line: it exists; test it on `axis-drift-before.solid`).
6. **The second half of this is not yours**: that the solver moved the centreline rather
   than the profile is the sketch engineer's, after their current work. You make sure a
   profile is tied where it was clicked; say in the hand-back what still moves a
   centreline in your tests.
7. **Fix works command first** (finding 7; decision N-087): Fix pressed with nothing
   selected, then a click on a point or a curve fixes it, and the tool stays for the
   next, as Horizontal and Vertical do.
8. **Undo in an open sketch stays in the sketch** (finding 7). Today Undo walks past the
   sketch's own edits into "Undo creation of Revolve 1" while the sketch is still open.
   In a sketch opened with Edit Sketch, Undo takes back that visit's edits one at a time
   and then stops, and the status says that the sketch is as it was opened and that
   Finish Sketch comes before undoing earlier steps. Redo likewise. In a sketch that was
   just made, the same, down to the empty sketch. After Finish Sketch, one Undo takes
   back the whole visit as today (say if it does not).
9. **Hole pressed in an open sketch** finishes the sketch and makes the Hole at its
   free-standing points, as Extrude and Revolve pressed in a sketch do since v0.33.4
   (the same refusals: a sketch without a point says so and stays open). Through the
   input queue.

For every case you make work, name its neighbours (the same thing one step to the side) and
test them too: a point on the end of a line (still point on point), on the middle of a
line (say whether you make it a midpoint relation and why), where two lines cross, on a
construction circle; a chain whose second click lands on a line; a Mirror, a Ring and a
Row of a tied point; a tied point's line deleted (the relation goes with it, in one
Undo); a file saved and opened.

## Where you work

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/fixhist , on branch `snaprel`, cut
  from `main`. Work only there. The main checkout and every other folder under
  /Users/edwardtan/git/solid-new/.worktrees/ belong to others: never write there.
  ../mp/makepad, ../mp/relax and ../solid are read-only.
- Your scratch folder, the only other place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/snaprel
- Others at work. The sketch engineer: the solver (`crates/engine/src/sketch/solver.rs`),
  dimensions (`app/src/dimensions.rs`), references to the part
  (`crates/engine/src/part_reference.rs`): **do not change the solver**; if a ruling
  cannot be met without it, stop there and say what is missing. One repairs a review's
  findings in `app/src/commands/picking.rs`, `app/src/patterns/` and the guard tests in
  `app/src/tests/`. One builds a Hole on a round face (the Hole's code). One builds
  Delete with what is built on it and a Fillet's edges. One repairs the status while a
  part is checked (`app/src/refresh.rs`). Where you must change a file one of them lives
  in, make the smallest change and name it.
- A test takes its temporary folder from `TempPlace` (decision N-092); a guard fails
  otherwise.
- **Change nothing under `vendor/`.**

## Rules that are not negotiable

- Builds are offline: `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`,
  `cargo test --release --offline ...`. No network, no installs, no new crates.
- No kernel type appears in `app`, `crates/viewport` or `crates/model`.
- Start the app only with its window hidden and private folders:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<scratch>/data SOLID_LOCK_DIR=<scratch>/locks ./target/release/solid --remote <file>`
  (it prints `[makepad-remote] pid=N`). Stop every app you start with
  `./target/release/solid-remote N quit` and confirm with pgrep that it has gone. Never use
  kill or pkill. Never press Open, Import STEP, Save As or an Export button on a window, and
  never Save a document that has no path.
- A test waits for something it can observe, up to the seconds in `tools/gate/hang-seconds`
  (`GATE_WAIT`); a test `tests::clocks` fails when a test waits on a deadline in literal
  seconds. Speed is measured in CPU time or in counts, never against the clock.
- Commit on `snaprel` only, with plain `git commit` (no identity overrides). Never touch
  `main`, never push, never rewrite history.
- Words a person sees stay as they are wherever a script under `demos/` quotes them; where a
  change alters them, change the script in the same commit with the smallest change and
  list it with its reason. A script must still check what it checked before.
- The changelog: a new heading at the very top of `CHANGELOG.md`,
  `## v0.33.6: a profile is tied to what it was drawn on (2026-12-03)` (the architect gives
  it its number at the merge; if another engineer's heading is above it when you merge,
  yours goes above theirs), written for a person who uses the app. Leave `docs/` and
  `AGENTS.md` to the architect.
- Before you hand back, on a release build of the branch: `git merge main` first, then
  build every target, tests included (`cargo test --release --offline --no-run`: two
  branches that merged cleanly as text did not compile together today); every `demos/*.sh`
  once (33 of them); `cargo test --release --offline --no-fail-fast`; `tools/gate/volumes.sh`
  (a recorded table of the volume of every part we have: a body that was exact keeps its
  numbers, every line that differs is explained in your hand-back, and the table is not
  written anew). Report honestly: a failure is a failure, a skipped check is skipped.
- Check rulings 1, 2, 4, 7, 8 and 9 on the hidden window, with frames you look at.
- Timebox: about two and a half hours. Order: 1 to 4 (these alone are worth handing back),
  then 8, 7, 9, 5. When time runs short, stop at a clean commit and say exactly which are
  done.

## What to hand back

Your final message, at most 300 words, leading with "Can this be merged: Yes" or "No" (and
if No, exactly what stands in the way). Then, per ruling: what is true now and which test
or step on the window shows it; the volumes of ruling 4; which tools tie a point and
which do not yet; the key that switches it off; what still moves a centreline; the demo
scripts you changed, each with its reason; what you did not do. Do not hand back while a
check is still running.
