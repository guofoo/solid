# Review CQ, the fourth read: `shelldrop1`'s go-on (`1d022eca`) on the trial `ready17` `e21806fb` against `ready14a` `eafff479`. The reviewer's report (Codex), 2026-12-22

Saved by the architect at 06:22, verbatim from its `read5/report.md` (review CQ in its own Codex session,
sandbox on, 04:59 to 06:16; its last message is the same text). The tables and probes it names are in
`review-cq-shelldrop1-fourth-read-evidence/` beside this note. The message it worked from is
`review-cq-shelldrop1-fourth-read-message.md`.

---

Not clean

**The trial accepts newly exact posts whose inner bevel exceeds the normal tolerance.** A person can make them with ordinary commands. The volume, area and wall distance are right. The normal of the stored surface differs from the parent normal by more than 1e−10 rad. Removing only `7cd8c452` restores the refusals. I found no lost work.

## 1. Replay

I compared ready14a `eafff479` with ready17 `e21806fb`. All ten regressions from read 3 are exact again with the earlier figures. Places below are X in millions of mm. Figures are mm³ and mm².

| XY sketch, Extrude 64 | X | Volume | Area |
|---|---|---:|---:|
| 128 × 96, top open, wall 4 | 35.2, 36, 50 | 152832 | 78208 |
| Same, wall 8 | 35.2, 36, 50, 100 | 284672 | 74752 |
| 96 × 128, Fillet 16 along X at Y = −64, Z = 64, +X open, wall 8 | 35, 36, 50 | 309278.583 | 80336.708 |

`repeat.tsv` and `reopened.tsv` include neighbours. All 119 results matched, with 48 exact, 43 triangles and 28 rejected sketches. The model limits sketch coordinates to ±1e8. I reopened `wide_wide_trial.solid.unchecked` at X = 36 million, wall 8. Both builds had a 3328 rim and an 8960 floor. Both STEP writers included the body and returned 11,594 bytes.

## 2. Plane count

I used exact fractions of the stored doubles for the plane and cross product, with square roots for the final norms. Across 12,960 evaluations the worst distance was 1.403917e−9 / 2.220470e−9 = **0.632261** of its bound. The worst normal error used **0.166164** of 11u. `precision.tsv` covers X, Y, Z and (X,X,−X), 1e5 to 1e9, aligned and oblique axes, with origins displaced along the plane by 0, X or 2X.

In `syn_after2_far.tsv` all 144 floors requested at 1.001–1.3e−6 excess were refused. Both trims contained the station. Five Z translations rounded inside tolerance there. Of the 139 measured outside, ready14a passed 86. The 0.97e−6 controls with tilt amplitude 0.48e−6 failed even at zero because the box diagonal raises the bound. With amplitude 0.02e−6 they passed through 2e7 on all axes and failed at 3e7. The slightly curved spline passed through 1e5 and failed at 1e7. A flat spline passed through 5e5 and failed at 1e6 (`controls_after.tsv`). These are hand-made inputs.

For reach 100 the direct plane check passed at 1.125e9 and failed at 1.126e9 with the origin on the face, and passed at 1.60e8 and failed at 1.61e8 with the origin opposite. For the plain wall-8 engine body the last sampled exact X was 134217664. Even 134217663 failed the triangle check. The verifier still cleared 1125800000, then at 1125899000 reported “the exact kernel could not verify a normal offset of 8 mm on every shell face (one is on its offset at its middle and not proven over the whole face)”. Both gave triangles at 284672 / 74752. Those large centres are engine-only probes (`special_after.log`).

## 3. Cone reference and the finding

Sketch a circle of radius 12 at (0,Y) on XY, Extrude 20, Chamfer 1.5 on the top rim, Shell 2 with the bottom open. The surviving inner chamfer leg is 1.5 − 2(2 − √2). Subtracting the chamfered cavity and adding both skins and the bottom ring gives 3314.982918 / 3462.309258. All four rows below were triangles before, exact on trial at 3314.983 / 3462.309. Parameters are fractions of the inner bevel's knot intervals.

| Y | Before raw volume | u, v | Angle to parent, rad |
|---:|---:|---|---:|
| 262144 | 3314.709075 | 17/64, 1/16 | 1.179096e−10 |
| 262160 | 3314.709071 | 17/64, 15/16 | 1.179107e−10 |
| 500000 | 3314.708868 | 53/64, 1/16 | 1.605365e−10 |
| 3500000 | 3942.613178 | 23/32, 15/16 | 4.536299e−10 |

