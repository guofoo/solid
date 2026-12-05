# trim2, fourth round, to a fresh engineer: fewer rules, each true by construction

You are taking over the branch `trim2` (worktree `/Users/edwardtan/git/solid-new/.worktrees/fixhist`,
head `64ba9e22`, clean). You wrote none of it. Three rounds by another engineer repaired
sketch Trim and were each held by review; by the project's rule the work now comes to
you, briefed from the reviewer's report. Read first, whole:

- `/Users/edwardtan/git/solid-new/AGENTS.md` (the project's rules).
- The second replay: `/Users/edwardtan/git/solid-new/docs/notes/2026-12-05/review-t-replay2.md`
  (a Codex reviewer; "Hold merge"). Its probes, logs and the parts its findings name are
  beside it in `review-t-replay2-work/` (the parts end `.solid-trim2`: copy one to your
  scratch folder and rename it `.solid` to open it with this branch's build); its whole
  work folder, while the scratchpad lasts, is
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/reviewT/replay2/`.
- What was ruled before, so that you know what the code is trying to do:
  `trim2-brief.md` (in `docs/notes/2026-12-04/`), `trim2-round2-brief.md`,
  `trim2-round3-brief.md`, and the last hand-back `trim2-handback-3.md` (in
  `docs/notes/2026-12-05/`).

Your scratch folder: `/private/tmp/claude-501/s/283008210176/scratchpad/trim4` (make it).

## What stands, and must still stand when you hand back

- Trim cuts wherever two curves meet (a crossing, a touch, an end on a curve, two ends
  at one place); a new end is tied where it was cut; the cutter is left whole; the
  receipt names what went.
- **Ruling A: a file that `main` opens, this branch opens the same**: the same solved
  figures, the same freedoms, the same redundant list, the same bytes on save. The
  record of 537 files and 288 cells (`crates/model/tests/opens_as_main.rs`) and the
  reviewer's 78 documents all match today. Nothing below may change how a file that
  `main` writes is read or solved.
- The designer's lever from a blank sketch: 2514.416, 3013.634 and 3474.982 mm2 and
  34,749.824 mm3 with its four Tangents.
- One function decides where a relation goes at a cut, with no catch-all arm
  (`Sketch::fate`, `trim/relations.rs`).

## Why it was held three times, and what changes now

Each round added a rule that is kept true by watching for the cases that could break
it, and each replay found the case nobody was watching:

- a Tangent at a point is only true while two OTHER relations hold its point, so a
  hook was put where "every edit passes", and Replace Reference does not pass there
  (finding 1: a saved Tangent across 2 mm of air); and the test of "is it held" is a
  list of spellings, which does not know that a distance of 0 is a Coincident
  (finding 6);
- a relation is handed from a curve that goes to a neighbour that "is the same line",
  and the test for that is a second opinion written for Trim, which does not know
  that an angle has a direction (finding 2: an untouched extrusion goes from 125 to
  1130.455 mm3, saved).

So this round does not add a watcher. It takes away the two rules that need watching.

## The rulings

**1. A Tangent at a point says everything it means, by itself.** The relation (the
saved kind `tangent_at`, file version 43, which no released build writes) means three
things: the point is on the first curve, the point is on the second curve, and the
curves have one direction there. **The relation itself holds all three.** Nothing it
claims depends on another row of the sketch staying.
- In the solver's adapter it gives the direction equation and, for each of the two
  curves, the point-on equation, unless the point is that curve's own end or the very
  same equation (this point, this curve) is already given by another row. That test
  is identity of ids, never geometry and never a chain of other relations: where it
  is unsure it gives the equation, and the solver's own redundancy answer says the
  rest.
- Trim, where it cuts at a touch, writes the Tangent at a point and no separate Point
  on for that point and those curves.
- **The hook goes**: `release_unheld_tangents`, `held_on` (`holds.rs`), the conversion
  to a plain Tangent "no longer names Point 3", the reader's repair pass. Deleting
  another relation, Replace Reference, a typed zero: none can leave a Tangent that
  spans a gap, because the Tangent holds its own point; an edit that cannot be
  satisfied with it is refused in the solver's words, as for any other relation.
- Find out first (forty minutes at most) whether the three equations are regular for
  every pairing (line and circle, line and arc, arc and arc, circle and arc, circle
  and circle), at an end and inside a span. If a pairing cannot be had, stop and hand
  back "No" with the pairing and the equation. **Do not fall back to a hook.**
- **Held by** a table from lists: the pairing, by what else touches the point
  (nothing; it is an end; a Point on of its own; a Coincident with a point on the
  curve; a distance of 0 to such a point; a reference edge), by the edit (that other
  relation deleted; Replace Reference of it to another edge; the point deleted; a
  size changed; a drag; Undo and Redo of each), each asserting on the SAVED document
  after the edit: at every Tangent of either kind the gap is under 1e-9 mm, or the
  edit was refused and the bytes are the old ones. The reviewer's files
  (`replace-2-before`, `replace-8-before`, `zero-input`, `joint-input`) are cells.

**2. Trim moves no relation onto a curve it did not cut.** There is no heir.
- A curve that goes whole takes its relations and dimensions with it, and the receipt
  names each. A curve beside it keeps exactly the relations it had that name nothing
  that went; if that leaves it freer than before, the receipt says which curve and
  what no longer holds it.
- The pieces of ONE cut are tied to each other when the cut is made, as now (say in
  the hand-back what is written). That is the only place a relation is copied, and
  only a relation that has no direction and no size of its own to get wrong.
- `trim/relations.rs:81` (the test of "the same line") and the transfer at line 235
  go, with `hand_on`. The reviewer's `angle-triangle-before` is a cell: the 60 degree
  dimension goes with the line that goes and is named; the base stays 10 mm; the
  extrusion stays 125 mm3.
- **Held by** an invariant over every cell of every Trim table: after the cut, every
  relation of the saved sketch either was in it before the cut, or names a piece of
  the curve that was cut, or ties a new end to its cutter.

**3. Trim joins nothing it did not cut** (finding 4, on `main` too): three lines that
merely start at one place are still three free lines after one of them is trimmed
away. `trim.rs:146` welds every pair of ends that lie together; it joins only a new
end to what it was cut against, and keeps the joins the sketch already had. Held by
the invariant of ruling 2 and by the freedoms: a curve that was not cut has the
freedoms it had, less only what went with a curve that went.

**4. The thing under the pointer is the thing clicked, whatever its kind** (finding 3,
on `main` too): a click on a free-standing point trims the line beneath it.
`app/src/sketch_trim.rs` ranks every pickable thing of the sketch (curves,
construction curves, reference edges, points); if the nearest is not a curve Trim can
cut, the click is the model's refusal in the model's words and nothing is cut. Held
by a table: the kind of the nearest thing by the kind of the next by whether the next
is inside the pick distance.

**5. While Trim is armed the next click is Trim's, or Trim has ended and the status
says so** (finding 7): Delete pressed while Trim is armed asks for an entity to
delete, and the next click trims. Trim and the sketch's Tangent command are not in
the generated exit tables (`app/src/visit/tests.rs:19` lists 17 tools by hand). Put
both in by the list, and repair what the cells show for these two. Other sketch tools
that fail the same cells: list them in the hand-back, do not repair them here.

**6. Tests that test what they say** (finding 8): the fate table takes its kinds from
the model's own list of relation kinds, so that a new kind adds its cells; no second
enum with representatives chosen by hand.

## Order, time, and the end of the road

Ruling 1's forty minutes first. Then 2 and 3 (they remove code), then 1 in full, then
4, 5, 6. About three and a half hours. `git merge main` first and again at the end.

This is the last round for Trim in this version. If the review of your head is not
clean, Trim's repair leaves v0.34.1 and the branch waits for the next batch. So: do
not hand back "Yes" on a rule that is kept by a list of cases. If in doubt, take the
rule away and say what a designer loses.

## Runs, once, at the end, one at a time

Build every target; `SOLID_SKETCH_COMPARE=1 CARGO_BUILD_JOBS=6 cargo test --release
--offline -p solid-model --no-fail-fast`; the engine's tests; the app's whole test
crate; `tools/gate/volumes.sh`; `tools/gate/demos.sh` on every demo. The machine is
shared by five workers: never two heavy runs side by side.

## Rules that are not negotiable

Work only in your worktree and your scratch folder; never edit the shared checkout
`/Users/edwardtan/git/solid-new` in place; commit on the branch `trim2`, never rewrite
its history, never push. `../mp/makepad`, `../mp/relax` and `../solid` are read-only;
nothing under `vendor/`; no network requests, no installs, no new crates. UI code
reaches geometry only through `engine`; the UI thread never blocks. By hand the app is
started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a folder of yours>
SOLID_LOCK_DIR=<a folder of yours> ./target/release/solid --remote <a COPY of a file,
in your scratch folder> > app.log 2>&1 &`, always with a file path, and stopped with
`./target/release/solid-remote <pid> quit` (confirm with pgrep that it has gone);
never kill or pkill; never touch a `solid` process you did not start. Never press
Open, Import STEP, Save As, Export STL or Export STEP in a window, and never Save a
document with no path. A test waits for something it can observe and never on the
clock; a test takes its temporary folder from `TempPlace`. A repair is done when its
test fails with the repair taken out: show that for each ruling. Times from `date`.
Honest reporting: a failure is a failure, a check not run is not run.

## What to hand back

At most 350 words, leading with **"Can this be merged: Yes"** or **"No"** and why: the
commits after `64ba9e22`; ruling 1: the equations for each pairing, what was deleted,
the table's cells and how many fail with the relation's own point-on equations taken
out; ruling 2: what is written between the pieces of one cut, what was deleted, the
invariant and over how many cells, what a designer loses; rulings 3 to 6 in a line
each with what fails when each repair is out; the reviewer's seven findings, a line
each; ruling A's corpus (537 files, 288 cells) and the lever's figures; every
expectation that changed, old and new; the runs with counts; what is left.
