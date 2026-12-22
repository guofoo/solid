# Stage 4 with `centretiny1`, on `shellwalls1` round 5: the engineer's report (Codex), 2026-12-22

Saved by the architect at 08:24, verbatim from its `report6.md` (the Codex engineer of stage 4, by a resume, sandbox on,
07:03 to 08:24; branch `centretiny1`, head `0baec710`: the merge `6aa54025` of `shellwalls1` `40d617b9` and two commits
of tests). Its tables are in `exactdoubt1-union-evidence/`. The message it answers is `exactdoubt1-union-message.md`.

---

# centretiny1 and shellwalls1 round 5 · 2026-12-22

**The union holds both laws on the bodies measured.** All 234 exact movement cases and 177 exact DH cases fit. The largest miss used 29.28% of its allowance. Two far circular patterns alone became coarser than both parents. Near the origin, two patterned combs join DH’s two single combs in losing a digit against round 5, including one only 700 mm wide. None lost a digit against stage 4 there. I merged round 5, updated two test tables and corrected one hand reference. No production edits beyond the merge. All 39 gate volumes match.

## 1. Merge and inspection

I merged `shellwalls1` at `40d617b9` into `centretiny1` at `881d6c4a` without conflicts. The vendor tree matches round 5.

- In `digits.rs` the exact volume adds `(4ε × reach + fitted.standing) × |area|` using double bounds. The other error terms remain. The centre inherits both charges and keeps the tiny-coordinate and axis-span rules.
- In `exact.rs`, `moved_through` bounds the intermediate positions backwards, then takes the largest accumulated charge along a recipe path. Translation counts changed axes at landing, a mirror counts its subtraction away from the origin, and a turn counts six roundings plus landing. The exact move has no size surcharge. Its comment still names the removed `EXACT_ROUNDING` and an absent `tests/exact_moves.rs`.
- In `finish_spread.rs`, the refusal still uses the diagonal and exact measurement passes zero span. Triangle construction retains `rounding_at` and the move counts through `count_moves` and `Blend.moves`.

## 2. What the two charges cover

I found no explicit operation counted twice. A transform rounds the geometry before measurement. An excursion can leave an error after the body returns home. Evaluating the final faces can lose precision even if the recipe never moved them. Both bounds can cover the same observed miss, particularly at the last landing. These measurements establish neither independence nor tightness.

I used `MeshEngine::build_within` with 120 s CPU. Nine bodies and nine transformations at 10³, 10⁵, 10⁷, 10⁸, 10⁹ and 10¹⁰ mm gave 486 builds. I excluded 252 triangle results. All 234 exact IDs match round 5, whose 217 log lines contain 234 records. I compared with home and with box products, polygon sections times height and analytic cylinder, frustum, sphere and torus volumes. Both comparisons gave the same failures and worst case. I subtracted each charge separately, retaining other allowances and recovering standing from half the exact size error.

| Maximum miss / allowance | Exact | Union | Without reach | Without move |
|---|---:|---:|---:|---:|
| Translation | 68 | 0.05201 | 0.05245 | 0.05202 |
| Mirror | 34 | 0.02754 | 0.03433 | 0.03197 |
| Turn | 36 | 0.03724 | 0.03726 | 0.04996 |
| Out and back | 96 | 0.28820 | 0.28820 | 6,392,170 |

Without reach all 234 still fit by at least 3.47×. The sphere back from 10⁹ missed by 0.001122313 mm³ against 0.003894207. Without movement 13 returns by translation and 13 by mirror failed. The hexagonal prism back from 10¹⁰ missed by 0.004260341 against 6.665 × 10⁻¹⁰.

**Neither term suffices across both sets.** DH had zero raw or written volume misses and zero written centre misses on 177 exact bodies of 179. Removing reach left 86 raw misses, 85 unmoved. The moved `pat32_slab99999_mask57` missed by 0.234078128 against 0.088820499 without reach and 0.799384494 with it. Removing movement left `place_then_mirror_back_1e6`, `place_then_mirror_back_1e7` and `shell_turn_1e6_mirror_back` outside. See `margin6.tsv`, `dhShares6.tsv` and `dh6.tsv`.

## 3. Tests reconciled

The first run had two red tests. The digits and plate checks passed.

