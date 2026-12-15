# gatefew1, stage 2: Edit Sketch opens on a checked answer (message to the same Codex engineer), 2026-12-15

Your measurement is taken, and the design with it. The ruling is decision **N-382**, the
last row of `docs/DECISIONS.md` on `main`: read it first (`git merge main` in your
worktree brings it; `main` has moved since you were cut only in `docs/`). It takes your
five laws, cuts some of what they asked for, and builds them in two stages. **This stage
is laws 1 and 2 only.**

    worktree   /Users/edwardtan/git/solid-new/.worktrees/new/trialD     branch `gatefew1`
    folder     /private/tmp/claude-501/s/283008210176/scratchpad/gatefew1/     (this stage under `stage2/`)

You now change the source and commit on your branch. The rules of your brief hold.

## What is built

**Law 1. Edit Sketch opens once, on the answer for what is selected.** One request
(`request_editor`, or your name for it) that every way in calls, and one private
constructor that takes a checked result; nothing else makes an editor. A match with no
default arm over what the answer can be: a sketch with no support opens at once; a
solved answer opens on it; a lost reference opens as it opens today (no new repair);
rolled back, or no answer coming, does not open and the bar says to Roll Forward. Until
the answer the part's mode is on screen, and the bar says what is being checked, for
which sketch, and that Escape cancels.

**Law 2. Input belongs to the mode on screen.** While the request waits the part takes
every input as the part does today: navigation, selection, Save, a command. Another
selection, an edit, another file or a tool that cannot go with it ends the request, and
the bar says that it ended and why. Edit pressed again for the same sketch is the same
request. Escape ends it. The mode changes at one place, after an event is dispatched,
when no button is down, no field is in hand, no menu or dialog is open and nothing held
is waiting; a press made in the part's mode is released in the part's mode; a part's
click or key is never read as a sketch's. The view's memory of a click for a double
click does not cross the change.

## What is not built now

- **Laws 3, 4 and 5 are stage 3.** Inside an open editor the gate stays exactly as it
  is: Undo, Redo and the other ways you listed still un-check, and `edit_gate.rs` still
  refuses there. Do not delete the gate, its doors, its guards or its tables. What law 1
  makes unreachable (the gate's cases of an early entry) you say, and its table rows
  move to the part's mode: none is dropped without its reason in the hand-back.
- No Retry for a worker that has died (Escape cancels; say so under "Still open").
- Nothing in `deferred_input.rs`'s sentences (`finishsay1` is changing them) and no
  entry behind its hold, as you advised.

## Beside you

`dimvalue1` is changing `sketch_ui.rs` (around `sketch_command`), `fields.rs`,
`dimensions/`, `dimension_edit.rs` and the door tables of `app/src/tests/sources.rs`.
Keep to the ways in (`features.rs`, `actions.rs`, `picks.rs`, `tree_menu.rs`,
`finish/hole_points.rs`, the one call in `sketch_ui.rs`), `refresh.rs`, `replies.rs`
where the answer is accepted, and the entries' table. In `sketch_ui.rs` change the call
and nothing around it.

## Done means, here

- **Red first.** The table, generated from the program's own lists and its size
  asserted: the ways in (the toolbar, a double click on the row and on the name, the
  sketch's menu, the consuming feature's menu, a Hole's Edit points) by what the answer
  can be (the arms of your match) by the orders of answer and input (the answer before
  the request; during a press; after it; a preview alone; a stale answer; a failure and
  then its recovery; the selection changed while it waits; the file replaced; Escape;
  Edit pressed twice). It enters through the window's event dispatch with real events
  and the real worker's answers in each order, and asserts the mode on screen, the
  bar's sentence, the first figures the editor shows, and the first edit as saved,
  against the hand figures you used: 22.5 mm, a diameter of 75, 3,600 mm³. Say how many
  cells are red on `main`.
- **Each law's piece taken out alone** fails its cells on content (a second maker of an
  editor; the mode changed with a button down; a part's click replayed into the
  sketch; the request not ended by another selection).
- **The tests that open an editor** (there are many) go through the request with an
  answer delivered, or through one constructor for tests that a source guard names.
  Say how many tests changed and that none asserts less than before.
- **On hidden windows**, small part and the stair: each way in, pressed right after the
  file opens and right after an upstream change; what is on screen while it waits, in
  counts and CPU as before; Escape; another row selected while it waits; a press held
  across the answer; keys typed across the answer; then the first edit, saved, against
  the hand figure. A picture of the wait and of the open editor.
- **Every sentence the bar can now say**, with the input or answer that ends it, under
  the rules `barfit4` set (decision N-369).
- **The demos.** They press Edit Sketch and go on. A demo's expectation changes only
  where a ruled law changes the sentence it checks, text only, no step added, removed
  or reordered (decision N-381). If a step fails for another reason (a click sent
  before the editor is open is now the part's), **stop and say which step**; do not
  adjust it.
- **The changelog**, in the piece "Edit Sketch waits for the part's edges" under
  v0.34.6: what is now true on entering, in a person's words, and under its "Still
  open" what still waits and refuses inside (Undo and Redo, until the next stage).

## Runs, at your final head

Merge `main` first if it has moved. Each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`,
offline, as tasks you can stop, each waited for before you hand back: the build; your
table; `edit_gate::`; `cargo test --release --offline -p solid -- sketch_ui:: sketch_tools:: sketch_copies:: features:: refresh:: visit::`;
the bar's tables (`bar_answers:: bar_fit:: bar_history:: finish::reach_table::`); the
source guards; `tools/gate/demos.sh`. If you change a file of the model or the engine,
its whole crate and `tools/gate/volumes.sh` as well.
**Not yours: the app's whole crate.** The architect runs it once at your final head on
another machine (decisions N-342, N-377). Say the head plainly.

## Hand back

Your last message is the report, in full, and the same text appended to your
`report.md`: the head and commits; each law with the one place that holds it; the
table's lists, size and red count on `main`; each take-out; the gate's cases that
became unreachable; the tests changed; every sentence and what ends it; the demos'
diff line by line, or that it is empty; each run's command, passed, failed, ignored,
seconds; the pictures; what you did not run; the tree clean, every hidden window ended
with `quit` and seen gone, nothing of yours running.
