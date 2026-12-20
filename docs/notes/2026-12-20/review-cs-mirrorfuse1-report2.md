Not clean — two blocking findings on `trial/mirrorfuse1-main` (`76b7c16f`, `mirrorfuse1` `6b342a9a` on `main` `5caca27e`): (1) `ItemFrames::record_seed` (`crates/engine/src/names/frames/extent.rs`) measures the raw untrimmed seed prism/cylinder inside a repeat, ignoring both stock overlap and post-repeat Cuts, which causes marked flat (`Centre`/`Offset`) and cylindrical (`RadialHole`) holes to jump silently to the wrong place with no warning when copies join — including direct regressions against `main` on Copy 1 (`instance 0`), where `main` builds right at hand while the trial shifts 4.0 mm silently, cuts half a hole across a cut rim, or fails; (2) two app tests in `patterns::tests::copy_sequences::*` fail red on `reviewS` (`72 passed; 2 failed`, exit 101) because `app/src/patterns/tests/copy_sequences.rs` was not updated alongside `crates/model/tests/copykept.rs` (`6b342a9a`).

Review CS, second read (`mirrorfuse1` round 3 `6b342a9a` on trial `76b7c16f` vs `main` `5caca27e`; decisions N-592, N-596, N-614, N-101).
Started `2026-12-20 05:55:48 PST`; finished `2026-12-20 07:12:05 PST`. Both worktrees clean at `reviewS = 76b7c16f` and `reviewSm = 5caca27e`; zero leftover `solid` processes (`pgrep` none).

---

## Item 0 — Bare picks (written first to `first.md`)

```text
main (5caca27e): 5 right, 1 refused (circle_centre: "The hole entry is outside its named face."), 7 silently elsewhere.
trial (76b7c16f): 5 right, 1 refused (circle_centre: "The hole entry is outside its named face."), 7 silently elsewhere.
All 7 silent cases are built by main at the exact same wrong place as the trial: linear_centre at (-10.0, -15.0, 19.0) for (-20.0, -15.0, 19.0); linear_offset at (-9.0, -15.0, 19.0) for (-19.0, -15.0, 19.0); mirror_centre at (-15.0, -15.0, 19.0) for (-20.0, -15.0, 19.0); mirror_offset at (-14.0, -15.0, 19.0) for (-19.0, -15.0, 19.0); circle_offset at (-2.686036, -21.197829, 19.0) for (-19.0, -15.0, 19.0); axial_upper at (0.0, 0.0, 17.0) for (0.0, 0.0, 7.0); mirror-z_upper at (0.0, 0.0, 17.0) for (0.0, 0.0, 7.0).
```

Evidence: `r2/item0-main.tsv`, `r2/item0-trial.tsv`, `first.md` (13/13 rows identical to 6 decimals between `5caca27e` and `76b7c16f`).

---

## Findings

### Finding 1 — `extent.rs` uses untrimmed seed extents, causing silent wrong-place holes (and regressions vs `main`) when stock or a post-repeat Cut trims a repeated seed

**Cause:** `ItemFrames::record_seed` (`crates/engine/src/names/frames/extent.rs:17-66`, called from `frames.rs:215, 221`) inspects only the direct child of `Solid::Mirror` / `Solid::Pattern` (skipping `Tagged`/`Placed`) and stores the uncut `Extrude`/`Box`/`Cylinder` bounds. It has no awareness of:
- **stock overlap** in `Boolean(Union, stock, Pattern(seed))` (e.g., a taller wall swallowing one side of a feature-patterned boss, or a base plate embedding the bottom of a feature-patterned cylinder), or
- **post-repeat edits** (`Cut` after `Pattern`/`Mirror`, before the `Hole`).

Before the copies join (`joined_instance == false`), `grid_centre` and `CylinderFrame` measure the actual trimmed face. As soon as an edit joins the copies (`joined_instance == true`), `bindings.rs:448` switches to `seed_centre` and `radial_hole.rs:132` switches to `seed_limits`, silently overriding the trimmed face's real centre/ends with the uncut seed prism/cylinder's centre/ends. For Copy 1 (original, `instance 0`), this also **regresses directly against `main`**, because `main` keeps the actual lower end of the fused cylinder while the trial overwrites it with the buried/cut-off seed end.

