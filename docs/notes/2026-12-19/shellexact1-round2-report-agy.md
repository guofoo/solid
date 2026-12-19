# shellexact1 round 2 (`trim_gap` on closed edges): the agy engineer's report

Handed back on 2026-12-19 at 00:04; saved here at once. Kept as it came (head `6d65471f`).

---

# shellexact1, Round 2 Hand-back (Review CA Finding 4, N-471)

- Started: `Fri Dec 18 22:54:44 PST 2026`
- Finished: `Sat Dec 19 00:03:39 PST 2026`
- Worktree / branch: `/Users/edwardtan/git/solid-new/.worktrees/new/agyD` on `shellexact1` (HEAD `6d65471f`)
- Report folder: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/shellexact1/`
- Full before/after tables beside this report: `round2_gaps.tsv` (440 rows before repair), `round2_gaps_after.tsv` (440 rows after repair), `round2_takeout.txt` (take-out transcript).

---

## 1. Cause as Found (and the Trim-Interval Question)

### Cause
In `vendor/csg_brep_model/src/query.rs::trim_gap`, `dist_to_c3` sampled the 3D edge curve `c3` at `N + 1 = 65` evenly spaced parameters over `[lo3, hi3]` (`samples_3d[0..=64]`), picked the nearest sample `best_i`, and ran golden-section search only on `[at(best_i.saturating_sub(1)), at((best_i + 1).min(N))]`.

On a closed edge (`c3(lo3) == c3(hi3)`), `samples_3d[0]` and `samples_3d[64]` coincide (for `bare-taper.step` and `bare-straight.step` with the perpendicular `+X` Hole, `edge 12` on `face 2` is a closed circular rim with `ivl3 = [0, 4π] = [0, 12.566371]`). For a UV trim sample lying just before `hi3` (within half a `1/64` step of the seam, ~`0.08918 mm` before `4π`), `samples_3d[0]` and `samples_3d[64]` are both closer than `samples_3d[63]`. `Iterator::min_by` returns the first minimum (`best_i = 0`), so the bracket `[at(0), at(1)]` searched only the start side `[0, 4π/64]` and clamped at `t = 0`, returning a false gap of **`8.918266e-2 mm`** against a true dense distance of **`4.528468e-10 mm`** (`bare-taper-hole`) / **`4.386216e-10 mm`** (`bare-straight-hole`). That false gap drove `digits.rs` (`fitted_trims`) to report volume error `2.241 mm³` (window `87190`) and area error `1.592 mm²` (window `13500`) instead of `87190.501` and `13498.878`.

Across all 440 `(edge, face)` pairs measured across 20 bodies before any source change (`round2_gaps.tsv`), **only those 2 closed circular rim pairs** exceeded `dense + 1e-9 mm` (`+8.918266e-2 mm`). Zero other pairs exceeded `dense + 1e-9 mm`, and zero pairs fell below `dense - 1e-12 mm` (`min(before - dense) = -1.430e-13 mm`). No stop condition was met.

### Repair (`vendor/csg_brep_model/src/query.rs::trim_gap` alone, commit `7230daf1`)
Extracted the golden-section loop into `golden(ps, a, c)` and updated `dist_to_c3`:
- When `best_i == 0`, also refine `[at(N - 1), at(N)]` and take the minimum.
- When `best_i == N`, also refine `[at(0), at(1)]` and take the minimum.
- Also take `.min(ps.distance(p0)).min(ps.distance(p1))`.

Nothing under `vendor/csg_brep/` changed; nothing in `crates/engine/src/digits.rs` changed.

### Trim-Interval Question (`uvc.natural_interval()` vs `edge::interval()`)
`trim_gap` rightly samples `uvc` over `uvc.natural_interval()`:
1. In the kernel (`vendor/csg_brep/src/topology/edgeuse.rs`), an `Edgeuse` carries `uv_trim_curve: Option<Curve>` with no separate trim sub-interval, and the kernel's own mass integrator (`vendor/csg_brep/src/mass/integrator/properties.rs:398`) integrates every trim over `trim.natural_interval()`.
2. Across all 440 `(edge, face)` pairs in `round2_gaps.tsv`, **0 pairs** had `uvc.natural_interval() != edge::interval(b, e)`, and the maximum 3D distance between `surf(uvc(uivl.min/max))` and `c3(ivl3.min/max)` (`trim_end_err`) was **`1.100e-10 mm`** (`1.005e-14 mm` on both Hole rims).

---

## 2. Before and After Table

Full 440-row tables (every `(edge, face)` pair queried by `trim_gap`, with `edge`, `face`, `edge_kind`, `closed`, `trim_gap`, 1,025-pt-per-span `dense_gap`, `diff`, `ivl3`, `uivl`, `trim_end_err`, `win_vol`, `hand_vol`, `win_area`, `hand_area`):
- Before repair (at `7f9ee8b8`): `round2_gaps.tsv`
- After repair (at `7230daf1`): `round2_gaps_after.tsv`

### Global Bounds (all 440 pairs across 20 bodies)
- Before repair: `min(trim_gap - dense) = -1.430e-13 mm`, `max(trim_gap - dense) = +8.918e-2 mm` (2 rows over `+1e-9 mm`, both closed Hole rims).
- After repair: `min(trim_gap - dense) = -1.430e-13 mm` (`>= -1e-12 mm`), `max(trim_gap - dense) = +1.521e-14 mm` (`<= +1e-9 mm`). Every single row satisfies `dense - 1e-12 <= trim_gap <= dense + 1e-9`.

### Closed Edges Detail (all 6 closed-edge pairs)

| body | edge | face | kind | before (mm) | after (mm) | dense (mm) | before - dense | after - dense | ivl3 / uivl | trim_end_err |
| --- | ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | --- | ---: |
| `bare-taper-hole` | 12 | 2 | circle | `8.918266e-2` | `4.528371e-10` | `4.528468e-10` | `+8.918e-2` | `-9.720e-15` | `[0, 12.566371]` | `1.005e-14` |
| `bare-straight-hole` | 12 | 2 | circle | `8.918266e-2` | `4.386241e-10` | `4.386216e-10` | `+8.918e-2` | `+2.502e-15` | `[0, 12.566371]` | `1.005e-14` |
| `bare-taper-slant-cyl` | 12 | 0 | curve (ellipse) | `7.086072e-12` | `7.086072e-12` | `7.088698e-12` | `-2.626e-15` | `-2.626e-15` | `[0, 12.661976]` | `3.553e-15` |
| `bare-taper-slant-cyl` | 13 | 2 | curve (ellipse) | `7.088143e-12` | `7.088143e-12` | `7.094771e-12` | `-6.628e-15` | `-6.628e-15` | `[0, 12.661976]` | `3.558e-15` |
| `bare-straight-slant-cyl` | 12 | 0 | curve (ellipse) | `4.983625e-13` | `4.983625e-13` | `5.109080e-13` | `-1.255e-14` | `-1.255e-14` | `[0, 12.661976]` | `3.553e-15` |
| `bare-straight-slant-cyl` | 13 | 2 | curve (ellipse) | `4.960109e-13` | `4.960109e-13` | `5.175276e-13` | `-2.152e-14` | `-2.152e-14` | `[0, 12.661976]` | `3.557e-15` |

### Per-Body Summary (20 bodies, 440 pairs)

| body | pairs | closed | max gap before | max gap after | max dense | max(after-dense) | win vol before -> after | hand vol | win area before -> after | hand area |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- | ---: | --- | ---: |
| `bare-taper-bare` | 16 | 0 | `3.830511e-14` | `3.830511e-14` | `4.845255e-14` | `-5.175e-15` | `87253.333` -> `87253.333` | `87253.333333` | `13436.046` -> `13436.046` | `13436.046330` |
| `bare-straight-bare` | 16 | 0 | `7.324107e-15` | `7.324107e-15` | `3.592459e-14` | `-2.803e-15` | `87253.333` -> `87253.333` | `87253.333333` | `13436.046` -> `13436.046` | `13436.046330` |
| `bare-taper-hole` | 17 | 1 | `8.918266e-2` | `4.528371e-10` | `4.528468e-10` | `-5.175e-15` | **`87190` -> `87190.501`** | `87190.501480` | **`13500` -> `13498.878`** | `13498.878183` |
| `bare-straight-hole` | 17 | 1 | `8.918266e-2` | `4.386241e-10` | `4.386216e-10` | `+2.502e-15` | **`87190` -> `87190.501`** | `87190.501480` | **`13500` -> `13498.878`** | `13498.878183` |
| `bare-taper-fillet` | 16 | 0 | `7.780917e-9` | `7.780917e-9` | `7.780917e-9` | `+6.838e-16` | `87185.772` -> `87185.772` | `87185.772023` | `13366.796` -> `13366.796` | `13366.795986` |
| `bare-straight-fillet` | 12 | 0 | `1.421085e-14` | `1.421085e-14` | `4.311098e-14` | `-2.803e-15` | `87185.772` -> `87185.772` | `87185.772023` | `13366.796` -> `13366.796` | `13366.795986` |
| `bare-taper-fillet-rim` | 18 | 0 | `3.602913e-11` | `3.602913e-11` | `3.606569e-11` | `+3.457e-15` | `87190.566` -> `87190.566` | — | `13370.872` -> `13370.872` | — |
| `bare-straight-fillet-rim` | 4 | 0 | `7.324107e-15` | `7.324107e-15` | `3.592459e-14` | `-1.298e-14` | `87190.566` -> `87190.566` | — | `13370.872` -> `13370.872` | — |
| `bare-taper-cut` | 20 | 0 | `3.648513e-10` | `3.648513e-10` | `3.648497e-10` | `+1.517e-15` | `82053.333` -> `82053.333` | `82053.333333` | `14212.99` -> `14212.99` | `14212.989669` |
| `bare-straight-cut` | 20 | 0 | `7.324107e-15` | `7.324107e-15` | `4.973799e-14` | `-2.803e-15` | `82053.333` -> `82053.333` | `82053.333333` | `14212.99` -> `14212.99` | `14212.989669` |
| `bare-taper-slant-cyl` | 18 | 2 | `7.088143e-12` | `7.088143e-12` | `7.094771e-12` | `-2.626e-15` | `86675.28` -> `86675.28` | `86675.280285` | `13988.585` -> `13988.585` | `13988.584694` |
| `bare-straight-slant-cyl` | 18 | 2 | `4.983625e-13` | `4.983625e-13` | `5.175276e-13` | `-2.803e-15` | `86675.28` -> `86675.28` | `86675.280285` | `13988.585` -> `13988.585` | `13988.584694` |
| `bare-taper-obround-cut` | 24 | 0 | `7.178860e-12` | `7.178860e-12` | `7.186628e-12` | `-5.175e-15` | `85571.28` -> `85571.28` | — | `14491.855` -> `14491.855` | — |
| `flat-1x-t2-open1` (promo off) | 32 | 0 | `3.062070e-6` | `3.062070e-6` | `3.062070e-6` | `+2.225e-15` | `5012.09` -> `5012.09` | `5012.094692` | `5191.43` -> `5191.43` | `5191.430692` |
| `flat-2x-t4-open1` (promo off) | 32 | 0 | `3.092764e-6` | `3.092764e-6` | `3.092764e-6` | `+1.521e-14` | `40096.8` -> `40096.8` | `40096.757534` | `20765.72` -> `20765.72` | `20765.722768` |
| `flat-5x-t20-open1` (promo off) | 32 | 0 | `3.033732e-6` | `3.033732e-6` | `3.033732e-6` | `+1.084e-14` | `1065812` -> `1065812` | `1065812.448910` | `115446.33` -> `115446.33` | `115446.328880` |
| `flat-2x-t1-open1` (promo off) | 32 | 0 | `2.556648e-6` | `2.556648e-6` | `2.556648e-6` | `+6.992e-15` | `11222.4` -> `11222.4` | `11222.378922` | `22625.62` -> `22625.62` | `22625.619585` |
| `flat-2x-t4-closed` (promo off) | 32 | 0 | `3.092764e-6` | `3.092764e-6` | `3.092764e-6` | `+1.408e-14` | `44522.9` -> `44522.9` | `44522.878299` | `22392.53` -> `22392.53` | `22392.534200` |
| `flat-steep-t3-open1` (promo off) | 32 | 0 | `3.756811e-6` | `3.756811e-6` | `3.756811e-6` | `+1.295e-15` | `21864.5` -> `21864.5` | `21864.498756` | `15181.95` -> `15181.95` | `15181.952119` |
| `flat-square-t4-open1` (promo off) | 32 | 0 | `2.836112e-6` | `2.836112e-6` | `2.836112e-6` | `+2.731e-15` | `56915` -> `56915` | `56915.049843` | `29421.4` -> `29421.4` | `29421.397193` |

---

## 3. Commits (`git log --oneline main..shellexact1`)

Round 2 commits (on top of Stage 2 `7f9ee8b8`):
- `7230daf1` `csg_brep_model: search both ends of closed edges in query::trim_gap` (`vendor/csg_brep_model/src/query.rs`)
- `4340ad10` `csg_brep_model: test closed-rim query::trim_gap against dense distance` (`vendor/csg_brep_model/src/query.rs`)
- `ee8c9a8c` `tests: add imported flat-spline STEP body with Hole regression test (shellexact1)` (`crates/engine/tests/shellexact1.rs`)
- `6d65471f` `csg_brep_model: exercise exact closed-circle rim in query::trim_gap test` (`vendor/csg_brep_model/src/query.rs`)

Full branch history (`main..shellexact1`):
```
6d65471f csg_brep_model: exercise exact closed-circle rim in query::trim_gap test
ee8c9a8c tests: add imported flat-spline STEP body with Hole regression test (shellexact1)
4340ad10 csg_brep_model: test closed-rim query::trim_gap against dense distance
7230daf1 csg_brep_model: search both ends of closed edges in query::trim_gap
7f9ee8b8 changelog: note shellexact1 Loft plane promotion and non-plane flat face hold
d4ac7a51 tests: add shellexact1 hand-figure tables, trim-gap fallback test, and switch guard
b509c165 engine: count non-plane flat faces in integrated_area and their trim gaps in fitted_trims
923d1974 csg_brep_model: report non-plane flat faces and UV trim gaps on DisplayProperties
793bde96 csg_brep_model: promote planar Loft faces onto planes on a copy
8be67f3f csg_brep: expose put_planar_face_on_its_plane for facade callers
```

Round 2 diff stat (`7f9ee8b8..HEAD`):
```
 crates/engine/tests/shellexact1.rs | 263 +++++++++++++++++++++++++++++++++++++
 vendor/csg_brep_model/src/query.rs | 185 ++++++++++++++++++++++++--
 2 files changed, 435 insertions(+), 13 deletions(-)
