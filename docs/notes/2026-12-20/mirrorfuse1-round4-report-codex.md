**A copy can cover the original while its face name still resolves.** On both `main` and `6b342a9a`, a centred Hole on a 10 mm cube tilted 30° moved silently from (4.5, 0, 7.794229) to (3.169873, 0, 8.562178) when Linear spacing fell from 25 to 8 mm. Moving a Mirror from x = 15 to 7 gave (3.334936, 0, 8.466878). Both now refuse the Hole and retain the stock. Across 1,760 states, **zero silent moves and zero lost hand placements** remain in the measured class.

Started Sun Dec 20 07:44:52 PST 2026. Finished Sun Dec 20 10:06:57 PST 2026.

## Placement

[r4/cells-before.tsv](r4/cells-before.tsv) and [r4/cells-after.tsv](r4/cells-after.tsv) cover 352 placements at creation, edit, Undo, Redo and reopen. The comparison uses the model and engine of `main` at `5caca27e`, identical there to the private `cb91d740` build. The last column counts losses separately.

| Build | At hand | Same failure as main | Other failure | Silent elsewhere | Lost from main |
|---|---:|---:|---:|---:|---:|
| main | 758 | 873 | 0 | 129 | 0 |
| 6b342a9a | 1,388 | 210 | 3 | 159 | 12 |
| 71c540f5 | 1,544 | 210 | 6 | 0 | 0 |

Of 159 silent states, 153 now build at hand. Six refuse the two crossings above on edit, Redo and reopen. Main had no sentence there. The standard failure is “Hole 1: the end of Extrude 1 is gone. The saved pick needs a replacement.” A 10 mm cube repeated at 6 mm along Z fully buried the first top, giving nine matching refusals. Coincident mirrored cubes retained the entire top and the Hole at (0, 0, 9).

I measured the changed material’s centroid to 0.0001 mm. Two at-hand entries per build use the drill axis instead. In `3a_stock_embeds_cyl_orig_fe5` at creation and Undo, the approximate body gives z = 9.449723 while the guide gives 9. After joining, the repaired body is exact at 9. Twelve of main’s silent entries are hand-written offsets at creation and Undo graded against copy axes. Main used maker axes.

CS’s nine silent placements plus one refused drill give ten affected placements in eight named recipes. The first four were right on main, each lost on edit, Redo and reopen, all recovered. Coordinates are in mm.

| Recipe | 6b342a9a → repaired and hand |
|---|---|
| `3a_cyl_embed_h12_orig` | z 5.5 → 9.5 |
| `3a_stock_embeds_cyl_orig` | drill centre misses → z 7 |
| `3a_stock_embeds_cyl_orig_fe5` | z 5.340331 → 9 |
| `3a_cut_after_pattern_cyl_orig` | z 3.424845 → 6 |
| `3a_stock_wall_trims_boss_top` | Centre and Offset x −20, −19 → −18, −17 at y −5, z 19 |
| `3a_cut_after_pattern_boss` | y −15 → −17 at x −10, −9 and z 19 |
| `3a_mirror_cut2mm_c2` | z 16 → 14 |
| `3a_mirror_cut_after_cyl_c2` | z 16.575155 → 14 |

## How the extent is measured

Centre and Offset intersect the joined planar boundary with the carried seed outline or rectangular side. Line and circle trims split at contacts and extrema. Each open interval has constant membership. The bounds come from the surviving intervals, so the whole seed contributes only where exposed. Kernel trims survive below display triangle size. Coincident coordinates snap within 1e−9 mm and reconstructed arc radii must agree within 1e−8 mm. A 0.01 mm strip moved the centre 0.005 mm.

Radial Hole intersects the connected cylinder’s axial range with the carried seed slab after orienting both ends. The range uses boundary endpoints, ellipse extrema and positive-weight Bézier control hulls bounded to 1e−10 mm. Unresolved subdivision at depth 54 fails. Neither measure relies on display triangles.

The engine checks active sibling placements, including explicit originals, with oriented enclosing boxes and separating axes. Coplanar caps and coaxial cylinders can share a surface. Possible interference from above or across the wall, unsupported joined trims and expansion beyond 4,096 instances are declined conservatively. Anchors, sketch and Plane frames, edge distances and Up to Face keep their prior paths. Unmarked drift remains open as `barejoin1`.

## Kept and tested

The round 3 reader subset stayed at 691 right, 201 matching failures and zero silent. CS’s eleven cases and hollow case passed, all twenty failing readers matched main verbatim, and the turned and repeated-join tables matched CS. Law F matched 32/32. All 240 review documents and 25 tracked inputs matched earlier builds and main’s writer. Both writers normalize the two clevis files.

