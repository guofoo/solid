# delete4: what Delete offers, what a failed row says, and what the record claims

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the
Makepad framework. This is a repair of five findings of a designer's session and of a
review last night, all about what the window offers and says when a row is deleted or
has failed. You work alone, in a worktree and on a branch of your own, and a reviewer
of the other kind reads and runs your work before it merges. Read
/Users/edwardtan/git/solid-new/AGENTS.md first; then the designer's steps: lines 9 to
13 and 39 of
/Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/notes-running.md , and
findings 4, 5, 6 and 17 of
/Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9-on-v0.34.1.md ; then the
hand-back of the engineer who built Delete's question,
/Users/edwardtan/git/solid-new/docs/notes/2026-12-03/reports/delete3-handback.md . The
designer's parts are in
/Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/parts/ and its `old/`
folder (`old/plate-built.solid`, `plate-delonly-rib-unmarked.solid`, the bushing).

## Why this matters

Delete is where this program lost work for three days, and it no longer does: the
designer's ninth session lost nothing. What is left is that Delete still takes more
than it must and says things that are not so, and each costs the designer's trust in
the words on the bar:

- **6.** A bushing's foot Fillet (or its groove) cannot be deleted without deleting the
  grease Hole after it: the bar offers "Delete 2" and "Cancel" and no "only", with the
  reason "Hole 2 is measured from an end of a round face that what goes may make". The
  Hole is measured from the free end, which neither the Fillet nor the groove makes.
  The designer's way round was to suppress the Fillet, which kept the Hole and built
  the right volume (48974.71): so the part the "only" would have made exists.
- **4.** After "Delete Union 1 only" on a plate, a sketch that lost its circles says
  "Click the lost curve, then press Release Reference ... or Shift-click a new edge and
  press Replace Reference". That sketch is on the Top plane, and its toolbar has
  neither button. (Deleting the lost circles repaired it.)
- **5.** "Rib 1 (failed)" loses its mark after Edit Sketch and Finish with nothing
  changed, while Rib 1 still fails (`plate-delonly-rib-unmarked.solid`). And selecting
  "Hole 1 (failed)" says why Rib 1 failed, not why Hole 1 did.
- **17.** A receipt names a row that had nothing to do with the delete ("Hole 2
  stays"); deleting a Loft does not say that its part went with it; after "Delete 2"
  the status shows another row's old failure ("Cut 1: The cut removes no material")
  instead of what was deleted.
- **From the review (N5), the record:** `crates/model/tests/delete_table.rs` prints
  "318 cells" for 319 classified (line 743 has four sketch-owner cases, line 837 adds
  three), and CHANGELOG.md:95 repeats 318; CHANGELOG.md:467 says the designer's
  `sheave-built.solid` is missing, and it is at
  docs/notes/2026-12-03/by-hand-8/parts/sheave-built.solid .

## First, say what really happens (about thirty minutes; write it down)

Repeat each on the hidden window and say what is true, where it differs from the
account. For 6 in particular: which reference does the question think the Hole has,
which does the saved file say it has, and would the Hole build with the Fillet gone
(suppress it and read the volume)?

## The rulings

1. **"Only" is offered wherever it can be taken**, which is everywhere a row that stands
   on what goes can then fail with its reason or be re-pointed (the ruling of
   2026-12-03, in the hand-back above). "Only" is withheld only where the file could
   not be saved or opened afterwards, and the bar then says so. **A reason given for
   taking a row with another is true of that row**: it names the reference the row
   really has. A row that would still build is not asked about at all.
2. **A reason names only a repair that exists where the person is.** One function says,
   for a failed row or a lost curve, which repairs are there in this place (Release
   Reference and Replace Reference in a sketch on a face; Delete of the lost curve
   everywhere), and the words are built from that list, never written beside it.
3. **A row is marked failed for as long as the current build fails it, from one
   place**: the mark, the status's count and the words Properties shows all read one
   record of the current build; an edit that changes nothing leaves it as it is. A
   failed row selected says why that row failed.
4. **A receipt says what went and what it took, and nothing else**: every row removed
   (a Loft's part included, by name), no row that was never at risk, and it stays on
   the status until the person does something else.
5. The record: the table counts what it classifies, from one expression, and the
   changelog says that number; the sentence about the missing file is corrected.

## Done means (decision N-103)

- The designer's bushing, plate and Loft as real documents in tests, each asserting the
  bar's words and buttons, the saved file after each choice, and the built volume
  against the designer's hand figure (48974.71 for the bushing with the Fillet gone and
  the Hole kept; 35280 and 34940.708 for the plate).
- The class by `crates/model/tests/delete_table.rs` (generated from its lists): its
  cells gain what "only" leaves (a file that saves and opens, and each standing row
  built or failed with a reason that names a repair that exists there); the count of
  cells where "only" is withheld, each with its stated reason. For the failed mark: a
  table of the ways a build is run again with nothing changed (Edit Sketch and Finish;
  Edit and Cancel; Undo then Redo; Suppress and Unsuppress of another row; Save and
  reopen) by kinds of failed row: the mark, the count and the words after each.
- With each repair taken out the tests fail, shown in the hand-back.

## What you have

- A git worktree of your own: /Users/edwardtan/git/solid-new/.worktrees/v018 , on
  a new branch `delete4` cut from `main` (`git checkout -b delete4 main` there; the
  worktree holds a merged branch of another piece, which stays as it is). Commit there. Never edit the shared checkout
  /Users/edwardtan/git/solid-new in place.
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/delete4
- **The window's tools were rewritten since this brief was drafted** (the change is
  whole on `main`: `app/src/visit/`, `app/src/selection/`), and with it "Delete asks
  before it removes more than the rows the status names" for a face clicked in the
  view. Yours is what the question offers and says once it is asked, which lives in
  `crates/model` (the dependency walk and the receipt) and in the bar's words; read
  `app/src/visit/` before touching the window, keep your change in `app/src` to the
  least it can be, and say in the hand-back which files of the window you touched.
