# finishsay1, after stage 2: the merge with main, law N, the bar's late answer (message to the same Codex engineer), 2026-12-15

Your stage 2 is in: laws F and H are built and your runs are green. Three things remain
on this branch before its review. Read first, in the main checkout
(`/Users/edwardtan/git/solid-new`), decision **N-387** in `docs/DECISIONS.md` (it rules
all three), then N-374 and N-380 for the third.

Branch `finishsay1`, worktree `/Users/edwardtan/git/solid-new/.worktrees/new/port1`, your
head `43aa6563`. Each of the three is commits of its own, in this order.

## 1. Merge `main`

`main` has gained two branches since your base (`fc9d1bb9`): the gate of Edit Sketch
(`editwait1`: `app/src/edit_gate.rs` and its tables, the deferred input, the doors every
edit of an open sketch passes) and the names of a Loft's sides with the words for a pick
on a copy (`loftnames1`: `crates/engine/src/pick_words.rs`, `app/src/patterns.rs`, a
guard `app/src/tests/copy_words.rs`). `git merge main` conflicts in one file,
`app/src/tests/sources.rs` (the guards' tables: both sides added rows); five others merge
by themselves (`CHANGELOG.md`, `app/src/deferred_input.rs`, `dimensions.rs`, `fields.rs`,
`patterns.rs`, `sketch_ui.rs`). Resolve it with **no side's row or test dropped**; read
the five that merged by themselves where your change and theirs touch the same function
(the deferred input above all: your "remembers a rebuild through replay" beside the
gate's held input). In the changelog both pieces of "v0.34.6 (in work, untagged)" stay
whole. A conflict of substance you cannot settle from the two sides: stop and say what
the other side is.

## 2. Law N: the number, narrowed

N-372 told you "a number that is not zero is never shown as 0: one place, the
formatter". You built that, and your own whole run showed what it costs. The ruling was
too wide, and N-387 narrows it. This is not a fault of yours.

**(a) A number a person gave** (typed in a field, stored in the file) is shown by
`field_number`: the shortest text that reads back as the stored number, 0 only for 0.
Keep what you did there. Every sentence that repeats a stored value takes it from
`field_number`: the three receipts of a Linear Pattern's spacing (axis, picked edge,
cylinder) among them, and any other receipt you find that repeats a typed value through
`show_number`.

**(b) A reading the program computed** (a measure, a run's length, an area, a mass, a
centre, a coordinate after a projection or a change of frame) is shown by `show_number`:
three decimals, as on `main`; where three decimals would say 0, up to six, trimmed;
**a magnitude under 0.000001 is 0** (`solid_engine::SMALLEST_LENGTH`: the model does not
tell such a value from zero, so the window does not). Never "-0". No scientific notation
from `show_number`, and it no longer calls `drill_measure`. `computed_component` and
`computed_pair` go: no call site carries a scale.

What follows from it:
- `measurement/tests.rs`: `overlapping_coplanar_faces_touch_regardless_of_where_each_was_clicked`
  has its name and its expectation back exactly as on `main` (a face 1e-10 mm off reads
  "0 mm … Faces parallel, 0 mm apart"). It is a review's probe of 2026-12-02 and is not
  rewritten.
- Your two cases stay, as cases of (b), and pass without a scale: the centred Hole's
  offset "0" for -3.673940397e-16, and "Point 2 at (-12, 0)".
- The two flat sketches keep "0.00011 mm²" and "0.000003 mm²".
- `fields/tests.rs`: the formatter's own cases at 0.0000005 (0), 0.000001, 0.0004 and
  0.0005, both signs; `show_number(-0.0001)` is "-0.0001"; the loop over
  `f64::from_bits(1)` and 1e-20 belongs to `field_number`, not to `show_number`.
- Every other expectation of an existing test that you changed for the number goes back
  to `main`'s unless (a) or (b) changes it: list each one you keep changed, with which.
- **Held by a table:** the fields' table already walks every numeric field of the
  features' forms. For each, at the smallest value the field takes, the value is read
  back whole in the field, in its receipt, in its row's caption and in Properties, where
  each of those repeats it. If that needs more than the table's list gives, hold the
  three pattern receipts and say what is missing.
- The engine's `drill_measure` and a Hole's own report are not touched.
- Demos: none should change. `git diff main -- demos` stays empty.

Red first where it can be: the cases of (b) fail on your head `43aa6563`. Taken out
(the floor removed; a pattern's receipt back on `show_number`), each fails on content.

## 3. The bar's late answer: measure, then repair if it is one cause

Two sightings:
- **On a node** (decision N-374), once in five runs of the app's whole crate:
  `finish::reach_table::all_three_failures_stay_on_the_bar_after_the_stack_chamfer`
  (`app/src/finish/reach_table.rs`, about line 459) read the bar as
  "… Fillet 2 failed. … Showing Box 2. Fillet 3 failed. The edge is no longer at the
  stored point. Pick it again. Fillet 4 failed. The edge is no longer at the stored
  point. Pick it again": without "Showing Box 3" and "Showing Box 4". By
  `app/src/health.rs` those words need the part's history; the test's wait
  (`w.settle("Chamfer 1 and the build of the three failed parts")`) does not name it.
- **Review BE's sixth read of `loftnames1`** (decision N-380;
  `docs/notes/2026-12-15/review-be-loftnames1-sixth-read-report.md`, line 86): on a
  hidden window "Checking the input to Chamfer 1" stayed on the bar while Properties
  already gave the final failure, until the row was selected again.

**Measure first, change nothing:** which answer arrives after the bar's sentence is
written, in each sighting; what writes the bar again when an answer arrives, and what
does not; whether it is one cause. Make it happen on purpose (your tests hold and
release the display's answer: hold the history's, release it late). Say what a person
sees and for how long.

**Then, if it is one cause, the law: no sentence on the bar that waits for an answer
outlives that answer.** By construction: the one place that publishes the bar's sentence
hears every answer that sentence depends on, from a closed list of what a sentence can
wait for. A test that fails with the repair out; the node's test waits for what it
reads and names it. No sleep, no shorter deadline (the rules).

**Timebox.** If the measurement does not find the cause, or the repair would reach into
the visit or the worker's replies (law R's ground, `retry1`), stop there: report what
you saw, change nothing for this piece, and it leaves this branch for the changelog's
known problems.

