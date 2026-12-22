# Review CQ, the third read (`shelldrop1`'s law V round 3 on the trial `2b67b30c` against `ready8b` `87a241f3`): the reviewer's report (Codex), 2026-12-20

Saved by the architect at the hand-back (17:55 to 18:14; the task ended 18:15), verbatim. Its
tables and the two saved parts are in `review-cq-shelldrop1-evidence3/` beside this note.

---

Not clean

**Ten app-reachable Shells lost their exact result.** Seven plain and three filleted extrusions now return triangles. I reopened one saved document on both builds. The engine wrote 11,594 STEP bytes before and omitted the only body on the trial. The opening was present despite the trial saying it was missing. All five hand-made faults targeted by round 3 were closed in my probes.

Review CQ, third read, 20 December 2026 PST. Before was `ready8b` at `87a241f3`, trial `2b67b30c`. Evidence is in `read3/`. Distances are mm, angles radians, volumes mm³ and areas mm². I used `MeshEngine::build_within` with 120 CPU seconds for engine builds.

## 1. My three reproducers

- **Tilted floor** (`wedge.tsv`). Open a 40,000 × 40,000 × 10 block at +Z, wall 2. Raise the floor centre by 0.62e-6 and vary its ends by ±0.70e-6. With a 4e-8 underside bow I measured 2.000001257663006 inside both trims against the limit 2.000001. Accepted before, refused now. I repeated about the perpendicular edge, with and without the bow, translated on all three axes by 0, 1e5 and 1e7. Of 12 wrong floors, 10 passed before and none now. Both bowed cases at 1e7 already failed. Four of six untilted controls passed on each tree, with the two at 1e7 refused.
- **Shifted axis** (`rev.tsv`, `minimum.tsv`). Closed cylinder R12, height 20, top chamfer 1.5, wall 2, cutter chamfer 1.5 − 2(2 − √2). X shift 2.5e-7 gave 1.79728e-8 against 1e-10, accepted before and refused now. At stock radii 12, 4 and 2.6 and shifts 1e-8 and 2.5e-7, all six X shifts passed before, no Y shifts did, and none passed now. All six zero controls passed. I also measured both ends and three intermediate sections down to stock R2.34, cutter tip R0.011572875. Shift 1e-8 gave 6.11004e-7 there in both directions. Only X passed before, neither now.
- **Reversal** (`rev.tsv`). A degree-four generator with breaks at 0.317 and 0.347 ran through fractions 0, 0.42, 0.30, 1 of the line. Both parent and candidate variants passed before and failed now. Repeating the first control at the middle span to stop and resume failed on both trees. Straight controls passed on both.

## 2. Independent cases for A and B

**A** (`flat.tsv`). On an 800 × 800 × 10 block I replaced the inner floor by a quadratic in one direction, linear in the other. Both read as Plane. Excess over wall 2 at midpoint and 1% from the end was 0.9982e-6 and 1.001850e-6 in one, 0.9986e-6 and 1.002826e-6 in the other. Both passed before and failed now. The 0.970e-6 edge control passed both, the 1.015e-6 control failed both.

**B** (`rev.tsv`, `tip` rows). I turned the axis while holding the generator fixed and used 0.52 turn of the face domain. At 6e-11 tilt the midpoint gave 7.78825e-11, but near half a turn I measured 1.19979e-10. Tilts 5.25, 6 and 7 times 1e-11 all passed before and failed now. The trial also refused a safe 2e-11 tilt. Zero passed both, 8 and 9 times 1e-11 failed both.

Sections 1 and 2 need hand-made input to `verify`. I found no Shell command that substitutes these faces, shifts its cutter independently or rewrites its generator.

## 3. Take-outs and restorations

Each change alone, restored before the next. Each named test failed then passed. First panic messages from `shell_check.rs` follow.

**Use d_mid alone** — `law_v_plane_against_plane_holds_over_the_whole_face`, line 3985

```text
plane against plane, wrong answers (a control refused or a case passed): ["review_cq2_tilted_floor_spline_underside (gap 2.000001257663006): None", "tilted_the_other_way (gap 2.000001257663007): None", "tilted_far_from_the_origin (gap 2.0000012576638255): None", "strictly_planar_tilted_floor (gap 2.0000012500630064): None"]
```

**Remove both flat tests** — `law_v_spline_read_as_planar_is_held_over_its_patches`, line 4013

```text
assertion `left == right` failed: spline_floor_off_at_its_edges (2 + 1.0045e-6 mm at its edges, 2 + 9.996000000000001e-7 in its middle): None
```

**Replace all three turns by ang_axis** — `law_v_cone_axis_shift_is_in_the_angle_bound`, line 4137

```text
cone axis shift, wrong answers (a control refused or a case passed): ["review_cq2_shift_x_2_5e-7 (angle 1.7972807824630775e-8): None", "shift_x_1e-8 (angle 7.189127181665995e-10): None", "least_radius_shift_x_1e-8 (angle 3.851794393776859e-9): None"]
```

