# `chamferweld3`, stage 2: the per-shell frame goes into the kernel, with its tests, and what it leaves is measured

From the architect, 2026-12-23. To the engineer of stage 1 (the same session, the same worktree and branch).

## The ruling (decision N-757)

Your stage 1 is taken as written. Trial K is the repair: the integral for volume and centre is taken in each material shell's own frame. It is a fault of the kernel's own (one far origin for every shell), so it is repaired in the kernel (decision N-109). Law W and the comparison on separated Chamfers stay as they are on the head. The narrowing to welded operands is dropped on your `tangent_turns` rows (44 of 784 outside their doubt). Trials B and C are not taken: B costs digits on rows that were right and C leaves the crossing Cut and Hole wrong at 20 m and 200 m. The envelope change (`R.diff`) is not part of this branch; it is queued as a branch of its own.

A correction of mine: the brief's hand centre for the 20 m Cut row was wrong. Yours is right, (15.023972575, 2.207190386, 10027.347572287) mm; I computed all three again from the document's numbers and got the same nine decimals.

## What I read in `02be59e37` (the kernel is read by the architect, decision N-085)

- The per-shell path is taken by two callers only, `brep_volume` (`PPF_VOLUME`) and `brep_volume_centroid` (`PPF_VOLUME | PPF_VOLUME_FIRST_MOMENTS`). `brep_area` sums `face_area` and does not pass through it. `brep_mass_properties` and `brep_properties` have no caller outside `properties.rs`, so nothing in the facade or the engine reaches the full inertia query.
- An empty `Extent3d` is inside out, so the union of a shell's face boxes starts right.
- A body of one shell skips the path whole (`parts.len() < 2`), which is why only 17 of 894 roots move, the largest by 3.4e-7 mm³.
- One thing to change. The path is entered on `flags != PPF_ALL`, and the pieces carry back volume, mass and `moments[4]` alone. A later caller that asks for second moments without all flags would lose them on any body of two shells or more, silently. Enter the path only when the flags ask for nothing beyond `PPF_VOLUME` and `PPF_VOLUME_FIRST_MOMENTS`, and say in the comment what the pieces carry back.

## What stage 2 is

All on `chamferweld3`. The kernel change comes as a commit of its own that touches nothing outside `vendor/csg_brep` (decision N-085). `chamferweld3-k` stays as the trial's record.

1. **The change.** `02be59e37` with the explicit flag test above. No threshold moves.

2. **Kernel tests** (in `vendor/csg_brep`, no weld needed), each against figures computed in the test from its own numbers:
   - two boxes far apart in one body: volume and centre;
   - a box with a cavity off its centre: the inner shell's sign in the translation term;
   - a body of one shell: the answer is the same bits with the path taken out;
   - a face between two solid regions, if the kernel's builders make one in a few lines; if not, say so.

3. **Model tests** (the review's probes stay as tests, decision N-029), under `crates/model/tests/chamfer_weld/`: the sixteen rows of the second read and your 24 side rows (six operations at four spacings; the four closed Shells are asserted refused). Each row built and reopened, volume, area and centre within the written doubt, hand figures computed in the test from the document's numbers. Then the take-out: with the per-shell path disabled, which rows go red, with line and message; restored, green.

4. **Runs.** The kernel's suite. The facade's suite complete: `kernel_tangent_end` to its end, with the CPU limit for that one binary raised to what it needs (say what it needed). The engine's unit tests. The model test binaries you touched and `chamfer_flare`, `chamfer_runs`, `chamferend`. `tools/gate/volumes.sh`. The source guards for `crates/model/tests` and `crates/engine/tests`. The whole model crate and the app's tests are run on another machine and by the review; you run neither.

5. **Pinned figures.** The change moves raw figures on 17 roots. Search the whole repository, `app/` and `demos/` included, for tests that pin a raw volume or centre of a body with two shells or more, and list each with whether it still holds. Those in the app's tests are listed for the review to run.

6. **Cost**, in CPU time or counts, before and after: the facade's `query.volume_centre` and `query.volume` stages on a Linear Pattern of 50 separated copies of a filleted block, and summed over the 894 roots.

7. **What K leaves: one connected shell.** K removes the term that grows with the square of the distance between shells. Inside one shell the same term stands with the shell's own span. Measure it on bodies an app command makes:
   - the notch with its welded Chamfer, its far copy, and a thin bar joining the two into one shell (sections 0.1 × 0.1, 1 × 1 and 5 × 5 mm) at 2 m, 20 m and 200 m;
   - the notch extruded long (2 m, 20 m, 200 m) with the welded Chamfer along it.

   Each then gets the corner Cut and the second Chamfer. The table gives the predicted term, the miss and the doubt for centre and volume, on both passes. Say whether law W's charge covers every row. If a row is outside its doubt, one trial on a branch of its own (`chamferweld3-b`, nothing of it on `chamferweld3`): trial B's bound taken per shell, with its price on the 40 sweep rows that were covered and on the 24 side rows.

## Rules that must not be broken

- No window, no app, none of the app's tests. The binary has no `--help`; started bare or with an unknown flag it opens a real window on the owner's screen.
- Hand figures come from the document's own numbers, never from a run.
- A probe is bounded: every loop has a bound and every probe a CPU limit (decision N-688 e).
- Every cargo command in the foreground, release, offline, with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`.
- No merge, no push, no history rewritten. Nothing under `docs/notes/`.

## The report

`report2.md` in your folder, and your last message is the same text. First line: what is committed and what item 7 found. Then the items in order, the runs with counts, the take-out's line and message, and every probe you did not run.

Three hours. If the time runs short, cut item 7's trial first, then item 6, and say so.
