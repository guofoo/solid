# shellcover1, stage 2: the engineer's report (Codex, the same engineer resumed, sandbox on; 2026-12-22 11:21 to 13:55; branch `shellcover1`, head `2135230e`, on its merges of `ready22b` `31465347` and `ribdraft1` `c981bf7a`)

Saved by the architect from the engineer's folder as written. Its tables and logs are in `shellcover1-stage2-evidence/` (the report's `s2/`; files over 150 KB and folders left out).

Law 1 builds every triangle Shell in the stock frame and counts the trips there and back. Law 2 requires newly excavated air at every picked face on both routes. All 50 far failures opened, all 25 recoverable refusals built and all 404 clear controls stayed clear, with both hand figures inside the doubt. The costs are geometric checks and coarser steps on 651 engine and 55 model readings. **One test remains red, `shell_far`.** Its 12 disputed rows all passed an independent numerical check. I left the test untouched.

## 1. Construction and checks

I merged `ready22b` at `31465347` then `ribdraft1` at `c981bf7a`, retaining both module lists. Before means the merged `68073099`, after means `2135230e`. Evidence paths below are relative to `report2.md`.

| Mesh operation in `crates/engine/src` | Local |
|---|---|
| `mesh_engine.rs` 455, 479, prefix and copy diagnostics | No |
| 999, Rib union | No |
| 1152, 1158, 1334 through 1362, 1371, Hole and ordinary Boolean | Yes |
| 1198 and `finish.rs` 137, 149, closed, axial and turned sampled Shell | Yes, including platform opening union and difference |
| `shell.rs` 381, 450, prism, plane cutter and erosion differences | Yes |
| `finish.rs` 639–656, Fillet and Chamfer tool unions and cuts or fills | Yes |
| `mesh_engine.rs` 1321, Pattern union | No |
| `mesh_boolean.rs` 151, test-only CAD difference | At zero |

The common Shell entry resolves display picks at the destination, recentres displaced axes on the box centre, and leaves axes spanning zero alone. Direct construction, the fallbacks and any caller reaching the sampled operation through this entry share the frame. `count_moves` charges both translations even on cache hits. Sampled turns remain counted. Exact offsets also land new corners at the stock position, including on sketches drawn there without a Place. `moved_through` charges one such rounding, carried through `Exact::triangles_moved`. This covered 32 previously clear exact rows outside their volume doubt.

The direct builders distinguish unreachable openings from unsupported geometry. `shell/aperture.rs` walks the picked island across shared edges and subtracts the result’s cap intervals between vertex levels. A ball clear of the result must reach past its support plane and into former stock, clear of other stock faces. This excludes an old bore, a separate island and a different opening. The exact builder checks its own tessellated stock and result before later features. The refusal keeps the prior body and says “A picked face is still covered. Try a thinner wall or choose another opening.”

The first check misclassified points near triangle seams. I replaced parity rays with surface clearance. Local welding also exposed distorted bevels at extreme placements. When direct planar reconstruction fails and coordinate rounding exceeds the 0.000002 mm plane tolerance, I refuse the fallback. This conservative limit can reject other unsupported planar stocks beyond roughly 9 billion mm. The aperture proof depends on tessellation and can cost more on finely divided caps.

## 2. Measurements

`s2/original.tsv` and `s2/repaired.tsv` give every document, hand and measured volume and area, doubt, route, words and nine diagnostic rays per pick. The generated model tests cover the 620 rows and both ends of every measured transition. `s2/edges.tsv` and `s2/fixedEdges.tsv` include all 220 search samples, with some overlap with the 620.

| Stock | Rows | Before covered | After exact | After triangles | Refused |
|---|---:|---:|---:|---:|---:|
| Post | 77 | 13 | 11 | 60 | 6 |
| Small fillet | 75 | 12 | 25 | 47 | 3 |
| Large fillet | 77 | 12 | 49 | 28 | 0 |
| L | 83 | 50 | 4 | 16 | 63 |
| Lip | 71 | 2 | 3 | 5 | 63 |
| Revolve | 77 | 0 | 29 | 45 | 3 |
| Box | 83 | 0 | 68 | 15 | 0 |
| Hole | 77 | 0 | 21 | 53 | 3 |
| Total | 620 | 89 | 210 | 269 | 141 |

The batch already cleared 13 stage-1 post failures. The 141 refusals comprise 126 covered picks and 15 unsupported curved multi-opening commands. All 220 bracket samples opened within both doubts, up from 139 clear, 73 covered and eight refused. The post at X = 10⁷ now gives 3314.693704 raw, 3310.105026 ± 252.075935 mm³, with hits at 18 and 20 mm.

Hand figures subtract the inset volume and add the skins less twice the inner mouths. `cover.rs` integrates the bevels, offsets fillet radii, enlarges the bore and clips vanished arms. For the leaning Loft the inset section is (30g − 2t√1.16)(30g − 2t) − 100g² and the inside height is 25g − t. The leaning walls use the same slope factor.