**Remove the span sense check** — `law_v_cone_generator_runs_one_way_on_every_span`, line 4251

```text
generator's sense, wrong answers (a control refused or a case passed): ["candidate review_cq2_runs_back_across_a_break (normals' dot -1): None", "parent review_cq2_runs_back_across_a_break (normals' dot -1): None"]
```

Removing only `base_turn` left the committed axis test green. I isolated the term with the cutter in the R12 stock shifted 3.3e-10 in X. The combined bound refuses it. With `base_turn` out, `verify` accepted and my `review_cq3_isolate.rs:80` assertion failed. Restored, it passed.

```text
X shift 3.3e-10, combined base and bearing allowance must refuse, got Some((8.941471920068188e-10, 6.82971224956107e-11)), measured 2.3724528995330285e-11
```

This distinguishes the two bounds. The measured normal is within tolerance. I found no wrong offset admitted by removing that term alone.

## 4. Further probes

### Regression in real parts

Use XY Rectangle, set **Centre u** to X and **Centre v** to 0, then Extrude 64. Use the sketch coordinate itself. Moving a finished body keeps local coordinates. These are all ten exact-to-triangle rows, grouped by recipe (`changes.tsv`, `wide.tsv`, `caps.tsv`). No row moved the other way.

| Rectangle and finish | X in millions | Before shown V / A | Trial raw V / A | Trial shown V / A |
|---|---|---|---|---|
| 128 × 96, Shell +Z 4 | 35.2, 36, 50 | 152832 / 78208 | 152832 / 78208 | 152832 / 78208 |
| 128 × 96, Shell +Z 8 | 35.2, 36, 50, 100 | 284672 / 74752 | 284672 / 74752 | 284672 / 74752 |
| 96 × 128, fillet 16 along X at Y = −64, Z = 64, Shell +X 8 | 35, 36, 50 | 309278.583 / 80336.708 | 309269.291 / 80334.327 | about 300000 / 80000 |

For outer and inner section areas A and B, perimeters P and Q, length L along the opening axis and wall t, I used V = AL − B(L − t) and area = 2A + PL + Q(L − t). The fillet removes a square less a quarter disc at radii 16 and 8. Hand figures equal the first two rows exactly and give 309278.582807 / 80336.707632 for the third. The trial also loses readable X and Z centres on the third row.

**Saved case** (`wide_wide_trial.solid.unchecked`, `saved_before.log`, `saved_trial.log`). X = 36 million, wall 8. Both writers produced identical document bytes. On reopening, both meshes had a 3328 top rim and 8960 cavity floor, as expected. `StepFile::add` and `finish` succeeded before. On trial `add` returned `Omitted(Approximate("the inward offset does not reach the selected shell opening"))`. The app also excludes that settled body in `app/src/export/step.rs:95–104`. Nine lost rows gave this opening reason. The fillet at 35 million reported inability to verify the offset.

**Cause** (`shell_check.rs:330–333,1923–1930`). The 128u allowance charges both point and origin. Its 70.37 million threshold applies to the sum, so translating a small part about 35.18 million can exhaust the budget. At 36 million the allowance alone exceeds 1.023e-6. Missing verified rim matches trigger the opening message before the uncertainty check. Changing only 128 to 16 in the plane term restored all ten routes and the STEP export (`round16`, `caps16`, `saved16`). I restored 128. This isolates the cause without establishing 16 as a safe general bound.

**Requested sizes** (`real.tsv`). L × 100 × 100, +Y open, wall 2. All six lengths 5, 70, 70.2, 70.4, 80 and 100 million yielded triangles on both builds. The engine's 1e5 size limit intervened first. Raw V = 592L + 37632 and area = 596L + 38032 matched hand. At 5, 70 and 100 million the displayed volumes were about 2,960,000,000, 41,440,000,000 and 59,200,000,000. A 20 × 24 × 12 Block with R2 fillet positioned at (p, p+12, p), p = 1e6 and 1e7, stayed exact on both builds for +Y walls 0.05 and 1. Volumes matched 87.342486 and 1604.334066. The 16 smaller sketch cases in `profiles.tsv` and 10 direct placements inside Shell in `placed.tsv` had no route changes, though fallback explanations changed.

### Reach and cone proof

- `reach.tsv` covers disc, D and slot floors at radii 5400, 11800 and 22000, midpoint error 0.22e-6 and tilts 0, 3.9e-11 and 9.99e-11. Of 165,969 edge evaluations none escaped its box. Both checks accepted the 16 within budget and refused the 11 outside. Largest accepted measured error was 7.59460e-7.
- I found exactly three callers of `rev_bound_against_cone`. Lines 1395 and 1464 pass `ANGLE`, line 1712 passes `ANGLE - parent_ref.ang_bound` with a nonnegative deduction. At 1e-10 the sine shortfall is about 1.67e-31 versus at least 2.84e-14 rounding allowance. The current guard admits much larger budgets. Require `if !(budget_a > 0.0 && budget_a <= ANGLE) { return Ok(None); }` to enforce the actual proof range.

### Already present on ready8b

