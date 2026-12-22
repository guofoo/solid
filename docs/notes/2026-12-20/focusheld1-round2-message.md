# `focusheld1`, round 2: the message to its engineer (2026-12-20, decision N-656)

Round 2 of focusheld1: review CX read your branch in a hundred hidden windows and it is not clean. One required guard is red by this branch, and on four routes a key still reaches the part while a list is open or a field is asking.

The report is `docs/notes/2026-12-20/review-cx-focusheld1-report.md` on `main`, with its table of windows beside it (`review-cx-focusheld1-windows.md`). The reviewer's scripts and cases are in `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-cx/` and may be reused. Read the report whole before anything else.

## What held

The twelve known rows replayed clean. All eight take-outs went red on their tests. Tab through a whole panel, a field under another prompt, undo and redo, a resize, a panel hidden and shown, a sketch tool's fields: all held. No shortcut was swallowed. Every deletion below came back with Cmd+Z, so no work was lost for good.

## The five findings

1. **A required guard is red by this branch.** `visit::tests::savehand::save_with_work_in_hand` waits out 1200 s and fails at `app/src/visit/tests/savehand.rs:81`. `picking.rs:277` now gives `sketch_size` the keys, the harness has no window and never draws, so the keys stay asked for and `settle()` loops on `input_is_held()`. You did not run this filter. The run of the 25 filters was 136 passed, 1 failed.
2. **Circular Pattern's "Axis ▾" (`choose_circular_axis`) is not held.** By mouse or by Shift+Tab from Name, Backspace deletes the body with the list open. `LIST_BUTTONS` names `choose_mirror_plane` alone.
3. **A list outlives its field.** After a click on a choice field, Return or Tab moves the focus on and leaves the list open; Backspace then deletes the feature or the body (a pattern's Axis, the section's Plane, a new Row's Direction).
4. **Revolve's axis list opens with the keys on the view.** With the list open, Backspace deletes the sketch.
5. **A refused empty `conflict_name` loses the keys.** Return on the empty name keeps the field shown and asking, the focus goes to nothing, and Backspace deletes the body.

## Ruled: four laws, not five patches

Your commit `e19dd6ae` took out the open list's own hold on the reasoning that "while a list is open the keys are the field's or the button's". Findings 2, 3 and 4 are three routes on which that is false. So the hold comes back, as a law about the list and not about its owners.

- **A. While a list is open, no key reaches the part.** One check, at the place where the app decides that a key is the part's, and no list of owners in it. If the field or the button that owns the list has the focus, the key is theirs, as now. If the focus is anywhere else (the view, the tree, nothing), Escape closes the list and does what it does on `main` for its command (the Mirror is cancelled; say what the Revolve does), and every other key does nothing. The table gets rows in which a list is open and the keys are the view's, by every route that opens one.
- **B. A list does not outlive its field's turn.** Return, Tab or Shift+Tab away, a click elsewhere and the end of the command each close it. The rows assert that no list is open afterwards.
- **C. The ▾ buttons are found, not listed.** The set of buttons that open a list comes from the layout, or a test builds it from `layout.rs` and fails for one that no row holds. `choose_circular_axis` must then come in by itself; say whether there is a third.
- **D. A refusal keeps the keys in the field it refuses.** Every path that refuses a field's text and leaves the field shown gives it the keys back. The reviewer did not run two of them, and you do: the Save Copy button on an empty `conflict_name`, and a name that fails on disk. Find the paths by a search you show, and hold them by a guard over the sources, not by this one case.

Finding 1 is a class too: list every test harness that settles on `input_is_held()` without drawing (`git grep`, the list in your hand-back). Each one either draws the frame the window asks for, as your visits harness does since `65d66069`, or is shown not to need it.

## The record

Two sentences of the changelog are false on the reviewed build: "Now a field that comes up for you to type in has the keys before anything you type can reach the part" (finding 5) and "While its list is open no key reaches the part, and Escape closes the list" (findings 2, 3, 4). Make the build match them. The toolbar's Tab stops stay as on `main`, and stay in the still-open list.

## Where and what not

Your branch `focusheld1` at `d7f0fcaa`, in your worktree. Do not merge anything into it; I cut the batch. `app/` and `crates/viewport/` only, as before. No change to the platform checkout.

## Runs owed

Each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time. Before any run of the app's tests, the count: `n=$(ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'); if [ "$n" -le 1 ]; then <run>; else echo "refused: $n runs"; fi`.

- `tests::focus_held::` whole, and every one of the 25 filters of `docs/notes/2026-12-20/app-source-guards.txt`. All 25 this time: the hand-back names the count of each.
- For each of A, B, C, D and the harness: the take-out, alone, red on a named test, restored, green.
- The reviewer's steps for findings 2, 3, 4 and 5 in hidden windows on your head, and the two paths of D that were not run.
- Not owed: the app's whole crate, the model's, the engine's, the demos. They run on another machine.

Windows, as before: only with `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, and a private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`. The `solid` binary has no `--help`: `solid --help`, `solid` alone or any unknown flag opens a real window on the owner's screen. End each with the remote client's `quit`, never `kill` or `pkill` in any form, and never under `timeout`. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document that has no path.

## The hand-back

Your last message: what each law became in the code and where; the search and the list for D and for the harnesses; each take-out with its panic line; the windows with what each showed; every run with its start from `date`, exit, counts and seconds; what you did not run; `git log --oneline d7f0fcaa..HEAD`; `git status --short`; and that nothing of yours is still running.
