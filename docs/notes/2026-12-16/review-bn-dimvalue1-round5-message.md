# Review BN, fifth read: `dimvalue1` round 5 at `718de9eb` (message to the Codex reviewer of rounds 1 to 4), 2026-12-16

Your fourth read found `dimvalue1` not clean at `28549000`: a click in the sending
field during the solve lost its place in the text (40 saved for 1240), and a click on
the tree let later digits go back to the refused dimension (40 saved for
42.059482). Decision N-417 ruled one clause, **law S (e): the answer comes first**
(the result of any order is that of the answer applied when the value was sent,
then each of the person's inputs, whole, in the order made), and told the engineer to
stop recording what each press sets and putting it back. The same engineer built
round 5, by a different construction. This is your fifth read.

The first line of your last message is **"Clean by N-101"** or **"Not clean"** with the
class of the fault (N-284). Clean means: no loss of work, no wrong part or number. A
review judges its branch (N-322): a fault `main` has too is listed apart.

## Where

- The worktree you are in, `/Users/edwardtan/git/solid-new/.worktrees/new/trialC`, is on
  `dimvalue1` at `718de9eb`, clean. Round 5 is `28549000..718de9eb`: `edb20f4b` and
  `a8bd82f6` (the tables with a frame drawn, selections read, your two tests in),
  `0035c80e` (the repair and the changelog), `b7d27afa` and `5c20b5bc` (a move to
  Save behind a queued release), `718de9eb` (two test spellings).
- Read in the main checkout, `/Users/edwardtan/git/solid-new` (never edit it):
  `docs/DECISIONS.md` rows N-417 and N-420;
  `docs/notes/2026-12-16/dimvalue1-round5-message.md` (what the engineer was asked);
  `docs/notes/2026-12-16/dimvalue1-round5-handback-codex.md` (what it says it did).
- Your folder as before; this round's report is `report5.md` in it.
- The engineer's records:
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/dimvalue1-r3/` (`r5/` with
  `headcut-*.out`, `moveRed.out`, `frames.out`; `windows/head5*`; `r5windows.py`).

## Round 5 as built: the presses wait, whole

- While an ask awaits its answer, a mouse press (and the moves and the release that
  belong to it) and a touch are **not given to the widgets**: `hold_ask_pointer`
  (`app/src/deferred_input.rs`, called first in the window's event path in
  `main.rs`) queues the event itself. After the answer is applied, a frame is drawn
  (`After::PressFrame`, `press_frame_drawn`), and the event is given to the window as
  it was (`replay_pointer`): the widgets hit-test, take the focus and place the
  caret themselves. `hold_press_focus` and the `Control` and `Clear` targets are
  gone. Keys waited this way already.
- **It reaches into the platform's own state to do it.** A held press is replayed
  under a finger state of its own: `cx.fingers` is swapped with a kept `CxFingers`
  for the replayed down, its moves, its up and the draws between
  (`dispatch_window_event`), and `process_touch_update_end` is called by hand after
  a replayed touch. The platform is not edited; these are public fields and
  functions of it.
- **The first held press starts a fresh gesture**: its tap count begins again
  (`CxFingers::default()`), "even when Makepad counted both as a double click". The
  engineer measured a tap count of 2 on the first click in Size after Return, and
  says that is why its first replay still saved 40.
- What still reaches the widgets at once during the wait: a move with no press
  held, the wheel, a release whose press was given before the wait began.

## What to do

**1. Replay your two findings and the relation's bar** by your own steps and
scripts of the fourth read, on hidden windows of this build, each saved and the file
read: the click at the left, the middle and the right of the refused 12 from each
field, both orders (4012, 1402, 1240, 125); the tree row and the left panel's empty
part, the 40 typed at once and after the answer (42.059482); the Properties row
"Vertical: Line 1" (the refusal, then the relation). Your two private tests are in
the branch: confirm they are yours unchanged and green. Then the third read's three
and what held in rounds 1 to 3.

**2. Take each piece out alone** and see the tables fail on content: the press
held (give it to the widgets at once); the frame before the replay; the fresh
gesture; the finger state kept through a draw; the move kept behind a queued
release. Restore each time.

**3. The tap count, which I do not take on trust.** Law S compares two orders, and
the settled order is the reference: what the platform itself does. A click in Size,
12, Return, the refusal arrives, and a second click at the same place: (a) within
the platform's double-click time, (b) after it. In the settled order is (a) a
double click that selects the number, so that 40 gives 40? And in the waited order,
where the engineer starts a fresh gesture? If the settled order selects and the
waited order does not, the two orders differ by construction and that is a finding;
if the test's settled order never makes a real double click because of how it is
timed, say so. The same question for a real double click made wholly during the
wait (on another label; in the field), and a triple.

**4. A press is whole, by kind.** Each made during the wait, the answer withheld
until after: a drag that orbits and one that pans (down, moves, up all during the
wait: is the view turned once, afterwards, by the same amount as when settled, and
nothing else done?); a drag of a sketch point; a drag begun before the value was
sent and released during the wait; a press during the wait released after the
answer; a press on a toolbar button, the pointer moved off it before release (no
command); a right click and its menu, an entry chosen; a press on a menu that
closes when the answer redraws; the wheel between a press and its release; two
presses on two different things; a press on a tree row that the answer's redraw
moves or removes (the refused value changes no rows: use one that is reached, with
a pattern or a reference that renumbers); a press on the window's close button and
Cancel; the window losing focus and getting it back during the wait
(`WindowLostFocus` ends the kept finger state: is a queued release then lost, and
what does the next click do?).
- After each: both fields with their selections, the focus, the picks, the whole
  bar, the file. And **the next ordinary click after everything has settled**: a
  finger state left behind would show there (a click that does nothing, a hover
  that sticks, a drag that will not end).

**5. What it costs.** While an ask waits, a press does nothing a person can see
until the answer. On 200 curves, how long is that (in the CPU time of the solve,
not by a clock), and what does the window show meanwhile: is "Solving sketch"
there for the whole of it, so that a person knows why the click has not landed?
If the frame the replay waits for is never drawn (the window hidden by another, or
minimised, if you can make either without a real window on the screen), does the
queue stay held with keys behind it? List it if you cannot make it.

**6. What shares the queue.** Presses are held only while an ask waits or a held
press is queued; everything else that holds input during a solve is as before.
Confirm on `28549000`'s and `main`'s behaviour: Size typed for a Line, a Circle and
a Rectangle on 64 curves and more, by Return and by a drawing click; a Point's U
typed during a solve with no ask open; a Line drawn by three clicks made during a
solve of an ordinary edit (no ask): the same curves as when settled.

**7. Read the tables against the law.** 924 pairs of presses on 22 kinds of
target: are the targets found by walking the window, as the hand-back says, and
which kinds of widget does the walk not reach (a popup, a scrolled-off row, a
splitter)? Does every pair read each field's selection, and is the queued order's
answer truly withheld until after the last input? Where a pair's expectation is a
hand figure, which; where it is only "both orders equal", which.

**8. The changelog's piece** against what you see, the three lines it lists as
`main`'s too.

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
  (your list of the fourth read).

**Not yours:** the app's whole crate, the volumes and the whole demos gate: they are
running on this head merged with `main` on another machine as you read.

## Report

Write `report5.md` in your folder as you go, and make your last message the report in
full: the first line as above; each finding with its steps, what you read, the saved
file's numbers and what `main` does with the same steps; what held; the take-outs with
their failing lines; your reading of the tables; the runs as a table (command, exit,
passed, failed, ignored, seconds); every probe you did not run; the end state
(`git status --short`, windows started and seen gone, what is still running).

## Rules (as before; the ones that bite)

- Commit nothing. Change nothing outside this worktree and your folder. A take-out is
  restored before the next thing. The platform (`/Users/edwardtan/git/mp`) is read,
  never edited.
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
