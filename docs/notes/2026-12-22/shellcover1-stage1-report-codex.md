# `shellcover1`, stage 1: why a picked face stays covered after a Shell. The engineer's report (Codex), 2026-12-22

Saved by the architect at 08:15, verbatim from its `report.md` (a fresh Codex engineer, sandbox on, 07:19 to 08:14,
branch `shellcover1`, trial commits reverted, head `be0eed1c` with the tree of `769d41e0`). Its tables, programs and small
logs are in `shellcover1-stage1-evidence/`. The brief is `shellcover1-stage1-brief.md`.

---

**Two faults leave the same covered face.** Far out, the sampled Shell joins its opening prism to the cavity with a Boolean whose allowance grows with the absolute coordinates. At X = 3,582,579 mm it accepts one extra vertex move and keeps the cavity lid. Near zero the L has no room for two 2 mm walls across its 3 mm arm. The cell builder detects this, then a fallback accepts an isolated cavity. Local coordinates address the first cause. Both routes need a check that every selected face actually opens into the cavity.

## 1. The half millimetre that changes the post

Measured on the supplied cut of main, `769d41e0`, without the concurrent `shellwalls1` work. Engine paths below are under `crates/engine/src`. Platform paths are under Makepad’s `libs/csg`. I read the platform and instrumented a private copy of the Boolean in the measurement folder.

* `finish.rs:92–123` resolves the same outer face in both builds. The hit allowance accounts for f32 display precision. Geometry and the failing comparison use f64. `finish.rs:126–142` turns −Z into +Y. `shell.rs:385` returns Sampled. In `csg_graph/src/eval.rs:1015–1040` both take Open::Top, section at −2⅔ mm and extrude the same 606-point outline from −3⅓ to +1. The union at **1038** goes wrong before the difference at 1040.
* `csg_boolean/src/corefine.rs:92–94,125` uses the combined bounds. `tri_tri.rs:420–424` takes 10⁻⁹ times the largest absolute coordinate, floored at unit scale. `classes.rs:9,163,189` accepts a proposed move when **point.delta() ≤ 32 × tolerance**. `virtual_points.rs:145–189` intersects three planes in dyadic arithmetic, converts displacement ratios to f64 and multiplies their Euclidean length by 1 + 10⁻⁹.
* The proposed distance for prism vertex 24811 on planes 16, 17 and 73 is **0.1146428418495 mm** both times. The limit rises from **0.1146428320144** to **0.1146428480144**. At the second X it aliases cavity vertex 18561 (`classes.rs:225`). Both builds have 91,408 candidate pairs, 11,119 coplanar pairs and 122 plane groups. Aliases rise from 11 to 12. In `csg_boolean/src/cells.rs:503–505` a group touching the seam counts as outside even with 7,582 inside votes. That keeps the lid. Union volume falls from 5954.072 to 5117.054 mm³. The finished Shell rises from 3314.685652 to 3942.613297.
* Holding only the move allowance at the lower value restores 11 aliases, zero conflicts and 5954.072 at the higher X. Changing only the broad selection or the flood threshold does not. At 17 million there are 86 groups, 12 aliases and one conflict. At 20 million the larger tolerance regroups the surfaces into 81 groups with **zero aliases and zero conflicts**. Union volume returns to 5954.180 and Shell to 3314.574. The effect is nonmonotonic. See `trace.log`, `diag.log` and `detail.log`.

## 2. The L

`shell/direct/cells.rs:126–161` fits a cube of radius t. Air exists, but no air cell reaches +X. The builder returns None for `omit != reached`. The nonconvex L offers no convex reference or prism along X. `shell.rs:379–381,443–456` skips sweeps for the picked triangles, yet the two kept flanks sweep over the whole arm. The leg alone loses 16 × 36 × 16 mm³. This leaves 17200 − 9216 = **7984 mm³** and 4920 + 2816 = **7736 mm²**. Those describe a sealed part. An open arm at that wall has no valid hand volume.

## 3. Why it passed

