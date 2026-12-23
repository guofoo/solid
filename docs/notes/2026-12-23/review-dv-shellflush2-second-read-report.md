# Review DV, the second read of `shellflush2` after its join with law M (trial `0f34e293` against the batch `45128299`): the report (Opus), 2026-12-23

Saved by the architect from the reviewer's hand-back, verbatim (review DV's Opus reviewer, resumed by message, 2026-12-23 03:16 to 04:12; the message is `docs/notes/2026-12-23/shellflush2-join-second-read-message.md`). Its tables and logs are in `review-dv-shellflush2-second-read-evidence/`. The architect's reading is decision N-737.

---

Clean

Review DV, second read of `shellflush2` joined with law M. The trial is `/Users/edwardtan/git/solid-new/.worktrees/new/reviewQm` at `0f34e293`; the batch is `45128299` (ready22x), got here by turning the kernel switch off in the trial. Work ran 2026-12-23, 03:16 to 04:12 PST.

None of the 89 rows the batch builds right is refused or wrong on the trial. No number on the trial is wrong. `shell_mitres` moved on exactly the six entries, and each is now within one step of my own plane integrals. The three take-outs fail where the engineer says they do. The 109 tracked Shells, the 432 `shell_corners` rows and the 39 volumes do not move.

## Findings

**None against the branch.**

**Listed apart: the batch's own behaviour, which the branch does not cause.** All of these are reachable by a person with app commands: Sketch, Extrude, Loft, Chamfer, Combine and Shell, built as in my probe from the first read.

1. **The batch writes wrong exact figures that the trial corrects.** There are 37 such rows. The trial builds all 37 within one step of the hand figure. Examples:
   - minimum 0.05: the batch writes 2506.013 / 100055.017 for 2500.657897 / 100056.531154.
   - hole 0.05: the batch writes 2554.016 / 101976.400 for 2548.661040 / 101977.913513. The trial writes 2548.661 / 101977.914, exact. Since shellcorner2 this corner is sharp, so the rolled figure from the first read no longer applies.
   - single 1: the batch writes 44687.988 for 44670.311911.
2. **Slope 0.01 at 0.05 is exact and wrong on the batch, and refused on the trial.**
   - The batch writes 2348.053 / 93949.281 for 2347.998123 / 93949.925276, which is 55 and 644 steps off.
   - The trial refuses it with law M's sentence, which is better than a wrong number.
3. **Law M refuses rows on both trees that were right before law M.** Each of these was within on both trees in the first read:
   - whole Draft 0.05 (it was triangles, 2000 / 81080);
   - twocorner 0.05, 1 and 5.9;
   - outward 11.9;
   - cutstep 9.9 and 5.9;
   - chamfercorner 11.9 and 5.9;
   - large 5000.

   These are refusals, not wrong numbers. The batch, which is main's code plus rebuildsay1, already does this.
4. **Kernel finding, as the coordinator gave it.** An outward extended offset of 0.05 integrates to 997631.519583 against 997626.132953 by planes. No app command or facade route reaches it; see item 6.

## Item 1: the owed first run

The count before it was 0. I ran `cargo test --release --offline -p solid --bin solid -- mass_properties::` plus the filters of `docs/notes/2026-12-20/app-source-guards.txt`, from a clean build. It started at 03:17:04, exited 0, and gave 187 passed, 0 failed, 0 ignored in 990 s. Nothing was red.

## Item 2: nothing right is lost by the join

I ran 89 rows: my 88 plus a duplicate of loft 0.05. Each row has three columns: batch (switch off), trial, and hand figure.

- Tables, all under `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dv/r2/tables/`:
  - `compare.tsv`: the three columns side by side;
  - `batch-judged.tsv` and `trial-judged.tsv`: each tree judged against the hand figures;
  - `first-read-vs-now.tsv`: the first read's verdicts against today's.
- Batch against trial, row by row:

  | Batch | Trial | Rows |
  |---|---|---:|
  | within | within | 11 |
  | OUTSIDE | within | 37 |
  | refused | within | 16 |
  | OUTSIDE | refused | 1 (slope 0.01) |
  | refused | refused | 22 |
  | withheld | withheld | 1 (chamfercorner 0.05) |

