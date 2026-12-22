# Review DG of the two export tests moved by `shelldrop1` (`107f9081`, read on the batch `ready9c` `a12cf841`): the reviewer's report (agy, Gemini Neon), 2026-12-22

Saved by the architect at 03:24, verbatim (a fresh agy reviewer, 02:47 to 03:22).

---

Clean

## Findings

No blocking findings. Commit `a12cf841` (applying `shelldrop1`'s `107f9081` to `ready9c`) changes test code only inside `#[cfg(test)]` items of `app/src/export.rs` and `app/src/export/step.rs`, preserves what both old approximate-Shell STEP export tests held, adds an exact STEP export + read-back test against the right rolling-offset hand figure (`4296.001879082 mm³`, read back as `4296.001879087 mm³`), and has accurate comments and wording on this tree.

Non-blocking observations recorded under items 3 and 6:
- Reordering `Shell` ahead of `Hole` + `Mirror` in the two old approximate tests shifts `root` from `Shell 1` to `Mirror 1` and means `Hole 1` and `Mirror 1` in those two tests now evaluate only on the triangle fallback path (the exact kernel stops at `Shell 1`); exact-stock `Hole 1` + off-part `Mirror 1` before `Shell 1` is still exercised by the newly added `step_writes_the_drilled_neck_shell_exact`.
- In the hand-figure comment of `step_writes_the_drilled_neck_shell_exact` (`app/src/export/step.rs:553-555`), "two arcs of radius 2 meeting on the centreline 2 - sqrt(3) past the inset, each adding 2 * integral_0^1 (2 - sqrt(4 - u^2)) du = 4 - sqrt(3) - 2 pi / 3" refers grammatically to *each mouth* (not each arc), which matches the formula and code (`2. * mouth`) unambiguously.

---

## 1. Hand figure and derivation

Worked out from the document definition in `HEAD~1:app/src/export/step.rs` before reading `HEAD`'s comments or `notes/review-cq-shelldrop1-report4.md`:

- **Stock outline (`Plane::Xy`, extruded `10 mm` in `z ∈ [0, 10]`):**
  - Left chamber: `[0, 20] × [0, 20]`, area `400 mm²`.
  - Right chamber: `[30, 50] × [0, 20]`, area `400 mm²`.
  - Neck: `[20, 30] × [9, 11]` (length `10 mm`, width `2 mm`), area `20 mm²`.
  - Total stock section `A_stock = 820 mm²`, stock volume `V_stock = 820 × 10 = 8200 mm³`.
- **Through Hole and Mirror:**
  - `Hole` of diameter `2 mm` (`r = 1 mm`, depth `None` = through `z ∈ [0, 10]`) at `(7, 7)`: removes `π r² = π mm²` of section (`10π ≈ 31.415926536 mm³`).
  - `Mirror` across `Plane3::Yz` (`x = 0`, `keep = true`, `whole_body = false`) reflects `(7, 7)` to `(-7, 7)`, outside `x ∈ [0, 50]`, so no second bore cuts the stock.
  - Drilled stock section: `A_drilled = 820 - π mm²`; volume `8200 - 10π ≈ 8168.584073464 mm³`.
- **Shell (wall `t = 2 mm`, top face `z = 10` open):**
  - Floor occupies `z ∈ [0, 2]`, so the cavity spans `z ∈ [2, 10]`, height `h_cav = 8 mm`.
  - All horizontal bottom edges at `z = 0` are convex (`90°`), so no bottom corner blends occur; the 3D Euclidean inward offset by `t = 2` is the vertical prism of the 2D offset over `z ∈ [2, 10]`.
  - **Base chamber cavities (square-mouthed):** each `20 × 20` chamber inset by `2` gives a `16 × 16` square (`[2, 18] × [2, 18]` and `[32, 48] × [2, 18]`), combined area `2 × 256 = 512 mm²`.
  - **Hole's own wall (collar):** the bore face at `r = 1` is not an open face, so offsetting inward into the solid by `t = 2` leaves a cylindrical wall of outer radius `R = 1 + 2 = 3 mm` around `(7, 7)` for `z ∈ [2, 10]`. Its disk `[4, 10] × [4, 10]` lies strictly inside `[2, 18] × [2, 18]` and clear of the neck corners, removing `π R² = 9π mm²` from the left cavity section (equivalently adding an annulus of `π(3² - 1²) = 8π mm²` over height `8`, net `+62π` relative to the undrilled square-mouthed shell `8200 - 8 × 512 = 4104`).
  - **Square-mouthed volume:**
    `V_square = 10(820 - π) - 8(512 - 9π) = 4104 + 62π ≈ 4298.778744523 mm³`.
  - **Where the neck meets each chamber:** the neck (`w = 2 < 2t = 4`) is completely solid, leaving 4 vertical reflex (`270°`) edges at `(20, 9)`, `(20, 11)`, `(30, 9)`, `(30, 11)`. Under a true rolling-ball offset of radius `t = 2`, points in the left mouth `[18, 20] × [9, 11]` belong to the cavity iff they lie outside both disks of radius `2` centred at `(20, 9)` and `(20, 11)`. The two circles intersect on the centreline `y = 10` at `x = 20 - √(2² - 1²) = 20 - √3 ≈ 18.267949`, strictly past `x = 18`. By symmetry across `y = 10` (setting `u = y - 9 ∈ [0, 1]`), each mouth adds cavity area:
    `A_bulge = 2 ∫₀¹ (2 - √(4 - u²)) du = 4 - 2(π/3 + √3/2) = 4 - √3 - 2π/3 ≈ 0.173554090 mm²`.
    (Independently checked via the `[18, 20] × [9, 11]` square of area `4` minus the union of two quarter-disks of radius `2`, whose half-lens overlap is `4π/3 - √3`, giving `4 - (2π - (4π/3 - √3)) = 4 - 2π/3 - √3`.)
  - Across both symmetric mouths and cavity height `8`:
    `V_bulges = 8 × 2 × (4 - √3 - 2π/3) = 64 - 16√3 - 32π/3 ≈ 2.776865441 mm³`.
- **Exact hand volume:**
  `V_exact = V_square - V_bulges = 4040 + (218/3)π + 16√3 ≈ 4296.001879082 mm³`.

**Comparison:**
- **Test (`app/src/export/step.rs:556-559`):** `mouth = 4. - 3f64.sqrt() - 2. * PI / 3.`, `stock_section = 820. - PI`, `cavity_section = 2. * 256. - 9. * PI + 2. * mouth`, `volume = 10. * stock_section - 8. * cavity_section` = `4296.001879082 mm³`. Exact algebraic and numerical match (difference `0`).
- **Review CQ report (`notes/review-cq-shelldrop1-report4.md`):** gives `E = 4 - √3 - 2π/3 = 0.173554090`, `B = 512 - 9π + 2E`, `V = 10A - 8B = 4296.002` (rounded to 0.001), built `4296.001879089`, STEP read-back `4296.001879087`. Exact match; no discrepancy anywhere.

---

## 2. Test code only

Checked directly from `git show --stat HEAD`, `git show --unified=0 HEAD`, and the enclosing item lines in both files:

- Only two files are touched: `app/src/export.rs` (+3/-1) and `app/src/export/step.rs` (+80/-9).
- **`app/src/export.rs`:**
  - Single hunk at lines `402–404` (comment lines above `const SHELL` inside `fn a_step_export_names_what_it_left_out_and_why_one_part_or_two`).
  - Enclosed by `#[cfg(test)]` at line `339`, `mod tests {` at line `340`, closing `}` at line `689`.
- **`app/src/export/step.rs`:**
  - Hunks at lines `488–493`, `502–505`, `523`: enclosed by `#[cfg(test)]` at line `483`, `#[test]` at line `484`, `fn step_explains_an_approximate_surviving_shell_the_same_way_in_the_window_and_cli() {` (lines `485–529`).
  - Hunk at lines `531–591`: new item with doc comment (`531–534`), `#[cfg(test)]` at line `535`, `#[test]` at line `536`, `fn step_writes_the_drilled_neck_shell_exact() {` (lines `537–590`).
  - Hunks at lines `665–669`, `675–677`: inside `pub fn way`, enclosed by `#[cfg(test)]` at line `596`, `pub(super) mod left_out {` (lines `597–727`).

Every changed line stands inside an item guarded by `#[cfg(test)]`.

---

## 3. What the old tests were for

Compared `git show HEAD~1:app/src/export.rs` and `git show HEAD~1:app/src/export/step.rs` beside `HEAD`:

1. **`step_explains_an_approximate_surviving_shell_the_same_way_in_the_window_and_cli` (`app/src/export/step.rs:485-529`):**
   - **Before (`HEAD~1`):** Built `Extrude 1 -> Hole 1 (7,7,10) -> Mirror 1 (YZ, 0; copy at (-7,7) off part) -> Shell 1 (2 mm, open (12,7,10))`. Held that (a) CLI `encode_step` and window `install_history` + `prepare_step` return identical error words (`assert_eq!(cli, window)`) for the approximate surviving Shell (`assert!(!mesh.exact)`), (b) the words contain `"Left out Part 1: approximate:"` and name neither `"Mirror 1"` nor `"Shell 1"`, and (c) `Mirror 1` off the part is not a failure (no `"without Mirror 1"`).
   - **Now (`HEAD`):** Builds `Extrude 1 -> Shell 1 (2 mm, open (12,7,10)) -> Hole 1 (7,7,2) -> Mirror 1 (YZ, 0; copy at (-7,7) off part)`. All three assertions still hold identically: `!mesh.exact`, `cli == window`, `"Left out Part 1: approximate:"` with neither `"Mirror 1"` nor `"Shell 1"`, and `Mirror 1` does not fail (`history.omitted` empty).
2. **`a_step_export_names_what_it_left_out_and_why_one_part_or_two` (`app/src/export.rs:348-436`) and row `"an approximate body"` of `step::left_out::WAYS` (`app/src/export/step.rs:664-678`):**
   - **Before (`HEAD~1`):** Row 4 (`way("an approximate body")`) built the same `Extrude -> Hole -> Mirror -> Shell` document, both alone (`1` part) and beside a `Sphere` (`2` parts), saved to `.solid`, and ran both `--export-step`'s `export_step` and the window's `prepare_step`. Held exact match against `SHELL = "Part 1: approximate: the exact kernel could not offset the shell walls inward by 2 mm"`, exit `1` / no file for 1 part, exit `0` / 1 solid for 2 parts, and `window == cli`.
   - **Now (`HEAD`):** Row 4 uses the `Extrude -> Shell -> Hole -> Mirror` order. Every assertion in `export.rs` is unchanged and still holds identically (same `SHELL` string, same exit statuses, same solids, same `window == cli`, `Mirror 1` not a failure, neither `Mirror 1` nor `Shell 1` named).

**What the new order no longer exercises (in the two old approximate tests):**
- `Shell 1` as the **root / last feature** (`root.name == "Shell 1"`) of an approximate part: `root` is now `Mirror 1`, while `Shell 1` lies below the root. (The check that the part is named `Part 1` rather than `root.name` now tests `root.name == "Mirror 1"`, while `!cli.contains("Shell 1")` tests that an earlier approximate feature is not named, exercising `step.rs:164`'s "what made it so may lie below the last feature".)
- `Hole 1` and off-part `Mirror 1` running on an **exact** B-rep stock prior to an approximate `Shell`: in the new order, the exact kernel fails at `Shell 1` first, so `encode_step` and `build_history` abort exact evaluation at `Shell 1` before reaching `Hole 1` or `Mirror 1`; those two features run only on the triangle/preview path in the two old tests. (Exact-stock `Hole 1` + off-part `Mirror 1` before `Shell 1` *is* still exercised by the new test `step_writes_the_drilled_neck_shell_exact`.)
- A through `Hole` entered on the outer top face `z = 10` (`entry(7., 7.)`) before `Shell` (moved to `step_writes_the_drilled_neck_shell_exact`; the old tests now drill through the shelled floor at `z = 2`).
- *(Note, unchanged from `HEAD~1`)*: `StepRoot::surviving` with a non-empty `history.omitted` and `!mesh.exact` was already unexercised since `c25a5326` stopped `Mirror 1` from failing.

---

## 4. Take-outs

Each take-out was applied alone, run to observe failure on the named test(s), restored cleanly (`git status --short` empty), and rerun to confirm green.

1. **Old order put back in the two old tests** (`Hole` and `Mirror` before `Shell` in `step_explains_an_approximate_surviving_shell_the_same_way_in_the_window_and_cli` and `left_out::way("an approximate body")` in `app/src/export/step.rs`):
   - **Red** (2 failed, exit 101):
     - `thread 'export::step::step_explains_an_approximate_surviving_shell_the_same_way_in_the_window_and_cli' (331013279) panicked at app/src/export/step.rs:505:72: called Option::unwrap() on a None value`
     - `thread 'export::tests::a_step_export_names_what_it_left_out_and_why_one_part_or_two' (331013280) panicked at app/src/export.rs:435:9: 2 of 18 cells differ:`
       `an approximate body, 1 part(s): 0 | Exported 1 body to <place>/way4-1.step | Some(["way4-1"])`
       `an approximate body, 2 part(s): 0 | Exported 2 bodies to <place>/way4-2.step | Some(["way4-2", "way4-2"])`
   - **Restored & green:** 2 passed, 0 failed (exit 0).

2. **New test's hand figure replaced by the square-mouthed figure `4298.779`** (`let volume = 4298.779;` in `step_writes_the_drilled_neck_shell_exact`):
   - **Red** (1 failed, exit 101):
     - `thread 'export::step::step_writes_the_drilled_neck_shell_exact' (331030403) panicked at app/src/export/step.rs:585:9: read back 4296.001879086893 mm3, the hand figure 4298.779`
   - **Restored & green:** 1 passed, 0 failed (exit 0).

3. **Kernel commit `ad86991e` taken out** (`git show ad86991e | git apply -R`, modifying only `vendor/csg_brep/src/offset/offset_executive/p2.rs`):
   - **Red** (1 failed, exit 101) — proves both that `step_writes_the_drilled_neck_shell_exact` is red and that the old order (`Hole` + `Mirror` before `Shell`) is approximate again with the old reason:
     - `thread 'export::step::step_writes_the_drilled_neck_shell_exact' (331037621) panicked at app/src/export/step.rs:562:66: called Result::unwrap() on an Err value: "No exact bodies to export. Left out Part 1: approximate: the exact kernel could not offset the shell walls inward by 2 mm"`
   - **Restored** (`git show ad86991e | git apply`) **& green:** 1 passed, 0 failed (exit 0).

---

## 5. One step to the side

Run in a temporary uncommitted test (`export::step::review_dg_side_probe`, removed immediately afterward) testing both CLI (`encode_step`) and window (`install_history` + `prepare_step`), verifying CLI == window in every case (identical `DATA;` records and words on `Ok`, identical error text on `Err`).

For neck width `w ≤ 4` (half-width `h = w/2`, wall `t = 2`), the rolling-offset hand formula is:
`A_bulge(w) = 4h - h√(4 - h²) - 4 arcsin(h/2)`,
`V(w) = 10(800 + 10w - π) - 8(512 - 9π + 2 A_bulge(w))`,
giving `4198.442214236 mm³` (`w = 1.0`), `4296.001879082 mm³` (`w = 2.0`), and `4464.034474469 mm³` (`w = 3.9`).

| Variation | Order | Exact / Approx | Omitted | Approximation reason | STEP export (CLI = window) | Read-back volume (mm³) | Hand volume (mm³) | `\|diff\|` (mm³) |
| --- | --- | --- | ---: | --- | --- | ---: | ---: | ---: |
| Hole at `(37, 7)` (right chamber) | Hole before Shell | Exact | 0 | `None` | `OK: Exported 1 body to part.step` | `4296.001879087` | `4296.001879082` | `4.930e-9` |
| Hole at `(37, 7)` (right chamber) | Shell before Hole | Approximate | 0 | `the exact kernel could not offset the shell walls inward by 2 mm` | `ERR: No exact bodies to export. Left out Part 1: approximate: the exact kernel could not offset the shell walls inward by 2 mm` | — | — | — |
| Shell picked at `(5, 5)` | Hole before Shell | Exact | 0 | `None` | `OK: Exported 1 body to part.step` | `4296.001879087` | `4296.001879082` | `4.931e-9` |
| Shell picked at `(5, 5)` | Shell before Hole | Approximate | 0 | `the exact kernel could not offset the shell walls inward by 2 mm` | `ERR: No exact bodies to export. Left out Part 1: approximate: the exact kernel could not offset the shell walls inward by 2 mm` | — | — | — |
| Neck `1` wide (`y ∈ [9.5, 10.5]`) | Hole before Shell | Exact | 0 | `None` | `OK: Exported 1 body to part.step` | `4198.442214241` | `4198.442214236` | `4.039e-9` |
| Neck `1` wide (`y ∈ [9.5, 10.5]`) | Shell before Hole | Approximate | 0 | `the exact kernel could not offset the shell walls inward by 2 mm` | `ERR: No exact bodies to export. Left out Part 1: approximate: the exact kernel could not offset the shell walls inward by 2 mm` | — | — | — |
| Neck `3.9` wide (`y ∈ [8.05, 11.95]`) | Hole before Shell | Exact | 0 | `None` | `OK: Exported 1 body to part.step` | `4464.034474481` | `4464.034474469` | `1.201e-8` |
| Neck `3.9` wide (`y ∈ [8.05, 11.95]`) | Shell before Hole | Approximate | 0 | `the exact kernel could not offset the shell walls inward by 2 mm` | `ERR: No exact bodies to export. Left out Part 1: approximate: the exact kernel could not offset the shell walls inward by 2 mm` | — | — | — |

Every exact case wrote cleanly, matched between CLI and window, and read back within `1.201e-8 mm³` of the hand figure. Every Shell-before-Hole case remained approximate for the expected 2 mm shell offset reason with zero omitted features.

---

## 6. The words

Checked `const SHELL` and every comment added or edited by `a12cf841` against the tree:

- `app/src/export.rs:402-405` (`const SHELL` and comment): `SHELL` (`"Part 1: approximate: the exact kernel could not offset the shell walls inward by 2 mm"`) matches the exact CLI and window output. Checked `vendor/csg_brep_model/src/ops.rs:631-664`: `needs_planar_mitres` returns `true` (setting `extend_convex_edges: true`, the planar mitred offset) iff all faces are planar and at least one edge is non-convex/non-smooth, and `false` (rolling offset) when any face is non-planar (such as the Hole's cylindrical bore). Verified both `c25a5326` and `ad86991e` are ancestors of `HEAD` (`git merge-base --is-ancestor`).
- `app/src/export/step.rs:488-493` & `523-525` (`step_explains_an_approximate_surviving_shell_the_same_way_in_the_window_and_cli`): accurately describe the 2 mm neck, all-flat mitred offset failure, triangle fallback, Hole through the floor at `z = 2` and Mirror at `x = -7` off the part (not a failure), cross-reference to `step_writes_the_drilled_neck_shell_exact`, and `c25a5326` / review AE finding 1.
- `app/src/export/step.rs:531-534` & `549-555` (`step_writes_the_drilled_neck_shell_exact`): accurately describe the curved stock taking the rolling offset, `shelldrop1` (`ad86991e`), CLI and window STEP export, and the hand-figure derivation (minor prose note: "each adding `2 * integral_0^1 ...`" refers to each mouth, matching `2. * mouth` in code).
- `app/src/export/step.rs:665-669` (`left_out::way("an approximate body")`): accurately matches the code and kernel behaviour on this tree.

---

## Runs

All runs on `ready9c` (`a12cf841268ad99a6b589d46b52fdc465708583e`), release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, serialized one cargo command at a time after checking `running_solid_tests=0` (`<= 1`) before every run.

| Run | Start (`date`) | Exit | Passed | Failed | Ignored | Seconds |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `export::` whole (clean HEAD) | Tue Dec 22 02:52:19 PST 2026 | 0 | 26 | 0 | 0 | 91 |
| `mass_properties::` whole (clean HEAD) | Tue Dec 22 02:54:26 PST 2026 | 0 | 39 | 0 | 0 | 626 |
| `notes/app-source-guards.txt` (25 filters, clean HEAD) | Tue Dec 22 03:05:24 PST 2026 | 0 | 136 | 0 | 0 | 344 |
| Take-out 1: old order in the two old tests (red) | Tue Dec 22 03:11:59 PST 2026 | 101 | 0 | 2 | 0 | 81 |
| Take-out 1: restored (green) | Tue Dec 22 03:13:49 PST 2026 | 0 | 2 | 0 | 0 | 80 |
| Take-out 2: `volume = 4298.779` in new test (red) | Tue Dec 22 03:15:52 PST 2026 | 101 | 0 | 1 | 0 | 10 |
| Take-out 2: restored (green) | Tue Dec 22 03:16:30 PST 2026 | 0 | 1 | 0 | 0 | 12 |
| Take-out 3: `ad86991e` applied `-R` on new test (red) | Tue Dec 22 03:17:18 PST 2026 | 101 | 0 | 1 | 0 | 24 |
| Take-out 3: `ad86991e` restored (green) | Tue Dec 22 03:18:12 PST 2026 | 0 | 1 | 0 | 0 | 21 |
| Side-step probe (`review_dg_side_probe`, 8 cases) | Tue Dec 22 03:19:43 PST 2026 | 0 | 1 | 0 | 0 | 12 |

---

## Probes not run

- Whole crate test suites (`solid`, `solid-model`, `solid-engine`, `vendor/*`), demo scripts (`tools/gate/demos.sh`), and volume gate (`tools/gate/volumes.sh`) — explicitly not owed (run on another machine).
- Launching the `solid` binary / window — explicitly not needed.
- Side-step cases beyond those requested in item 5: open-neck widths (`w ≥ 4`, e.g., `4.0`, `4.1`, `6.0`), alternative wall thicknesses (`t ≠ 2`), two simultaneous holes or a mirror plane that lands inside the right chamber (`x = 25`), and running the two old tests in the old order *together* with `ad86991e` reverted (take-outs were run one at a time as specified; `step_writes_the_drilled_neck_shell_exact` already exercises the old-order document directly and returned the old approximate error).

---

## Clean state

- `git status --short`: empty (`HEAD` unchanged at `a12cf841268ad99a6b589d46b52fdc465708583e`).
- Background tasks / timers / processes of mine: none running.
