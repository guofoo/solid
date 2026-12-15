# Review BH, third read of editwait1 (message to the same Codex reviewer), 2026-12-14

Round 3 is in, by a fresh engineer who started from your report: branch `editwait1`, head
`93df360b`. The hand-back is
`/Users/edwardtan/git/solid-new/docs/notes/2026-12-14/editwait1-round3-handback-opus.md`
(in the main checkout); the ruling it answers is decision N-348 in `docs/DECISIONS.md`:
an input the window refuses while the part's edges are being checked is **refused whole
and first**: (a) nothing in hand changes, and (b) the same input after the answer writes,
byte for byte, the file of the control that waited. The gate is now asked where each
input enters (the view's click and drag, a pick, a key, the size bar's Return and Apply,
a button's command, a typed field at the top of the action batch); a pick a command
waits for is `Input::Pick`; while a typed value is in hand its Return, its blur and any
input that would take it are refused and the text and focus stay (Escape is not
refused); and the view counts its own taps and forgets a refused one
(`crates/viewport/src/view/drag.rs`, `Taps`).

## Where you read: a new place

Since your second read the port to the updated platform has been merged into `main`
(decision N-354). The trial for this read is on that `main`, and it is the first time
this branch is built on the new platform:

    /Users/edwardtan/git/solid-new/.worktrees/new/trialC     branch `trial/editwait1-port`, commit `7702fd1f`

**Work there, not in `.worktrees/tester`.** Your session's own directory is the old
trial on the old platform's copy: start every command with
`cd /Users/edwardtan/git/solid-new/.worktrees/new/trialC &&` (or give the path), and
keep your scratch in your folder as before. The trial's `target/` is cold: the first
build is a full one. The old trial and its binaries stay as they are; you may run them
hidden to compare.

The merge had one conflict, the changelog, which I resolved (the piece stands under
"v0.34.6 (in work, untagged)" beside the others); `app/src/features.rs` merged by
itself. Outside the changelog the trial's change against `main` is the branch's own 27
files.

## What this read is for

**1. Your three findings, replayed on the trial with your own scripts.** The pick a
command waits for (Horizontal on both lines; Point 9 from (-33, 45) to (-30.96, 35.19));
the typed field at Return and at the 19 buttons (14 put back to 12; 3600 mm3 for 4200);
the refused click counted as a first tap (8 curves and 3600 for 9 and 3675). For each:
(a) and (b) of the law, the file against the control's byte for byte.

**2. Each mechanism taken out alone** (picks, fields, taps): the named cells and the
sweep's cells that fail, on content. The engineer counts 4, 11 and 13; 22 and 25; 4 and 1.

**3. The table.** Your sweep is now 37 states and 1003 cells with a row for a pick. Does
it enter where the window's inputs enter, in every row (a real pick through the view's
click, a press that first blurs a typed field), or does any row set the state behind
that place? The engineer says your `pick-aim.py -wait` runs are no longer controls,
because they give a command's first pick during the check, which the law now refuses:
judge that.

**4. One step to the side of each mechanism.** What the new doors could have broken or
left open:
- **A value in hand during the check refuses everything that would take it, Save and
  the tree's rows included.** Can a person be held there, or lose the value: a check
  that takes long or whose build fails (N-331 lets the sketch be edited then); the
  window's close and its prompt; Undo and Redo with the value in hand; Tab to a second
  field; a second value typed in another field; Escape, then the same value typed
  again; Finish Sketch; a resize.
- **The view's own count of taps.** Every reader of a double click (a label's double
  click that opens its value, the end of a path or a line chain, whatever else the app
  and the view read): unchanged where nothing is refused, on hidden windows; and a
  refused press followed by one, two and three more.
- **Keys and the size bar at their entry:** every key of the editor's list while the
  gate is closed with a tool half used (a line half drawn, a path, a typed size in the
  bar), and the same keys after the answer; a copy's Apply.
- **What is still taken during the check** (picking with no command waiting, hover,
  the view, a change of tool, Undo and Redo, Backspace, a rename, the ways out): each
  changes nothing it should not, and the saved file says so.
- The rolled-back sketch's sentence and its saves, and the seven lines of your first
  read: as they were.

**5. The runs on the trial**, each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`,
offline, as tasks you can stop: the build; `edit_gate::` (the named cells and the
sweep); `sketch_tools::`, `savehand`, `dimensions::`; the viewport's crate; the guards
that read the sources
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
`tools/gate/demos.sh` (all 34; `demos/v0.31.sh` is changed by this branch);
`tools/gate/volumes.sh`.

Not asked for on this trial: the app's whole crate. The engineer ran it at this head on
the old platform (1,371 passed, none failed), and by decision N-353 (point 2) a branch
written before the port takes the new `main` with the set above; the whole workspace
runs once on the merged tree before the next tag. List it under what you did not run,
and run it if what you find gives you a reason.

## The report

`report3.md` in your folder and its substance as your last message. **Its first line is
"Clean by N-101" or "Not clean"**, and if not clean, whether by this class (a refused
input that changes something), by a difference between the platforms, or by another
class (decision N-284). A review judges its branch: a fault of `main`'s by a route the
branch does not touch is reported and does not hold it (N-322). Then: what you replayed
and its figures; each put-back's failing cells; each run's command, passed, failed and
ignored, seconds; every probe you did not run. The rules of your first brief hold: the
app only hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, private
`SOLID_DATA_DIR` and `SOLID_LOCK_DIR`), ended with `quit`; the binary has no `--help`;
no bare short word as a command; you change no file of the trial and commit nothing.
