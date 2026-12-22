# `chamfersize1` round 9 (head `566c0563`): the engineer's hand-back (Opus), 2026-12-22

Saved by the architect at 05:40, verbatim: the hand-back is its only copy (the Opus engineer of
rounds 7 and 8, resumed at 03:35 with `chamfersize1-round9-message.md`; it ended at 05:39).

---

chamfersize1 round 9: handed back. Head 566c0563 on `chamfersize1`, worktree /Users/edwardtan/git/solid-new/.worktrees/new/agyC. Vendor is not changed this round. Every run I owed is green. Nothing of mine is still running.

## My own findings first
1. **Reachable failure where main builds; not fixed.** An obtuse face narrower than Size fails with a sentence where main builds. Recipe: extrude of the path (0,0),(20,0),(20.75,1.299),(20.75,10),(0,10), height 10; Chamfer the 120° or the 150° edge.
   - Main builds it exact at every size.
   - The branch is exact at 1, 1.4 and 1.49. At 1.6 and 2 it fails with "The face of Extrude 1 is 1.5 mm wide beside this edge. A 1.6 mm chamfer needs 1.6 mm." (InvalidFeature(FinishWidth)).
   - Main's rolling ball fits there because its setback is smaller (1.6/tan 60° = 0.924).
   - This end is a refusal of the feature: it comes back as Err and never enters the chain. I left it, because no Chamfer at Size fits there, so there is no truth to cover. It conflicts with N-630's "no failure where main builds", and it is yours to rule.
2. **The architect's reading is confirmed.** The circle at (237,−145,119), fraction 0.9999:
   - The origin body, moved in f64 and then rounded to f32, has 29 zero-area triangles at (237,−145,119) and 0 at the origin.
   - At (1000,1000,1000): 142 zero-area, 92 reused edges, 62 open.
   - At (1e5,1e5,1e5): 254 zero-area, 505 reused, 1 open.
   - The top disc face is 126 triangles, the largest 0.00099 mm across.
3. **Round 8's link 3 showed an open mesh; now fixed** (commit 566c0563). Link 3 took the kernel's rolling ball after a closedness check in f64 only.
   - Once this round let the failed triangle check into the chain, chamferabout1 fault 1 and chamfer_size R=2 S=2 (both fail on main) came out "about" with open triangles. That is the open mesh fault 1 forbids.
   - Link 3 now holds main's body to what `build_once` held it to: `display::exact_vertices` with no lost display facet, and `acceptance::surface` (closed, oriented, agreeing with its volume).
   - 12 chamfer_runs rows that round 8 built only through that open mesh now fail, as main 34a15111 fails them, with the same sentence "The edge is no longer at the stored point. Pick it again.": the steep Loft at scales 2.3 and 0.37 (10 rows), and the reviewer's Hole row at 1.99 "away" (2 rows). I measured them on main with the branch's own test copied into chamferM, and marked them as main's failures in the test (MAIN_FAILS 17 → 22, and the Hole row at "away").
4. **Two shelldrop tests from main were red on the merged head before any change of mine.** `generated_bevel_shell_table…` had 102 cone and wedge rows red; `thin_kernel_shells…` was red on one cone row. The tests put the bevel's leg at c/tan(a/2), main's rolling ball. I set it to c (Size along each face) in commit 1d2e9e98, which is a test change only. A thin row may now be exact at Size, and then its wall is measured: cone t=0.5 r=0.7 gives wall 0.500000, cone t=1 r=0.58 gives 1.000000.
5. **My first test did not catch one take-out.** N2 (link 3 not offered after the triangle, volume or finish checks) stayed green, because the test worked its expected words out with `as_before_offered` itself. The test now writes those ends out (91e61a73), and N2 is red.
6. **Possible gap, not seen.** A Chamfer where the kernel fails to make the blend at Size (General or Explained), main's ball builds, and links 2 and 4 both fail, would fail where main builds. Link 3 is not offered there because no bevel at Size was made or measured to show an allowance. No such row appeared in the reviewer's 240 rows or in my tables.
7. **Wider than the one row.** The chain now takes every exact-attempt end except running out of time (TimedOut, Stuck, Watchdog) and MeshOnly, in any recipe with a Chamfer. So the route changes for any Chamfer recipe whose exact build fails for another reason. The 237 tracked bodies and the 39 volumes are unchanged.

## The merge
- `git merge main` made merge commit a1c7c519 (main at 34a15111). The one conflict was the MeshEngine struct in mesh_engine.rs. I kept main's `shells: HashMap<(csg::Key, Vec<PickKey>), (Arc<TriMesh>, u64, [f64; 2])>` with its doc, then my three fields (exact_stock_chamfer, as_before_built, as_before_allowed). CHANGELOG merged on its own with both sides kept.
- What I read in what merged on its own, where the chain meets the Shell cache and figures:
  - `shells.retain`, the Shell arm on `shell::Construction`, `verify::fallback` and `placement_spread`, which adds to `picks.spread.volume` and `.area`.
  - BuildPicks keeps main's `spread` beside my owner, finish_runs and as_before.
  - Link 2 adds `spread.blend`, link 3 adds `spread.volume += as_before_allowance`, and the Shell's spread is added on its own path.
  - In `exact_stock_preview`, nodes other than the Chamfer (Shells) are lowered as before.
