# `shellcover1` stage 4, the repair after review DQ (`83a1d926`): the engineer's report (Codex)

Saved by the architect from the engineer's folder as written (`report4.md`; the Codex engineer of `shellcover1`, a resume, sandbox on, 2026-12-22 18:34 to 19:25). Its tables, probes and logs are in `shellcover1-stage4-evidence/` (its folder `s4/`; files over 300 KB left out and named in `left-out.txt`). The message it answers is `shellcover1-stage4-message.md`.

---

The four Loft refusals were caused by the order of the checks. The difference left the entire picked cap on triangles that did not close. The repair checks closure before attributing the failure to the pick. All four now give the base’s closure sentence. The other 56 Loft builds kept their volumes. Of 253 previously covered corpus rows, **251 still say covered with closed triangles, zero say covered with unclosed triangles**, and two more cases of the Loft fault now say the walls do not close. All requested engine, model and volume runs passed.

## 1. Before the repair

On `2a7ca175` I instrumented the existing checks without changing their decisions. I built the three-section XZ Loft with the scaled [3, 40, 2] pick on +Y using `mesh_only()`. All four stocks had 26 triangles. All four used difference. V5 let them through. The direct builders’ flag was not involved.

| Scale | Wall mm | Result triangles | Closed | Pick / remaining cap mm² | Widest gap mm |
|---:|---:|---:|---|---:|---:|
| 1 | 1.1 | 40 | No | 450 / 450 | 0 |
| 1 | 1.6 | 38 | No | 450 / 450 | 0 |
| 2 | 2.2 | 40 | No | 1800 / 1800 | 0 |
| 2 | 3.2 | 38 | No | 1800 / 1800 | 0 |

The aperture check found three stock triangles and three cap triangles, zero outward reach and no gap at ε = 1e−8 mm. It returned covered before `check_volume` could report the open boundary. Calling that check independently on each same mesh returned “The shell walls do not close. Change the thickness or choose another opening.” At scale 1, wall 1.2 produced 822 closed triangles and only 102.952315 mm² of cap.

I get **2952.234127 mm³** at 1.1 from the formula in `flat_shell`, differing from 2952.106667 in the brief. I integrated 4(8 + 0.175y − t√(1 + 0.175²))(4 + 0.0875y − t√(1 + 0.0875²)) from t to 40 and subtracted that cavity from the t = 0 stock. The mouths are 27.766567 × 12.791594 mm at 1.1 and 26.751370 × 11.787773 mm at 1.6. Both dimensions double at scale 2. The discrepancy does not affect the diagnosis. See `s4/sweep.log`, `s4/hand.log` and `s4/sweep.tsv`.

## 2. Repair and files changed

- `crates/engine/src/mesh_engine.rs` checks the oriented boundary before aperture, then checks material removed. This covers direct, difference and sampled results.
- `crates/engine/src/shell.rs` shares the original closure sentence and leaves the volume calculation after those checks.
- `crates/engine/src/exact/recipe.rs` checks the kernel’s own Shell triangles before testing its picks. The tessellator shares edge samples but does not certify the engine’s oriented-boundary test. An unclosed result fails the exact attempt with the closure sentence and `Approximation::Triangles`. The triangle route remains available. In a probe I removed one triangle from a copy of a closed 28-triangle result. The 27-triangle result failed closure. The fallback built 14752 mm³ and reported “the exact surface failed its triangle check”. Restored, the same box built exact at 14752 mm³. This was an injected failure. I found no natural exact example in the covered rows.
- `crates/engine/src/shell/direct/cells.rs` finishes triangulating when air exists but misses a pick. Previously it set the flag and returned no body.
- `crates/engine/src/shell/direct/mod.rs` checks cancellation and requires a completed, closed body before accepting either builder’s covered flag. A convex inset can lose a picked plane before pairing finishes. Missing or unclosed output now gets the closure sentence. Unsupported construction keeps its fallback.
- `crates/model/tests/shell_documents/cover.rs` adds the four Loft cells and a closed L with a 3 mm arm and two 2 mm walls. The L must still say “A picked face is still covered. Try a thinner wall or choose another opening.”

## 3. Test and take-out

`cover::unclosed_loft_and_closed_short_arm_have_distinct_refusals` failed before repair, passed with it, failed on all four Loft cells with just the repair removed, and passed after restoration. The L held throughout. The panic at `cover.rs:501` in `s4/out.log` included this line.

```text
Loft scale 1 wall 1.1: A picked face is still covered. Try a thinner wall or choose another opening.
```

