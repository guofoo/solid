# exact2, the follow-up: hand-back at `91681569` (received 19:55)

From the engineer of `exact2`, on `exact2-followup-brief.md` (the notes put back,
`main` merged, the lever's tolerance turned to 0.001).

## The hand-back, as received

Can this be merged: Yes, at 91681569 on branch exact2. All runs pass except one app test that failed once and then passed 3 of 3 on rerun. Caveat: after the last full runs I merged main again (fillet2's follow-up, at f8f9954b). After that merge only a full build and three model test files were run (lever_fillet, sketch_file_roundtrip, one_pose), all passing.

**Notes files put back (N-122).** 108 files are back to main's text: 103 under docs/notes and the 5 under crates/model/tests/fixtures/by-hand-5, which are byte copies of notes files. The 18 product files stay rewritten: tools/gate/parts 12, samples 1, crates/model/tests/digits 2, crates/model/tests/fixtures 3 (copies of tools/gate/parts). No expectation in one_pose or the lever tables moved because the files are old again.

**The round-trip test now has two rules.**
- 41 product files save to their own bytes, as before.
- 636 old files are held to a record written by a build of main (crates/model/tests/old_files.txt). Each save matches main's once sketch pose numbers are masked. Each pose number is within 1e-6 mm of main's; the largest move is 1.98e-7 (by-hand-4/pillow-h60-approx). Freedoms, redundant and failing lists are main's, and a second save writes the same bytes.
- The opened pose must also be the pose the window's own check settles it to, at the floor. 21 sketches keep their first pose and are listed in the test with their reason (20 NotConverged, 1 MovedTooFar). The one_pose corpus of 285 sketches had only 1 of these; the other 20 are in files outside it.
- New: fillet2's `hair-across-1e-8.solid` fixture is kept as main wrote it, since its numbers carry a deliberate 1e-8 mm hair.
- Any new .solid file under docs/notes will fail this test until main's build writes a line for it in the record.

**Rulings taken out.**
- Ruling 3 out: 143 sketches in 111 files are not at the floor.
- Ruling 4 out: 108 files fail, because the opened pose is not the pose a solve settles it to.

**Lever at 0.001.** `LEVER_VOLUME_TOLERANCE` is now 0.001 and all eleven levers hold. The worst is r 17.25: 34418.233674 against the hand figure 34418.234150 (-4.8e-4).

**What met in the merges.** No text conflicts, but three tests needed changing because N-119 changes what old files save:
- Three tests compared an old file's save to its own bytes (channel, lever-built and lever-changed, hub). They now compare the text with pose numbers masked, each number within 1e-6.
- fillet2's frozen-reader test: all 48 files this build saves differ from the ones that reader opened, because their sketches settle. A new record of main's 48 saves (crates/model/tests/lever_fillet/main-bytes.tsv) shows ours match main's except pose numbers, at most 1.8e-9. The one exception is 16 files where the fillet's stored edge pick at x 70 moved 1.4e-6, allowed up to 1e-5. The frozen reader's own answers are then checked as before. It never read our exact bytes; if you want that, fillet2's engineer would need to record it again with the frozen build.

**Runs** (final model run at b0095576, the others at 80e8554c, which differs only in test files):

| Run | Result |
|---|---|
| Build, every target | 0 warnings |
| Model crate, with `SOLID_SKETCH_COMPARE=1` | 737 passed, 0 failed, 4 ignored |
| Engine | 444 passed |
| App | 910 passed, 1 failed |
| Volumes | 39 bodies, all as recorded |
| Demos | 34 passed, 0 did not |

The app failure was `the_designers_bracket_chamfer_too_large_names_only_the_chamfer`. It reads a notes file this branch never changed and checks for an in-between "checking" row, so it depends on timing; it passed 3 of 3 on rerun.

**Commits:** 4317f746 (files put back), 8aa40814 (round-trip rule), 78605c79 (lever 0.001 and frozen-reader rule), b0095576 (hub test), 91681569 (hair fixture kept old), plus merges 80e8554c and a90205a0. The scratch worktree of main I used to write the records is removed.

## The architect's reading

- **One thing goes back before review** (sent 19:57): "any new .solid file under
  docs/notes will fail this test until main's build writes a line for it in the
  record". The notes grow at every pause, from whatever build wrote a part. N-122
  has a second half: adding a note breaks nothing in the program. A notes file with
  no line in the record is held against its own text (masked text equal, each pose
  number within 1e-6 of its own, a second save the same bytes), with no listing
  needed for a sketch that keeps its first pose.
- **The app test that failed once is on `main` since 2026-12-03** (`de7f1b21`,
  `app/src/refresh/tests.rs`): it asserts that some sample of the round showed
  "Hole 1 (checking)", which is seen only if the answers arrive in more than one
  batch. That is a test on the clock (N-078). It has not failed in any of today's
  merged-tree checks; whether this branch makes it more likely is being counted (30
  runs on `main`'s build; the reviewer does the same on the branch). Either way it
  is repaired: a test that drives the round so that the in-between row must be
  seen, or that does not assert it.
- **The stored edge pick that moved 1.4e-6 mm in 16 files** is the one number in
  the hand-back outside the absolute tolerance. A pose moves by 1.8e-9 and a pick
  at the junction of the web's line and arc by a thousand times that: the junction
  is where two curves meet tangent, the worst-conditioned point of the outline.
  The pick is a stored number of the document, written by this build where it
  builds the edge; the last release's reader builds the edge from its own solve.
  The question for the reviewer is the one ruling B of `fillet2` asked: does the
  last release's reader (the frozen build `main-bin/solid`, `a8acf10d`) open a file
  this build saved with every pick, or refuse it in its own words? The test now
  assumes it; nobody has run it.
- **21 sketches keep their first pose**, 16 of them in one reviewer's work folder
  of Trim cases. Listed by name in the test; the reviewer says whether each is a
  sketch that cannot reach the floor or one the floor rule gives up on too early.
- The lever holds at 0.001 on all eleven; the hair fixture is kept old on purpose
  (its 1e-8 is the test); both are as asked.

## After the hand-back: a new notes file no longer fails the suite, head `8899bf6a` (20:09)

As received:

exact2 at 8899bf6a: a new notes file no longer fails the suite for lacking a record line. With no line, an opened-and-saved file must match its own text (pose numbers masked), move no pose number 1e-6 or more, and save the same bytes twice. First-pose sketches print. Cells, copies in a TempPlace: channel.solid under a new name passes; a pose number moved 2e-6 fails; one relation changed after the save fails. Runs, after merging main's notes: sketch_file_roundtrip 7/7 (41 product, 636 recorded, 0 failed), one_pose 3/3, lever_fillet 17/17.

Reviewer Z was told the head at 20:10. The flaky app test, counted on `main`'s build
alone: 30 of 30 passed (19:57 to 19:59, load 8 to 24); its one failure was inside the
whole crate's parallel run on this branch.

Trial merges at 20:00: `exact2` into `main` is clean; `exact2` and `holes6` conflict in
`tools/gate/volumes.txt` (both move recorded figures), so `holes6` merges first and
this engineer then merges `main` and derives those lines again; `exact2` and `trim2`
conflict in `crates/engine/src/sketch/solver.rs`.
