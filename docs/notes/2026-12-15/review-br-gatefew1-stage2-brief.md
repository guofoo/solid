# Review BR: `gatefew1` stage 2, Edit Sketch opens on a checked answer and input belongs to the mode on screen (brief for an Opus reviewer who wrote none of it), 2026-12-15

You are a reviewer on Solid, a CAD application in Rust on Makepad. A sketch can follow
edges of the part it stands on. Opening it for editing before the part had been rebuilt
let an edit be written against edges that were not yet the real ones (a point saved near
-5 mm that belonged at 22.5; a solid of 1,620 mm³ that should be 3,600): a wrong part.
The last version held that with a gate that refuses input inside the open sketch while
the check runs. A Codex engineer is replacing the gate in two stages on branch
`gatefew1`; this is the first: **the editor opens only once the check has answered, the
part stays on screen until then, and whatever a person does meanwhile is done to the
part.** By the owner's rule (decision N-101) it is read and run by an engineer who did
not write it before it merges, and **a review is clean when it confirms no loss of work
and no wrong part or number**: here, no edit written against unchecked edges, no input
that lands in a mode the person was not looking at, nothing typed or clicked that
disappears, no request that leaves the window stuck. You judge the branch, not the whole
program (N-322): a fault that is the same on `main` is listed, not held against it.

## Read first

