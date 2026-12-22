# `ribdraft1` stage 2: a wall as thick as asked beside a step (branch `ribdraft1`, head `c981bf7a`, three commits on `main` `e411f75b`). The engineer's report (Codex, sandbox on), 2026-12-22

Saved by the architect at its end (the same Codex engineer by a resume, 08:48 to 09:30), verbatim from its `report2.md`; its last message is the same text. Its tables are in `ribdraft1-stage2-evidence/` beside this note, all but `flat2.tsv` (1.7 MB: 9,340 readings of the `shell_flat` tests, every one unchanged). The message it answers is `ribdraft1-stage2-message.md` (decision N-679).

---

**All 600 document rows now build and agree with the planes.** In `wall_layers`, the new cutter intersects the three planes incident at each corner, moves kept faces inward by the wall and leaves opening planes fixed. A distant slope no longer bevels the Rib foot. The 0.5 mm example now writes **8007.189 mm³ and 32168.791 mm²**. The repair corrects 242 written misses, 22 further raw misses and 54 refusals. All 282 previously passing rows keep their written figures and steps. The existing flat tables and tracked Shells show no change.

## 1. What stayed put

- [flat2.tsv](flat2.tsv) compares 9,340 successful readings from the engine’s eight `shell_flat` tests. Every raw volume and area matched exactly. Convex stock stays on its existing construction.
- [tracked2.tsv](tracked2.tsv) compares the Shell feature in each of 109 tracked documents. All 109 normal builds were exact with identical volumes and areas. The additional mesh-only probe gave three builds and 106 refusals, all unchanged, including the refusal messages. The tracked-file round-trip test passed. The volume gate compared 39 bodies, skipped zero and matched all 39.
- [moved2.tsv](moved2.tsv) lists all 74 previously passing rows of the new table whose raw values changed, with before, after and by planes. The largest changes were 0.000020022 mm³ and 0.000000840 mm². No written value or step changed in those 74.

## 2. The class

[steps.tsv](steps.tsv) has all 600 rows. The new test file is `crates/model/tests/shell_documents/steps.rs`, registered in `main.rs`. It builds tagged documents for each stock × XZ Rib, YZ Rib, extruded boss or cut pocket × 0.05, 0.5, 1, 2 or 5 mm × one or two openings × `new`, `for_command` or `mesh_only`. Every build asks `build_within` for 120 CPU seconds. The bottom opens first, then the step roof or the annulus around the pocket.

| Stock | Passed before | Written miss | Raw miss only | Refused | Passed after |
|---|---:|---:|---:|---:|---:|
| Inward Draft | 0 | 99 | 0 | 21 | 120 |
| Outward Draft | 0 | 108 | 0 | 12 | 120 |
| Rectangular Loft | 80 | 34 | 0 | 6 | 120 |
| 8 mm Chamfer | 104 | 0 | 6 | 10 | 120 |
| 1 mm Chamfer | 98 | 1 | 16 | 5 | 120 |

The test integrates the quadratic sections of each closed skin by the prismoidal rule, sums the sloping trapezoids, adds or subtracts the step and removes both copies of each aperture. It reads no triangles. The Loft uses similar 80 × 60 and 72 × 54 rectangles so corresponding corners match. I added the 1 mm Chamfer after finding a pocket error when its bevel disappeared. The cutter discards a supporting bevel only when its two neighbours’ shifted half-spaces prove it redundant.

The existing checker requires both raw values within 10⁻⁶ relative and both written values within one step. The largest final raw errors were below 2.5 × 10⁻¹⁰ mm³ and 3 × 10⁻¹¹ mm². The [original 24](orig2.tsv) and [additional 90](more2.tsv) all missed a written step before and pass now. Final answers comprise 208 exact and 392 triangle builds.

**Limit.** The new construction needs closed face loops and resolvable three-plane corners. It checks for crossings during the inset. If it cannot establish the offset, including when a neck splits, the older erosion remains available. The table exercises the new cutter on every row. It does not establish the same guarantee for every topology change handled by the older erosion.

## 3. The six refusals

[six2.tsv](six2.tsv) shows all six outward Draft, XZ Rib, 2 mm rows built on triangles. The new cutter keeps the sides sloping to the open bottom and the Rib walls vertical down to the shoulder. It avoids the old sweep’s straight strip at the mouth and flare at the foot.

| Openings | Volume mm³ | Area mm² |
|---:|---:|---:|
| 1 | 32637.896163296 | 33198.633122573 |
| 2 | 32381.896163296 | 33038.633122573 |

## 4. Other offsets

[other.tsv](other.tsv) records six tagged documents with the path observed during construction. All agree with the planes.

