# focusheld1, stage 2: the repair (to the same engineer), 2026-12-20 (decision N-633)

Your measurement is taken as you wrote it
(`docs/notes/2026-12-20/focusheld1-stage1-report-opus.md` in the
shared checkout; I read the sites you cite in `feature_dimensions.rs`,
`disk/recovery.rs`, `main.rs` and `dimensions/tool.rs` and they say
what you say). The third sighting is the one that matters most: a
feature's dimension, clicked on its label, shows its value selected
and takes no key, and Backspace deletes the body. That is the way a
person who knows SolidWorks edits a size.

## The rule (N-633)

**While the app shows a field for typing and means the next keys for
it, the field holds them: the key focus is on it, it takes text, and
a key does nothing but what the field does with it.** Until the
focus has landed no key changes the document, switches a tool, moves
the view or clears a selection.

The last clause is wider than your sentence, on purpose: on a later
showing your letters landed in the field and "f" and "w" also fired
Fit and Move.

## Stand on `ready6`

`fieldundo1`, read clean this morning and waiting for its whole run,
changes `app/src/deferred_input.rs`, `app/src/disk/recovery.rs` and
`app/src/main.rs`, which are yours too. So do not build on `main`:
**`git merge ready6`** (`496bb6c6`: `main` with the Shell and Chamfer
batch and `fieldundo1`) into `focusheld1` first. It compiles here and
its focused tests pass. If the batch changes before it merges, I
tell you which commit to take.

`fieldundo1` gave every field's exit an answer and an Undo that
reaches only the present visit (`app/src/panel_text.rs`,
`app/src/edit_gate.rs`, the table in
`app/src/refresh/tests/field_numbers/intent/operations/visits/unheld/`).
A focus that arrives a draw later must begin a visit as a click does:
its tests are yours to keep green, and a field you focus late must
not get a history from before.

## What is asked

1. **The table first** (N-103), in the app's test binary, generated
   from the code's own lists: the 28 fields of `app/src/layout.rs`,
   by each way the keys are meant to arrive (the app's own request at
   each of its sites, a click, Tab, the Return chain), on a first
   showing and on a later one, with a body selected, with a sketch
   open and a curve picked, and with nothing selected. It asserts:
   the key focus is on the field; it takes text; and each of
   Backspace, Delete, Return, Escape, Cmd+Z, Cmd+Shift+Z and the
   letters that are shortcuts (F, W, Q, E, and A in a sketch) leaves
   the document, the tool, the view and the selection as they were,
   by the saved file and the state, not by the status line alone.
   The rows you did not try in stage 1 are in it
   (`edit_gate.rs:282`, `dimensions/ask.rs:359`, `:409`, `:544`,
   `deferred_input.rs:541`, `:561`, the open-elsewhere bar,
   `param6`, `param7`, Size by Tab, the Return chain in an edited
   Row, forward Tab into `section_plane`). Commit it red, before the
   repair, so that the red rows are on the record.
2. **Causes A and B**: the field is focused after it is drawn and
   keys are held until the focus lands, by the pattern the app has
   for the ask's Value field (`dimensions/tool.rs`,
   `deferred_input.rs`), at `disk/recovery.rs` and
   `feature_dimensions.rs` and wherever else the table is red. One
   mechanism for all the sites, not a flag a site: a new field that
   is shown and focused in one step should be right without its
   author knowing this story. If that touches the ask's tables,
   touch them and keep them green.
3. **Cause C**: a click that opens a choice field's menu gives the
   field the keys as well; while the menu is open no key reaches the
   document.
4. **Cause D**: the order of the Tab stops is the platform's layout.
   You may change the three rows' layout if the window looks the
   same or better (say what changed, with a picture before and
   after from a hidden window on the real GPU backend); or leave
   the order and make the rule hold on the ▾ button: a key pressed
   there does what a button does with it and nothing else. Say
   which.
5. **Not the platform.** `/Users/edwardtan/git/mp` is read-only.
   Write the platform's part as a note of ten lines for its owner at
   the end of your report: what a caller meets, the three places you
   found, what would mend it there.
6. **The changelog**, under the current version: what a person met
   and what they meet now, in words a person who has never seen the
   code can follow, with the dimension's label as the example. If
   the Tab order stays, it is listed there as still open. I word the
   entry at the merge; what you write must be true.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in front of
every cargo command, one at a time, in the foreground.

- The table at its own commit (red, the rows named), then at the
  head (green).
- The app's test modules of every file you touch, the whole
  `unheld::` and `refresh::tests::field_numbers::` trees,
  `dimensions::`, `editor_entry::`, `deferred_input::`, and the seven
  guards
  (`tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`).
  No whole crate: the batch's whole run is made on another machine
  before the merge. **Before every run of the app's test binary**
  read
  `ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`,
  start only while it prints 0 or 1, and write the count you read
  beside the run. Two other engineers are in the app's tests today.
- **In hidden windows on your head**: the three sightings by their
  keys and clicks (the copy's name on a first and a later showing;
  a new Row's Direction by click and by Tab; the dimension's label,
  then 7, 5, Return, and the saved file holding 75), each with the
  stray keys of your stage 1, and each row of the table that was red.
- The demo scripts that pass through a dimension's label, the copy
  bar, a Row, the section's plane or a Circular Pattern's axis
  (`tools/gate/demos.sh demos/<those>.sh`; find them with
  `/usr/bin/grep`).
- A take-out for each repair, each alone: red on content, restored,
  green.

Windows, the shell and the rest as in your stage 1 brief: hidden
only, ended by `quit`, never `kill` or `pkill`; `solid` has no
`--help` (`solid --help`, `solid` alone or an unknown flag opens a
real window on the owner's screen); never Open, Import STEP, Save
As, Export STL or Export STEP; never Save a pathless document;
`/usr/bin/grep`, `/bin/cp`, `/bin/rm`; nothing pushed, installed or
fetched; no other agents; commit on `focusheld1` in `trialB` only.

## Hand back

Your last message is the report and its only copy: times from
`date`; a finding of your own first, if you have one; the table's
counts before and after (rows, red at its commit by cause, red at
the head); the mechanism in a paragraph, and why a new field gets it
without asking; what you did for C and for D; the three sightings as
they now go; the changelog's sentences; the note for the platform's
owner; every run with exit, passed, failed, ignored, seconds and the
count you read; the windows opened and ended; the take-outs with
their panic lines; what you did not run;
`git log --oneline ready6..HEAD`; `git status --short` (empty).
