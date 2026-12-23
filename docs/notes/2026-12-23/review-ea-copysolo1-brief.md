# Review EA: `copysolo1` stage 2 (`061b59fc`) on `main`: law S. A feature placed on a face of a repeat's copy is measured on that copy alone, with every later step replayed there, and the window shows the place that is built. The brief (Opus), 2026-12-23 (decisions N-726, N-735, N-743, N-101, N-103, N-029, N-635)

You review code you did not write. You change no product code and commit nothing: you write probes, tables and a report. Your first line is the verdict, "Clean" or "Not clean". A review is clean when it confirms no loss of work and no wrong part or number. A fault that the base has too, the same, is listed apart and is not a finding against this branch.

Four hours. Do the items in their order; what the time does not reach is listed at the end as not run.

## What it is

A Pattern or a Mirror makes copies of a body or of a feature. A person picks a face of one copy and puts a feature there (a Hole at its centre, at an offset, between two edges; a Radial Hole; a Sketch on the face; a Reference Plane). Later the copies are edited to overlap or join: the picked face is then part of a larger face, or is cut by its neighbour. On `main` the feature then fails with "… is gone" or, worse, is built somewhere else without a word.

Law S (decision N-735 c), five rules:

1. A pick on a face of a repeat's instance is measured on **that instance alone**: the recipe as it stands at the reader, every repeat on the pick's path reduced to the picked instance.
2. **Every later step is replayed there as it was placed on the whole body.** A placed tool (a Cut, an added body, a drill) takes or adds what it meets; meeting nothing is not a failure. A step that names edges or faces (a Fillet, a Chamfer, a Shell's openings) works on those the instance has; one with none left is left out. One rule over the recipe's own list of step kinds, matched with no wildcard: nothing asks which operation cut a boundary and nothing asks where a feature sits.
3. The feature is placed where that measure puts it, on the body as built. If that place is not on the named face as built, the pick fails in `main`'s words.
4. If the instance alone cannot be built, the pick fails in `main`'s words. `main`'s measure is never taken in its place.
5. What a person is shown before a feature is made (the marker, the figures in the fields, the Radial Hole's guide) is the place that is built.

**Required for the merge:** no cell that `main` builds at the hand place and the branch does not; no cell silently elsewhere on a pick made on separate faces; rule 5 in.

The engineer's result (`notes/copysolo1-stage2-report-agy.md`; its tables in `notes/copysolo1-stage2-evidence/tables/` and, whole, in its folder under `tables/`): on the two earlier reviews' corpus (10,560 cells and fourteen smaller tables) nothing lost from `main`, nothing silently elsewhere on picks made on separate faces, the three losses of its own trial repaired, 894 tracked roots the same to the bit, rule 5 in with two tests of the app.

**What is accepted and is no finding:**

- A pick made on a face that was **already joined** when it was picked keeps `main`'s place to the bit (436 cells of the large table). What such a pick means is another question, queued.
- Three limits that `main` shares and that fail in `main`'s words: sixteen or more copies merged into one face; drill floors merged by the parallel cutter; a pick on a face that a later feature makes on a copy (a Shell's inner wall).

**What I found reading its class table, for you to settle first** (`crates/model/tests/copy_frames/law_s_class.rs` on the head; my reading of the source, nothing run):

- It is **not the product of its lists.** `law_s_class_table` runs every repeat with every reader and no later step (42 cells), and every later step at every site on the linear body Pattern with the Centre reader alone. `law_s_class_table_full`, which the report calls the full Cartesian table, adds the other readers on that same linear Pattern and skips every later step on every other repeat (`if rep != RepeatCase::BodyLinear && later != LaterKind::None { continue; }`). No later step is ever replayed on a Circular Pattern, a Mirror, a feature's repeat or a repeat of a repeat.
- **Cells may fail without a list.** `verify_five_states` takes a flag under which "is gone" or "has split" passes in the joined, redone and reopened states. In the full table the flag is set for every Shell and every Intersect, for a Fillet or a Chamfer on the picked copy or through both (added there by the last commit, `061b59fc`, at 06:14), and for three of the seven repeats whole (the Circular body Pattern, the feature's linear Pattern, the feature's kept Mirror); in the ordinary table for a Shell on the other copy, the same Fillet and Chamfer cells, and four cells of repeat and reader. Whether `main` builds those cells at the hand place is not asked. That is the merge's first condition.
- **The hand place is the engine's own answer.** With a later step and the Centre reader, `hand_apart` is `feature_place` of the document as built apart (the last commit made that general), and the joined place is that plus the copy's move. That holds "the place moves with the copy"; it does not hold the place apart.
- Skipped cells are counted and not named; the full table passes on `tested >= 100`; the tolerance on a place is 0.002 mm.
- `classify_model_kind` matches the model's `Kind` with no wildcard, and gives no class to a Pattern or a Mirror that comes after the pick's repeat (a Hole repeated across the copies, say).

**What the engineer says of its own work, for you to weigh:**

- A seam guard of the app went red (`tests::seam::the_window_asks_the_engine_for_pick_meaning`) and was made green by renaming a closure's variable from `name` to `pick` (`2960ac710`, one line of `app/src/finish/radial_hole.rs`). Its whole run of the app's modules (186 passed, that one failed) was before this commit and the last; after them only `tests::seam::`, the two tests of rule 5 and the source guards were run.
- The engine's whole crate was run once, before the last commit (557 passed). The model's whole crate is left to the node (queued).

The change: 33 files over `main`, 4,871 lines added and 87 taken out, none under `vendor/`. The engine (`names/frames/solo.rs`, `exact.rs`, `exact/recipe.rs`, `exact/names.rs`, `bindings.rs`, `hole_placement.rs`, `radial_hole.rs`, `mesh_engine.rs`, `lib.rs` and four more), two helpers of the model's document, the app's `finish/`, `commands/`, `replacement.rs`, `replies.rs`, `state.rs`, `main.rs`, `patterns.rs`, and the tests under `crates/model/tests/copy_frames/`.

## Where things are

Your worktree is the trial: `main` with the branch (`ready23a`, `27c2f988`; `main` and the branch join without a conflict and the trial changes exactly the branch's 33 files). The second worktree is the base, `main`. Both are named in the header above this brief, with your folder and its `notes/`, the engineer's folder and the folders of the two earlier reviews of this class (their probes are yours to replay).

## Asked, in this order

1. **The app's modules, first**, on the trial: `mass_properties::`, `finish::`, `tests::seam::`, and the filters of `notes/app-source-guards.txt`. A red test is written into your report file at once, with its panic line, before you go on.
2. **The class table, cell by cell, on both trees.** A probe of your own that makes the engineer's cells (you may start from its generator: `make_repeat`, `apply_later_step`, `attach_reader`) and writes one row per cell and state for the trial and for the base: at the hand place, failed in `main`'s words, failed otherwise, or built elsewhere, with the place. Then: how many cells are made, how many skipped and each reason; every cell that the base builds at the hand place and the trial does not (**a finding, each**); every cell built elsewhere on the trial (**a finding, each**); every cell under the may-fail flag with what it does on both trees. Say whether each reason a cell "cannot be made" is true (try to make three of them).
3. **The hand places, by your own arithmetic.** Forty cells of your choosing, among them ten with a later step that trims the picked face (a Cut, a drill through both, a Chamfer and a Fillet on the picked copy's own edge) and the reader at the Centre: the place by hand from the dimensions, in a program that reads no file of the branch's tests, against what the trial builds apart, joined, undone, redone and reopened from a saved file. State the rule you computed by (what "centre" of a trimmed face is, on `main` apart) and whether the trial keeps it. A place off by more than 1e-6 mm is a finding.
4. **Later steps on the other repeats** (the table has none). For the Circular body Pattern, the kept Mirror, the feature's linear Pattern and a Pattern of a Pattern (a 3 × 3 grid, the pick on the middle copy, joined with all eight): a Cut, a drill entered on one copy that runs through the picked one, a Fillet and a Chamfer on the picked copy's edge and on the join's, a Shell opened on the picked copy and on another; each apart, joined, undone, redone, reopened; the hand place carried with the copy. On both trees. A loss from the base or a silent move is a finding.
5. **One step to the side:**
   - a drill through three copies with the pick on the third; two and three Holes on different copies in every order; a Hole repeated by a later Pattern across the copies;
   - a Cut that takes the picked copy away whole (in `main`'s words), and one that splits the picked face in two pieces (which piece, and is it the one picked);
   - the later step suppressed and unsuppressed, deleted, rolled back above it; the Pattern's count edited so that the picked copy is gone and back (failed in `main`'s words, then at the hand place again);
   - a body moved and turned by its Position after the pick (the place turns with it);
   - the Pattern's direction turned 17°; the part at a tenth and at a thousand times the size; the part 10 km and 90 km from the origin (the matching of edges and faces between the whole body and the instance is by geometry: read its tolerances and aim at them);
   - twenty copies joined, the pick on the first, the tenth and the last.
   On both trees. A wrong place is a finding; a failure where the base builds at the hand place is a finding.
6. **No work lost on `main`'s documents.** Thirty documents made and saved by the base (apart and joined; with and without later steps), opened on the trial: where the base was at the hand place, the trial's body the same to the bit (volume, area, centre, the sentence); where the base was silently elsewhere, the trial at the hand place or failed in `main`'s words, and what a person is told. Saved again by the trial: the file's bytes. The same thirty saved by the trial and opened on the base: they open, and the bytes are those the base writes for the same commands.
7. **In the window (rule 5).** Hidden windows of the trial and of the base. Two 10 mm bosses 15 mm apart by a Linear Pattern, the spacing closed to 10 mm; a Hole on the top of copy 2: the marker, the X and Y fields and the Centre action before it is made, and where it is built (10.000 by the engineer's figure; yours by hand); then with two edges; then a Radial Hole on two joined cylinders (the guide's span, From end, Other end). On the base: what was shown and what was built. **While the measure on the copy alone is still out:** what is shown, and if the feature is accepted in that moment, whether what is built is what was shown. Undo, Redo, saved and reopened. The UI thread builds nothing: read where `solo_face_for_pick` and `solo_face_for_hit` are called and say on which thread.
8. **The take-outs,** each alone, restored after: the engineer's four (the measure on the instance alone; a placed tool that meets nothing; an edge the instance does not have; the check of rule 3 on the body as built), and four of your own: `needs_solo_pick` answering no; the recorded tool of a Rib; the pieces kept after an added body is replayed; the app's cache of the measure keyed on a stale mesh. For each: which test is red, with its panic line; restored, green. Say plainly which take-out no test catches.
9. **Nothing else moves.** Fifty tracked parts of your choosing, with every part that has a Pattern or a Mirror: the same on both trees to the bit (volume, area, centre, route, sentence). The model's `copy_frames` (with its two ignored tests, once), `copykept`, `removealone1` and `every_tracked_part_round_trips`; `tools/gate/volumes.sh`; the demos that use a Pattern or a Mirror, with `tools/gate/demos.sh`. The engine's and the model's whole crates are the node's.
10. **Cost.** In CPU time and not on the clock: twenty tracked parts on both trees; the part of twenty joined copies with one, three and ten picks; what an exact `Mesh` now carries (`prepared_source`, `whole_tools`) on a part with no repeat and on one with twenty copies, in bytes or in counts.
11. **Can the code be kept.** Read `names/frames/solo.rs` and the changes of `exact/recipe.rs`, `exact.rs`, `bindings.rs`, `hole_placement.rs`, `radial_hole.rs` and the app's `finish/`. Is rule 2 one rule over `Solid`'s variants with no wildcard arm, or a list of cases? Does anything ask where a feature sits (the engineer skips a tool whose box does not meet the instance's box: is that only a shortcut for a Boolean that would take nothing)? Every tolerance in the matching of edges and openings: named, and does it follow the part's size? Does the trigger leave out any face that another instance changed? **The seam:** read `2960ac710` and the guard it got past. Does the app now compare or read the meaning of a pick's name, or hold an opaque key? Say whether the guard was right to be red. Any tracing or trial switch left; any file too tangled to change.
12. **For the changelog.** The engineer's example built by you on both trees (the Hole on copy 2 of two bosses, the spacing closed from 15 to 10 mm), and each of the three limits shown once, with the sentence a person reads.

## Rules

- Every cargo command with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, in the foreground. A program you write to measure keeps to four threads; every loop has a bound and every probe a CPU limit.
- An exact build is asked with `MeshEngine::build_within` and 120 s of CPU.
- The count before any run of the app's tests, read in a call of its own:

```sh
ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'
```

  Start one only on a count of 0 or 1; otherwise wait and count again, and go on with the items that need no such run meanwhile.
- The app is started only hidden: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, and `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own. It is stopped with the remote client's `quit`, never with a signal: no `kill` and no `pkill` in any form, and no window script under `timeout`. The program has no `--help`: started with it, with an unknown flag or with nothing, it opens a real window on the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document that has no path: they open the system's dialog on the owner's screen.
- A test or a probe takes its temporary folder from `TempPlace`, never from `/tmp`.
- `patch` is an alias that fetches from the network in this shell: use `git apply`. Use `/usr/bin/grep`, `/bin/cp`, `/bin/rm`, `/bin/mv` and `/usr/bin/diff` by their full paths. No web request of any kind.
- Touch no process you did not start. The owner may have windows of the same program open.
- A probe that must be compiled inside a crate may be an untracked file in a worktree; copy it into your folder and remove it at the end. A saved document in your folder is named `.solid.unchecked`. Leave both worktrees clean at their heads.

## The report

Your last message, whole, and the same text as `report.md` in your folder, written as you go. The verdict first. Then each finding with the smallest document that shows it, what both trees show and the place by hand. Then the list apart (the base's own faults). Then items 1 to 12 in order with their counts, each take-out with its panic line, every run with its start from `date`, exit, counts and seconds, every window with how it was ended, the probes you did not run and why, and that both worktrees are clean at their heads and nothing of yours is running.
