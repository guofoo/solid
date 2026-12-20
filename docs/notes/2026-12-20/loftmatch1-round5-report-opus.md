# loftmatch1, round 5 (N-549, N-594): the engineer's hand-back (Opus), 2026-12-20

Saved by the architect from the engineer's hand-back, which is its only copy.
The engineer's folder: `/private/tmp/claude-501/s/283008210176/scratchpad/opus/loftmatch1/r5/`.
The round's message: `docs/notes/2026-12-19/loftmatch1-round5-message.md` with
`docs/notes/2026-12-20/loftmatch1-round5-addendum.md` (decisions N-549, N-594).

---

## loftmatch1, round 5 (N-549, N-594): hand-back

**In short:** `main`'s finish spread already holds the wedge, so I added no term. All five go-on conditions are met. I made three commits: the merge, the class test and the changelog. The engine and model crates, `volumes.sh` and the seven guards are all green.

**But the merge turns three of `main`'s app tests red.** They are green on `main` and red on the merged head. They are not in the go-on tables; I found them in an extra run of `main`'s Properties tests (section 8). They are Shell tests, not finish tests, and no figure is wrong. I did not change them; that is your call.

All times are PST on 2026-12-20, from `date`. Logs and the table are in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/loftmatch1/r5/`.

### 1. The merge: commit `f02c54e8`
Parents are `279cee0a` and `main` `9c9bd668`. Both conflicts are resolved by keeping both sides (`git show --cc f02c54e8`):

`crates/engine/src/finish.rs`: `main`'s `check_blend_bounds` now returns the change. The branch's `carried_picks` stands whole, and `main`'s doc comment on `blend` follows it.
```
-     Ok(())
+     Ok(std::array::from_fn(|i| (lo[i]-new_lo[i]).abs() + (hi[i]-new_hi[i]).abs()))
  }
 +/// The picks of a finish on a body that holds a Loft, each carried ... (law J (c)) ...
 +pub(super) fn carried_picks(g: &Graph, source: NodeId, mesh: &TriMesh, body: &crate::Solid, picks: &[P3], stop: &dyn Fn() -> bool) -> Vec<P3> { ...unchanged body... }
 +