- **Batch within and trial not within: none.**
- The three rows the trial now refuses:
  - **Slope 0.01:** the batch is exact and wrong (finding 2). On the trial the refusal is law M's: its words, from `crates/engine/src/shell.rs:406` (`unverified_corners`). Its rule releases no unverified erosion, where before the join this row fell through to triangles (2350 / 93950, within). The trial reaches that refusal only because the switch changes the kernel body. Without the switch the batch takes the exact route and writes the wrong figure.
  - **Slope 0.05:** law M's sentence on both trees, so the switch has no part in it.
  - **Whole Draft 0.05 and 1:** law M's sentence on both trees. The switch has no part in it either.
- No row is refused on the trial and right on the batch.

## Item 3: the six `shell_mitres` entries

Table: `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dv/r2/tables/item3-six.tsv`. Each entry was checked on both routes, new and cmd, which give the same figures. The step is 0.001 for both volume and area.

| Entry | My V | My A | Trial writes | Off by (steps) | Batch writes |
|---|---:|---:|---|---|---|
| loft_flush_0.05 | 2098.792753 | 83982.229157 | 2098.793 / 83982.229 | 0.25 / −0.16 | 2099.787 / 83981.642 |
| loft_flush_3.95 | 155037.823876 | 80902.632510 | 155037.824 / 80902.633 | 0.12 / 0.49 | 155037.951 / 80902.633 |
| wedge_flush_0.05 | 2188.966988 | 87589.109624 | 2188.967 / 87589.110 | 0.01 / 0.38 | 2190.177 / 87588.534 |

I compared the rest of `shell_mitres` row by row: all four tables, 1128 rows across the new, cmd and mesh entries. Exactly six rows moved, and they are those above. The tables are `mitres-compare.tsv`, `mitres-trial.tsv` and `mitres-batch.tsv` in the same folder. Counts:
- reviewed: 24 within, 42 refused on both.
- inward: 144 within, 300 refused on both.
- outward: 144 within, 252 refused on both.
- loft_and_wedge: 88 / 0 / 134 on the trial, 82 / 6 / 134 on the batch.

## Item 4: the take-outs

Each was taken out alone and restored. The kernel take-outs ran in my private copy, refreshed from the trial; after each one it was checked identical to the trial with `diff -r`. All panic lines are as the engineer gave them.

- **Switch off, kernel:** `inset_mitre.rs:112:5` "both triples must bound the new edge", left `([0, 0], 0)`, right as before.
- **Switch off, model:** both `shell_flush` tests fail at `main.rs:119:5`:
  - counts `[12, 34, 0, 0, 0, 4]` for `a_step_at_a_slope`;
  - counts `[2, 14, 0, 0, 0, 4]` for `different_histories_and_related_corners`.

  `shell_mitres/main.rs:91:5` fails with "within/outside/refused [82, 6, 134]", on exactly the six entries.
- **Inward check out:** `inset_fix_leaves_outward_offset_alone` fails at `inset_mitre.rs:202:5`, left 14, right 13.
- **Operation check out:** `inset_fix_leaves_local_operation_alone` fails at `inset_mitre.rs:256:5`, left 15, right 13.
- **Restored:**
  - the kernel's `inset_mitre`: 3 passed;
  - `shell_flush` and `shell_mitres`: 7 passed, 0 failed.

## Item 5: the record

The four places now say what the code does:
- **`step_gaps.rs:1–3`:** the header names both uses and both switches. Right.
- **The doc of `close_loop_gaps`:** it gives both causes and both remedies, joining the segment and splitting at the joint, or trimming. One small wording point, which does not block: it says "extend the short edge". The code extends whichever edge use's end lies away from the vertex; it does not choose by length.
- **`kernel.rs` struct doc against the field doc:** they now agree. The struct allows "A local switch can cite its Solid decision", and the field cites N-717 with no fork record. The field's claims hold:
  - dispatch implies extension (`p2.rs:441`);
  - a gap that cannot be closed refuses (`close_loop_gaps` returns `Err`);
  - the facade never asks for an outward extended offset (item 6).
- **`p2.rs:786–788`:** matches the code. Both uses share the closing pass, and only `step_walls` splits at step corners.

