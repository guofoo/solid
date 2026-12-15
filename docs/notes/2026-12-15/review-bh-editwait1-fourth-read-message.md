# Review BH, fourth read of editwait1 (message to the same Codex reviewer), 2026-12-15

Your third read's two findings (Close during the check; the double click after refused
presses) were ruled on in decision N-360, and two rounds answer it. Read first, in the
main checkout:

- `/Users/edwardtan/git/solid-new/docs/DECISIONS.md`: **N-360** (the design is questioned:
  the doors stay and two closures are made by construction, A and B; and a trigger, below)
  and **N-366** (what came back; the merge with `main`; the guard widened);
- `/Users/edwardtan/git/solid-new/docs/notes/2026-12-15/editwait1-round4-handback-opus.md`
  and `editwait1-round4b-handback-opus.md` (the same engineer's two hand-backs);
- the last rule of `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`
  (decision N-364): the remote client's compact tree prints at most 40 characters of a
  value. Read every field, bar and panel text whole with the node's `json=1` form, and
  after typing over a field read its text back before Return. A review lost a finding to
  this yesterday.

## Where you read

    /Users/edwardtan/git/solid-new/.worktrees/new/trialC     branch `trial/editwait1-port`, head `84242704`

The same place as your third read, ten commits on. It now holds `main` (merge
`79b42538`), which brought `rectsize1`: a typed Width, Height, Diameter, U, V or Corners
in a sketch either reaches its value with every constraint kept or changes nothing and
says what holds it (decisions N-352, N-358, N-362). Your session's own directory is
another worktree: start every command with
`cd /Users/edwardtan/git/solid-new/.worktrees/new/trialC &&`. You change no file there
and commit nothing; a take-out is applied with `git apply`, run, reversed with
`git apply -R`, and never while a run builds or runs in that tree (do them after the
whole run, or in a private copy with its own target folder).

## What stands to be judged

**A.** A typed field has one door, `commit_fields`, which answers `Taken`, `Nothing` or
`Refused` and whose answer no caller can drop; every caller stops on `Refused`, the
window's Close and Quit among them. A guard that reads the sources lists the callers
(`tests::sources::every_caller_of_commit_fields_stops_on_refused`), and a second one
lists **every place that applies a field's exit**
(`…every_place_that_applies_a_fields_exit_is_the_door_behind_it_or_asks_it_first`). That
second guard found two routes before you did: a file dialog's answer (the typed 14 was
marked taken and the field showed 12 after the check) and a field's Return while input
is held (queued, its replay would apply the text while the gate is closed). Both are
closed by asking the door's verdict first.

**B.** The view counts its own presses (time and place, by the platform's public
constants, a cycle of three); a refused press is forgotten; the platform's `tap_count`
is no longer read.

**C.** The sweep's record of what is in hand has the key focus and the view's count, and
the test window is drawn (round 3's focus checks were vacuous: the engineer's finding).

**The trigger (N-360), so that your first line can be acted on.** This is the last round
on the present design. If this read finds another route **of this class** (an input
while the part's edges are being checked that changes the sketch, writes a typed field's
text, loses it, or leaves a count behind that makes a later press do something else),
there is no fifth round of doors: the gate is cut to what holds and the design is
changed. So for each finding say plainly whether it is of this class, with the exact
steps, the figures against a waited control, and whether it is the same on `main`.

## What to do

