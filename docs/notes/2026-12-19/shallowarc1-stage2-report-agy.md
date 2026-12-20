# shallowarc1, stage 2 report (decision N-523)

- **Branch / worktree:** `shallowarc1` in `/Users/edwardtan/git/solid-new/.worktrees/new/agyD` (fast-forward merged `main` at `06bb9c83` on `Sat Dec 19 12:48:59 PST 2026` before Stage 2 work).
- **Report folder:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/shallowarc1/`
- **Completed:** `Sat Dec 19 16:20:10 PST 2026`

## Summary against the go-on rule (Items 1–4)

All four go-on conditions held on the uncommitted `vendor/csg_brep_model/src/ops/shell_check.rs` change before committing:

1. **`stage2_check.tsv` (704 cells, `main` vs change):**
   - **60** shallow-arc Shell cells moved from `triangles` to **`exact`** and **`right to the written digit`**:
     - `30` `off outside its written doubt` -> `exact`, `right to the written digit` (including Stage 1's Table 1 replay cells: `40 × 20, s = 0.001, t = 2` 1-open = `3392.056427431 mm³` vs hand `3392.056427444 mm³`, written `3392.06 mm3`; 2-open = `2240.003867627 mm³` vs hand `2240.003867639 mm³`, written `2240 mm3`).
     - `4` `off within its written doubt` -> `exact`, `right to the written digit`.
     - `26` `right to the written digit` (`triangles`) -> `exact`, `right to the written digit`.
   - Every newly accepted cell has its midspan inner wall at `h + s - t` (exact surface normal error `<= 1.338e-9 mm << 1e-6 mm`; display-mesh section ray-hit max deviation `0.000116 mm` from `CHORD = 0.05` display tessellation on `w = 200, s = 0.01, in, shell_3open`).
   - **Why 60 instead of Stage 1's 66:** Stage 1's `options.rs` estimated 66 by checking whether raw volume missed by `< 0.005 mm³`. Direct surface inspection (`probe/src/bin/diag10.rs`) proved that the other **6** cells (`w = 5, s = ±1e-6, shell_1open / shell_2open / shell_3open`) were built by `shell_brep_simple` with a genuinely **flattened `Plane`** inner face deviating from the curved outer arc by `dn = 2.56e-6..3.24e-6 mm > DIST (1e-6)` and `max_ang = 1.28e-6..1.44e-6 rad > ANGLE (1e-10)`. Under (V1)/(V2)/(V3) those 6 are genuinely wrong offsets and remain rightly refused.
   - **No new cell accepted off by more than its written step:** `off and written as exact` stays unchanged at `33` (`32` Cause C on `w = 200, s = 1e-6 / 1e-5` + the `1` already-named cell `w = 200, s = 1, out, shell_1open`, which is not this work's).
2. **Tracked parts Shell items (`tracked_shells_before.tsv` vs `tracked_shells_after.tsv`):**
   - Scanned all `1,345` tracked `.solid` files (`git ls-files '*.solid'`): `109` documents contain a `Shell` item (`109` Shell rows: `108` `exact`, `1` `triangles` from exact timeout on `docs/notes/2026-12-05/review-w-work/parts/shelled-fillet.solid`).
   - `diff -u tracked_shells_before.tsv tracked_shells_after.tsv` is **empty (byte-for-byte identical)** in route, volume, area, shown volume, and step across all `109` Shell items.
3. **Existing Shell repair tests:**
   - `cargo test --release --offline -p solid-engine --test shellexact1 --test shell_openings`: exit `0` (`5 + 1 = 6` passed, unchanged).
   - `cargo test --release --offline -p makepad-csg-brep-model -- shell`: exit `0` (`5` passed, unchanged).
4. **Wrong offsets of our own making (`vendor/csg_brep_model/src/ops/shell_check.rs`, 2 unit tests):**
   - Wall off by `2e-6`, `1e-5`, and `1e-3` mm (both signs via `verify(..., t ± delta)` AND via synthetic concentric cavities shifted by `delta`): **all refused**.
   - Inner face tilted (`0.05°` and `5e-6°`, the latter keeping every point within `3.5e-7 mm < DIST` so only `ANGLE = 1e-10` catches it): **both refused**.
   - Offset right at the ends (`x = t` and `x = w - t`) and wrong in the middle (straight chord missing midspan by `0.00081 mm`, and half-sagitta arc missing midspan by `0.000405 mm`): **both refused**.
   - Cylinder and frustum cone wrong offsets (`±2e-6`, `±1e-5`, `±1e-3` mm wall error, `2e-6 mm` axis shift, `5e-6°` axis tilt, `1e-4 mm` cone top-radius slope error) tested directly against `matches_parent_sampled`: **all refused**.

## Sampling design and why a wrong cylinder or cone offset cannot pass between points

In `vendor/csg_brep_model/src/ops/shell_check.rs`, `Carrier::read` + `Carrier::matches` (plus `rolls_about`) remains the fast path and may only **accept** a face, never refuse it (V1). When the carrier comparison does not accept a face (refit returned `None` on parent or shell, or refitted centres/radii drifted beyond `DIST`), `face_samples` gathers points and unit outward material normals `(p, n_s)` on the shell face:

- A **5 × 5 UV grid** (`iu, iv ∈ {0, 1, 2, 3, 4}`, `u_0 + (u_1 - u_0) * i/4`) across `face.uv_domain`, keeping every point classified on `Face | Edge | Vertex` by `face_classify_uv`.
- Plus `face_internal_point` (guaranteed interior point) and **5 stations** (`0, 1/4, 1/2, 3/4, 1` of the edge parameter range) along **every bounding edge** of the face, projected onto the face surface within `DIST`, deduplicated at `1e-9 mm`.
- On a typical 4-sided trimmed shell face this yields **24 to 42** distinct samples covering all corners, edge quarters, edge midpoints, and the 3 × 3 interior grid (requiring at least `5` samples to accept).

`matches_parent_sampled` checks every sample `(p, n_s)` against the parent face's surface: projecting `p` via `surface_closest_point` to `(q, n_p)`, requiring **every** sample to satisfy:
- `n_p.cross(n_s).length() <= ANGLE` (`1e-10` rad) and `(n_p.dot(n_s) < 0.) == (wall > 0.)`,
- `((p - q).dot(n_p) + wall).abs() <= DIST` (`1e-6` mm).

**Why a wrong offset of a cylinder or cone cannot pass between these samples:**
- A cylinder or cone has a unique coaxial normal-offset family (radius `R ∓ t` for a cylinder; same half-angle shifted normally by `t` for a cone).
- A **radius/offset error** on the same axis produces a nonzero normal-distance error at every point and fails at every sample.
- A **shifted or tilted axis** or **wrong cone half-angle** changes the unit surface normal `n_s` almost everywhere (two cylinders/cones with different axes share parallel normals along at most two generator lines, and two cones with different half-angles share parallel normals nowhere). Because the 5 × 5 UV grid and 5-station boundary samples span both circumferential and axial directions, any axis tilt or slope error exceeds `ANGLE = 1e-10` rad (`~5.7e-9°`) across the interior and edge stations.
- A **surface right at the ends and wrong in the middle** (e.g., a straight chord or wrong-radius arc connecting the true inner endpoints) meets the true circular arc in at most two points (`u = 0, 1`), so it misses both in normal distance at the `u = 1/4, 1/2, 3/4` interior/edge stations and in normal angle away from the symmetry midpoint.
- **No false accepts from boundary clamping of `surface_closest_point`:** on a cylinder or cone, clamping `q` along a ruling (generator) moves strictly inside the tangent plane at `q`, leaving `(p - q).dot(n_p)` exact; clamping circumferentially turns `n_p`, so `n_p.cross(n_s).length() <= 1e-10` bounds any tangential departure to `dt <= R · 1e-10` and any second-order normal-distance error to `dt² / (2R) <= 5e-21 · R` (`<< 1e-6 mm` even at `R = 1e9 mm`).

## Table 1: `stage2_check.tsv` counts and all 66 faces accepted by sampled measure

Full 704-cell table saved at `/private/tmp/claude-501/s/283008210176/scratchpad/agy/shallowarc1/stage2_check.tsv`.

| `main` route & verdict | After `(V)` route & verdict | Count |
| --- | --- | ---: |
| `triangles`, `off outside its written doubt` | `exact`, `right to the written digit` | **30** |
| `triangles`, `off within its written doubt` | `exact`, `right to the written digit` | **4** |
| `triangles`, `right to the written digit` | `exact`, `right to the written digit` | **26** |
| `exact`, `right to the written digit` | `exact`, `right to the written digit` | 461 |
| `exact`, `off within its written doubt` | `exact`, `off within its written doubt` | 8 |
| `exact`, `off and written as exact` | `exact`, `off and written as exact` | 33 |
| `triangles`, `right to the written digit` | `triangles`, `right to the written digit` | 85 |
| `triangles`, `off within its written doubt` | `triangles`, `off within its written doubt` | 11 |
| `triangles`, `off outside its written doubt` | `triangles`, `off outside its written doubt` | 39 |
| `failed`, `failed with a sentence` | `failed`, `failed with a sentence` | 7 |
| **Total** | | **704** |

Every face refused by carrier comparison and accepted by the sampled measure across the 704 cells and all 1,345 tracked parts (**66 faces total** across all **60** newly accepted cells: 60 inner + 6 outer on `w = 40, s = 1e-5`, all shallow-arc faces, **0** outside shallow arcs; saved as `stage2_accepted_faces.tsv`):

| chord | sag | dir | op | face | role | surf_kind | carrier_reason | samples | max_dn_mm | max_ang_rad | built_vol | hand_vol | miss_mm3 |
| ---: | ---: | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 5 | 1e-5 | out | shell_1open | FaceId(9) | inner | cone | carrier_center_or_radius_drift | 42 | 9.399e-11 | 7.315e-12 | 53.000076266 | 53.000025067 | 0.000051199 |
| 5 | 1e-5 | out | shell_2open | FaceId(10) | inner | cone | carrier_center_or_radius_drift | 42 | 9.399e-11 | 7.314e-12 | 45.000094666 | 45.000009333 | 0.000085333 |
| 5 | 1e-5 | out | shell_3open | FaceId(12) | inner | cone | carrier_center_or_radius_drift | 39 | 4.520e-11 | 2.296e-11 | 35.000124916 | 35.000004667 | 0.000120249 |
| 5 | 1e-5 | in | shell_1open | FaceId(9) | inner | cone | carrier_center_or_radius_drift | 24 | 3.867e-10 | 9.245e-11 | 52.999932267 | 52.999974933 | -0.000042666 |
| 5 | 1e-5 | in | shell_2open | FaceId(10) | inner | cone | carrier_center_or_radius_drift | 26 | 4.346e-10 | 8.361e-11 | 44.999905333 | 44.999990667 | -0.000085334 |
| 5 | 1e-5 | in | shell_3open | FaceId(12) | inner | cone | carrier_center_or_radius_drift | 26 | 3.739e-11 | 1.143e-11 | 34.999875084 | 34.999995333 | -0.000120249 |
| 5 | 1e-4 | out | shell_1open | FaceId(9) | inner | nurbs | shell_refit_none | 26 | 1.646e-12 | 2.865e-12 | 53.000250673 | 53.000250673 | 0.000000000 |
| 5 | 1e-4 | out | shell_2open | FaceId(10) | inner | nurbs | shell_refit_none | 26 | 3.642e-12 | 5.780e-12 | 45.000093340 | 45.000093340 | 0.000000000 |
| 5 | 1e-4 | in | shell_1open | FaceId(9) | inner | nurbs | shell_refit_none | 26 | 3.508e-12 | 6.556e-12 | 52.999749340 | 52.999749339 | 0.000000001 |
| 5 | 1e-4 | in | shell_2open | FaceId(10) | inner | nurbs | shell_refit_none | 26 | 5.303e-12 | 9.462e-12 | 44.999906674 | 44.999906673 | 0.000000001 |
| 5 | 1e-4 | in | shell_3open | FaceId(12) | inner | nurbs | shell_refit_none | 32 | 3.745e-12 | 6.031e-12 | 34.999953343 | 34.999953343 | 0.000000000 |
| 5 | 1e-3 | out | shell_1open | FaceId(9) | inner | extrusion | shell_refit_none | 26 | 7.352e-13 | 1.295e-13 | 53.002507282 | 53.002507281 | 0.000000001 |
| 5 | 1e-3 | out | shell_2open | FaceId(10) | inner | extrusion | shell_refit_none | 26 | 7.352e-13 | 1.216e-13 | 45.000934016 | 45.000934016 | 0.000000000 |
| 20 | 1e-5 | out | shell_1open | FaceId(9) | inner | cone | carrier_center_or_radius_drift | 33 | 7.773e-10 | 2.459e-11 | 704.000733895 | 704.000150733 | 0.000583162 |
| 20 | 1e-5 | out | shell_2open | FaceId(10) | inner | cone | carrier_center_or_radius_drift | 33 | 4.728e-10 | 2.459e-11 | 560.000991298 | 560.000019333 | 0.000971965 |
| 20 | 1e-5 | out | shell_3open | FaceId(12) | inner | cone | carrier_center_or_radius_drift | 31 | 3.129e-10 | 3.757e-11 | 480.001150353 | 480.000009667 | 0.001140686 |
| 20 | 1e-5 | in | shell_1open | FaceId(9) | inner | cone | carrier_center_or_radius_drift | 24 | 4.728e-10 | 2.603e-11 | 703.999363335 | 703.999849267 | -0.000485932 |
| 20 | 1e-5 | in | shell_2open | FaceId(10) | inner | cone | carrier_center_or_radius_drift | 26 | 4.728e-10 | 2.603e-11 | 559.999008732 | 559.999980667 | -0.000971935 |
| 20 | 1e-5 | in | shell_3open | FaceId(12) | inner | cone | carrier_center_or_radius_drift | 26 | 1.338e-9 | 9.975e-11 | 479.998849731 | 479.999990333 | -0.001140602 |
| 20 | 1e-4 | out | shell_1open | FaceId(9) | inner | nurbs | shell_refit_none | 26 | 4.071e-12 | 4.246e-12 | 704.001507332 | 704.001507342 | -0.000000010 |
| 20 | 1e-4 | out | shell_2open | FaceId(10) | inner | nurbs | shell_refit_none | 26 | 3.701e-12 | 2.985e-12 | 560.000193334 | 560.000193343 | -0.000000009 |
| 20 | 1e-4 | in | shell_1open | FaceId(9) | inner | nurbs | shell_refit_none | 26 | 3.238e-12 | 2.902e-12 | 703.998492680 | 703.998492675 | 0.000000005 |
| 20 | 1e-4 | in | shell_2open | FaceId(10) | inner | nurbs | shell_refit_none | 26 | 3.726e-12 | 2.743e-12 | 559.999806682 | 559.999806676 | 0.000000006 |
| 20 | 1e-4 | in | shell_3open | FaceId(12) | inner | nurbs | shell_refit_none | 34 | 7.717e-12 | 5.689e-12 | 479.999903346 | 479.999903345 | 0.000000001 |
| 20 | 1e-3 | out | shell_1open | FaceId(9) | inner | cone | carrier_center_or_radius_drift | 40 | 1.097e-11 | 9.057e-13 | 704.015074208 | 704.015074208 | 0.000000000 |
| 20 | 1e-3 | out | shell_2open | FaceId(10) | inner | cone | carrier_center_or_radius_drift | 40 | 1.097e-11 | 9.055e-13 | 560.001934305 | 560.001934305 | 0.000000000 |
| 20 | 1e-3 | in | shell_1open | FaceId(9) | inner | cone | carrier_center_or_radius_drift | 40 | 1.874e-11 | 1.676e-12 | 703.984927542 | 703.984927541 | 0.000000001 |
| 20 | 1e-3 | in | shell_2open | FaceId(10) | inner | cone | carrier_center_or_radius_drift | 40 | 2.055e-11 | 1.521e-12 | 559.998067639 | 559.998067639 | 0.000000000 |
| 20 | 1e-3 | in | shell_3open | FaceId(12) | inner | cone | carrier_center_or_radius_drift | 35 | 1.752e-11 | 1.514e-12 | 479.999034486 | 479.999034486 | 0.000000000 |
| 40 | 1e-5 | out | shell_1open | FaceId(2) | outer | extrusion | parent_refit_none | 26 | 3.554e-15 | 1.110e-16 | 3392.001682009 | 3392.000564267 | 0.001117742 |
| 40 | 1e-5 | out | shell_1open | FaceId(9) | inner | extrusion | parent_refit_none | 41 | 8.136e-13 | 9.024e-14 | 3392.001682009 | 3392.000564267 | 0.001117742 |
| 40 | 1e-5 | out | shell_2open | FaceId(2) | outer | extrusion | parent_refit_none | 26 | 3.554e-15 | 1.110e-16 | 2240.001982894 | 2240.000038667 | 0.001944227 |
| 40 | 1e-5 | out | shell_2open | FaceId(10) | inner | extrusion | parent_refit_none | 42 | 8.171e-13 | 9.024e-14 | 2240.001982894 | 2240.000038667 | 0.001944227 |
| 40 | 1e-5 | out | shell_3open | FaceId(2) | outer | extrusion | parent_refit_none | 26 | 3.554e-15 | 1.110e-16 | 1920.002300957 | 1920.000019333 | 0.002281624 |
| 40 | 1e-5 | out | shell_3open | FaceId(12) | inner | extrusion | parent_refit_none | 36 | 9.095e-13 | 9.548e-14 | 1920.002300957 | 1920.000019333 | 0.002281624 |
| 40 | 1e-5 | in | shell_1open | FaceId(2) | outer | extrusion | parent_refit_none | 31 | 3.554e-15 | 9.437e-17 | 3391.998464325 | 3391.999435733 | -0.000971408 |
| 40 | 1e-5 | in | shell_1open | FaceId(9) | inner | extrusion | parent_refit_none | 28 | 8.169e-13 | 9.022e-14 | 3391.998464325 | 3391.999435733 | -0.000971408 |
| 40 | 1e-5 | in | shell_2open | FaceId(2) | outer | extrusion | parent_refit_none | 31 | 3.554e-15 | 9.437e-17 | 2239.998017901 | 2239.999961333 | -0.001943432 |
| 40 | 1e-5 | in | shell_2open | FaceId(10) | inner | extrusion | parent_refit_none | 26 | 8.169e-13 | 9.035e-14 | 2239.998017901 | 2239.999961333 | -0.001943432 |
| 40 | 1e-5 | in | shell_3open | FaceId(2) | outer | extrusion | parent_refit_none | 31 | 3.554e-15 | 9.437e-17 | 1919.997699883 | 1919.999980667 | -0.002280784 |
| 40 | 1e-5 | in | shell_3open | FaceId(12) | inner | extrusion | parent_refit_none | 26 | 9.077e-13 | 9.501e-14 | 1919.997699883 | 1919.999980667 | -0.002280784 |
| 40 | 1e-4 | out | shell_1open | FaceId(9) | inner | nurbs | shell_refit_none | 26 | 1.010e-11 | 9.545e-12 | 3392.005642659 | 3392.005642674 | -0.000000015 |
| 40 | 1e-4 | out | shell_2open | FaceId(10) | inner | nurbs | shell_refit_none | 26 | 2.292e-11 | 1.219e-11 | 2240.000386662 | 2240.000386676 | -0.000000014 |
| 40 | 1e-4 | in | shell_1open | FaceId(9) | inner | nurbs | shell_refit_none | 26 | 9.337e-12 | 7.709e-12 | 3391.994357423 | 3391.994357341 | 0.000000082 |
| 40 | 1e-4 | in | shell_2open | FaceId(10) | inner | nurbs | shell_refit_none | 26 | 2.411e-11 | 1.343e-11 | 2239.999613422 | 2239.999613343 | 0.000000079 |
| 40 | 1e-3 | out | shell_1open | FaceId(9) | inner | cone | carrier_center_or_radius_drift | 40 | 4.475e-11 | 8.598e-13 | 3392.056427431 | 3392.056427444 | -0.000000013 |
| 40 | 1e-3 | out | shell_2open | FaceId(10) | inner | cone | carrier_center_or_radius_drift | 40 | 4.291e-11 | 8.598e-13 | 2240.003867627 | 2240.003867639 | -0.000000012 |
| 40 | 1e-3 | in | shell_1open | FaceId(9) | inner | cone | carrier_center_or_radius_drift | 40 | 3.704e-11 | 4.464e-12 | 3391.943574136 | 3391.943574111 | 0.000000025 |
| 40 | 1e-3 | in | shell_2open | FaceId(10) | inner | cone | carrier_center_or_radius_drift | 40 | 3.704e-11 | 3.894e-12 | 2239.996134330 | 2239.996134305 | 0.000000025 |
| 40 | 1e-3 | in | shell_3open | FaceId(12) | inner | cone | carrier_center_or_radius_drift | 36 | 3.633e-11 | 1.105e-12 | 1919.998067827 | 1919.998067819 | 0.000000008 |
| 200 | 1e-4 | out | shell_1open | FaceId(9) | inner | extrusion | shell_refit_none | 32 | 2.355e-12 | 9.020e-14 | 230500.068838747 | 230500.068879192 | -0.000040445 |
| 200 | 1e-4 | out | shell_2open | FaceId(10) | inner | extrusion | shell_refit_none | 32 | 2.287e-12 | 9.094e-14 | 145000.002410302 | 145000.002458362 | -0.000048060 |
| 200 | 1e-4 | out | shell_3open | FaceId(12) | inner | extrusion | shell_refit_none | 37 | 2.287e-12 | 1.047e-13 | 122500.000868940 | 122500.001229198 | -0.000360258 |
| 200 | 1e-4 | in | shell_1open | FaceId(9) | inner | extrusion | shell_refit_none | 32 | 1.625e-12 | 4.186e-14 | 230499.931155556 | 230499.931120859 | 0.000034697 |
| 200 | 1e-4 | in | shell_2open | FaceId(10) | inner | extrusion | shell_refit_none | 32 | 2.456e-12 | 7.293e-14 | 144999.997584045 | 144999.997541695 | 0.000042350 |
| 200 | 1e-4 | in | shell_3open | FaceId(12) | inner | extrusion | shell_refit_none | 37 | 2.509e-12 | 8.018e-14 | 122499.998812930 | 122499.998770864 | 0.000042066 |
| 200 | 1e-3 | out | shell_1open | FaceId(9) | inner | cone | carrier_center_or_radius_drift | 28 | 7.672e-10 | 5.736e-12 | 230500.688791846 | 230500.688794239 | -0.000002393 |
| 200 | 1e-3 | out | shell_2open | FaceId(10) | inner | cone | carrier_center_or_radius_drift | 28 | 7.672e-10 | 5.736e-12 | 145000.024584393 | 145000.024586191 | -0.000001798 |
| 200 | 1e-3 | in | shell_1open | FaceId(9) | inner | cone | carrier_center_or_radius_drift | 29 | 7.672e-10 | 6.998e-12 | 230499.311211768 | 230499.311210906 | 0.000000862 |
| 200 | 1e-3 | in | shell_2open | FaceId(10) | inner | cone | carrier_center_or_radius_drift | 29 | 7.672e-10 | 6.998e-12 | 144999.975419385 | 144999.975419525 | -0.000000140 |
| 200 | 1e-3 | in | shell_3open | FaceId(12) | inner | cone | carrier_center_or_radius_drift | 28 | 7.672e-10 | 7.000e-12 | 122499.987711298 | 122499.987711429 | -0.000000131 |
| 200 | 1e-2 | out | shell_1open | FaceId(9) | inner | cone | carrier_center_or_radius_drift | 32 | 1.357e-10 | 2.857e-13 | 230506.888174245 | 230506.888173897 | 0.000000348 |
| 200 | 1e-2 | out | shell_2open | FaceId(10) | inner | cone | carrier_center_or_radius_drift | 32 | 1.374e-10 | 2.857e-13 | 145000.246119313 | 145000.246119130 | 0.000000183 |
| 200 | 1e-2 | in | shell_1open | FaceId(9) | inner | cone | carrier_center_or_radius_drift | 32 | 6.767e-11 | 1.340e-12 | 230493.112340433 | 230493.112340528 | -0.000000095 |
| 200 | 1e-2 | in | shell_2open | FaceId(10) | inner | cone | carrier_center_or_radius_drift | 32 | 6.767e-11 | 1.215e-12 | 144999.754452326 | 144999.754452453 | -0.000000127 |
| 200 | 1e-2 | in | shell_3open | FaceId(12) | inner | cone | carrier_center_or_radius_drift | 32 | 6.766e-11 | 1.215e-12 | 122499.877392750 | 122499.877392892 | -0.000000142 |

## Table 2: `stage2_T.tsv` (Item 5 — Cause A in its ruled form, private change `T.diff`, nothing kept)

Private patch saved at `/private/tmp/claude-501/s/283008210176/scratchpad/agy/shallowarc1/T.diff` and reverted from `crates/engine/` immediately after measurement. Full 704-cell table saved at `/private/tmp/claude-501/s/283008210176/scratchpad/agy/shallowarc1/stage2_T.tsv`.

Measured with `(V)` in:

| Transition `(V)` -> `(V + T)` (704 cells) | Count |
| --- | ---: |
| `off outside its written doubt` -> `right to the written digit` | **34** |
| `off outside its written doubt` -> `off within its written doubt` | **4** |
| `off outside its written doubt` -> `failed with a sentence` | **1** |
| `off outside its written doubt` -> still `off outside its written doubt` | **0** |
| `off within its written doubt` -> `right to the written digit` | **9** |
| `off within its written doubt` -> `off within its written doubt` (unchanged) | **2** |
| `right to the written digit` -> `failed with a sentence` | **0** |
| `right to the written digit` -> `off` or `within` | **0** |
| `right to the written digit` -> `right`, **changed digits or step** | **20** (2 finer, 18 coarser: 7 text + 11 step-only) |
| `right to the written digit` -> `right`, unchanged text & step | 586 (521 exact + 65 triangles) |
| `exact` `off and written as exact` / `off within` / `failed` (unchanged) | 48 (33 + 8 + 7) |
| **Total** | **704** |

- **Tracked parts (`1,345` `.solid` files, `tracked_T.rs`):** `1,345/1,345` opened, `891` body roots, `1,054` closed sketch profile arcs, `248` body-recipe arcs -> **`0` arcs** hit `steps > by_tol` or `steps == 1`. **0 tracked `.solid` parts change.**
- **`tools/gate/volumes.txt` under `(V + T)`:** ran `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 tools/gate/volumes.sh` -> exit `0`, **`volumes: 39 bodies compared, 0 not compared, all as recorded`** (`287.2 s` CPU). **0 lines of `tools/gate/volumes.txt` would change.**

Every cell in `off_to_failed` (1) and `right_changed_digits` (20) under `(V + T)`:

| transition | cell | direction | `(V)` step & text | `(V + T)` step & text | why |
| --- | --- | --- | --- | --- | --- |
| `off_to_failed` | `w=200 s=1e-1 out shell_3open` | failed | `0.001` `about 200 x 100 x 50 mm, about 122500 mm3` | `This curved multi-opening shell needs the exact kernel.` | 3 chords (`bow 0.0111 <= 0.02 mm`) expose the curved outer wall instead of hollowing a fake flat box |
| `right_changed_digits` | `w=40 s=1e-1 out hole` | **finer** | `100` `about 40 x 20.1 x 10 mm, about 7800 mm3` | `10` `about 40 x 20.089 x 10 mm, about 7770 mm3` | `bow 0.1 > 0.02 mm` subdivided `2 -> 3` chords (`bow 0.0111 <= 0.02 mm`), lowering facet standoff error |
| `right_changed_digits` | `w=40 s=1e-1 in hole` | **finer** | `100` `about 40 x 20 x 10 mm, about 7700 mm3` | `10` `about 40 x 20 x 10 mm, about 7720 mm3` | `bow 0.1 > 0.02 mm` subdivided `2 -> 3` chords (`bow 0.0111 <= 0.02 mm`), lowering facet standoff error |
| `right_changed_digits` | `w=5 s=1e-5 out fillet` | **coarser** (text) | `0.001` `about 124.933 mm3` | `0.01` `about 124.93 mm3` | 1-chord arc (`bow <= 0.02 mm`) adds dropped segment area × depth to doubt |
| `right_changed_digits` | `w=5 s=1e-5 in fillet` | **coarser** (text) | `0.001` `about 124.933 mm3` | `0.01` `about 124.93 mm3` | 1-chord arc adds dropped segment area × depth to doubt |
| `right_changed_digits` | `w=5 s=1e-4 out hole` | **coarser** (text) | `0.01` `about 121.07 mm3` | `0.1` `about 121.1 mm3` | 1-chord arc adds dropped segment area × depth to doubt |
| `right_changed_digits` | `w=5 s=1e-4 in hole` | **coarser** (text) | `0.01` `about 121.07 mm3` | `0.1` `about 121.1 mm3` | 1-chord arc adds dropped segment area × depth to doubt |
| `right_changed_digits` | `w=40 s=1e-4 out fillet` | **coarser** (text) | `0.1` `about 7991.4 mm3` | `1` `about 7991 mm3` | 1-chord arc adds dropped segment area × depth to doubt |
| `right_changed_digits` | `w=40 s=1e-3 out hole` | **coarser** (text) | `1` `about 7749 mm3` | `10` `about 7750 mm3` | 1-chord arc adds dropped segment area × depth to doubt |
| `right_changed_digits` | `w=200 s=1e-2 in hole` | **coarser** (text) | `100` `about 992100 mm3` | `1000` `about 992000 mm3` | 1-chord arc adds dropped segment area × depth to doubt |
| `right_changed_digits` | `w=5 s=1e-4 out shell_3open` | **coarser** (step only) | `0.001` `about 35 mm3` | `0.01` `about 35 mm3` | 1-chord arc doubt widens step; integer value unchanged |
| `right_changed_digits` | `w=5 s=1e-3 out shell_3open` | **coarser** (step only) | `0.001` `about 35 mm3` | `0.1` `about 35 mm3` | 1-chord arc doubt widens step; integer value unchanged |
| `right_changed_digits` | `w=20 s=1e-4 out shell_3open` | **coarser** (step only) | `0.001` `about 480 mm3` | `0.1` `about 480 mm3` | 1-chord arc doubt widens step; integer value unchanged |
| `right_changed_digits` | `w=40 s=1e-4 out shell_3open` | **coarser** (step only) | `0.001` `about 1920 mm3` | `0.1` `about 1920 mm3` | 1-chord arc doubt widens step; integer value unchanged |
| `right_changed_digits` | `w=40 s=1e-4 in shell_3open` | **coarser** (step only) | `0.001` `about 1920 mm3` | `0.1` `about 1920 mm3` | 1-chord arc doubt widens step; integer value unchanged |
| `right_changed_digits` | `w=200 s=1e-7 out shell_1open` | **coarser** (step only) | `0.001` `about 230500 mm3` | `0.01` `about 230500 mm3` | 1-chord arc doubt widens step; integer value unchanged |
| `right_changed_digits` | `w=200 s=1e-7 out shell_2open` | **coarser** (step only) | `0.001` `about 145000 mm3` | `0.01` `about 145000 mm3` | 1-chord arc doubt widens step; integer value unchanged |
| `right_changed_digits` | `w=200 s=1e-7 out shell_3open` | **coarser** (step only) | `0.001` `about 122500 mm3` | `0.01` `about 122500 mm3` | 1-chord arc doubt widens step; integer value unchanged |
| `right_changed_digits` | `w=200 s=1e-7 in shell_1open` | **coarser** (step only) | `0.001` `about 230500 mm3` | `0.01` `about 230500 mm3` | 1-chord arc doubt widens step; integer value unchanged |
| `right_changed_digits` | `w=200 s=1e-7 in shell_2open` | **coarser** (step only) | `0.001` `about 145000 mm3` | `0.01` `about 145000 mm3` | 1-chord arc doubt widens step; integer value unchanged |
| `right_changed_digits` | `w=200 s=1e-7 in shell_3open` | **coarser** (step only) | `0.001` `about 122500 mm3` | `0.01` `about 122500 mm3` | 1-chord arc doubt widens step; integer value unchanged |

## Commits (facade first)

1. **`5264d3bd`** — `shell_check: measure face offset directly when carrier refit fails or drifts (N-523)` (`vendor/csg_brep_model/src/ops/shell_check.rs` only; nothing under `vendor/csg_brep`; includes Item 4 wrong-offset unit tests).
2. **`0d048d2e`** — `tests: exact Shell replay and chord/bow table on shallow arcs (N-523)` (`crates/engine/tests/shallow_arc_shell.rs`: replay cells + 60-cell chord/bow exact table through `MeshEngine`).
3. **`40348f97`** — `changelog: record shallowarc1 exact Shell check repair and what stays open (N-523)` (`CHANGELOG.md`).

## Take-out proof

With nothing else running, checked out `vendor/csg_brep_model/src/ops/shell_check.rs` from `main` (removing the sampled measure) and ran `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid-engine --test shallow_arc_shell -- --nocapture`, then immediately restored `HEAD`:

- **Exit:** `101` (`0 passed; 2 failed; 0 ignored`; `4.53 s`).
- `shallow_arc_replay_cells_build_exact_to_the_hand_figure` failed immediately at line 148:
  `1-open shallow-arc shell must be exact, got fallback: Some("the exact kernel could not verify a normal offset of 2 mm on every shell face")`.
- `shallow_arc_shell_table_over_chords_and_bows_is_exact_to_hand_figure` failed on all 60 cells with the same `could not verify a normal offset` fallback.
- Restored `vendor/csg_brep_model/src/ops/shell_check.rs` to `HEAD` (`git status --short` empty).

## Final runs on HEAD `40348f97`

All run serially with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, `--release --offline`:

| Run | Command | Exit | Passed | Failed | Ignored | Wall s | Log |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | `cargo test --release --offline -p solid-engine --no-fail-fast` | `0` | `482` (49 binaries) | `0` | `0` | `545` | `run1_engine.log` |
| 2 | `cargo test --release --offline -p solid-model --no-fail-fast` | `0` | `919` (102 binaries) | `0` | `4` | `6400` | `run2_model.log` |
| 3 | `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | `0` | `43` (4 binaries) | `0` | `0` | `167` | `run3_guards.log` |
| 4 | `tools/gate/volumes.sh` | `0` | `39` compared (`0` diff, `0` not compared) | `0` | `0` | `269` (`262.4` CPU s) | `run4_volumes.log` |
| 5 | `cargo test --release --offline -p makepad-csg-brep-model --no-fail-fast` | `0` | `49` (14 binaries) | `0` | `10` | `2694` | `run5_facade.log` |

## What was not run

- `demos/*.sh` and the full `solid` (`app`) UI crate tests (not changed and not requested for Stage 2).
- No hidden `solid` windows were started in Stage 2.

## Final git state (`Sat Dec 19 16:19:49 PST 2026`)

`git log --oneline main..HEAD`:
```text
40348f97 (HEAD -> shallowarc1) changelog: record shallowarc1 exact Shell check repair and what stays open (N-523)
0d048d2e tests: exact Shell replay and chord/bow table on shallow arcs (N-523)
5264d3bd shell_check: measure face offset directly when carrier refit fails or drifts (N-523)
```

`git status --short`: *(empty)*
