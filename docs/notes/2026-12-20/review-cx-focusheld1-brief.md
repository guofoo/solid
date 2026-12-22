# Review CX: `focusheld1`, the keys go to the field that is shown (brief, 2026-12-20, decision N-650)

You are a reviewer on a Rust CAD application (`solid`, on Makepad). You wrote none of this
code and you start without its author's context. You change nothing on the branch: what you
take out to see a test fail you put back, and the tree is clean when you end.

Your first line is `Clean` or `Not clean`. A review is clean when it confirms no loss of
work and no wrong part or number. A finding on an input that no command of the app can make
is listed apart and does not make the read not clean (decision N-645).

## What you read

- Your working directory is a git worktree, detached at the batch `ready10` (`8ed0cde8`):
  the batch `ready9` (`7f21590e`) with the branch `focusheld1` (`d7f0fcaa`) merged in.
  **The change under review is `git diff 7f21590e 8ed0cde8`**: 22 files under `app/src`,
  `crates/viewport/src/view/sketch.rs` and the changelog. Everything else in the tree is
  other branches' work and is not yours to read.
- Your folder, for scripts, logs, pictures, scratch parts and the report:
  `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-cx/`. In it, `notes/`
  holds what your tree's `docs/` is too old to have: `DECISIONS.md` (today's; read rows
  N-633 and N-643), `focusheld1-stage1-report-opus.md`, `focusheld1-stage2-report-opus.md`,
  `focusheld1-stage2-goon-message.md`, `focusheld1-stage2-report2-opus.md`,
  `app-source-guards.txt` and `common-rules.md`. Read `common-rules.md` first.
- The engineer's scratch folder, to read and copy from, not to write in:
  `/private/tmp/claude-501/s/283008210176/scratchpad/opus/focusheld1/` (its window driver,
  its tables and logs).
- Read no file outside your worktree and these two folders.

## The fault and the rule (decision N-633)

On `main`, a field the app shows for typing does not always hold the keys. A feature's
dimension clicked on its label shows its value selected and takes no key, and Backspace
deletes the body. Twelve rows were measured: the copy's name and the feature's dimension,
each on its first showing and on a later one; a click, and a Tab, on a new Row's Direction,
on the section's plane and on a parameter that offers a choice. Where something is
selected, Backspace or Delete deletes it, Cmd+Z undoes the model's last edit, F and W fire
Fit and Move, and in a sketch Return applied a Row.

**The rule:** while the app shows a field for typing and means the next keys for it, the
field holds them, and a key does nothing but what the field does with it.

## What the engineer says it did

- One helper gives a field the keys (`app/src/field_keys.rs`), and a source guard
  (`app/src/tests/sources.rs`) holds every call that gives the keys to a field to it.
- A choice field's button holds the keys as the field does (`app/src/field_choices.rs`:
  `CHOICE_BUTTONS`, and `LIST_BUTTONS` for the Mirror's "Plane" button).
- A table (`app/src/tests/focus_held.rs`, with windows of its own in
  `app/src/tests/focus_held/win.rs`): 972 rows, 642 held, none red, 330 not shown; and a
  test that every declared text field, every choice button (by Button and by Pressed),
  every choice field by a click and every site is held by a row that was shown
  (`every_field_button_and_site_is_held_by_a_shown_row`).
- Take-outs A, C, D, E, G (stage 2) and M, F, X (the go-on), each red.

## What to do

1. **Replay the known faults** in hidden windows on the build of your tree: the twelve
   rows above, each with the stray keys Backspace, Delete, F, W, Q, E, Escape, Cmd+Z and
   Return. For each: what had the focus, what the field read after, and that the
   document is what it was (rows, sizes, selection) except for what the field itself did.
2. **Put each repair back out** (the eight take-outs, as the two reports describe them),
   see the named test fail with its line, restore, `git status --short` empty.
3. **One step to the side**, by name. Each is a probe to run or to list as not run:
   - a field reached by Shift+Tab, and Tab through a whole panel and round again;
   - a field shown while another prompt is up (the close prompt, a recovery prompt);
   - a field after Undo and Redo, after the window is resized, and after its panel is
     hidden and shown again;
   - twenty of the 330 rows "not shown": can a person show any of them, and is it held?
   - the toolbar's Tab stops, which the engineer left as on `main`: what do the stray
     keys do there, and is that a loss of work?
   - a sketch tool's own fields (a dimension's value while a tool is in hand).
4. **The other direction: nothing swallowed.** With no field shown, F still fits, W still
   moves, Delete still deletes what is selected, Cmd+Z still undoes, Escape still leaves
   a tool. After leaving a field by Return, by Escape and by a click elsewhere, the next
   key goes where it went before the change. A typed value still applies on Return and
   on Tab. Any shortcut that stopped working is a finding.
5. **Loss of work.** Anything a stray key deletes or changes that Undo does not bring
   back, on the routes above, is the first thing in your report.
6. **Runs** (release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time):
   `tests::focus_held::` whole; `tests::sources::`; `field_choices::`;
   `refresh::tests::field_numbers::` (the branch touched its harness); the 25 filters of
   `notes/app-source-guards.txt`. Not yours: the app's whole crate, the model, the
   engine, the demos; they run on another machine.
7. **The changelog's paragraphs of this branch** (in the diff): each sentence true on
   the build, false, or untested.

## Rules for windows and runs

- The app is started only hidden and only like this:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a folder of yours> SOLID_LOCK_DIR=<another> ./target/release/solid --remote <a scratch copy>.solid &`
  It prints `[makepad-remote] pid=N`. `./target/release/solid-remote N help` lists what
  it answers; `grab out=<file>.png` takes a picture; `quit` ends it.
- The `solid` binary has no `--help`. `solid` alone, `solid --help` or any unknown flag
  opens a real window on the owner's screen: never do that.
- Never press Open, Import STEP, Save As, Export STL or Export STEP (they open a system
  dialog on the owner's screen). Never Save a document that has no path.
- End every window with the remote client's `quit` and check it is gone. Never `kill` or
  `pkill` in any form, and never run a window under `timeout`.
- A run of the app's tests starts only on a count of 1 or less, read in the same command
  and refused otherwise; write the count beside each run:
  `n=$(ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'); if [ "$n" -le 1 ]; then <the run>; else echo "refused: $n runs"; fi`
- Build once first: `cargo build --release --offline -p solid -p solid-remote-client`.
- A wait is for something you can observe, never a sleep; no assertion on elapsed time.
- This shell has about 550 aliases: `patch` fetches from npm (use `git apply`), `grep` is
  another program (use `/usr/bin/grep`), `cc` is `cargo clean`. Use full paths for
  `/bin/cp`, `/bin/mv`, `/bin/rm`, `/bin/mkdir`, `/bin/cat`, `/usr/bin/diff`.
- Never `git stash`, never `git add -A`, no commit, no web request, no install.

## The report

Write it to `report.md` in your folder; your last message is the same text.

- The first line, then the findings, most serious first, each with the steps a person
  takes, what the window showed and what it should show.
- The twelve rows in a table; the eight take-outs in a table.
- The steps to the side: run, with result, or not run, with the reason.
- Every run: the command, when it started (from `date`), the count read, its exit,
  passed / failed / ignored, seconds.
- Every window: its pid, when it opened and when `quit` ended it.
- Every probe you did not run.
- `git status --short`, and that nothing of yours is still running.
