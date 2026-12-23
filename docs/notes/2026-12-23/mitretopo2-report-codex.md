# `mitretopo2`, stage 2 (the cutter's repair: a flat body's Shell where inset faces split, meet or disappear; branch `mitretopo2` `bc23d1ec` on `28e2667e`): the engineer's report (Codex), 2026-12-23

Saved by the architect from the engineer's `report-t2.md` as written (the Codex engineer of `mitretopo1`, a resume, sandbox on, 2026-12-23 01:52 to 04:52). The tables it names are in `mitretopo2-evidence/`. The architect's reading is decision N-739.

---

**1,216 within step, six outside and 62 refused on 1,284 entries.** All 724 recoveries match their plane integrals. At unit scale at the origin no rotation or mirror changed built versus refused. Combined changes of scale and placement do move entries, and the zero-miss target does not hold. In particular, 93 wrong areas at 100 km already build on `28e2667e`. I kept those readings under N-727’s bit-for-bit rule and measured their correction separately.

## 1. Repair

The cutter works in a frame from a supporting face and an edge. A matches the rectangular stock, shoulder holes, caps and signed step heights. It drops filled sections and joins pocket exclusions only at equal depth with a common span. B splits the two ends of a flush seam, or keeps an apex when four distinct planes concur before and after the move. C checks the surviving prism section against finite edge strips, or clips the two flanks of a separating V notch independently. D drops a bevel only when two adjoining supports imply its shifted bound and checks the resulting vertices. The original contact tolerance stays at 1e-8 mm.

A distant placement can round a filled step into two faces. For a verified section or apex the engine can subtract before the rigid moves, with the same triangle indices for the picks. A T exposed two nearly parallel pieces of one panel that looked like a four-plane corner. The last two commits reject that interpretation and prevent an ordinary unplaced cavity from overriding a decline. Law M still governs other stock.

## 2. Plane table

| Set | Within | Outside | Refused |
|---|---:|---:|---:|
| Matrix | 1,060 | 6 | 62 |
| Review item 2 | 30 | 0 | 0 |
| Review item 4 | 90 | 0 | 0 |
| Additional notches | 36 | 0 | 0 |
| Total | 1,216 | 6 | 62 |

The base was 492 / 6 / 786. The lists generate documents for new, command and mesh-only entry. The tests integrate the sections from dimensions and subtract the opening areas twice. Maximum absolute raw misses on the 724 recoveries were 8.88e-10 mm³ and 8.74e-11 mm². See `t2-entries.tsv`, `t2-classes.tsv` and `t2-recovered.tsv`.

## 3. Turned stock

I crossed 13 orientations (identity, 17°, 45° and 90° about X, Y and Z, and three base-plane mirrors) with scales 0.1, 1 and 10 and X offsets 0, 1 and 100 km. I moved the stock and picks before Shell. In the tables, axes are 0, 1, 2 and −1° denotes reflection.

**The 150,228 readings span two revisions.** The complete sweep on `91de62878` gave 134,695 within, 440 outside and 15,093 refused. After the T fix I repeated 70,824, including all F7 and F8 combinations and the 17 individual variations of every prior refusal. The replay gave 60,976 within, 185 outside and 9,663 refused. In the combined record 79,404 readings remain from the first sweep. See `t2-all.tsv`, `t2-replays.tsv`, `t2-replay-diff.tsv` and the version column in `t2-final.tsv`.

The combined totals are 133,513 within, 438 outside and 16,277 refused. Of 9,187 changes in build status, 7,800 scale the wall below 0.05 mm, 1,300 lose corner verification, five fail closure and 82 F7 placements build where the unturned triangle entry refuses. Of the 438 misses, 342 are exact (290 flush and 52 scaled F7). The 96 triangle misses are the 93 below and three on the single-chamfer T at wall 1.5, Y 45°, scale 0.1 and 100 km. All 96 match the base. Of 100,296 positions paired to the base, no old return changed and no new miss appeared. The 106 misses without a base pair are exact Loft flush readings. See `t2-final-classes.tsv`, `t2-final-moves.tsv`, `t2-final-outside.tsv` and `t2-old-build-changes.tsv`.

On the 786 originally refused entries, the 91,962 combined readings gave 84,190 within, 93 outside and 7,679 refused. All 93 misses were already written on the base, on Z 90°, scale 0.1, X 100 km. For example, `wedge_touch_4` writes 843.955 mm² against 840.114675 by planes. A 0.8 mm feature at a 0.4 mm wall retains two faces. The initial construction added 137 misses. Subtracting before placement fixed all 137. See `t2-cross-outside.tsv` and `t2-cross-repaired.tsv`.

The separate experiment `t2-unmerged.diff` against `91de62878` checks a surviving edge within twice the placement rounding against the intact section. It corrected exactly those 93 old readings and gave 28,099 within, zero outside and 2,555 refused on 30,654 far cases. It is outside the branch because it changes existing builds. See `t2-alternate-paired.tsv`.

## 4. Matrix tests

The four affected tests now count the new outcomes. The six named exact misses and the baseline count line in `loft_and_wedge` are untouched. The test adds 122 recovered readings separately. The six are new and command on `loft_flush_0.05`, `loft_flush_3.95` and `wedge_flush_0.05`. No kernel change or merge from another branch.

## 5. Late refusal

