# loftmatch1, stage 2 (the build): the Opus engineer's hand-back (head `6ac97f5b`)

Handed back on 2026-12-18 at 23:05; saved here by the architect from the engineer's last
message, which is the only copy. Kept as it came.

---

loftmatch1 stage 2 report (Opus engineer). Worktree `/Users/edwardtan/git/solid-new/.worktrees/new/agyB`, branch `loftmatch1`, based on main 4ff31a9e. Report written Fri Dec 18 23:05:05 PST 2026.

## 1. The six conditions: all held, measured with the rule before anything was committed

1. **Straight rows with an exact body:** the triangle build equals the exact build in every row. The relative difference is 0.00e+00 and the vertex distance is 0 to 1e-6 mm. That is at the f32 floor, about 1.9e-6 mm at those coordinates. Circle rows are unchanged.
2. **Turned squares**, centred and off centre (8, 5), at 1, 5, 10, 20, 30 and 44°: each one's own solid is 7500(2+cos t), with a difference of 0.000. At 45° the shape is the same, by the counter-clockwise tie. 0° and 90° remain prisms at 22500.
3. **Three sections:** turned squares 0/10/20 give their own solid, 22386.058. Rectangles 40x20 / 20x20 / 20x40 give 15000 exactly.
4. **Grid** (stride 5, 1700 cells): the summary is identical to before. That means 0 exact bodies not built, 0 doubts failing and 0 written figures outside their step. The worst vertex distance is 0.004660 mm and the worst relative difference 1.269e-3. In 477 Rect rows the unrounded value moved only in its last float bits; no number moved. `loft_grids` printed the same counts: "14160 cells, 8550 exact, 480 refused. Wrong … 0".
5. **Tracked Loft files:** the output is identical to before (empty diff). `tools/gate/volumes.sh` printed "39 bodies compared, 0 not compared, all as recorded".
6. **Existing tests** all pass unchanged: the sections.rs unit tests, `loft_frames`, `loft_names`, and the model's `loftnames`, `loftsides` and `loftcopies`. No test asserted today's joining. The old `matched_rings` signature is kept as a `#[cfg(test)]` wrapper, so the old unit tests run as they were.

**Tie band (rule b):** rounding can choose either way only for |t−45°| ≤ TIE/(2 sin 45°). That is 7.1e-10 rad, or 4.05e-8°. `TIE = 1e-9` of the corners' own size, and rounding of the corners (about 1e-16 relative) falls far inside the band.

## 2. The table, in summary

Full tables: `/private/tmp/claude-501/s/283008210176/scratchpad/opus/loftmatch1/table_new.md` and `engine_rows_new.tsv`. Stage 1 tables sit beside them.

- **Turned rows:** the mesh sits 13.6 to 20 mm³ below its own solid. It stays within about 0.014 to 0.024 mm of the corner-to-corner surface, which is the 0.02 mm sketch chord. The doubt holds in every turned row.
- **The reviewer's case:** its own solid is 22047.695. Its base shows 22101.727 ± 73.746 (mesh 22028.657), written "about 22000" where it was "about 20000". With the Chamfer it shows 22050.768 ± 73.590.
- **Rectangles of different proportions:** 40x20→20x20 is now 15000, where it was 14861.111. The triangle build now matches the exact build.
- **Union with another approximate body:** 15714.73, written "about 15720".
- **Circles, circle-to-lines and arcs:** unchanged.

## 3. What changed

Only three files, 507 insertions and 15 deletions against the merge base:

- `c6f68db1` "Join straight Loft sections corner to corner by least turn, side to side (N-467)". Only `crates/engine/src/sections.rs` changes.
  - New: `joined_rings`, a periodic piecewise-linear `Turn` map, `corners`, `least_turn` and `corner_join`, plus `const TIE`.
  - Samples are the union of every section's vertices, mapped back to the first section's perimeter.
  - Twisted cells are cut until they stand within the sketch chord of their triangles. The twist measured is out of plane only, so flat trapezoids are not cut. Bands are raised to that need, at most 64.
  - `loft()` marks a section straight when its outline is a Rect or a Path of Lines only. Any pair with an arc, or with different corner counts, keeps the old rule.
  - Not touched: `digits.rs`, `display.rs`, `exact/recipe/loft.rs` and `vendor/`.
- `7c43d91b` "Hold the corner-to-corner Loft joining with tests built from its class (N-467)". Adds the unit test `a_tie_between_two_shifts_goes_counter_clockwise` in sections.rs and the new file `crates/engine/tests/loft_joining.rs`.
- `6ac97f5b` "Changelog: …", in `CHANGELOG.md`.
  - What changes for a person.
  - A saved part opens with the new shape, with no word in the window, and Save writes the same bytes.
  - "Still open": arcs and unequal corner counts keep the old joining, and the doubt rows below.

The take-out is not a commit. It was done in the tree and restored, as below.

## 4. The tests, and what was red before

`loft_joining.rs` holds five tests:

- **Turned squares:** 0, 1, 5, 10, 20, 30, 44, 45, 46 and 90° × centred and off centre.
  - Volume within standoff × lateral area of the ruled figure.
  - A crease on every twisted joined corner line.
  - 22500 to 1e-6 where the least turn is 0.
