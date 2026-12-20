# Review CE of shellmesh1 (`c06b16f3`): the Codex reviewer's report

Handed back on 2026-12-19; saved here at once. Kept as it came.

---

Clean — I found no new lost work, wrong part or wrong number at `c06b16f3`, and on each route 167 of the 170 original failures built correctly while three were refused.

## Findings

I compared against archived `main` at `15877f2c`. Its `shell.rs` matched the branch with `e85ef069` removed. The comparison covers this head and these cases.

- **The refusal advice is misleading.** For `box_3K5000000T0.05`, make a 100 × 120 × 60 km Box, open +Y, −Y and +X, and shell inward 0.05 mm. Hand volume is 1,559,999,999,400,000 mm³. Main returned 719,999,999,399,999,900,000,000 mm³. Head refused with “Try a thinner wall.” Thicknesses 0.049, 0.025 and 0.01 also failed. At 0.06 the result was within the displayed step. The same advice exists on main and appeared there at 0.049. For this case say “Shell could not resolve this wall at this size. Try a thicker wall.” The other refusals were the same Box at 0.057 with two or three openings. Main returned wrong bodies for both.
- **Main also flattens shallow arcs.** In `review.rs`, extrude the 40 × 20 outline 10 mm with its upper edge bowed out 0.001 mm at midspan. Shell 2 mm with +Z, then both ends, then also +X open. Integrating the circular segment and its inward offset gives 3392.056427, 2240.003868 and 1920.001934 mm³. Both revisions returned faceted 3392, 2240 and 1920. This is a case where all display faces have normals despite the curved source. The command and final routes did not change.

## Replay and take-out

I replayed all 170 on both routes, covering 10 ordinary, 13 stretch and 147 large cases. Mechanisms 1–7 contributed 91, 3, 6, 44, 12, 7 and 7. All 170 failed on main’s triangle route. One Box was already correct on its ordinary route.

For each axis I subtracted one thickness per closed face. Volume is stock less cavity. Area sums outer plus inner rectangles at walls and outer less inner at openings. I measured each inner plane at triangle vertices, summed directed face areas and checked every edge for exactly one reversed mate. All returned head bodies were closed, with walls within the larger of 1e−9 mm and 16 floating-point steps of the longest side. Shown volume and area missed by at most half a step. See `main.matrix.tsv` and `head.matrix.tsv`.

Another 528 three-section Loft previews across six opening sets gave 462 correct and 66 refused on head. All 104 correct main results stayed correct. See both `*.stress.tsv` tables.

Reversing only the construction in a private head archive left the three finish tests green and failed the matrix on 131 rows, 104 on geometry. The panic in `takeout.out` includes these values.

```text
thread 'thin_walls_meet_at_their_offsets_with_several_faces_open' (300812438) panicked at crates/engine/tests/shell_openings.rs:152:5:
loft=true K47 T0.05 open [3, 2] volume 169640.0683341821 expected 169639.92, area 6785897.580149213 expected 6785897.58
loft=true K4000 T0.49 open [3, 2, 1] volume 368639999999999.94 expected 9784273900.8, area 32256000000 expected 39936109759.0396
```

## Side probes

Figures below are mm³ unless stated. `sides.tsv` gives hand, main and head values by case. `*.command` records command evaluation.

**(a) Curves.** Both revisions gave the same routes and figures to displayed precision. Cylinder and Revolve matched 848π and 720π with one and two caps open. The circular Loft gave 2662.412 instead of 848π ≈ 2664.071 on facets and refused two caps. None had a third flat opening, and both rejected the curved-side pick. Four rounded corners gave 6939.115, 5073.982 and 4193.982, one Fillet gave 7098.779, 5228.496 and 4188.496, and the planar spline import `flat.step` gave 18944, 18432 and 14336, all as calculated. The two-opening rounded command remained exact. I also tried arc rises of 1e−7, 1e−5 and 0.01 mm.

