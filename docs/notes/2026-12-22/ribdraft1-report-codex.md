# `ribdraft1`: which figure is right for a Shell on a drafted block with a Rib. The engineer's report (Codex, sandbox on), 2026-12-22

Saved by the architect at its end (run 08:29 to 08:38), verbatim. Brief: `ribdraft1-brief.md`. Its programs and tables are in `ribdraft1-evidence/` (all but `facets.tsv`, 47 MB, which `probe.rs` writes again). Branch `ribdraft1` at `e411f75b`, nothing committed.

---

**The hand figure is right.** The 0.5 mm Shell with one opening should measure **8007.189423064 mm³ and 32168.790964589 mm²**. The Rib stands on the flat top, clear of every leaning wall. Shell uses the distant walls’ slopes to widen the cavity under the Rib. That removes an extra 0.218445520 mm³ and reduces measured area by 0.844961645 mm². All 24 drafted rows miss both written steps.

## 1. Replay

On `ribdraft1` at `e411f75b`, `probe.rs` used the supplied `rib.rs`, the stock builder from `docs.rs` and tagged documents. Every call used `build_within` with 120 CPU seconds. Routes 0, 1 and 2 are `new`, `for_command` and `mesh_only`. All three agree on each row. [replay.tsv](replay.tsv) gives all 24 raw values, written values, steps and comparisons with R9. All match R9. Both steps are 0.001 throughout. I applied the three-decimal writer in `app/src/fields.rs` to `shown()`, which retains full precision at that step. The 48 box and straight controls pass in [controls.tsv](controls.tsv).

| Wall mm | Openings | Written mm³ | Written mm² | Plane mm³ | Plane mm² |
|---:|---:|---:|---:|---:|---:|
| 0.5 | 1 | 8006.971 | 32167.946 | 8007.189423064 | 32168.790964589 |
| 0.5 | 2 | 7902.471 | 31779.946 | 7902.689423064 | 31780.790964589 |
| 1 | 1 | 15779.171 | 31838.465 | 15779.987579319 | 31839.982276313 |
| 1 | 2 | 15599.171 | 31534.465 | 15599.987579319 | 31535.982276313 |
| 2 | 1 | 30631.261 | 31191.499 | 30634.064329442 | 31193.840856817 |
| 2 | 2 | 30375.261 | 31031.499 | 30378.064329442 | 31033.840856817 |
| 5 | 1 | 69865.039 | 29346.556 | 69873.914365367 | 29347.224254764 |
| 5 | 2 | 69765.039 | 29426.556 | 69773.914365367 | 29427.224254764 |

The original built every time. XZ maps sketch v to −Z. The first ray goes from z = 46 toward 40 at x = −10 and hits the lid. `rib.rs::close` reports an open first end when that ray misses the section. I reproduced this by opening both caps before Rib. Reversing the sketch sign alone built a different Rib ([sign.tsv](sign.tsv)). The reviewer’s exact inputs are unavailable, so their cause remains unconfirmed.

## 2. First divergence

[stages.tsv](stages.tsv) compares all routes. The supplied Rib arithmetic is in `notes/ribdraft1-recipe/rib.rs` lines 18–27. I separated its stock terms at zero inset and then included the Rib. `hand.rs` has no Rib calculation.

| Stage | Engine raw mm³ | Hand mm³ | Engine raw mm² | Hand mm² |
|---|---:|---:|---:|---:|
| Stock | 185356.80000000002 | 185356.8 | 20282.71248594127 | 20282.712485941272 |
| With Rib | 188236.80000000002 | 188236.8 | 21050.71248594127 | 21050.712485941272 |
| Shell 0.5, one opening | 8006.970977543252 | 8007.189423063566 | 32167.946002943965 | 32168.790964588712 |

Both measures first diverge at Shell. The hand calculation agrees with the independent planes within 3 × 10⁻¹¹ across the three stages.

## 3. Independent construction

[planes.py](planes.py) reads no files. [planes.tsv](planes.tsv) gives exact coefficients of 1 and √10009 and nine-place results. I used k = 3/100 and s = √10009/100. The stock occupies 0 ≤ z ≤ 40 with |x| + kz ≤ 40 and |y| + kz ≤ 30. At z = 40 its half-widths are 38.8 and 28.8. The centred pocket extrusion adds |x| ≤ 10, |y| ≤ 6 from z = 40 to 52. Neither end encounters a leaning face.

For wall t, subtract a cavity with stock limits 40 − st and 30 − st, from z = 0 to 40 − t. Join its rectangular extension there, with half-widths 10 − t and 6 − t, up to 52 − t or 52 when the Rib roof is open. The bottom is always open. This uses the sharp intersections specified for flat faces in `docs/ARCHITECTURE.md` and decision N-660. The horizontal shoulder loses the extension footprint. Each opening removes its aperture from both closed skins.

