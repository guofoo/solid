# Review CU, third read of chamfersize1 round 7: the reviewer's report (Opus), 2026-12-20

The hand-back as it came (its only copy), saved by the architect on receipt.

---

Not clean

Review CU, third read of chamfersize1 round 7. Trial: reviewS at 3a1a7b70. Main: reviewSm at c7249b4b. Started 14:17:52, ended 14:47:27 PST. I committed nothing, and both trees are clean.

## Findings, most serious first

### 1. Near the size that fits, a Chamfer main builds exact fails or cuts fewer edges on the branch (wrong part, wrong number)

This is the class of my second read, now at Size 1.95 to 1.99. Both ends of the range were also checked in hidden windows.

**Stock:** the reviewer's Loft with the 2 mm Fillet on its bottom +Z edge (also the Lean Loft). The picks are the exact stock's edge middles, or the side point (11.5, 20, 5.75).

**On main:** every pick at 1.95, 1.97 and 1.99 builds exact on all 3 edges. Loft 1.95 is 10812.287349; 1.99 is 10808.870403. Main's window says "volume 10812.29 mm3" and "runs on ... 3 edges, 48.054 mm in all".

**On the trial, Loft at the origin, S = 1.95, 1.97, 1.99:**
- The arc middle, and all three middles: FAILED "The edge is no longer at the stored point. Pick it again."
- The bottom middle alone: "about", cutting only the bottom edge. The other two edges keep every sampled point (kept=[(7,7),(510,510),(0,7)]).
  - Its figure is 10883.943 ± 22.787, so the window reads "about 10900 mm3".
  - The run cut at Size is 10806.086 by my hand. That is outside the figure.
- The side middle, or the side point: "about" 10819.108 ± 87.688, read in the window as "about 11000 mm3".
  - The bottom edge is uncut, and 130 of 510 points of the arc are kept.
  - The Right-view picture `win/t-fitside195-Right.png` shows the bottom edge sharp.
- Where the break falls: S = 1.90 to 1.94 is fine (all edges cut; 1.9 shows 10810.554 against my hand 10810.562). It breaks at 1.95.

**Elsewhere:**
- Turned and away at k = 2.3: fine at 1.95, but the same break at 1.99.
- Lean at 1.95 and 1.99: the same three faults (fails / bottom only / bottom uncut).

**In the window:** main saved `fit-arc-middle-1.95.solid`, and the trial opens it as "Chamfer 1 failed. The edge is no longer at the stored point. Pick it again."

**Cause, from reading the code:** when the triangles cannot cut on the exact stock, `exact_stock_preview` falls back to the plain triangle route (`build_preview`). That route is the one my second read broke. Its own comment says "a Size that does not fit there ... as main builds it", but main builds these exact.

This breaks the rule of N-630/N-639: never failing, never fewer edges, never a pick told its edge is gone. It also falsifies the changelog sentences "every edge the build before this version cut is cut" and "the whole run ... is cut at Size ... wherever it was picked".

### 2. Minor, no wrong number

- **Mirror or Pattern after the Chamfer:** the shown figure's centre is low by about 42.
  - Seen: 21701.319 ± 91.249, against a truth of 2 × 10871.6745 = 21743.349. The raw mesh volume is 21741.58.
  - The kernel normals are not carried through the copy. The truth is still inside the figure.
- **Chamfer Properties on the trial reads** "How far Chamfer 1 runs on round the edges tangent to it is not known on an approximate body".
  - The build does run round the edges. Main said "3 edges, 48.054 mm in all".
  - It is main's text for approximate bodies, not false, but a SolidWorks user loses the run.
- **The changed engine test is weaker at R = 2, S = 2.** It now accepts any failure sentence except two.

## What held

**Replay of my own finding:** the Loft and Fillet with S = 1, at the origin and at my own place (−4000, 3000, 750), turned (−40, 10, 70), k = 2.3. Picks were the arc, all three, the bottom, the side (edge middles), and the corner/arc/bottom points and all three points.
- On the trial every row is "about" with the varying-angle sentence and every edge cut, by two checks:
  - the table's surface check;
  - my own ray-parity check at 0.3 Size inside the bisector: 0 uncut of 20 per piece.
- Origin: shown 10871.666050 ± 24.600954.
- My independent hand (section sweep, real Fillet trace) gives 10871.6745 (removal 23.72178; at 1.8, 76.21938). The engineer's figure is 23.720488.
- Main is exact at 10873.374203 for every pick.