#### Replay 1A — Embedded cylinder (`3a_cyl_embed_h12_orig`, Copy 1 / original `instance 0`, direct regression vs `main`)
- **Steps:** `40 × 40 × 4` plate (`z ∈ [0, 4]`); `⌀10 × 12` cylinder extruded on `XY` (`z ∈ [0, 12]`, bottom 4 mm buried in plate so exposed cylinder is `z ∈ [4, 12]`), `Union` with plate; `Linear Pattern 1` along Z (`whole_body = false`, `count = 2`, `spacing = 20`); `Hole 1` (`RadialHole`, `⌀2`, `From end = Lower`, `5.5 mm`) on Copy 1 (original). Edit `Linear Pattern 1` `Spacing: 20 → 12` (copies fuse into `z ∈ [4, 24]`). Undo, Redo, Save, reopen.
- **Hand figure:** exposed lower end stays `z = 4.0`, so `4.0 + 5.5 = 9.5 mm`; `at = (0, 0, 9.5)`, `dv = -31.258050 mm³`, `vol = 7939.538277 mm³`.
- **`main` (`5caca27e`, hidden windows `WIN_CYL_EMBED_H12 [main]`):** builds exact at `(0, 0, 9.500000)`, `dv = -31.258050`, `vol = 7939.538277`, `exact = true`, no fault, on edit, Undo, Redo, and reopen (`Hole 1`, `Selected Hole 1`, `40 x 40 x 24 mm, volume 7939.538 mm3`).
- **`trial` (`76b7c16f`, hidden windows `WIN_CYL_EMBED_H12 [trial]`):**
  - Tree: `Hole 1`; status: `Selected Hole 1`; volume: `40 x 40 x 24 mm, volume 7939.54 mm3` (no warning, no fault).
  - Measured place: **silently jumps 4.000000 mm down to `(0, 0, 5.500000)`** (`dv = -31.258050`, `exact = true`) on edit, Redo, and reopen (returns to `(0, 0, 9.500000)` on Undo).
- **Variant (`3a_stock_embeds_cyl_orig`, `height = 10`, `from_end = 3.0`, `spacing 20 → 10`):** hand `(0, 0, 7.0)`. `main` builds exact at `(0, 0, 7.000000)` (`dv = -31.258050`); **`trial` fails** (`Hole 1: the drill centre misses its cylindrical face. Change From end or Angle, or pick another cylindrical face.`) because `0 + 3 = 3.0` lands inside the plate (`z ∈ [0, 4]`).

#### Replay 1B — Boss top trimmed by stock wall (`3a_stock_wall_trims_boss_top`, Copy 2, `Centre` and `Offset`)
- **Steps:** `100 × 100 × 10` plate (`z ∈ [0, 10]`) with taller wall `x ∈ [-50, -21], z ∈ [10, 30]`; `10 × 10 × 10` boss `Extrude 3` at `x ∈ [-25, -15], y ∈ [-20, -10], z ∈ [10, 20]` (left 4 mm swallowed by wall; exposed top `x ∈ [-21, -15]`, width 6 mm, true centre `x = -18.0`); `Linear Pattern 1` along `+Y` (`whole_body = false`, `count = 2`, `spacing = 20`); `Hole 1` (`⌀2 × 2`, `Centre`, and separately `Offset [1, 0]`) on Copy 2's top (`y ∈ [0, 10]`). Edit `Spacing: 20 → 10` (copies fuse along Y). Undo, Redo, Save, reopen.
- **Hand figure:** after join, Copy 2's exposed top is `x ∈ [-21, -15], y ∈ [-10, 0]`: `Centre = (-18.0, -5.0, 19.0)`, `Offset [1, 0] = (-17.0, -5.0, 19.0)`, `dv = -6.283185 mm³`, `vol = 159193.716815 mm³`.
- **`main` (`5caca27e`, hidden windows `WIN_STOCK_WALL [main]`):** fails cleanly on edit, Redo, and reopen: tree `Hole 1 (failed)`, status `Selected Hole 1. Showing Linear Pattern 1. Hole 1: the end of Extrude 3, copy 2 of Linear Pattern 1 is gone. The saved pick needs a replacement. Press Use Pick, then click the new flat face`, `vol = 159200 mm3`.
- **`trial` (`76b7c16f`, hidden windows `WIN_STOCK_WALL [trial]`):**
  - Tree: `Hole 1`; status: `Selected Hole 1`; volume: `100 x 100 x 30 mm, volume 159193.717 mm3` (no warning, no fault).
  - Measured place: **silently jumps 2.000000 mm toward the wall to `(-20.0, -5.0, 19.0)`** (`Centre`, and `(-19.0, -5.0, 19.0)` for `Offset [1, 0]`, `dv = -6.283185`, `exact = true`) on edit, Redo, and reopen (returns to `(-18.0, 5.0, 19.0)` on Undo).

