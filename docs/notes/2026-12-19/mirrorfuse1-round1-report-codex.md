**No stop.** On `mirrorfuse1`, 1,200 false failures now build at the hand place. No previously right state, unmarked sentence or writer output changed. Deleting a repeat now names it in 2,520 marked failures. The 5,274 silent results from picks made after faces joined remain open.

Started Sat Dec 19 15:08:40 PST 2026. Finished Sat Dec 19 19:46:47 PST 2026. Both from `date`. `mirrorframe1` remains at `c585d5d5`.

## Commits

- `e6652ee2` A retains contributors before names collapse. A complete marked pick can resolve to one unique joined face. Direct names keep priority. Files under `crates/engine/src/` are `bindings.rs`, `display.rs`, `exact.rs`, `exact/names.rs`, `face_plane.rs` and `lib.rs`.
- `23558bc1` B uses the retained repeat label without inventing a copy number in `crates/model/src/document.rs`.
- `2dc2aadb` adds the table and deletion tests in `crates/model/tests/copy_frames.rs` and `copy_frames/joined.rs`. The 120 Mirror and 1,080 circular states cover Sketch, Hole, Plane, Extrude and Cut after edit, reopen and redo. Tests check volume change and material centroid.
- `e00dd299` updates `CHANGELOG.md` with the repair and the remaining silent failure.
- `2ba7cfc8` updates the marked Hole, Sketch and Plane expectations in `crates/model/tests/removealone1.rs` and checks which controls carry marks.

## Take-outs

Each private take-out exited 101 with 0 passed, 1 failed, 0 ignored. Restored together, the three tests passed in 48 s, exit 0.

- A out, 9 s, `copy_frames/joined.rs:79:9` — `Sketch at [-10.0, -15.0, 20.0]: [Some("Sketch 3: the end of Extrude 2, the copy of Mirror 1 is gone. Pick a flat face.")]`
- B out, 12 s, `copy_frames/joined.rs:306:13` — `assertion left == right failed`. Got “Sketch 3: the end of Extrude 2 is gone. Pick a flat face.” Expected “Sketch 3: the end of Extrude 2, a copy of Mirror 1 (removed) is gone. Pick a flat face.”

## Runs

Release, offline, four jobs and four test threads, one run at a time. Final head `2ba7cfc8`.

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Engine | 0 | 481 | 0 | 0 | 530 |
| Model, no fail fast | 0 | 934 | 0 | 4 | 6472 |
| Seven app guards | 0 | 43 | 0 | 0 | 42 |
| patterns:: | 0 | 68 | 0 | 0 | 185 |
| Volume gate, bodies | 0 | 39 | 0 | 0 | 87 |

The first model run on `e00dd299` exited 101 with 932 passed, 2 failed and 4 ignored in 6,949 s. The stale removal expectation passed after correction. The pillow-block test timed out twice, passed on the base and with the full display allowance privately, then passed unchanged in the final suite.

## Byte checks

All 34,760 main snapshots and all 34,760 branch snapshots round-tripped byte for byte. Fresh branch writes also matched the earlier head. Main geometry and sentences were unchanged. All 240 review documents and 25 tracked inputs matched main’s saves and build results. Against the input bytes directly, 240/240 and 23/25 matched. Both writers normalize `clevis.solid` and `clevis-changed.solid`.

## Private measurements

`stage2_footprint.tsv` and `stage2_click.tsv` each cover 34,760 states and 1,348 tracked files including three demo fixtures. Outcomes below divide the 5,274 silent states. Changed saves count byte-different snapshots across the full class.

| Law | Right | True failure | Still silent | Right changed | Changed saves |
|---|---:|---:|---:|---:|---:|
| F, footprint | 0 | 3544 | 1730 | 0 | 13024 |
| G, unique contributor | 654 | 1952 | 2668 | 0 | 7480 |
| G then F on ambiguous picks | 654 | 3520 | 1100 | 0 | 14520 |

All 18,030 right states stayed right. The separate 700 physical coincidences with a missing slot stayed wrong by slot under all three laws. G also recovered 696 of 1,236 remaining false failures.

**F** tested the original pick against the resolved face within 0.00001 mm, independently of the sketch outline. It would reject 886 each of Sketch, Plane, Extrude and Cut. Hole already tests its entry. The 845 stored sketch supports and 30 face-based Plane records in the corpus have no original click. F’s failures and save counts are projections assuming new joined supports store that point. No new format was built.

**G** tested the model pick at each intended copy centre against the contributors’ individual faces. Of 740 joined picks, 0 hit none, 340 hit one and 400 hit several. All 340 unique hits were the intended copy. The grid origin hit none in all 740 cases. The other 840 picks were distinct. The private capture used the unique contributor and rebuilt and resaved the documents. G’s byte changes were measured.

All three options leave old files alone. Zero tracked or demo results would change or newly fail. All 1,348 saves matched main’s writer, including 380 inputs both writers normalize. Missing historical clicks cannot be tested retrospectively.

**Recommend G for unique hits and a person’s choice for multiple hits.** F can catch an unsupported point but cannot identify a copy. Even combined, 960 angle changes and 140 states with a missing slot stayed silent. The last copy of a six-position 30° pattern shares its centre with slots 3 and 4. At 90° the Extrude still adds 2 mm³ at (−9.820508, −22.990381, 21) instead of (15, −20, 21).

## Not run

No windows, demo scripts, node trial, UI choice or count reassignment. No arbitrary off-centre click sweep. The four ignored model measurements were `measure_the_designers_new_features`, `measure_the_knobs_reversed_hole_to_next`, `where_the_time_goes` and `five_thousand_mapped_gauges`.

## Git

`git log --oneline c585d5d5..HEAD`

```
2ba7cfc8 Check the marked copy wording in removal controls
e00dd299 Document joined face lookup and silent results of picking an already joined face
2dc2aadb Measure 1,200 joined copy states and check marked and legacy deletion messages
23558bc1 Name a deleted repeat in the failure of a marked copy
e6652ee2 Find marked copies on their unique joined face without changing its pick name
```

`git status --short` produced no output.
