# `exactdoubt1` stage 2: the engineer's report (Codex), 2026-12-20

Saved by the architect at the hand-back (17:17), verbatim (`report.md` in the engineer's folder; the run was 16:17 to 17:16, session `01a295f5-9604-7103-b141-545a9fb4a832`; branch `exactdoubt1` at `e883bdb0`, worktree `runE`). Its score table is beside this file: `exactdoubt1-stage2-score.tsv`.

---

# exactdoubt1 stage 2 · 2026-12-20

**Do not merge this trial. None of factors 1, 2 or 4 holds.** At four, 163 of the 244 December 19 written misses come within a step, 81 remain, and three previously right rows miss. The translated sweeps also gain wrong digits. I kept four on the local branch for inspection. I did not extend the passing `shell_flat` test to the failing scales.

All evidence below is in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/exactdoubt1/`.

## What changed

- `8f86c02d` records the magnitude of each accepted trim span once for area, volume and every selected moment component. The signed operations still integrate by quadrature within a span, add spans within trims, add trims on each face and add selected faces on the body. Magnitudes pass through the latter sums with the same selection and absolute density weights for mass moments. Taking magnitudes again after cancellation loses information. Adding every subtotal as well counts terms repeatedly.
- `3c318021` carries the sums in face queries and cached volume and centre results. Complete round bodies count the formula once, round Shells the absolute skin volumes.
- `e883bdb0` replaces `summed()` with four times 2⁻⁵² times the measured volume sum. Area retains its own allowance. Centre and mass inherit the volume allowance. All 4,603 exact comparisons preserved volume bits, area and centre, including the 36 exact gate entries. The other gate entries are two triangle builds and one recorded failed feature.

## Volume results

Entries are **covered / still out / newly out**. Losses count previously right readings losing one / two / three digits. Gains count rows gaining one / two. A change of step can leave the numeral unchanged.

| Set | Factor | Raw | Written | Losses | Gains |
|---|---:|---:|---:|---:|---:|
| Dec 19, 3,727 | 1 | 389/395/297 | 163/81/8 | 90/2/3 | 353/1064 |
| | 2 | 474/310/66 | 163/81/3 | 115/9/3 | 820/597 |
| | 4 | 482/302/50 | 163/81/3 | 120/56/3 | 1378/30 |
| Round 3, 421 | 1 | 109/117/65 | 56/7/5 | 0/0/0 | 58/10 |
| | 2 | 131/95/46 | 56/7/4 | 0/0/0 | 68/0 |
| | 4 | 148/78/33 | 56/7/4 | 0/0/0 | 68/0 |
| shell_flat, 419 | 1 | 102/119/70 | 48/10/3 | 0/0/0 | 54/10 |
| | 2 | 118/103/48 | 48/10/2 | 0/0/0 | 64/0 |
| | 4 | 145/76/36 | 48/10/2 | 0/0/0 | 64/0 |

The 790 old raw misses comprise 784 volume misses and six centre-only misses. Counting either figure, the three factors cover 392/477/485, leave 398/313/305 and introduce 297/67/54. The 54 slot, plate and tube controls all stay right. All 12 written misses among 18 frames are covered at every factor. Two raw frame misses remain at one, none at two or four.

`score.tsv`, `factors.tsv`, `left.tsv`, `class-centres.tsv` and `moves.tsv` give the counts, rows, residuals and old/new readings. Factor zero denotes the separate Neumaier trial. The original sweep and `shell_flat` use different translations. Of 1,280 small-scale recipes in each sweep, 421 and 419 built exactly. I used the original sweep's reported step ratios and the test's floating comparison respectively. The latter counts 58 old written misses. Comparing printed decimals directly with the stored hand column gives 56. Recomputing sections in decimal arithmetic gives 59 and 54 old written misses respectively, and 11 and 12 at four (`decimal.tsv`). The discrepancy includes hand subtraction on the bevelled stock and comparisons at exactly one step.

## What the sum misses

All 84 December 19 written misses at four are masks 51, 53 or 60. For `slab-99999-0-53` the span, boundary and face sums are each 9999797.503799215 mm³. The miss is 0.002774215 against 0.00000000888 allowed. The thin width can already be wrong before the additions. For the translated L with two openings at scale 1000 and wall 0.05, the raw miss is 0.508417 against 0.341060 allowed.

`levels.patch` and `levels.tsv` measure inner Gauss contributions and positive Cash–Karp weights on the same accepted steps. All the residual volume cases used the Gauss path. Substituting the quadrature sum adds at most 1.91×10⁻¹⁸ mm³ of allowance and covers zero additional misses. Even adding quadrature, boundary and face sums on top covers only 29 of 352, 70 of 111 and 64 of 112 raw residuals respectively. The experiment does not isolate where each input lost precision.

## Readings and trial

`tools/gate/volumes.sh` matched 39/39. It compares raw volume to six decimals, area to four, counts and build outcomes. It does not compare displayed precision. No gate reading moved (`measured-gate.tsv`). Across the three exact sets, 596, 95 and 80 volume numerals changed at four. All December 19 written centres remained within a step.

The repository scan (`pins.tsv`) found these historical readings outside the notes. No live pin moved in the demos, app mass tests, model tests or README. I changed no pinned figure or historical text.

| Record | Old mm³ | Factor four mm³ |
|---|---:|---:|
| Changelog line 164 and decisions, 20 m cube | 119999600.003 | 119999600 |
| Decisions, 99998 mm cube | 1499939500.797 | 1499939500 |
| Decisions, 30 m cube | 2699940000.005 | 2699940000 |
| Decisions, 30 m frame | 179999699.983 | 179999700 |
| Decisions, translated L | 559999600.508 | 559999601 |

**Neumaier recovered zero misses at the original step.** `neumaier.patch` is uncommitted. Only five tube controls changed volume bits in the sweeps. Three gate entries changed (`trial-gate.tsv`). Both `crates/model/tests/fixtures/knob2.solid` and `tools/gate/parts/knob2.solid` went from 22036.265481785675 to 22036.265481785667. `samples/bracket.solid` went from 116586.56762922578 to 116586.56762922577.

## Runs

All starts are PST on December 20 from `date`. `runs.tsv` gives every command, start, exit and seconds and each named log gives its output. Cargo used `cargo test --release --offline` with both thread caps at four. Each exact probe used `build_within` with 120 CPU seconds. Counts are passed / failed / ignored.

| Run | Start | Seconds | Exit | Counts |
|---|---|---:|---:|---|
| Baseline probe | 16:18:28 | 442 | 0 | 1/0/0 |
| Factor and quadrature probe | 16:25:56 | 349 | 0 | 1/0/0 |
| Neumaier probe | 16:31:47 | 296 | 0 | 1/0/0 |
| Kernel manifest | 16:36:43 | 0 | 101 | No tests |
| Kernel package | 16:36:48 | 0 | 101 | No tests |
| Facade targeted | 16:36:48 | 914 | 0 | 7/0/0 |
| Kernel properties | 16:52:13 | 205 | 0 | 5/0/0 |
| Engine rims | 16:55:38 | 7 | 0 | 1/0/0 |
| Kernel removal | 16:55:55 | 107 | 101 | 0/1/0 |
| Facade removal | 16:57:42 | 10 | 101 | 0/1/0 |
| Engine removal | 16:57:53 | 7 | 101 | 0/1/0 |
| Kernel whole | 16:58:00 | 231 | 0 | 2590/0/0 |
| Engine whole | 17:01:51 | 594 | 0 | 522/0/0 |
| Volume gate | 17:11:45 | 107 | 0 | 39/0/0 entries |

The probes ran `-p solid-model --test zz_doubt -- --nocapture`. The temporary source is preserved through `generate.py`, `measured.rs` and `trial.rs`. The targeted runs used `--lib mass::integrator::properties::`, `-p makepad-csg-brep-model --lib -- query::tests:: engine::deadline_tests:: ops::shell_round::tests::` and `-p solid-engine --test shell_flat thin_rims_keep_volume_within_its_reported_error`. Whole runs used `--manifest-path "$D/kernel/Cargo.toml" --no-fail-fast` and `-p solid-engine --no-fail-fast`, with `D` the evidence folder.

Cargo found the enclosing checkout's workspace and rejected the vendor manifest, then refused to test a nonmember with dev dependencies. The scratch `kernel/Cargo.toml` points directly to this worktree's kernel library and the same local dependencies. No vendor manifest edit. An extra decimal check initially miscounted the L's open arm and the first pin scan mixed bytes and text. Both passed after correction. `score_corrected.log` supersedes the first trial scoring, which used the candidate's rounded value. The corrected scorer reproduces every baseline reading before applying the original step to the trial raw volume.

The three `*-red.patch` files reproduce the expected failures. Removing span accumulation gave zero rim area sum. Passing only net volume failed the facade's 90× check. Restoring the old engine estimate gave 44999850.000342816 for 44999850 with only 0.0000004499985 allowed. I restored each repair before the next run.

Skipped as directed were the app, all windows and demos, process listing, and whole model and facade suites. No model pin required a separate run. Local branch `exactdoubt1` ends at `e883bdb0742da7d23ec4c70069e41938906aa27c`. `git status --short` is empty. All my foreground commands finished and nothing was started detached.