#### Replay 1C — Cylinder trimmed after Mirror (`3a_mirror_cut2mm_c2`, Copy 2) and after Pattern (`3a_cut_after_pattern_cyl_orig`, Copy 1)
- **Steps (`3a_mirror_cut2mm_c2`):** `⌀10 × 10` cylinder (`z ∈ [0, 10]`); `Mirror 1` across `XY` at `z = 10` (`Keep Original = false`); `Cut 1` removes `z ∈ [18, 20]` from Copy 2 (Copy 2 spans `z ∈ [10, 18]`); `Hole 1` (`RadialHole`, `⌀2`, `From end = Lower`, `4.0 mm`) on Copy 2 (before edit, exact at `(0, 0, 14.0)`). Tick `Keep Original = true`. Undo, Redo, Save, reopen.
- **Hand figure:** Copy 2 still spans `z ∈ [10, 18]`, reflected lower end is `z = 18.0`, so `18.0 - 4.0 = 14.0 mm`; `dv = -31.258049 mm³`, `vol = 1382.458645 mm³`.
- **`main` (`5caca27e`, hidden windows `WIN_MIRROR_CUT_C2 [main]`):** fails cleanly: `Hole 1 (failed)`, `Selected Hole 1. Showing Cut 1. Hole 1: the side of Extrude 1, the copy of Mirror 1 along Circle 1 is gone. Press Replace Reference, then click the new cylindrical face.`, `vol = 1413.717 mm3`.
- **`trial` (`76b7c16f`, hidden windows `WIN_MIRROR_CUT_C2 [trial]`):** tree `Hole 1`, status `Selected Hole 1`, volume `10 x 10 x 18 mm, volume 1382.46 mm3`; **silently jumps 2.000000 mm up to `(0, 0, 16.000000)`** (`dv = -31.258049`, `exact = true`, no fault) on edit, Redo, and reopen.
- **Probe variants (`r2/3a-trial.tsv` vs `r2/3a-main.tsv`):**
  - `3a_cut_after_pattern_cyl_orig` (Linear Z `20 → 10`, post-pattern Cut trims `z ∈ [0, 3]` off Copy 1; RadialHole on Copy 1 `Lower, 3 mm`; hand `(0, 0, 6.0)`, `dv = -31.258050`): **`main` builds exact at `(0, 0, 6.000000)` (`dv = -31.258050`)**, while **`trial` silently cuts half a hole across the cut rim at `z = 3.0` (`at = (0, 0, 3.424845)`, `dv = -15.629032`, `exact = true`, no fault)**!
  - `3a_cut_after_pattern_boss` (Linear X `20 → 10`, post-pattern Cut trims `y ∈ [-14, -10]` off both bosses leaving `y ∈ [-20, -14]`, hand `Centre = (-10, -17, 19)`, `Offset = (-9, -17, 19)`): `main` fails cleanly (`is gone`), while **`trial` silently jumps 2.0 mm to `(-10, -15, 19)` and `(-9, -15, 19)`, tangent to the cut wall, dropping to `exact = false` (`dv = -6.275213`, no fault)**!

