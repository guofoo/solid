# Review CT: fieldundo1 round 7, the read in hidden windows, 2026-12-20 (decisions N-618, N-625, N-626)

Your window pass this morning found nine places where `main` gives a
person their earlier entry back and the branch did not (F1 to F9).
Round 7 went to a fresh engineer, briefed from your report and review
CD's two. It is in: seven commits on `fieldundo1`, `c11e1b9d..6336528c`,
with `main` merged in. Its report:
`docs/notes/2026-12-20/fieldundo1-round7-report-codex.md` in the shared
checkout. Read it after you have your own figures for F1 to F9, not
before.

## What the round says of itself (to be tried, not believed)

- A table built from the lists of fields, gate inputs, tools, copy and
  relation commands, driven through the real Undo, a retry and the
  saved document: 147 cases where the earlier entry comes back on
  `main`. On the branch before the repair (`ac506024`) 70 came back
  and **77 were lost**; on the head all 147 come back. The 77 hold
  your nine and review CD's three, and more of the same kind that
  nobody had named: a first click with a bad Size on five tools, and
  twenty after Save or Cmd+S with a valid draft not yet applied in an
  open form.
- 23 departures without a submission (Tab, Fit, the tree, toolbar
  Undo, the first pick of Select and Dimension, fourteen gate
  inputs): the head ends all 23 visits as `main` does.
- Thirteen routes by which a field's text leaves, 39 endings: 36 now
  answer in code and three end by the widget or the form's life. A
  source guard follows every module declaration.
- 22 take-outs, each red. 639 tests of the modules it touched passed,
  one ignored by design (`law_u_e_the_asks_refused_text_keeps_its_visit`:
  the 56 losses inside the dimension ask are open under N-616 and are
  not this round's).
- **It opened no window** (its sandbox does not allow one) and ran no
  whole crate. One thing it says about a window is yours to check:
  "toolbar Undo followed by gated Line Return revived 7 on the old
  branch. CT saw 9 in the window. Head keeps 9 and saves the end at
  (−52.512, −55.008)."

## Where

- the trial: `.worktrees/new/trialC` at `2427ee47` (`main` `1f4791e6`
  with `fieldundo1` `6336528c`; no conflict; 25 files, all under
  `app/` but the changelog);
- `main`: `.worktrees/new/trialB` at `1f4791e6`.

Both need a build (`main` gained two batches since your pass).

## The read

1. **F1 to F9 again, in hidden windows on both builds**, with the keys
   and clicks of your report, each to its saved file: the text after
   Undo, the sentence in the status line, the figure in the file.
   The hand figures you recorded on `main` are the measure (F1 a
   7 mm line ending at (6.261, 3.130); F2 Fillet radius 7 and Offset
   radii 4 and 11; F3 the 7 mm end near (−54.176, −56.117) and
   radius 11; F4 diameter 7; F5 30 × 20; F6 width 7; F7 to F9 as in
   your report).
2. **Put each repair back** and see its test fail: at least the five
   answers that hold your nine (the drawing click's refusal, the
   pick's refusal, the command's refusal, the gate's answers for a
   click, a pick and a command) and one of your own choosing, each
   alone, restored after each, with the panic line. The table is
   `app/src/refresh/tests/field_numbers/intent/operations/visits/unheld/outcomes.rs`
   (`law_u_h_drawing`, `_picks`, `_support`, `_input_kinds`,
   `_other_pick_commands`, `_save`, `_open_forms`, `_forms`,
   `_departures`, `_row`) and two tests in
   `app/src/dimensions/ask_ends/undo.rs`.
3. **One step to the side, in the window**, where the table drives a
   widget and not a person's hands: the twenty Save cases (a document
   that has a path; Save and Cmd+S with a valid draft in an open
   Fillet, Linear Pattern and Row form, then Undo and what the file
   holds); the first click with `abc` in Size on Line, Circle,
   Rectangle, Centre Rectangle and Slot; the toolbar's Undo and then
   a gated Line by Return (the sentence quoted above); a second press
   after a field has been left ("a later press cannot claim an
   earlier departure"); two fields edited in turn, the first refused.
   And the other way round: does anything now keep a text it should
   have let go (a refusal that stays after the tool has changed, a
   Size that comes back in another sketch)?
4. **The changelog entry, sentence by sentence**, as in your step 4:
   the round rewrote it (simple departure; refusal of the last edited
   field including an ignored Size; Save leaving an open form out of
   the file; "Radius 3 stays 3"; Spacing "oops").
5. Anything a person loses or reads wrong that you meet on the way.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in front of
every cargo command, one at a time, in the foreground.

- The app's tests by filter or exact name only: `law_u_h_`, and the
  seven guards
  (`tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`).
  No whole crate: the batch's whole run is made on another machine
  before the merge. **Before every run of the app's test binary**
  read
  `ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`,
  start only while it prints 0 or 1, and write the count you read
  beside the run. An engineer and another reviewer are in the app's
  tests this hour.
- Windows: hidden only (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file
  path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`), ended with
  the remote client's `quit`, never `kill` or `pkill`. `solid` has no
  `--help`: `solid --help`, `solid` alone or an unknown flag opens a
  real window on the owner's screen. Never press Open, Import STEP,
  Save As, Export STL or Export STEP, and never Save a document that
  has no path.
- Nothing is committed in either worktree; both are clean at the end.

## Hand back

Your last message is the report and its only copy. First line "Clean"
or "Not clean" (a review is clean when it confirms no loss of work
and no wrong part or number). Then findings, most serious first, each
with the keys and clicks, what each build did and what is right; F1
to F9 as a table (main, trial, hand); the take-outs with their panic
lines; the changelog's sentences, true or not; every run with exit,
passed, failed, ignored, seconds and the count you read; the windows
you opened and that each was ended by `quit`; every probe you did not
make; `git status --short` of both worktrees.