- `cargo build -p solid-engine --tests` after the merge: 03:36:37–03:37:31, exit 0.

## Item 1: how a Chamfer's exact attempt can end
Taken from approximation.rs and from where each is raised on a Chamfer's route (exact.rs `From<Diagnostic>`, recipe.rs Chamfer arm, finish_refusal, build_once, acceptance, round.rs, rib.rs, unsupported()).

| End | Main builds | Branch builds |
|---|---|---|
| Ready | exact (old law) | exact at Size |
| Err(Cancelled) | cancelled | cancelled, the same |
| Err(InvalidFeature(FinishWidth)) | exact, by the ball | fails; feature refusal, not chained (finding 1) |
| FinishDetail, the 3 size refusals | exact (ball) | link 3 if varying; otherwise link 2 then 4 |
| FinishDetail, kernel blend sentence | its preview | link 2 then 4 |
| General (check_blend_bounds; "Exact body failed validation"; kernel General) | preview, "about" | link 2 then 4 |
| Triangles (acceptance::surface, lost facet, bounds, missing face triangle) | preview, or fails | link 2, else link 3 if main took it, else 4 |
| TriangleBudget | preview | link 2, else 3, else 4 |
| Volume ("Invalid exact mass properties") | preview | link 2, else 3, else 4 |
| Finish (acceptance::finish_volume) | preview | link 2, else 3, else 4 |
| Shell, CurvedRibContact, Explained, Panicked | preview | link 2 then 4 (build_preview is guarded, so Panicked is safe) |
| TimedOut, Watchdog, Stuck | refinement, Rebuild | as main: not chained |
| MeshOnly / Unsupported(None) | mesh-only engine only | as main |

The test that holds this list is `mesh_engine::tests::every_end_of_a_chamfers_exact_attempt_is_taken_by_the_chain_or_kept_as_on_main`. Test-only `forced_end` and `passed_over` hooks sit beside `late_after_attempt`. It runs 17 ends × link 2 passed over or not × {build_within at the last allowance, build} = 68 rows, with an exhaustive match on the enum.

## Item 3: how this exit is built, and its words
- `chamfer_chain_entry(solid, reason)` replaces `chamfer_size_refusal` at the five call sites (build_named ×2, refine_with_budget, build_cancellable ×2).
- `as_before_offered` offers link 3 for the varying refusal and for Triangles, TriangleBudget, Volume and Finish.
- `BuildPicks.at_size` and `MeshEngine.at_size_built` mark link 2.
- `chain_reason` gives `Explained(chain_words(cause, as_before))` for an end that is not a size refusal.
- Words for the reviewer's row (link 2): "The exact body was not taken (the exact surface failed its triangle check), so the Chamfer is cut at its size in triangles on the exact body before it."
- Link 3's words: "…so the Chamfer is built as before: set back by less than its size where its faces meet at more than a right angle, and by more where they meet at less."
- The surface check itself is untouched.
- Figure for k=1 at (237,−145,119), fraction 0.9999: 1630.944656 ± 475.730377, truth 1640.752203.
- The changelog says this in two sentences after the 109.5° sentence, with the 1640.752 mm3 example, and one on link 3 needing main's single-precision acceptance.

## The table
All rows are built from real documents in crates/model/tests/chamfer_runs.rs.
- Test `a_drafted_circles_rim_near_the_size_that_fits_builds_wherever_it_stands`: the reviewer's 36 rows (k 0.6, 1, 3.2 × origin or (237,−145,119) × fractions 0.997, 0.999, 0.9995, 0.9998, 0.9999, 0.99999).
- Four tests named `…_near_the_size_that_fits_far_out_build_wherever_main_builds`: the Loft, leaning, tapered and steep stocks × 2 Fillets × p237 (237,−145,119), p1e3 (1e3 on every axis) and p1e5 (1e5 on every axis) × picks [1] and [0,1,2] × sizes 1.95, 1.97, 1.99, 1.999. The 51 rows main fails are measured on 34a15111 (MAIN_FAILS_FAR).
- Each row asserts: built wherever main builds, every edge main cuts is cut, the truth inside the figure.
- Red on the merged head before the repair: 03:52:15–03:53:10, exit 101, 16 passed, 1 failed, "13 bad rows" (11 failed with "could not verify" where main is exact, and 2 "about" with the old words), at chamfer_runs.rs:827:5. First line: "Circle k=0.6 p237 fraction=0.999: about, with Some("the exact surface failed its triangle check")".
- Probe table of 228 rows against main (03:47–03:50): 11 bad rows on the merged head, 0 after the repair.