- **Three other repairs are in work beside you** and merge before you: `holes6`
  (repeated Holes; it changes what the status says after a command: the settled
  status is the receipt of the row the command made, decision N-116, and your ruling
  4 must agree with it), `fillet2` (a Fillet's refusal and its picks) and `trim2`
  (sketch Trim). `git merge main` before your final runs and say what met.
- Your reviewer is an engineer who wrote none of this (the other kind of worker is
  not to be had today).

## Rules that are not negotiable

- `../mp/makepad`, `../mp/relax` (the platform) and `../solid` (the old project) are
  read-only. No network requests, no installs, no external crates.
- Nothing under `vendor/csg_brep` or `vendor/csg_brep_model` changes in this branch. If
  the work cannot be done without it, that is a hand-back of "No" saying what is needed.
- UI code reaches geometry only through `engine`; no kernel type appears in `app` or
  `viewport`. The UI thread never blocks: modeling runs on a worker.
- A saved file opens and saves as the same bytes. No file version changes for this.
- Offline builds with `CARGO_BUILD_JOBS=6`
  (`cargo build --release --offline -p solid -p solid-remote-client`).
- By hand the app is started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a
  folder of yours> SOLID_LOCK_DIR=<a folder of yours> ./target/release/solid --remote
  <a COPY of the file, in your scratch folder> > app.log 2>&1 &` , always with a file
  path; it prints `[makepad-remote] pid=N`. Drive it with `./target/release/solid-remote
  N <command>` (`help` lists them; the demo scripts under `demos/` and `demos/lib/` show
  how rows are pressed, fields typed and edges picked). Never start it by hand any other
  way: without `MAKEPAD_HIDE_WINDOWS=1` a real window appears on the owner's screen. The
  demo scripts and the tests start it their own way (command-line exports and crash
  checks included), and that is allowed: run `tools/gate/demos.sh` against
  `./target/release/solid` itself, wrapped in nothing.
- Stop every app you start with `solid-remote N quit` and confirm with pgrep that it has
  gone. Never use kill or pkill. Other `solid` processes on this machine belong to the
  owner or to other workers: never touch a process you did not start.
- Never press Open, Import STEP, Save As, Export STL or Export STEP in a window, and
  never Save a document with no path.
- A test waits for a fact (up to the seconds in `tools/gate/hang-seconds`), never on the
  clock, and takes its temporary folder from `TempPlace`.
- The machine is shared by five workers. Run the tests of the crates you touch, the
  app's whole test crate, and `tools/gate/demos.sh` on EVERY demo once at the end (about
  twelve minutes).
- Changelog: add a piece under the existing heading `## v0.34.1: repairs only` at the
  top of CHANGELOG.md, before its one list of known problems (a bold line naming the
  piece, then bullets saying what a user can now rely on; what is left goes in that one
  list). Every demo or test whose expectation changes is listed in the hand-back with
  its old and new words. Add no other document.
- Before the hand-back: `git merge main`, then build every target
  (`cargo test --release --offline --no-run`).
- Honest reporting: a failure is reported as a failure, a skipped check as skipped.
- Also run the model's `delete_table` and the tests beside it
  (`CARGO_BUILD_JOBS=6 cargo test --release --offline -p solid-model --test
  delete_table`), since you change that crate.

## What to hand back

Your final message, at most 300 words, leading with **"Can this be merged: Yes"** or
**"No"** and why: the commit; what really happens in each of the four findings where
it differs from the account; for each ruling the function that now holds it; the
bushing's, the plate's and the Loft's words and figures; the table's cells, the count
where "only" is withheld and why; the cells that fail with each repair taken out;
tests and demos (N of 34); every changed expectation, old and new; what is left.
Timebox: about three hours.
