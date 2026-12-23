# `loftmatch1`, round 8 (the join with the batch `ready22s`: law 1 and law M; branch `loftmatch1` `1bef9ff2` on `28e2667e`): the engineer's report (Opus), 2026-12-23

Saved by the architect from the engineer's hand-back as it arrived (the Opus engineer of rounds 1 to 7, by a message, 2026-12-23 02:21 to 04:59; ruled in decision N-728). Its tables are in its folder, `opus/loftmatch1/r8/` of the session's scratchpad, and are copied beside this note as `loftmatch1-round8-evidence/`. The architect's reading is decision N-739.

---

loftmatch1, round 8 (N-728): the batch is joined. Head is `1bef9ff2e` and the tree is clean. Started 02:21:30 and ended 04:59:14 on 2026-12-23. Worktree: /Users/edwardtan/git/solid-new/.worktrees/new/agyB. All table files are in /private/tmp/claude-501/s/283008210176/scratchpad/opus/loftmatch1/r8/.

**First:**
- **The head has the arm, not arrangement S.** The arm was taken on 4 sweep rows and 2 far rows. It wrote a figure on 2 of them, and both hold their hand figure. On the other 4 the walls held but the build was then refused ("The shell walls do not close"). The sampled branch behind it was taken 0 times.
- **No far row is out of step.** All 1806 far Shells (the whole set) are in step or refused. That includes the 14 rows of N-688 (b) and the three rows of the L lofted to an equal L (N-688 c).
- **Each of my take-outs, taken out alone, now stays green.**
  - The cutter and law 1 take every row before my checks are reached.
  - With the cutter taken out as well, `walls_hold` and the sampled hand-back each go red, so the arm behind the cutter is held.
  - The stack bound is held by no test since law 1, because the stack now runs where the stock is.

## 1. The merge
`846f4e546` is the merge commit of `28e2667e`, resolved as ruled.

**`mesh_engine.rs`:** the batch's early `chamfer_chain` return comes first. My `carried_picks` comes after it on the triangle route, and is handed to `blend_checked`.

**`shell.rs`:**
- **Entry:**
  - The order is `flat_loft`, then `direct::build(...)?`, then the stack.
  - The far refusal for a flat Loft is `if !supported && !direct::resolved(stock_rounding, t)` inside `exact_shell`. It refuses no document a person can make (N-688 a).
  - The batch's `PLANE_TOLERANCE` refusal stays for known flat bodies only.
- **Cavity:**
  - The batch's `mitres::cutter` comes first: a Cavity is the Shell and Erode is the batch's erosion.
  - On a decline, a Loft joined anew (any node, as before) takes my arm: `measured = true`, the erosion, the wall's tag, then `walls_hold`, and the sampled route where the walls do not hold.
  - Anything else takes the batch's path: refused where the rounding is ≤ EPS, else `Unverified`.
  - The planar claim for an erosion is gone: it now returns `(inner, !measured)`.
- **Return:** `Ok(difference(node))`.

**A commit of its own, `1bef9ff2e`:**
- `loft_shells`' helper asks each Shell with `MeshEngine::build_within` and 120 s. The engine's `display_starts` (N-654) was red on the merge with "model/tests/loft_shells.rs::final_answer has an unclassified start".
- The changelog's L bullet is brought up to date.

## 2. The far rows
- **The 17 rows** (`r8_far17.txt`): all in step. The families went to the stack and the Ls to the cutter. Examples:
  - F1 n3 lean 10 Top ×1000, 0.05 mm wall: 157740000 at a step of 10000 (157737392.921 by hand). It read −730000000000.
  - L [36,28,12,10]→[28,30,14,8] lean 10 ×1000, 0.05 mm wall: 203220000 at a step of 10000 (203216951.570 by hand). It was 1131079 steps out.
  - The equal L at ×1, 0.5 mm wall: 1900.231913 at a step of 0.001 (1900.231919 by hand). It read the whole part, 19999.999996.