### Finding 2 — Two `patterns::tests::copy_sequences::*` app tests fail red on `reviewS` (`76b7c16f`)

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid -- patterns::` exited **101** (`72 passed; 2 failed; 0 ignored`, 808s):
1. `patterns::tests::copy_sequences::a_mirrored_sketch_keeps_the_picked_side_through_removal_and_an_older_save` panicked at `app/src/patterns/tests/copy_sequences.rs:860:5`:
   ```text
   assertion `left == right` failed: 6 of 30 wrong
   Y=50 removed heading: "Sketch on the top of Box 1, a copy of Mirror 1 (removed)", expected "Sketch on the top of Box 1"
   Y=50 redo heading: "Sketch on the top of Box 1, a copy of Mirror 1 (removed)", expected "Sketch on the top of Box 1"
   Y=50 returned heading: "Sketch on the top of Box 1, a copy of Mirror 1 (removed)", expected "Sketch on the top of Box 1"
   Y=-50 removed heading: "Sketch on the bottom of Box 1, a copy of Mirror 1 (removed)", expected "Sketch on the bottom of Box 1"
   Y=-50 redo heading: "Sketch on the bottom of Box 1, a copy of Mirror 1 (removed)", expected "Sketch on the bottom of Box 1"
   Y=-50 returned heading: "Sketch on the bottom of Box 1, a copy of Mirror 1 (removed)", expected "Sketch on the bottom of Box 1"
   ```
2. `patterns::tests::copy_sequences::every_order_of_renames_and_losses_speaks_from_the_rows` panicked at `app/src/patterns/tests/copy_sequences.rs:627:9`:
   ```text
   4428/88002 prefixes and 687/27771 distinct files wrong, 14751 recorded picks
   27771 distinct files, 13877 returns, written 687/140586, returned 0/62124 wrong
   assertion `left == right` failed: [LinearRow], whole true, Dimension(5, 1), "Locating lugs" rename 1 rename 1 rename 1 release 4 shown at Save: "the top of Locating lugs, a copy of Linear Pattern 1 (removed)", expected "the top of Locating lugs"
   ```
Both fail for the same reason commit `6b342a9a` updated `crates/model/tests/copykept.rs`: a Sketch on a copy now carries `fixed_to`, so removing its repeat writes `, a copy of <repeat> (removed)` in its live description. The engineer updated `copykept.rs` but did not run `patterns::`.

---

## Item 1 — First-read findings replayed on `76b7c16f` vs `5caca27e`

- **Probe (`cs-probe findings-probe`, `r2/findings-trial.tsv` vs `r2/findings-main.tsv`):** all 11 first-read finding cases (7 coaxial radial holes + 4 centred holes) plus hollow `HoleToNext` (**12/12**) build exact at hand coordinates and volumes on `trial` (`76b7c16f`) after edit and reopen, while `main` (`5caca27e`) fails all 12 with `"is gone"`.
- **Hidden windows (`win_findings_r2.py`, 8 windows: 4 trial, 4 main; edit, Undo, Redo, save + reopen):**
  - **F1 (RadialHole on Copy 2 of `⌀10 × 10` cylinder, Linear Z `20 → 10`):**
    - `trial`: `made = (0, 0, 25.023649)`, `edit = (0, 0, 15.023649)`, `undo = (0, 0, 25.023649)`, `redo = (0, 0, 15.023649)`, `reopen = ('Hole 1', 'Selected Hole 1', ['10 x 10 x 20 mm, volume 1539.54 mm3'])`, `dv = -31.258050`, `exact = true`.
    - `main`: fails on edit, Redo, reopen (`Hole 1 (failed)`, `Selected Hole 1. Showing Linear Pattern 1. Hole 1: the side of Extrude 1, copy 2 of Linear Pattern 1 along Circle 1 is gone. Press Replace Reference, then click the new cylindrical face.`, `1570.796 mm3`).
  - **F2 (Centred Hole on Copy 3 of `10 × 10` boss, Linear X `20 → 10`):**
    - `trial`: `made = (20, -15, 19)`, `edit = (0, -15, 19)`, `undo = (20, -15, 19)`, `redo = (0, -15, 19)`, `reopen = ('Hole 1', 'Selected Hole 1', ['100 x 100 x 20 mm, volume 102993.717 mm3'])`, `dv = -6.283185`, `exact = true`.
    - `main`: fails on edit, Redo, reopen (`Hole 1 (failed)`, `Selected Hole 1. Showing Linear Pattern 1. Hole 1: the end of Extrude 2, copy 3 of Linear Pattern 1 is gone. The saved pick needs a replacement. Press Use Pick, then click the new flat face`, `103000 mm3`).

---

## Item 2 — Six take-outs (each alone in `reviewS`, restored and re-verified green)

| # | Piece removed | Command & exit | Failing test(s) & panic line |
|---|---|---|---|
| 1 | `radial` (`let joined = false;` at `crates/engine/src/radial_hole.rs:118`) | `solid-model --test copy_frames -- extents::axial_limits`, exit **101** (0 passed, 1 failed) | `extents::axial_limits_belong_to_one_cylinder` panicked at `crates/model/tests/copy_frames.rs:31:5`: `material at [9.266672100510728e-8, 8.601110168218353e-9, 5.0000000374241065], expected [0.0, 0.0, 15.0]` |
| 2 | `flat` (`Some(n) if false =>` at `crates/engine/src/bindings.rs:448`) | `solid-model --test copy_frames -- extents::centre_`, exit **101** (0 passed, 2 failed) | `extents::centre_and_offset_follow_the_contributing_top` panicked at `crates/model/tests/copy_frames.rs:31:5`: `material at [-9.999999998910896, -14.999999990452253, 18.999999996806224], expected [0.0, -15.0, 19.0]`; `extents::centre_follows_a_turn_about_a_picked_axis` panicked at `crates/model/tests/copy_frames.rs:12:9`: `row 10 failed: Some("The hole entry is outside its named face.")` |
| 3 | `edges` (`if false` at `crates/engine/src/bindings.rs:1097`) | `solid-model --test copy_frames -- extents::losing_the_two_named_edges`, exit **101** (0 passed, 1 failed) | `extents::losing_the_two_named_edges_keeps_the_missing_face_sentence` panicked at `crates/model/tests/copy_frames/extents.rs:240:5`: `left: Some("Hole 1: Extrude 2, copy 3 of Linear Pattern 1 edge (Line 2 / end) is gone. Pick two edges again.")`, `right: Some("Hole 1: the end of Extrude 2, copy 3 of Linear Pattern 1 is gone. The saved pick needs a replacement.")` |
| 4 | `lookup` (`reduced.insert` removed at `crates/engine/src/exact/names.rs:313`) | `solid-model --test copy_frames -- joined::keep_joins`, exit **101** (0 passed, 1 failed) | `joined::keep_joins_the_marked_top_to_the_original` panicked at `crates/model/tests/copy_frames/joined.rs:79:9`: `Sketch at [-10.0, -15.0, 20.0]: [Some("Sketch 3: the end of Extrude 2, the copy of Mirror 1 is gone. Pick a flat face.")]` |
| 5 | `label` (removed-repeat `.or_else(...)` removed at `crates/model/src/document.rs:780`) | `solid-model --test copy_frames -- joined::deleting_a_marked_repeat`, exit **101** (0 passed, 1 failed) | `joined::deleting_a_marked_repeat_names_it_but_does_not_retarget_the_pick` panicked at `crates/model/tests/copy_frames/joined.rs:306:13`: `left: Some("Sketch 3: the end of Extrude 2 is gone. Pick a flat face.")`, `right: Some("Sketch 3: the end of Extrude 2, a copy of Mirror 1 (removed) is gone. Pick a flat face.")` |
| 6 | `sketch` (`Self::SketchHoles(_) => {}` at `crates/engine/src/names/frames.rs:235`) | `solid-engine --lib names::frames::copy_path_before_sketch_holes`, exit **101** (0 passed, 1 failed) | `names::frames::copy_path_before_sketch_holes_resolve_their_entries` panicked at `crates/engine/src/names/frames.rs:338:5`: `SketchHoles lost the stock's repeat path`, `left: []`, `right: [2]` |

