# Review DZ, the second read: the join of `mitretopo2` with the batch `ready22z` (`00765221` against `125aaa39`): the report (Opus), 2026-12-23

Saved by the architect from the reviewer's last message, word for word (review DZ's Opus reviewer, resumed in its session; 2026-12-23 07:52 to 08:04). Its probe, hand program and tables are beside this file in `review-dz-mitretopo2-join-second-read-evidence/`. Decision N-752 is the reading.

---

Not clean.

Review DZ, second read: the join of `mitretopo2` with `ready22z`. Trial `.worktrees/new/reviewP` at `00765221`; base `.worktrees/new/trialB` at `125aaa39`. Start 07:51.

**The finding.** One row of my own, a step to the side of pinned row 2, is written more than one step from its figure on the trial. The base refuses it.
- The part is the test's own boss with slope 0.05 and wall 0.5 instead of 0.05: Shape Single (a 160 x 140 x 40 block whose right face slopes 0.05, a 20 x 8 x 12 boss flush on its top right edge), Shell 0.5, bottom open.
- Hand figure: 23159.7565793 mm³ and 92939.1131457 mm². My own program and a port of `planes.rs` agree to 3e-11.
- Raw figures on the trial: equal to the hand to 1e-10.
- Written area: 92938 at step 1, which is 1.11 steps from the truth: a miss by the project's rule. The written volume, 23200 at step 100, is within (0.40 of a step).
- The base refuses the row in law M's words.

Why it happens. For a body built from triangles, `shown_area` is the raw area plus `Facets.area` (`digits.rs` `shown_area`). That term is the area that round faces' facets are estimated to add (`display::facet_shortfall`, half the stretch plus the chord segments). These bodies are flat and their raw area is exact. Yet the term moves the shown area by −0.1589, −0.3157, −0.7726, −1.4880, −3.2707 and −5.0911 mm² at slopes 0.01, 0.02, 0.05, 0.1, 0.25 and 0.5. The move does not depend on the wall, and the error it claims is smaller than the move:
- At slope 0.05 the move is −0.7726 against a claimed 0.3729.
- At slope 0.25 it is −3.2707 against 2.8344.

This bound is broken on 12 of the 13 triangle rows I built, including all four pinned rows. Only the Draft at 0.5 holds it. Only at slope 0.05, where step 1 meets a move of 0.77, does rounding carry the written figure past one step: it misses at a wall of 0.5. Pinned row 2 at a wall of 0.05 lands at 0.92 of a step, and a wall of 2 lands at 0.47.

The shown volume is moved by exactly its claimed error (the middle of the standoff), so the truth sits on the edge of the volume bound.

Which triangles carry `Facets.area` I did not trace. Because the move does not depend on the wall, my guess is that it comes from the outer skin near the flush seam, not from the cavity; that is an inference only.

## Item 1: the diff
`git diff $(git merge-tree --write-tree 125aaa39 bc23d1ec) 00765221` (tree `66b33722…`) touches `crates/model/tests/shell_flush/main.rs` alone, 13 lines in and 6 out. No engine file and no other test changes. The head's parents are `bc23d1ec` and `125aaa39`.

What each change does:
- The `CORNERS` constant is removed.
- The two refused arms are replaced:
  - Draft: was refused at every slope and wall; now Triangles at slope 0.25 with walls 0.05 and 1.
  - Single: was refused at slopes 0.01 and 0.05; now Triangles at slopes 0.01 and 0.05 with wall 0.05.
  - Every other row falls to Exact, as before.
- A new `assert!` on rows expected as Triangles: the raw `mesh.volume` and `mesh.area` must be within 1e-6 of `planes::figures`. It panics at once, before the failure list is collected.
- The expected counts change: `reduction` from [47,0,0,0,0,3] to [47,0,2,0,0,1]; `related` from [18,0,0,0,0,2] to [18,0,2,0,0,0].

## Item 2: the four rows, by my own arithmetic
My hand program is `join/hand.py`. It computes outer skin minus inner skin, the inner skin made of the prism or frustum offset inward, the boss column, and the wedge at the flush seam, where the slope plane meets the boss plane at z\*. It reads none of the branch's tests; I read `planes.rs` only after my figures stood.

| Row | Hand V / A | Raw V / A (trial) | Shown V ± error | Written V (step), off | Shown A ± error | Written A (step), off |
|---|---|---|---|---|---|---|
| Single 0.01, wall 0.05 | 2347.9981231 / 93949.9252757 | 2347.9981231484 / 93949.9252756703 | 2346.0782 ± 1.9199 | 2350 (10), 0.20 | 93949.7663 ± 0.0662 | 93950 (1), 0.07 |
| Single 0.05, wall 0.05 | 2333.9478691 / 93387.9235035 | 2333.9478691285 / 93387.9235035039 | 2324.3572 ± 9.5907 | 2300 (100), 0.34 | 93387.1509 ± 0.3729 | 93387 (1), 0.92 |
| Draft 0.25, wall 0.05 | 2026.3455803 / 81084.7446175 | 2026.3455803344 / 81084.7446175490 | 1979.4667 ± 46.8789 | 2000 (100), 0.26 | 81081.4739 ± 2.8344 | 81080 (10), 0.47 |
| Draft 0.25, wall 1 | 39875.1136212 / 80367.9378792 | 39875.1136212476 / 80367.9378792009 | 39828.2347 ± 46.8789 | 39800 (100), 0.75 | 80364.6672 ± 2.8344 | 80360 (10), 0.79 |

