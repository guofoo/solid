# fieldundo1, stage 3: the fields the door does not hold. The brief, 2026-12-18 (decision N-468)

For the engineer of stages 1 and 2, in the same worktree
(`/Users/edwardtan/git/solid-new/.worktrees/new/runE`, branch `fieldundo1`,
head `6486a8d2`) and the same folder. The rules of stage 2 stand. Your
stage 2 report is saved as
`/Users/edwardtan/git/solid-new/docs/notes/2026-12-18/fieldundo1-stage2-report-opus.md`.

## What was ruled (N-468)

Stage 2 is taken as handed in: 0 of 23,868 cells, eight take-outs, and you
stopped at the fields outside `panel_text.texts`, as the stop rule said.
Those fields are under the same law. They are closed on this branch before
it is read by a reviewer, so that the review reads the whole class once.

**Law U (g): a field that the panel's texts do not hold is under the same
law.** `sketch_size`, `feature_pick_value`, `feature_pick_count`,
`conflict_name`, the `copy_*` fields while a row is being made, and any
other text field the app has:

- a visit begins when the focus comes to the field, and its history is
  empty before its first key, however the focus came (a click, Tab, the
  accessibility focus, the app's own `set_key_focus`);
- the one exception is (e)'s: when the app itself hands the focus back to
  the field with what was typed still in it, because it refused that text,
  it is the same visit and the draft keeps its own Undo;
- a text that is only waiting in a form (typed, not yet applied) is not a
  draft in that sense: coming back to it starts a new visit, and what was
  typed before stays in the field and can be typed over;
- (f) holds here too: the break sends no `Changed`, marks nothing edited,
  writes nothing.

**Where:** at the door, in the one place that opens a visit today
(`open_panel_visit` in `app/src/panel_text.rs`), from one list of these
fields, with a source guard beside
`one_place_puts_a_field_in_the_panels_texts`: every text field the app's
UI declares is either published through `publish_panel_text` or named in
that list, so a field added later cannot be outside both. Not chosen: a
break at each field's own exit (you measured that it changes nothing);
putting these fields into `texts` with a binding (they have no row to mean).

## Measure first, then commit

1. The list: every text field the app declares, and for each whether it
   is in `texts` (always, sometimes, never), with the file and line that
   declares it. Say how you made the list so that the guard can make it
   again.
2. For each field outside `texts`: the ways the focus comes to it, in
   particular every place where the app hands it back after a refusal
   (`commands/picking.rs`, `deferred_input.rs`, `disk/recovery.rs`,
   `edit_gate.rs` have a `set_key_focus`); and its cross-visit cells
   before any change (typed and erased, away and back by each way, then
   Cmd+Z, then the form's own exit): what is shown and what is written.
   `feature_pick_count` and `conflict_name` included this time.
3. Build the rule, then run the cells again.

**Go on without asking when all five hold; if one does not, stop, commit
nothing new, and hand back the table:**

 a. every cross-visit cell of every field in the list writes nothing that
    nobody typed in the visit;
 b. inside one visit nothing changes for these fields: typed, Cmd+Z,
    Cmd+Shift+Z, then the form's exit writes what stage 2's control (d)
    says;
 c. wherever a refusal hands the focus back to one of them, the draft
    keeps its own Undo (a cell of its own; if no such refusal exists for
    a field, say so with the line that shows it);
 d. stage 2's tables are unchanged: 23,868 cells, 0 faults, and its
    controls pass;
 e. the guards pass, the new one among them, and the new one fails when a
    text field is added to the UI and to neither place.

## Then

- The rule and its list, in a commit of its own; the tests in a commit of
  their own, generated from the list (fields by ways back by follow-ups
  by exits), asserting on what was written (a saved file, a built radius
  or size against the typed one); one cell each for `feature_pick_value`
  and `sketch_size` in a hidden window, before and after.
- Take-outs, with panic lines: the list emptied; the exception for a
  refusal dropped; a field left out of both places.
- The changelog's piece: the known problem you listed for these fields
  comes out if the table shows it gone; what is left is said.

## Runs

`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; offline; release; no
deadline on any run.
- `cargo test --release --offline -p solid -- field_numbers:: fields:: edit_gate:: bar_answers:: picking:: recovery::`
  (name the modules your cells are in if they are others)
- the guards: `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `tools/gate/demos.sh`
- The app's whole crate merged with `main`, the volumes: the architect's.

## Rules of the road, repeated

Hidden private windows only (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file
path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`), each ended with the
remote client's `quit`, never `kill` or `pkill`; **the `solid` binary has
no `--help`: `solid --help`, a bare `solid` or an unknown flag opens a
real window on the owner's screen**; never press Open, Import STEP, Save
As or an Export on a real window, never Save a document with no path. No
bare `patch`; `/bin/cp`, `/bin/mv`, `/bin/rm`, `command cargo`. A
scratch file goes into your folder, never `/tmp`. The platform checkout
is read only. Nothing is pushed.

## Hand back

Your last message is the report. First lines: whether the five conditions
held, and the count of cells before and after. Then the list; the table's
summary; what changed by file and commit; the take-outs; the runs; the
windows and that each ended with `quit`; **what you did not run**;
`git status --short` and `git log --oneline 6486a8d2..fieldundo1`. Times
from `date`.
