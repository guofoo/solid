# Review BM: `toolwrap1`, toolbars that wrap and rows that do not change (brief for a Codex reviewer who wrote none of it), 2026-12-15

You are a reviewer on Solid, a CAD application in Rust on Makepad. An Opus engineer made
the window's toolbars take further rows where one does not hold them, on branch
`toolwrap1`, in two rounds. By the owner's rule (decision N-101) a repair is read and run
by an engineer who did not write it before it merges, and **a review is clean when it
confirms no loss of work and no wrong part or number**. For a branch about where buttons
stand, "wrong" is: a button that is cut or cannot be pressed at a width the changelog
says is served; a press that does something other than the button under the pointer says
(the control moved between the look and the click); a control whose place changes within
a mode against the law below; a typed number that lands in another field than the one it
was typed into. You judge the branch, not the whole program (N-322): a fault that is the
same on `main` is listed, not held against it.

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
   - **the last rule, decision N-364:** read a value from the window whole with the
     node's `json=1` form, never from the compact tree, and say in the report how you
     read rectangles and texts.
2. `/Users/edwardtan/git/solid-new/AGENTS.md` (who does what; "Done means"; "Checking the
   running app").
3. In `/Users/edwardtan/git/solid-new/docs/DECISIONS.md`: **N-357** (its last part: the
   law for `toolwrap1`) and **N-370** (the law added before this review).
4. In `/Users/edwardtan/git/solid-new/docs/notes/`: `2026-12-14/toolwrap1-brief.md`,
   `2026-12-15/toolwrap1-handback-opus.md` with `toolwrap1-evidence/`,
   `2026-12-15/toolwrap1-round2-message.md` and
   `2026-12-15/toolwrap1-round2-handback-opus.md` (what was built, its tables, its
   take-outs, what the engineer did not run).

## The two laws

**N-357.** At every width the window can take, every button of the toolbar in hand is on
the window and can be pressed; where one row does not hold them the toolbar takes another
and the view gives the height; at widths where one row holds them nothing moves.

**N-370.** Within one mode (a part, a sketch, a sketch on a part) and one width, the
toolbar's rows and every control's place are the same whatever tool is in hand, whatever
is selected and wherever a gesture stands. A control that can appear has its room; words
that change have one room.

Taken by the architect as the engineer made them, and listed in the branch's changelog
under "Still open" (do not hold them against it; do say if one is worse than its line
says): no least width for the window; a separator that begins a wrapped row; the 3 points
at 1,320 in a sketch on a face; the hint that shows only while the size field is empty;
Section and the Mirror, Plane and Delete questions bringing a bar of their own, as on
`main`.

## Where

    /Users/edwardtan/git/solid-new/.worktrees/new/trialB     branch `toolwrap1`, head `999069f9`
    your folder: /private/tmp/claude-501/s/283008210176/scratchpad/codex/review-toolwrap1/

`999069f9` holds `main` at `a0996433`. The branch's own change is `git diff main HEAD`
there: twelve files, all under `app/` and the changelog; `git diff main HEAD -- demos` is
empty and must stay so. You commit nothing and leave `git status --short` empty. Every
cargo command and both gate scripts run with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`,
offline, and anything longer than a minute as a task you can stop. **Take nothing out in
that tree while a run builds or runs there:** apply a cut with `git apply`, run the
filter, take it back with `git apply -R`, see the tree clean.

## What to do

**1. Replay the known faults** on hidden windows of this build, reading rectangles from
the window (`json=1`), not from the tests:
- by-hand 16's finding 8: at 760 points wide, in a part, a sketch and a sketch on a
  face, is every button of every bar whole, and does a click at its centre do what the
  same button does at 1,320? Then at 240, 480, 1,000 and two widths of your own.
- N-370's case: in a sketch on a part at 1,320, choose Circle, then Line and place one
  corner, then a second (a line between corners), then Sketch Fillet. Does any control
  or the view move? What does the size field's hint read in each, and the caption?
- the first round's own fault: the four demos that had to be edited. `git diff main HEAD
  -- demos` is empty; run `tools/gate/demos.sh demos/v0.3.sh demos/v0.8.sh demos/v0.10.sh
  demos/v0.12.sh demos/v0.33.sh` and see five pass.

**2. Take each repair out alone** and see its table fail on content, not on a panic. The
engineer lists: the wrap itself (540 of 590 and 697 of 1,286 cells); the caption's words
put back (547 of 2,950, and `fillet_first`); the room for the size field never shown (236
of 2,950, and the panel's test); the hint not synced (`fillet_first`); the hold from
press to release (`the_view_does_not_move_while_a_pointer_is_held`); the room for the
words about the part's edges. Report the failing cells you saw beside its counts.

**3. Read the tables** (`app/src/tests/toolbar_wrap.rs`, `toolbar_wrap/main_1320.txt`,
`app/src/sketch_copies/panel_tests.rs`, the changed lines of
`app/src/sketch_ui/picking/tests.rs` and `app/src/commands/tests.rs`).
- The law's table compares each cell with "the mode's own as it opened", which the code
  under test also makes. What holds the opening state itself to something outside the
  code: is `main_1320.txt` truly `main`'s window (build nothing on `main`; compare it
  with a hidden window's rectangles at 1,320 on this branch and with the pictures in the
  notes), and what holds the other 58 widths?
- Which lists define the cells: the tools, the gestures' stands, the selections, the
  widths? Are they the program's own closed lists, so that a tool added tomorrow joins
  the table or fails it, or a list written beside the test? What of the class is not in
  them?
- Does each cell enter where the window makes the state (a click on the button, a press
  in the view), or behind it?

**4. One step to the side.** Yours to choose; these are where I would look.
- *Things that change within a mode and are not in the table:* an edge, a face, several
  rows, a sketch's line or point selected; a feature's tool in hand in a part with its
  picks made (Fillet, Chamfer, Shell, Hole, Mirror, a Pattern, Loft, Measure); Roll
  Back on; a part hidden; an approximate body's notice; a document with a failed row;
  Edit Sketch entered from a row against a new sketch; the words about the part's edges
  at their longest; Dimension's panel open; a relation tool with picks held.
- *Widths:* between the 59; the window made narrower and wider while a tool is in hand,
  while a line stands between corners, and while a button is held down. Does a resize
  alone lose the corner already placed, the picks, or the typed text?
- *The hold from a press to its release:* a press that is released outside the window, a
  press that starts on a toolbar button and ends on the view, a second button pressed
  while the first is down, a key that changes the mode while a button is down, a press
  that never gets its release (the window loses focus). Can the rows stay held for good,
  so that a bar the mode needs never comes? If you cannot make one of these with the
  remote client, say so; do not guess.
- *The size field and "in the panel":* with Sketch Row and Ring asking for their fields,
  where does a number typed on the keyboard go, and does a script that counts the
  window's text fields find the same field first as on `main` (the engineer's first form
  broke demo v0.33 by this)? After the Row is made or left with Escape, is the size
  field back, empty, with the right hint, and does a size typed then do what it does on
  `main`?
- *The merge with `main`:* `rectsize1` (a size typed for a selected rectangle, circle or
  slot, with its receipt "Width 60 mm. The centre moved to …") and `barfit4` (the status
  bar's words, the "(notice)" mark in the tree's rows). Does the caption staying "Size",
  the hint, or the room change what a typed size does or says for any of them? Does a
  hint ever say a thing the field will refuse (Circle selected with Pick against the
  Circle tool in hand; "20 or 20 45deg" where an angle is not taken)?
- *A click that lands elsewhere:* at every width you try, after any change that adds or
  removes a row at a change of mode (entering a sketch, Sketch on Face, Finish Sketch),
  press where a button was a moment before. What is pressed?

**5. Runs** (command, passed, failed, ignored, seconds for each):
- `cargo build --release --offline -p solid -p solid-remote-client`
- the branch's tables and the guards that read the sources:
  `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines:: tests::toolbar_wrap::`
- `cargo test --release --offline -p solid -- sketch_ui:: sketch_tools:: sketch_copies::`
- the five demos above.
**Not asked for, and say so under what you did not run:** the app's whole crate (the
architect runs it once at this head on another machine, decisions N-342 and N-374, and
you will not repeat it); the whole of `tools/gate/demos.sh` and `tools/gate/volumes.sh`
(the engineer runs both at this head); the model's and the engine's crates (the branch
changes no file of theirs; check that it is so).

## The report

Your last message is the report; write it to `report.md` in your folder as well. **Its
first line is "Clean by N-101" or "Not clean"**, and if not clean, by which class: a
button cut or not pressable, a press that does another thing, a control that moves
within a mode, a typed number in the wrong field, the merge with `main`, or another
(decision N-284). Then: each replay with the rectangles and words you read; each
take-out with its failing cells; the tables as you read them; each step to the side with
what you did and saw, findings numbered with the exact steps, what the window showed and
the file; each run; **every probe you did not run**; and the end state: the tree clean,
every hidden window you started ended with `quit` and seen gone (the pids), nothing of
yours running. The owner has a window of the app open and other agents have hidden ones:
touch only what you started.
