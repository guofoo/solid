# Before `lofthex1`: `scalestock1` merged into `mitretopo2`, and review DZ's thirteen rows held as a test. To the Shell cutter's engineer (Codex), 2026-12-23 (decisions N-753, N-752, N-749, N-738, N-029, N-103)

## What came back on your join

Your join (`00765221`) was read a second time by review DZ's reviewer: `notes-h1/review-dz-mitretopo2-join-second-read-report.md`, with its probe and tables in `notes-h1/review-dz-join-evidence/`. The join itself stands: one test file over git's own, your four rows at their planes' figures to 3e-10, the take-out red on those four alone, 66 other rows the same to the bit.

It was not clean on one row, and the row is not your code's fault. Shape Single, slope 0.05, wall 0.5, the bottom open: the body is right (raw 23159.7565793 mm³ and 92939.1131457 mm², equal to the hand), and the area is written as 92938 at step 1, which is 1.11 steps off. The display charged the boss's flush 8 × 12 face as if it were round, and the charge moved the shown area by more than the error it claimed, on 12 of the 13 rows that are built from triangles, your four pinned rows among them. `main` refuses these parts, so the wrong figure would have come in with your branch (decision N-752).

No round on the cutter was asked: the body it builds is right and your pins stand. The repair is another branch, `scalestock1` (`2c5a4705`), which marks a face the recipe knows to be flat as flat on the triangle route. The same reviewer ran its probe unchanged on git's cut of your joined head with that branch (`0f59c2a6`): all thirteen rows are right there, each shown reading equal to its raw figure and written at step 0.001 (`notes-h1/review-dz-mitretopo2-join-measure-report.md`, tables in `notes-h1/review-dz-measure-evidence/`: `thirteen.tsv`, `rows-cut.tsv`). `scalestock1` is ruled to merge (decision N-753).

## Asked first, on the branch `mitretopo2`, as commits of their own

Your worktree is on `mitretopo2` at `00765221`. Do this part there, before the branch `lofthex1` is cut. Thirty minutes.

1. **`git merge scalestock1`.** Git joins the code without a conflict; four files are changed on both sides (`crates/engine/src/exact/recipe.rs`, `finish.rs`, `mesh_engine.rs`, `shell.rs`). It reports one conflict, in `docs/DECISIONS.md`, which is not yours: take that file as it is on `main` (`git checkout main -- docs/DECISIONS.md`, then `git add docs/DECISIONS.md`) and commit the merge; change nothing else under `docs/`. The code of the result is the code of the cut the reviewer measured: `git diff --stat HEAD 0f59c2a6 -- crates app vendor tools` prints nothing. If it prints anything, or if git reports another conflict, say what, first in your report.

2. **The thirteen rows are a test** (N-029: a review's probes stay as tests). The nine triangle rows of the reviewer's probe that your table does not have go into `crates/model/tests/shell_flush/`, generated as your rows are, each against `planes::figures`. And on **every** row of the table that is built from triangles a new assertion: the shown volume and the shown area each stand within the engine's own claimed error of the planes' figure, and each written figure is within its step. Your assertion on the raw figures (within 1e-6 of the planes') stays.

3. **The take-out** (N-103): with `scalestock1`'s change taken out where it takes effect on these rows (say which lines), the new assertion is red on the rows the reviewer's table names (12 of the 13, the finding's row at 1.11 steps among them). One panic line, restored, green.

4. **Runs**, release, offline, four threads: the model's `shell_flush`, `shell_mitres`, `topo_sections`, `topo_far`, `planar_triangles`, `scale_stock`; the engine's unit tests whole (`-p solid-engine --lib`).

5. **Say the head of `mitretopo2` after this part**, with `git status --short` empty. I cut the batch from that head; `lofthex1`'s review does not hold it.

## Then `lofthex1`

`git checkout -b lofthex1` at that new head, and go on with the brief below. It is unchanged, with one difference: where it says the joined head `00765221` as your base and as what your branch is compared with, read the new head of `mitretopo2`. One report for both parts, this part first.
