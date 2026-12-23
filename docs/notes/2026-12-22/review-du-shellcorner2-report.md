# Review DU: `shellcorner2` (`8985c1e0`; trial `7e9efd1f` against `main` `d15961ed`). The reviewer's report (a fresh agy reviewer, 2026-12-22 21:17 to 23:10)

Saved by the architect from the reviewer's folder as written (`report.md`). Its tables, probes and logs are in `review-du-shellcorner2-evidence/` (pictures, files over 300 KB, the window data and lock folders and `out.json` left out and named in `left-out.txt`; a part is kept under `.solid.unchecked`). The brief it answers is `review-du-shellcorner2-brief.md`. The architect's reading is decision N-722.

---

Clean

# Review DU: `shellcorner2` (`8985c1e0`, trial `7e9efd1f` against `main` `d15961ed`)

Reviewed 2026-12-22 21:17–23:10 PST.
- Trial worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/reviewP` (detached at `7e9efd1f`, code identical to `8985c1e0`).
- Main worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/reviewRm` (detached at `d15961ed`).
- Review folder: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-du`.

## Findings

None. No loss of work, no wrong part or number, zero rows exact on `main` and not on trial, zero figures outside their step, and bit-identical rolling fallback.

### Observations (not findings against this branch)
- **Take-out 4 (`twin_kernel` removed) is caught by no test** (Item 7): removing `twin_kernel` so the mitred attempt and rolling fallback share `k` leaves both `shell_route_tests` (3/3) and `shell_corners` (7/7, 432 rows) green (only a dead-code warning). On the drilled neck tested by `a_refused_mitre_leaves_nothing_for_the_rolling_offset`, the failed mitred attempt does not mutate `k.rng` or the rolling output bits.
- **Same on `main` (pre-existing):** `A4_draft5_L` (`set_extrude_draft` on polygonal L: approximate `"this draft needs a circular sketch for an exact build"`), blind round-ended slots (`D4a`, `D4c`, `D4d`, `D4e`: approximate `"the exact kernel could not verify a normal offset..."`), opening an inner corner face through `Document` (`F2`, `F3`, `F6`: refused by `solid-engine`'s `outer_face` guard), and the tangent Plane-Cut (`case4b_plane_cut`: approximate `"the exact kernel could not verify this shape"`) behave identically on `main` and trial.

---

## 1. The app's modules

Taken as run per the review header: on `8985c1e0` (identical code to `7e9efd1f`), the engineer ran the app's `mass_properties::` and `export::` modules together with the 25 source guards of `notes/app-source-guards.txt` from 20:46 to 21:02 (210 passed, 0 failed, 908 s on four threads). No red test was observed in any run of mine.

## 2. The table, by my own arithmetic

Independent program: `probes/item2_hand.py` (reads no file of the branch's test; computes exact 2D cavity vertical slices directly from boundary inequalities and integrates with cosine-substituted 16-point Gauss-Legendre quadrature over all critical x-breakpoints). Built 30 chosen rows across all 6 stocks (`L, U, T, S, X, N`), all 6 features (`_, F, H, J, R, E`), all 4 walls (`0.5, 1, 2, 4.9`), and all 3 openings (`0, 1, 2`) on both trees with `LastAllowance` (`MeshEngine::build_within`, 120 s CPU). Tables: `item2-hand.tsv`, `item2-trial.tsv`, `item2-main.tsv`, `item2-compare.tsv`.

- Agreement of my independent hand figures with the engineer's `head.tsv` / `main.tsv`: max difference `1.60e-8` mm³ (sharp) and `9.00e-9` mm³ (rolled).
- On `main`: 26 exact (`6 S`, `1 SR`, `19 R`), 3 approximate (`UJ-1-0`, `SJ-2-0`, `NJ-0.5-0`), 1 refused (`LF-4.9-0`). Every written figure is within its step (`0.001` mm³ exact, `100` mm³ approx).
- On trial: 30 exact (`24 S`, `1 SR`, `5 R`), 0 approximate, 0 refused. Every written figure is within its step (`0.001` mm³; worst exact raw error `4.82e-5` on `SR-1-2`, worst rounded written error `4.09e-4 < 0.001` on `XF-1-1`). All 5 rows kept rolled (`LE-2-1`, `UE-0.5-1`, `SE-2-0`, `NF-2-1`, `NH-4.9-2`) equal `main` to 9 decimals.
- Exact on `main` and not on trial: **0**. Figures outside step: **0**.

## 3. Stocks of my own

40 stocks not in the engineer's six (`du_item3.rs`, `du_item3b.rs`, `du_item3c.rs`, independent hand math `probes/item3_hand.py`; tables `item3-trial.tsv`, `item3-main.tsv`, `item3-compare.tsv`, `item3b-*.tsv`, `item3c-*.tsv`), each built on both trees with `LastAllowance` (120 s CPU):

- **Angled inside corners & drafted wall (5):** 60°, 120°, 135° V-notched prisms with Ø4 Hole (`A1_ang60`, `A2_ang120`, `A3_ang135`) and an exact 10°-slanted flat wall meeting a vertical flat wall with Ø4 Hole (`A4c_draft10_wall_exact`: rolled `13302.089405` → sharp `13323.516530`, hand `13323.516530`) all turned sharp and match hand figures to `≤ 2.1e-8` mm³. (`A4_draft5_L` using polygonal `set_extrude_draft` is approximate identically on both trees.)
- **Complex own shapes (4):**
  - `B1b_pocket_fillet_plate` (60×50×12 plate with R8 `doc.fillet` outer corners + rectangular pocket, open bottom, wall 1.5): rolled `8482.645913` → sharp `8546.054237` (hand `8546.054117`, error `1.2e-4 < 0.001`).
  - `B1_pocket_round_plate` (identical geometry using sketch `Segment::Arc` R8 corners): falls back to rolled `8482.645912867`, matching `main` to 9 decimals (same sketch-arc verification fallback as `END_ROLLED` under N-702 ruled 4).
  - `B2_stepped_two_heights` (3-tier block with horizontal inside corners at z = 8 and z = 16, Ø4 Hole): rolled `10774.442390` → sharp `10836.247719` (error `< 1e-6`).
  - `B3_arc_outline` (L with outward circular arc on far left edge): rolled `7422.075696` → sharp `7430.659878` (hand `7430.659769`, error `1.09e-4 < 0.001`).
- **Curved face near the corner (10):**
  - Through-Hole Ø4 with bore wall at `0.1t` (`C1`, SR: `7011.232938`), `0.5t` (`C2`: rolled `7029.736992` → sharp `7030.570523`, error `< 1e-6`), and collar wall at `0.1t`, `0.5t`, `1.0t` (`C1b`, `C2b`, `C3b`: all sharp `7039.858377`, error `< 1e-6`).
  - Through-Hole Ø4 with bore wall at `1.0t` from the mitre corner (`C3_bore_1.0t`, where the bore collar is exactly tangent to the mitre corner `(22, 24)`): falls back to rolled `7031.274303759`, equal to `main` to 9 decimals.
  - Through-Hole Ø6 cutting the corner edge (`C4a` at `(24,22)`, `C4b` at `(23,23)`): exact `6788.048892` and `6854.606831`, matching hand to `< 1e-6` and identical on both trees.
  - Outer Fillet R4 ending on a face of the corner (`C5`): rolled `6646.796447` → sharp `6655.380533` (hand `6655.380521`, error `1.2e-5`).
  - Outer Chamfer 3 mm ending on a face of the corner with far Hole (`C6`): rolled `6993.990033` → sharp `7002.574106` (error `< 1e-6`).
- **Kept rolled by the rule (7):** `D1_L_blind_hole` (`5906.885949781`), `D2_L_counterbore` (`6072.319993843`), `D3_L_boss` (`5483.237464069`), and `D4b_L_through_round_slot` (`6334.839289449`) are all exact and equal to `main` to the last digit; `D4a_L_blind_round_slot`, `D4c_L_blind_slot_r5_t1`, `D4d_plate_blind_slot_r5_t1`, and `D4e_L_round_slot_ridge` are approximate identically on both trees.
- **Walls (7):** `E1_wall_0.1` (sharp `390.955193`), 3 mm step beside corner at walls `1.4, 1.6, 2.8, 3.2` (`E2a`–`E2d`: all 4 sharp to `< 1e-6`), `E3a_wall_5.9_closed` (gained from `main` refused to exact sharp `18864.222868`), `E3b_wall_10.8_open1` (sharp `18928.647325`, error `< 1e-6`).
- **Openings (7):** `F1_open_none`, `F4_open_floor`, `F5_open_two_top_end`, `F6b_open_three_outer` (top + bottom + outer end `x=48`) all exact sharp to `< 1e-6`. Opening a face of the corner (`F2`, `F3`, `F6`) is refused identically on both trees by `solid-engine`'s `outer_face` check (`"Only the outermost face can be opened. The picked plane is at 24.000 mm and the outermost is at 48.000 mm along its normal."`).

Counts across the 40 stocks:
- Sharp and right (exact, within `0.001` step of sharp hand figure): **26** (23 strictly sharp, 3 where sharp = rolled: `C1_bore_0.1t`, `C4a`, `C4b`; includes 1 gain `E3a_wall_5.9_closed`).
- Rolled and equal to `main` to the last digit: **6** exact (`B1_pocket_round_plate`, `C3_bore_1.0t`, `D1_L_blind_hole`, `D2_L_counterbore`, `D3_L_boss`, `D4b_L_through_round_slot`), plus **5** approximate and **3** refused identical to `main`.
- **Exact on `main` and not on trial:** **0**.
- **Figure outside its step:** **0**.
- **Sharp body that passed checks and is not the body by hand:** **0**.

## 4. The fall-back is `main`'s, to the bit

Probe `du_item4.rs` run on both trees (`item4-trial.tsv`, `item4-main.tsv`):
- **10 rows from `price-joined.tsv`** (`LE-2-1`, `UE-1-0`, `TE-2-0`, `SE-0.5-1`, `XE-1-1`, `NF-2-1`, `NF-2-0`, `NH-4.9-2`, `NR-1-0`, `NJ-2-2`): bit-identical in `volume.to_bits()`, `area.to_bits()`, face count, status, and words.
- **10 fallback rows of my own** (`own_01_pocket_arc_plate`, `own_02_collar_tangent`, `own_03_through_slot_L`, `own_04_neck3_F_t2_o1`, `own_05_neck3_F_t2_o2`, `own_06_neck3_F_t2_o0`, `own_07_neck4_R_t2.5_o1`, `own_08_L_end12_t2_o1`, `own_09_L_end12_t1_o0`, `own_10_U_end12_t1.5_o1`): all 10 bit-identical to `main`.
- **Downstream tree after fallback Shell (`NF-2-1`):** `Shell` → `Fillet` (R1) → `Hole` (Ø3 on floor) → `Linear Pattern` (2 copies along Y) + second body (10×10×10 cube): every row bit-identical to `main`.
- **Repeat build in one session & Undo/Redo (`2.0 → 1.5 → Undo → Redo → Undo`):** bit-identical on both trees (`/usr/bin/diff -u item4-main.tsv item4-trial.tsv` exited `0`, zero diff across all 31 rows).

## 5. The sharp body in later features

Probe `du_item5.rs` run on trial (`item5-trial.tsv`) across 5 sharp Shells of my own (`S1_L_hole`, `S2_Vnotch_120`, `S3_step_hole`, `S4_L_outer_fillet`, `S5_arc_L`), each with all 6 downstream features plus chained Save/Reopen and Undo/Redo across the Shell (`2.0 → 1.5 → Undo → Redo → Undo`):
- Fillet R1 on the cavity's new sharp edge: 5/5 exact, error `≤ 1.8e-6` mm³.
- Hole through the corner: 5/5 exact, error `≤ 2.7e-9` mm³.
- Chamfer 0.5 mm on the rim: 5/5 exact, error `≤ 7.1e-8` mm³ (including `S5_arc_L`'s `0.023563277` mm³ arc-overhang wedge).
- Whole-body Mirror (`keep = true`): 5/5 exact at `2 × V_shell`, error `≤ 1.9e-6` mm³.
- Whole-body Linear Pattern (`count = 2`): 5/5 exact at `2 × V_shell`, error `≤ 1.5e-7` mm³.
- Union with a second body (+480 mm³): 5/5 exact, error `≤ 1.7e-8` mm³.
- Save/Reopen (`to_json` / `from_json`) and Undo/Redo across the Shell on the `Shell → Fillet → Chamfer` chain: 5/5 exact and identical to `0.000` mm³.

## 6. Saved files, made as a person makes them

Built by clicking in hidden windows of `main` (`reviewRm`), then opened in hidden windows of trial (`reviewP`), scripts `probes/item6_*.py`, saved files in `item6/`:
- **Commands on the rounded strip face in `main`'s window** (`Selected curved face on Shell 1. The feature could not be identified`):
  - `Sketch on Face` → refused (`"That face on Shell 1 is curved. Click a flat face or a plane to start a sketch on it."`).
  - `Hole` → refused (`"A hole on this round face is drilled from a point on a plane over it: press Plane for a plane over the face, Sketch on Face with the plane selected, Point where the hole goes, Finish Sketch, then Hole"`).
  - `Plane` → refused (`"A plane needs a flat face, or two parallel flat faces: this face is round. A plane through a round face's axis is not made yet: pick a flat face, or a base plane"`).
  - `Shell` → refused (`"Pick flat faces to leave open on one part of its own"`).
- **Saved files opened in trial's hidden window:**
  - `case1_floor` (Sketch 2 circle + Hole 2 on cavity floor): opens cleanly (`"Opened part.solid"`). `Sketch 2` stays on `"the inner face of Shell 1"`, `Shell 1` updates to sharp `5026.779 mm3`, `Hole 2` builds exact `4987.509 mm3`. Nothing lost.
  - `case2_fillet_beside` (Fillet 1 on rim edge beside the corner): opens cleanly. `Fillet 1` keeps `"1 edge picked: edge at Extrude 1 end / Shell 1 inner face"`, builds exact `5009.611 mm3`.
  - `case3a_strip_fillet` (Fillet 1 on the rounded strip's front arc edge): opens with `Fillet 1 (failed)`; status and Properties say `"Fillet 1 failed. The edge is no longer at the stored point. Pick it again. Showing Shell 1"`, `Shell 1` is `5026.779 mm3`, nothing else lost. Pressing `Use Pick` → clicking the surviving rim edge beside the corner → pressing `Use Pick` repairs it (`"Updated Fillet 1"`, `5009.611 mm3`). Pressing `Save` changes **only** the `pick_names` and `edges` lines of `Fillet 1` (verified by unified diff).
  - `case3b_strip_chamfer` (Chamfer 1 on the rounded strip's front arc edge): opens with `Chamfer 1 (failed)` and the same true sentence (`"The edge is no longer at the stored point. Pick it again."`). Nothing else lost.
- **Can a person in `main`'s window create a row like the engineer's section 4 last row (a face-picked `doc.hole` on the strip that lands silently on trial)?**
  - **No.** Direct `Hole`, `Plane`, and `Sketch on Face` all refuse the rounded strip face.
  - Following `ROUND_HOLE_HELP` by clicking (`Plane` → `Plane from Right` → `Distance = 17` → `Sketch on Face` → `Point` → `Finish Sketch` → `Hole`, `case4a_plane_hole`; and `Circle` → `Extrude Cut`, `case4b_plane_cut`) creates a Plane-anchored feature on `Base(Yz)` at `x = 17` (`"from": "plane"` / `Combine(Cut)`), neither of which references the rounded strip face. Opened on trial, `case4a_plane_hole` drills cleanly along the same axis through the sharp corner (`4755.977 mm3` exact on trial vs `4752.316 mm3` exact on `main`); `case4b_plane_cut` (tangent radius-1 circle at `(y=21, z=4)`) is approximate on **both** `main` and trial (`"approximate: the exact kernel could not verify this shape"`).

## 7. The take-outs

Each take-out was applied alone in `vendor/csg_brep_model/src/ops.rs`, tested against both `makepad-csg-brep-model -- shell_route_tests` and `solid-model --test shell_corners`, and restored with `git checkout -- vendor/csg_brep_model/src/ops.rs` (`git status --short` empty after each). Logs: `takeout{1,2,3,4}-{facade,model}.log`.

| Take-out | Edit | `shell_route_tests` | `shell_corners` | Caught? |
|---|---|---|---|---|
| 1 (eng #1) | Line 916 `(true, false) => ShellRoute::Rolling` | exit 101, 3 failed / 0 passed (0.50 s) | exit 101, `l_corners` & `neck_corners` failed (82.61 s) | Yes |
| 2 (eng #2) | Return `mitred` directly (drop fallback) | exit 101, 1 failed / 2 passed (0.46 s) | exit 101, `l_corners` & `neck_corners` failed (70.91 s) | Yes |
| 3 (eng #3) | Line 888 flat stock returns `ShellRoute::MitredFirst` | exit 101, 1 failed / 2 passed (1.47 s) | exit 101, `neck_corners` failed (83.69 s) | Yes |
| 4 (own) | Remove `twin_kernel`: both attempts share caller's `k` | **exit 0, 3 passed / 0 failed (1.32 s)** | **exit 0, 7 passed / 0 failed (157.91 s, all 432 rows)** | **No test catches this** |

Panic lines:
- **Take-out 1:** `the_scan_names_each_route`: `assertion left == right failed (left: Rolling, right: MitredFirst)`; `a_mitre_that_passes_is_the_answer`: `5019.9114857637605, the sharp figure 5026.778744522566`; `l_corners`: `47 of 72 rows red (74 findings): LF-0.5-0: ruled sharp, and not exact with the sharp figure (...)`; `neck_corners`: `15 of 72 rows red (15 findings): NF-0.5-0: not exact with the sharp figure (...)`.
- **Take-out 2:** `a_refused_mitre_leaves_nothing_for_the_rolling_offset`: `t 2: the Shell gave Err(Classified { kind: ShellOffset("2 mm"), message: "a wall of 2 mm could not be made in this part (the kernel's inward offset failed: offset::offset_executive::p2::shell_brep: upstream status 1001)" }), the rolling offset Ok(())`; `neck_corners`: `30 of 72 rows red (60 findings): NF-1-0: exact on main and not today (...)`; `l_corners`: `4 of 72 rows red (8 findings): LE-1-0: exact on main and not today (...)`.
- **Take-out 3:** `the_scan_names_each_route`: `assertion left == right failed (left: MitredFirst, right: Mitred)`; `neck_corners`: `8 of 72 rows red (16 findings): N_-1-0: named not exact, and not built as on main (...)` and `N_-1-0: a flat stock built otherwise than on main`.
- **Take-out 4 (no test catches):** Neither `shell_route_tests` (3/3 passed) nor the entire 432-row `shell_corners` suite (7/7 passed) catches removing `twin_kernel`; only a dead-code compiler warning (`function twin_kernel is never used`) appears.

## 8. The tracked parts

Scanned all 1,348 tracked `.solid` files: **109** contain a Shell (`item8-tracked-list.txt`). Probe `du_item8.rs` built every Shell item and every top-level root body of all 109 files with `LastAllowance` (120 s CPU) on both trees (216 rows: 108 active exact Shells, 1 suppressed Shell in `recheck-border.solid`, 68 exact roots, 39 refused roots; tables `item8-trial.tsv`, `item8-main.tsv`).

- `/usr/bin/diff -u item8-main.tsv item8-trial.tsv` exited **`0`** (zero bytes of difference): **0** tracked parts differ in raw volume, written volume, step, area, centre `(x, y, z)`, face count, or sentence.

## 9. Cost

Measured in process CPU time (`solid_engine::exact_cost`, never wall clock) on 5 large parts of my own (`du_item9.rs`, `du_item9b.rs`; stock warmed in cache first; tables `item9-*.tsv`, `item9b-*.tsv`):

| Part | Route / outcome | `main` CPU s | Trial CPU s | Ratio | `main` exact | Trial exact |
|---|---|---:|---:|---:|---|---|
| `L1_plate_20_pockets_holes` (10 pockets + 10 holes) | MitredFirst → sharp (141 vs 261 faces) | 57.967 | 57.337 | 0.99× | yes | yes |
| `L2_late_fail_rounded_u_16h` (U with R20 arc + 16 holes) | MitredFirst → sharp (67 vs 69 faces) | 1.889 | 2.005 | 1.06× | yes | yes |
| `L3_staircase_12_holes` (6 steps + 12 holes) | MitredFirst → sharp (67 vs 72 faces) | 71.807 | 69.817 | 0.97× | yes | yes |
| `L4b_u_r10_12h` (U with R10 arc + 12 holes) | MitredFirst → late verify fail → rolling fallback | 1.901 | 2.587 | 1.36× | yes | yes |
| `L4a_arc_plate_6p_10h` (R8 arc plate + 6 pockets + 10 holes) | approx on both trees (wall 1.499999 < 1.5) | 56.654 | 53.823 | 0.95× | no | no |

No build that `main` finishes inside its allowance runs out on trial (late-failure fallback ratio `1.36×`, well within both 5 s and 120 s allowances).

## 10. Nothing else moves

All run on trial (`reviewP`, `7e9efd1f`) with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time:
- Engine `shell_far` (2 passed, 131.85 s) and `shell_flat` (15 passed, 1038.62 s): exit `0`.
- Model `chamfer_runs` (19 passed, 44.58 s), `shell_corners` (7 passed, 165.46 s), `shell_documents` (25 passed, 281.29 s), `shell_walls` (3 passed, 0.23 s), `every_tracked_part_round_trips` (1 passed, 20.91 s): exit `0`.
- `tools/gate/volumes.sh`: exit `0`, `"volumes: 39 bodies compared, 0 not compared, all as recorded"` (224.7 s CPU).
- `tools/gate/demos.sh` on all 10 Shell demos (`v0.4`, `v0.6`, `v0.9`, `v0.14`, `v0.16`, `v0.21`, `v0.23`, `v0.26`, `v0.27`, `v0.28`): exit `0`, `"demos: 10 passed, 0 did not"`.
- Engine's whole crate (554 passed) and facade's (97 passed) taken from the engineer's and node's runs per the brief.

## 11. The window

Engineer's L + far Hole + 2 mm Shell open at top built by clicking on both trees (`probes/item11_window.py`; frames in `item11/trial/` and `item11/main/`):
- **Trial (`reviewP`):** Properties shows `"40 x 40 x 10 mm, volume 5026.779 mm3"`, `"Mass 5.027 g"`, `"area 5359.345 mm2, centre (16.748, 22.477, 3.619)"`. Zoomed corner frame (`item11/trial/corner.png`) shows a **sharp** inside corner.
- **`main` (`reviewRm`):** Properties shows `"40 x 40 x 10 mm, volume 5019.911 mm3"`, `"Mass 5.02 g"`, `"area 5352.478 mm2, centre (16.746, 22.478, 3.616)"`. Zoomed corner frame (`item11/main/corner.png`) shows a **rounded strip** at the inside corner.
- **While the Shell is building** (grabbed immediately after `Shell` with `wait=0`):
  - Because the preview mesh (`crates/engine/src/shell.rs::prism`) always uses sharp 2D mitres (`Region::offset(-t)`), **both** trees display a **sharp** corner while `"checking exact geometry: the exact body is still being built"`.
  - On **trial**: **4 grabbed frames** (`f00`–`f03`, `item11/trial/build_frames/f02.png`) show the sharp preview corner, then `f04`–`f05` settle to the exact **sharp** body (`5026.779 mm3`) with **no corner-shape jump**.
  - On **`main`**: **13 grabbed frames** (`f00`–`f12`, `item11/main/build_frames/f05.png`) show the sharp preview corner, then `f13` settles to the exact **rolled** body (`5019.911 mm3`), jumping from sharp to rolled. (Stocks that still fall back to rolled on trial, such as rounded ends or closed necks, keep `main`'s sharp-preview-to-rolled-exact transition.)

## 12. For the changelog

- A Shell's inside corner between two flat faces is now sharp even when the part also has curved faces such as holes or outer fillets (an L of 40 × 40 × 10 mm with a far 2 mm Hole and a 2 mm top-open Shell now builds exact at 5026.779 mm³, up from 5019.911 mm³ with a rounded corner).
- Inside corners beside a curved face (a boss's root, a blind hole, a counterbore, or two intersecting cylinders), any part that also contains one of those, a neck closed by the walls, a rounded end whose mitred check fails, and approximate Shells built from triangles stay rolled and unchanged from earlier versions.

---

## Runs log

All cargo / gate runs used `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time. Start times from `date` (2026-12-22 PST):