- `direct/convex.rs` intersects all shifted supporting half-spaces, including for the closed reference used by verification. The Draft and vertical Chamfer controls pass. Every face is a global support on convex stock.
- `direct/cells.rs` tests the wall cube against occupied cells on three axes. The L and T pass. All their face directions belong to that same orthogonal frame.
- `shell.rs::block_cavity` uses six bounds only after proving the rectangular block. The rectangular Loft open on top and right passes. `prism` uses the stock normals to find an axis and offsets the section by adjacent edges. The Loft with only the top open passes.

I found no other body-wide normal hull used to sweep a wall in these files. Span checks and opening selection do not construct offsets.

## 5. Cost

[steps.tsv](steps.tsv) counts Shell’s triangle construction, including previews of exact answers. The counts exclude making the input features. Before, each Shell used 20–46 erosion tools plus one cavity subtraction, 8–14 points for the dual hull and 36–72 per swept triangle hull. After, each uses one cavity subtraction and zero hull points.

| Across 600 rows | Before | After |
|---|---:|---:|
| Boolean tools | 20,985 | 600 |
| Dual hull points | 6,960 | 0 |
| Sweep hull points | 931,680 | 0 |
| Whole engine crate CPU seconds | 1,458.74 | 1,491.14 |

CPU is user plus system for the complete Cargo command including compilation. It increased 32.40 seconds in this pair of runs. Both passed 529 tests in 55 result lines.

## Take-outs and runs

All three panics were at `crates/engine/tests/shell_flat/table.rs:30:9`.

- Repair removed, `out2` — `Inward RibXZ wall=0.05 both=false route=0 raw volume 811.3472687921268 expected 811.3495857587259`
- Requiring twice the bevel clearance before dropping it, `late_bevel` — `FineChamfer Pocket wall=2 both=false route=0 raw volume 32347.529003981017 expected 32364`
- Moving the opening inward in the first trial, `wrong_cap` — `Inward RibXZ wall=0.05 both=false route=0 raw volume 1050.6392864363443 expected 811.3495857587259`

Restored and green. [runs2.tsv](runs2.tsv) gives commands and starts from `date` on 2026-12-22 PST. Times are whole seconds. Measurement runs logged every result including failures. Exit 101 marks a failing test.

| Start | Run | Exit | Seconds | Count |
|---|---|---:|---:|---|
| 08:48:07 | engine_before | 0 | 706 | 529 passed |
| 09:00:00 | red | 101 | 2 | 1 failed |
| 09:00:02 | rows_before | 0 | 86 | 480 rows |
| 09:01:28 | flat_before | 0 | 25 | 8 passed, 9,340 readings |
| 09:01:53 | tracked_before | 0 | 35 | 218 results |
| 09:02:33 | parse_before | 0 | 0 | 480 rows |
| 09:02:34 | trial | 0 | 18 | 480 passed |
| 09:03:18 | wrong_cap | 101 | 5 | 1 failed |
| 09:03:44 | vanish | 101 | 6 | 1 failed, disappearing bevel |
| 09:04:47 | rows_base | 0 | 168 | 600 rows |
| 09:07:35 | parse_base | 0 | 0 | 600 rows |
| 09:07:40 | trial2 | 0 | 34 | 600 passed |
| 09:08:19 | rows_after | 0 | 34 | 600 rows |
| 09:08:53 | flat_after | 0 | 35 | 8 passed, 9,340 readings |
| 09:09:28 | tracked_after | 0 | 58 | 218 results |
| 09:10:26 | parse_after | 0 | 1 | 600 rows |
| 09:10:27 | compare2 | 0 | 0 | 3 tables |
| 09:10:30 | other | 0 | 47 | 6 controls passed |
| 09:11:40 | out2 | 101 | 15 | 1 failed |
| 09:11:55 | late_bevel | 101 | 47 | 1 failed |
| 09:12:42 | model2 | 0 | 26 | 11 shell_documents, 3 shell_walls passed |
| 09:13:08 | files2 | 0 | 25 | 1 passed |
| 09:13:33 | volumes2 | 0 | 110 | 39 matched |
| 09:15:23 | engine_after | 0 | 774 | 529 passed |
| 09:28:27 | summary2 | 0 | 1 | 600 rows audited |

No app, window, app tests or demos, as requested. I found no app test reading a Shell figure on this combination of slope and step. The nearest are `mass_properties::about::interpolated_lofts_and_exact_twins` and `wall_sweep` on unstepped Lofts. `review_bq_saved_files` checks a refusal. No changes under `app/` or `vendor/`. No process, load or priority probes. All foreground runs exited and nothing of mine is running.

`git log --oneline main..HEAD`

```text
c981bf7a Build nonconvex Shell cutters from incident planes and trim vanished bevels
6708cc32 Exercise the pocket wall when the stock bevel disappears at the inset
8d63b73d Check Shell volume and area at steps on drafted, lofted and chamfered documents
```

`git status --short` was empty. `git diff --check e411f75b..HEAD` passed. The report, tables and measurement scripts are in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/ribdraft1/`.