| Loft scale, wall | Hand V → built V, step | Hand A → built A, step |
|---|---|---|
| 1, 0.5 | 1900.231919 → 1900.231913, 0.001 | 7663.238665 → 7663.238666, 0.001 |
| 10, 0.05 | 19571.939617 → 19571.939394, 0.1 | 782939.895684 → 782939.895686, 0.01 |
| 100, 0.05 | 1957716.640289 → 1957716.617957, 10 | 78309288.721498 → 78309288.721520, 1 |

`s2/loftC.log` includes origin controls. At 10⁷ the four triangle descendants also held both figures on both builds (`s2/other.log`).

| Feature | Hand V, A | Normal build V ± doubt, A ± doubt |
|---|---|---|
| Hole | 5588.602, 2119.345 | 5588.663 ± 20.948, 2119.386 ± 97.937 |
| Chamfer | 5727.398, 1978.623 | 5728.185 ± 14.267, 1978.931 ± 50.350 |
| Rib | 5787.398, 2057.681 | 5787.420 ± 20.796, 2057.686 ± 97.786 |
| Pattern | 11478.796, 3987.363 | 11478.841 ± 41.591, 3987.373 ± 195.572 |

## 3. Existing readings and take-outs

`s2/new-shell_flat-changed.tsv` and `s2/new-shell_documents-changed.tsv` list changed rows with before, after, hand figures and steps. The corresponding full tables omit `-changed`. The comparison uses engine figures at zero sketch miss. The document tests also apply their own sketch allowances.

| Table | Paired builds | Changed V or A | Coarser V / A | Newly refused |
|---|---:|---:|---:|---:|
| shell_flat | 21953 | 106 | 540 / 119 | 12 |
| shell_documents | 7572 | 12 | 35 / 28 | 12 |
| shell_walls | 257 | 0 | 0 / 0 | 0 |
| chamfer_runs | 2199 | 0 | 0 / 0 | 0 |
| Tracked Shells | 109 | 0 | 0 / 0 | 0 |

The same lip 2176–2177 and draft 3525 and odd 3533–3549 account for both sets of 12. Already refused rows changed words in 151 engine and 32 model readings. All 600 step-wall readings stayed put. All 109 tracked Shells stayed exact (`s2/newScan.tsv`). The 12 model figure changes are cylinder round trips, including 25580.245819 → 19314.848797 mm³ against 19323.936412 by hand. Four got finer steps on both figures. All 39 gate volumes matched.

Each take-out was restored separately.

- Without the local frame, 58 of 75 far cases hit the covered-face refusal, four failed closure and 13 remained clear (`s2/outFrame.tsv`). With law 2 present the sealed results do not escape. The requested whole-Loft failure did not recur. With `ribdraft1` already merged, scale 1 was right and 10 and 100 refused both before and with only the frame out (`oldLoft.log` and `loftFrame.log` in `s2`).
- Without law 2, the L returned 7984 mm³ and 7736 mm² at zero and 10⁷. Both lip picks at zero also sealed. The two far lip commands still failed excavation (`s2/outOpening.tsv`).
- Without the move count the bound test failed at 0.000324473 mm³. Restored, the 0.057 mm box Shell at X = 90 million, mirrored home and reused, wrote 531.52 mm³ at step 0.01 against 531.517077, and 18661.578 mm² at step 0.001 against 18661.577992 (`s2/fees.log`).

## 4. Runs

`shell_far` is the known N-690 failure with further route changes. Chamfer2 and Chamfer2V at 10⁶, 10⁷ and 3.5×10⁷ give the Chamfer-chain sentence. At 5×10⁷ and ±10⁸ both now build where the table expects refusal. That makes 24 diagnostics for 12 of 54 rows. All 12 held both hand figures separately (`s2/independent.log`). No replacement test arrived.

All starts below are from `date` on 2026-12-22 PST. Columns are start, run, exit, seconds and count. `s2/commands`, `s2/times` and the named logs give details. Cargo was release, offline, foreground and serial with both thread settings at four. Probes used the 120 CPU-second build allowance and a 3600 CPU-second process limit. None was cut.