**C** (`arm.tsv`). Both trees accepted every analytic control and all six wrong cavities. Shift the wall-2 cutter 8e-7 in X, then also shrink it another 8e-7 along the normal. At 2145 points per case, shift alone exceeded the angle limit. With both errors the cone (radii 12 to 14, height 20) reached 1.59603e-6 and 7.81185e-8, the sphere R12 and torus R30/r12 each 1.60000e-6 and 8.00000e-8. That is up to 1.6 times DIST and 800 times ANGLE. Boolean subtraction can make the geometry. I found no app command that submits it as Shell's own offset.

**Closed opening** (`cap.solid.unchecked`, `sections.tsv`). XY 20 × 24 at X = 1e7, Extrude 12, fillet 2 along Y at X − 10, Z = 12, Shell +Y 1. Both triangle results covered the selected end with 239.138 mm² instead of the expected 59.356 rim and had an extra inner cap one mm back. Raw V / A was 1784.558 / 3573.138 against 1604.334 / 3271.810 by hand. The document probe showed about 2000 / 4000. This is reachable through the sketch commands above, distinct from positioning a Block.

## 5. My replay tables

`matrix.tsv` has 456 rows and zero route changes or errors. Coarse (chord 0.2) and fine (0.01) each gave 63 exact and 9 triangles. Extra (0.05) gave 288 exact and 24 triangles. The archived `8f79b3fd` tables are `read2/fresh.tsv` and `read2/extra.tsv`. For coarse and fine I compared the 72 matching keys with fresh and separately with the earlier chord-specific files. Both baselines agreed.

## 6. App test e50ebddd

The arm is correct and stricter. Scale 0.01 is handled first. At scales 1 and 100 all 16 unforced Soft rows built exact on both trees. All 80 local figures per tree were within half a displayed step of my hand values (`real.tsv`, maximum 0.497 step). The app adds the root placement. Six rows already required all five numbers. Two small walls at scale 1 gain three coordinates each. At scale 100 seven rows gain volume and three coordinates, one gains three coordinates. That adds 37 numeric checks across ten rows. Forced rows are unchanged. The test requires presence and agreement within one step, without asserting the route.

## Runs

All starts from `date` on 20 December 2026 PST. Serial release offline, four build and test threads, probe CPU limit 1800 seconds. Counts are test functions passed/failed/ignored. `commands` and `runs.tsv` retain the details. Two harness compilations failed before tests ran. I adapted the probe to the older two-argument `matches` in `before` and the missing closing brace in `coarse`. The other 101 exits are the five deliberate panics.

```text
Run               Start    Exit P/F/I    s
reach             17:56:18   0  1/0/0   3
real_trial        17:57:12   0  1/0/0 133
real_before       17:59:25   0  1/0/0 151
synth_trial       18:02:01   0  4/0/0  43
synth_before      18:02:45 101  0/0/0   1
before            18:02:59   0  4/0/0  45
placed_trial      18:03:44   0  1/0/0   9
placed_before     18:03:53   0  1/0/0  10
profiles_trial    18:04:03   0  1/0/0   2
profiles_before   18:04:05   0  1/0/0   2
out_reach         18:04:14 101  0/1/0   2
in_reach          18:04:16   0  1/0/0   2
out_flat          18:04:18 101  0/1/0   2
in_flat           18:04:20   0  1/0/0   2
out_turn          18:04:22 101  0/1/0   3
in_turn           18:04:25   0  1/0/0   4
out_sense         18:04:29 101  0/1/0   3
in_sense          18:04:33   0  1/0/0   3
out_base          18:04:36   0  1/0/0   3
in_base           18:04:39   0  1/0/0   2
facade            18:04:41   0 17/0/0   8
minusbase         18:04:49 101  0/1/0   2
base_on           18:04:51   0  1/0/0   2
min_trial         18:04:53   0  1/0/0   3
min_before        18:04:56   0  1/0/0   3
wide_trial        18:05:10   0  1/0/0   4
wide_before       18:05:14   0  1/0/0   4
coarse_setup      18:05:18 101  0/0/0   3
coarse            18:05:35   0  1/0/0   7
fine              18:05:42   0  1/0/0   8
extra             18:05:50   0  1/0/0  19
saved_trial       18:08:28   0  2/0/0   7
saved_before      18:08:36   0  2/0/0   5
round16           18:08:41   0  1/0/0   4
saved16           18:08:45   0  2/0/0   5
caps_trial        18:09:49   0  1/0/0  21
caps_before       18:10:10   0  1/0/0  21
caps16            18:10:44   0  1/0/0  22
final_facade      18:11:07   0 17/0/0  11
```

**Not run.** No engineer table rebuilds, whole crates, app tests, guards, demos or windows. I checked app command and export handling in source and exercised the model and engine directly. No requested headless probe was skipped. No sandbox refusal occurred.

Both `git status --short` outputs were empty. Nothing committed or left running. Started Sun Dec 20 17:55:23 PST 2026. Finished Sun Dec 20 18:13:53 PST 2026.