| Start | Run | Exit | Seconds | Counts / result |
|---|---|---:|---:|---|
| 21:18:26 | `makepad-csg-brep-model -- shell_route_tests` (trial) | 0 | 15 | 3 passed, 0 failed |
| 21:23:33 | Item 2 `du_item2` (trial, 30 rows) | 0 | 32 | 1 passed (30 rows) |
| 21:24:38 | Item 2 `du_item2` (`main`, 30 rows) | 0 | 16 | 1 passed (30 rows) |
| 21:28:06 | Item 3 `du_item3` (trial, 34 stocks) | 0 | 23 | 1 passed |
| 21:30:01 | Item 3 `du_item3` (`main`, 34 stocks) | 0 | 23 | 1 passed |
| 21:31:58 | Item 3b `du_item3b` (trial, 5 stocks) | 0 | 18 | 1 passed |
| 21:32:48 | Item 3b `du_item3b` (`main`, 5 stocks) | 0 | 22 | 1 passed |
| 21:33:57 | Item 3c `du_item3c` (trial + `main`, 2 stocks) | 0 | 6 | 1 + 1 passed |
| 21:36:46 | Item 4 `du_item4` (trial, 31 rows) | 0 | 22 | 1 passed |
| 21:37:33 | Item 4 `du_item4` (`main`, 31 rows) | 0 | 21 | 1 passed |
| 21:40:05 | Item 5 `du_item5` (trial, 55 checks) | 0 | 22 | 1 passed |
| 21:41:23 | `cargo build --release --offline -p solid -p solid-remote-client` (trial) | 0 | 13 | built fresh on `7e9efd1f` |
| 21:52:38 | Item 7 Take-out 1 (`shell_route_tests` + `shell_corners`) | 101 / 101 | 94 | 3 failed / 2 failed; restored |
| 21:54:36 | Item 7 Take-out 2 (`shell_route_tests` + `shell_corners`) | 101 / 101 | 86 | 1 failed / 2 failed; restored |
| 21:56:32 | Item 7 Take-out 3 (`shell_route_tests` + `shell_corners`) | 101 / 101 | 93 | 1 failed / 1 failed; restored |
| 21:58:30 | Item 7 Take-out 4 (`twin_kernel` out; `shell_route_tests` + full `shell_corners`) | 0 / 0 | 173 | 3 passed / 7 passed (not caught); restored |
| 22:03:34 | Item 8 `du_item8` (trial, 109 tracked files) | 0 | 86 | 1 passed (216 rows) |
| 22:05:36 | Item 8 `du_item8` (`main`, 109 tracked files) | 0 | 94 | 1 passed (216 rows) |
| 22:08:22 | Item 9 `du_item9` (trial, 3 large parts) | 0 | 50 | 1 passed |
| 22:10:01 | Item 9 `du_item9` (`main`, 3 large parts) | 0 | 54 | 1 passed |
| 22:11:38 | Item 9b `du_item9b` (trial + `main`, 2 late-fail parts) | 0 | 69 | 1 + 1 passed |
| 22:13:47 | Item 10 `solid-engine --test shell_flat --test shell_far` | 0 | 1174 | 15 + 2 passed, 0 failed |
| 22:34:03 | Item 10 `solid-model` (`chamfer_runs`, `shell_corners`, `shell_documents`, `shell_walls`, `every_tracked_part_round_trips`) | 0 | 519 | 19 + 7 + 25 + 3 + 1 = 55 passed, 0 failed |
| 22:43:07 | Item 10 `tools/gate/volumes.sh` | 0 | 78 | 39 bodies compared, all as recorded |
| 22:44:56 | Item 10 `tools/gate/demos.sh` (10 Shell demos) | 0 | 450 | 10 passed, 0 did not |