## Runs, at your final head

Each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, release, as tasks you can
stop, each waited for: the build; your tables and the bar's
(`cargo test --release --offline -p solid -- bar_answers:: bar_fit:: bar_history:: finish::`);
`cargo test --release --offline -p solid -- fields:: measurement:: mass_properties:: edit_gate:: deferred_input:: patterns:: dimensions::`;
the source guards
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
the engine's whole crate; `tools/gate/volumes.sh`; `tools/gate/demos.sh`; your hidden
replays, and on hidden windows the pattern's receipt at 0.000001, a centred Hole's
offset, and a measure of two parallel faces of a box turned 90° about Z (the angle and
the gap read 0).
**Not yours this time: the app's whole crate.** The architect runs it at your final head
on another machine.

## The app, as before

The binary has no `--help`; `solid --help`, `solid` alone or an unknown flag opens a real
window on the owner's screen. Start it only hidden (`MAKEPAD_HIDE_WINDOWS=1`) with
`--remote`, a file path and private `SOLID_DATA_DIR`/`SOLID_LOCK_DIR`; end it with the
remote client's `quit`, never `kill`; never Open, Import STEP, Save As, Export STL or
Export STEP. `patch` and many short words are aliases in this shell: `git apply` or
`/usr/bin/patch`, full paths for `/bin/cp` and `/bin/mv`. Nothing under `vendor/`;
nothing pushed.

## Hand back

Append the report to
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/report3.md`, and your
last message in full: the final head and commits; the merge (how the conflict was
settled, what you read in the files that merged by themselves); law N (the formatter,
each receipt moved to `field_number`, each expectation back to `main`'s, each kept
changed and why, the table); the late answer (the measurement whole; the repair or the
stop); each take-out; each run's command, passed, failed, ignored, seconds; what you did
not run; the tree clean, every hidden window ended with `quit` and seen gone, nothing of
yours running.
