# `mitrefall1` stage 1, the measurement of a stepped Shell where the cutter declines (trial commits up to `8eacb9c4` on the branch `mitrefall1`; nothing merges from it): the engineer's report (Codex)

Saved by the architect from the engineer's folder as written (`report-m1.md`; the Codex engineer of `ribdraft1`, a resume, sandbox on, 2026-12-22 16:24 to 18:45). Its tables and programs are in `mitrefall1-stage1-evidence/` (files over 300 KB left out: `m-changes.tsv`, `m-matrix.tsv`, `m-paired.tsv`). The message it answers is `mitrefall1-stage1-message.md`.

---

**I recommend A plus B for stage 2, with a separate ruling on six exact misses.** F1 and F2 cross the extension of a face. Testing the moving face itself recovers all 18 builds. F3–F8 involve a change of neighbours, a tolerance limit or a corner with four planes. Across 1,125 measured entries, A moves 138 to the cutter, all within step. B refuses 475 unverified erosion results, including 444 misses and nine good builds of three documents. C keeps those bodies but suppresses both figures on all 475. Neither policy catches the six exact misses. These are local trials only.

## 1. Replay

[m-replays.tsv](m-replays.tsv) gives all 22 saved documents × three entries × four versions, including the refusal sentences, plane figures, raw and written volume and area, steps and signed misses. On da7092df, 12 of 66 were within step, 33 outside and 21 refused.

| Case | First decline in main’s shell/mitres.rs | Main within / outside / refused | Result under A |
|---|---|---:|---|
| F1 separate steps | 223, crosses a plane | 0 / 6 / 3 | 9 within |
| F2 one equal top open | 220, starts coplanar and separates | 0 / 6 / 3 | 9 within |
| F3 narrow boss fills | 223 | 0 / 9 / 0 | unchanged |
| F4 Rib fills | 223 | 0 / 6 / 6 | unchanged |
| F5 pocket neck closes | 223 | 0 / 6 / 3 | unchanged |
| F6 boss bevel disappears | 223 | 6 / 0 / 0 | unchanged |
| F7 bevel threshold | 223 on preview | 4 / 0 / 2 | unchanged |
| F8 flush boss and pyramid | 220 on preview | 2 / 0 / 4 | now reaches 193 |

F1 at 1 mm writes 16306.588 mm³ and 32893.414 mm² against 16307.987579 and 32895.982276, short by 1,399.58 and 2,568.28 steps. F6’s raw volumes are short by 8.235 and 15.442 mm³. Its existing Chamfer step of 100 covers the written misses.

## 2. Class and arithmetic

[m-matrix.tsv](m-matrix.tsv) contains 4,512 planned entries. [m-counts.tsv](m-counts.tsv) splits them by entry, path, final route, outcome and covered opening. [m-outside.tsv](m-outside.tsv) lists all 949 out-of-step results across versions. [m-unmeasured.tsv](m-unmeasured.tsv) identifies the gaps.

The 354 generated documents use 160 × 140 × 40 stock, ±2°, ±5°, ±15° and ±30° Draft, a Loft to 144 × 126, and an XZ trapezoid extruded across Y. Each has layouts for a Rib, touching bosses, equal tops with one open, two pockets and a Rib, four unequal features, and a boss on a pocket floor. Six inward slopes also have a flush boss. Walls are 0.05 mm and each closure thickness minus 0.05, at closure and plus 0.05. The 22 replays are additional. Each asks new, for_command and mesh_only through build_within with 120 CPU seconds.

The program is crates/model/tests/mitre_measure.rs. It uses the reviewer’s document helpers and plane integrals for the replays. For an inset u, each stock width is W − 2u√(1+k²) − 2kz with its own slope k. Integrate the product to H − u and use slant lengths for the sides. Shrink positive steps by 2u, expand pockets by 2u, unite touching footprints, remove filled branches and count merged pockets once. An open roof gains u in height. Subtract inner volume and add both skins less twice the inner mouths. For a flush boss the extra triangular section has base u(1+k−√(1+k²)) and height base/k, ending where the shifted slope meets the vertical wall. The hand calculation reads no triangles.