I summed face trapezoids and signed pyramids to the origin. Three times each pyramid’s volume is its projected face area times the corresponding plane intercept. Fraction pairs preserve the radical exactly. Integer square-root bounds certify the decimal rounding.

## 4. Fault and reach

In `crates/engine/src/shell.rs:381,399–459`, `exact_shell` falls through to `wall_layers` because the stock with Rib is nonconvex, nonrectilinear and nonprismatic. It sweeps one polyhedron made from **all** face normals over every retained triangle. At depth d below the shoulder, 0 ≤ d ≤ t, its horizontal reach is min(t, st − |k|d). The cavity therefore flares on four sides once d exceeds t(s − 1)/|k|.

At z = 39.5 the inner corner should be (9.5, 5.5). The returned display vertices give (9.514775276, 5.514775276). The strip narrows to the requested widths near z = 39.992502. [witness.tsv](witness.tsv) finds all four strips on all 114 built drafted Rib-then-Shell rows. [sweep.py](sweep.py) and [sweep.tsv](sweep.tsv) predict 0.218445473 mm³ extra air for the example. Across the original 24 the largest raw residuals against that construction are 4.79 × 10⁻⁸ mm³ and 3.87 × 10⁻¹⁰ mm².

**No exact B-rep was returned.** `crates/engine/src/exact/recipe.rs:362` requires a circular sketch for an exact draft. Both exact-capable routes report that reason and return triangles. The mesh-only route gives the same wrong body. [tracked.tsv](tracked.tsv) covers 1,348 tracked parts, 31 with Rib, 109 with Shell, **zero with both**.

## 5. Variations

[side.tsv](side.tsv) adds 336 route rows. I interpreted the other pair as turning the Rib 90° onto YZ, since the recipe never touches the outer sides. I crossed both orientations and slopes ±0.03 with walls 0.05, 0.5, 1, 2 and 5 and both opening sets.

- Of 96 additional Shell-after-Rib rows, 90 built and missed both steps. Six valid outward-draft XZ rows at 2 mm were refused for walls and cavity, both opening sets on all routes. YZ built at that setting and was wrong. All 0.05 mm rows missed both steps.
- Outward draft also straightens the bottom of the cavity for the first t(s − 1)/|k|. At 0.5 the opening reaches x = 39.5 instead of 39.499775051 ([bottom.tsv](bottom.tsv)). The sweep prediction including this effect is within 0.000025 mm³ and 0.0000015 mm² on the additional builds.
- Shell first gives 120 correct intermediate shells. With the bottom open, adding the solid Rib adds 2880 mm³ and 768 mm², correct in 60/60. With both caps open the Rib has no support, correctly refused in 60/60. I judged these by the planes. The plain-stock helper in `hand.rs:15` caps height by y/(2k), invalid for negative k.

## Runs and hand-back

[runs.tsv](runs.tsv) records commands and starts from `date` on 2026-12-22 PST. Zero seconds means within one clock second. Release, offline, four build jobs and four test threads, sequential foreground runs.

| Start | Run | Exit | Seconds | Count |
|---|---|---:|---:|---|
| 08:29:49 | Libraries | 0 | 16 | 2 crates |
| 08:30:50 | Direct rustc | 1 | 0 | 2 missing crate errors, dependency directory absent |
| 08:31:02 | Standalone Cargo probe build | 0 | 188 | 1 binary |
| 08:34:13 | Planes | 0 | 0 | 102 bodies |
| 08:34:13 | Sweep | 0 | 0 | 10 cases |
| 08:34:13 | Tracked scan | 0 | 1 | 1,348 files |
| 08:34:14 | Engine | 0 | 67 | 417 calls, 319 triangle, 32 exact, 66 refused |
| 08:35:27 | Comparison | 0 | 0 | 417 rows |
| 08:35:27 | Face inspection | 0 | 15 | 456 strips |
| 08:36:13 | Audit | 0 | 0 | 417 rows, 108 bottom measurements, assertions passed |

Programs and outputs are beside this report in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/ribdraft1/`. The standalone manifest points at this worktree. After the successful probe build command in `runs.tsv`, run `export P=/private/tmp/claude-501/s/283008210176/scratchpad/codex/ribdraft1` and `bash "$P/check.sh"` from the worktree.

Measurement only. No repair, trial commits, vendor changes, app, window, demos or full suites. Process listing, priority and load checks were excluded by the brief. `git status --short` was empty. All foreground runs exited and nothing of mine is still running.