1. `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`: the rules of the
   house. All of them bind you. Three matter most here:
   - **the app is started only hidden** (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file
     path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`), and ended with the remote
     client's `quit`, never a signal; the binary has no `--help` (`solid --help` or
     `solid` alone opens a real window on the owner's screen); never Open, Import, Save
     As or Export on a window, never Save a document with no path;
   - **no short bare word as a command** (the shell has about 550 aliases: `patch`, `cc`,
     `gpristine` and others do damage); use full paths (`/bin/cp`, `/usr/bin/patch`) and
     `git apply`; ask `whence -w <word>` when unsure; in zsh quote globs, and write
     `"${b}:path"`, never `$b:path`;
   - **read every text of the window whole** with the remote client's `json=1` form (its
     compact tree cuts a value at 40 characters), and say in the report how you read
     them.
2. `/Users/edwardtan/git/solid-new/AGENTS.md` (who does what; "Done means"; "Checking the
   running app": a check waits for something it can observe, never for the clock).
3. In `/Users/edwardtan/git/solid-new/docs/DECISIONS.md`: **N-382** (the measurement, the
   five laws, the two stages, what was cut), **N-399** (what came back, and the
   architect's merge), N-373 and N-378 (the gate as it merged, with three findings left
   open), N-323 (the fault itself), N-392 (the toolbars that wrap, which `main` brought
   into this branch).
4. In `/Users/edwardtan/git/solid-new/docs/notes/2026-12-15/`:
   `gatefew1-stage1-handback-codex.md` with `gatefew1-stage1-evidence/` (the
   measurement; it names the documents: a small part and the by-hand stair part),
   `gatefew1-stage2-handback-codex.md` with `gatefew1-stage2-evidence/` (what came
   back), and `review-bh-editwait1-fourth-read-report.md` (the last read of the gate,
   whose known faults are yours to replay).

## Where

    /Users/edwardtan/git/solid-new/.worktrees/new/trialD     branch `gatefew1`, head `05aa8818`
    your folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewBR/

`05aa8818` is the engineer's head `f973df17` with `main` merged in by the architect.
`main` brought the toolbars that wrap (`toolwrap1`). Three conflicts, both sides kept in
each: in `App::handle_event` (`app/src/main.rs`) the branch's
`self.entry_press.observe(event)` and `main`'s `self.hold_toolbar_rows(cx, event)` both
look at the event first; two small functions side by side in `app/src/tree_menu.rs`; the
changelog. **Nobody has built that merge: build it with its tests before anything else**
(`cargo test --release --offline -p solid --no-run`); if it does not build, stop and
report that. The branch's own change is `git diff main...HEAD` (`app/` and eight lines
of `crates/viewport`; nothing in the model, the engine or under `vendor/`: check). You
commit nothing and leave `git status --short` empty. Every cargo command and both gate
scripts run with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, and anything longer
than a minute as a background task you can stop and wait for. Take nothing out in that
tree while a run builds or runs there: use a private archive of the head with its own
target folder (`git archive`).

## What to do, in this order

**1. Where the two branches meet: the change of mode on a narrow window.** `main`'s
toolbars keep their rows from the first press of a mouse button to the release of the
last, and a sketch's toolbars take more rows than a part's when the window is narrow (at
760 points, seven against five), so the view moves down when the editor opens. This
branch changes the mode "when no button is down". On hidden windows at 760, 1000 and
1320 points, on the stair part (where the wait is long enough to act in):
- a press held in the view, on a toolbar button, on the tree, while the answer arrives:
  is the part still on screen until the release, and what does the release do?
- a click placed just after the editor opens, at a place that was a face of the part a
  moment before: what does it hit, and is it what the person saw at the press?
- a double click whose first half lands in the part and whose second lands after the
  opening;
- digits typed before, across and after the opening: where does each go, and is any
  lost or put in a field of the other mode?
A press that begins in one mode and ends in the other, or a click that lands on
something that moved under it, is the finding this step exists for.

**2. Replay the known faults** on hidden windows: the fault itself (change the part
upstream, ask for Edit Sketch at once by each of the six ways: the toolbar, a double
click on the row and on the name, the sketch's menu, the feature's menu, a Hole's Edit
points; make the first edit; save; read the file: 22.5 mm, a diameter of 75, 3,600 mm³,
150 on the stair part); and the three findings the last read of the gate left open
(its report): say for each whether this stage ends it, leaves it for stage 3, or
changes it.

**3. Take the repairs out,** each alone in a private archive: the engineer lists six
(the second maker of an editor; entering under a button; a queued part click reaching
the sketch; a new selection not ending the request; the receipts lost at the work
bound; a tap carried into the editor). See each fail on content.

**4. Read the table** (`app/src/editor_entry/tests.rs`): six ways by five answers by
ten orders is 300; 126 are run and 174 are said not to be able to happen. Go through
the exclusions: is each one a combination that cannot happen, or one that was hard to
make? Which of the asserted figures are written by hand (22.5, 75, 3,600) and which are
read back from the program? The table runs without a window, with picks and replies it
controls: what of a real window's order of events can it not show?
And the older tests: the engineer says 19 of them now go through a shared setup that
first asserts the part and its wait, then "recreates the former state" by the one
test-only way round the constructor (`State::enter_editor`). Is that bypass compiled
only for tests? Are the states those 258 cells of the gate now test still states a
person can reach (an Undo inside an open sketch does), or only states the bypass makes?

**5. One step to the side.** Yours to choose; these are where I would look.
- *While the request waits, the part is the part:* select another row, another sketch
  (a new request for that one?), a face in the view; change a field of the part and
  press Return; Undo and Redo; take a tool (Fillet, Measure, Sketch on Face); Roll Back;
  hide or show a part; open the tree's menu and a question (Delete); Fit, orbit, Save;
  Edit Sketch pressed again. For each: the bar's words, whether the request ended and
  said so, whether the thing done was done, and that no editor opens afterwards on its
  own for a request that had ended.
- *The ends of a request:* Escape alone, Escape with a field in hand, with a menu open;
  the answer that arrives just after Escape (a stale answer must open nothing).
- *An answer that does not come or comes badly:* a sketch under Roll Back; a failed
  feature upstream and its recovery; a lost reference (opens with its repair words, as
  on `main`?). Can a request wait for ever with the window still usable and the bar
  true? (The engineer lists: no Retry if a worker dies.)
- *Not delayed:* a sketch with no support opens at once; a new sketch (Sketch on Face,
  Sketch on a plane) is never held by this.
- *The window while it waits:* on the stair part the wait is tens of seconds of CPU.
  Does the view still orbit and the tree still answer (rule 4: the UI thread never
  blocks)? Is "Checking support edges for … Esc cancels" whole at 760 and at 483
  points, with a long sketch name?
- *The viewport's eight lines* (`crates/viewport/src/view/sketch.rs`): the view forgets
  a tap across the change of mode. Does anything else lose a double click for it (a
  double click on a dimension's label just after Finish and Edit again; in the part's
  view just after a selection)?
- *Inside the open editor,* nothing should have changed in this stage: the gate still
  refuses under Undo and Redo with its words. See that it does, and that an edit after
  the check does what it does when you wait.

**6. Runs** (command, passed, failed, ignored, seconds for each):
- `cargo test --release --offline -p solid --no-run`, then
  `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid --bin solid -- editor_entry::`
- `cargo test --release --offline -p solid --bin solid -- edit_gate::` (about 15 minutes)
- `cargo test --release --offline -p solid -- bar_answers:: bar_fit:: bar_history:: finish::reach_table:: tests::toolbar_wrap::`
- the guards that read the sources:
  `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `cargo test --release --offline -p solid-viewport`
- by `tools/gate/demos.sh <those>`, the demos whose steps open a sketch for editing
  (find them; the engineer says no demo's text changed: `git diff main...HEAD -- demos`).
**Not yours:** the app's whole crate (its sketch, feature, refresh and visit modules
alone take two hours here), the volumes and the whole demos gate: the architect runs
them on another machine at this head, and what that shows will be sent to you.

## The report

Your last message is the report (write it to `report.md` in your folder as well if you
can). **Its first line is "Clean by N-101" or "Not clean"**, and if not clean, by which
class: an edit against unchecked edges, input in the wrong mode, input lost, a stuck
request, a false sentence, the merge with `main`, or another (decision N-284). Then:
step 1 with what each press, click and digit did at each width; each replay with the
figures read from the saved file; each take-out with its failure; the table and the
older tests as you read them; each step to the side with what you did and saw, findings
numbered with the exact steps, the words on the window and the file, and whether `main`
does the same; each run; **every probe you did not run**; and the end state: the tree
clean, every hidden window you started ended with `quit` and seen gone (the pids),
nothing of yours running. The owner has a window of the app open and other agents have
hidden ones: touch only what you started.
