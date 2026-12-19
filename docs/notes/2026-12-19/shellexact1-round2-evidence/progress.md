# shellexact1 Round 2 Progress — COMPLETE

- Started: Fri Dec 18 22:54:44 PST 2026
- Finished: Sat Dec 19 00:03:39 PST 2026
- Branch: `shellexact1` (HEAD: `6d65471f`, `git status --short` empty)

## Completed
1. Read Review CA report and evidence under `review-ca/`.
2. Step 1 & 2 (Before-repair measurement): `round2_gaps.tsv` (440 pairs across 20 bodies). Only 2 pairs exceeded `dense + 1e-9` (`bare-taper-hole e=12 f=2` and `bare-straight-hole e=12 f=2`, both closed circular rims at `+8.918266e-2 mm`); zero pairs below `dense - 1e-12`; `uvc.natural_interval()` matches `edge::interval()` on all 440 pairs (max 3D endpoint error `1.100e-10 mm`).
3. Step 3 (Repair): commit `7230daf1` (`vendor/csg_brep_model/src/query.rs::trim_gap` only). Verified all 440 rows in `round2_gaps_after.tsv`: `min(after - dense) = -1.430e-13 mm`, `max(after - dense) = +1.521e-14 mm`; `bare-taper-hole` and `bare-straight-hole` write `87190.501` and `13498.878`; all 4 Stage 2 tables of `crates/engine/tests/shellexact1.rs` pass unchanged.
4. Step 4 (Permanent tests & take-out proof):
   - Commits `4340ad10`, `ee8c9a8c`, `6d65471f`: facade unit test `query::tests::closed_rim_trim_gap_matches_dense_distance_at_both_ends` and engine test `imported_flat_spline_body_with_hole_holds_hand_digits`.
   - Take-out proof (`round2_takeout.txt`, Fri Dec 18 23:33:01 PST 2026): with `7230daf1` reverted, BOTH tests failed (`FACADE_EXIT=101`, `ENGINE_EXIT=101`). Tree restored (`git status --short` empty).
5. Step 5 (Runs on clean final HEAD `6d65471f`, all EXIT=0):
   - `makepad-csg-brep-model --lib query::tests::`: 1 passed, 1s (`r2_run1b_facade_query.log`)
   - `makepad-csg-brep-model --lib`: 10 passed, 902s (`r2_run1_facade.log`)
   - `makepad-csg-brep-model --test kernel_seam_trims --test face_width`: 3 passed, 76s (`r2_run1c_facade_trims.log`)
   - `solid-engine --no-fail-fast`: 473 passed, 0 failed, 0 ignored, 375s (`r2_run2_engine.log`)
   - `tools/gate/volumes.sh`: 39 bodies compared, 0 not compared, all as recorded, 123s / 285.0 s CPU (`r2_run3_volumes.log`)
   - App source guards: 39 passed, 0 failed, 0 ignored, 68s (`r2_run4_guards.log`)
6. Step 6: `CHANGELOG.md` checked and left unchanged.
7. Hand-back written to `report3.md`.
