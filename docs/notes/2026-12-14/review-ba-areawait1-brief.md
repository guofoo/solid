You are a reviewer on Solid, a 3D CAD application in Rust on Makepad. This is review BA:
one small repair, `areawait1`, written by another engineer (a Codex agent). You wrote none
of it and you start without its author's context. You read it and run it; you change
nothing and commit nothing.

    worktree: /Users/edwardtan/git/solid-new/.worktrees/reviewA   (detached at the branch's head, `085407b0`)
    evidence folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewBA/

Read first, in this order:

1. `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`: the rules of the
   house. Every line binds you, the ones about starting the app above all.
2. `docs/DECISIONS.md`, rows N-322 and N-323 (in the main checkout,
   `/Users/edwardtan/git/solid-new/`, which you read and never build in or edit).
3. `docs/notes/2026-12-14/areawait1-brief.md`: what the engineer was asked.
4. `docs/notes/2026-12-14/areawait1-handback-codex.md`: what it says it did. Its evidence
   is in `docs/notes/2026-12-14/areawait1-handback-evidence/` and, whole, in
   `/private/tmp/claude-501/s/283008210176/scratchpad/codex/areawait1/` (scripts that drive
   hidden windows, the parts, what each window read). Parts in the notes are named
   `.solid.unchecked`: rename a copy in your own folder to open one.

## The repair

Selecting a sketch's row shows "1 closed outline, area N mm2" in Properties. Where the
sketch follows edges of the part and the part has moved them, N was for a moment the area
of the pose in the file (540 mm2 where 100 x 12 = 1200 is right), said as a plain figure.
The rule (N-322): a sketch's readout says a figure only for the pose that is built from.
The repair is five lines in `State::measure_readout` (`app/src/combine.rs`): a sketch with
part curves whose own id is pending in `nested_builds` says "updating..." and no figure.
Its test is `app/src/refresh/tests/sketch_area.rs` (64 cells). The diff is
`git diff 735e5d9c..085407b0`.

## What a review is here

- **Your first line** is "Clean by N-101" or "Not clean" and which fault (N-284). A review
  is clean when it confirms no loss of work and no wrong part or number.
- **You judge the branch** (N-322). The engineer's own inventory lists faults of `main`
  that this branch does not repair (Edit Sketch showing and taking edits on the file's
  pose; Release Reference with a reference length; both ruled in N-323 and in other
  hands). Do not spend your time on those. If you meet another fault that is `main`'s by a
  route these five lines do not touch, report it apart, under "Of main", with how you know
  it is not the branch's (the same on a build of `735e5d9c`): it does not decide your
  first line. A wrong figure in the readout this branch repairs does.
- **Replay the known fault**: on hidden windows of the branch's release build, the three
  parts (`mixed`, `bothlong`, `bothsplit`), three starts each: select Extrude 3, wait for
  its volume, select Sketch 3 and sample Properties at once and until it settles; then
  back and forth five times. No sample may show a figure other than the right one
  (1200, 1200, 660).
- **Put the fault back**: take the five lines out, see `refresh::tests::sketch_area` fail
  on content (the wrong figure named), put them back, confirm the tree is as it was
  (`git status`, `git diff` empty) before any other run. Never do this while a run or a
  window is using the tree.
- **Go one step to the side.** These are the sides I would try; choose by what you read:
  1. *Does "updating..." ever stay?* The engineer says the pending set is cleared on every
     final reply, a failure included. Try the states in which a sketch with part curves is
     not built at all or its answer may never come: rolled back above it and below it; its
     support failed, deleted or suppressed; the sketch hidden; a second part in the file;
     after Undo of the feature that made its edge; during and after a long build upstream.
     On a window the row must leave "updating..." without a click once nothing is in
     flight, and say a figure or a failure. One that stays is a finding.
  2. *Is the pending test enough?* Look for a moment when the sketch's own id is **not**
     in `nested_builds.pending` and the pose in hand is still an older one: between an edit
     upstream and the submission of the sketch's job; when two sketches follow the same
     edge and the other is selected; Undo and Redo pressed quickly one after the other;
     a row selected by keyboard or by a click in the view rather than in the tree. Read
     where the set is filled and emptied before you choose.
  3. *The cache* (`sketch_readout`, keyed by revision and row): a figure cached before the
     answer must not be served after it, and "updating..." must not be kept past it.
  4. *The table's figures* are made by hand beside their arithmetic and not recorded from
     the build: check three cells by your own arithmetic, one of them the conflict case.
  5. *The other readers of the same slot*: the area slot in Edit Sketch, Measure, the
     status bar's words for a selected sketch, a section or a pattern row if any of them
     reads `measure_readout`. None may say the file's figure while the row says
     "updating...".
  6. *The changelog's new lines* (the untagged version): each line of "Still open in Edit
     Sketch while the part's edges are being checked" against the evidence it cites. A
     line that says more or less than the evidence shows is a finding.
- **Runs**, serial, release, offline, with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`:
  `refresh::tests::sketch_area`; the app's `combine` tests; the app's tests whose names
  hold `readout` or `measure`; `refresh::tests::bar_history` and `bar_fit` (the bar shows
  what the readout says for a selected row); `tools/gate/demos.sh` for v0.21 and v0.34.
  The engineer ran `health_table` (43 passed, 3,010 s): do not run it again. Another
  worker is running the whole suite on `main`; you need not.
- **List every probe you did not run**, and every one you ran, with counts and seconds.

About an hour and a half. If a probe would take you past two hours, list it as not run.

## The hand-back

Your last message is the report (also write it as `report.md` in your evidence folder if
you can): the first line as above; the replay; the put-back; each side step with what you
saw, by window and figure; the runs; "Of main" if anything; what you did not run. Every
hidden window you started is ended with the remote client's `quit` and confirmed gone.
Say plainly what failed and what was skipped.