**Windows on the trial, main-saved parts:**
- The arc, all three, bottom, side and my r2 arc part each read "about 10900 mm3" with the reason. The together part reads "about 10100 mm3".
- On the arc part:
  - Size edited (to 1.51), Undo and Redo give the bodies back ("about 11000" then "about 10900").
  - After Undo, Save writes bytes identical to main's file (cmp).
  - The Right-view picture shows the run cut round the arc and along the bottom.

**Take-outs:** all three are red on content, and the tree is green again after restoring (6 passed).

**Step to the side:** no failure and no fewer edges at S ≤ 1.94 (see the table).

**The seven Rev270 rows at 1.8:**
- Every edge is cut.
- The shown removal is 40.573. My rough hand is about 41.1 ± 1. The truth is inside 6645.077 ± 53.818.
- Main fails ("could not be closed"). At 1.0 main shows 7215.2 ± 578.6 for a 6685.65 stock.

**Three of the 194 "other figure" rows match my hand to every digit written:**

| Row | My law C | Trial | My law S | Main |
|---|---|---|---|---|
| Loft bottomX 3.5 | 10857.186812 | 10857.186812 | 10871.874181 | 10871.874181 |
| Taper topZ 1 | 3913.969041 | 3913.969041 | 3914.723841 | 3914.723841 |
| Loft lateral 1 | 10886.2897500 (my first read) | 10886.289750 | | |

**The allowance:** on every row at S ≤ 1.94, the truth is inside the shown figure. Nothing written is false except the 1.95 to 1.99 rows above.

**The changed test** (`fillet_tangent_chain_chamfer_under_at_and_over_radius_through_engine`):
- The branch gives main's answer row for row (15 rows, identical words and volumes).
- A wrong body is caught where there is a body: exact rows are held to 1e-6.
- The over-R rows check "does not fit". R = 2, S = 2 only excludes two reasons, and since e8f9239a it also accepts any failure.

**Saved parts:** 25 parts, 23 Chamfer items (the 5 review-bq parts and 20 sampled).
- 20 are identical on both trees.
- The 3 that differ are the expected changes: chamfer-large 10891.781651 and chamfer-side 10886.289750 (both law C, matching my first read), and together "about".

## Take-outs (chamfer_runs on the trial)

1. **`exact_stock` → `if true { return Ok(None); }`.** 14:33:03–14:33:11, exit 101, 3 passed 3 failed.
   - Panics: "chamfer_runs.rs:379:5: 96 bad rows", "102 bad rows", "418:5: 15 bad rows".
   - Example: "Lean.Bottom picks=arc size=1 origin: failed (The edge is no longer at the stored point...) where main builds".
2. **`with_kernel_normals` → `if true { return; }`.** 14:33:21–14:33:32, exit 101, 2 passed 4 failed.
   - Bad rows: 36, 48, 24 and 10.
   - Example: "Loft.Bottom picks=lateral size=1 origin: removes 65.743918 where the run cut at Size removes 23.720488".
3. **`build_preview` → `if false && …`.** 14:33:39–14:33:51, exit 101, 5 passed 1 failed.
   - Panic: "418:5: 6 bad rows" (the after=Hole rows; shown 10044.408 against a truth of 10086.281).

## Step to the side (main / trial)

| Rows | Main | Trial |
|---|---|---|
| Replay, S = 1 and 1.8, two places (20) | exact | about, all cut, truth inside |
| Two runs at once (4) | exact | about, all six edges cut. Removal 47.517 against my 2 × 23.722 |
| Shell then Chamfer (4) | exact | about, all cut. Removal 23.809 |
| Chamfer then Mirror / Pattern (2) | exact | about, both copies cut. Centre −42, truth inside |
| Sweep of a trapezoid, Fillet on the cap edge, run on the slanted wall (5) | exact (law S: removal 33.46 / 107.45) | about, all cut. Removal 24.019 / 77.084 against my hand 24.023 / 77.165 |
| Revolve 180, Fillet on the end face's top edge, run on the cone (5) | exact (15.716) | about, all cut. Removal 18.930 against my rough hand ~18.9 |
| Sizes 1.85 to 1.94, Loft / Lean / k = 2.3 (50) | exact | about, all cut |
| Sizes 1.95 to 1.99, Loft origin (15) | exact | **6 failed, 9 on fewer edges** |
| Sizes 1.95 to 1.99, Lean (10) | exact | **4 failed, 6 on fewer edges** |
| Sizes 1.95 to 1.99, k = 2.3 (10) | exact | 1.95: 5 fine. 1.99: **2 failed, 3 on fewer edges** |
| Sizes ≥ 2.0 (both trees fail the same) and Taper 1.85 to 1.99 (main "about" or failing) | outside the class | outside the class |