- **The 45° tie:** the counter-clockwise crease (15,15,0)→(0,21.213,25) is present and the clockwise one is absent.
- **Parallel rectangles**, 9 cells of different proportions:
  - exact equals the hand figure to 1e-6;
  - triangles equal exact to 1e-9 relative;
  - every vertex lies within 1e-5 mm of the exact mesh.
- **Three sections pair by pair:** turned squares 0/10/20; rectangles at 15000; a square / a square turned 30° off centre / a square.
- **The reviewer's case** on the Front plane.

The unit test's table of turns runs from 0 to 136°, including 45±1e-9 and 45±1e-6. It also checks that moving the section off centre changes nothing, and that a square against a pentagon gives None.

With main's joining, all five `loft_joining` tests and the unit test are red (take-out 1).

## 5. The take-out

Each one was restored from a kept copy. Afterwards `git diff` was clean apart from the committed work.

1. **The old joining for every pair.** All 5 `loft_joining` tests fail:
   - "the counter-clockwise crease is missing";
   - "volume 22503.07972928083 against 22047.694655894313 (within 62.55…)";
   - "square 30 to the same turned 1 deg… no crease from corner [-15.0, -15.0, 0.0] to the corner [-14.7359…, -15.2595…, 25.0]";
   - "three squares turned 0, 10, 20: volume 22471.338529, corner to corner 22386.058148, more than 62.570 apart";
   - "40x20 to 20x20: from triangles 14861.111111111, exact 15000.000000000".
2. **The tie reversed.** The tie test fails, and so does the turned-square test: "turned 45 deg… no crease from corner [-15,-15,0] to [-1.78e-15,-21.213…,25]". The unit test fails: "turned 45, left: Some(3)".
3. **The twisted cuts removed:**
   - reviewer's case 21324.268 against 22047.695;
   - 1° gives 22384.606905 against 22498.857714 ("more than 60.007 apart");
   - three sections 21563.688084 against 22386.058148.

## 6. Rows where the shown doubt does not hold (for loftdoubt1)

- **Three circles r15/r10/r15:** 16235.266 ± 3636.243 against 19896.753. Unchanged; the cause is the crease. Written "about 20000", which is within its step.
- **Rect 100x4↔2x2 (preview):** 3386.924 ± 0.015 against 3386.667, written "about 3386.9", outside its step of 0.1. **This one is new.** The mesh is now exact (3386.667), and the doubt arithmetic adds 0.258 on top of it. The fault is in digits/display, which were out of my scope.
- **Three squares 20/14/10:** 8458.416 ± 288.251 against 8746.667, the same as today. It holds only at its edge, written "about 8000".

## 7. The runs

All with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline and release, on the final head 6ac97f5b.

| run | time | exit | passed | failed | ignored | seconds |
| --- | --- | --- | --- | --- | --- | --- |
| `-p solid-engine --no-fail-fast` | 22:43:19–22:49:57 | 0 | 474 | 0 | 0 | 358.3 (test time, 46 binaries) |
| model `loft_grids`, `loftnames`, `loftsides`, `loftcopies`, `sweep_loft_draft` | 22:50:15–22:57:38 | 0 | 3 + 4 + 4 + 3 + 21 | 0 | 0 | loft_grids 366.12 |
| model `every_tracked_part_round_trips`, `every_part_builds_to_the_recorded_table_of_volumes` | to 23:00:43 | 0 | 2 | 0 | 0 | 12.88 and 76.39 |
| `tools/gate/volumes.sh` | 23:00:59–23:02:08 | 0 | 39 as recorded | 0 | n/a | 238.4 s CPU |
| app guards `tests::seam:: tests::clocks:: tests::temp_places:: tests::sources::` | 23:02:08–23:03:35 | 0 | 28 | 0 | 0 | 0.83 |

Before the commits I also ran the gate runs on the joining: `loft_grids` took 670 s with the same counts, and `volumes.sh` ran 22:38:41–22:41:30 with 39 as recorded.

## 8. What was not run

- The model's whole crate, the app's whole crate and the demos. Those are the architect's.
- The guards `tests::new_features::`, `tests::window::` and `tests::demo_lines::`, which the brief did not list.
- The grid only at stride 5: 1700 of 8550 exact cells.
- No app window was started, and nothing was checked by eye on the GPU.

## 9. State

`git status --short`: empty.

`git log --oneline main..loftmatch1`:
```
6ac97f5b Changelog: a Loft joins straight outlines corner to corner, and what is still open (N-467)
7c43d91b Hold the corner-to-corner Loft joining with tests built from its class (N-467)
c6f68db1 Join straight Loft sections corner to corner by least turn, side to side (N-467)
```

main has moved on since the merge base (notes and decisions only). A two-dot diff therefore shows those docs as deletions; the three-dot diff has only the three files above.

Logs, probes and tables are in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/loftmatch1/`. Logs: `run_engine.log`, `run_model_loft.log`, `run_model_corpus.log`, `run_volumes.log`, `run_guards.log` and `takeout1-3.log`. Probe copies are in `probes_stage2/`.
