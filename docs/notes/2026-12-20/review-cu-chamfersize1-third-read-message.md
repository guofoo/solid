# Review CU, third read: chamfersize1 round 7 (to the same reviewer), 2026-12-20 (decision N-639)

Your second read found that a Chamfer picked on a Fillet's arc on a
leaning wall, which `main` builds, failed on the trial with "The
edge is no longer at the stored point", and that the changelog's
"arc left sharp" was false. The trade I had made (a partial chamfer
accepted) was withdrawn on it (N-630), and the round went to a fresh
engineer under this rule:

**A Chamfer that `main` builds is built on the branch on every edge
`main` cuts, exact at Size where the kernel can, "about" with its
reason otherwise; never failing, never fewer edges, never a pick
told its edge is gone.**

Round 7 is in: `docs/notes/2026-12-20/chamfersize1-round7-report-opus.md`
(shared checkout). Read the code and the diff first
(`git diff 69fe6dce e8f9239a -- . ':!docs'` less what the merge of
`main` brought: the branch's own commits are `86798909`, `0d9832fb`,
`e8f9239a`), then the report.

## Where

- the trial: `/Users/edwardtan/git/solid-new/.worktrees/new/reviewS`
  at `3a1a7b70` (`main` `c7249b4b` with `chamfersize1` `e8f9239a`; no
  conflict; `vendor/` is, tree for tree, what your second read's
  trial had: round 7 changed nothing there);
- `main`: `/Users/edwardtan/git/solid-new/.worktrees/new/reviewSm` at
  `c7249b4b`.

Both need a build.

## What the round says it did

When the kernel refuses a Chamfer with one of its three sentences
about Size, the engine cuts the Chamfer in triangles **on the
kernel's own triangles of the body before it** (`exact_stock` in
`crates/engine/src/mesh_engine.rs`, `Exact::triangles` in
`exact.rs`), so the Fillet's real arc is there and the run round it
is cut at Size. The body is "about", with the kernel's sentence as
the reason. Its class table (`crates/model/tests/chamfer_runs.rs`,
1,749 generated rows) says: of 679 rows that `main` builds exact and
round 6 did not, 288 failed and 180 were cut on fewer edges before,
and none after; all 679 are now cut whole at Size, where `main` was
under Size (504, by up to 7.2% of the removal) or over it (175).
Your four rows read 10871.666050 ± 24.600954 against 10871.675815
by hand, "about 10900 mm3" in Properties.

## The read

1. **Your own finding, replayed**, in the engine and in hidden
   windows: the arc alone, all three, the bottom edge alone, the
   side edge alone; then the same picks made by hand in a window on
   a part saved by `main`'s build (the saved file of your
   `windows-chain.txt`), reopened on the trial: every edge `main`
   cut is cut, nothing fails, no pick is told its edge is gone, the
   reason is shown, Undo and Redo give the bodies back, the saved
   file is as before.
2. **Each repair put back**: the three take-outs of the report,
   each alone, red on content, restored, green.
3. **The rule, one step to the side of the table.** Stocks the
   table does not have (a Fillet on a Revolve's or a Sweep's edge
   with a Chamfer run round its arc; a Chamfer picked on two runs at
   once; a Chamfer after a Shell; a Mirror or a Pattern after the
   Chamfer), sizes at the edge of fitting, coordinates away from the
   origin and turned: against `main`, row by row, never a failure
   where `main` builds, never fewer edges. Your own hand figures by
   slices for the cut at Size.
4. **The seven rows that fail on `main` and build on the branch**
   (Rev270 at 1.8, "about" 6645.08 ± 53.8): is what is built right,
   every edge cut, the truth inside the figure?
5. **The 194 rows with another figure**: the constant-angle edges
   now exact at Size: three of them against a hand figure to the
   digits written.
6. **The allowance.** The four rows are written "about 10900" for a
   body within 0.01 mm³ of the hand figure: the allowance is the
   whole removal. Is the truth inside the figure on every row you
   build? I know it is coarse; say whether anything written is
   false, not whether it could be finer.
7. **The test the engineer changed** (`chamfer_size.rs`,
   `fillet_tangent_chain_chamfer_under_at_and_over_radius_through_engine`,
   now taking a refusal or an "about" body): does it still fail on
   a wrong body and on a wrong sentence? Is the branch's answer
   there `main`'s, row for row, as the report says?
8. **The changelog's sentences**, each true, false or untested,
   with what you ran: 10873.374, "about 10900 mm3", 10871.676,
   10126.35, "about 10100 mm3", 10124.649; the Still open bullet;
   the known problem that was removed.
9. **Saved parts.** The report's 235 tracked parts with a Chamfer
   are the same on both builds; repeat it on a sample of twenty, and
   on the six parts of your first read.
10. Anything else you find.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in front of
every cargo command, one at a time, in the foreground, probes inside
a CPU limit.

- `chamfer_runs` (the model's), `chamfer_size` and `chamferabout1`
  (the engine's), the facade's `chamfer_size`.
- In the app: `mass_properties::` whole and the seven guards
  (`tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`).
  **Before every run of the app's test binary** read
  `ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`,
  start only while it prints 0 or 1, and write the count you read
  beside the run.
- Not the whole crates: the engineer ran the engine's and the
  model's, and the batch's run repeats them on another machine.

Windows as before: hidden only (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`,
a file path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`), ended
by the remote client's `quit`, never `kill` or `pkill`; `solid` has
no `--help` (`solid --help`, `solid` alone or an unknown flag opens
a real window on the owner's screen); never Open, Import STEP, Save
As, Export STL or Export STEP; never Save a pathless document.
`/usr/bin/grep`, `/bin/cp`, `/bin/rm`; temporary files in your
scratch folder, never `/tmp`; nothing committed, pushed, installed
or fetched; both worktrees clean at the end; no other agents.

## Hand back

Your last message is the report and its only copy. First line
"Clean" or "Not clean" (clean: no loss of work and no wrong part or
number). Then findings, most serious first; what held; the take-outs
with their panic lines; your step-to-the-side table in counts; the
changelog's sentences; every run with exit, passed, failed, ignored,
seconds, and for the app's the count you read; the windows opened
and ended; every probe you did not run; `git status --short` of
both worktrees.
