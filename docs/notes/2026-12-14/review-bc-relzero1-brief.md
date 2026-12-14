You are a reviewer on Solid, a 3D CAD application in Rust on Makepad. This is review BC:
one repair, `relzero1`, written by another engineer (a Codex agent). You wrote none of it
and you start without its author's context. You read it and run it; you change nothing
for good and commit nothing.

    worktree: /Users/edwardtan/git/solid-new/.worktrees/audit   (branch `trial/relzero1` at `248e122f`: today's `main` with `relzero1` merged into it)
    evidence folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewBC/

The trial merge is what would land. Its one conflict was the changelog, resolved by the
architect: both sides kept, and the line "Release Reference after the check" taken off the
open list, since this branch says it repairs it. The branch's own diff is
`git diff 5dde5c6c..5404774c` (14 files, 615 lines in, 36 out).

Read first, in this order:

1. `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`: the rules of the
   house. Every line binds you, the ones about starting the app above all.
2. `docs/DECISIONS.md`, rows N-284, N-322 and N-323 (in the main checkout,
   `/Users/edwardtan/git/solid-new/`, which you read and never build in or edit).
3. `docs/notes/2026-12-14/relzero1-brief.md`: what the engineer was asked.
4. `docs/notes/2026-12-14/relzero1-handback-codex.md`: what it says it did. Its evidence
   is in `docs/notes/2026-12-14/relzero1-handback-evidence/` (the scripts that drive hidden
   windows, the five diffs `drop-*.diff` that take each repair out, what each window read)
   and, whole, in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/relzero1/`
   (`parts/marked.solid`, `parts/mixed.solid`, `windows/`). Parts in the notes are named
   `.solid.unchecked`: rename a copy in your own folder to open one. The binary of the
   tag v0.34.4 is kept at `/Users/edwardtan/git/solid-new/.worktrees/keep/main-bin-v0.34.4/`
   if you want the fault as the tag shows it.

## The two rules (N-323) and the five repairs

*Release Reference changes nothing that is shown: a dimension that was a reference becomes
driving at the figure shown.* *A body's row never gives a volume that is not the built
body's.*

On `main`, after a box's width goes from 45 to 100 and the check of the part's edges is
done, releasing a converted edge that carries a reference length made the stored 45 drive
the sketch, and the body's row then read "45 x 12 x 3 mm, volume 0 mm3": the 1,620 mm3
body was right for the 45, and the zero came from rounding under an error bound taken from
the stored sketch's 55 mm miss. The branch:

1. `Sketch::take_part_pose` (`crates/model/src/document/sketch/references.rs`): an edit on
   the displayed pose takes the pose's relations with its points and curves, so a
   reference's measured value comes with it.
2. The worker measures a Diameter on an arc (`crates/engine/src/part_reference/solve.rs`).
3. The error bound of a body follows what was built: `Document::sketch_miss` leaves out
   sketches that are solved against the part at build time, and the mesh carries the miss
   of that solve (`projected_miss`, through `Bindings` to `Mesh::sketch_spread`).
4. The app's Delete in a sketch goes through the same edit on the displayed pose
   (`app/src/dimensions.rs`).
5. Where the bound leaves no digit, Properties says "volume unavailable" and gives no mass,
   area or centre (`app/src/mass_properties.rs`).

Its table is `crates/model/tests/release_reference.rs` (128 cells: 16 cases of 8 kinds of
dimension by 4 routes by moved or not).

## What a review is here

- **Your first line** is "Clean by N-101" or "Not clean" and which fault (N-284). A review
  is clean when it confirms no loss of work and no wrong part or number.
- **You judge the branch** (N-322). Releasing or editing *before* the check of the part's
  edges is done is `main`'s and in other hands (`editwait1`): confirm only that the branch
  does not make it worse. Another fault that is `main`'s by a route this branch does not
  touch is reported apart and does not decide the first line.
- **Replay the known faults, put each repair back out to see its test fail, go one step to
  the side, and list every probe you did not run.**

## 1. Replay

On hidden windows of a release build of the trial merge: `marked.solid` (Sketch 3, Edit
Sketch, wait until the sketch's area reads 1200 mm2, pick the line with the reference
length, Release Reference, Finish Sketch) and the same from a new part by commands alone
(the report's four steps). Expected: the line and its length stay 100 mm, and Extrude's
row reads 100 x 12 x 3 mm, 3600 mm3, 3072 mm2. Save, reopen: the same.

## 2. Put-backs

Each of the five repairs out alone (the engineer's `drop-*.diff`, or your own cut), with
nothing else running in the worktree: the tests it names fail on content, not on a wait.
Put back, `git status` empty, rebuilt, before the next.

## 3. The table's hand figures

Make ten of the 128 cells' figures again by your own arithmetic, at least one of each
kind of dimension. Say whether the table's expected values are independent of the code
under test.

## 4. One step to the side. These are the ones I most want answered.

a. **Can an older pose overwrite a newer edit?** `take_part_pose` copies the pose's whole
   list of relations into the sketch. The pose is the display worker's answer, which can
   be older than the document. In Edit Sketch on a window: change a driving dimension, add
   a relation, delete a relation, and each time, at once and without waiting for the
   worker, do Release Reference, Delete and Replace. Then Undo, Redo, save, reopen. A
   refusal ("The sketch has changed. Pick the geometry again.") is acceptable. A newer
   edit lost or changed in silence is a loss of work. Read the guard in `edit_on_part`
   too and say what exactly it compares.
b. **What else comes with the pose?** Compare the saved file before and after one release
   on `marked.solid`, relation by relation: beyond the released link and the reference's
   value, nothing may differ (no hold of the solve, no row added, none reordered).
c. **Files of the tag.** A part saved by v0.34.4 with a stale reference value: it opens
   and builds the same volume as on `main`. After one unrelated edit in Edit Sketch and a
   save, say exactly which stored values changed.
d. **The bound, on every path.** Does the solved miss reach the row on the exact engine
   and with `SOLID_ENGINE=mesh`, in the preview answer and in the final one, for a body
   reached through a Mirror, a Pattern or a Combine of the extruded body, and for a body
   shown from `nested_measures`? Is there a path where a sketch solved against the part
   leaves `projected_miss` at 0 while its solve really missed? In the other direction:
   bodies whose rows now show more digits than on `main` because the stale stored miss no
   longer coarsens them. Find three (the box-moved `marked.solid` before any release is
   one candidate) and check the digits now shown against hand figures.
e. **"volume unavailable".** Open every tracked `.solid` (`samples/`, the demos' parts)
   by a test or a script and count the rows that say it: none is expected. A real, very
   small body (a box of 0.05 mm, 0.000125 mm3): what does its row say on `main` and here?
   The rule is only that the row never states a volume that is not the body's; say
   whether the sentence is honest where the volume is known and merely small.
f. **Delete.** A Delete that must fail as a whole (a pick that mixes something removable
   with something that is not) leaves the document, the undo list and the picks as they
   were. A drawn line that shares a point with a converted edge, deleted after the stock
   moved: the surviving distance keeps the figure shown. Undo and Redo of each.
g. **Before the check** (`mixed.solid`, release at once): unchanged from `main`, no worse.

## 5. Runs (serial, release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`)

