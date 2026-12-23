# `wallsclose1`, stage 2: the class table again on the head that holds law M and the Loft's order, and trial R only for what is left. The message to the same Codex engineer, 2026-12-23 (decisions N-736, N-728, N-740, N-679, N-103, N-551)

Your stage 1 is read (`report5.md`; saved as `wallsclose1-stage1-report-codex.md`). Decision N-736 is my reading of it: the walls are lost in the platform's mesh Boolean (for the Loft, the eighth difference of the erosion gives an open cutter; for the cylinders, the union with the opening's prism loses cut segments). Ruled there: trial R waits for the head it belongs on; trial F is not taken; your test of the stopped build stays.

## Where things stand

- **Law M is on `main`**: a flat body's cavity is built by a cutter from its face planes, each corner verified, or the Shell is refused.
- **`loftmatch1` was handed back at 04:59 today** (head `1bef9ff2`; decision N-740). It joins the batch with law M. For a flat-faced Loft joined anew the order is its direct route, its stack, the cutter, and behind a decline of the cutter its arm (the erosion measured by `walls_hold`, or the sampled route). A Loft built as before is a flat body of law M: the cutter, or the refusal. The branch is under review now and is not yet on `main`.
- **Your worktree** is on a new branch, `wallsclose2`, at `1bef9ff2`, clean: the architect put it there. Your `wallsclose1`, with the trials R and F and their reverts, can be read with git.

So a straight Loft's six planes may now be built by the cutter, the erosion's eighth difference never asked, and R left with nothing to retry. That is what this stage measures.

## Asked, in this order

1. **Bring your test over:** `git cherry-pick 6644041b` (it applies without conflict by `git merge-tree`). It is green on this head, or say why not.
2. **The class table again**, all 1,719 rows, on this head: right, refused rightly, fit but refused or coarse, against stage 1's 1,325, 254 and 140. Every row that moved, with the route that takes it now (direct, stack, the cutter, the arm, the sampled route, the old difference). **A row that was right and is not now comes first in the report.**
3. **What is left for R.** Of the 49 and 36 Loft rows that R recovered on the old tree: how many build now without it, each at its figure by hand? If none is left, R is not made: say so. If some are, R on this head as a commit of its own (the same retry: a flat difference that fails closure or the opening's check goes through the direct builders), entered only where the cutter was not asked or has declined; with the table of what it recovers, each written within its step.
4. **The model's test** `unclosed_loft_and_closed_short_arm_have_distinct_refusals` (`crates/model/tests/shell_documents/cover.rs`): if its Loft now builds, the test moves from the refusal to the figure by hand (2952.234127 at 1.1 mm by your stage 1; computed in the test from the dimensions, not written down), and its name with it.
5. **The cylinders** (the 55 and 21 rows that only F recovered): the same on this head? The counts; and for the changelog's still-open line, the smallest such part in words a person can check: the cylinder, its Chamfer, the wall, how far out it stands, and the sentence it is refused with.
6. **Which column "Draft 3 loses its top" is in** (asked in N-736 e).
7. **If R is made:** take-outs, each alone, one panic line each, restored, green (R out: which rows go back to refused; R entered where the cutter built: what goes wrong). Pairs against `1bef9ff2`: nothing that builds there changes, to the bit. Cost in CPU time.
8. **Runs on the head you hand back:** the engine's whole crate; the model's `shell_documents`, `shell_walls`, `shell_corners`, `shell_mitres`, `loft_shells` and `every_tracked_part_round_trips`; `tools/gate/volumes.sh`; the guards for the files you touched under `crates/engine/tests` and `crates/model/tests` (N-551), named in the hand-back with the list of files changed over `1bef9ff2`.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, in the foreground. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. A probe is bounded: every loop has a bound and every probe a CPU limit (N-688 e), and it keeps to four threads. The app, a window and the demos are not yours to run.

Two and a half hours. What the time does not reach is listed as not run.

## What follows

`loftmatch1` is joined with the batch in front of it after its review, by its engineer; your branch follows that head (N-679). Nothing here merges before `loftmatch1` does.

## The report

`report6.md` in your folder, and your last message the same text; this round's tables in `s6/`. First: how many of R's 85 rows are left, and whether any row that was right is not now. Then items 1 to 8 in order, every run with its start from `date`, exit, counts and seconds, what you did not run and why, `git log --oneline 1bef9ff2..HEAD`, `git status --short`, and that nothing of yours is still running.