On both triangle builds, V5 returned Ok, `shell/closure.rs:9` returned true and `shell.rs:550–560` accepted positive material and removal above 10⁻¹⁰ of stock. Two separately closed skins can have every directed edge paired. `proof.log` replays the checks on evaluation triangles.

* Post at X = 10 million. Sampled V5 (`shell/verify.rs:82–124`) can stop at one witness of air. The first at (9999993.04, −6.96, 4.2) lies 2.155 mm from kept stock. The opening ray hits depths 0, 2, 18, 20 mm. Raw volume and area are 3942.542645 and 3959.438547. Properties inputs are **3939.523008 ± 249.069529** and **3960.779059 ± 665.037861**. Hand 3314.982918 misses the volume bound. Hand 3462.309258 fits the area bound. The panel writes “about 4000 mm3” and “area unavailable”, with “approximate: the exact kernel could not verify a normal offset of 2 mm on every shell face”.
* L at zero. V5 takes the single-cap path without a reference. No probe proves excess material clear of all extended kept planes. The deep flag ends false. The arm ray hits 0 and 40 mm. Each error is 0.00000046416 in its own units. The panel writes “about 7984 mm3” and “about 7736 mm2”, with “approximate: the exact kernel could not offset the shell walls inward by 2 mm”.
* `display.rs:498` measures inner facets against the surviving skin. A retained disc and its inner partner look like a good wall. `mesh_engine.rs:1048–1058` adds a lip allowance for sampled taper. Neither budgets an entire missing aperture. `digits.rs:314,356,430–457` rounds or suppresses numbers. The ± values are internal. Panel wording follows `app/src/mass_properties.rs` and `app/src/combine.rs:123`, read from source. Neither reason identifies the covered opening.

## 4. Document table

The full tables are beside this report. `base.tsv`, `local.tsv` and `guard.tsv` give the stock, pick, t, X, Y, hand figures, summed opening area, route, raw figures, corrected figures and doubts, readable numbers, blocked rays by face, one ray’s depths, words and both strict inclusion tests. Refusals have no measured figures. Units are mm, mm² and mm³. Where a mouth vanishes the hand columns describe the limiting erosion. No valid opening exists at that inset.

`jobs.py` crosses each main recipe with zero and ten distances (10⁵, 10⁶, 3.5 million, 3.5825785 million, 3.582579 million, 10 million, 17 million, 20 million, 50 million and 100 million), along X, Y and XY in both signs. It varies picks and walls (0.5, 2 and 8 where feasible, plus the 1 mm examples) at zero and +10 million X. That is 488 placement rows plus 132 additional controls. These are round-tripped, tagged model documents. At 10⁸ six L and five Revolve sketches hit the creation limit. I reopened those coordinates through serialized documents using the precedent in `crates/model/tests/shell_documents/main.rs:42–83`. All builds use `build_within` with 120 CPU seconds.

`lo` and `hi` are the negative and positive ends of the axis below, `both` selects both, `side` is +X. Nine normal rays per pick test for material from the face to 1.1 walls back, with 10⁻⁵ mm surface slack. They use evaluation coordinates. In each face’s cyclic coordinates the offsets are (−0.18, 0.137, 0.29) × (−0.133, 0.091, 0.227) mm. The first wide grid hit the rim of a valid 0.186 mm lip slot. I repeated the 0.5 mm rows with offsets divided by ten. All three tables use the narrower grid at 0.5 mm. This is a diagnostic for these known mouth centres. A pick near the rim need not be in the aperture.