## Changelog sentences

| Sentence | Verdict |
|---|---|
| 10873.374 | True (main 10873.374203) |
| "about 10900 mm3" | True (window) |
| 10871.676 | True to 0.002 (mine 10871.6745, using the real trace on the arc) |
| 10126.35 | True (main's window) |
| "about 10100 mm3" | True (trial's window) |
| 10124.649 | True to 0.002 (mine 10148.36906 − 23.72178 = 10124.647) |
| "every edge the build before this version cut is cut" (passage) | False at 1.95 to 1.99 |
| Still open bullet: "the whole run round a Fillet's arc is cut at Size ..., wherever it was picked" | False at 1.95 to 1.99 |
| Still open bullet: "Where the chamfer does not fit ... the build is the triangle route's alone, as on main" | False there (main builds them exact) |
| Removed known problem (Size / tan(a/2)) | Rightly removed (the three exact rows above) |

## Runs (all on the trial unless named)

- Builds: main 14:17:5x (exit 0); trial to 14:2x (exit 0).
- Probes:

| Probe | Tree | Time | Exit | Passed |
|---|---|---|---|---|
| r3 | main | 14:27:22–32 | 0 | 2 |
| r3 | trial | 14:27:42–51 | 0 | 2 |
| r3b | main | 14:29:40–43 | 0 | 2 |
| r3b | trial | 14:29:43–44 | 0 | 2 |
| r3c | main | 14:30:17–27 | 0 | 1 |
| r3c | trial | 14:30:27–31 | 0 | 1 |
| r3d | main | 14:45:57–46:08 | 0 | 1 |
| r3d | trial | 14:46:21–42 | 0 | 1 |
| parts | main | 14:46:08–21 | 0 | 1 |
| parts | trial | 14:46:42–54 | 0 | 1 |

- Allowed runs:

| Run | Time | Exit | Passed | Failed | Ignored | Seconds | Count read |
|---|---|---|---|---|---|---|---|
| model chamfer_runs | 14:33:57–34:07 | 0 | 6 | 0 | 0 | 6.27 | — |
| engine chamfer_size | 14:34:15–21 | 0 | 12 | 0 | 0 | 3.70 | — |
| engine chamferabout1 | 14:34:21–28 | 0 | 5 | 0 | 0 | 5.53 | — |
| facade chamfer_size | 14:34:28–39 | 0 | 13 | 0 | 0 | 9.68 | — |
| app `mass_properties::` | 14:34:51–14:45:00 | 0 | 40 | 0 | 0 | 586.44 | 1 |
| app seven guards | 14:45:09–48 | 0 | 49 | 0 | 0 | 38.31 | 1 |

## Windows opened and ended

13 windows, all hidden, each on a scratch copy, each ended by quit with exit 0 and checked gone:
- trial: t-arc (14:31:29–14:32:13, with Undo, Redo and Save), t-all3, t-bottom, t-side, t-r2arc, t-fit195, t-fitside195, t-together;
- main: m-fit195, m-together.

## Probes not run

- Picks made by clicking edges in a window: I opened saved parts and edited Size instead.
- Undo and Redo on the failing 1.95 part.
- A hand figure for the Revolve and Rev270 runs beyond a rough estimate (the cone and torus are curved across the bevel).
- A hand by horizontal slices of the whole run: mine is a section sweep with the real Fillet trace.
- The root cause of the triangle cut failing on the exact stock at 1.95 (its error is not reachable from a test).
- Taper and BoxLoft at near-fit sizes beyond 1.85 to 1.99.
- A Pattern or Mirror in a window.

## git status --short

- reviewS (3a1a7b70): empty.
- reviewSm (c7249b4b): empty.

## Files

Everything is under `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cu/r3/`:
- probes: `review_cu_r3*.rs`
- my hand figures: `runhand.py`, `sweephand.py`, `const_rows.py`, `slices_fh.py`
- logs: `r3c-reviewS.log` (the near-fit rows), `to1.log` to `to3.log`, `runs-*.log`
- windows: `win/*.log`, `win/*.png`, and the parts in `win/parts/`
