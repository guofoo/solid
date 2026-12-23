# `mitretopo2`: the join with the batch in front, and four pins. To the same engineer (Codex), 2026-12-23 (decisions N-739, N-745, N-746, N-679, N-069, N-103)

Review DZ of your head `bc23d1ec` is clean: no finding (`review-dz-mitretopo2-report.md` in the notes). Your round 3 was stopped by me for the machine's load and is not resumed. What is left is the join, and it is smaller than round 3 was. The far experiment is not part of this round: it is `mitrefar1`, after the merge.

## What is known

- The batch in front is `ready22z` (`125aaa39`): `main` with `shellflush2` and `chamferflare2`. The node is on its whole run now.
- Git joins it with your head without a conflict. Two files are changed on both sides: `crates/engine/src/shell.rs` and `crates/model/tests/shell_mitres/main.rs`.
- I ran on that join (the branch `ready23c`, `cbb59117`) at 07:03. The log is `precheck-ready23c.log` in the notes.
  - The model's `shell_mitres` 5 passed, `topo_sections` 9 passed, `topo_far` 1 passed; the engine's `--lib shell::` 13 passed.
  - **The model's `shell_flush`, the batch's own test: 2 failed**, both at `crates/model/tests/shell_flush/main.rs:119`. Four rows that the test expects refused in law M's sentence are built from triangles on the joined tree:
    - `a_step_at_a_slope`, counts `[47, 0, 2, 0, 0, 1]` where the test pins `[47, 0, 0, 0, 0, 3]`: the Single at a slope of 0.01 and a wall of 0.05; the Single at a slope of 0.05 and a wall of 0.05.
    - `different_histories_and_related_corners`, counts `[18, 0, 2, 0, 0, 0]` where it pins `[18, 0, 0, 0, 0, 2]`: the Draft at a slope of 0.25 and a wall of 0.05; the Draft at a slope of 0.25 and a wall of 1.
  - The test's own comparison holds on all four (the written figures against `planes::figures`, and its check of the geometry): the counts put them under "triangles, within", and no row is listed as a miss. Only the route it expects differs.

## Asked

1. `git merge ready22z` into `mitretopo2`: one merge commit (N-679: the branch handed back second merges the other and moves the pins they share).
2. **The four rows, each shown before any pin is moved:** what the joined tree writes for volume and area, and at what step; the figures by the planes; the raw volume and area against the planes' integrals (your own bar in `shell_mitres`: within 1e-6); which of your constructions builds it, and behind which check. The first row is the one N-737 (c) (1) names: by that decision the exact route wrote 2348.053 for 2347.998 there, and `shellflush2` refuses it. A row that is not at its planes' integrals is not a pin to move: stop there and say so.
3. **Then the pins move, for those four rows and no other,** in `crates/model/tests/shell_flush/main.rs`: `expected` names them as built from triangles; the two counts follow; and on each such row the test asserts what `shell_mitres` asserts on a recovered one, the raw integrals at the planes' within 1e-6, so that a coarse step cannot hide a wrong body. The comment above those arms ("The triangle route cannot certify these mitres under law M") is made true. No test of either side is dropped or weakened (N-069).
4. **One take-out** (N-103): with the construction that builds these rows taken out, `shell_flush` is red on them; restored, green. One panic line.
5. **Runs on the joined head**, each in the foreground, release, offline, with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`: the model's `shell_flush`, `shell_mitres`, `topo_sections`, `topo_far`, `shell_documents`, `shell_walls`, `shell_corners`, `chamfer_runs`; the engine's `--lib shell::`, `shell_flat`, `shell_far`. The whole crates are the node's.
6. **Nothing else changes:** no new construction, no far experiment, no file of the engine. If a row of item 2 is wrong, or a run of item 5 is red for another reason, you stop and report it instead of repairing it.

One hour. Write `shell_flush`'s result on the joined tree into your report as soon as you have it: a node run waits for it.

## The report

`report-j.md` in your folder, written as you go, and your last message the same text. First line: joined and green, or what stands in the way. Then the four rows as a table; the pins' change as the text of `git diff` for the test file; the take-out with its panic line; every run with its exit, counts and seconds; what you did not run and why; the head; `git status --short`; and every file the merge commit changes beyond git's own join.