I saved and reopened all four `bevel_*.solid.unchecked` documents on both trees. `reopen_after.log` shows each point and foot inside its trim, no candidate carrier and a passing bound. All eight nets match byte for byte in `more_before.log`, `more_after.log` and `more_out.log` when comparing the NET records. At Y = 500000 the cavity point is (4.58351813, 499991.13539347, 17.69209957). Its foot is (5.23305877, 499989.87917018, 19.10631313). I evaluated the two stored rational nets at 60 decimal digits and solved for the perpendicular foot. I independently used rational de Casteljau evaluation and compared squared cross products to 1e−20 times the squared normal lengths. The residual transverse to the parent normal was below 2e−33 mm (`witness.tsv`, `morewitness.tsv`). These witnesses avoid knots and do not depend on noisy floating-point derivatives.

There is one reference. The parent and candidate use the same projected origin, signed axis, radius and slope. The candidate gets the remaining budgets after subtracting the parent’s bounds. The gap is between the generator that `rev_bound_against_cone` proves and the rounded rational surface that `Surface::evaluate` uses in `vendor/csg_brep/src/surface/surface/p2.rs`. For example, projecting the recognised axis at Y = 500000 removes a 3.88e−11 tilt. The bound on the generator then passes. It does not cover the stored surface's normals.

In 124 post positions, exact / triangles / error changed from 21 / 102 / 1 to 28 / 95 / 1. The gains were X = 250000, Y = 200000, 225000, 262144, 262160, 500000 and X = Y = 130000. No loss. X = 131072 passed and 131073 failed on both. X = 140000 passed again. The first sampled Y failure moved from 200000 to 262130. Both refused X = Y = 120000. There is no monotone cutoff (`sweep_*.tsv`, `bracket_*.tsv`).

In `syn_after2_rev.tsv` both reversals and both stops failed, straight controls passed, and X/Y shifts of 1e−8 and 2.5e−7 at radii 12, 4 and 2.6 failed with centred controls passing. The half-turn tilts from 5.25e−11 to 9e−11 failed. The conservative rejection of 2e−11 remains. Moving or tilting the real parent alone failed 19/19, the unchanged pair passed. Of 80 deliberately bad recognitions, all 32 with radius error 0 or 1e−8 passed after correcting the axis of a right pair. The 48 at 0.8e−6, 1.6e−6 and 1e−3 failed the combined proof or the parent proof. These mutations require hand-made inputs.

## 4. Words

`prior_compare.tsv` has 434 pairs including all 109 tracked Shells, 94 bevel, fillet and plate cases and 33 neck cases. All 109 tracked results were exact and identical. The 434 outcomes matched at 298 exact, 84 triangles and 52 refusals including sketch limits. The 72 default, 72 coarse and 72 fine arcs each gave 63 exact. The 312 extra gave 288 exact. No route moved.

I compared the two versions of `verify` with only `2b5a1f4e` reversed on the trial. Across 856 calls from these builds no verdict changed. The new sentence appeared on the X = 1e7 post and eight chord-5 arcs. By signed bow in units of 1e−5 and opening count they were −3 (3), +5 (1,2), −5 (1,2,3), −7 (1,2). Thin-wall reports also picked different failing points in hash-set order. Between trees those were closed boxes with chamfer/wall 0.4/0.5, 1.2/2 and 1.5/2, and cylinder 0.8/1. The paired calls also varied on box 0.8/1 and cylinder 1.5/2. These are independent of the wording edit.

On 989 hand-made checks the isolated edit changed 301 messages and zero decisions. `verdicts.tsv`, `other_words.tsv`, the polygon in `gap_*.log` and the `*_words.tsv` build tables identify the rows.

I also offered a closed cavity with the top selected. Alone it said “the inward offset does not reach the selected shell opening”. With another floor right in the middle and raised 1.5e−6 at its corners, the new whole-face sentence took precedence. It is true and leaves the real opening problem unmentioned. The code sets `unproved` only inside an already unverified branch.

## 5. Guard and base turn

Two production calls pass ANGLE. The third subtracts a nonnegative bound. Rounding can return ANGLE but cannot increase it. The guard requires a positive budget at most ANGLE and rejects NaN. In my R12 closed post a 1.5e−10 X shift passed. At 3.3e−10 the measured angle was 2.37245335e−11 and the bound refused. T9 isolates the term.

## 6. The 54 rows

I wrote `hand` before reading the test figures. For the fillet the outer section loses (1 − π/4)16² from 128 × 64 and the inner loses (1 − π/4)8² from 112 × 48. Their perimeters lose (2 − π/2) times each radius. With A, B the areas and P, Q the perimeters, V = 96A − 88B = 309278.582807 and S = 2A + 96P + 88Q = 80336.707632. For the turned stock V = π(100×24 − 64×22) = 3116.459912 and S = π(200 + 480 + 352) = 3242.123619.