[Counts by state](r4/breakdown.tsv) matched round 3 with no body, sentence or saved-byte differences. In right / true failure / wrong / untrue failure order the 34,760 historical main snapshots gave 14,565 / 9,520 / 7,879 / 2,796 and the 34,760 branch snapshots gave 18,030 / 9,520 / 5,974 / 1,236. These older tables include unresolved unmarked picks. The repository search for changed volumes rounded to one through six decimals found 18 hits, all in notes.

The new `copy_frames/trimmed.rs` tests exercise the six radial placements, both boss pairs, a narrow strip and both crossings. The first narrow cutter produced approximate stock before placement. The initial filter failed 1 of 8 in 19 s and the isolated check failed in 3 s, both exit 101. Extending the cutter beyond the rim preserved the strip and gave exact stock. The filter then passed 8/8 in 15 s.

## Take-outs

Each [private take-out](r4/take.sh) exited 101 with zero passed or ignored and one failure, except the flat take-out with two. Panic excerpts follow.

| Removed | Seconds | Panic |
|---|---:|---|
| Flat clipping | 10 | `copy_frames.rs:31:5 material at [-20.000000000907875, -4.999999997298375, 19.000000000041688], expected [-18.0, -5.0, 19.0]` |
| Axial clipping | 11 | `copy_frames.rs:31:5 material at [1.1728789840731199e-7, 1.135074437547039e-8, 5.500000064172869], expected [0.0, 0.0, 9.5]` |
| Crossing check | 8 | `trimmed.rs:226:9 left: None` instead of the missing-face sentence |
| Radial limits | 9 | `copy_frames.rs:31:5 material at [9.266672100510728e-8, 8.601110168218353e-9, 5.0000000374241065], expected [0.0, 0.0, 15.0]` |
| Flat centre | 7 | `copy_frames.rs:31:5 material at [-9.999999998910896, -14.999999990452253, 18.999999996806224], expected [0.0, -15.0, 19.0]` and `copy_frames.rs:12:9 row 10 failed: Some("The hole entry is outside its named face.")` |
| Edge refusal | 7 | `extents.rs:240:5 left: Some("Hole 1: Extrude 2, copy 3 of Linear Pattern 1 edge (Line 2 / end) is gone. Pick two edges again.")` |
| Joined lookup | 8 | `joined.rs:79:9 Sketch at [-10.0, -15.0, 20.0]: [Some("Sketch 3: the end of Extrude 2, the copy of Mirror 1 is gone. Pick a flat face.")]` |
| Removed label | 8 | `joined.rs:306:13 left: Some("Sketch 3: the end of Extrude 2 is gone. Pick a flat face.")` |
| SketchHoles descent | 14 | `frames.rs:338:5 assertion left == right failed: SketchHoles lost the stock's repeat path`, [] versus [2] |

Restored engine and model filters exited 0 with 1 and 11 passed in 6 and 65 s, zero failed or ignored.

## Removal labels

Only `app/src/patterns/tests/copy_sequences.rs` changed under app. Marked supports retain “, a copy of <name at removal> (removed)”. This moved 6/30 mirrored headings and 4,428/88,002 prefixes across 687/27,771 distinct files. Zero unmarked expectations moved.

The 687 differences were in “shown at Save”. The stored description remained “the top of Box 1, copy 3 of Linear Pattern 1”. All 687 round-tripped byte for byte. Main refused all 687 with “This document was saved by a newer version of Solid (file version 46; this version of Solid reads up to version 45). Update Solid to open it.”

## Final runs

Release, offline, four threads, serial. The app test binary ran twice, once per filter, with no retry. [Logs](r4/final/)

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Engine | 0 | 504 | 0 | 0 | 542 |
| copy_frames, removealone1, copykept | 0 | 41 | 0 | 0 | 101 |
| Volumes | 0 | 39 | 0 | 0 | 142 |
| Full model | 0 | 972 | 0 | 4 | 5,018 |
| App copy_sequences | 0 | 5 | 0 | 0 | 811 |
| Seven guards | 0 | 49 | 0 | 0 | 49 |

No windows, demos, process listing, full app, remaining patterns, node trial or four ignored model measurements. Resized pillow blocks passed, so no isolated rerun. I used applicable reader and trim lists, not every Cartesian combination. I added supplemental controls against a pristine private starting head after the initial sweep. CS’s approximate draft and missed pocket pick yielded no placement. I did not rerun unrelated CS priority and damaged-mark sweeps separately.

`git log --oneline 6b342a9a..HEAD`

```
71c540f5 Describe unmarked Hole drift and when a crossing copy prevents placement
a59ce7d6 Expect the removed repeat label on marked Sketch supports in the sequence tables
96b55be4 Check buried cylinders, trimmed caps and crossing repeats through document builds
56271282 Measure the surviving part of each repeated Hole support and decline crossing copies
```

`git status --short` was empty. Nothing merged or pushed.
