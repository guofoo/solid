# Review CD of fieldundo1 (`91774552`): the brief, 2026-12-19 (decision N-481)

You are a reviewer on a Rust CAD application (`solid`, on Makepad). You
wrote none of this code and start without its author's context. The author
was an engineer of another kind. Read the common rules first:
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.

## Where

- The branch: `fieldundo1` at `91774552`: nine commits on `1fb6c961`
  (another branch's trial merge with `main`, which it stands on):
  `8c2301c5`, `00c25fe0`, `0220d4d0`, `bc323b4b`, `524d66be`, `6486a8d2`
  (stage 2) and `24de66fb`, `6063f0ec`, `91774552` (stage 3). Source
  changed: `app/src/panel_text.rs` (the rule), and `app/src/deferred_input.rs`
  and `app/src/inspect_view.rs` (a parameter); the rest is tests, a source
  guard in `app/src/tests/sources.rs`, and `CHANGELOG.md`.
- The worktree for the read:
  `/Users/edwardtan/git/solid-new/.worktrees/new/runE` (the author is idle;
  it has a release build). You change no source there: a probe is a file
  in your folder or a test put in and taken out again; `git status --short`
  is empty when you finish; you commit nothing.
- Your folder:
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-fieldundo1/`.
  A private copy of the branch or of its base for a take-out goes there
  (`git archive`), with its own `target`.
- The author's reports:
  `/Users/edwardtan/git/solid-new/docs/notes/2026-12-18/fieldundo1-stage1-report-opus.md`
  (the measurement), `fieldundo1-stage2-report-opus.md`,
  `fieldundo1-stage3-report-opus.md`; its logs in
  `/private/tmp/claude-501/s/283008210176/scratchpad/opus/fieldundo1/`.

## What the branch does

The fault (on `main`): a text field's Undo outlived the exit that took its
text and the visit it was typed in; Cmd+Z brought back an old text, the
app took it for typing, and the next Return, Tab, click or Cmd+S wrote a
number nobody typed (an Angle stored as 359.9999996 and changed to 11 came
back as 360.0; a part of 72,000 mm3 where 48,000 stood).

**Law U** (decisions N-457, N-468): a field's Undo and Redo reach only
what was typed in the present visit of the present binding. (a) A visit
begins when the focus comes to a field that holds no draft; before its
first key the history is empty, however the focus came. (b) An exit that
takes the text ends the visit; the history is empty after it, also when
the focus stays (Save). (c) A field given to another binding has an empty
history. (d) Inside a visit nothing changes. (e) A refused draft is the
same visit and keeps its history. (f) The break sends no `Changed`, marks
nothing edited and writes nothing. (g) A text field the panel's texts do
not hold is under the same law, at the same door, from one list
(`panel_text::UNHELD`), and a source guard holds that every text field
the window declares is either published with a binding or in that list.

The method is in the app alone (the platform is not changed): the field's
own text is set again at every exit (`end_panel_input`) and at a visit's
start (`open_panel_visit`), which empties the platform field's history.

## The test of this read

Clean means: no loss of work, and no wrong part or number that the base
does not have. Known and not this branch's: on the base `1fb6c961` three
tests of the app's crate (`editor_entry::tests::endings::` and one in the
bar's answers) are red for a reason repaired on another branch (N-461);
if you meet them, name them and go on.

## What to do

1. **Replay the fault by hand**, in hidden private windows, on the base
   and on the head: the Angle above; a Box's X typed and erased in one
   row, then Cmd+Z in another row's visit of the same field; each rounded
   kind by Return, Tab, a click away and Cmd+S; the two form fields of
   stage 3 (a Fillet's Radius and its Count; the sketch bar's size). The
   saved file's number against what was typed.
2. **Put each part back out** (your own edits, a private copy): the break
   at the exit; the break at a visit's start; the break when the binding
   changes under the focus; `UNHELD` emptied; one field left out of both
   places. The tests fail on content.
3. **One step to the side: the architect's probes.**
   - (a) **Undo inside a visit still works**, for every kind of field:
     type, Cmd+Z, Cmd+Shift+Z, select all and type, paste, cut, a
     composed character. And after a refused draft (law (e)). The author
     found that a value refused on Return in a form's field stays in the
     field while the focus goes, and that the next visit starts empty
     (listed "Still open"): what does a person see and can they lose what
     they typed?
   - (b) **Cmd+Z with an empty history.** With the focus in a field whose
     history the door has just emptied, what does Cmd+Z do on the head and
     on the base: nothing, or the document's own Undo? A Cmd+Z that now
     takes back the last feature where it took back typing before, with no
     word, is a finding; say whether Redo brings it back.
   - (c) **The break writes nothing (law (f)).** Open a saved part, give
     the focus to every field by every way and take it away, type nothing:
     no star, no Undo step in the document, the file's bytes unchanged
     until Save and the same after Save.
   - (d) **Ways the focus moves that are not the door's**: the window
     loses and gets back the application's focus with a draft in a field;
     a prompt opens over a focused field and closes; Tab through a
     disabled field; the panel changes kind under the focus (Edit Sketch,
     a driving dimension); an accessibility replacement or a replay after
     a solve arrives in the middle of typing. A draft is neither lost nor
     written twice, and its Undo is its own.
   - (e) **Fields that are in the texts at times** (`copy_*`, the
     placement fields): the moment a field passes from one loop of the
     door to the other while it has the focus (a row begins to be edited
     with the focus in its Count). One visit, one break, no draft lost.
   - (f) **The guard.** `every_text_field_is_published_or_in_the_door_list`
     reads the source. Find a declaration it does not see: a second
     template name, a field declared in another file's script block, a
     field inside a nested widget, a name built at run time. Each way that
     passes the guard with a field in neither place.
   - (g) **Cost.** The door looks up 15 more fields each time it runs. How
     often does it run while a person types and drags, and what does a
     long run of keys cost before and after, in CPU or in counts (not the
     clock)?
   - (h) **The name for a copy** (`conflict_name`): the author's cells use
     the harness. Do not press Save As, Open, Import or an Export in any
     window, hidden or not (they open the system's own dialog on the
     owner's screen). Read the cells and say what they hold and what they
     cannot.
4. **The changelog entry**: each sentence true on the build.
5. **Runs** (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; offline;
   release; no deadline on any run):
   `cargo test --release --offline -p solid -- field_numbers:: fields:: edit_gate:: bar_answers:: picking:: recovery:: deferred_input::`;
   the guards, all seven:
   `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`.
   The app's whole crate, the volumes and the demos on the head merged
   with `main` are the architect's, on another machine.

## Rules of the road

- Hidden private windows only: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file
  path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`; each ended with the
  remote client's `quit`, never `kill` or `pkill`. **The `solid` binary has
  no `--help`: `solid --help`, a bare `solid` or an unknown flag opens a
  real window on the owner's screen.** Never press Open, Import STEP, Save
  As or an Export, and never Save a document that has no path.
- No short bare words as commands (the shell has about 550 aliases): `git
  apply` or `/usr/bin/patch` (never a bare `patch`), `/bin/cp`, `/bin/mv`,
  `/bin/rm`, `/bin/mkdir`; `command cargo`.
- A run of more than a minute is one you can stop. No wait on the clock.
- Nothing under `vendor/` is changed by you. Local only: nothing is pushed.

## Hand back

Write `report.md` in your folder, and make your last message the same
text. The first line ("Clean" or "Not clean" and why, in one sentence);
the findings, each with its document, its steps, what was typed and what
was written, and whether the base has it; what held; the take-outs with
their panic lines; the probes (a) to (h) one by one; the runs (exit,
passed, failed, ignored, seconds); the windows started and that each
ended with `quit`; **every probe you did not run**; `git status --short`
(empty). Times from `date`.
