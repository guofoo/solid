# Review BT, second read: finishsay1, round 3 (message to the Codex reviewer), 2026-12-16

Your report of this morning ("Not clean", four findings: a correction typed over a
rounded text not saved; two Circular Patterns both "over 360 degrees" at 48,000 and
72,000 mm³; a Sketch on Face direction lost after a failed build; a long name
cutting the step off the bar) went to the engineer as decision N-415. Its round 3
is in: `finishsay1` at `2c3904e7`, nine commits on the `8facdb90` you read. Read it
again, in the same worktree (`/Users/edwardtan/git/solid-new/.worktrees/new/port1`,
clean at `2c3904e7`), with your folder as before; this read's report is `report2.md`
in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-finishsay1/`.

Read first, in the main checkout (`/Users/edwardtan/git/solid-new`, never edited):
- `docs/DECISIONS.md`, row N-415 (the laws) and row N-427 (this round in).
- `docs/notes/2026-12-16/finishsay1-round3-message.md`: what the engineer was asked.
- `docs/notes/2026-12-16/finishsay1-round3-handback-codex.md`: what it says it
  built, its tables with their red counts, its take-outs, its windows, its runs.
  Its evidence is in
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/stage5/`.

## The laws you are judging against (N-415)

**Law N (c): what was typed is what is held.** Whether a field was touched is a
fact kept from the edits made in it, never a comparison of two texts. A field left
untouched writes nothing.

**Law N (d):** where a number's text hides which thing was built, the sentence says
which.

**Law N (a)** for Properties' own sentences: a point's coordinates and a circle's
diameter are read as the field holds them.

**Law F:** every answer that leaves the picker armed ends with the next step, and
the step is never what the bar cuts: a name in a direction is shortened in its
middle by one function.

## What the engineer says it built

- *N (c):* the edit is remembered on the bound control (`actions.rs`,
  `panel_text.rs`); the remote input path records a replacement by the same text;
  Return, blur, Save, held input and the worker's hand-offs use that fact;
  rebinding, completing the edit or Escape clears it.
- *Something it added on the way:* retyping a value an outline already holds made
  the solver run again, and it could move coordinates in their last digits or
  refuse a corner. The last outline value applied is now remembered (the document,
  its revision, the owner, the field, the parsed value: `State::already_solved` in
  `panel_text.rs`), and the same request again answers "Outline unchanged" and
  changes nothing.
- *N (d):* the construction is named beside a number that hides it: "360 degrees
  (stops short)" and "(full circle)" for a Circular Pattern; "partial turn" and
  "full turn" for a Revolve; "positive draft", "negative draft", "no draft";
  "flat top", "pointed", "narrows", "cylindrical", "widens" for a Cone. In the
  receipt, the caption beside the tree's button and Properties' heading. Two demo
  lines (`demos/v0.7.sh`, `demos/v0.11.sh`) and two cells of the Save table gained
  "(full circle)".
- *N (a):* Properties' point and circle sentences through `field_number`.
- *F:* the armed picker has a failure of its own that keeps the step
  (`finish/support.rs`); names in directions are shortened by
  `refresh.rs::direction_name` (19 + 7 characters where the name is said twice,
  33 + 13 for curved faces and edges, 25 + 10 otherwise), at every width.

## What I ask of this read

1. **Your four findings first, by your own steps, in windows,** with the saved
   file read each time.
2. **Each repair put back** (six take-outs are listed): yourself, each alone, and
   see the tests fail on content.
3. **One step to the side.**
   - *Touched and untouched, by every door.* The fact is kept from edit events:
     look for a way to change a field's text that leaves no such event (paste, cut,
     a drag of selected text, Undo inside the field, an IME's composition, the
     remote `type` against real keys, select-all and one character then the same
     character back), and for a way to raise the fact without changing anything
     (focus, selection, a click, arrow keys). For each: is the file changed when
     nothing was meant, or kept when something was?
   - *One field's fact does not travel.* Edit a field, move the selection to
     another row so the panel rebinds, come back: does the other row's field, or
     this one, carry a stale fact? Two fields edited before one Save. A field
     edited, then the document replaced (New, Undo of the row's creation).
   - *"Outline unchanged".* It must never swallow a value that is not already
     there. Type a value; change the outline by another road (drag a point, Undo,
     an edit of another dimension of the same outline, a change of the support
     the sketch follows); type the first value again: it must go through. And the
     same value typed in another spelling (20, 20.0, 2e1, 0.7874in): what is
     answered and saved.
   - *N (d)'s words, everywhere the number is.* The engineer names the receipt,
     the tree's caption and Properties' heading. Look for the same number said
     without its word: the row's second line, a hover, the history's Undo and Redo
     sentences, a failure's sentence, the Save table, Measure, an exported name.
     And the thresholds it did not list: any field of its 128 where two stored
     values that read alike build different things. It says it did not exhaust
     them; name one it missed, or say you found none and where you looked.
   - *The step after a failure, at narrow widths.* Its bar at 760 points has the
     step in the middle and the failure's sentence after it. At 483 and 600: is
     the step still whole, or cut?
   - *Names shortened.* Two parts whose long names share their first 19 and last
     7 characters: can the person tell which is hidden? Names with wide glyphs,
     with the ellipsis already in them, of exactly the budget and one more.
   - *What moved.* The construction words stand beside the tree's button and
     once broke a demo by a second line: read the tree at 1320, 760 and 483 with
     a long row name and the words.
4. **What the tables prove.** For the 2,277 field exits: what is driven (real
   key events, or the text set and an event sent), what is asserted (the saved
   bytes, against what), what a cell would not catch. For the 192 fitted
   directions the same.
5. **Your earlier replays that held** (the first read's examples, Show and Roll
   Forward, the untouched fields byte-equal): once more, briefly.

## Runs (yours)

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported first; offline, release.

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid -- field_numbers::`
- `cargo test --release --offline -p solid -- bar_answers:: bar_fit:: bar_history:: finish::`
- `cargo test --release --offline -p solid -- fields:: panel_text:: patterns:: dimensions:: dimension_edit:: deferred_input:: edit_gate::`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `tools/gate/demos.sh demos/v0.7.sh demos/v0.11.sh demos/v0.21.sh` and the demos
  of your first read

Not yours: the app's whole crate, the volumes and every demo on the head merged
with `main`. That run is made after your read.

## Your report

First line: **"Clean by N-101"** or **"Not clean"** with the class of what you
found (N-284). A review is clean when it confirms no loss of work and no wrong
part or number. You judge this branch (N-322): what `main` does too is listed
apart, with the build you saw it on. Then: findings, each with the steps, what
was shown and saved, what should have been; what held; the take-outs with their
failing lines; what the tables prove; the runs as a table (command, exit, passed,
failed, ignored, seconds); every probe you did not run; the windows counted, each
ended with `quit` and seen gone; the tree clean. Times from `date`. Your last
message is the report in full, the same text in `report2.md`.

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