Restored (`git status --short` empty) and verified green: `copy_path_before_sketch_holes` (1 passed, 0s) and `copy_frames -- extents:: joined::` (8 passed, 56.67s).

---

## Item 3 — Side probes and counts

- **3(a) New extent measure (`r2/3a-trial.tsv`, `r2/3a-main.tsv`, `r2/3a-extra-trial.tsv`, `r2/3a-extra-main.tsv` — 25 seed configurations, 51 rows):**
  - **Built right at hand on `trial` (12 rows; `main` fails all 12 with `"is gone"`):** `3a_l_shape_thick` (`centre` `(-10,-15,9)`, `offset` `(-9,-17,9)`), `3a_l_shape_thin` (`offset` `(-13,-18,9)`; `centre` refused on make because bbox centre is outside the thin L), `3a_round_corner_overlap` (`centre` `(8,0,9)`, `offset` `(9,0,9)`), `3a_boss_on_boss` (`centre` `(6,0,15)`, `offset` `(7,0,15)`), `3a_tilted_plane` 30° (`centre` `(10,-4.5,7.794229)`, `offset` `(11,-4.5,7.794229)`), `3a_face_of_rotated_body` (`centre` `(10,0,19)`, `offset` `(11,0,19)`), plus `3a_mirror_cut_after_cyl_c2` `radial_upper` (untrimmed end `(0,0,13)`).
  - **Declined cleanly on `trial` in `main`'s words (22 rows):** `3a_outline_with_hole` (2), `3a_fillet_before_pat` (2), `3a_chamfer_before_pat` (2), `3a_boss_with_cut_before` (2), `3a_revolve_cyl` (2), `3a_revolve_cap` (2), `3a_loft_rect` (2), `3a_loft_cyl` (2), `3a_boss_half_off_side_h10` (2), `3a_boss_half_off_side_h6` (2).
  - **Post-pattern Chamfer (`3a_chamfer_after_pat` / `3a_chamfer_outer_edge_after_pat`, 4 rows):** Chamfer 1 itself fails on join (`edge is gone`), so the boss reverts to uncut 10 × 10 and Hole 1 lands at the unchamfered top centre (`(-10,-15,19)`).
  - **Silent wrong-place / regression findings (9 rows across 6 configurations — Finding 1 above):** `3a_stock_wall_trims_boss_top` (`centre` & `offset`, 2.0 mm off), `3a_cut_after_pattern_boss` (`centre` & `offset`, 2.0 mm off + `exact = false`), `3a_cut_after_pattern_cyl_orig` (`radial_lower`, half-hole at `z = 3.425` while `main` builds `z = 6.0`), `3a_stock_embeds_cyl_orig` (`radial_lower` `fe=3`, fails while `main` builds `z = 7.0`), `3a_stock_embeds_cyl_orig_fe5` (`radial_lower` `fe=5`, jumps to `z = 5.34` `exact = false` while `main` builds `z = 9.0` `exact = true`), `3a_cyl_embed_h12_orig` (`radial_lower` `fe=5.5`, jumps 4.0 mm to `z = 5.5` `exact = true` while `main` builds `z = 9.5` `exact = true`), `3a_mirror_cut_after_cyl_c2` (`radial_lower` `fe=3`, half-hole at `z = 16.575`) & `3a_mirror_cut2mm_c2` (`radial_lower` `fe=4`, jumps 2.0 mm to `z = 16.0` `exact = true`).
  - **Not applicable / setup:** `3a_draft_before_pat` (`DraftedExtrude` builds `exact = false`), `3a_pocket_half_off_plate` (probe pick missed pocket floor).
