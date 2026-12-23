# Review DZ's reviewer: one measurement after the join's second read. Your finding's rows on a cut with the repair of the display's fault. 2026-12-23 (decisions N-752, N-738, N-746, N-749)

Your second read is saved as you wrote it and ruled on (N-752). The finding stands: the joined head writes an area more than a step from its figure on a row the batch refuses, and `mitretopo2` does not merge alone.

**My reading of the cause; nothing run.** `facet_shortfall` (`crates/engine/src/display.rs`) charges a facet whose corner normals are not its own, and a flat face is exempt only where its triangles are flagged flat. On the triangle route two flat faces that meet at under 30° are joined into one smooth face (decision N-738, found on another branch's measurement this morning): here the block's sloping face and the boss's flush face, which meet at the arc tangent of the slope, 0.6° to 26.6° on your rows. That would give a term that follows the slope and not the wall, as you measured. The repair of that fault is `scalestock1`, stage 2 (another engineer's; in review by another reviewer now): a body the recipe knows to be flat has its triangles flagged flat, and they crease from 0.05°.

**The question:** with that repair in, are your thirteen triangle rows inside their bounds and their steps?

## Where

- `/Users/edwardtan/git/solid-new/.worktrees/new/trialB` is now detached at `0f59c2a6` (the branch `ready23h`): the joined head with `scalestock1`, cut by git. Four files are changed on both sides and merged by git: `exact/recipe.rs`, `finish.rs`, `mesh_engine.rs`, `shell.rs`. Nobody has built this tree.
- `/Users/edwardtan/git/solid-new/.worktrees/new/reviewP` stays at `00765221`, for a row you want to compare.
- Your folder as before; write this measurement's tables under `join/cut/`.

## Asked. Thirty minutes.

1. **Your probe, unchanged, on the cut:** the 82 rows of `join/review_dz_join.rs`. For the thirteen triangle rows, beside the trial's figures: the facet term's move and its claimed error, the shown reading and its error, the written figure, its step, and how many steps off. Any row whose route differs from the trial's, by name.
2. **The verdict on the rows:** is any row outside its step, or any shown reading outside its own bound, on the cut? The finding's row (Single, slope 0.05, wall 0.5) by name, with its written area.
3. **The tests both sides touched, on the cut** (N-746 c), in the foreground, release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`: the model's `shell_flush`, `shell_mitres`, `topo_sections`, `topo_far`, `planar_triangles`, `scale_stock`; the engine's `--lib shell::`. A red one: its panic line, and what it asserts.
4. **One sentence, if your probe can say it cheaply:** which faces carried the term on the trial (the sloping face and the boss's flush face, or others). Otherwise "not traced".

Not asked: a review of `scalestock1` (it has its own), a window, the app's tests.

## Rules, as before

No commit, no branch switched, nothing left in a worktree (`git status --short` empty in both at the end). The application is not started. Every probe bounded, with a CPU limit. `git apply`, not `patch`; full paths for `/usr/bin/grep`, `/bin/cp`, `/bin/rm`.

## The report

Your last message, whole. First line: "Repaired on the cut" or "Not repaired on the cut". Then items 1 to 4; every run with its start from `date`, exit, counts and seconds; `git status --short` of both worktrees; and that nothing of yours is still running.
