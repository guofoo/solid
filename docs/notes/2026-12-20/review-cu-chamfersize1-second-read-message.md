# Review CU, second read: chamfersize1 round 6 (words and tests only), 2026-12-20 (decision N-628)

Your first read was not clean on two findings, and both were taken as
you wrote them (N-628 in `docs/DECISIONS.md` of the shared checkout,
which also corrects my own N-624: the six cells are another part, not
only "about").

**What was ruled.** The triangle route's not following a tangent chain
is `main`'s limit and stays open under the name `chamferchain1`. This
branch is not asked to repair it. It is asked to tell the truth about
it and to hold its own figures:

1. the changelog says that a saved part whose pick ran on round a
   Fillet onto a leaning wall now opens with the Chamfer on the picked
   edge alone;
2. the test names its hand figure as the picked edge's alone and
   asserts the uncut chain, so that whoever repairs `chamferchain1`
   meets a red test that points at the sentence;
3. assertions reach the round figure and the two saved-part cells
   (`BChamfer`, `BSide`), which your take-out 4 passed through.

Round 6 is in (the same engineer, 09:39 to 10:14, two commits,
`90f45e7e..69fe6dce`, `CHANGELOG.md` and
`app/src/mass_properties/about.rs` alone). Its report:
`docs/notes/2026-12-20/chamfersize1-round6-report-agy.md` in the
shared checkout. Read it after you have formed your own view of the
diff, not before.

## Where

- the trial: `.worktrees/new/reviewS` at `d14a3696` (`main`
  `aa108658` with `chamfersize1` `69fe6dce`; no conflict);
- `main`: `.worktrees/new/reviewSm` at `aa108658`.

**`main` has moved since your first read:** `chamferabout1` merged at
10:57 (the triangle route of a Fillet or Chamfer now checks what it
built: `finish::check_blend_body` and a volume check about the middle
of the stock, in `crates/engine/src/finish.rs` and
`mesh_engine.rs`). This trial is the first tree with both Chamfer
branches. I compiled it at 11:03 and ran
`crates/engine/tests/chamferabout1.rs` (5 passed) and the two `about`
tests by exact name (2 passed) on it; the build is in `reviewS` for
you to use.

## The read

Narrow. Yours to widen if something moves.

1. **The diff** `git diff 90f45e7e 69fe6dce`: is every new assertion
   true of the body, and does each fail when what it guards is
   changed? In particular `assert_bottom_plus_x_edge_uncut`: probe it
   from both sides (a mesh that has the edge cut; a mesh that has it
   uncut but moved, away from the origin and at the second scale,
   N-602). The twin assertions: is `1e-4 * k^3` mm³ a tolerance that
   separates the two laws on every row and does not pass a wrong
   figure near it?
2. **The take-outs again**, each alone, restored after each: the
   round figure back to the old one; all four old figures; `Bottom`
   alone; `Side` alone. All four red on content this time, with the
   panic line.
3. **The two changelog passages** against the app, in hidden windows
   on the trial and on `main`: the saved part they name
   (`docs/notes/2026-12-15/review-bq-evidence/parts/m-rect-top-together.solid.unchecked`
   in the shared checkout), what each build shows in Properties, and
   what the body is. Is every clause true? Is anything a person needs
   to know left out (which picks, which walls, what they see)? I word
   the entry for a reader at the merge; tell me what is false or
   missing, not what is heavy.
4. **One step to the side, the union.** With `chamferabout1` on
   `main`, a Chamfer by triangles is refused when "a picked edge is
   left unchanged". On the six cells the Fillet's arc and the edge
   beyond it are left sharp and the build passes. Read the two
   changelog entries side by side: do they contradict each other for
   a person who picks one edge and a person who picks all three? Try
   it in a window: the chain picked edge by edge, on a leaning wall.
   What does the trial do, and does a sentence say it?
5. Anything you find on the way.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in front of
every cargo command, one at a time, in the foreground.

- The app's tests by exact name only
  (`mass_properties::about::interpolated_lofts_and_exact_twins`,
  `mass_properties::about::review_bq_saved_files`) and the seven
  guards. **Before every run of the app's test binary** read
  `ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`,
  start only while it prints 0 or 1, and write the count you read
  beside the run. Another engineer and another reviewer will be in
  the app's tests this hour.
- Windows: hidden only (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file
  path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`), ended with
  the remote client's `quit`, never `kill` or `pkill`. `solid` has no
  `--help`: `solid --help`, `solid` alone or an unknown flag opens a
  real window on the owner's screen. Never press Open, Import STEP,
  Save As, Export STL or Export STEP, and never Save a document that
  has no path.
- Nothing is committed in either worktree; both are clean at the end.

## Hand back

Your last message is the report and its only copy. First line "Clean"
or "Not clean" (a review is clean when it confirms no loss of work
and no wrong part or number). Then findings, most serious first, each
with what you did, what you saw and what is right; what held; the
take-outs with their panic lines; every run with exit, passed,
failed, ignored, seconds and the count you read; every probe you did
not run; `git status --short` of both worktrees.
