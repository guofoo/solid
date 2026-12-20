# `chamfersize1` round 6 report (decision N-628)

- **Start:** `Sun Dec 20 09:39:07 PST 2026` (from `date`)
- **End:** `Sun Dec 20 10:14:00 PST 2026` (from `date`)
- **Worktree / branch:** `/Users/edwardtan/git/solid-new/.worktrees/new/agyC`, branch `chamfersize1` (`90f45e7e..69fe6dce`)
- **Files changed:** only [app/src/mass_properties/about.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyC/app/src/mass_properties/about.rs) and [CHANGELOG.md](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyC/CHANGELOG.md) (nothing under `vendor/`, no product code under `crates/` or `app/`).

---

## 1. The two `CHANGELOG.md` passages as they now read

Both readings of `docs/notes/2026-12-15/review-bq-evidence/parts/m-rect-top-together.solid.unchecked` (item 7, `BTrio`) were verified directly from runs of ours:
- On `main` (`f4a5bd7e`): `MAIN_TWIN BTrio id=7 30 x 40 x 15 mm, volume 10126.35 mm3 | Mass 10.126 g | area 3793.59 mm2, centre (-0.245, 24.208, -0.229)`
- On `chamfersize1` (`ea3b8379` / `69fe6dce`): `CASE BTrioFallback about 30 x 40 x 15 mm, about 10100 mm3 | Mass about 10.1 g | about 4000 mm2, centre (0, 24, 0) (approximate)`

Header updated to include `N-628`.

### Saved-parts passage ([CHANGELOG.md](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyC/CHANGELOG.md#L141-L152))

> A saved part whose Chamfer bordered a face curving across the bevel (such as a
> flat cut along a cylinder) or ran on round a Fillet on a tapered or slanted
> wall (where the dihedral angle varies along the Fillet arc, such as a Chamfer
> on the side edge of a tapered Loft after a Fillet on its bottom edge) now
> opens as "about" with the reason in Properties; where the pick ran on round a
> Fillet, the Chamfer is cut along the picked edge only, and the Fillet's arc and
> the edge beyond it — which the pick ran on to and the build before this version
> cut — are left sharp (for example
> `docs/notes/2026-12-15/review-bq-evidence/parts/m-rect-top-together.solid.unchecked`
> reads "volume 10126.35 mm3" on the build before this version and "about 10100 mm3"
> here, with the bottom edge uncut).

### Still-open passage ([CHANGELOG.md](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyC/CHANGELOG.md#L156-L170))

> - A Chamfer on an edge where either face curves across the bevel (such as a
>   flat cut along a cylinder, a cut sphere or torus, a bent Sweep's cap, or a
>   one-sided bumped Loft) or where the bevel cannot stay at Size along its whole
>   length (such as an edge whose angle varies along its length — including a
>   side-edge Chamfer that runs on round a Fillet on a tapered Loft wall — turns
>   from an outside to an inside corner, or has a hidden single-span bump) has no
>   exact equal-distance cut yet. The exact kernel refuses it in plain words and Solid
>   falls back to the triangle route — unless the chamfer does not fit, the kernel
>   itself cannot build on that surface kind, or the triangle route cannot build
>   the cut either, in which case the refusal is shown directly. Where the pick ran
>   on round a Fillet on a tapered Loft wall onto a tangent edge (such as
>   `m-rect-top-together.solid.unchecked`), the triangle fallback cuts the picked
>   edge only and leaves the Fillet's arc and the edge beyond it sharp
>   (`chamferchain1`, decision N-628). (A twisted Loft is already built
>   approximately upstream before Chamfer runs.)

---

## 2. Test names and uncut-chain assertion ([app/src/mass_properties/about.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyC/app/src/mass_properties/about.rs))