The engineer's two changelog sentences (item 7 of the join report):
- **Sentence 1** (now 2500.658 / 100056.531, previously 2506.013 / 100055.017): true. The trial writes 2500.658 / 100056.531 and the batch 2506.013 / 100055.017.
- **Sentence 2** (slope 0.01 formerly wrong exact 2348.053 / 93949.281, triangles 2350 / 93950 within before the join, now refused along with slope 0.05): true by my figures. One nuance only: slope 0.05 was refused before too, on main and on the pre-join trial, so "along with" should not be read as a change for 0.05.

## Item 6: the outward offset

- The facade's only offset calls with options are both in `vendor/csg_brep_model/src/ops.rs`. There is no other `OffsetOptions`, `offset_brep`, `shell_brep` or `api_*` call in the facade.
  - `shell_offset` (`ops.rs:983`): `distance: -thickness`, and `shell` (:963) refuses a thickness of 0 or below. So `set_inset(distance < 0)` (`p2.rs:1594`) is always true here.
  - `ops::offset` (`ops.rs:1116`): `extend_convex_edges: false`.
- `engine.rs:1439` and `:1443` are the only callers, for `BrepOp::Shell` and `BrepOp::Offset`.
- No crate under `crates/` calls the kernel's offset functions; the one hit is a comment in a test.

No app command or facade route reaches an outward extended offset.

## Item 7: nothing else moves

- **Tracked Shells:** 109 of them, identical byte for byte between batch and trial, and identical to the first read. Files: `tracked-trial.tsv` and `tracked-batch.tsv`.
- **`tools/gate/volumes.sh`** on the trial: "39 bodies compared, 0 not compared, all as recorded".
- **`shell_corners`:** recorded with the switch on and off. All six files (432 rows) are byte-identical, and the normal assertion run passes 7 / 0. The recordings are in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dv/r2/out/corners-on/` and `.../corners-off/`.

## Runs

All runs were release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, with starts from `date`. The record is `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dv/r2/runs.tsv` and the logs are in `r2/logs/`. Counts are passed / failed / ignored.

| Run | Start | Exit | Counts | Seconds |
|---|---|---:|---|---:|
| app-item1 (count before: 0) | 03:17:04 | 0 | 187/0/0 | 990 |
| on-probe | 03:34:56 | 0 | 2/0/0 | 39 |
| off-probe | 03:35:42 | 0 | 2/0/0 | 57 |
| off-tests (`shell_flush` + `shell_mitres`) | 03:36:39 | 101 | 4/3/0 | 67 |
| mitres-on | 03:39:02 | 0 | 1/0/0 | 59 |
| mitres-off | 03:40:06 | 0 | 1/0/0 | 58 |
| kernel-off | 03:41:31 | 101 | 2/1/0 | 270 |
| kernel-noinset | 03:46:01 | 101 | 2/1/0 | 268 |
| kernel-noop | 03:50:29 | 101 | 2/1/0 | 258 |
| kernel-restored | 03:54:48 | 0 | 3/0/0 | 264 |
| corners-record-on | 03:59:20 | 0 | 7/0/0 | 179 |
| corners-record-off | 04:02:19 | 0 | 7/0/0 | 170 |
| corners-assert | 04:05:09 | 0 | 7/0/0 | 156 |
| volumes.sh | 04:07:45 | 0 | 39 as recorded | 101 |
| restored-tests | 04:09:26 | 0 | 7/0/0 | 58 |

Probes ran under `ulimit -t`, and engine builds used `build_within` with 120 s. My probes are kept in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dv/probes/`: `review_dv.rs`, `review_dv_mitres.rs`, `cases_dv.py` and `judge_dv.py`.

## Not run, and why

- Left to the node, as the message says: the kernel's and facade's whole suites, the engine's whole crate, the rest of the app, and the demos.
- No window: not needed.
- I did not re-measure the price in CPU; N-729 took it, and no kernel code line moved since.
- I did not check the outward 997631.519583 figure by my own integral; it is unreachable (item 6).
- I did not use trialB; the switch off in the trial gave the batch's engine.

## State

- `git status --short` in reviewQm is empty, HEAD at `0f34e2933`. Both probe files were removed and each take-out was reverted.
- trialB was not touched: clean at `28e2667e2`.
- Nothing of mine is still running. The cargo, devhub and agy processes on the machine belong to others. One of them, the agy run `scalestock1`, was given my folder as an `--add-dir`; it is not mine and I did not touch it.