- Raw equals hand to under 3e-10 on every row. Every written figure is within one step by the rule.
- The written area stands 0.92 of a step off on row 2 and 0.79 on row 4 because the shown area is raw + `Facets.area`: −0.7726 against a claimed 0.3729 on row 2, and −3.2707 against 2.8344 on row 4. The shown readings break their own bounds, and the written figures stay within one step only through rounding.

## Item 3: the base
All four rows are refused on `125aaa39` with "The shell's inner corners could not be verified. Try a thinner wall or change the shape near the corners.", as the batch pins them.

## Item 4: the pins
- Of the 70 rows in the two tables, the trial builds four from triangles: exactly the four that `expected` names. Their route is also the only one that differs between base and trial. The other 66 rows are bit-identical on both trees (route, raw figures, shown readings, steps, written figures, sentence).
- `planes::figures` imports only `std` and `cases`, so it is a hand figure independent of the engine. My own hand agrees with it to about 1e-10.
- Every row's route is still pinned: `route != expected(case)` pushes a failure, and the counts are asserted.
- But the new assertion holds only the raw integrals. Nothing in the test holds the shown reading to its bound, so the within-step check on row 2 passes only by rounding.

## Item 5: the take-out
I removed the `.or_else(|| seam::flush(&planes, &local, t))` line at `layers.rs:73`.
- `shell_flush` goes red on the four rows and no others: each is "expected Triangles, got Refused(…corners…)". The counts fall back to [47,0,0,0,0,3] and [18,0,0,0,0,2].
- Panic line: `thread 'a_step_at_a_slope' panicked at crates/model/tests/shell_flush/main.rs:126:5`.
- After `git checkout -- crates/engine/src` it is green again (2 passed in the item 8 run).

## Item 6: one step to the side
Twelve rows of my own, all with inset 0 and the standard boss:

| Row | Trial | Base |
|---|---|---|
| Single 0.02, wall 0.05 | triangles; writes 2340 (10) / 93807 (1); hand 2344.4437 / 93807.7489; within | refused (law M) |
| Single 0.05, wall 0.5 | triangles; writes 23200 (100) / **92938 (1)**; hand 23159.7566 / 92939.1131; **area 1.11 steps off: the finding** | refused (law M) |
| Single 0.05, wall 2 | triangles; writes 90300 / 91466; hand 90266.1317 / 91466.4716; within | refused (law M) |
| Single 0.01, wall 1 | triangles; writes 46200 / 92995; hand 46197.7294 / 92995.4657; within | refused (law M) |
| Draft 0.05, wall 0.05 | triangles; writes 2300 / 91147; hand 2277.9328 / 91147.3475; within | refused (law M) |
| Draft 0.1, wall 0.05 | triangles; writes 2200 / 88380; hand 2208.7450 / 88379.9471; within | refused (law M) |
| Draft 0.5, wall 0.05 | triangles; writes 2000 (1000) / 71800 (100); hand 1794.7780 / 71824.6577; within | refused (law M) |
| Draft 0.1, wall 1 | triangles; writes 43400 / 87530; hand 43463.8570 / 87530.4082; within | refused (law M) |
| Draft 0.25, wall 2 | triangles; writes 78300 / 79620; hand 78391.6506 / 79625.5615; within | refused (law M) |
| Single 0.005, wall 0.05 | exact, bit-identical to the base | exact |
| Single 0.1, wall 0.05 | exact, bit-identical to the base, within | exact |
| Single 0.5, wall 0.05 | exact, bit-identical to the base, within | exact |

- No row that the base builds is refused on the trial.
- List apart (the base the same, to the bit): Single 0.005 at wall 0.05 builds exact with raw volume 2349.7857492. That is 6.9e-5 mm³ below the hand figure (2349.7858184, matched by both my hand and `planes.rs`), against a claimed error of 8.6e-9. The written 2349.786 at step 0.001 is still within. It is not a wrong written figure, but an exact body that is off its own bound.

## Item 7: no test dropped
- Test function names under `crates/model/tests` and `crates/engine/tests`: `125aaa39` 1310, `bc23d1ec` 1312, merge base `28e2667e` 1301, the join 1321.
- As multisets, the join is exactly base + branch − merge base. No name is missing from either side, and no test file of either side is missing.

## Item 8: runs on the trial
Every run below was release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, `ulimit -t 3600`, in the foreground.

| Run | Start | Exit | Seconds | Result |
|---|---|---|---|---|
| `join-rows-trial` (my probe, 82 rows) | 07:54:09 | 0 | 97 | 1 passed |
| `join-rows-base` (my probe on the base) | 07:55:49 | 0 | 98 | 1 passed |
| `join-takeout` (`shell_flush`, `seam::flush` out) | 07:58:59 | 101 | 28 | 2 failed |
| `join-model` | 07:59:51 | 0 | 69 | `shell_flush` 2, `shell_mitres` 5, `topo_far` 1, `topo_sections` 9 passed |
| `join-unit` (engine `--lib shell::`) | 08:01:04 | 0 | 20 | 13 passed |

## Probes not run, and why
- No app or window: not asked in this read.
- The whole crates and the app's tests: they are on the node.
- Which triangles carry `Facets.area`, and whether flat bodies built from triangles elsewhere (for example the recovered parts of my first read) break the area bound too. Not traced in the hour; the first read's tables did not keep the shown reading or its error.
- Shapes other than Single and Draft in the side rows.

## End state
- My probe `crates/model/tests/review_dz_join.rs` is removed from both worktrees; copies are kept in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dz/join/`.
- `git status --short` is empty in both. `reviewP` is detached at `007652214ee5…` and `trialB` at `125aaa394638…`; no branch was switched and nothing was committed.
- No process of mine is running.

My tables are `join/rows-trial.tsv` and `join/rows-base.tsv`; the hand program is `join/hand.py` and the judging script is `join/judge.py`.
