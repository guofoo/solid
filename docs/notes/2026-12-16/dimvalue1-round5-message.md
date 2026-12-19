# dimvalue1, round 5: the answer comes first (message to the Codex engineer), 2026-12-16

Your round 4 (`28549000`) was read a fourth time (review BN, 1,182 hidden windows). Its
first line: **"Not clean — wrong saved number and digits applied after a click away
(law S)"**. The three findings of the third read are repaired and replay as ruled;
your ten take-outs fail on content by its hand; law K held everywhere it looked (Q
and the Pick button the same, the starters, the keypad, a paste, a reference
dimension, an angle of -3 degrees). The whole run of your head merged with `main` was
green on another machine (the app's crate 1,469 passed, 0 failed, 2 ignored; 39
volumes; 34 demos). Two faults of the wait remain, and both were there at `c71a3c8a`.

Read first, in the main checkout (`/Users/edwardtan/git/solid-new`, never edited):
- `docs/notes/2026-12-16/review-bn-dimvalue1-report4.md`: the report, whole. Findings
  1 and 2; "Other observations"; "What the tables prove", its third point above all.
- `docs/DECISIONS.md`, row N-417: the ruling this message carries out.
- The reviewer's two private tests, which fail on your head, and how it made them
  fail: `docs/notes/2026-12-16/review-bn-evidence-fourth/framed.diff` and `framed.out`
  (lines 51 to 76). Its windows:
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-dimvalue1/fourth/windows/`
  (`r4-{done,wait}-200-size-12-size-field-1320`, `r4-{late,early}-size-12-insert_end_5`,
  `{r4,base}-{early,late}-{size,value}-{row,edge}-{slow,fast}`).

Same worktree (`/Users/edwardtan/git/solid-new/.worktrees/new/trialC`, `dimvalue1` at
`28549000`), same folder; this round's report is `report-round5.md` in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/dimvalue1-r3/`.
**This is your third round on this branch. It is one clause of one law; keep to it.**

## The two findings

1. **A click in the field loses its place in the text.** 200 curves; 12 sent from
   Size and refused; a click in Size at the end of the 12, then 40 typed with no
   select-all, then Save. After the refusal: the field reads 1240 and 1240 is saved.
   During "Solving sketch": the refusal selects the whole 12 again, the 40 replaces
   it, and 40 is saved. The same at the left and in the middle (4012, 1402 against
   40); with a 5 at the end, 125 against a refused 5. The same in Value.
   `retry_ask` selects the sender's text when the refusal arrives;
   `hold_press_focus` put back where the press sent the focus and not where in the
   text it landed.
2. **A click on the tree, and the digits go back to the refused dimension.** 12 sent
   and refused; a click on the sketch's row in the tree, or on the empty part of the
   left panel; then 40 typed; Save. After the refusal: the row has the focus and
   the file keeps 42.059482. During the solve: when the refusal arrives the sender
   has the focus again with the 12 selected, the 40 goes into it, and Save writes
   40. `main` keeps 42.059482 both ways. The press's recorded target was a drawn
   area that the next frame made invalid, and the replay passes an invalid area
   (`deferred_input.rs`, about lines 542 to 546).

And one of the bar (its first "other observation"): a click on the Properties row
"Vertical: Line 1" after the refusal leaves the refusal and then the relation in the
bar; during the solve, the relation alone.

## Why these keep coming, and the rule that ends them

Round 4 recorded, for each press made during the wait, what the answer's arrival
would undo, and put it back afterwards: first the focus a field took, then the focus
the viewport took by program, then a press on the focus's own owner, then a toolbar
control by identity. Each read found the next thing a press sets that the record did
not carry: now the place in the text, and a target whose area did not survive a
frame. A list of what to put back is never whole.

**Law S (e), the answer comes first (N-417).** Whatever the order of arrival, the
result is the one of this order: the answer applied at the moment the value was
sent, then each of the person's inputs, whole, in the order they were made. So an
answer that arrives after later inputs **takes back nothing a later input has set**.
It takes the focus only if no later press took the focus or gave it up. It selects
the sender's text only if no later press or key placed a caret or a selection in
that field. It writes text only where nothing was typed since (clause (c), as
before). It always says its sentence, and where a later input also wrote the bar,
the bar is what the settled order gives (the refusal, then the relation). And a
press is whole: what it hit, the focus it took, its place in the text.

**The construction is one of two, and you say which and why.**
- **(A) The inputs wait, whole.** While an ask awaits its answer, a press is not
  given to the widgets; it is given to them after the answer is applied, as the
  event it was, so the widgets themselves take the focus, place the caret and find
  what was hit on the frame that is then drawn. Nothing is recorded and nothing is
  put back. Keys already wait this way (`hold_window_event` holds `KeyDown`,
  `TextInput` and the rest as events). If a held press cannot be given to the
  widgets later from the app (the platform's own bookkeeping of a press is made
  before the app sees it, and the platform is read-only), say what you measured.