| Stock and main pick | Rows | Exact | Triangles | Refused | Covered | V outside | A outside | Covered after A |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Post −Z 2 | 77 | 10 | 48 | 19 | 26 | 26 | 8 | 0 |
| Small +Y 1 | 75 | 25 | 35 | 15 | 12 | 21 | 12 | 0 |
| Large +X 8 | 77 | 49 | 28 | 0 | 12 | 19 | 12 | 0 |
| L +X 2 | 83 | 4 | 66 | 13 | 50 | 20 | 11 | 50 |
| Lip −Y 1 | 71 | 3 | 7 | 61 | 2 | 1 | 0 | 2 |
| Revolve +Y 2 | 77 | 29 | 45 | 3 | 0 | 0 | 0 | 0 |
| Box +Z 2 | 83 | 68 | 15 | 0 | 0 | 15 | 0 | 0 |
| Hole +Z 2 | 77 | 21 | 53 | 3 | 0 | 0 | 0 | 0 |
| **Total** | **620** | **209** | **297** | **114** | **102** | **102** | **43** | **52** |

The equal counts of covered rows and volume misses are coincidental. Of 102 covered, 70 miss volume and 32 fit both bounds. Another 32 clear exact results miss volume, by at most 0.000286 mm³. Every clear triangle build fits both bounds. The 50 covered curved cases all miss volume. The lip with two picks keeps the second opening. No row had a partial ray count on a single face after correcting the grid.

**Local brackets** in mm, at the main picks above. Arrows give consecutive readings in the stated direction. These locate transitions, without claiming the first or only change on a line. `brackets.tsv` has 220 distinct positions from 222 builds. The grid also contains the half-mm +X post bracket.

| Stock and direction | Clear → covered | Covered → clear |
|---|---|---|
| Post +X | 3582578.5 → 3582579 | 19898159 → 19898160 |
| Post +Y and (+X,+Y) | 2097142 → 2097143 on each | |
| Small +X | 1255154 → 1255155 and 9724432 → 9724433 | 23036133 → 23036134 |
| Large −Y, distance | 15989868 → 15989869 and 38950398 → 38950399 | 17959834 → 17959835 |

### Hand figures

`hand.py` subtracts inner volume and adds both closed skin areas less twice each inner mouth. A prism of section S and perimeter P has volume SL and area 2S + PL. Shorten the inside by t per kept end.

* Box 48 × 56 × 32 on Z, optionally with a coaxial through Hole of radius 4. Inset the rectangle by t, enlarge the bore to 4 + t, subtract its disc and add its circumference. For the plain box side pick exchange X and Z.
* Small 20 × 12 along 24 Y and large 128 × 64 along 96 X. One fillet of radius 2 or 16 removes (1 − π/4)r² and shortens P by (2 − π/2)r. Use max(r − t, 0) inside.
* Revolve R10 × 24 along Y uses R − t inside. Post R12 × 20 along Z has a 1.5 top bevel. At offset u use r = 12 − u, bevel height max(0, 1.5 + (√2 − 1)u − k), where k = u for a kept top and 0 for an open top. Integrate πr² on the straight part and the conical frustum to radius b, clipped at zero. Sloping area is π√2(r² − b²). At t = 8 the open-top inset closes before reaching the top. The sampled straight lip still cuts through. That needs a separate wall check.
* L along Z uses inset leg (20 − 2t) × (40 − 2t), plus arm width max(3 − 2t, 0) extending 20 beyond it, or 20 + t when +X is open. Sum exposed edges for P.
* Lip 2176 is an 8 × 4 section along 6 Y with four 1.2 bevels at −Y. Apply the same bevel rule as the post to both dimensions. Integrate width times depth and the perimeter times slope factor 1 or √2. Stop where depth vanishes. At t = 1 the sealed result is 131.061229 mm³ and 271.886626 mm².

## 5. Other triangle features

At X = 10⁷ the small filleted stock and all four descendants were triangles. Final and forced mesh agreed. All eight intervals include the hand values (`other.log`).

| Feature | Hand V | V ± doubt | Hand A | A ± doubt |
|---|---:|---:|---:|---:|
| Through Hole Ø4 | 5588.602 | 5588.663 ± 20.948 | 2119.345 | 2119.386 ± 97.937 |
| Chamfer 1 | 5727.398 | 5727.420 ± 32.796 | 1978.623 | 1978.628 ± 146.786 |
| Rib 6 × 4 × 2 | 5787.398 | 5787.420 ± 20.796 | 2057.681 | 2057.686 ± 97.786 |
| Pattern, two 40 apart | 11478.796 | 11478.841 ± 41.591 | 3987.363 | 3987.373 ± 195.572 |

