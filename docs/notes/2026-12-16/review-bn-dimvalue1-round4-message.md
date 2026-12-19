# Review BN, fourth read: `dimvalue1` round 4 at `28549000` (message to the Codex reviewer of rounds 1 to 3), 2026-12-16

Your third read found `dimvalue1` not clean at `c71a3c8a`: a minus on the canvas saved
3, an 8 typed after a deselection became the next circle's diameter, and a correction
typed during the solve was lost (your `report3.md`). Decision N-408 ruled on them: the
canvas's keys (law K) and a wait that changes nothing (law S). The same engineer built
round 4. This is your fourth read. The three before each found a neighbour the tables
had not been asked for; read this one the same way.

The first line of your last message is **"Clean by N-101"** or **"Not clean"** with the
class of the fault (N-284). Clean means: no loss of work, no wrong part or number. A
review judges its branch (N-322): a fault `main` has too is listed apart.

## Where

- The worktree you are in, `/Users/edwardtan/git/solid-new/.worktrees/new/trialC`, is on
  `dimvalue1` at `28549000`, clean. Round 4 is `c71a3c8a..28549000`: `93fde8c9` (the
  canvas's and the wait's tables, on the unrepaired code), `4b89602f` (the opening, the
  ends and the late receipt checked), `28549000` (the repair and the changelog).
- Read in the main checkout, `/Users/edwardtan/git/solid-new` (never edit it):
  `docs/DECISIONS.md` row N-408; `docs/notes/2026-12-16/dimvalue1-round4-message.md`
  (what the engineer was asked); `docs/notes/2026-12-16/dimvalue1-round4-handback-codex.md`
  (what it says it did).