## Take-outs on the new head
`takeouts/all2.log`, 04:47:10–04:54:40. Each one alone; each was red (exit 101), then restored with `git checkout`.
- **T1:** chamfer_runs.rs:444:5 "48 bad rows" (twice); 506:5 "12 bad rows"; 763:5 "14 bad rows"; 629:5 "10 bad rows".
- **T2:** mesh_engine.rs:1571:9 "the stock is not cut".
- **T3:** 561:38 unwrap StalePick; 763:5 "22 bad rows"; 506:5 "54 bad rows"; 674:41 "size 1.99: no run in []".
- **T4:** 763:5 "6 bad rows"; 506:5 "18 bad rows".
- **T5:** 585:5 "6 bad rows".
- **T6:** 444:5 "48 bad rows"; 763:5 "22 bad rows"; 506:5 "58 bad rows"; 674:41 "size 1: no run in []".
- **T7:** 506:5 "82 bad rows" and "88 bad rows"; 763:5 "22 bad rows".
- **T8:** engine tests/chamfer_size.rs:1176:13 "probe (a) expected post-blend rail refusal, got "The exact kernel cannot keep this Chamfer…"".
- **F1:** facade tests/chamfer_size.rs:259:9 "rim + seam err = blend::fillet_executive::p2: upstream status 1007".
- **F2:** ops.rs:1267:9 "a target read in part must say so"; ops.rs:1202:9 "…status 1007".
- **N1** (entry narrowed to the size refusals): mesh_engine.rs:1640:9 "28 of 68 rows".
- **N2** (link 3 not offered after the checks): 1639:9 "8 of 68 rows".
- **N3** (no words): "28 of 68 rows".
- **N4** (no at_size mark): "20 of 68 rows".
- **N5** (time not excluded): "8 of 68 rows".
- **N1m, N3m, N4m** (model): chamfer_runs.rs:837:5 "13 bad rows".
- **L3** (link 3's single-precision check out): chamfer_size.rs:1244:17 "R=2 S=2: expected main's answer, got "about: The exact body was not taken (the exact surface failed its triangle check), so the Chamfer is built as before…"". chamferabout1 fault 1 is red as well (engine crate run at 03:? before the check: chamferabout1.rs:449:41).
- **Green after the restore:** shown by the full runs below on 566c0563.

## Runs
All with CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4, release, offline.

| Run | Start | Exit | Counts | Seconds |
|---|---|---|---|---|
| Engine whole crate (`-p solid-engine --no-fail-fast`) on 566c0563 | 04:54:40 | 0 | 540 passed, 0 failed, 0 ignored, 55 binaries | 756 |
| Model `--test chamfer_runs`, committed content | 04:45:39 | 0 | 17 passed, 0 failed | 39.4 |
| App `-p solid --bin solid -- mass_properties:: export::` plus the 25 filters of the guard list (count read first, in its own call: 1) | 05:18:40 | 0 | 202 passed, 0 failed, 1483 filtered out | 1203 |
| `tools/gate/volumes.sh` | 05:17:01 | 0 | 39 bodies compared, all as recorded | 86 |
| Tracked parts with a Chamfer on agyC 566c0563 | 05:07:16 | 0 | 237 | — |
| Tracked parts with a Chamfer on chamferM 34a15111 | 04:22:59 | 0 | 237 | — |

- The two tracked-parts lists are identical (the diff has 0 lines). r7_parts.rs was copied in and removed after each run.
- An earlier engine crate run on 91e61a73 (03:? to 04:15:54, exit 101, 536 passed, 4 failed) found the shelldrop pair and the open-mesh pair. Both are repaired above.
- Also run: the shelldrop tests on the merged head a1c7c519 (04:31:09, exit 101: the same 102 rows plus the thin row, so they came from main), and unit and focused runs as I went.

## Not run
- The model's whole crate, the kernel's crate and the facade's whole crate (vendor is unchanged), and the demos: none of them owed.
- The probe table of 228 rows was last run at e693d170, before the link-3 check. Its circle rows and far rows are in chamfer_runs, which is green on the head.

## Git
`git log --oneline --first-parent f8adcb64..HEAD`; the full log has 135 lines, 129 of them main's, from the merge:
```
566c0563 Link 3 takes main's body only where main took it: closed and agreeing in single precision (decision N-663)
1d2e9e98 shelldrop (from main at the merge): a chamfered wedge's and cone's bevel at Size along each face
91e61a73 every_end_of_a_chamfers_exact_attempt: the ends offered link 3 written out in the test, not asked of as_before_offered
4f824a22 chamfer_runs: review DD's 36 rows and every near-fit stock at three places far out (decision N-663)
e693d170 A Chamfer whose exact build ends otherwise than by time is built by the chain (decision N-663)
a1c7c519 Merge main (90fff23b: shelldrop1 rounds 1 and 2, shellwalls1 round 3) into chamfersize1
```
- `git status --short` in agyC: empty.
- chamferM is detached at 34a15111 and clean.
- Scratch is in /private/tmp/claude-501/s/283008210176/scratchpad/opus/chamfersize1-r9/: logs, takeouts/all2.log, main-steep.log, parts-*.sorted.
