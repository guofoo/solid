# Review Q, the replay: `picks` after the engineer's answer to your findings

For reviewer Q (the same reviewer who wrote review Q). The engineer of `picks` has
answered your six findings and the three routes you found on `main`. You replay,
read-only as before: you fix nothing and commit nothing.

- What the engineer was told (the architect's rulings from your report):
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/picks-followup-4.md
- Its hand-back, with the architect's reading at the end:
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/picks-handback-3.md
  The engineer's logs are in /private/tmp/claude-501/s/283008210176/scratchpad/picks/q/
  (`proof.log`, `gates.log`, `demo-expectations.diff`, `test-expectations.log`): read
  them, and take nothing from them on trust.
- Your own report and probes: /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/
  (`review-q-picks.md`, `review-q-probes/`), and your scratch folder
  /private/tmp/claude-501/s/283008210176/scratchpad/reviewQ .
- Your worktree /Users/edwardtan/git/solid-new/.worktrees/reviewA : first
  `git checkout --detach 440c47eb` there (the branch's head; the round is the commits
  after `06ed6451`), then build
  (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`).

**One thing known before you start, and not the branch's**: the model's
`every_tracked_part_round_trips` fails on `440c47eb` for nine files of the notes archive
(`docs/notes/2026-12-05/review-r-work/parts/`), which the architect saved under a
`.solid` name by mistake and has renamed on `main` since (the test passes there). Do not
count it; run the model's other tests if you run the model's at all.

## What to do, in this order

1. **Replay F1 to F6 on the new head**, each by the probe that found it, on the hidden
   window, to the saved file where a file is the evidence: one line each, "gone",
   "still there" or "changed to ...". Then the three routes that were on `main` (the
   survivor selected after a Delete; the inputs selected after Undo of a Union; the
   double click).
2. **The rulings, against what the branch now does** (`picks-followup-4.md`): a menu's
   entry is a way of pointing (it acts as a click and never ends a visit) or a command
   (it ends the visit and says so), by one function: read that function, and try every
   entry of every menu the window has with a tool open and a pick held; a visit that
   ends other than by Apply says so; a pick that needs exactly one thing is done at the
   click; a message is said only where it is true; a tool's end never changes the
   selection; "Picked" is a tool's word and "Selected" the person's; after a Delete
   nothing is selected; after Undo and Redo the status names what is selected.
3. **The losses that have held a tag**, again, on the hidden window, to the saved
   file, one line each (your Part 1), and the five losses named in the engineer's
   first brief.
4. **Put the faults back** that the engineer says its table catches (F1's entry made a
   command again; F3's silent end; the selection changed by a tool's end; a private
   member read from outside), each alone, in a private copy, and report the cells and
   tests that fail. One that fails nothing is a finding.
5. **One step to the side of this round**: what the fourth message wrote that you have
   not seen. At least: Select Other at each stage of each tool that holds picks, then
   Apply (is what is built what was picked: the engineer's own case saved a Chamfer on
   a hidden edge); Use Pick done at the click, then Undo, Redo, save, reopen; a Delete
   and then every command that reads the selection ("nothing is selected" must be said
   where it is so, and nothing acts on what went); Undo and Redo through a Delete of
   several rows, the status against the tree at every step; a field of Properties
   edited while each tool waits.
6. **The changed expectations**: every demo and test the round changed
   (`demo-expectations.diff`, `test-expectations.log`, and `git diff 06ed6451..HEAD`
   for `demos/` and for assertions): is each change what a ruling asks, and does any
   demo or test now check less than it did?
7. The runs: the app's whole test crate, `tools/gate/demos.sh` on every demo,
   `tools/gate/volumes.sh`.

## Rules (as in your first brief, all of them)

Read-only: no product file edited in the worktree, nothing committed; private copies
for faults put back. `../mp/makepad`, `../mp/relax` and `../solid` are read-only; no
network requests, no installs. Offline builds with `CARGO_BUILD_JOBS=6`. By hand the app
is started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a folder of yours>
SOLID_LOCK_DIR=<a folder of yours> ./target/release/solid --remote <a COPY of a file, in
your scratch folder> > app.log 2>&1 &`, and stopped with `solid-remote N quit` (confirm
with pgrep that it has gone); never kill or pkill; never touch a `solid` process you did
not start. The demo scripts and the tests start the app their own way, and that is
allowed: run `tools/gate/demos.sh` against `./target/release/solid` itself, wrapped in
nothing. Never press Open, Import STEP, Save As, Export STL or Export STEP in a window,
and never Save a document with no path. A build of `main` to compare with, if you need
one, is the frozen copy at
/private/tmp/claude-501/s/283008210176/scratchpad/main-bin/solid (with `solid-remote`
beside it): build nothing and change nothing in the shared checkout. Times from `date`.
Wait for your own runs to end before you hand back.

## What to hand back

Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewQ/review-q-replay.md (probes
beside it), its first line **"Clean"** (no loss of work, no wrong part or number,
nothing built or deleted that the person did not point at) or what holds the merge. Then
the findings worst first, each with its kind and CONFIRMED or SUSPECTED, the steps and
the file; F1 to F6 and the three routes, a line each; the faults put back; the changed
expectations; the runs; and **every probe you did not run, and why**. Your final
message: at most 300 words, the first line the report's first line, then the findings
in a line each, the counts, and the report's path.