| Version | Within | Outside | Refused | Both figures withheld | Exact / triangles returned |
|---|---:|---:|---:|---:|---:|
| Main | 303 | 487 | 335 | 0 | 62 / 728 |
| A | 425 | 450 | 250 | 0 | 62 / 813 |
| B | 394 | 6 | 725 | 0 | 62 / 338 |
| C | 394 | 6 | 250 | 475 | 62 / 813 |

Each version has three missing entries. The baseline process received SIGKILL on draft-2_four_3 after 534 results and 715 CPU seconds. The cause is unknown. I resumed at the next document and excluded that document on all trials. No sandbox denial was reported.

Main traced 240 cutter calls, 254 declines at 220 and 616 at 223. A, B and C traced 378 cutter calls, 65 declines at 193, 322 at 223 and 345 at 241, where face triangulation failed. The other 15 per version bypassed the cutter. A path can describe a preview followed by an exact answer. The result column gives the final route.

## 3. Trial A

At the instant a corner meets a moving plane, A projects the moving boundary rings into that plane and tests parity, including holes and disconnected patches. Contact with an edge still counts. The skew-edge and closure checks remain. [m-rescued.tsv](m-rescued.tsv) shows 85 refusals, 37 misses and 16 already passing entries now on the cutter. All 303 previously passing entries still pass.

## 4. Trials B and C

Both start from A. A nonconvex stock with oblique normals can have a remote tangent plane truncate a local re-entrant mitre. The decline line alone cannot certify erosion. Of the returned triangle erosions, 219/234 after line 223, 204/210 after 241 and 21/31 after 193 missed. B refuses all three groups after ordinary verification. Convex and orthogonal stock are exempt.

C adds the input box volume plus absolute built volume as volume doubt. With box diagonal D and N input triangles, it adds 2ND² plus built area as area doubt. The intended shell lies inside the box on at most 2N original or shifted planes. Each plane section fits in a disk of diameter D, even when disconnected. These bounds held every measured miss but made both quantities unreadable. [m-outcomes.tsv](m-outcomes.tsv), [m-changes.tsv](m-changes.tsv) and [m-lost.tsv](m-lost.tsv) give the breakdown.

Of 31 passing readings lost under either policy, 16 had raw misses over 0.001 and six matched a sealed body with a covered opening. Nine were good on both raw figures and opening feasibility, all three entries of wedge_one_4.05, wedge_touch_4 and wedge_touch_4.05. Across 60 covered entries, main and A returned 33, B refused all and C retained 33 without figures. Those 33 need the opening check in shellcover1. I did not merge it.

## 5. Paired controls

[m-paired.tsv](m-paired.tsv) compares 23,291 engine calls, 10,028 model calls and 218 tracked calls per version by test and ordinal. All figures, steps, final routes and refusal sentences matched. [m-paired-delta.tsv](m-paired-delta.tsv) gives the 200 internal decline changes per trial with hand figures or no cavity. All remained refusals. [m-shells.tsv](m-shells.tsv) covers 109 Shell documents among 1,348 tracked parts. All 109 normal builds were exact. Mesh-only built three and refused 106 throughout.

## 6. F7, F8 and the exact route

No trial recovers the refused F7 or F8 builds. F7 leaves 5.86 × 10⁻⁹ mm of bevel below the 10⁻⁸ contact tolerance. It needs a consistent, bounded treatment of near-redundant bevels. F8 needs a common intersection check for a concurrent pyramid apex and a split into distinct corners for the flush boss. Exact answers already recover both F7 documents and the pyramid on two entries each.