**shell_flat** failed the allowance comparison for 104 translations, comprising 8 Blocks, 29 L, 37 T, 15 edge and 15 six. Every step and numeral agreed. `red6.tsv` lists every row, hand volume from section and caps, raw value, both allowances, steps and readings. For Block open 3, wall 0.5, scale 100, shift 3000000, both wrote the true 6238800 at step 1. The allowance fell from 0.09542234248 to 0.08094610340. I replaced the old shift and diagonal charge with ε/2 times the norm of the three landing maxima. All axes translate here. The final reach and strict error and step checks remain.

**shell_documents** now checks equality on all four steps. The 2 m box and the copies exceeded the old ceilings because final reach alone takes each above 0.0005 mm³. The 4 m box earned a tighter step under round 5.

| Body | Stage 4 step | Round 5 step | Union step | Union reading | Hand mm³ |
|---|---:|---:|---:|---:|---:|
| 4 m box +100 mm | 0.01 | 0.01 | 0.001 | 64000000000 | 4000³ |
| 2 m box +100 m | 0.01 | 0.001 | 0.01 | 8000000000 | 2000³ |
| 8 × 6 × 4 m open L at 12.3 m | 0.1 | 0.01 | 0.01 | 8207857.04 | 8207857.044740772 |
| 32 boxes 3 m apart | 0.01 | 0.001 | 0.01 | 184320000 | 32 × 5760000 |

The two red rows had identical old and new numerals. Their union errors are 0.00242206255 and 0.000600126668. For the copies I also pinned 4.5ε × 93100 × 6451200 so a wrong path sum cannot hide inside step 0.01. Separately I replaced the L’s slightly low 8207857.044724 with floor plus wall strips, 32000000t + (28000t − 4t²)(4000 − t) at t = 0.057. Its reading stands.

## 4. Cost

I compared the two parents’ engine rules on the merged dependencies, using DH’s saved stage 4 trial for its rows. All 410 sweep and 350 ordinary round 5 volume steps matched the saved runs. Raw volumes stayed fixed.

| Set | Rows | Coarser than stage 4 | Coarser than round 5 |
|---|---:|---:|---:|
| DH | 179 | 0 | 68 volumes, 12 centre steps |
| Sweep | 410 | 0 | 33 volumes |
| Ordinary | 350 | 2 volumes | 2 volumes |
| Additional copies check, both routes | 2 | 0 | 1 volume |

No area or triangle step grew. Against round 5 the final reach replaces the old face estimate and propagates to the centre. Only circular Shell005 and Shell1 at [100000, −60000, 30000] cross the threshold against both parents. Turn and landing plus reach give 0.0005567003 and 0.0005555839. Both steps go from 0.001 to 0.01 and still write 30710.4 and 610560.

For longest side ≤ 1 m and reach ≤ diagonal, these are all the losses against round 5, each from 0.001 to 0.01. Reach times the large surface area suffices in each case.

| Comb | Round 5 | Union |
|---|---:|---:|
| 1 m, 350 teeth, corner | 505708154.506 | 505708154.51 |
| 1 m, 250 teeth, diagonal | 505991983.968 | 505991983.97 |
| 1 m, 32 × 25 teeth, origin | 494497959.184 | 494497959.18 |
| 700 mm, 32 × 40 teeth, corner | 159890632.911 | 159890632.91 |

The patterned cases already had steps 0.1 and 0.01 on stage 4. Round 5’s worst-path calculation reduces their movement charge. `cost6.tsv` gives all 941 rows, `coarser6.tsv` all 118 comparisons with causes, and `dhWritten6.tsv` the DH reading changes. `terms6.txt` and `hits6.txt` record 44 volume strings and 30 matching lines, none in app or demos.

## 5. Isolated take-outs

Eight executable checks went red. The ninth was a separate source check because app tests were excluded. I restored each change.

| Change | Failure on the union |
|---|---|
| Remove reach | 239/3852 centre coordinates. Plate 8765.4321 wrote step 0.001, expected 0.01. |
| Factor 4 → 1 | 1282/1284 volume checks, 667 step differences, same plate. One raw miss, slab 99999 wall 0.05 mask 57, 0.00533125 > 0.00444098. No written miss in the table. |
| Remove standing from volume | 104/1284 allowances, copies allowance and 30/400 moves. Shell mirrored back from 45848969577.067345 wrote 7677.776 for 7677.6 at 0.001. |
| Undo tiny centre rounding | 129/3852 coordinates and two unit tests. |
| Omit pattern count | 5/96, including 7677.776 for 7677.6. |
| Omit stock-frame count | 2/32, including 7677.602 for 7677.6. |
| Restore exact size charge | 4 m step 0.01 and L step 0.1. Copies error 0.00113414779. |
| Sum branches | Copies error 0.002600548896. |
| Restore round 4 walls text | `writer6.py` found two unlisted `.shown()` calls at 559–560 in the old file, zero restored. |

