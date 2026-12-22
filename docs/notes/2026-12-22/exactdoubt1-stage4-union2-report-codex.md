# `exactdoubt1` stage 4 (`centretiny1`), the second merge: the batch `ready22b` merged in, both sides' tests: the report (Codex, `gpt-6.3-astra`, sandbox on), 2026-12-22

Saved by the architect at its end (10:49 to 11:30), verbatim from its `report7.md`; its last message is the same text. Head `13e18960` on `centretiny1`. Its tables (`links7.tsv`, `stock7.tsv`, `runs7.tsv`) are in `exactdoubt1-stage4-union2-evidence/` beside this note. The message it answers is `exactdoubt1-union2-message.md` (decision N-686).

---

# centretiny1 on ready22b · 2026-12-22

**Both laws hold on the batch in the tests run.** The exact stock’s volume charge enters the finished triangle Chamfer zero times. Its movement charge survives. All 44 Chamfer rows fit, all four paired checks passed unchanged, and all 39 gate volumes matched. I merged `31465347` and corrected only the `moved_through` comment. **The whole engine run remains red on this head** with one failure in `shell_far`. I reproduced it on the batch alone and verified that the separate N-690 test repair passes on the union.

## 1. Merge and inspection

`git merge --no-edit ready22b` made `6db05f7f` on `centretiny1` without conflicts. The vendor tree matches the batch.

- In `exact.rs`, `triangles_moved` returns the kernel mesh and the worst-path movement distance from its recipe and double bounds. I checked the separate exact measurement path and the checks on `chamfer_as_before`.
- In `mesh_engine.rs`, `WorkerStart` and `WorkerStopped` both bypass the chain. I checked the whole-run condition for link 2, the allowed causes for link 3 and the fresh plain preview for link 4. The engine test enumerating the exact attempt’s ends passed.
- `digits.rs` and `finish.rs` were unchanged by the merge. I checked the exact-only branch of `volume_error`, the facet branch of `shown_volume`, and the stock, tools and return moves recorded by `Blend.moves` for `count_moves`.

## 2. Both sides’ tests

The engine passed 552 tests and failed one. All 15 `shell_flat`, both `crossing_bores` and all three `digits::tests` passed. The model passed 24 `shell_documents`, 3 `shell_walls` and 19 `chamfer_runs`.

The Revolve and Hole pairs each had a zero allowance gap at both places on both engines. Both results in each pair were triangle bodies. The mirrored-stock gaps in mm³ also held.

| Link | Measured gap | Hand gap | Relative difference | Limit |
|---|---:|---:|---:|---:|
| 2, size 1.8 | 3.837143893e-6 | 3.837101147e-6 | +0.001114% | 0.01% |
| 3, size 1.98 | 3.657929028e-6 | 3.830910964e-6 | −4.5154% | 25% |

**The failure was two rows with two diagnostics each** in `far_shells_keep_their_route_and_their_figures`. At 10⁶ mm the test expected bare reasons. Chamfer2 along X gave “the exact kernel could not verify a normal offset of 2 mm on every shell face” and Chamfer2V along Y gave “the exact surface failed its triangle check”, each inside “The exact body was not taken (…), so the Chamfer is cut at its size in triangles on the exact body before it.”

| Row | Volume ± error, mm³ | Area ± error, mm² |
|---|---:|---:|
| Chamfer2 | 3310.117844 ± 252.079560 | 3461.581076 ± 396.458077 |
| Chamfer2V | 3310.114965 ± 252.072446 | 3461.580754 ± 393.869693 |
| Hand, both | 3314.982918 | 3462.309258 |

The hand calculation subtracts the inner bevelled post from the outer one, then adds both skins and the opening ring for area. The inner bevel leg is 1.5 − 2(2 − √2) mm. Both rows round to 3000 for each measure at step 1000. The batch and union gave identical figures and words. Link 2’s full sentence is correct under N-663. No expectation moved because of the exact law.

N-690 assigns these rows to `meet22`. I temporarily substituted only `crates/engine/tests/shell_far.rs` from `3f06e538`. All 54 rows passed, including its new figure checks. I restored the file and left that separate commit for the batch merge.

## 3. What the links carry

Link 2 cuts on the stock’s triangles. It multiplies the stock movement distance by the cut body’s area, counts the cut’s frame moves and adds the uncertain removal where applicable. Link 3 uses the movement distance on its own result plus the rolling-ball allowance. Link 4 rebuilds in triangles. Each measures the resulting facets. None imports the stock’s exact integral or its `4ε × reach × area` error.

I replayed the 44 rows with and without that exact term. The reference is the exact home stock less the hand-computed whole run for links 2 and 3, or the picked edge with square ends for the plain route. The latter is an approximation at the ends.