- **3(b) Away from origin `(1000, -700, 300)` and turned (`r2/3b-trial.tsv` vs `r2/3b-main.tsv` — 10 rows):** **10/10 exact at hand** on `trial` (`3b_radial_moved` `lower`/`upper` `(1000,-700,313)`/`(1000,-700,317)`; `3b_flat_moved` `(1000,-715,319)`/`(1001,-715,319)`; `3b_lin_edge_30deg_sign-1` `(982.679492,-710,309)`/`(983.545517,-709.5,309)`; `3b_circ_picked_moved` `(1011.299153,-722.300878,319)`/`(1011.472801,-721.316070,319)`; `3b_mirror_nonprincipal_30deg` `(1008.660254,-695,309)`/`(1007.794229,-695.5,309)`); `main` fails all 10 with `"is gone"`.
- **3(c) `6b342a9a` (`copykept.rs`) & hidden windows (`WIN_3C`, `WIN_3C_RENAMED`, 4 windows):**
  - Diff review: `6b342a9a` preserves all 9 unmarked `Holder::ALL` checks (clearing `fixed_to` on Sketch/Plane for the unmarked rows) and adds 2 marked rows `(Holder::Sketch, true)` and `(Holder::Plane, true)`. No unmarked check dropped or weakened.
  - Hidden windows (`Sketch 3` + `Plane 1` on Copy 2): Suppress/Unsuppress matches `main` word for word; Delete alone says `a copy of Linear Pattern 1 (removed) is gone` on `trial` vs `the end of Extrude 2 is gone` on `main`; Delete of renamed `"Boss Row"` says `a copy of Boss Row (removed) is gone`; Undo restores both cleanly; nothing `main` said rightly is lost in the window. **However, `app/src/patterns/tests/copy_sequences.rs` still expects the old unmarked wording (Finding 2).**