## 4. Covered rows and pairs

`s4/pairs.tsv` lists the hand condition, base `f2009a8f`, old head `2a7ca175`, repaired head `83a1d926` and triangle counts with measured closure per attempt. I counted each table row once across stages 2 and 3, retaining separate engine, model and DQ executions. The two DQ window recipes were rebuilt through model commands alone.

| Corpus | Previously covered | Covered, closed | Covered, unclosed | Now closure refusal |
|---|---:|---:|---:|---:|
| 620 documents and 220 bracket samples | 126 | 126 | 0 | 0 |
| shell_flat | 44 | 44 | 0 | 0 |
| shell_documents flat tables | 44 | 44 | 0 | 0 |
| DQ probe | 37 | 35 | 0 | 2 |
| DQ pocket documents | 2 | 2 | 0 | 0 |
| Total | 253 | 251 | 0 | 2 |

On the base, 113 built on triangles, 116 failed the walls-and-cavity check, 21 said the body could not be hollowed and three said the walls did not close. Only two of those 253 had a mouth open by hand. DQ’s `cyl_diagPPP_1e6` and `cyl_diagNPN_1e6` have a 12 mm inner radius. Each gave unclosed meshes of 45166, 52265 and 45166 triangles on successive attempts. Both now give the base closure sentence. The third base closure refusal, the L at (0, 1e8), now has 280 closed triangles and a genuinely covered arm.

The remaining covered rows lose the mouth to overlapping walls. For the lip, 20g − c − √2t is nonpositive. For the drafted second opening, 3 − c − t√(1 + (c/4)²) is nonpositive. The arm, pocket rims, thin lip and boss have width at most twice the wall. All 251 covered decisions had closed direct results. Including the separate Loft sweep, six wrong diagnoses were corrected. No such pair remains in the replay. Building those unclosed differences remains open.

## Runs

Starts from `date`, 2026-12-22 PST. Columns are start, run, exit, elapsed seconds and counts. Cargo ran release, offline, serially in the foreground with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. Probes used bounded loops and `build_within` with 120 CPU seconds. Commands and logs are in `s4/`.

```text
18:34:51 measure       101    7  0 rows, probe compile failed
18:35:07 sweep           0    5  60 rows, 56 built, 4 covered
18:36:53 before        101    6  1 failed, 4 Loft cells
18:37:23 first           0   10  7 passed
18:38:14 out           101    6  1 failed, 4 Loft cells
18:38:21 restored        0    5  1 passed
18:39:07 fixed           0   17  251 preliminary rows
18:39:25 prev            0   17  251 preliminary rows
18:39:43 base            0   67  251 preliminary rows
18:40:55 hand            0    0  4 Loft figures
18:40:56 repaired        0   23  251 corrected rows
18:41:20 old             0   15  251 corrected rows
18:41:36 original        0   63  251 corrected rows
18:42:40 audit           0    0  251 pairs
18:42:40 after           0   15  60 rows, 56 built, 4 closure refusals
18:42:56 engine          0 1621  555 passed
18:43:33 compareSweep    0    0  60 pairs
19:09:58 model           0  486  30 shell_documents, 3 shell_walls, 19 chamfer_runs passed
19:18:04 round           0   80  every_tracked_part_round_trips passed
19:19:24 volumes         0  166  39 matched, 0 skipped
19:22:16 windowBase      0   18  2 model builds
19:22:35 windowPrev      0   17  2 model refusals
19:22:53 windowFixed     0    7  2 closed covered refusals
19:23:12 missing         0    6  1 injected exact failure, fallback passed
19:23:18 intact          0    5  1 exact control passed
19:23:32 allPairs        0    0  253 pairs
```

The first probe assumed `Document` supported cloning. I used its JSON round trip instead. The preliminary replay used build ordinals as cell IDs, selecting ten adjacent model rows because some earlier sketches never built. I corrected the IDs and reran all three trees. Only the corrected comparisons enter the counts.

No app tests, window, demo, full model suite or separate kernel suites ran. The reviewer still needs to run the actual `wall_sweep`, `mass_properties::` and `export::` tests. No app or vendor edits, sandbox refusals or history rewrites.

## Branch

```text
83a1d926 Require closed Shell triangles before attributing failure to a covered pick
111d2019 Distinguish the unclosed Loft difference from a covered arm on closed walls
```

`git diff --check 2a7ca175..HEAD` passed. `git status --short` was empty. All temporary changes were restored. All my commands have returned and nothing of mine is running.