The **32-box step alone stays green** at 0.01 for both exact take-outs because reach already sets it. The independent allowance check fails both.

## 6. Runs and hand-back

All files named here are beside `report6.md` in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/exactdoubt1/`. `runs6.tsv` has the exact commands and starts from `date`. Each run has a matching `.log`. Runs were serial, foreground, release, offline with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. Times are PST on December 22. Test counts are passed/failed/ignored.

| Start | Run | Exit | Seconds | Result |
|---|---|---:|---:|---|
| 07:04:03 | merge6 | 0 | 1 | Clean merge |
| 07:04:04 | base6 | 101 | 72 | 4/2/0 |
| 07:05:28 | union6 | 101 | 32 | Probe delimiter error |
| 07:06:06 | both6 | 101 | 0 | Probe moved string |
| 07:06:15 | measured6 | 0 | 1483 | Corrected probe, 486 movement builds and 941 cost rows |
| 07:31:09 | margin6 | 0 | 0 | 234 exact |
| 07:31:09 | wallsout6 | 1 | 0 | 2 unlisted calls |
| 07:31:09 | wallsback6 | 0 | 0 | 0 unlisted |
| 07:31:10 | s4cost6 | 0 | 19 | 762 rows |
| 07:31:30 | r5cost6 | 0 | 255 | 941 rows |
| 07:35:51 | score6 | 0 | 1 | 941 comparisons by row |
| 07:35:52 | verify6 | 0 | 0 | 234 exact IDs matched |
| 07:35:52 | focus6 | 0 | 32 | 2/0/0 |
| 07:36:32 | exact_size6 | 101 | 8 | 0/1/0 |
| 07:36:41 | exact_path6 | 101 | 6 | 0/1/0 |
| 07:36:47 | reach6 | 101 | 33 | 0/2/0 |
| 07:37:21 | factor6 | 101 | 36 | 0/2/0 |
| 07:37:57 | centre6 | 101 | 35 | 1/3/0 |
| 07:38:33 | standing6 | 101 | 165 | 0/3/0 |
| 07:41:18 | pattern6 | 101 | 106 | 0/1/0 |
| 07:43:05 | stock_frame6 | 101 | 13 | 0/1/0 |
| 07:43:25 | audit6 | 0 | 0 | 410 saved sweep steps matched |
| 07:43:25 | model6 | 0 | 274 | 22/0/0 shell_documents, 3/0/0 shell_walls |
| 07:48:00 | engine6 | 0 | 1678 | 535/0/0 whole engine |
| 08:15:57 | volumes6 | 0 | 71 | 39/39 as recorded |
| 08:17:43 | end6 | 1 | 0 | Column case error |
| 08:17:48 | final6 | 0 | 1 | 44 strings, 30 hits. Old ordinary format missed |
| 08:18:14 | ordinary6 | 0 | 0 | Corrected parser, 350 matched |
| 08:18:15 | exact_sizeagain6 | 101 | 5 | 0/1/0 with corrected L |
| 08:18:21 | exact_pathagain6 | 101 | 4 | 0/1/0 with corrected L |
| 08:18:25 | lastmodel6 | 0 | 265 | 22/0/0 shell_documents, 3/0/0 shell_walls |

Engine and gate ran on `71ee0347`. Only the model test’s L reference changed afterward. I reran both model targets on the final head.

I did not run the app, windows, demos, whole model or vendor suites. App coverage for the merged behavior includes the far turned Shell in `mass_properties::about::walls`, both last-digit volume tests in `mass_properties`, `fields::tests::tiny_centre_coordinates_are_written_to_their_doubt`, `tests::seam::every_bounded_writer_has_a_digit_table` and downstream `export` checks. The app seam test itself remains unrun here.

`git log --oneline --first-parent 881d6c4a..HEAD`

```
0baec710 Compute the shelled L reference from the floor and wall strips
71ee0347 Test round 5 translations and the final reach together on exact bodies
6aa54025 Merge branch 'shellwalls1' into centretiny1
```

`git status --short` was empty. No sandbox refusal occurred. All my foreground commands have exited and nothing of mine is still running.