+ /// The second result says whether the finish needs a shape allowance
+ /// beyond its facets. ... Neither has a setback, tangent-run or end ambiguity.
  pub(super) fn blend(
```
`crates/engine/src/mesh_engine.rs`: the carried picks go into `main`'s `blend`, whose uncertainty fills the spread.
```
 -            let (node, uncertain) = crate::finish::blend(graph, source, &mesh, edges, *size, round, stop)?;
 +            // A finish saved on a side edge of a Loft as it was joined before stands (N-482).
 +            let edges = crate::finish::carried_picks(graph, source, &mesh, body, edges, stop);
 -            let node = crate::finish::blend(graph, source, &mesh, &edges, *size, round, stop)?;
 ++           let (node, uncertain) = crate::finish::blend(graph, source, &mesh, &edges, *size, round, stop)?;
              let result = engine.evaluator.mesh(graph, node, Some(stop)).map_err(|e| build_error(graph, e))?;
 -            crate::finish::check_blend_bounds(&mesh, &result, *size, round)?;
 +            let change = crate::finish::check_blend_bounds(&mesh, &result, *size, round)?;
 +            if uncertain { picks.spread.blend(&mesh, &result, change); }
```

### 2. Where a finish's doubt is made, and how it reaches each route
- **Where it is made:** in `mesh_engine.rs`, when `finish::blend` returns `uncertain`, which is false only for a native round box or parallel fillets on a plain box. `FinishSpread::blend` (`finish_spread.rs`) then adds the whole removed volume, |V(stock) − V(result)|, plus the area and span change. `digits.rs` adds `finish.volume` to the volume doubt (line 118).
- **Preview from triangles:** carries the spread.
- **Final answer from triangles:** carries the same spread.
- **Exact final answer:** carries none of it. A-control writes 9996.634271995546, doubt 0.000000000, step 0.001. Its triangle preview is 9996.642605 ± 3.357395, written 10000, step 10.
- **What `main`'s spread gives at the wedge's ends:**
  - √725 Chamfer: 3.357395 on the preview and on the triangle final route, against a wedge of 1/120.
  - Fillet: 1.4557 to 1.4560.
  - Corner-cut Chamfer: 1.024, against a wedge of 0.021568.
  - Two-feature corner Chamfer: 1.881, against a wedge of 0.012746.
  - corner-upto3 preview: 818.25, against a wedge of 1.012519.

So the spread already bounds the wedge, the term is not needed, and nothing went into `FinishSpread` or `digits.rs`.

### 3. Table `r5/round5_doubt.tsv`
Before is 279cee0a; after is the merged head.
- **(a) the 9 saved Chamfers and the control:**
  - The triangle volume is unchanged by equality (14996.642605).
  - Before: 9 of 9 written figures fail (14996.6426…, step 0.001).
  - After: all hold, written 15000 (14900 after the Cut) at step 10, doubt 3.3574.
  - The control is exact and holds on both.
  - The 84 generated Chamfers: fail before, hold after, mesh volumes identical.
- **(b) the Fillets:** the 10 saved ones and the 348 generated hold on both. The 10 go from 14998.6 at step 0.1 to 15000 at step 10. Of the 348, 84 go from step 0.1 to 10 and 264 stay at step 100. 242 generated cases are refused on both.
- **(c) side steps:** every row that held before holds after. These failed before and hold after:
  - the narrow-top and narrow-bottom Chamfer previews;
  - the new flat-Loft cases (h1, h2, h5): the Chamfer previews, and the h1 and h2 Fillets, whose final route is triangles (598.4 at step 0.1 against 599.46; 1198 at step 1 against 1199.45).

  On those flat Lofts the triangle route still finishes three edges (the `chainend1` class), so the wrong part remains and only the written figure now holds.

  Right figures made coarser by `main`'s spread:
  - concave-straight-loft: 15003.125 → 15000 at step 10;
  - boss-on-plate: 26996.6 → 27000;
  - corner-cut Chamfer: 19979 at step 1 → 19980 at step 10;
  - corner-cut Fillet: 19979.10 at 0.01 → 19979 at step 1;
  - two-feature corner Chamfer: 19978 → 19980 at step 10 (hand 19977.733817).

  Other rows:
  - Refused on both: concave, concave-lean-1, and the one-feature corner Chamfer.
  - Final answers are unchanged, except the top-edge-first Fillet: exact 14998.922169 → 14998.922204, which is `main`'s change.
  - corner-upto3 final is exact 47181.106171933, written to step 0.001; it holds. Its preview is 50000 at step 10000, which holds.
  - corner-C5R3-chain-r2's preview is refused, as before.
- **(d) the 1345 tracked parts, triangle route:**
  - `main` against the merged head: 0 lines differ.
  - 279cee0a against the merged head: 41 rows differ, all in the doubt only, all `main`'s spread on box, cylinder and plate finishes; no Loft (`r5/d_before_vs_merged.tsv`).
  - `volumes.txt`: 39 bodies, all as recorded.
  - Tests whose expected written figure changes: only my `loft_saved_finishes.rs`, which is now tighter.
  - Demos: no demo finishes a leaning edge. I grepped `demos/` for Loft and finishes; v0.6 and v0.14 finish a box and a plate.
- **(e) term over true wedge:** smallest 47 (corner-cut Chamfer), largest 808 (corner-upto3). The √725 Chamfer is 403 and the Fillet 603. No true wedge exceeds its term.
- **(f) terms of this branch:** 0. `main`'s spread acts on every uncertain finish, whether its end leaves a wedge or not; that is `main`'s choice under N-412.

### 4. Go-on rule
All five conditions hold:
- every (a) row holds after;
- nothing in (b), (c) or (d) that held before fails after;
- no true wedge exceeds its term;
- `volumes.txt` is unchanged;
- no demo figure changes.

Expected written figures that became coarser and stay true are listed in (c).

### 5. Commits
- `d9feb01b`, in `crates/engine/tests/loft_saved_finishes.rs`:
  - New class test `every_finish_on_a_leaning_side_edge_writes_its_figure_within_one_step`, with 80 cells. It covers five Lofts (narrow at the top, narrow at the bottom, broken, three sections, turned 1e-5°), the 4 side edges, Fillet and Chamfer, bare and after a Cut. Each cell checks the preview and the final answer, written within one step of the hand figure.
  - The saved-finish test now holds the Chamfers to their written figure as well.
  - `CHAMFER_END` is kept, because the solid still carries the wedge; its comment now says why.
- `f3dcbd2f`, `CHANGELOG.md`: the wedge stays in the solid; the Chamfer and Fillet on that Loft read "about 15000 mm3", to the tens digit; cutting the wedge away waits for `chainend1`. The carry paragraph's "about 14998.6" is now "about 15000".

**Take-out:** `if uncertain && false` in `mesh_engine.rs`, then the tree restored with `git checkout`, run 00:18:16–00:18:23. Two tests fail; the panic lines:
`narrow at the top, the side edge at [15.0, 10.0, 12.5], Chamfer (preview): written 14996.642605328872 (step 0.001), hand 14996.634272; shown 14996.642605 +- 0.000000193`
`broken-chamfer: shown 14996.642605 +- 0.000000, hand 14996.634272`

### 6. `main`'s tests of a finish's measures, on the merged head
- In the engine crate they pass with it: `finish.rs`, `facet_table.rs` and `enclosure.rs`.
- In the app, filtered run (section 7): these pass on the merged head:
  - `interpolated_lofts_and_exact_twins`
  - `carried_by_each_operation`
  - `original_readings_without_finishes`
  - `size_between_facets_and_on_slivers`
  - all of `about::digits`
- Digit for digit, the exact twins:
  - `TWIN Fillet 30 x 40 x 15 mm, volume 10895.396 mm3 | Mass 10.895 g | area 3346.519 mm2, centre (0, 23.961, -0.004)`
  - `TWIN Chamfer 30 x 40 x 14.905 mm, volume 10888.945 mm3 | Mass 10.889 g | area 3336.492 mm2, centre (0, 23.911, -0.012)`
  - `TWIN Pair … volume 10873.37 mm3`, `Trio … 10087.98`, `Side … 10886.893`, `Bottom … 10899.931`, `Square … 5112`, `Stock … 10906.667`
- All lines are in `r5/final_about.log`.

### 7. Runs
| Run | Start–end | Exit | Passed | Failed | Ignored | Seconds |
| --- | --- | --- | --- | --- | --- | --- |
| Engine whole crate | 00:18:54–00:25:50 | 0 | 502 (50 binaries) | 0 | 0 | real 415.8 |
| `tools/gate/volumes.sh` | 00:26:03–00:28:50 | 0 | 39 bodies as recorded | – | – | 314.8 s CPU |
| Model whole crate | 00:28:59–01:57:33 | 0 | 945 (106 binaries) | 0 | 4 | real 5314 |
| Seven guards | 01:57:44–01:59:12 | 0 | 49 | 0 | 0 | real 88.4 |
| App, filtered (`mass_properties::`, `refresh::tests::bar_answers`, `measurement::`) | 01:59:33–02:14:34 | 101 | 91 | 3 | 0 | 900.8 |
| The three failures, on `main`'s private copy | 02:15:09–02:17:31 | 0 | 3 | 0 | 0 | real 142.3 |

In the model run, `exact_profiles`' resized pillow blocks test passed, so no rerun was needed.

### 8. The three red app tests
**What fails:** these pass on `main` and fail on the merged head:
- `mass_properties::about::wall_sweep`: wall1/8, wall1/18, wall2/8 and wall2/18 refused with "The shell walls do not close…".
- `mass_properties::about::review_bq_saved_files`: "BShell accepted open result".
- `refresh::tests::bar_answers::refused_shell_names_the_body_in_properties_on_every_selection`

**What I measured:** a private probe, run on both trees and not committed. It builds the tests' three-section rectangle Loft:
- The stock's 26 triangles are identical as sets of positions on both trees. Only their order differs: the branch joins the rings corner to corner (N-467).
- The platform's Shell on triangles depends on that order:
  - The branch refuses 0.8 and 1.8 (and 1.1 and 1.6, as `main` does), each with "The shell walls do not close". `main` builds 0.8 and 1.8 right.
  - Every Shell that builds equals the hand figure on both trees.
  - Review BQ's saved Shell is refused on `main` and built right on the branch, at 5012.094692, the hand figure.

**What it means:** no wrong number. The tests pin `main`'s exact set of refusals, and the branch moves it.

**Choices, yours:** update those expectations, or make the corner join keep `main`'s triangle order.

### 9. Not run
- The app's whole crate and the demos (not mine this round).
- Any app window.
- The final answers of the 1345 tracked parts (only the triangle route was swept).
- 279cee0a against the merged head on the generated set's final answers.

### State
`git log --oneline 279cee0a..HEAD`:
```
f3dcbd2f Changelog (N-549, N-594): the wedge stays in the solid ... waits for chainend1
d9feb01b Tests: every finish on a leaning side edge writes its figure within one step, ...
f02c54e8 Merge main (9c9bd668) into loftmatch1: ...
```
plus `main`'s commits up to 9c9bd668.

`git status --short` is empty. All `zz_*` probes are removed from the worktree, and nothing of mine is running.