- **(B) The answer writes last only where nobody wrote since.** The press goes to
  the widgets at once, as now; the answer's three writes (focus, selection, text)
  are each made only if no input since the send has set that thing. `retry_ask`
  stops being unconditional. What a press ends (a click away takes the text) is
  decided from the press when it replays, and does not need the sender to be given
  the focus first so that it can lose it.
- **Not a third time:** one more thing recorded for each press and put back.
  `hold_press_focus` and the `Control`/`Clear` targets go if the construction no
  longer needs them; say what was removed.

## The tables

On the unrepaired code first, red counted; then the repair.

1. **The harness draws.** The reviewer's tests failed only once a frame was drawn
   between the press and the delivery (the text's layout for the caret; the tree's
   frame for the row). A real window always draws there. The wait harness draws a
   frame after every input and before the delivery, in every row, old ones
   included; count what turns red on `28549000` from that alone.
2. **A reading has the caret.** Each reading of a pair gains the selection of each
   field (start and end). The corrections lose their Cmd-A: each is made twice, with
   select-all and without.
3. **Every kind of target, from the window's own list.** A press during the wait
   on: the sending field at its left, its middle and its right; the other field
   the same; a field that is not the ask's (Name); a tree row; the tree's empty
   part; a Properties row (a relation); a toolbar control that takes the focus and
   one that does not (Save); the canvas on nothing, on the asking label, on another
   label, on a curve; a menu opened and closed. Take the kinds from what the window
   is built of (its panels and their widget kinds), not from this list, and say
   which kinds you found that are not here. Each by sender (Size, Value, the
   canvas), by answer (refused, reached), followed by: nothing; digits; select-all
   then digits; Backspace; an arrow key then a digit; Return; Save. The pair is
   compared as now (both fields, the focus, the picks, the whole bar, the file) and
   by the new selection reading, and against a hand figure where a number is saved:
   1240, 4012, 1402, 125, 40, 42.059482.
4. **The reviewer's `framed.diff`**: both tests in, green at your head.
5. **Take-outs**, each alone, failing on content: the answer's focus made
   unconditional again; its selection; the frame drawn before delivery (the rows
   must fail without the repair, not without the frame: show the red count on
   `28549000` with the frame).

## Also

- The changelog: "You can correct a value while a large sketch is still solving"
  said as it is true after this round. Under "Still open", in a person's words,
  what the reviewer saw on `main` too and this round leaves: a second double click
  on the same label at once and then digits can leave the value unchanged; the
  wheel during a refusal can leave "Zoomed view" or the refusal in the bar; a fast
  run of Size, select-all, a value, Tab, twice, can leave the first value pending
  with "Finish the sketch first" (seen now and then; the file is not changed).
- Hidden windows at the end: both findings by the reviewer's steps on 200 curves,
  from each field, each click place, both orders: the saved numbers. Then round 4's
  once more.
- Not in this round: law K; the placement table's 195; anything `main` does the
  same.

## Runs (yours)

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported first; offline, release. The repair
is in the queue every held input passes: the same module lists as round 4, both of
them.

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid -- dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: edit_gate:: editor_entry:: deferred_input::`
- `cargo test --release --offline -p solid -- visit::`
- `cargo test --release --offline -p solid -- actions::tests:: refresh::tests::drafts:: sections::tests::`
- round 4's long filter list (the 727), again
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `cargo test --release --offline -p solid-viewport`
- `tools/gate/demos.sh` (all)

Not yours: the app's whole crate and the volumes, on your head merged with `main` on
another machine when you hand back.

## Hand back

Your last message is the report in full, the same text in `report-round5.md`: which
construction, and what you measured about the other; what was removed; each table
with what was red on `28549000`; the kinds of target you found; the take-outs with
their failing lines; the hidden windows with the saved numbers; the runs as a table
(command, exit, passed, failed, ignored, seconds); what you did not run; the tree
clean, every window ended with `quit` and seen gone, nothing of yours running. Times
from `date`.

## Rules (unchanged; the ones that bite)

- Commit on `dimvalue1` only: the tables first, red, then the repair. Nothing outside
  this worktree and your folder is changed. No push. Nothing in the model, the
  engine or under `vendor/`. The platform (`/Users/edwardtan/git/mp`) is read, never
  edited.
- The app is started only hidden and private: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a
  file path, `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of its own. The `solid` binary has no
  `--help`: `solid --help`, `solid` alone or any unknown flag opens a real window on
  the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export
  STEP, and never Save a document with no path.
- End every window with the remote client's `quit` and see it gone; never `kill` or
  `pkill`. Other `solid` processes on this machine are not yours.
- No sleep as a wait: "before the answer" is made by not delivering the answer, never
  by a clock. A run of more than a minute is a task you can stop, never detached.
- About 550 shell aliases: never type `patch` bare (`git apply` or `/usr/bin/patch`),
  no short bare word as a command or a helper's name; in zsh `"${b}:path"` and quoted
  globs.
- No web request. No installs.