- **All 1806 far Shells** (`r8_far_rows.txt`, `r8_far_counts.txt`, routes in `r8_far_routes.txt`):
  - 1674 built in step and 132 refused: 130 on the wall's range and 2 "walls do not close".
  - The run took 35 s and 11.8 s of CPU.
  - The 1807 of the last round counted one row twice, because that run was cut short and resumed.

## 3. Ruling 3's condition
`ruling3_condition.tsv`:

| Row | Outcome | Written | Hand | Step | Holds |
| --- | --- | --- | --- | --- | --- |
| F1 n3 lean 10 Top ×1e4, origin, 0.05 mm wall | Built | volume 15800000000 | 15773800610.987 | 1e8 | yes |
| | | area 631000000000 | 630952058076.267 | 1e9 | yes |
| F1 n3 lean 10 Both ×1e4, origin, 0.05 mm wall | Built | volume 11800000000 | 11773804331.824 | 1e8 | yes |
| | | area 471000000000 | 470952273248.689 | 1e9 | yes |
| The same two, away | Refused after the walls held ("walls do not close") | – | – | – | no figure |
| The same two, far | Refused after the walls held ("walls do not close") | – | – | – | no figure |

- `loft_shells` took the arm 8 times, all walls held, and is green. By their routes these are the four documents above; I did not match them row by row.
- `shell_mitres` never takes the arm.
- **Count that decided it:** 2 rows written, 2 holding, 0 not holding. **The head has the arm.**

## 4. Law M's matrix
- `shell_mitres` on my head: 5 passed, the same as on the batch. Every row's asserted end matches, and so do the totals [24,0,42], [144,0,300], [144,0,252] and [82,6,134]. No row moved.
- Its Lofts (160×140 to 144×126, similar rectangles) are **built as before**. `joined_anew` was false at all 1137 entries, so ruling 3 does not touch them: they take the cutter, or the refusal.

## 5. The sweep, 4224 rows on the merged head
Files: `r8_sweep_rows.txt`, `r8_sweep_counts.txt`, the moved rows in `r8_sweep_moved.txt`.
- **Out of step: only 4 rows**, `main`'s turned squares on the sampled route (1e-6° and 1e-7°, ×1000, 0.5 mm wall), unchanged. The 4 equal-L rows out of step last round are now in step, by the cutter.
- **230 rows moved:**

| Move | Rows | How |
| --- | --- | --- |
| Refused → built in step | 66 | 33 by the cutter, 33 by the stack |
| In step, figure changed | 146 | 141 by the cutter, 5 by the stack |
| Out of step → in step | 4 | by the cutter |
| Exact rows, one step coarser | 12 | round 4's term at ×100 and ×1000, away |
| In step → refused | 2 | the arm's "walls do not close" (F1 n3 lean 10 Top and Both ×1e4, away, 0.05 mm wall); they had read "about 15800000000" and "about 11800000000" |

- Example: L ×10, 0.05 mm wall: 20752.932660 at a step of 0.001 (20752.932660 by hand). It read "about 20000" at a step of 10000.
- The run took 1178 s.

## 6. The owed runs, on head 1bef9ff2e unless noted

| Run | Start | Waited | Load / idle / app count | Result |
| --- | --- | --- | --- | --- |
| Model: `loft_shells`, `shell_corners`, `shell_documents`, `shell_mitres`, `shell_walls`, `sketch_file_roundtrip` (holds `every_tracked_part_round_trips`), on 846f4e546 | 02:52:07 | 0 | 12.88/16.21, 35% idle | Exit 0: 13 / 7 / 30 / 5 / 3 / 7 passed, 0 failed, 0 ignored; 816 s |
| Engine whole crate, on 846f4e546 | 03:39:17 | 0 | 6.86/10.61, 65% idle | Exit 101: 59 result lines, 570 passed, 1 failed (`display_starts`, quoted in item 1), 0 ignored; 1775 s |
| `display_starts` after the fix | 04:09:38 | – | – | Exit 0, 1 passed |
| `loft_shells` after the fix | 04:09:38 | – | – | Exit 0, 13 passed, 63 s |
| App `mass_properties::` | 04:11:07 | 0 | Count 0, 7.26/13.36, 71% idle | Exit 0: 47 passed, 0 failed, 0 ignored; 901 s |
| App guards, the 25 filters of `app-source-guards.txt` | 04:26:30 | 0 | Count 0, 11.48/11.53, 52% idle | Exit 0: 138 passed; 382 s |
| `tools/gate/volumes.sh` | 04:32:58 | 0 | 13.37/13.13 | Exit 0: "39 bodies compared, 0 not compared, all as recorded"; 225.1 s CPU, 73 s |