**1. Replay your third read's two findings** on hidden windows of this build against
their waited controls (the files' bytes and the volumes): Close with the 14 typed,
clean and unsaved, once and twice; the tap cases after Undo and after Redo; the label's
double click with Dimension in hand and with a field in hand.

**2. Take each closure out alone** and see its rows fail on content: A (the door never
answers `Refused`); one caller that drops the answer (the guard, and its rows); B; the
dialog's closing; the held Return's closing; **and the closing in `apply_deferred_field`
alone, which the engineer did not take out and which has no row**.

**3. Read the tables and both guards.** The doors (16 rows), the doubles (three tables
of 36), the sweep, the new table of sizes (60 rows). Where does each row enter, and what
is still given behind the real entry (the engineer lists it: a press reaches the view as
`MouseDown` but is marked handled; a button's focus change; Close and Quit after the
answer)? Is any expected value made by the code under test? **The guards:** grep for
yourself every place in `app/src` outside the tests that reads a text field's text or
applies an exit (`inspect_view.rs`, `panel_text.rs`, `extrusion_ends/pick.rs`,
`save_hand.rs`, `field_choices.rs` make or read exits too) and say whether one is
missing from the tables, and whether the "behind the door" rows are true.

**4. One step to the side, on hidden windows where a test cannot reach.**
- **The held exit's replay**, which only the guard holds. The engineer's steps: input
  held, Undo queued, Length 1 typed with Return and queued while the gate is open, the
  hold ends, the Undo replays and starts the check, the field's replay is refused. Make
  it happen and say what the window does and what the file holds, against a control.
- A file dialog cannot be driven on a window (Save As, Open, Import and Export are never
  pressed: they put a native panel on the owner's screen). That route is judged from its
  rows and the code; say so under what you did not run.
- `rectsize1` together with the gate, on a rectangle that follows the part (converted,
  on an edge, along an edge): during the check Properties shows no size at all (law 3 of
  N-323); after the answer a typed Width does what `main` does. And the changed
  expectation of `be64e30d`: Width 50 on a rectangle held Equal to the part's edge now
  stays, with `rectsize1`'s sentence: is that `main`'s behaviour?
- `84242704` changed `rectsize1`'s grid so that the display worker answers before it
  types. Its expected outcomes are said to be unchanged: check the diff, and that the
  grid still bites (take out the block `if ordered && seed.rectangle` in
  `crates/model/src/document/sketch/loops.rs`: 18 cells failed on `main`'s side of it).
- B beside the platform: a third press, a press far away between two near ones, two
  presses half a second apart, a press on another widget between, a refused press
  between two accepted ones at each of those; in part mode, the double click that
  inspects a part.
- Anything else of yours. Known and listed, not held: every Undo and Redo makes the
  sketch wait again (`gatefew1`); the remote client's `ui type` leaves text showing in a
  second field until the panel is refreshed.

**5. Runs** on the trial, each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, as
tasks you can stop (command, passed, failed, ignored, seconds):
- `cargo build --release --offline -p solid -p solid-remote-client`
- **the app's whole crate, once, started first:** `cargo test --release --offline -p solid --no-fail-fast`
  (decision N-342: the first whole run of this branch with `rectsize1`; about three
  hours on the machine as it is loaded now). A failure is reported with its test's name
  and message, and whether it fails on `main` too if you can tell.
- `cargo test --release --offline -p solid --bin solid -- edit_gate:: tests::sources::`
- `cargo test --release --offline -p solid --bin solid -- fields::tests::size dimension_edit::`
- `cargo test --release --offline -p solid-viewport` (the branch changes the view's press handling)
- the guards that read the sources:
  `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `tools/gate/volumes.sh` and `tools/gate/demos.sh`.
Not asked for: the model's and the engine's crates (the branch changes no file of theirs
beyond what `main` brought; check that and list them under what you did not run).

## The report

`report4.md` in your folder and its substance as your last message. **Its first line is
"Clean by N-101" or "Not clean"**, and if not clean, whether by this class (as the
trigger defines it), by the merge with `main`, or by another class (decision N-284). A
review judges its branch (N-322). Then: each replay with its figures; each take-out's
failing rows; the tables and guards as you read them; each step to the side; each run;
every probe you did not run; the tree clean, every hidden window you started ended with
`quit` and seen gone, nothing of yours running. The rules of your first brief hold: the
app only hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, private
`SOLID_DATA_DIR` and `SOLID_LOCK_DIR`), ended with `quit`; the binary has no `--help`;
no bare short word as a command.