```

`CHANGELOG.md` was left unchanged: the Stage 2 entry (`7f9ee8b8`) contains nothing contradicted by Round 2.

---

## 4. Take-out Proof (`round2_takeout.txt`, `Fri Dec 18 23:33:01 PST 2026`)

With commit `7230daf1` applied in reverse (`git show 7230daf1 | git apply -R`) and nothing else running, both Round 2 tests fail, and `vendor/csg_brep_model/src/query.rs` was immediately restored (`git checkout -- vendor/csg_brep_model/src/query.rs`, `git status --short` empty):

1. Facade closed-rim unit test (`cargo test --release --offline -p makepad-csg-brep-model --lib closed_rim_trim_gap_matches_dense_distance_at_both_ends`, exit `101`):
```
thread 'query::tests::closed_rim_trim_gap_matches_dense_distance_at_both_ends' (298149790) panicked at vendor/csg_brep_model/src/query.rs:599:17:
closed rim trim_gap 8.918378e-2 vs dense at trim samples 1.785916e-6 (diff +8.918e-2)
```

2. Engine imported flat-spline STEP + Hole test (`cargo test --release --offline -p solid-engine --test shellexact1 -- imported_flat_spline_body_with_hole_holds_hand_digits`, exit `101`):
```
thread 'imported_flat_spline_body_with_hole_holds_hand_digits' (298153134) panicked at crates/engine/tests/shellexact1.rs:753:5:
assertion `left == right` failed: hole volume error 2.241e0
  left: 10.0
 right: 0.001