- **3(d) Hole panel / `Linear Pattern` automatic row spacing (`WIN_3D_*`, 6 hidden windows):**
  - Unjoined `10 × 10` face: both `trial` and `main` offer `Axis: X, Spacing: 2, Count: 3` (`3 of 3 holes cut`, `102981.15 mm3`).
  - New Hole on already-joined `30 × 10` face: both `trial` and `main` offer `Axis: X, Spacing: 5, Count: 3` (`3 of 3 holes cut`, `102981.15 mm3`). Nothing `main` offered rightly is lost.
  - Existing marked Hole after join (`spacing 20 → 10`): `main` fails `Hole 1` outright; `trial` builds `Hole 1` (`102993.717 mm3`) and pressing `Linear Pattern` refuses with `"There is no room for a row on the hole’s face"` (declining to suggest row spacing from merged triangles; wording is slightly terse when the boss itself has room, but no regression vs `main`).
- **3(e) Failing readers (`r2/3e-trial.tsv` vs `r2/3e-main.tsv` — 20 rows + 2 recovery windows):**
  - 10 Two-Edges + 10 Up-to-Face across Mirror (fuse/overlap), Linear 1D (fuse/overlap, copy 2 & 3), Circular (picked & origin): **20/20 byte-for-byte identical** sentences to `main`.
  - Advice followed in hidden windows on `trial`: Two-Edges (`Use Pick` → click joined top face) recovers `Hole 1` cleanly (`Selected Hole 1`, `102993.717 mm3`); Up-to-Face (type `Up to Face` + Return in `End` → click joined top face) recovers `Union 2` cleanly (`Selected Union 2`, `102040 mm3`).
- **3(f) Join that comes and goes (`r2/3f-trial.tsv`, `r2/3f-main.tsv`, `r2/3a-extra-*.tsv`):**
  - Pattern of Pattern and Mirror of Pattern (`join → part → rejoin` × `centre`/`offset`/`anchor`): **18/18 exact at hand** on `trial` (`main` fails all 12 joined states).
  - Second Hole placed on a joined face while joined, then join undone (`spacing 10 → 20`): `h1` (marked, made before join) returns to `(20, -15, 19)` on `trial`; `h2` (made while joined, at Copy 1, Copy 2, or centre) fails cleanly with `Hole 2: the end of Extrude 2 is gone. The saved pick needs a replacement.` — identical to `main` on all 3 clean joined-then-parted cases (`3f_joined_then_parted_*`).

---

## Item 4 — First-read checks re-verified on `76b7c16f` (beside round 1 `a5bd0f4e`)

| Check | Round 1 (`a5bd0f4e`) | Round 2 (`76b7c16f`) |
|---|---|---|
| 6 class replays + B in hidden windows (`win_replays_r2.py`, 13 windows) | 6/6 + B pass | **6/6 + B pass** |
| Priority cycles (`side-priority`) | 70 / 70 pass | **70 / 70 pass** |
| Damaged marks (`side-damaged`) | 45 / 45 pass | **45 / 45 pass** |
| Law F (`main`-saved docs open, build, save byte-for-byte with identical sentences) | 32 / 32 pass | **32 / 32 pass** (`LAWF_IDENTICAL`) |

