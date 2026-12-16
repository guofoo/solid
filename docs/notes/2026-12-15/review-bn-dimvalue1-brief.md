# Review BN: `dimvalue1`, Dimension asks for its value (brief for a Codex reviewer who wrote none of it), 2026-12-15

You are a reviewer on Solid, a CAD application in Rust on Makepad. An Opus engineer made
the Dimension command of a sketch ask for its value the moment a dimension is placed, on
branch `dimvalue1`. By the owner's rule (decision N-101) a repair is read and run by an
engineer who did not write it before it merges, and **a review is clean when it confirms
no loss of work and no wrong part or number**. For this branch "wrong" is: a typed value
that is lost, lands in another dimension or another field, or is saved as a number other
than the one typed; a dimension of another kind than the picks ask for; a key or a click
that is eaten; a sentence that says a value the file does not hold; a save that writes
something other than what the window shows. You judge the branch, not the whole program
(N-322): a fault that is the same on `main` is listed, not held against it. The first
line of your last message is **"Clean by N-101"** or **"Not clean"** with the class
(decision N-284).

## Read first

1. The rules of the house, appended to this brief after the line `---`. All of them bind
   you. Three matter most here:
   - **the app is started only hidden** (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file
     path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`), and ended with the remote
     client's `quit`, never a signal; the binary has no `--help` (`solid --help` or
     `solid` alone opens a real window on the owner's screen); never Open, Import, Save
     As or Export on a window, never Save a document with no path;
   - **no short bare word as a command** (the shell has about 550 aliases: `patch`, `cc`,
     `gpristine` and others do damage); use full paths (`/bin/cp`, `/usr/bin/patch`) and
     `git apply`; ask `whence -w <word>` when unsure;
   - **decision N-364:** read a value from the window whole with the node's `json=1`
     form, never from the compact tree; read typed text back before Return; say in the
     report how you read.
2. `/Users/edwardtan/git/solid-new/AGENTS.md` (who does what; "Done means"; "Checking the
   running app").
3. In `/Users/edwardtan/git/solid-new/docs/DECISIONS.md`: **N-357** (the measurement and
   the eight laws), **N-381** and **N-385** (what a demo's expectation may change),
   **N-389** and **N-391** (the table's hand-written kind and name; a dimension across a
   centreline is a radius from the picks alone and a diameter where the tool's label is
   placed across the line), N-373 (the gate of Edit Sketch, which this branch works
   beside).
4. In `/Users/edwardtan/git/solid-new/docs/notes/`: `2026-12-14/dimvalue1-stage1-handback-opus.md`
   (what was measured on `main`), `2026-12-15/dimvalue1-stage2-message.md`,
   `2026-12-15/dimvalue1-stage2-handback-opus.md` and the short hand-back after N-389
   (`2026-12-15/dimvalue1-stage2-n389-handback-opus.md`).

## The eight laws (N-357)

1. **Every placement of a driving dimension asks**, by the tool, by picks and then the
   command, and by a double click on a label: the dimension is selected alone, Value
   holds the focus with the whole value selected, and the bar says what it is and what
   the keys do ("Length 1 = 10 mm. Type its value and press Return, or Escape to keep
   10.", then the freedoms). Not Sketch Fillet, and not a size typed while drawing.
2. **No key is lost:** what arrives between the placing click and the focus is held and
   goes to the ask; while an ask is open a number entered in the bar's Size field goes
   to it.
3. **Return or Tab:** the value is reached, said, and the focus goes back to the canvas
   with the tool in hand; or nothing changes, the bar says the value it stays at and
   what holds it, and the ask stays open with the text selected.
4. **Escape steps back once:** the first ends the ask at the placed value, the next puts
   the tool down.
5. **A click elsewhere is never eaten** and never silent about the value: it takes the
   typed text first, the bar's answer begins with what became of it, then the click does
   what a click there does.
6. **Save during an ask** takes the typed text first under the same two sentences; with
   nothing typed it is a plain Save.
7. **A reference dimension asks nothing**, and digits or Return after it say that it
   measures the part.
8. **One function decides the kind from the picks for both routes:** two parallel lines
   picked first measure their gap.

Not built, by ruling (do not hold them against it): Undo stays two steps (the value,
then the placement); a refusal of one dimension too many stays as on each route; a
driven dimension in a sketch. Listed in N-357: a placing click that lands on an axis
places a distance to the axis; a semicircle with both ends fixed answers its radius as
redundant.

## Where

    /Users/edwardtan/git/solid-new/.worktrees/new/trialC     branch `dimvalue1`, head `87ea419a`
    your folder: /private/tmp/claude-501/s/283008210176/scratchpad/codex/review-dimvalue1/

`87ea419a` holds `main` at `5b57745f (with the names of a Loft's sides and typed Corners)`. The branch's own change is `git diff main HEAD`
there: files under `app/`, `demos/` and the changelog; nothing under `crates/` or
`vendor/`, and nothing in `app/src/edit_gate.rs`. You commit nothing and leave
`git status --short` empty. Every cargo command and both gate scripts run with
`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, and anything longer than a minute as a
task you can stop. **Take nothing out in that tree while a run builds or runs there:**
apply a cut with `git apply`, run the filter, take it back with `git apply -R`, see the
tree clean.

## What to do

**1. Replay the known faults** on hidden windows of this build, with real pointer and key
events through the remote client, each saved and the file read:
- the by-hand tester's steps: a line of 10; Dimension; click the line, click a place;
  type 1, 2, Return. The file holds a length of 12. Then the same with the number typed
  in the bar's Size field.
- the measurement's two of thirteen: digits typed at once after the placing click, with
  no wait between the click and the keys, thirteen times. Every one saved.
- picks first, then the command: nothing asked on `main`; the digits were dropped and
  Return gave the Line tool's sentence.
- two parallel lines picked first: a gap, not an angle, by both routes.
- a value that cannot be reached: the ask stays open with the typed text selected, the
  bar says the value it stays at and what holds it; the file is unchanged.
- a reference dimension (on a part's edges): digits and Return say it measures the part.

**2. Each law by every maker you can reach on a window** (a line, two points, a point and
a line, two parallel lines, a point across a centreline, an arc, two lines at an angle,
a circle, a point to the axis, a point to a part's edge, a point to a round rim; by the
tool, by picks and the command, by a double click on a label), in a plain sketch and in
a sketch on a face. For each: the bar's sentence whole, where the focus is, what is
selected, what the file holds after Save, and the drawn label. Where the value typed and
the value saved could differ, they are compared as numbers from the file.

**3. Take each repair out alone** and see the table fail on content, not on a panic. The
engineer lists eleven take-outs with their counts; do law 8's (after N-389 it must fail
in every state of its maker), law 2's two, law 4's and law 5's, and one of your choice.

**4. Read the table** (`app/src/dimensions/ask_table.rs`): which lists define the cells
(makers, states, keys): the program's own closed lists, so that a kind of dimension
added tomorrow joins or fails it, or lists written beside the test? What does a cell
compare with a figure or a sentence written by hand, and what with something the code
under test also made (N-386, N-389)? The 195 cells not made: is each reason true? Does
each cell enter where the window makes the state (the event dispatch, real key and text
events), or behind it?

**5. The gate of Edit Sketch** (N-373): the three orders the engineer tests. On a
window, on a part large enough that the check takes time (the hand-back of
`gatefew1`'s stage 1 names one), place a dimension and type while the check runs: by the
tool, by picks, by a double click. Nothing typed is lost or applied to the wrong state;
what is refused is said; after the answer the ask is as the laws say.

**6. The demos' diff** (`git diff main HEAD -- demos`): seventeen lines, by the
hand-back's table. Each against N-381's and N-385's rule: only the expected text
changed; a whole-sentence compare stays whole; a substring search takes words only the
new sentence says; no step, click, key or wait added, removed or reordered. For v0.30
line 271 say what the script no longer checks and where that is still checked.

**7. One step to the side.** Yours to choose; these are where I would look.
- *Keys:* Backspace and arrows in the ask; a minus sign, a decimal comma, an expression,
  letters, an empty text and Return; paste, which the engineer says is refused with a
  sentence; a second placing click before the first ask is answered; Cmd+Z during an
  ask; Delete with the ask open (does it delete the dimension or a character?).
- *Where the typed value goes:* two dimensions placed one after the other, typing
  fast: does a digit meant for the second land in the first? A dimension placed, then
  another selected by a click on its label, then digits.
- *Leaving:* Finish Sketch, another tool's button, a row of the tree, a toolbar button,
  Roll Back, the window losing focus, a resize, each with text typed in the ask. What
  becomes of the text, and does the bar say?
- *Undo and Redo* after an answered ask, after a kept one, after a click elsewhere took
  the text: the file after each against the steps.
- *Units and digits:* 12.3456789 typed; a value below the smallest length; an angle of
  0, 180 and 360; a radius of 0; what the bar says against what the file holds.
- *A point across a centreline* (N-391): by the tool with the label on the point's side
  and across the line, and by picks: which is made, what the bar calls it, and whether
  a person could tell from the window how to get the diameter. Is the value typed the
  one saved in each (a typed 40 as a diameter saves 40, not 20 or 80)?
- *The other tools the laws do not name:* Sketch Fillet and a size typed while drawing
  do not ask; a relation tool with picks held; the Size field with no ask open still
  does what it did.

## Runs

The build; `cargo test --release --offline -p solid -- dimensions:: dimension_edit:: fields:: edit_gate::`;
the source guards
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
`tools/gate/demos.sh demos/v0.5.sh demos/v0.8.sh demos/v0.10.sh demos/v0.12.sh demos/v0.22.sh demos/v0.30.sh demos/v0.31.sh`.
**Not yours:** the app's whole crate, the volumes and all the demos (they run at this
head on another machine).

## Report

Write `report.md` in your folder as you go, and make your last message the report in
full: the first line as above; each finding with its steps, what was read, the file's
value and the class; each replay; each take-out with the cells you saw fail; what the
table holds by hand and what it does not; the demos' diff line by line; each run's
command, passed, failed, ignored, seconds; **every probe you did not run**; how many
hidden windows, each ended with `quit` and seen gone; the tree clean, nothing of yours
running.