- Your folder as before; this round's report is `report4.md` in it.
- The engineer's records:
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/dimvalue1-r3/` (`r4/` with
  `redfull.out` and the ten `no-*.out`; `windows/end4*`; `r4windows.py`, `r4extras.py`,
  `r4again.py`, `r4controls.py`).

## The laws of this round (N-408), and how they were built

- **Law K (the canvas's keys).** With an ask open and the focus on the canvas, a
  character that can begin a value in the Value field begins the ask's text there,
  from one function held against the field's reader by a test over every printable
  character; a letter is its command or nothing. As built: `field_number::starts_value`
  (a digit, white space, `.`, `,`, `-`, `+`, `(`) is what `ask_window_event` asks; plain
  A does nothing while a label asks on the canvas (outside an ask it still turns a
  line's next piece into an arc); Q takes Pick **and the ask stays open** ("Pick keeps
  its asking label"), so Q then 3 gives 3; F fits.
- **Law S (a wait changes nothing).** The same presses give the same fields, focus,
  picks, bar and saved file whether made after the last answer arrived or while it is
  awaited: (a) an answer belongs to the ask that sent it, and an ask that has ended
  gets only its sentence; (b) a press made during the wait is the press it was; (c)
  text typed after a value was sent is the ask's text, and a later refusal puts the
  refused text back only where nothing was typed since; (d) a key whose meaning is
  the wait itself is the one exception, each a row. As built: `App::hold_press_focus`
  (`app/src/deferred_input.rs`, called from `main.rs` after the widgets have had every
  event) records where a press sends the focus while an ask waits, a press on the
  current owner and a loss of focus included; the `KeyFocus` event is no longer queued
  while an ask waits; `Waiting::Said` no longer shows the stored value, only its
  receipt. The engineer says no key needed exception (d).

## What to do

**1. Replay your three findings** by your own steps and scripts of the third read, on
hidden windows of this build, each saved and the file read: Minus, 3, Return on a
selected label (10 stays, and by Tab, an empty click, Save, Cmd-S); on 200 curves the
12 from Size, the click on blank during "Solving sketch", the 8 (the next circle's
diameter stays 2); the correction to 40 typed in Size during the solve, then a circle
or blank ([40, 2]). Then what held before still holds: [12, 20]; 14 on 64 curves by
Return and by Tab; 12 after Save; 24 after deselecting; the tester's three routes;
18 standing in Size at the opening; the four refusals from each field; the long
numbers in Save's receipt.

**2. Take each piece out alone** and see the tables fail on content: the starters
(the old digits and dot); the A key; Q's kept pick; the answer's owner; the press's
focus; the press on the current owner; the frame that focuses Value during replay;
the toolbar control kept by identity; the clear; Save's leaving focus alone. Restore
each time.

**3. Read the tables against the law.** Does each wait row truly send the next input
**before the worker's answer is delivered** (how is the answer withheld, and how does
the row know it was)? Is each press a press on a drawn widget through the window, or
an action injected past the focus? Do the two readings of a pair (settled and waited)
compare both fields, the focus, the picks, the whole bar and the file's bytes, and are
the expectations written by hand or taken from the settled reading? The product now
makes all 576: is each of the 120 that were left out before a real row (not a row
that passes because the canvas ignores its text)? The test over the printable
characters: how does it decide that a character "can begin a value", and is it the
reader that decides or a second list?

**4. One step to the side.** Yours to choose; this is where I would look.
- **Q and the toolbar.** Q is Pick's key. Press the Pick button on the toolbar with
  the mouse in place of Q, with the ask open: is the result the same as Q's (the ask
  kept, a following 3 the value), or does one keep the ask and the other end it? The
  same question for W and E in a sketch, for Escape after Q, and for Q with text
  already typed.
- **The starters' edges.** A space, a comma, a plus and `(` typed first on the
  canvas, each followed by a number and Return, then by Tab, then by a click away:
  the saved number. `(2+1)`, `,5`, `+3`, ` 7`. The numeric keypad's minus and dot.
  A paste on the canvas with the ask open. A minus on a diameter and on an angle. A
  minus, a digit or Return on a **reference** dimension selected alone (it asks
  nothing: the handler's reference branch still hears only a digit and a dot).
  Shift-A. A after the ask has ended on a line being drawn.
- **Presses during the wait that are not on the canvas or a field.** `hold_press_focus`
  runs for every press while an ask waits: a press that begins an orbit or a pan, the
  wheel, a right click and its menu, a press on a tree row, on a Properties field, on
  the Name field, on a toolbar button at 483 and 760 points where the bar wraps, on
  the window's empty margin, a double click on another label, a drag of a sketch
  point. After each, with the answer withheld until afterwards where you can make
  it so: the focus, both fields, the picks, the file. Tab and Shift-Tab between the
  fields during the wait (a focus move with no press: is it still heard?).
- **Two waits.** A value sent, a second typed and sent before the first is answered,
  then a third; the first refused and the second reachable, and the other way round;
  Escape between them; Undo and Redo during the wait; Finish Sketch during the wait;
  Delete during the wait; another tool taken during the wait; the same label clicked
  again during the wait (an ask ended and a new one on the same dimension: whose is
  the refusal, and does it write over text typed in the new one?).
- **`Waiting::Said` without the stored value.** A click that takes the text and ends
  the ask, then the refusal arrives: what do the fields show, for a click on another
  label, on blank, on a tree row, on the toolbar; is the stored number shown where a
  number is shown at all, and does the bar say the value stays?
- **What shares the queue.** Size typed for a Line, a Circle and a Rectangle on 64
  curves and more, with Return and with a drawing click, still draws what was typed,
  as on `c71a3c8a` and on `main`. A Point's U typed during a solve with no ask open.
- **The changelog's piece** against what you see, and its two "still open" lines
  (Backspace in a refused Size; 9 typed after the restored 10): is either a loss or
  a wrong number reached in silence, or what a text field does?
- The savehand records and the demos have an empty diff from `c71a3c8a`: confirm.

## Runs (yours: what this round touched)

Export `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` first; every cargo command offline and
release.

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid -- dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: edit_gate:: editor_entry:: deferred_input::`
- `cargo test --release --offline -p solid -- visit::`
- `cargo test --release --offline -p solid -- actions::tests:: refresh::tests::drafts:: sections::tests::`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `cargo test --release --offline -p solid-viewport`
- the demos that use Dimension or type in a sketch, by `tools/gate/demos.sh <files>`
  (your list).

**Not yours:** the app's whole crate, the volumes and the whole demos gate: they are
running on this head merged with `main` on another machine as you read.

## Report

Write `report4.md` in your folder as you go, and make your last message the report in
full: the first line as above; each finding with its steps, what you read, the saved
file's numbers and what `main` does with the same steps; what held; the take-outs with
their failing lines; your reading of the tables; the runs as a table (command, exit,
passed, failed, ignored, seconds); every probe you did not run; the end state
(`git status --short`, windows started and seen gone, what is still running).

## Rules (as before; the ones that bite)

- Commit nothing. Change nothing outside this worktree and your folder. A take-out is
  restored before the next thing.
- The app is started only hidden and private: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a
  file path, and `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of its own. The `solid` binary has
  no `--help`: `solid --help`, `solid` alone or any unknown flag opens a real window on
  the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export STEP,
  and never Save a document with no path.
- End every window with the remote client's `quit` and see it gone; never `kill` or
  `pkill`. A driver that may be stopped quits its window on the way out. Other `solid`
  processes on this machine are not yours: leave them.
- No sleep as a wait: wait for something observable, up to `tools/gate/hang-seconds`.
- A run of more than a minute is a task you can stop, never detached.
- This shell has about 550 aliases: never type `patch` bare (use `git apply` or
  `/usr/bin/patch`), and no short bare word as a command or a helper's name. In zsh write
  `"${b}:path"`, never `$b:path`, and quote globs.
- No web request. No installs.
- Times in the report come from `date`.