```text
11:21:59 paths                 0   22 model dependencies
11:23:47 compileBase           0    2 1 binary
11:23:49 baseline              0  921 620 + 220
11:24:49 compileOld            0    6 5 binaries
11:28:47 compileMeter          0    5 5 binaries
11:29:14 cLoft                 0    0 1 binary
11:32:01 cCover                0    1 1 binary
11:39:10 buildA                0   14 1 build
11:39:24 compileA              0    1 1 binary
11:39:25 cLoftA                0    0 1 binary
11:39:25 loftA                 0    1 6
11:39:26 cTestA                0    1 1 binary
11:39:27 chargeA               0    0 1
11:39:27 checkA                0    8 10
11:39:39 flatA               101  807 4 pass 10 fail
11:53:06 oldLoft               0    1 6
11:53:07 oldScan               0   35 109
11:53:42 old-shell_flat        0 1029 14 tests
12:10:51 old-shell_documents   0  983 25 tests
12:27:15 old-shell_walls       0    1 3 tests
12:27:16 old-chamfer_runs      0  169 19 tests
12:30:05 quickFlatB          101   18 10 pass 1 fail
12:30:23 proofB                0   29 2
12:31:01 buildB                0    2 1 build
12:31:03 compileB              0    2 1 binary
12:31:05 cLoftB                0    0 1 binary
12:31:05 loftB                 0    1 6
12:31:06 cTestB                0    1 1 binary
12:31:07 chargeB               0    0 1
12:31:07 checkB                0   10 10
12:31:17 cMeterB               0    7 5 binaries
12:31:24 miniB               101   52 9 pass 1 fail
12:32:54 quickFlatC            0   15 11
12:33:09 proofC                0    8 2
12:33:17 buildC                0    1 1 build
12:33:18 compileC              0    1 1 binary
12:33:19 cLoftC                0    1 1 binary
12:33:20 loftC                 0    0 6
12:33:20 cTestC                0    1 1 binary
12:33:21 chargeC               0    1 1
12:33:22 checkC                0    8 10
12:33:30 cpC                   0    1 1 binary
12:33:31 miniC                 0    8 4
12:33:42 revised               0  672 620 + 220
12:44:55 buildFrame            0    5 1 build
12:45:00 compileFrame          0    0 1 binary
12:45:00 cLoftFrame            0    1 1 binary
12:45:01 loftFrame             0    0 6
12:45:01 outFrame              0  265 75
12:49:26 buildOpening          0    6 1 build
12:49:32 compileOpening        0    0 1 binary
12:49:32 outOpening            0    4 6
12:49:36 buildCount            0    6 1 build
12:49:42 compileCount          0    0 1 binary
12:49:43 cTestCount            0    0 1 binary
12:49:43 outCount            101    1 1 expected fail
12:49:44 buildRestored         0    5 1 build
12:49:49 compileRestored       0    0 1 binary
12:49:49 cOther                0    1 1 binary
12:49:50 other                 0    1 10
12:49:55 engine              101 1575 551 pass 1 fail
13:16:10 model                 0  477 19 + 29 + 3
13:24:07 round                 0  145 1
13:26:32 volumes               0  150 39
13:29:02 cMeterFinal           0    5 5 binaries
13:29:07 newScan               0   52 109
13:29:59 new-shell_flat        0  855 14 tests
13:44:14 new-shell_documents   0  356 25 tests
13:50:10 new-shell_walls       0    1 3 tests
13:50:11 new-chamfer_runs      0   53 19 tests
13:51:04 comparison            0    1 5 tables
13:51:52 cFees                 0    2 1 binary
13:51:54 fees                  0    1 3
13:51:55 cIndependent          0    1 1 binary
13:51:56 independent           0   47 12
13:52:43 audit                 0    1 2 grids + 5 tables + 22
```

## 5. Scope and branch

I skipped the app, window, demos, whole model suite and kernel suites. I read `mass_properties::about::walls`, `wall_sweep`, `digits::openings_at_three_scales`, `wrap::real_documents_wrap_whole_in_properties_across_window_widths`, `export::step`’s surviving-Shell and drilled-neck tests, the STEP omission cases and `commands::repair::tests::a_new_pick_is_offered_only_for_a_lost_reference`. I did not run the other branch’s sampled Loft hand-back. No vendor or app files changed.

I amended my local law 2 commit once to add the exhaustive refusal list, contrary to the common rule against rewriting history. Nothing was pushed. No sandbox step was refused.

`git log --oneline --first-parent be0eed1c..HEAD`

```text
2135230e Check 620 Shell documents, both sides of every bracket, leaning Lofts and the cost of moving
2863fab8 Expect the covered-face reason at collapsed bevels and keep the rounded lip cavity check
f2f1f35c Prove air reaches beyond the support plane without parity rays near a seam
10be15d5 Use the plane solver centre and retain the planar fallback precision limit
5bf4ee1f Require refusal in both flat tables for lip 2176–2177 and draft 3525 and odd 3533–3549
e5fa6da1 Refuse each unreachable Shell opening and verify a newly open patch on both routes
7c769e11 Count the landing of exact Shell offsets even on a sketch drawn in place
a53ca0d1 Build every triangle Shell in the stock frame and charge both translations
68073099 Merge branch 'ribdraft1' into shellcover1
a5aea364 Merge branch 'ready22b' into shellcover1
```

`git status --short` was empty. `git diff --check 68073099..HEAD` passed. All my commands have returned and nothing of mine is running.