---

## Item 5 — Changelog (`9adfc4dc`) & merged regions (`63cc068d`)

- **Accuracy:** The body paragraph's two numerical examples (`3-boss pattern 20 → 10 mm`, centred Hole `x = 20 → 0 mm`; two `10 mm` cylinders joined end to end, radial Hole `5 mm` up second stays at `15 mm`) and the still-open circular example (`6 bosses over 30° → 90°`, Extrude stays at `(−9.82, −22.99)` while boss moves to `(15, −20)`) all match observed builds.
- **Omissions in `Still open`:**
  1. Item 0's bare picks on the original cylinder/boss: the first `Still open` bullet mentions *"an older Hole entry saved as an offset, an anchor or the face centre"*, which covers the 5 flat bare picks, but does **not** mention bare radial holes on the original cylinder silently jumping when copies fuse axially (e.g., `z = 7 → 17` on `axial_upper` and `mirror-z_upper`, present on `main` too).
  2. Finding 1 (stock-trimmed or post-repeat-cut seeds jumping silently on join) is unmentioned and must be fixed rather than merely documented.
- **Engineer-worded lines (not user-facing):** `"Files with copy references need a version of Solid that reads file version 46."`, `"when Solid converts an older Hole entry saved as an offset, an anchor or the face centre"`, `"when Solid cannot measure the individual face after a join"`, and `"can store the row at fixed coordinates"`.
- **Merged regions (`63cc068d`, `crates/engine/src/exact.rs` and `crates/engine/src/exact/names.rs`):** Clean union of `main`'s `merged_originals` (N-472 R(b)) and `mirrorfuse1`'s contributor table (`record_face_origins` / `collect_face_origins` / `common_surface` fill both in one pass).

---

## Item 6 — Runs on `reviewS` (`76b7c16f`, release, offline, 4 threads, one at a time)

| Run | Window (PST) | App-test count before start | Exit | Passed / Failed / Ignored | Wall time |
|---|---|---:|---:|---|---:|
| `cargo test --release --offline -p solid-engine` | 06:41:36–06:48:10 | — | **0** | 504 / 0 / 0 (49 binaries) | 394s |
| `cargo test --release --offline -p solid-model --test copy_frames --test removealone1 --test copykept` | 06:48:44–06:50:15 | — | **0** | 38 / 0 / 0 (20 + 5 + 13) | 91s |
| `sh tools/gate/volumes.sh` | 06:50:44–06:51:59 | — | **0** | 39 bodies compared, 0 not compared, all as recorded (244.0s CPU) | 75s |
| Seven app guards (`tests::seam::` … `tests::demo_lines::`) | 06:52:51–06:54:19 | 1 | **0** | 49 / 0 / 0 | 88s |
| `cargo test --release --offline -p solid -- patterns::` | 06:55:09–07:08:37 | 1 | **101** | **72 / 2 / 0** (Finding 2) | 808s |
| `sh tools/gate/demos.sh demos/v0.11.sh demos/v0.20.sh demos/v0.24.sh demos/v0.34.sh` | 07:09:41–07:11:40 | 0 | **0** | 4 passed, 0 did not (`v0.11`, `v0.20`, `v0.24`, `v0.34`) | 119s |

---

## What was not run and why

- `mass_properties::`: omitted per brief (2 tests known red from `chamfersize1`, N-609).
- Model whole crate, app whole crate outside the seven guards and `patterns::`, and demos other than `v0.11`, `v0.20`, `v0.24`, `v0.34`: outside second-read Item 6 scope.
- `3a_draft_before_pat`: `DraftedExtrude` builds with `exact = false`, so named-face placement does not apply.
- `3a_pocket_half_off_plate`: probe pick coordinate missed the pocket floor; left out after Finding 1 was already proven across 6 other 3(a) configurations (3 replayed in 12 hidden windows).
- Interactive UI rename of a group before Undo-past-removal: no `Rename` button exists on the pattern toolbar in `3c`; covered via JSON-renamed `"Boss Row"` in hidden window `WIN_3C_RENAMED` and via `copykept` in Item 6.