- The Boxes test, `the_named_thin_shells_are_refused_or_right`, is green.

**Also run:**

| Run | Start | Load / idle | Result |
| --- | --- | --- | --- |
| `shell_mitres` with route prints | 02:24:58 | – | 63 s, 5 passed |
| The 17 far rows | 02:26:11 | – | – |
| All far rows | 02:26:26 | 12.10, 20% idle | – |
| The sweep | 02:27:38 | 12.93, 34% idle | – |
| `loft_shells` + `loftcopies` with route prints | 02:48:09 | 15.77/16.86, 19% idle | 13 + 3 passed |

The route prints were a temporary change to `shell.rs`, gated on `R8_ROUTE`, and were restored with `git checkout`. The probe files were removed.

## 7. Take-outs
Each was run alone on head 1bef9ff2e, then restored; the table is in `takeouts_r8_table.txt`.

| Take-out | Result |
| --- | --- |
| Stack bound back to `1e-9*stock` | green, 13 passed |
| `walls_hold` call | green |
| Sheet check | green |
| Kept faces whole | green |
| Deep air | green |
| Sampled hand-back → refusal | green (`loft_shells` 13, `loftcopies` 3) |
| Cutter out of a Loft joined anew's order | green, but `loft_shells` takes 769 s instead of about 80 s |
| **Cutter out + `walls_hold` out together** | **red**, `loft_shells.rs:530` "8 of 144 large Shells on Lofts of Ls: … lean 0, at the origin, scale 10, wall 0.05: volume written 20600 (step 10), hand 20752.93266011431"; also `:293` "refused: A picked face is still covered" |
| **Cutter out + sampled hand-back → refusal together** | **red**, `loft_shells.rs:293` "1 of 54 … lean 10, turned and away, scale 10, wall 6: refused: The shell did not leave the requested walls and cavity" |

- The tree was restored and green after each.
- So the arm's checks are held only behind a cutter that declines.
- The stack bound is held by nothing since law 1. It is the tighter of the two bounds and I kept it. Whether to keep code no test holds is your call.

## 8. For the changelog
A Shell on a Loft of Ls with a thin wall now reads its true volume. The L of 40 × 30 less 15 × 12, lofted 25 mm to 30 × 24 less 10 × 10, ten times that size with a 0.05 mm wall and the top open, reads 20752.933 mm³, the same as by hand; it read "about 20000 mm3", and a hundred times larger it read "about 0 mm3". This is written into the CHANGELOG bullet in `1bef9ff2e`.

## Not run
- The model's whole crate and the demos (not owed).
- The engine's whole crate was not run again after `1bef9ff2e`. That commit changes only a model test and the changelog; `display_starts` was run alone and is green.
- The far rows of the turned squares.
- A row that would hold the stack bound since law 1.

## `git log --oneline --first-parent 892efd70..HEAD`
```
1bef9ff2e loft_shells asks each Shell with MeshEngine::build_within and 120 s (N-638), …
846f4e546 Merge the batch ready22s (28e2667e: law 1, law M) into loftmatch1, as ruled in N-728: …
```
Counting the batch's own commits, the full log has 378 lines.

## `git status --short`
(empty)

Nothing of mine is still running.
