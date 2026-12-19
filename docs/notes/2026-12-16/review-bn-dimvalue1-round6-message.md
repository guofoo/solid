# Review BN, sixth read: dimvalue1, round 6, the wait closed to presses (message to the Codex reviewer), 2026-12-16

Your fifth report ("Not clean": a held press landing on what the answer had drawn;
a lost double click; a drag begun before Return) ended the repairs of the wait.
Decision N-422 withdrew round 5's construction and **cut** the corner: while an ask
awaits its answer the window takes no press, and says so. A fresh engineer built
it. Its round 6 is in the same worktree
(`/Users/edwardtan/git/solid-new/.worktrees/new/trialC`, clean, `dimvalue1` at the
head named at the foot of this message); this read's report is `report6.md` in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-dimvalue1/`.

**The law has changed, so what you judge has changed.** "Both orders equal" is
given up for presses: it cannot be had. Read N-422 and N-423 before anything.

Read first, in the main checkout (`/Users/edwardtan/git/solid-new`, never edited):
- `docs/DECISIONS.md`, rows N-422 (the cut), N-423 (the tap count and the note's
  place), N-431 (round 6 in, and three lines of `main` put back).
- `docs/notes/2026-12-16/dimvalue1-round6-brief.md`, `dimvalue1-round6-message2.md`,
  `dimvalue1-round6-message3.md`: what the engineer was asked.
- `docs/notes/2026-12-16/dimvalue1-round6-handback-codex.md`: what it built, its
  tables with what was red before, the 1,228 expectations it changed
  (`dimvalue1-round6-expectations.tsv` beside it), its take-outs, its windows, its
  runs. Its evidence is in
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/dimvalue1-r6/`.

## The laws you are judging against

**Law S (b) (N-422).** While an ask awaits its answer a press is refused whole:
its down, its moves and its release are given to no widget, queued nowhere, and
change nothing: no focus, no selection, no pick, no caret, no command, no drag.
The bar says so at once, and again with the answer, until the person's next
action.

**Law S (c).** Keys typed during the wait with no refused press before them wait
for the answer and are the ask's text, as before. From a refused press until the
answer, keys are refused too.

**Law S (f).** A gesture begun before the value was sent keeps its moves and its
release; the answer then takes no focus and selects nothing.

**The tap count is the person's (N-423).** A refused press changes nothing in
Solid; the platform still counts it as a tap. Two quick clicks at one place are a
double click, whatever the first did.

**The note comes first (N-423).** With the answer, the note is the bar's first
sentence and the answer's own sentence follows whole.

**The tables' law.** For every sequence with inputs made during the wait, the
result is the settled result of the same sequence in which each refused press was
made where it takes nothing and each refused key was not typed; and the bar
carries the note.

**What a person gives up, decided and not a finding by itself:** a click made in
the wait does nothing; if the person goes on as though it had landed (your
"Sketch 5" case: the click refused, then Name typed after the answer), what they
type goes to what was selected before. The bar has said the click was not taken.
Judge whether it says so **in time and plainly enough to be read**; that is yours
to find.

## What I ask of this read

1. **Your fifth read's five findings and your fourth's two, by your own steps, in
   windows on 200 curves:** nothing of the refused press lands (no wrong point
   moved, no wrong sketch renamed by the press itself, no wrong number); the bar
   at each step; the saved file.
2. **Each repair put back** (five take-outs are listed): yourself, each alone.
3. **One step to the side.**
   - *Something that still gets through.* A press is more than a left click: a
     right press and its menu; a middle press; a press on the window's own bar or
     its edge; a wheel click; a touch, two touches; a press that begins outside
     the window and ends inside; a drag of a file onto the window; a key that is
     a click by another name (Space or Return on a focused button, a menu's
     shortcut, Cmd-S, Cmd-Z, Escape, Tab); the remote's own `click` against real
     events. For each during the wait: does anything change, and is anything
     said?
   - *Something that stays refused too long.* A press refused, then the answer:
     is the very next press taken? A release that never comes (the button
     released outside the window; the window deactivated with the button down; a
     touch cancelled): does the window take presses again, or is it stuck? An ask
     whose answer never comes (stop the sketch worker's answer in a private
     test): can the person get out, and how (Escape; closing)?
   - *Keys.* Keys before any press still count (a correction typed during the
     solve); keys after a refused press do not; keys after the answer do. Escape
     during the wait, before and after a refused press. A key held across the
     answer. Text input from an input method.
   - *The note.* Read whole bars at 1320, 760 and 483 points with the refusal and
     with the receipt: the note first, the verdict whole. What clears it and what
     does not (a hover, the wheel, a key release, a redraw, another answer). Two
     refused presses: one note. A refused press in one ask and then a second ask:
     no note carried over.
   - *S (f).* The mouse held in the field, Return, a drag left and right, release
     during the wait and after the answer; the same begun on a label, on a tree
     row, on the canvas (a drag of a point begun before Return).
   - *Other waits are not this one.* Input during a solve that is not an ask's
     wait (drawing with typed sizes; a Point's U; an ordinary Value edit) is as
     it was on `28549000` and `main`: a sample by your own earlier steps.
   - *Three lines of `main`.* N-431: the conditions on which a build's or a
     display's reply waits for a release are `main`'s again
     (`cx.fingers.any_areas_captured()` in `main.rs` and twice in `replies.rs`).
     Confirm by reading; and try one thing: a build's reply arriving while a
     refused press is down.
4. **What the tables prove.** For the 924 press cells and the 252 corrections:
   where each expected reading comes from (a hand figure, the settled control);
   whether both orders are given the same inputs, click times included (your
   fifth read's point); what a cell would not catch.
5. **The changelog** against the build: what it says of ignored clicks, of typing
   before and after them, of double clicks; what it lists as `main`'s too.

## Runs (yours)

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported first; offline, release.

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid -- dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: edit_gate:: editor_entry:: deferred_input::`
- `cargo test --release --offline -p solid -- visit::`
- `cargo test --release --offline -p solid -- actions::tests:: refresh::tests::drafts:: sections::tests::`
- `cargo test --release --offline -p solid -- replies:: worker_failures:: working_files::`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `cargo test --release --offline -p solid-viewport`
- the demos of your fifth read

