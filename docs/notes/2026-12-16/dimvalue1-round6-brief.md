# dimvalue1, round 6: the ask's wait is closed to presses (brief for a fresh Codex engineer), 2026-12-16

You take a branch that five rounds and five reviews have worked on. You wrote none of
it. Its feature works and has held under every review; one corner of it, what happens
to a click made while a value is being solved, has been repaired three ways and each
way a review found broken. This round does not repair it a fourth time. It **cuts**
it: a click made during that wait is refused and said. Your job is to take the last
construction out, build the cut, and bring the tables to it.

## The application, in a paragraph

A 3D CAD program in Rust on the Makepad platform (crates `app`, `crates/engine`,
`crates/model`, `crates/viewport`). In a sketch, a **driving dimension asks for its
value** when it is placed or double-clicked (the "ask"): its Value field in
Properties gets the focus, the bar's Size field shows the same text, and Return sends
the value to the sketch solver, which runs on a worker. On a large sketch the answer
takes a moment (0.2 to 0.9 s of CPU on 200 curves); the bar says "Solving sketch"
meanwhile. That moment is **the wait**. The answer is either *reached* (the ask ends)
or *refused* (the ask stays, both fields hold the refused text, the sender has the
focus with the text selected).

## Where

- Your worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/trialC`, on `dimvalue1`
  at `718de9eb`, clean. You commit on `dimvalue1` only.
- Your folder: `/private/tmp/claude-501/s/283008210176/scratchpad/codex/dimvalue1-r6/`.
  Your report is `report.md` in it.
- Read first, in the main checkout `/Users/edwardtan/git/solid-new` (never edit it):
  - `AGENTS.md`.
  - `docs/DECISIONS.md`, rows **N-422** (the ruling this brief carries out), N-417 and
    N-420 (the last two rounds), N-408 (laws K and S), N-405 (laws O, R2, C2), N-393
    (the ask's laws A, B, C).
  - `docs/notes/2026-12-16/review-bn-dimvalue1-report5.md` (the fifth read: what
    round 5's construction broke) and `review-bn-dimvalue1-report4.md` (the fourth:
    what round 4's broke). The reviewer's private tests are in
    `docs/notes/2026-12-16/review-bn-evidence-fifth/` and `review-bn-evidence-fourth/`.
  - `docs/notes/2026-12-16/dimvalue1-round5-handback-codex.md` and
    `dimvalue1-round4-handback-codex.md` (what the last engineer built, and its
    tables).
- In the code: the module header of `app/src/dimensions/ask.rs` (the ask's laws as
  built), `app/src/deferred_input.rs` (the queue that holds input during a solve),
  `app/src/dimensions/ask_ends/` and `ask_table.rs` (the tables), the test harness
  `ask_ends/wait.rs` and `wait/press.rs`.
- The last engineer's records, for its scripts:
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/dimvalue1-r3/`.

## What went wrong three times

The settled order is: the value is sent, the answer arrives and is applied, then the
person clicks. The trouble is the other order: the person clicks **before** the answer
arrives.

- **Round 3 and before:** the click went to the widgets at once and its actions were
  held; the refusal then took the focus back, and digits typed after a click away
  landed in the refused dimension.
- **Round 4** recorded where each such click sent the focus and put it back after
  the answer. It lost the click's place in the text, and a target that a redraw
  made invalid.
- **Round 5** held the click itself and gave it to the window after the answer. Now
  the click lands on whatever is under its coordinates **after** the answer has
  redrawn the window: the fifth read renamed the wrong sketch (a notice had moved
  the tree's rows), dragged the wrong point (a wheel turned between press and
  replay), lost a double click (the first held click starts a fresh tap count, and
  the test that covers it gives the two orders different click times), and to do
  all this it swaps the platform's own finger state (`cx.fingers`).

A click is made at what the person sees. After the answer they see something else.
No replay can know which they meant.

## The ruling (N-422): the wait takes no press

**Law S (b), replaced.** While an ask awaits its answer, **a press is refused,
whole**: its down, its moves and its release are given to no widget, queued nowhere,
and change nothing: no focus, no selection, no pick, no caret, no command, no drag.
The bar says so at once, and says it again with the answer, until the person's next
action.

**Law S (c), extended.** Keys typed during the wait with no refused press before
them wait for the answer as they do now, and are the ask's text (a correction typed
during the solve is still taken). **From a refused press until the answer, keys are
refused too:** they were typed for a click that did not land.

**Law S (f), a gesture begun before the value was sent ends as it would have.** A
press that reached the widgets before the value was sent keeps its moves and its
release (the fifth read's finding 5: the mouse held down in the field, Return, a
drag). And the answer takes no focus and selects nothing if a pointer event has
reached a field since the value was sent: the selection the drag made stands.

**What stays live in the wait:** the pointer's moves with no button down (hover),
the wheel, the window's own controls. **What stays as it is:** every other hold of
input during a solve that is not an ask's wait (drawing with typed sizes, a Point's
U typed during a solve): not touched.

**The table's law, which replaces "both orders equal":** for every sequence with
inputs made during the wait, **the result is the settled result of the same
sequence with the refused inputs taken out**, and the bar carries the note. The
file, both fields with their selections, the focus, the picks: equal to that. Where
a number is saved it is also written by hand.