```

(Note: during test authoring, an initial draft of the facade unit test using `create_skin_primitive` + `ops::boolean` produced a marched B-spline rim whose endpoints differed by `2.45e-16` in the direction that broke ties toward sample 64, so it passed on take-out. Catching that in the take-out run led to `6d65471f`, which builds an exact closed circular rim on a degree-1×1 bilinear B-spline face via `ops::hole` + `brep2::replace_surface` and reproduces the exact `+8.918e-2 mm` take-out failure.)

---

## 5. Verification Runs (clean HEAD `6d65471f`, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline)

| Command | Exit | Passed | Failed | Ignored | Elapsed | Log |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `cargo test --release --offline -p makepad-csg-brep-model --lib query::tests::` | 0 | 1 | 0 | 0 | 1s | `r2_run1b_facade_query.log` |
| `cargo test --release --offline -p makepad-csg-brep-model --lib` | 0 | 10 | 0 | 0 | 902s | `r2_run1_facade.log` |
| `cargo test --release --offline -p makepad-csg-brep-model --test kernel_seam_trims --test face_width` | 0 | 3 | 0 | 0 | 76s | `r2_run1c_facade_trims.log` |
| `cargo test --release --offline -p solid-engine --no-fail-fast` | 0 | 473 | 0 | 0 | 375s | `r2_run2_engine.log` |
| `tools/gate/volumes.sh` | 0 | 39 bodies | 0 | 0 | 123s (285.0 s CPU) | `r2_run3_volumes.log` |
| `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 39 | 0 | 0 | 68s | `r2_run4_guards.log` |

All four Stage 2 tables plus the new Round 2 test in `crates/engine/tests/shellexact1.rs` passed (`5 passed; 0 failed; 6.08s`, included in the `solid-engine` run).

---

## 6. What Was Not Run

As instructed by the Round 2 brief:
- The full `makepad-csg-brep-model` integration test suite (only `--lib`, `--lib query::tests::`, `--test kernel_seam_trims`, and `--test face_width` were run; note `--lib` itself ran `a_worker_that_never_replies_times_out_and_receives_no_more_jobs` for 900s and passed).
- `makepad-csg-brep` kernel tests (nothing under `vendor/csg_brep/` changed in Round 2; architect runs on merged tree).
- `solid-model` tests, the app's whole crate (`solid`), and `tools/gate/demos.sh` (architect runs on merged tree on another machine).
- The `solid` binary was never started directly.

---

## 7. `git status --short`

```
(empty)
```
