You are a fresh engineer on Solid, a 3D CAD application in Rust on Makepad. You take one
small repair, `areawait1`, on a branch of that name that already exists for you:

    worktree: /Users/edwardtan/git/solid-new/.worktrees/v016   (branch `areawait1`, cut from `main`)
    report folder: /private/tmp/claude-501/s/283008210176/scratchpad/codex/areawait1/

The rules of the house are at the end of this brief. Read them first; every line binds
you. One round is the timebox.

## The fault

A sketch can hold lines that follow edges of the part ("part references": a projected
edge, a Convert). When the part changes, the sketch is solved again against the moved
edges, on a worker, and what Extrude builds comes from that solved pose. The file keeps the
pose as it was last written.

Selecting such a sketch's row shows, in Properties, "1 closed outline, area N mm2". A
reviewer found that for a short time after the row is selected N is the area of the pose in
the file, not of the pose the part now gives, and that it is said as a plain figure, with
no word that anything is awaited. It corrects itself with no further click. The same
happens on the last tag (v0.34.4), so it is not new; it is a wrong number while it is
shown, and this project does not ship one knowingly.

The reviewer's report is `docs/notes/2026-12-14/review-al-refsay1-twelfth-look.md` (the
section "Finding — transient wrong area"). Its evidence, which you may read and copy from:

    /private/tmp/claude-501/s/283008210176/scratchpad/codex/review-refgone2/read12/
        parts/mixed.solid, parts/bothlong.solid, parts/bothsplit.solid
        watcharea.py, areas.py, window.py, ui.py     the scripts that drove hidden windows
        obs.txt                                      what each of 18 windows read, sample by sample

Copies of the three parts and of `obs.txt` are in `docs/notes/2026-12-14/areawait1-evidence/`
(the parts under `.solid.unchecked`: rename a copy in your own folder to open one).

The reproduction, on a hidden window: open `mixed.solid`, select the row Extrude 3 and wait
for its volume (3600 mm3), select the row Sketch 3 and read Properties at once. The first
reading is "area 540 mm2" in 7 of 9 windows on the merged tree and 5 of 9 on the tag; the
outline is 100 by 12, so 1200 mm2 is right (the body is 3600 mm3 at 3 mm deep). On
`bothsplit.solid` the first reading is 1200 where 660 is right (55 by 12; 1980 mm3 at 3).
Timing decides which windows show it, so a count of windows is not a test.

What I read in the code (check it; do not take it from me):

- `State::measure_readout` in `app/src/combine.rs` (about line 486) makes the readout. For
  a sketch it takes `self.display_profile(item.id)`, computes the area and returns it with
  the state `Ready`. It keeps the text in `sketch_readout`, keyed by the document's revision
  and the row.
- `State::display_profile` in `app/src/part_sketch.rs` (about line 176) uses the solved pose
  the worker last gave for this sketch as it now is (`display_pose`), and where there is
  none it falls back to `self.doc.profile_of(id)`: the pose in the file.
- The solved pose arrives with the sketch's own exact answer (`combine.rs`, about line 870:
  `support.remember(...)`, which clears `sketch_readout` when it took something new).
- A body's row in the same function says "updating..." or "building" while its answer is
  awaited. A sketch's row has no such state on this route: `bodies.get(&item.id)` being
  absent falls through to the figure.

The reviewer did not instrument the worker and says so. Your first job is to prove the
route: log (and remove the logging afterwards) what `measure_readout` returned for the
sketch, from which pose, and when the sketch's answer was accepted, on one window where the
wrong figure shows and one where it does not.

## The rule (decision N-322)

**A sketch's readout says a figure only for the pose that is built from.** Where a sketch
holds part references and the answer that carries its solved pose for the document as it
now stands is still awaited, the readout says what a body's row says while its answer is
awaited (the state `Updating`, "updating...", and no figure). When the answer is in, the
figure is the solved pose's. Where no solved pose will come and the build itself uses the
pose in the file (find out whether that is so for a sketch on a support that is not exact,
which the app calls a fixed sketch, and for a sketch whose solve failed), the readout says
the figure of the pose the build uses, or the failure, as it does now. A sketch with no
part reference is untouched: its pose in the file is the pose.

The readout must never wait for ever. If you find a state in which a referenced sketch's
solved pose is neither there nor coming, and the rule above would leave "updating..." on
the row with nothing in flight, stop and describe it in the report before choosing: that is
mine to rule.

Nothing else changes by this piece: not what is drawn of the sketch before the answer, not
the dimensions shown on it, not the engine, not the model, not the file. But see the
inventory below.