Not yours: the app's whole crate, the volumes and every demo on the head merged
with `main`. That run is made after your read.

## Your report

First line: **"Clean by N-101"** or **"Not clean"** with the class of what you
found (N-284). A review is clean when it confirms no loss of work and no wrong
part or number. You judge this branch against the laws above (N-322): what `main`
does too is listed apart, with the build you saw it on; what the cut gives up by
decision is listed apart as well, with what the bar said. Then: findings, each
with the steps, what was shown and saved, what should have been; what held; the
take-outs with their failing lines; what the tables prove; the runs as a table
(command, exit, passed, failed, ignored, seconds); every probe you did not run;
the windows counted, each ended with `quit` and seen gone; the tree clean. Times
from `date`. Your last message is the report in full, the same text in
`report6.md`.

## Rules (unchanged; the ones that bite)

- You change nothing in the worktree: no commit, no edit left behind. Private
  tests and builds live in your folder or in an archive of the head with a target
  of its own.
- The app is started only hidden and private: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a
  file path, `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of its own. The `solid` binary has no
  `--help`: `solid --help`, `solid` alone or any unknown flag opens a real window on
  the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export
  STEP, and never Save a document with no path.
- End every window with the remote client's `quit` and see it gone; never `kill` or
  `pkill`. Other `solid` processes on this machine are not yours.
- No sleep as a wait. A run of more than a minute is a task you can stop, never
  detached.
- About 550 shell aliases: never type `patch` bare (`git apply` or `/usr/bin/patch`),
  no short bare word as a command or a helper's name; in zsh `"${b}:path"` and quoted
  globs.
- No web request. No installs.

## The head

`dimvalue1` at `e3686d76`: four commits on the `718de9eb` you read (`c2cac6da` and
`b62d31d3`, the tables; `7711df52`, the cut and the changelog; `e3686d76`, the three
lines of `main` restored and the source check narrowed). The follow-up's hand-back:
`docs/notes/2026-12-16/dimvalue1-round6-followup-handback-codex.md`.