From stock 5739.398224 and 1993.681409, the Hole changes V and A by −48π and +40π, Chamfer by −12 and 24(√2 − 2) − 1, Rib by +48 and +64, Pattern doubles both. Hole and Chamfer already localize the Boolean (`mesh_engine.rs:995,1114`, `finish.rs:606`). Rib and Pattern can use the same underlying union machinery (`mesh_engine.rs:816,1090`). The disjoint copies bypass intersection. None uses the sampled opening prism.

## 6. Independent trials

**A, stock coordinates** (`cea38700`). In `mesh_engine.rs` move the point of the stock box nearest zero to the origin, construct the single-opening Shell and translate back. This affects the sampled operation. Of 620 rows, 209 were exact, 322 triangles and 89 refused. All 50 covered curved rows opened, 25 refusals became clear and all 404 clear rows stayed clear. The L and lip still account for 52 covered rows. At X = 10⁷ the post now gives 3314.709021 raw and 3310.842439 ± 247.661259, with hits only at 18 and 20. All 220 bracket rows opened within both bounds, including 112 covered and eight refused before (`localbounds.tsv`).

**B, after construction** (`1f0b0e44`, A reverted). Before caching, refuse if all nine rays on any one picked face meet material in the test band. All 102 covered rows refused, the 404 clear rows remained clear and 114 refusals remained. That leaves 209 exact, 195 triangles and 216 refusals. On the brackets it caught 112 of 112 and preserved all 100 clear rows (`guardbounds.tsv`). The check uses the same ray stations as the measurement.

**Do not ship B’s fixed rays.** On the independent small-stock tables it refused 29 previously built recipes per route. Cap area removed (`caps.tsv`) confirms 12 covered and **17 false refusals**. Lip cells 2160–2165 lost 0.046 to 0.716 mm² from the cap, but the slot fell between rays. Even-numbered draft cells 3528–3548 had a real floor within the 2.2 mm test depth. Success counts fell from 38 to 30 and 76 to 55.

## 7. Stage 2

Keep the sampled operation local before rotation, including the prism union and difference. Use the existing stock-frame convention, skip zero shifts and review the graph key and tagging. Keep closure and V5. Before caching at `mesh_engine.rs:1038`, require evidence for **each** resolved opening on all triangle constructions. Preserve a definite “cannot reach” from the cell and convex builders separately from “unsupported”. Where a fallback can still succeed, compare the selected connected stock patch with the remaining oriented cap, require a positive-area aperture above numerical uncertainty and follow it inward to cavity air. A hole already in the stock, another island or a different open end must not supply that evidence. Check the exact route separately and retain a verified exact rescue.

If no route can establish the opening, refuse with “A picked face is still covered. Try a thinner wall or choose another opening.” Keep the earlier body and picks available for repair. A sealed result changes the part and can corrupt later features even if its volume is accurately reported.

Generate regression rows from stock, valid pick-set, wall and signed placement lists. Include both sides of the measured brackets, all 13 old recipes, a thin surviving lip, a rim pick, a through Hole, coplanar disconnected faces, separate chambers and two openings with one blocked. Check document round trips, normal final, command and forced triangles, aperture and inward clearance independently of mass, actual volume and area against hand and their reported bounds, and specific refusals. Keep clear controls to detect lost builds.

Search of `crates/`, `app/`, `demos/` and `tools/` found no literal assertion of the four wrong figures. **Two generated tests indirectly require covered successes.** Both are `table::flat_stocks_by_wall_bevel_and_openings` in `crates/engine/tests/shell_flat/table.rs:66–113`, compiled by engine `shell_flat` and model `shell_documents` (`crates/model/tests/shell_documents/main.rs:5`). At scale 0.1 both builds sit exactly at the minima of 38 lip and 76 draft successes (`pins.log`). These include 2176–2177, 3525 and odd 3533–3549. Change those cells explicitly after deciding the refusal policy. Preserve the independent figures and the remaining successes. No tests changed.

