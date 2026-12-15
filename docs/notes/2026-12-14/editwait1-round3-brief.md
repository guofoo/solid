# editwait1, round 3: the brief (to a fresh Opus engineer), 2026-12-14

You are an engineer on Solid, a 3D CAD application in Rust on Makepad. You take over one
branch, `editwait1`, from the engineer who wrote it, for its third round. You have not
seen its code. You commit on the branch; you do not merge.

    worktree: /Users/edwardtan/git/solid-new/.worktrees/v016   (branch `editwait1`, head `1cad8f46`, clean)
    your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/editwait3   (make it)

The rules of the house are in
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`. Read them first; every
line binds you. Three of your own. **The binary has no `--help`: `solid --help`, `solid`
alone or any flag it does not know opens a real window on the owner's screen.** The app
is started only hidden: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<yours> SOLID_LOCK_DIR=<yours>
<worktree>/target/release/solid --remote <a file path>`, driven with that build's own
`target/release/solid-remote <pid> ...`, ended with its `quit` and seen gone with pgrep;
never `kill` or `pkill`. **Never Open, Import STEP, Save As, Export STL or Export STEP,
and never Save on a document without a path.** And every cargo command and gate script
has `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in its environment; a run of more than a
minute is a background task you can stop.

## What the branch is, and where it stands

A sketch that follows edges of the part is solved against the part by the display worker.
Until that answer has arrived for the part as it now is, the editor's pose is not the
part's, and on `main` an edit made then writes wrong numbers into the file. `editwait1`
closes a gate on the editor's input until the answer is in hand (`app/src/edit_gate.rs`,
its table in `app/src/edit_gate/tests.rs`, the state in `app/src/combine.rs`). Two
rounds are built and two reviews have read it. What the gate keeps out, it keeps out;
what is wrong is what a **refused** input leaves behind.

Read, in `/Users/edwardtan/git/solid-new/`:
- `docs/DECISIONS.md`: N-331 (the five laws, at its end), N-343 (the first review), and
  **N-348 (this round: the law, the three mechanisms, where the gate stands)**; N-101
  (what a clean review is), N-342 (the whole run of the app's crate);
- `docs/notes/2026-12-14/review-bh-editwait1-second-read.md`: **the reviewer's report.
  It is your brief's ground**: each finding with its steps, its figures and the lines of
  code where it happens. Its scripts, outputs and tables are in
  `docs/notes/2026-12-14/review-bh-evidence/second-read/`, and whole, with every window's
  folder, in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-editwait1/second/`
  (read and copy from there; change nothing in it);
- for the history, as far as you need it: `editwait1-brief.md`,
  `editwait1-handback-opus.md`, `review-bh-editwait1.md`, `editwait1-round2-message.md`,
  `editwait1-round2-handback-opus.md` in the same notes folder.

## The law (N-348), in the form your tests assert

While the gate is closed, an input that would change the sketch, now or by completing a
command that is waiting for it, is **refused whole and first**, with the one sentence.
Then two things are true:

- **(a) Nothing in hand has changed:** the file as Save would write it; the selection
  and a command's gathered picks; the tool and its draft; the size typed in the bar; a
  Properties field's typed text and the focus; and what the next click will be taken as.
- **(b) The same input, given again after the answer, writes byte for byte the file of
  a control** in which that input was given once, after the answer, and no refusal ever
  happened.

## Why two rounds did not end it, and what changes

The gate is asked at nine doors, each at another depth. At three of them something has
already been changed when it is asked:

1. **A pick that a command is waiting for.** `sketch_pick` (`app/src/actions.rs`) and the
   view's click with Select change the selection (`select_sketch`, `pick_sketch_at`,
   `pick_source_at`, `choose_reference_at`) before `complete_sketch_pick` reaches the
   gated `apply_sketch_picks`. The refused pick stays picked: the next click after the
   answer writes the relation on both lines.
2. **A field's exit.** `commit_fields` (`app/src/commands.rs`) moves the focus, and takes
   the gate's sentence as the field's answer and refreshes the panel from the document:
   the typed 14 becomes 12 again. The same when the exit is the blur a toolbar button
   causes.
3. **The count of taps.** The view counts the refused click
   (`crates/viewport/src/view/events.rs`, `tap_count == 2`), so an immediate retry
   arrives as `double` and takes the Line's double-click path.

**So the gate is asked where an input enters the window's handling, before anything is
changed**: the view's click, pick and drag as `viewport_actions` receives them, a key in
`sketch_key`, a field's exit at the top of `commit_fields`, the size's Return, a button's
command. For that the question "would this input, in the state in hand, change the
sketch?" must be answerable without doing it: `Input::edits` already is that for most;
it gains what is missing. In particular:

- **A pick while a command gathers picks is that command's input** (a relation or
  Dimension waiting, a copy gathering, Fillet, Convert or Replace waiting for a support
  edge, a reference being chosen): refused at entry, the selection untouched. A pick
  with no command waiting is a selection and stays open.
- **A refused field exit leaves the field as it was:** its text, and the focus given
  back. Where the platform has already taken the focus (a click elsewhere), the text
  stays shown and is taken first by the next input that is taken, as its blur would have
  been; and the input that caused that blur is refused whole with it.
- **A refused click is not a tap:** the next click is a single one. In the app or in the
  viewport crate, whichever is smaller; the viewport's own tap rule must then be
  something a test can call.

The inner doors may stay as they are; none of them may be the first place the gate is
asked for an input that has already changed something.

## The table enters where the window's inputs enter

The present table sets the picks itself and passes `double: false`; that is why it could
not see findings 1 and 3. The reviewer's sweep (`second/matrix.rs`, 37 states by the
inputs, 999 cells, with `matrix.tsv` and `matrix-summary.txt`) is your start and stays
in the tree as a test (N-029), changed in one way: **every state is made, and every
input given, through the entry the window uses** (a click at a place of the view with
the tap rule the view applies, a key, a field's exit as the text input reports it, a
button with a field in hand). Each cell asserts (a) and (b). The three findings are
named cells with their hand figures:

- Horizontal waiting, a click on Line 7 refused, then Line 10 after the answer:
  Horizontal on curve 10 alone, Point 9 at (-33, 45); with Undo and with Redo; the same
  for Fix; and the retried pick for each relation, Tangent, Mirror and Fillet equal to
  its control;
- Length 1 typed 14 over 12, Return and the numpad's Enter refused, then again after the
  answer: 14 and 4200 mm3; and each of the nineteen buttons with 14 in hand equal to its
  control;
- three Line corners, the closing click refused and given again at once: nine curves and
  3675 mm3 (4275 after Redo); two corners with 19 in Size by click.

**First make the table fail on the three, on the head as it stands, and say so with the
counts.** Then repair. Then the put-backs, each mechanism out alone, failing on those
figures.

## On hidden windows, before you hand back

The reviewer's own replays against your release build, as they stand but for the path of
the binary: `solid-effect.py` (finding 1, with `body.out`), `retained.py`, `pick-aim.py`,
`paired.py`, `accurate.py`; `field-repeat.py`, `field-more.py`, `field-commands.py`;
`loss.py` and `trace-click.py` for the click. And `key-replay.py`, `rolls.out`'s script
and `seven.py`, once: the first two rounds still hold.

## Not in this round (listed; N-348)

The hover cue (on a rolled-back sketch, and under a pointer that has not moved after the
answer) is `main`'s and goes to another piece. A sketch edited on stored geometry after a
failed build above it is allowed. Do not widen the gate to them. **Stop and tell me** if
a mechanism needs a change outside `app/` and `crates/viewport/`, if the focus cannot be
given back and the text cannot be kept either, or if refusing a waiting command's pick at
entry changes anything while the gate is open.

## The changelog

The piece (under the newest entry; I move it under the next version at the merge) says
nothing is lost and a retry does the same: make that sentence true and say it of picks,
fields and clicks. Under "Still open": the cue on a rolled-back sketch and the cue under
a still pointer after the answer; a sketch under a failed build is edited on its stored
geometry.

## Runs (release, offline, four threads; count and seconds for each)

- `cargo test --release --offline -p solid -- edit_gate::` after each step;
- the guards that read the sources (the house rules give the command), `sketch_tools::`,
  `visit::tests::savehand`, `dimensions::`; the viewport's crate if you touched it;
- `git merge main` before the last runs (notes and the changelog only have moved; keep
  both sides of the changelog);
- **the app's whole crate once on your final head**, as a background task (it took the
  last engineer 3 h 15 min beside other work):
  `cargo test --release --offline -p solid --no-fail-fast`. `main` has no test known red.
- `tools/gate/demos.sh`, all of it, as it stands.

## The hand-back

Your final message, at most 400 words and its tables: the head and the commits; where
the gate is now asked, entry by entry, and what `Input` gained; the three mechanisms as
built; the table (cells, what failed before the repair); the put-backs with counts and
figures; the windows; the runs; what you did not run; the tree clean and nothing of
yours running. Keep notes as you go in your scratch folder with the shell
(`cat >> .../editwait3/notes.md <<'X' ... X`), so that nothing is lost if you are
stopped. This is the third round on one class: a law held by construction and a table
that enters at the window's entries is the whole of what is asked, and a tenth door is
not.