**Separate exact fault.** [m-exact.tsv](m-exact.tsv) and [m-flush.tsv](m-flush.tsv) show new and for_command missing on Loft at 0.05 and 3.95 mm and wedge at 0.05 mm. Written volumes exceed the planes by 994, 127 and 1,210 steps respectively. Unshelled controls agree. On the 0.05 Loft the displayed inner seam ends at (71.950000, −3.95, 39.995049) on one side and (71.959010, 3.95, 39.950000) on the other. Each end needs both intersections. Even the 3.95 wedge with correct exact figures has an asymmetric display and a different triangle integral.

crates/engine/src/exact.rs:380–397 and 753 takes the worker’s volume and face areas. The vendor path is csg_brep_model/src/ops.rs:876–915 through shell_brep_simple and verification. The discrepancy reaches the engine from that path. I did not isolate offset construction from integration or tessellation inside the kernel. No vendor change.

## 7. Recommendation and runs

Use A plus B pending a topology-aware cutter. It gains 91 usable within-step readings net over main, loses nine demonstrably good builds, and avoids returning known bad walls with blank figures. Keep the exact cases open under N-109. The table supports this policy on the measured class only.

[m-runs.tsv](m-runs.tsv) records every timed run with date, command, exit, seconds and output counts. Starts below are PST on 2026-12-22. All exited 0 except base_probe, exit 101. Each paired engine run passed 16 tests and each model run passed 47. The clean model run passed 25.

| Run | Start | Seconds | Count |
|---|---|---:|---:|
| clean_engine | 16:24:53 | 934 | 16 |
| clean_docs | 16:40:27 | 284 | 25 |
| manifest | 16:45:15 | 1 | 1,348 |
| base_probe | 16:45:17 | 781 | 534 |
| rest_probe | 16:58:33 | 247 | 471 |
| base_track | 17:02:40 | 52 | 218 |
| base_engine | 17:03:32 | 940 | 16 |
| base_model | 17:19:12 | 331 | 47 |
| flush | 17:24:47 | 11 | 8 |
| A_probe / track | 17:24:58 / 17:30:40 | 342 / 40 | 1,005 / 218 |
| A_engine / model | 17:31:20 / 17:46:09 | 889 / 297 | 16 / 47 |
| B_probe / track | 17:51:10 / 17:55:57 | 287 / 36 | 1,005 / 218 |
| B_engine / model | 17:56:33 / 18:11:16 | 883 / 296 | 16 / 47 |
| C_probe / track | 18:16:21 / 18:22:08 | 347 / 51 | 1,005 / 218 |
| C_engine / model | 18:22:59 / 18:36:40 | 820 / 290 | 16 / 47 |
| Pocket main / A / B / C | 18:41:35 / 18:41:58 / 18:42:19 / 18:42:38 | 22 / 20 / 19 / 20 | 120 each |
| pairs / verify | 18:43:04 / 18:43:04 | 0 / 1 | 4,512 / 33,537 |

Intermediate analysis runs are in the ledger. Cargo ran release and offline, one foreground command at a time with both thread limits set to four. Probes had a 3,600 CPU-second limit. No app, demos or unrelated suites ran under this measurement brief. No process listing, load or priority operation was attempted. All my commands have finished.

`git log --oneline --first-parent da7092df..HEAD`

```
8eacb9c4 Trial supplement: measure a boss on the floor of a pocket at each stock and fill
67d11c64 Trial C: carry a box and section bound instead of refusing unverified erosion
e7bcc218 Trial B: refuse unverified oblique concave erosion after normal acceptance
44379c50 Trial A: intersect each moving corner with finite face rings
41323e75 Trial diagnostic: integrate exact flush faces before and after Shell
c2594349 Trial baseline: resume beyond the terminated four-step evaluation
cce75f9b Trial baseline: trace cutter exits and compare generated steps with plane integrals
```

`git status --short` was empty. `git diff --check da7092df..HEAD` passed.