| Route | Rows | Miss / allowance at worst, mm³ | Share with term | Share without |
|---|---:|---:|---:|---:|
| Link 2 | 8 | 0.024415 / 77.091511 | 0.03167% | 0.03167% |
| Link 3 | 6 | 6.696342 / 97.444805 | 6.87193% | 6.87193% |
| Link 4 | 8 | 0.096953 / 23.145410 | 0.41889% | 0.41889% |
| Mesh only | 22 | 0.096956 / 21.078618 | 0.45998% | 0.45998% |

All 44 values, allowances, written figures and steps were identical across runs. The worst was link 3 mirrored back from 10⁷ mm. No written miss exceeded 0.197 step.

The stock alone was exact at home and in only 3 of 11 far builds, counting 10⁷ twice. Removing reach reduced its allowance by 2.97235e-6 mm³ at 10⁶ and 2.97231e-5 at 10⁷. The eight triangle controls were unchanged. Getting the kernel’s stock triangles does not guarantee a standalone exact reading. Full results are in `links7.tsv` and `stock7.tsv`.

## 4. Comment

`13e18960` replaces the stale test and constant references with the real `shell_documents/moves.rs` checks, the separate final reach and integration terms, and the movement distance passed to a triangle Chamfer. No executable line changed.

## 5. Isolated take-outs

All six went red separately and were restored. None was masked by the other law.

| Removed or changed | Failure |
|---|---|
| Exact reach | 239/3852 centre coordinates. The 8765.4321 mm plate gave step 0.001 instead of 0.01. |
| Exact factor 4 → 1 | 1282/1284 volume checks and the same plate. The 99999 × 99999 × 999.99 slab, wall 0.05, mask 57, missed by 0.00533125 against 0.00444098. |
| Tiny-coordinate repair | 129/3852 coordinates and two unit tests, including −0.00049 ± 0.0002 where zero was required. |
| Exact standing in volume | 104/1284 allowances, the 32-copy allowance and 30/400 moves. The Shell mirrored back from 45848969577.067345 wrote 7677.776 for 7677.6 at step 0.001. |
| Link 2 stock count | Mirrored gap fell to 4.2746251e-11 against 3.8371011e-6. |
| Link 3 stock count | Mirrored gap fell to −1.7298194e-7 against 3.8309110e-6. |

The 44 broad rows stayed green under either stock take-out. The links’ own cut allowances already cover them. The paired test caught each missing count.

## 6. Runs and hand-back

Files are beside `report7.md` in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/exactdoubt1/`. `runs7.tsv` has exact commands and starts from `date`. Each run has a matching log. Cargo ran serially in the foreground, release and offline, with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. My probes used `build_within` at 120 s CPU. The unmodified Chamfer suite uses the repository’s 900 s helper. I also reran both link checks restored at 120 s.

| Start PST | Run | Exit | Seconds | Passed/failed/ignored or result |
|---|---|---:|---:|---|
| 10:49:48 | merge7 | 0 | 3 | Clean merge |
| 10:49:54 | pins7 | 0 | 35 | 4/0/0 |
| 10:51:04 | links7 | 0 | 18 | 1/0/0 |
| 10:51:22 | linksout7 | 0 | 11 | 1/0/0 |
| 10:51:33 | link27 | 101 | 12 | 1/1/0 |
| 10:51:46 | link37 | 101 | 13 | 1/1/0 |
| 10:52:00 | reach7 | 101 | 41 | 0/2/0 |
| 10:52:24 | score7 | 0 | 0 | 44 rows, 12 controls |
| 10:52:55 | factor7 | 101 | 37 | 0/2/0 |
| 10:53:33 | centre7 | 101 | 46 | 1/3/0 |
| 10:54:20 | standing7 | 101 | 128 | 0/3/0 |
| 10:56:35 | model7 | 0 | 322 | 46/0/0 |
| 11:01:57 | engine7 | 101 | 1393 | 552/1/0 |
| 11:25:10 | volumes7 | 0 | 74 | 39/39 as recorded |
| 11:26:28 | batchfar7 | 101 | 16 | 0/1/0, two rows |
| 11:26:44 | unionfar7 | 101 | 18 | 0/1/0, same rows |
| 11:27:10 | meet7 | 0 | 90 | 1/0/0, temporary N-690 test |
| 11:28:41 | restore7 | 0 | 8 | 2/0/0 |

I did not run the app, windows, demos, whole model or vendor suites. Relevant app checks include both last-digit volume tests in `mass_properties`, `about::whole_run_removal_matches_the_chamfer_runs_table`, `about::walls`, `settle` for the worker reasons, `wrap` for Properties labels, `refresh::tests::approx1` for Chamfer readings, the tiny-coordinate test in `fields` and the bounded-writer guard in `tests::seam`.

`git log --oneline --first-parent 0baec710..HEAD`

```
13e18960 Describe movement and final measurement separately on the merged exact route
6db05f7f Merge branch 'ready22b' into centretiny1
```

`git status --short` was empty. No sandbox refusal occurred. All foreground commands have exited and nothing of mine is still running.