## Windows started and how each ended

Every window was started hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, file copy in review folder, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`) and ended with `solid-remote <pid> quit` (never killed), confirmed gone with `pgrep`:
- `21:42:59` `item6/step0_main` (`reviewRm`): quit via remote client, exit 0.
- `21:44:05` `item6/c1_main`, `c2_main`, `c3_main` (`reviewRm`): each quit via remote client, exit 0.
- `21:45:26` `item6/c23_main` (`reviewRm`): quit via remote client, exit 0.
- `21:46:58`, `21:47:16`, `21:47:46` `item6/c4a_main`, `c4b_main` (`reviewRm`): each quit via remote client, exit 0.
- `21:48:33`, `21:49:23`, `21:50:02`, `21:51:08` `item6/open_*_trial` (`reviewP`) and `check_c4b_main` (`reviewRm`): each quit via remote client, exit 0.
- `22:52:50` `item11/trial` (`reviewP`, `rec` attempt timed out waiting for idle frames): window quit cleanly via remote client in `finally`, exit 0.
- `23:08:32` `item11/trial` (`reviewP`) and `item11/main` (`reviewRm`): both quit via remote client, exit 0.

## Probes not run

- App `mass_properties::`, `export::`, and 25 source guards: taken as run on `8985c1e0` per header (210 passed, 0 failed, 908 s).
- Full `solid-engine` (554 passed) and full `makepad-csg-brep-model` (97 passed) crates: taken from the engineer's and node's runs per Item 10.
- Facade-direct opening of re-entrant corner faces (`F2`/`F3`/`F6` bypassed `solid-engine`'s `outer_face` refusal): not run as a separate facade test; through `Document` / `MeshEngine` both trees refuse identically with `"Only the outermost face can be opened"`.

## Final state (checked at 23:09:12 PST)

- `/Users/edwardtan/git/solid-new/.worktrees/new/reviewP`: `HEAD = 7e9efd1f6f41c6427c2a7ca13cb75cce21815569`, `git status --short` empty (all untracked probes removed, `ops.rs` restored).
- `/Users/edwardtan/git/solid-new/.worktrees/new/reviewRm`: `HEAD = d15961ed8cb43868000615d5e16d5268b6f14209`, `git status --short` empty.
- Running processes of mine: none (`pgrep` returned nothing).