## What "done" is

1. **The route proved**, as above, in the report: the two logs side by side.
2. **A test that does not depend on the clock.** The app's tests can hold a worker's
   answer and deliver it when they choose (`combine.rs` has
   `refreshing_the_selected_sketch_reuses_its_area_until_the_document_changes`; the status
   and health tables under `app/src/refresh/tests/` drive real documents through builds).
   Build real documents (the three above made by code, as the model's `refsay` builders
   make theirs in `crates/model/tests/refsay.rs`, plus the controls below), select the
   sketch's row **before** its answer is delivered and **after**, and assert on the
   readout's words:
   - before: no figure, the awaiting state;
   - after: the figure, checked against a figure made by hand and written in the test
     beside its arithmetic (100 x 12 = 1200; 55 x 12 = 660), and against the built body's
     volume over its depth.
   The cells are generated from two lists: the kinds of sketch (referenced and moved, as
   the three parts; referenced and not moved; not referenced; fixed on a support that is
   not exact; referenced with a failed solve) by the moments (row selected before the
   answer; after; the document changed again while selected, by an edit that moves the
   edge and by Undo and Redo of it). A cell whose right answer you cannot make by hand is
   listed in the report, not recorded from the build.
3. **The repair taken out fails the test** on content (the wrong figure is named in the
   failure), and you show that in the report. A repair is done when its test fails with the
   repair taken out.
4. **The cache.** `sketch_readout` is keyed by revision and row. Show, by a cell, that a
   figure cached before the answer cannot be served after it, and that the awaiting state
   is not cached past the answer.
5. **On hidden windows**, the reviewer's reproduction on the three parts, three starts
   each, sampling as `watcharea.py` does: no sample shows a figure other than the right
   one; the samples before the answer show the awaiting state; the last shows the figure.
   Also select Extrude 3 and Sketch 3 back and forth five times: the readout never shows the
   file's figure.
6. **The inventory, measured and not repaired.** The same fallback (the solved pose if
   there is one, otherwise the file's) is read in many places: `display_geometry`,
   `display_profile`, `display_pose` are called from `sketch_ui.rs`, `dimensions.rs`,
   `dimensions/tool.rs`, `fields.rs`, `sketch_presentation.rs`, `sketch_copies*`,
   `sketch_tools/*`, `dimension_edit.rs`, `sketch_trim.rs`. List every caller, and for each
   say in one line what a person sees or is told from it before the answer is in for a
   referenced, moved sketch: a number (a dimension's value in Properties or on the view, a
   length, a count), a state ("fully constrained"), a picture (lines, fill), or nothing
   because that caller only runs once the pose is in. For each that shows a number or a
   state, make it show on a hidden window if you can (Edit Sketch entered at once after the
   reference moved; the dimension's value read at once) and give the frame and the label's
   text. Do not repair them. I rule on that list.
7. **Runs**, serial, release, offline, four threads: your new test; the app's `combine`
   tests; `refresh::tests::health_table` (over an hour at four threads: start it last and
   let it finish); `patterns`; `edge_edit::tests::promises`; `refresh::tests::approx1`;
   `visit::tests::savehand`; `tools/gate/demos.sh` for v0.11, v0.21, v0.32 and v0.34;
   `tools/gate/volumes.sh` (no body may change). `main` took three branches in the last
   hours (`savehand1`, `barfit1`, `refsay1`), each reviewed apart; another worker is running
   the whole suite on the three together. If a test fails that your change cannot have
   touched, check it on the branch's first commit before you look for a cause in your own
   work, and report it as found. List what you did not run.
8. **The changelog**: the untagged version (v0.34.5) lists this fault under the last
   "Still open" of the piece "A sketch says when the edge its line stands on has changed"
   as "In repair (`areawait1`, decision N-322)". Replace that entry by what a person now
   sees, and add the inventory's unrepaired entries that show a number, each in one line.
   Tagged entries are not edited.

Commit on `areawait1`, in as few commits as say what happened. Do not merge, push, or edit
anything outside your worktree and your report folder.

## The hand-back

Write `report.md` in the report folder and end your last message with its substance:
the head's hash; the route as proved; the rule as built, and any state you stopped at; the
table's lists and counts, with the count failing when the repair is out; the windows; the
inventory as a table; the runs with their counts and seconds; what you did not run. Say
plainly what failed and what was skipped. Every hidden window you started must be ended
with the remote client's `quit` and confirmed gone.
