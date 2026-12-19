# fieldundo1, stage 2: a field's Undo belongs to one visit (the repair), 2026-12-18

For the engineer who measured stage 1
(`docs/notes/2026-12-18/fieldundo1-stage1-report-opus.md`; decision N-457 in
`docs/DECISIONS.md` of the main checkout). Same worktree
(`/Users/edwardtan/git/solid-new/.worktrees/new/runE`, branch `fieldundo1`),
same report folder
(`/private/tmp/claude-501/s/283008210176/scratchpad/opus/fieldundo1/`), same
rules of the road (`.worktrees/keep/common-rules.md`). Now you change source
and commit, on `fieldundo1`, as you go.

## The ruling: law U

**A field's Undo and Redo reach only what was typed in the present visit of
the present binding.**

- **(a)** A visit of a field begins when the focus comes to it while it
  holds no draft. Before the first key of the visit reaches the field, its
  history is empty, however the focus came.
- **(b)** An exit that takes the field's text ends the visit. After it the
  history is empty, also when the focus stays in the field (Save, Cmd+S).
- **(c)** A field given to another binding (another row, another meaning)
  has an empty history, also when its text happens to be the same.
- **(d)** Inside a visit nothing changes: Undo and Redo of what was typed
  there, the caret, the selection, a composition.
- **(e)** A refused draft is the same visit: it keeps its history when the
  focus is given back to it.
- **(f)** The break itself emits no `Changed`, marks nothing as edited and
  writes nothing.

The method is your recommended one (`set_text` with the field's own text,
platform `text_input.rs:3149`, at every exit in `end_panel_input` and at a
visit's start), with the three things below. Not (A), (B), (C); (D) (a
field's Undo that finds nothing goes to the document's) is a change of
behaviour for another day and is listed, not built.

## 1. Measure first, before any source change

Write each table into your folder and into `progress.md`, then go on unless
a stop rule below says otherwise.

- **(i) A binding that changes under the focus.** From the code, list
  everything that makes a field show another row or another meaning (a
  `publish_panel_text` with a `Binding` other than the one the key had).
  For each, whether the focus can stay in the field while it happens. A
  cell for each that can: type and erase in the field, change the binding
  without leaving, Cmd+Z, exit; what is written. **(c) is built, at the
  publish, only if a cell reaches it**; if none does, say why from the list
  and build nothing for (c): (a) already covers a row reached by leaving.
- **(ii) The ways the focus arrives.** From the code: a click, Tab and
  Shift+Tab, every `set_key_focus` on a text field under `app/src` (I see
  `commands/picking.rs:478`, `deferred_input.rs:536` and `:556`,
  `dimension_edit.rs:400`, `disk/recovery.rs:152`, `edit_gate.rs:282`; the
  list is the code's, not this sentence's), the accessibility focus, the
  remote's. One cross-visit cell for each way: type and erase, leave, come
  back that way, Cmd+Z, exit.
- **(iii) The fields the door does not hold.** Every text field the app
  declares, from its declarations; which are published with a binding and
  which are not (`sketch_size`, the read-only placement fields of
  `refresh.rs:1236`, `feature_pick_*`, `copy_direction`, the recovery's
  field, whatever else there is). For each whose text is ever taken by the
  app: the stage 1 cell (type, exit, come back, Cmd+Z, exit) and the
  cross-visit cell. Count those that write what nobody typed.

## 2. Where it is decided

At the door (`dispatch_panel_event`), so that **no key reaches a focused
field of `panel_text.texts` whose visit the door has not opened**. Not at
the places that give the focus: they are many and a new one would be
missed; the door sees every key. The trap to hold with a cell: a visit that
ends by the focus leaving and coming back with no key between (the door's
present loop runs only for text events, so it does not see the leaving).

## 3. The table that holds it

Generated from the lists that define the class, on real documents:

- every field of every kind in `rows()` (every field, not the first
  fractional one), the Section's fields, the sketch pattern's, a
  dimension's Value by both routes;
- by every exit (`FieldExit`'s variants, Save, Cmd+S);
- by what follows: Undo once, Undo to the end, Undo then Redo, Redo alone;
- by the next exit (every exit);
- the cross-visit cells by the ways of (ii), the cross-row cell, the cells
  of (i) if any, and of (iii) if any is repaired.

Each cell asserts that the saved bytes are the bytes after the first exit.
At least one kind asserts what was built against a hand figure: a Box whose
side is typed (the volume is the product), and your Angle document if its
three volumes (48,000, 72,000, 35,854.874 mm³) can be said by hand in the
test; if they cannot, say so and leave it to the Box.

Controls, which pass before and after: inside one visit, "1" then Cmd+Z
writes nothing, and "11", Cmd+Z, Cmd+Shift+Z writes 11 (d); a refused draft
undoes its own typing after the focus is given back (e); the break sends no
`Changed` and a field that was only visited is not written (f); the caret
and the selection after arriving by a click and by Tab are what they were
before the change; text put by the accessibility `SET_VALUE` and
`REPLACE_TEXT` is written as before (the demo scripts type that way).

A composition still open at Save: what is written on the branch before your
change and after. If it differs, that is a stop.

## Take-outs (each shown red on content, then restored)

The break at an exit removed (the exit cells; with only Save's part of it
removed, the Save cells); the break at a visit's start removed (the
cross-visit cells); the door's sight of the focus leaving removed (the
trap's cell); (c) if built; a second place that inserts into
`panel_text.texts` added (the source check).

## Stop and report instead of deciding

- a change in the platform seems needed (it is read-only);
- the break changes what any exit writes when the shown text was typed in
  that visit;
- a field of (iii) needs more than the same helper at its own exit: leave
  it, list it, and say so first in the hand-back;
- anything outside `app/` and `CHANGELOG.md` would change.

## Runs you owe (four threads each: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`)

- `cargo test --release --offline -p solid -- field_numbers:: fields:: edit_gate:: bar_answers::`
  and your own table;
- the guards: `-- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`;
- `tools/gate/demos.sh` (34);
- hidden private windows for the two reproductions of stage 1 and one cell
  of each new kind, each ended with the remote client's `quit`.

Not yours: the app's whole crate on the head merged with `main` (the
architect's, on the node), the volumes (no engine or model change).

## The changelog (on the branch)

What a person sees: Cmd+Z in a field one has come back to no longer brings
back an older text that the next Return then wrote as if it had been typed
(a rounded number in place of the stored one; a text erased in another
row). Under the known problems: Cmd+Z in a field with nothing to undo does
nothing; the document's Undo is the toolbar's, or Cmd+Z outside a field.

## The base

`fieldundo1` stands on the trial merge of `finishsay1` with `main`
(`1fb6c961`). `finishsay1`'s whole run is on the node now; if it comes back
red and `finishsay1` changes, you will be told. Merge nothing yourself.

## Hand back

Your last message is the report (a write of `report.md` may be refused; the
tables go in your folder). First line "Repaired:" with the counts, or
"Stopped:" with the rule. Then: the three tables of 1; where the break is
and why no key can pass it; the table's counts; each take-out with its
panic line; the controls; the runs (exit, passed, failed, ignored,
seconds); the windows started and that each ended with `quit`; every probe
you did not run; `git log --oneline` of your commits and `git status
--short` (empty). Times from `date`.