**(b) Thresholds.** I turned one side and separately tilted the last Loft section by 1e−13, 1e−12, 1e−11, 1e−9, 1e−6 and 1e−3 degrees. The skew prism followed the inset calculation from 2240 to 2240.006981 on both final routes. The Loft gave 5280 through 1e−9, then both refused nonparallel sections. Rotation by 17.357°, 26.10831° and 54.987654° gave 4848 on both against 4848.

**(c) Faces.** On 40 × 20 × 30 stock at 2 mm both gave plate 2400, opposite openings 5280, corner 4848 and a two-band Loft side plus top 6216, as calculated. Both rejected duplicate picks including across bands. All six open leaves zero material. Both refused with “The body could not be hollowed with 2 mm walls. Try a thinner wall.” No thickness can leave material there.

**(d) Thickness.** With ±X open, 9.999999 gave 23999.9992 and 1e−6 gave about 0.004 on both, as calculated. Both refused 10 and 10.000001 because no cavity fits. See the large Box finding above.

**(e) Prisms.** One end and both ends respectively gave L 7712/4640, U 4352/3440, through-hole 5080/3600 and narrow neck 4104/3080 on both. The neck retains two 16 × 16 cavities of depth 8 or 10 in 8200 stock.

**(f) Saved work.** Main saved 32 documents under `saved/` using Box and three-section Loft, +Y and +X open with or without +Z. All 104 evaluated rows matched. No lost pick, opening byte change or resave difference. The inner edge at (−18, −8, 0) carried Fillet and Chamfer. The floor at Y = −8 carried Hole, Sketch and Cut. I checked the three-body Pattern and two-body Mirror of the drilled part. Some representative points moved within Loft faces. Supporting planes, areas, sketch frames and results held. See `saved.tsv` for all 36 roots. For example 4848 − 4π gives 4835.433629 on the exact Box and the faceted Loft on both revisions gave 4835.449573 for that hole.

**(g) Display.** Plate, tube, corner, two-band side, rotated block, L, U, holed prism and both necks passed preview versus final volume, area and closure checks. Full-precision triangle sums agreed within 1e−7. Reintegrating GPU float coordinates gave up to 0.00112 mm³ difference on the turned head block and 0.00136 on main.

**(h) Cost.** By output triangle count the heaviest original replay on main was `flat_2K120T0.15`, 916 down to 78, also the head maximum. The two-opening spline preview went from 12,534 to 120.

**(i) Tracked parts.** The model’s tracked-file list matched across revisions at 1,345 paths. All 109 Shell documents opened. All 109 Shell rows built exactly. The 1,702 history rows matched including 129 existing reasons for failure or waiting. `main.scan` and `head.scan` are identical.

## Release runs

Offline, four build and four test threads, serial runs, seconds from `date`.

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Engine | 0 | 471 | 0 | 0 | 441 |
| Model volumes, named_files, sketch_file_roundtrip | 0 | 24 | 0 | 0 | 258 |
| Seven app guards | 0 | 40 | 0 | 0 | 102 |
| App and remote build | 0 | — | — | — | 1 |
| Volume gate | 0 | 39 | 0 | 0 | 199 |
| Full demo gate | 0 | 34 | 0 | 0 | 1667 |
| Take-out | 101 | 3 | 1 | 0 | 154 |
| Hidden path checks | 0 | 2 | 0 | 0 | 1 |

**Windows and limits.** I used one hidden window at a time and relaunched by path to avoid Open. PID 95592 showed Shell 1 at 4848 against 4848. PID 95665 showed Hole 1 at 4835.434 against 4835.433629. Both returned 0 after remote `quit` and were gone by `pgrep`. Frames and UI trees are in the review folder. The status bar showed the selection, so I read the volume from Properties. The gate managed its own demo windows.

No requested probe category was skipped. The initial extra bumped spline fixture timed out with two openings on both revisions. Its sides were not flat, so I used planar control points for the requested spline comparison. The first head probe build hit duplicate path identities for a platform dependency. Aligning the private manifest’s paths resolved it. No source edits or commits. `git status --short` was empty.