- Renamed `flat_pair_trio_hand` to `flat_pair_trio_picked_edge_only_hand` ([about.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyC/app/src/mass_properties/about.rs#L567-L576)), with doc comments at the function and at both call sites ([about.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyC/app/src/mass_properties/about.rs#L409-L413), [about.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyC/app/src/mass_properties/about.rs#L471-L475)) stating that the figure integrates the picked side edge's bevel plane alone, carried down until it runs out on the Fillet, leaving the tangent chain's other two edges (the Fillet arc and the bottom `+X` edge) sharp (`chamferchain1`, N-628).
- Added `assert_bottom_plus_x_edge_uncut(name: &str, m: &Mesh, k: f64)` ([about.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyC/app/src/mass_properties/about.rs#L194-L230)), commented as a known departure to be removed with `chamferchain1` (N-628) so that whoever makes the triangle route follow tangent chains gets a red test pointing to `flat_pair_trio_picked_edge_only_hand` and the `chamfersize1` CHANGELOG note:
  - Inspects every mesh vertex on the bottom cap (`|y| <= 1e-3 * k`):
    1. `max_x` is within `1e-3 * k` of `8.0 * k` (un-chamfered bottom `+X` edge);
    2. the bottom-back corner `(8.0 * k, 0, -4.0 * k)` exists within `1e-3 * k`;
    3. a vertex on `x = 8.0 * k` exists at the Fillet tangency end (`z ∈ (2.0 * k, 2.3 * k)`);
    4. zero vertices on `y = 0` lie set back inside the bottom `+X` chamfer band (`x ∈ (6.5 * k, 8.0 * k - 1e-3 * k)`, `z ∈ (-4.0 * k + 1e-3 * k, 2.1 * k)`).
  - Called on both the `exact_refused` fallback mesh and the `mesh_only` mesh for all six cells (`F1Pair`, `F1Trio`, `F2Pair`, `F2Trio`, `BPair`, `BTrio`; 12 calls in all).

---

## 3. Exact-twin raw-volume assertions and tolerances

Added direct raw-volume assertions on every exact twin against `Part::volume`:
- In `interpolated_lofts_and_exact_twins` ([about.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyC/app/src/mass_properties/about.rs#L418-L424)):
  `assert!((twin.volume - expected).abs() <= 1e-4 * k.powi(3), "{name} exact twin {:.9} vs {expected:.9} (tol {tol})", twin.volume);`
  (keeping the existing `!round && k == 1.` Properties `read()` assertion intact).
- In `review_bq_saved_files` ([about.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyC/app/src/mass_properties/about.rs#L487-L493)):
  `assert!((twin.volume - expected).abs() <= 1e-4, "{name} exact twin {:.9} vs {expected:.9} (tol {tol})", twin.volume);`

**Tolerance:** `tol = 1e-4 * k.powi(3)` mm³ (`1e-4` mm³ at `k = 1`, `8e-4` mm³ at `k = 2`).

| Cell(s) | Hand figure (mm³) | Exact twin (mm³) | `\|twin - hand\|` (mm³) | Old-vs-new law gap (mm³) | Tolerance (mm³) | Law separation / tol |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `R1Chamfer` | `17086.942805899` | `17086.942805904` | `5.10e-9` | `18.506893` | `1e-4` | `185,069x` |
| `R1Pair` | `17059.586398708` | `17059.586398725` | `1.74e-8` | `18.506893` | `1e-4` | `185,069x` |
| `R1Trio` | `16274.188235310` | `16274.188235324` | `1.38e-8` | `18.506893` | `1e-4` | `185,069x` |
| `R2Chamfer` | `136695.542447192` | `136695.542447233` | `4.18e-8` | `148.055144` | `8e-4` | `185,069x` |
| `R2Pair` | `136476.691189661` | `136476.691189799` | `1.38e-7` | `148.055144` | `8e-4` | `185,069x` |
| `R2Trio` | `130193.505882481` | `130193.505882591` | `1.10e-7` | `148.055144` | `8e-4` | `185,069x` |
| `BChamfer` / `F1Chamfer` | `10891.781651016` | `10891.781651016` | `3.87e-10` | `2.836461` | `1e-4` | `28,365x` |
| `BSide` / `F1Side` | `10886.289750018` | `10886.289750018` | `1.53e-10` | `0.603297` | `1e-4` | `6,033x` |
| `F1Bottom` | `10898.639226815` | `10898.639226815` | `4.64e-10` | `1.291317` | `1e-4` | `12,913x` |
| `F2Chamfer` | `87134.253208131` | `87134.253208131` | `8.73e-11` | `22.691689` | `8e-4` | `28,365x` |
| Coarsest non-Chamfer (`F2Fillet`) | `87163.170396624` | `87163.170426614` | `2.999e-5` | — | `8e-4` | (`26.7x` headroom) |

---

## 4. Take-outs (each alone on `69fe6dce`, restored via `git checkout HEAD -- app/src/mass_properties/about.rs`)

1. **Round figure alone back to `63.71602470688`:**
   - Result: **RED** (`interpolated_lofts_and_exact_twins` FAILED; `review_bq_saved_files` ok; exit 101; 1 passed, 1 failed, 0 ignored; 2.32 s test / 11 s wall; count before run = 1).
   - Panic line:
     `thread 'mass_properties::about::interpolated_lofts_and_exact_twins' (324530495) panicked at app/src/mass_properties/about.rs:420:21:`
     `R1Chamfer exact twin 17086.942805904 vs 17068.435912869 (tol 0.0001)`
   - Restored cleanly.

2. **All four old figures back (`63.71602470688`, `17.721476766321`, `10899.930543519402`, `10886.893046673818`):**
   - Result: **BOTH TESTS RED** (`review_bq_saved_files` FAILED AND `interpolated_lofts_and_exact_twins` FAILED; exit 101; 0 passed, 2 failed, 0 ignored; 0.06 s test / 4 s wall; count before run = 1 — waited while count printed 2 before starting).
   - Panic lines:
     - `thread 'mass_properties::about::review_bq_saved_files' (324668577) panicked at app/src/mass_properties/about.rs:489:13:`
       `BChamfer exact twin 10891.781651016 vs 10888.945189900 (tol 0.0001)`
     - `thread 'mass_properties::about::interpolated_lofts_and_exact_twins' (324668576) panicked at app/src/mass_properties/about.rs:420:21:`
       `F1Chamfer exact twin 10891.781651016 vs 10888.945189900 (tol 0.0001)`
   - Restored cleanly.

3. **`Bottom` alone back to `10899.930543519402`:**
   - Result: **RED** (`interpolated_lofts_and_exact_twins` FAILED; `review_bq_saved_files` ok; exit 101; 1 passed, 1 failed, 0 ignored; 0.35 s test / 4 s wall; count before run = 1).
   - Panic line:
     `thread 'mass_properties::about::interpolated_lofts_and_exact_twins' (324671358) panicked at app/src/mass_properties/about.rs:420:21:`
     `F1Bottom exact twin 10898.639226815 vs 10899.930543519 (tol 0.0001)`
   - Restored cleanly.

4. **`Side` alone back to `10886.893046673818`:**
   - Result: **BOTH TESTS RED** (`review_bq_saved_files` FAILED AND `interpolated_lofts_and_exact_twins` FAILED; exit 101; 0 passed, 2 failed, 0 ignored; 0.33 s test / 4 s wall; count before run = 1).
   - Panic lines:
     - `thread 'mass_properties::about::review_bq_saved_files' (324673537) panicked at app/src/mass_properties/about.rs:489:13:`
       `BSide exact twin 10886.289750018 vs 10886.893046674 (tol 0.0001)`
     - `thread 'mass_properties::about::interpolated_lofts_and_exact_twins' (324673536) panicked at app/src/mass_properties/about.rs:420:21:`
       `F1Side exact twin 10886.289750018 vs 10886.893046674 (tol 0.0001)`
   - Restored cleanly, then re-verified **GREEN** (2 passed, 0 failed, 0 ignored, 21.96 s).

---

## 5. All runs (release, offline, `( ulimit -t 3600; CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 ... )`)

Every run of the app's test binary was preceded by `ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`; none started while the count exceeded 1 (before Take-out 2 the count read `2`, so we waited until it dropped to `1`).

| Run | Count before | Exit | Passed | Failed | Ignored | Test time (wall) |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `main` (`f4a5bd7e`) `review_bq_saved_files --exact --nocapture` (read `BTrio` exact string; restored) | 1 | 0 | 1 | 0 | 0 | 0.46 s (12 s) |
| Pre-commit green check: both `about` tests (`--exact --nocapture`) | 1 | 0 | 2 | 0 | 0 | 25.59 s (61 s) |
| Take-out 1: round figure alone (`63.71602470688`) | 1 | 101 | 1 | 1 | 0 | 2.32 s (11 s) |
| Take-out 2: all four old figures back | 1 (waited from 2) | 101 | 0 | 2 | 0 | 0.06 s (4 s) |
| Take-out 3a: `Bottom` alone (`10899.930543519402`) | 1 | 101 | 1 | 1 | 0 | 0.35 s (4 s) |
| Take-out 3b: `Side` alone (`10886.893046673818`) | 1 | 101 | 0 | 2 | 0 | 0.33 s (4 s) |
| Restored green check on final head `69fe6dce`: both `about` tests (`--exact`) | 1 | 0 | 2 | 0 | 0 | 21.96 s (26 s) |
| Seven source guards on final head `69fe6dce` (`tests::seam::` .. `tests::demo_lines::`) | 1 | 0 | 49 | 0 | 0 | 36.27 s (37 s) |

### Not run (per brief)
- Whole `mass_properties::` filter, whole `solid-model`, `solid-engine`, `makepad-csg-brep-model` crates, `tools/gate/volumes.sh`, demo scripts, and app windows (none requested; no body-building code changed in round 6).

---

## 6. Git state

`git log --oneline 90f45e7e..HEAD`:
```text
69fe6dce (HEAD -> chamfersize1) Document picked-edge-only triangle fallback on tapered Loft fillet chain in CHANGELOG (N-628)
ea3b8379 Assert exact-twin chamfer volumes and uncut fallback chain in mass_properties::about (N-628)
```

`git status --short`:
```text
(empty)
```