- the engine's whole crate (`-p solid-engine`; about 400 s);
- the model's `release_reference`, `part_references`, `replace_reference_parts`,
  `delete_references`, `refsay`, `refgone` and `chamferend` (the last came with `main`);
- the app's `part_sketch::tests`, `dimensions::tests`, `mass_properties::`, `combine`
  and `refresh::tests::sketch_area` (`-p solid -- <filter>`);
- `tools/gate/volumes.sh`; `tools/gate/demos.sh demos/v0.21.sh demos/v0.22.sh demos/v0.34.sh`.

Not the model's or the app's whole crate: the engineer ran the model's on the branch
(881 passed) and the architect runs everything once on the merged tree.

## 6. The changelog

Each sentence of the piece ("Release Reference keeps the size you see") matches what you
saw; the seven lines under "Still open in Edit Sketch while the part's edges are being
checked" are still true of this build (check the last one, the early release).

## Practical

- The app has no `--help`: `solid --help`, `solid` alone or an unknown flag opens a real
  window on the owner's screen. Start it only hidden: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`,
  a file path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`. Never press Open, Import
  STEP, Save As, Export STL or Export STEP; never Save a pathless document. End every
  window with the remote client's `quit` and see it gone. Never `kill` or `pkill`
  anything; other `solid` processes and other agents' runs on this machine are not yours.
- The export forms take the output first (`--export-step out.step in.solid`). Tests of a
  vendored crate run by package (`-p <name>`), not by manifest path.
- Never type `patch` (in this shell it fetches from npm): `git apply` or `/usr/bin/patch`.
  Quote globs. A run of more than a minute is a background task you can stop. No wait on
  the clock: wait for something you can observe, up to `tools/gate/hang-seconds`.
- A temporary probe (a test file, a log line) is in the worktree only while nothing else
  of yours runs there and is taken out straight after; `git status` is empty at the end.
- The harness may refuse you a report file. Then your final message is the report: the
  first line as above, then what you saw with figures, the runs with counts and seconds,
  what is `main`'s apart, and every probe you did not run.