## Runs and limits

Starts from `date`, Tue Dec 22 2026 PST. Times are wall seconds. Cargo used release, offline, four jobs and four test threads, one foreground run at a time. The first standalone trace lacked an explicit Makepad pool cap and may have exceeded four threads. I set both Makepad core limits to four for all subsequent probes and repeated the trace under the cap with byte-identical output. The two compile failures were missing dylib search paths and a missing Profile import in scratch programs, both corrected. The two “out” failures are deliberate assertions on the original measurements. Commands, times, logs, programs and tables are in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/shellcover1/`.

```text
Start     Run           Exit    s  Count
07:20:15  build            0   41  model + engine
07:21:00  paths            0    0  link paths
07:21:24  compileTrace     1    0  compile failed
07:21:32  ct2              0    1  1 binary
07:21:33  trace            0   12  4 places
07:22:34  cd1              0    4  1 binary
07:22:38  diag             0   21  9 unions
07:23:09  cd2              0    4  1 binary
07:23:13  detail           0   20  5 unions
07:24:18  cg               0    1  1 binary
07:24:19  sample           0    8  8 rows
07:24:40  primary          0  280  183 rows
07:29:22  co               0    2  1 binary
07:29:24  other            0    1  10 readings
07:29:25  cb               0    1  1 binary
07:29:26  rest             0   54  413, 11 input limits
07:30:20  fine             0  149  24 rows
07:32:53  cr               0    2  1 binary
07:32:55  rerun            0   10  45, all 11 recovered
07:33:05  cpins            1    1  compile failed
07:33:14  cpins2           0    1  1 binary
07:33:15  pins             0   22  448 readings
07:33:37  cproof           0    2  1 binary
07:33:39  proof            0    7  3 replays
07:33:46  bounds           0  427  222, 220 distinct
07:40:57  buildlocal       0   11  model + engine
07:41:08  compilelocal     0    1  1 binary
07:41:09  local            0  447  620 rows
07:48:36  localout         1    0  5/5 failed
07:48:36  localin          0    0  5/5 passed
07:48:36  localbounds      0  428  220 rows
07:55:44  buildguard       0    8  model + engine
07:55:52  compileguard     0    1  1 binary
07:55:53  guard            0  412  620 rows
08:02:45  guardout         1    0  102/102 failed
08:02:45  guardin          0    0  102/102 passed
08:02:45  compilepinsB     0    1  1 binary
08:02:46  pinsB            0   17  448 readings
08:03:03  trace4           0   17  4 places
08:03:20  guardbounds      0  289  220 rows
08:08:09  ccapsB           0    1  1 binary
08:08:10  capsB            0   15  448 readings
08:08:25  buildBase        0    4  model + engine
08:08:29  ccapsBase        0    1  1 binary
08:08:30  capsBase         0   16  448 readings
08:08:51  verify           0    0  620 + 220 pairs
08:08:51  capsCompare      0    0  448 pairs
08:09:35  compileFine      0   14  1 binary
08:09:50  fineCentred      0  144  24 rows
08:12:21  finalCheck       0    0  620 + 220 pairs
```

Skipped the app, window, demos, full suites, separate command route, combined trials and a full Cartesian sweep of secondary walls and openings. I bracketed selected coverage transitions. Other signs, intervening reversals, wall accuracy beyond the rays and the small exact-volume misses remain open. No platform or test changes. Both trial commits were reverted. `git diff 769d41e0 HEAD` and `git status --short` are empty. All foreground runs exited. Nothing of mine is running. No process listing, load or priority commands were used.

`git log --oneline main..HEAD`

```text
be0eed1c Revert "Trial B: reject Shell walls across the measured opening rays"
1f0b0e44 Trial B: reject Shell walls across the measured opening rays
74c643be Revert "Trial A: build the sampled Shell opening in stock coordinates"
cea38700 Trial A: build the sampled Shell opening in stock coordinates
```