**The words.** Yours to propose, within this: during the wait, after a refused
press, the bar still says the sketch is solving and that the click was not taken
and is to be made again; with the answer, the answer's own sentence comes first
(the refusal or the receipt, whole, as now) and one sentence after it says that a
click made while the sketch was solving was not taken, and, where keys were
refused, that what was typed after it was not either. It stays until the person's
next action. A person's words, no jargon ("queue", "replay", "held" are not theirs).

## What to do, in this order

1. **The tables first, red.** Keep round 5's harness: it draws a frame after every
   input, reads each field's selection, withholds the worker's answer for the waited
   order. Change what the press table expects: each of its 924 cells (22 kinds of
   target, three senders, refused or reached, seven continuations) now expects the
   settled result **without** the press and without the keys after it, and the
   note. Write the expected files' numbers by hand where a number is saved (for the
   reviewer's cases: the refused 12 with a click and 40 typed during the wait keeps
   42.059482; typed after the answer, into the selected field, gives 40; a
   correction typed with no click, then the answer, then a click, gives [40, 2]).
   Add:
   - the reviewer's five findings as cells: the wheel between a press and its
     release; the wheel after a click on a tree row; a click on a row the answer
     moves; a second click at the same place within and beyond the platform's
     double-click time, **with the same click times in both orders**; a drag begun
     before Return. Its private tests are in `review-bn-evidence-fifth/`: bring
     them in as they are, then make them say the new law.
   - a touch; a right press; a press released after the answer has arrived (refused
     whole: its release does nothing either); two presses; a press then keys then
     the answer then keys (the first keys refused, the second taken).
   - the note's own rows: the whole bar during the wait and with each answer, at
     1320, 760 and 483 points (the bar's fitting test, `bar_fit`), and gone at the
     next action.
   Commit them on the unrepaired code and count the red.
2. **Take round 5's construction out**: `hold_ask_pointer`, `After::Pointer`,
   `After::PressFrame`, `press_frame_drawn`, `replay_pointer`, the `CxFingers` kept
   in `DeferredInput` and its swap in `dispatch_window_event`, the hand call of
   `process_touch_update_end`. Nothing of the app's reads or writes `cx.fingers`
   when you are done; add that to the source checks (`tests::sources::`), so it
   cannot come back. Round 4's `hold_press_focus` is already gone: it stays gone.
3. **Build the cut**, small: at the head of the window's event path, a press while
   an ask waits is swallowed with its moves and release and counted; keys after it
   are swallowed until the answer; the bar is written; the answer's sentence gains
   the note. One place decides "an ask is waiting" (`waiting_for_ask`).
4. **Law S (f)**: the answer's focus and selection are skipped when a pointer
   event reached a field since the value was sent.
5. **What held must hold.** Every earlier table of the branch stays and passes, by
   its own expectations or by ones changed under this law and listed: laws A, B, C,
   O, R2, C2, K, and S's (a), (c), (d). The corrections typed during the solve
   (round 4's 126, round 5's 252) keep their results where no press is made during
   the wait; where one is, they follow the new law. List every expectation you
   change, with the old and the new, and the count.
6. **Take-outs**, each alone, failing on content: the press given through; the
   keys after it given through; the note; the release of a refused press given
   through; law S (f).
7. **The changelog's piece**, in a person's words: a click made while a value is
   being worked out is not taken, and the bar says so; what is typed before any
   click still counts. Take out what round 5 wrote about clicks being taken in
   order. Keep the three lines listed as `main`'s too.
8. **Hidden windows at the end**, on 200 curves: the fourth read's two findings
   and the fifth's five by their own steps, each saved and the file read, with the
   bar at each step; then the earlier rounds' replays (the last hand-backs list
   them, with the scripts in the last engineer's folder).

## Not in this round

- Anything outside the ask's wait. The dimension's other laws. The placement
  table's 195 exclusions.
- What the reviewer lists as `main`'s too: three clicks of Line made during an
  ordinary edit's solve add no segments; two quick double clicks on one label; the
  wheel's sentence; two quick Size and Tab entries.

## Runs (yours)

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported first; every cargo command offline
and release. The change is in the event path every input passes: run every module
whose tests press or type in a sketch.

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid -- dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: edit_gate:: editor_entry:: deferred_input::`
- `cargo test --release --offline -p solid -- visit::`
- `cargo test --release --offline -p solid -- actions::tests:: refresh::tests::drafts:: sections::tests::`
- `cargo test --release --offline -p solid -- commands:: features:: finish:: history:: inspect_view:: measurement:: part_sketch:: parts:: patterns:: picks:: planes:: refresh:: replies:: revolve_axis:: sketch_copies:: sketch_trim:: tests::toolbar_wrap:: working_files:: edge_edit:: file_commands:: worker_failures:: field_choices:: tree_menu::`
  (about three hours; once, at the final head, as a task you can stop)
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `cargo test --release --offline -p solid-viewport`
- `tools/gate/demos.sh` (all). A demo's expected line changes only if this law
  changes it: stop and report before changing one.

Not yours: the app's whole crate and the volumes, on your head merged with `main` on
another machine when you hand back.

## Hand back

Your last message is the report in full, the same text in `report.md`: what you took
out and what you built, by law; the words of the note; each table with what was red
before; every expectation changed, counted; the take-outs with their failing lines;
the hidden windows with the bars and the saved numbers; the runs as a table
(command, exit, passed, failed, ignored, seconds); what you did not run; the tree
clean, every window ended with `quit` and seen gone, nothing of yours running. Times
from `date`.

If something here cannot be built as written, stop and say what you measured; do
not build a fourth way of taking the click.
