# `chamferweld2`: the join with the batch in front, and two rows of your own test. To the same engineer (Codex), 2026-12-23 (decisions N-744, N-746, N-751, N-679, N-069, N-103)

Review DW's reviewer read your round 4 a second time (`notes/review-dw-chamferweld2-second-read-report.md`). All three findings of its first read are gone: none of its 208 unchanged rows misses, none of 66 joins, 188 of 204 rows one step to the side where the batch misses 92; the single turned upright was the probe's, as you said. It says "Not clean" on two things.

**The first is not asked of you.** After copies that stand apart along Z, a later Cut or a second Chamfer drops the carried figure, and the whole-skin centre bound that then stands is linear in the distance where the miss grows with its square: 14.4 mm off for a doubt of 1.3 mm at 20 m. `main` writes those rows worse (volume and area wrong as well), so it does not hold your merge (N-751); it is the read after a third round on the weld's charge, and by the rule it goes to a fresh engineer as `chamferweld3`. Do not repair it in this round.

**The second is the join, and it is yours** (N-679: the branch handed back second merges the other).

## What is known

- The batch in front is `ready22z` (`125aaa39`): `main` with `shellflush2` and `chamferflare2`. Git joins your head with it without a conflict (`exact.rs` and `mesh_engine.rs` are changed on both sides and merged by git).
- On the joined tree your test `trim::fitted_trim_and_weld_add` is red at `crates/model/tests/chamfer_weld/trim.rs:112`, `assert!(mesh.exact)`: at the gaps -4.5e-5 and -3e-5 the notched stock with the half-round boss and the crossing bore is built from triangles. The reviewer saw the same route on the batch without your branch, and reads 6480.623 with a doubt of 41.41 for 6480.804 by its hand (its figures; rows `F3_whole_side_fitted_-45nm` and `-30nm` of `notes/review-dw-second-read-evidence/tables/r2-trial-regressions.tsv` and `r2-base-regressions.tsv`).
- Because the test stops at that line, your take-out of the sum of doubts (`r4/out-max.diff`) is red for the wrong reason on the joined tree: nothing there holds the sum.

## Asked. One hour.

1. **Merge the batch:** `git merge ready22z` on `chamferweld2`, in your worktree. Say whether any hunk needed your hand.
2. **The two rows, before a pin moves.** Which check of `chamferflare2` sends them to triangles, at which line, and whether that is its law or an accident of the join (one paragraph). What the joined tree writes for volume, area and centre and at what step, built and reopened; your test's own hand figures; each reading within its doubt and each written figure within its step. The other five gaps: still exact, each within its doubt. If a row is outside, you stop and report it; no pin moves.
3. **Then the pins:** the test names the route of every gap (triangles at those two, exact at the five), so that two outcomes exchanged cannot cancel, and checks volume, area and centre against the hand on all seven, built and reopened.
4. **The take-out** (N-103): with `r4/out-max.diff` in, the test is red on a figure of an exact gap, one panic line; restored, green. If no row that is left needs the sum (the take-out stays green), say so and add the smallest row that does: a stock on which the fitted trim's doubt and the weld's both stand and the exact route holds on the joined tree. If there is none, say that, with what you tried.
5. **Runs on the joined head,** each in the foreground, release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`: the model's `chamfer_weld` (all of it), `chamfer_flare`, `chamfer_runs`, `chamferend`; the engine's `--lib`; the facade's units as in round 4; the source guards.
6. **Nothing else changes:** no file of the engine or of the facade. No test of either side is dropped or weakened (N-069).

## The report

`report5.md` in your folder, and your last message the same text. First line: the head, and whether the joined tree's Chamfer tests are green. Then items 1 to 6 in their order; the two rows as a table (written figure and step, raw, hand, doubt); the diff of the test against git's own join; the take-out's panic line; every run with its start from `date`, exit, counts and seconds; what you did not run and why; `git status --short`; and that nothing of yours is still running.