The stage 1 translation alone now recentres and builds. `topo_far.rs` uses a 12,000,000 mm long wedge with a filled boss and no opening. With only the post-check removed, `topo_far.rs:42` panicked with “far erosion published at 4885217226467628000 mm³”. Restored, it refuses after closure.

## 6. F7 queue

The smaller stock is `f7_pocket_1.707106771186548`, an 80 × 60 × 40 mm box with a 1 mm vertical bevel at +X,+Y, a centred 24 × 16 × 12 pocket and the bottom open. Stock volume is 187,372 mm³. For wall t = 1/(2 − √2) − 1e-8, put x = 40 − t, y = 30 − t, z = 20 − t and h = 1 − (2 − √2)t = 5.8578643e-9 mm. The cutter has (x,y−h,z), (x−h,y,z), (x,y−h,−20) and (x−h,y,−20). The first and fourth disappear by the full 8.28427e-9 mm edge length. The stage 1 forced difference returned 27810.0586379171 mm³ against 27810.0586308442. See the 22 preserved probes in `t2-short-edge.tsv`.

The loss is present at evaluator mesh output for Boolean Difference, before display. `csg_graph/src/eval.rs:760` calls `cad::difference`, then `csg_cad/src/bool3.rs` calls `mesh_boolean_with`. Its coincidence distance at 40 mm is 4e-8 mm. I did not isolate a particular weld or cleanup operation. Neither F7 triangle entry is published at the original size.

## 7. Take-outs

Each removal ran alone and was restored. `t2-lost.tsv` names the lost entries. D’s six are also in C. `t2-panics.tsv` has the panic text.

| Removed | Red witness |
|---|---|
| A | 636 lost, `main.rs:22` refused `f3_2.5 new` |
| B | 61 lost, `main.rs:22` refused `draft30_flush_3.95 mesh` |
| C | 27 lost, `main.rs:22` refused `L_1chamfer_w8.5 new` |
| D | 6 lost, `main.rs:22` refused `U_1chamfer_w4 new` |
| A equal depth | `main.rs:119` published 41285.1700423285 mm³ for 12 and 10 mm pockets |
| B concurrence | `mitres.rs:578` chose [0, 1, 2] at half-width 19 |
| C closed sides | `main.rs:118` open-back U reached the wrong wall diagnostic |
| D support bound | `mitres.rs:608` discarded a 6 mm leg at wall 8.5 |

These lines are on the first tested revision. The model lines are in `topo_sections`. The B and D predicates failed unit tests while subsequent checks still protected the documents. The late take-out is in item 5. The added T test was red at `turns.rs:119` with 237.56386318009467 mm² against 215.3166190488. Restricting the placement retry alone was insufficient. Checking for distinct directions fixed it.

## 8. Controls, cost and runs

At `91de62878`, all 34,211 pairs matched in figures, steps, errors, routes and sentences. These include the requested 33,537 plus 22 engine and 652 model additions on this base. The totals were 23,313 engine, 10,680 model and 218 builds of 109 tracked Shells. See `t2-pairs.tsv`, `t2-controls.tsv`, `t2-diff.tsv` and `t2-tracked.tsv`. Mean thread CPU per fresh build on the twenty controls, five repeats, was 2.486 ms before and 2.407 ms after. On the 724 recoveries it went from 0.816 ms for refusal to 3.258 ms for construction. See `t2-cost.tsv` and `t2-cpu.tsv`.

On `91de62878` the whole engine passed 559 tests, the requested model binaries passed 54, the tracked round-trip passed and volumes matched 39/39. On the final head I repeated the three mitre unit tests, 15 tests across shell_mitres, topo_sections and topo_far, and all 56 source guards. All passed. The timebox did not allow repeating the whole engine, shell_documents, shell_walls, shell_corners, tracked round-trip, volume gate, paired controls, costs or original take-outs after the T fix.

`t2-ledger.tsv` lists starts from date, exits, counts and elapsed and CPU seconds. The early failures were the obsolete translated witness and a test fixture assuming a Chamfer directly under a tag. The later reds were take-outs and the T investigation. Cargo ran release and offline, one foreground command at a time with both thread limits at four. Exact requests used 120 CPU seconds. Probes were CPU-limited.

Changed under `crates/engine/src` were `shell.rs`, `shell/mitres.rs`, `shell/mitres/{placed,layers}.rs` and `shell/mitres/layers/{prism,seam}.rs`. No engine integration test files changed. Under `crates/model/tests` I changed `shell_mitres/main.rs` and added `topo_far.rs` and `topo_sections/{main,parts,transform,turns}.rs`. The seven source guards were seam, clocks, temp_places, sources, new_features, window and demo_lines. No other app tests, app launch, window or demos. No vendor or app edits.

## 9. Changelog

An L with a 16 mm arm, a 2 mm chamfer and an 8.5 mm Shell now builds at 53,960.5 mm³ and Properties writes 54,000 mm³ at a 100 mm³ step. Shell still refuses a filled opening or an inner corner it cannot verify, including the two short F7 bevels on the triangle route.

`git log --oneline 28e2667e..HEAD`

```
bc23d1ec1 Hold the distant two-chamfer T with both bevels intact
59e8e9798 Distinguish a true apex from a split panel and limit placement recovery to proved sections
91de62878 Pin Shell section events, independent plane integrals, placements and late refusal
60b491260 Rebuild verified Shell sections when inset faces split, meet or disappear
```

`git status --short` was empty. All my foreground commands exited. Nothing of mine is still running.