The largest plain-4 allowance is 0.00347414. Wall 4.0001 changes V by 3.551993 and area by −0.089600. A 0.0001 floor error across 120 × 88 changes V by 1.056. Leaving only 0.0001 instead of 4 changes it by 42238.944. None passes an exact row. The test cannot exclude local errors or check triangle figures.

Both trees gave 35 exact, 13 triangles and six refusals (`stocks.tsv`, counting the origin post twice). Plain4 at ±1e8 failed the triangle check. Both post directions used triangles at 1e6, 1e7 and 3.5e7 and refused at 5e7 and ±1e8. Turn used triangles at 1e7, 3.5e7, 5e7 and ±1e8. Only the X post at 1e7 changed words. These are genuine failures of checks or construction. “The shell walls do not close” does not establish that the requested shape is impossible. At X = 1e6 I measured 7.77538e−10 rad against the parent at (13/32,15/16), above the reported 6.9e−10 and well outside ANGLE. Turn at 1e7 had a 1.19735e−10 floor tilt difference (`angles.log`, `generator.tsv`).

`routes_after.tsv` and `routes_before.tsv` include negative and two-axis translations. All 134 unique outcomes agreed, 74 exact, 54 triangles, six refusals. At ±1e5 posts on X, Y and both were exact. At ±1e6 all were triangles near 3314.703 / 3459.449. The revolved cylinder was exact at both distances. A rectangular revolution at positive radius X and Y = ±X gives a ring, V = 216π(X + 5), S = 224π(X + 5). Both trees returned triangles within the stated doubt at 1e5 and 1e6.

## 7. Other findings

**Flat parent and spline, hand-made only.** A 40 × 40 × 10 box has a closed 36 × 36 × 6 cavity. Raise its biquadratic floor 0.999990e−6, rotate both about Y by −17.34531° times j and store the parent origin X along the negative tangent from its middle. I rebuilt the UV trims. In 720 checks the middle classified inside every time. Of 642 accepted, 34 exceeded tolerance against the stored plane. The first sampled was X = 140000, j = 12, over by 5.40e−13 mm. At 1e8, j = 40 the excess reached 4.9831e−9 and at 5e8, j = 24 it reached 2.4311e−8. The spline comparison uses the evaluated middle without charging the parent's evaluation. This also passed before. See `regap.tsv` and `gap_samples.tsv`. These distances measure the displacement of the stored plane origin.

**Covered opening, both trees, reachable by commands.** Use the post of section 3 at (X,0). At X = 1e7 raw volume is 3942.542645, an excess of 627.559727. The engine's corrected estimate is 3939.523008 ± 249.069529, still 624.540090 high. It writes about 4000 at step 1000. Raw area is 3959.438547, corrected 3960.779059 ± 665.037861 with no readable area. The trial adds that the middle is on the offset but the face is unproved. A vertical ray at (X + 0.137, −0.133) hits Z = 0, 2, 18, 20 instead of 18, 20. The extra disc accounts for about 200π mm³.

Both trees crossed the volume doubt between X = 3582578.5 (3314.685652 raw, 3310.754153 ± 247.597782) and 3582579 (3942.613297 raw, 3939.481360 ± 248.962918). This is a measured bracket. It stayed outside at the tested places through 17 million and was inside again at 20 million. Both coordinates at 3.5 million already failed. On Y alone at 3.5 million the trial restored the opening but has the angle finding above. See `bracket_*_rays.tsv`. A related shared case is the section 1 fillet at (0,−5e7), with 352268.061 ± 16622.817 against 309278.583. The small covered fillet from read 3 also remains. Five exact fillet volumes exceeded the engine’s internal doubt but rounded correctly at 0.001, with maximum error 0.00028527.

**Place-dependent terms.** No loss against ready14a in 59 extra comparisons covering revolved frusta, posts, fillets, turned cylinders, plain boxes and shallow arcs. Of 24 failed checks retried without one term at a time, none passed by omitting the 16u or 128u term. Nine passed without 256u `q_round` (`charges.tsv`). Three became exact on both trees with that term removed. Sketch 40 × 20 with a three-point arc bowed out 0.001 at X = 1e7 or 2e7, or 0.01 at 2e7, Extrude 10, Shell 2 open on top. Raw 3392 became 3392.056428, 3392.056417 and 3392.564312 respectively. The term does decide real rows, on both trees. The other six then failed the triangle check.

## 8. Take-outs and runs

Each change was removed alone and restored. All five failed on content and passed restored.

- T5, `shell_far.rs:242` — `35 of 54 far rows wrong:`
- T6, same line — `3 of 54 far rows wrong:` including Chamfer2V at 1e5.
- T7, `shell_check.rs:4257` in the shortened file — `raised_corners: the inward offset does not reach the selected shell opening`
- T8, line 4315 — `an angle budget of 1.0000000010000001e-10 must be refused`
- T9, line 4333 — `X shift 3.3e-10: the bound with base_turn must refuse (measured 2.372453353161677e-11), verify passed`

Starts from `date` on 22 December 2026 PST. Review began 04:59:52. Serial release offline, four build jobs and test threads, 120 CPU seconds per engine build. Counts are test functions passed/failed/ignored. Commands and full logs are beside `runs.tsv`.

```text
Run                Start    Exit P/F/I    s
replay_after       05:00:14 101  4/2/0   64
repeat_after       05:01:50   0  6/0/0   43
repeat_before      05:02:34   0  6/0/0   75
precision          05:03:53   0  1/0/0   10
routes_after       05:04:03   0  1/0/0  238
routes_before      05:08:01   0  1/0/0  322
syn_after          05:14:56 101  0/0/0    2
syn_after2         05:15:15 101  17/1/0  133
syn_before         05:17:29 101  16/1/0  106
syn_words          05:19:16   0  19/0/0  106
angles             05:21:03   0  1/0/0   36
sweep_after        05:21:40   0  1/0/0  366
sweep_before       05:27:46   0  1/0/0  360
gap_after          05:33:46   0  4/0/0   10
gap_before         05:33:56   0  4/0/0    9
gap_words          05:34:05   0  4/0/0   10
generators         05:34:15   0  1/0/0   50
special_after      05:35:06   0  1/0/0   65
special_before     05:36:12   0  1/0/0   47
nets               05:37:00   0  1/0/0   63
regap              05:38:05   0  1/0/0    6
prior_after        05:38:12   0  11/0/0  684
default_after      05:49:37   0  1/0/0    9
extra_after        05:49:46   0  1/0/0   20
chord0.2_after     05:50:06   0  1/0/0   10
chord0.01_after    05:50:16   0  1/0/0   10
refine_after       05:50:27 101  0/1/0   19
special_charges    05:50:46   0  1/0/0   52
spot_in            05:51:39   0  1/0/0   27
spot_out           05:52:07   0  1/0/0   12
spot_before        05:52:20   0  1/0/0   10
bracket_after      05:52:31   0  1/0/0  125
bracket_before     05:54:59   0  1/0/0  117
out5               05:56:57 101  0/1/0   48
in5                05:57:46   0  1/0/0   50
out6               05:58:36 101  0/1/0   55
in6                05:59:31   0  1/0/0   53
out7               06:00:25 101  0/1/0    3
in7                06:00:28   0  1/0/0    3
out8               06:00:32 101  0/1/0    2
in8                06:00:35   0  1/0/0    2
out9               06:00:38 101  0/1/0    3
in9                06:00:41   0  1/0/0    2
facade             06:00:43   0  20/0/0   12
prior_before       06:00:55   0  11/0/0  621
default_before     06:11:17   0  1/0/0    5
extra_before       06:11:22   0  1/0/0   17
chord0.2_before    06:11:40   0  1/0/0    9
chord0.01_before   06:11:50   0  1/0/0   10
q0_after           06:12:01   0  1/0/0    5
q0_before          06:12:07   0  1/0/0    6
more_after         06:12:26   0  1/0/0   12
more_before        06:12:38   0  1/0/0   14
more_out           06:12:58   0  1/0/0   17
reopen_after       06:13:57   0  1/0/0    6
reopen_before      06:14:04   0  1/0/0   14
```

The first replay unwrapped a rejected sketch. The first synthetic harness referenced an old helper. Both were corrected. The first open-cavity gap fixture returned kernel status 1001 on cloned bodies in syn_after2 and syn_before. I replaced it with the rotated closed cavity and reran the gap separately. The first charge retries on clones also returned 1001. The reported retries used the original bodies. The first refinement stopped at the Y = 4 million refusal. Both bracket runs recorded that refusal and continued.

I did not run the app, windows, demos, whole crates, export-test changes or node runs. No window was needed. I did not replay old timing loops, forced previews or intermediate take-outs from earlier rounds. Thresholds are sampled, without an exhaustive search of all coordinates or angles.

Both `git status --short` outputs were empty. No commit, push or publication. All my runs ended. Review ended 06:16:53 PST.

