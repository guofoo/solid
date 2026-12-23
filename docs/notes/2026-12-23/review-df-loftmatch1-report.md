# Review DF of `loftmatch1` (`1bef9ff2`, against its base `28e2667e`): the report (agy), 2026-12-23

Saved by the architect from the reviewer's `report.md`, word for word (a fresh agy reviewer, the engineer being Opus; 2026-12-23 05:59 to 07:37). Its probes, tables and logs are beside this file in `review-df-loftmatch1-evidence/`. Decision N-748 is the reading.

---

Not clean

Review DF, 2026-12-23. Trial: `reviewP` at `1bef9ff2ea231e9b4826a26c959be58e2b56080c`. Base: `trialB` at `28e2667e2d85c479ce094d466949b3645524ac18`. Evidence, probes, tables and logs are in `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-df/`.

## Findings

### Finding 1 (decides N-728 ruling 3): The arm (`walls_hold` + measured erosion behind a declined cutter) writes volumes outside its doubt — and outside its written step — on flat-faced 3-section V-notched Lofts joined anew

**Smallest part that shows it (both doubt and written step miss):**
A 3-section Loft over 30 mm (`z = 0, 15, 30`) of a 60 × 60 mm square with a vertical 10° V-notch 22 mm deep on the +X face (`nw = 44 tan 5° = 3.849501 mm`), whose −X and +Y walls step inward by 1 mm at `z = 15` (`[-29, 30] × [-30, 29]`), shelled with a **2.0 mm** wall and the top open (`vn3_d4_10deg_t2`; single connected cavity, `x_tip = -14.947 > xL_max = -26.996`, `y_n = 3.757 < yT_min = 26.996`). The degree-4 vertex at `(-29, 29, 15)` causes `mitres::cutter` to decline, sending the Loft into the branch's arm (`wall_layers` + `walls_hold` -> `arm_held`).

- **Hand figure (closed-form plane offset):** `23318.927 mm³` (stock `104939.665 mm³`).
- **Trial (`1bef9ff2`, route `arm_held`):** `mesh = 22243.987`, `shown = 22230.823 ± 447.307` -> **writes `about 22000 mm³` (step `1000`)**. Off by `1088.104 mm³` (**2.433× its doubt**, and **1.319 steps outside its written step**).
- **Base (`28e2667e`):** `mesh = 21805.204`, `shown = 21613.120 ± 1779.125` -> writes `about 20000 mm³` (step `10000`), within both doubt (`0.959×`) and written step (`0.332×`).

With an 8° V-notch and 2.0 mm wall (`vn3_d4_8deg_t2`, hand `23693.688 mm³`): trial (`arm_held`) writes `22288.336 ± 388.715` -> `about 22000 mm³` (step `1000`), **3.615× outside its doubt** and **1.694 steps outside its written step** (base writes `about 20000` at step `10000`, `0.369` steps).

Even at the changelog's own **20° V-notch** angle with a **0.5 mm** wall (`vn3_d4_20deg_t0.5`, hand `5814.701 mm³`): trial (`arm_held`) writes `5784.628 ± 23.441` (`1.283×` outside its doubt; base: `5739.806 ± 333.261`, `0.225×`).

Across the 25-row V-notch matrix (`probe_4d_ruling3.rs`, angles 20°/15°/12°/10°/8° × walls 0.5/1.0/1.5/2.0/2.5 mm): **22 rows took `arm_held` and ALL 22 missed their hand figure outside their doubt** (`1.001×` to `4.065×` of `sv_err`), with 2 missing their written step as well. Why: `wall_layers` uses the global polar dual, which rounds/clips the sharp V-notch mitre instead of extending the notch planes to their sharp intersection (a missing wedge of volume `∝ t² H / tan θ`), `walls_hold` accepts it, and `display::cavity_walls` only budgets `area × t ∝ t² H` on the unmatched bevel facet without the `1 / tan θ` factor. Under decision N-728 ruling 3, `walls_hold` is not a verification in law M's sense, and the head must take **arrangement S** (or refuse) where the cutter declines.

### Finding 2: Two stale / untrue sentences in `CHANGELOG.md` (Item 13)
- `CHANGELOG.md` lines 1117–1122: claims the 40 m across, 60 m out Loft with a 0.05 mm wall (`F1 n3 lean 10 Top k=1000 away wall 0.05`, hand `157737392.921`) drops off planes onto triangles and reads `"about 157700000 mm3"`. On `1bef9ff2` (with Law 1), `stack` succeeds and it builds `157737392.921224 ± 324.309` and reads **`about 157737000 mm3`** (step `1000`).
- `CHANGELOG.md` lines 1169–1177: claims a Shell of an L Loft (`40 × 30` less `15 × 12` lofted 25 mm to `30 × 24` less `10 × 10` moved 10 mm, `1.3 mm` wall, top open) is hollowed from triangles and reads `"about 5000 mm3"` (`5114.266` built, `5115.334` by hand). On `1bef9ff2` (with Law M, `mitres::cutter`), it builds `5115.333740 ± 0.000000` (step `0.001`) and reads **`about 5115.334 mm3`**. (Lines 1181–1183 also state that behind Law M the measured hollowing's doubt holds, which Finding 1 disproves on sharp V-notched 3-section Lofts.)

## List apart (the base's own faults)

1. **Leaning convex hexagonal Lofts built as before (`mitres::Offset::Erode` with planar claim, 0.001 step):**
   In `probe_4.rs` (4A), both `hex2_lean` (regular hexagon `r=22` to `r=14` moved `(7, -4)` over 26 mm) and `hex3` (`r=20 -> 26 -> 16`, lean `(0,0) -> (4,0) -> (8,0)` over 24 mm) are similar outlines built as before (`joined_anew == false`). On **both** base (`28e2667e`) and trial (`1bef9ff2`), `mitres::cutter` returns `Some(Offset::Erode)` for convex stock (`supports.iter().all(|&s| s)`), which runs `wall_layers` and publishes it with `PLANAR` tag (step `0.001`), leaving walls too thin at the leaning openings:
   - `hex2_lean_top_0.5`: hand `2048.081`, both trees write `2047.968` (step `0.001`, 113 steps out).
   - `hex2_lean_both_2.0`: hand `5530.568`, both trees write `5528.993` (step `0.001`, 1575 steps out).
   - `hex3_top_0.5`: hand `2328.878`, both trees write `2327.827` (step `0.001`, 1051 steps out).
   - `hex3_top_2.0`: hand `8678.818`, both trees write `8664.016` (step `0.001`, 14803 steps out).
   - `hex3_bot_1.0`: hand `4198.451`, both trees write `4197.373` (step `0.001`, 1077 steps out).
   - `hex3_both_1.5`: hand `5339.517`, both trees write `5328.467` (step `0.001`, 11051 steps out).
2. **Base's sampled route on 8° V-notch 3-section Loft (`vn3_d4_8deg_t1.5` and `vn3_d4_8deg_t2`):** on base, raw doubt is slightly exceeded (`1.001×` and `1.198×` of `sv_err`), though written step holds (`0.218` and `0.369` steps).
3. **Squares turned `1e-7°` and `1e-6°` at `k = 1000` (`30 m × 30 m × 25 m`, origin and away, 0.5 mm wall, top open — Item 6B):** on **both** base (`28e2667e`) and trial (`1bef9ff2`), the sampled route writes `about 3000000000 mm³` (step `1e9`, `sv = 2.50876e9 ± 1.342e8`) against hand `1949945000.500 mm³` (`1.050` steps out of step). Identical on both trees.

## Item 1: First runs

All green on `1bef9ff2`:
- App `export::` (app test binary count before run: `0`): started Wed Dec 23 06:00:52 PST 2026, finished 06:03:06 PST 2026 (134 s wall, 69.05 s test; exit 0; 26 passed, 0 failed, 0 ignored).
- Engine `loft_joining`: started 06:03:42 PST 2026 (2 s wall, 0.55 s test; exit 0; 8 passed, 0 failed, 0 ignored).
- Engine `loft_saved_finishes`: started 06:03:44 PST 2026 (2 s wall, 0.88 s test; exit 0; 3 passed, 0 failed, 0 ignored).
- Model `loft_shells`: started 06:03:46 PST 2026, finished 06:05:03 PST 2026 (77 s wall, 75.27 s test; exit 0; 13 passed, 0 failed, 0 ignored).

## Item 2: The Loft, by my own arithmetic

`probe_2_3.rs` (`df_item2_thirty_lofts`, started 06:06:14 PST 2026 on trial [0.44 s], 06:06:17 PST 2026 on base [0.08 s after 23.16 s compile], exit 0; `item2_trial.tsv`, `item2_base.tsv`).
30 Lofts joined anew (squares, rectangles, hexagons, Ls, pentagon, trapezoid, T-shape; turned, leaning, one corner moved; 2, 3, and 4 sections) checked against my own independent analytical ruled-solid formula (with independent least-turn corner matching).
- **30 of 30 pass on the trial:** every written volume is within its step (max `0.498` steps; raw mesh volume matches the independent analytical integral to `< 1e-6 mm³` on all 30) and within `shown.error`. On the base, 23 of the 30 Lofts differ from the corner-to-corner ruled solid by `> 1 mm³` (e.g. `sq_turn20`: hand `22047.6947`, trial `about 22000` [step `100`, `sv_err=17.21`], base `about 20000` [step `10000`, `22663.1`]).

## Item 3: Built as before

`probe_2_3.rs` (`df_item3_as_before`, run in the same `probe_2_3` invocation: 06:06:14 trial [0.98 s], 06:06:17 base [1.05 s], exit 0; `item3_trial.tsv`, `item3_base.tsv`).
22 Lofts (10 agreeing: similar rectangles 2–4 sections straight & leaning, rectangular/square/hexagonal prisms, similar L 2–3 sections, L prism leaning; 12 near the edge: one corner moved `1e-12..1e-6` mm, turned `1e-12..1e-5` deg, width `5e-10..1e-8` mm), each tested bare plus Shell (1 mm top open), Fillet (0.5 mm), Chamfer (0.5 mm), and Hole (dia 2, depth 5).
- **15 Lofts built as before** (all 10 agreeing + `edge_corner_1e-12`, `edge_turn_1e-12`, and the 3 exact `edge_width` cases): **0 mismatches across all 75 builds** — identical to the bit (`volume`, `area`, `centre`, steps, route, and sentence) on both trees.
- **7 Lofts joined anew** (`edge_corner_1e-10..1e-6`, `edge_turn_1e-10..1e-5`): **7 of 7 within step (`0.001`) of the hand figure**.

## Item 4: The Shell of a Loft joined anew (and reaching the arm)

1. **Part 4A (40 rows, `probe_4.rs`, `item4_trial.tsv`, `item4_base.tsv`, `item4_routes.log`; trial 30.04 s at 06:10:17, exit 0; base 290.00 s at 06:10:54, exit 0):**
   - 34 joined-anew rows (17 `direct`, 8 `stacked`, 8 `cutter`, 1 `erode_batch` pentagon): **all 34 match the hand figure to `0.001`**.
   - 6 similar-hexagon rows (`hex2_lean_*`, `hex3_*`) were built as before (`erode_batch`) and miss on **both** trees (listed in List apart above).
2. **Part 4B (40 rows targeting the arm, same run):**
   - Reached the arm on **30 rows** (`22 arm_held`, `8 arm_sampled`; the other 10 took `7 cutter`, `1 stacked`, `2 direct` — the 2 `direct` rows, `arm_conv3_side_1.0` and `2.0`, match the exact band-0-only plane hand figures `3427.913653` and `6483.377800` to `1e-6`).
   - 25 of the 30 arm rows built, all 25 held both doubt and step on this first batch; 5 refused (`arm_l3_str_both_1.0` and `arm_u3_lean_both_1.0` via `arm_sampled` with `"This curved multi-opening shell needs the exact kernel."`; `arm_t3_lean_top_1.5` via `arm_held` with `"The shell walls do not close..."`; `arm_l2_narrow_3.5` and `4.2` via `arm_held` with `"A picked face is still covered..."`, which is true because the 6 mm top leg fills at 3.5 mm wall).
   - Every row trial refuses that base builds right (across 4A, 4B, 4D): **2 rows total** — `arm_t3_lean_top_1.5` (hand `5766.184`, base `about 10000` step `10000` on old joining, mesh `5222.706`; trial: `"The shell walls do not close..."`) and `arm_l2_narrow_3.5` (hand `10646.422`, base `about 10000` step `10000` on old joining, mesh `10636.642`; trial: `"A picked face is still covered..."`, true because the 6 mm top leg fills at 3.5 mm wall).
3. **Part 4C & 4D (`probe_4c_arm.rs` at 06:16:52 [0.48 s, exit 0] and `probe_4d_ruling3.rs` at 06:18:20 [21.39 s trial, exit 0], 06:19:28 [182.82 s base, exit 0]; `item4c_trial.tsv`, `item4d_trial.tsv`, `item4d_base.tsv`, `item4d_routes.log`):**
   - **Finding 1 above:** 22 of 25 rows in `4D` took `arm_held` and **all 22 missed their hand figure outside their doubt** (`1.001×` to `4.065×`); 2 (`vn3_d4_10deg_t2`, `vn3_d4_8deg_t2`) missed their written step too (`1.319` and `1.694` steps out). The other 3 rows (`vn3_d4_15deg_t0.5`, `vn3_d4_12deg_t2`, `vn3_d4_8deg_t2.5`) took `arm_sampled` and held their written step (`0.136`, `0.305`, `0.047` steps; the latter two exceeded raw `sv_err` at `1.452×` and `1.281×`, the same sharp-notch sampling miss base shows on `8deg_t1.5/t2`). In `4C`, `vn3_vert_v8deg_t3` also took `arm_held` and missed its doubt (`32274.739 ± 1534.277` vs hand `35180.460`, `1.894×` doubt).

## Item 5: Far out (N-688)

`probe_5_6.rs` (`df_item5_and_item6`, started Wed Dec 23 06:24:00 PST 2026 on trial [87.66 s, exit 0], 06:25:29 PST 2026 on base [462.03 s, exit 0]; `item56_trial.tsv`, `item56_base.tsv`, `analyze_5_6.py`):
- **7 rows from `r8_far17.txt` (Group 5A):** All 7 of 7 are in step on the trial (`steps_off` `0.006` to `0.385`), none out of step:
  - `far17_F0_n4_bot_k100_0.05`: hand `1591369.247`, trial `1591370` (step `10`, `0.075` steps), base `0` (step `1e7`).
  - `far17_F0_n4_bot_k1000_0.05`: hand `159142259.502`, trial `159140000` (step `1e4`, `0.226` steps), base `1e9` (step `1e9`).
  - `far17_F1_n3_l10_top_k1000_0.05`: hand `157737392.924`, trial `157740000` (step `1e4`, `0.261` steps), base `0` (step `1e12`).
  - `far17_F2_n4_l10_top_k10000_0.05`: hand `12643385046.0`, trial `12643000000` (step `1e6`, `0.385` steps), base `0` (step `1e17`).
  - `far17_L40_l0_k1000_0.05`: hand `207591972.230`, trial `207590000` (step `1e4`, `0.197` steps), base `0` (step `1e10`).
  - `far17_L36_l10_k1000_0.05`: hand `203216951.570`, trial `203220000` (step `1e4`, `0.305` steps), base `0` (step `1e13`).
  - `far17_Leq_l10_k1_0.5` (equal L at `~1e8 mm` out, 0.5 mm wall): hand `1900.231919`. On base `28e2667e` (which already carries Law 1 and Law M), both trial and base now write **`1900.231913`** (step `0.001`, `0.006` steps off), whereas pre-Law-1 `main` wrote `19999.999996`.
- **10 own Lofts sketched 1 km, 10 km, 50 km, and 100 km out (Group 5B):** All 10 of 10 in step on the trial (`steps_off` `0.000` to `0.408`), none out of step (on base, 2 multi-opening rows refuse and the rest fall to coarse sampled steps up to `1e9`).

## Item 6: The rows that moved

Same run (`probe_5_6.rs`, Groups 6A and 6B):
- **2 rows that went from in step to refused (`mov_ref_F1_n3_l10_Top/Both_k1e4_away_0.05`):**
  - Trial refuses both with: `"The shell walls do not close. Change the thickness or choose another opening."`
  - Base (`28e2667e`) refuses both too (`Top`: `"The body could not be hollowed with 0.05 mm walls. Try a thinner wall."`; `Both`: `"This curved multi-opening shell needs the exact kernel."`).
  - **Is the trial's refusal sentence true?** Yes: at `k = 10000` (`250 m` tall) with a `0.05 mm` wall (`5e6:1` ratio), the eroded cavity mesh fails `!closed(&mesh)`, and changing thickness to `0.5 mm` builds cleanly (`mov_F1_n3_l10_Top_k1e4_away_0.5`: hand `157737392920`, trial `157737000000` step `1e6`, `0.393` steps).
- **4 of the 12 exact rows a step coarser (`mov_ex_F0_n2_Bot_k100_away_260`, `..._0.05`, `..._k1000_away_600`, `mov_ex_F2_n2_Top_k100_away_90`):**
  - All 4 are **bit-identical** between trial and base (`exact`, same `mesh_vol`, `sv_err`, `vw`, `vs`), and all 4 are in step (`0.131` to `0.394` steps off hand). They moved vs round 7 solely because base `28e2667e` carries `shellwalls1` round 4.
- **14 other moved rows from `r8_sweep_moved.txt`:** All 14 in step on the trial (`steps_off` `0.000` to `0.465`). Note `mov_F1_n3_l10_Top_k1e3_away_0.05` (the 40 m across, 60 m out Loft from `CHANGELOG.md` lines 1117–1122): trial writes `157737000` (step `1000`, `sv_err = 324.309`), contradicting the changelog's `"about 157700000 mm3"` (Finding 2).
- **The 4 out-of-step rows (Group 6B: `out_turn_1e-7` and `1e-6` deg at `k=1000`, origin and away, 0.5 mm wall):** Identical on both base and trial (`vw = 3e9`, step `1e9`, `1.050` steps off hand `1949945000.5`); listed in **List apart** above.

## Item 7: Finishes on a Loft

`probe_7.rs` (`df_item7_save_on_base` on base: started Wed Dec 23 06:34:56 PST 2026, 4.06 s, exit 0; `df_item7_open_on_trial` on trial: started 06:35:02 PST 2026, 4.16 s, exit 0; `item7_docs/base_saved.tsv`, `trial_opened.tsv`, `trial_junction.tsv`):
- **11 documents saved on the base** (`sq20` Fillet/Chamfer/Hole/Shell + second corner pick `11_sq20_crease_chamfer`; `rect15` Fillet/Chamfer/Hole/Shell; `rect3` Fillet; `broken` Chamfer; every document also carried an unrelated 10 × 10 × 10 mm companion Box):
  - Opened on the trial: **all 11 stand on the exact edge or face they were saved on** (`dist_to_target` `0.252–0.336 mm` for all 7 edge finishes — matching half the `0.5 mm` radius/size; top Holes centered at `(0.04, 0.01, 21.17)` and `(0.00, 0.00, 21.99)` with volumes `21947.291` vs hand `21947.164` and `14787.271` vs hand `14787.217`; top Shells centered on `z = 12.96` and `11.31`).
  - None landed elsewhere without a word, and the companion Box was preserved identically (`1000.000000 mm³`) in all 11 documents.
  - (Vanished non-corner crease refusal is also covered by `loft_saved_finishes::a_vanished_crease_refuses_rather_than_moving`, green in Item 1.)
- **Merge junction (`mesh_engine.rs:1096-1104`, Chamfer 0.5 mm on corner edge of 40×20 → 20×20 Loft, hand `14996.634272`):**
  - `exact_stock_fresh_pick`: `build_within` → **`exact`**, `14996.634272` (step `0.001`); `mesh_only` → `about`, `14996.642605` (written `15000`, step `10`).
  - `exact_stock_old_pick` (pick saved on base's old joining edge `(15, 8.333, 12.5)`): `build_within` falls back cleanly from exact to triangle path with `carried_picks`, building `14996.642605` (written `15000`, step `10`, reason `"the exact kernel could not verify this shape"`); `mesh_only` builds the same `14996.642605`.
  - `tri_3sec_fresh_pick` and `tri_3sec_old_pick`: both build `14996.642605` (written `15000`, step `10`) under both `build_within` and `mesh_only`.

## Item 8: In the window

Documents generated by `probe_8_gen.rs` (`df_item8_gen_docs`, Wed Dec 23 06:36:58 PST 2026, 0.00 s, exit 0) and opened by path in hidden windows (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, `run_item8.py` at 06:36:59 PST 2026 and `run_item8.py edit` at 06:41:18–06:41:20 PST 2026, exit 0):

1. **Square turned 20° (`doc1_sq20.solid`, `Loft 1` selected):**
   - **Tree (both):** `Part 1, >Loft 1, >>Sketch 1, >>Sketch 2`
   - **Status bar (both):** `Selected Loft 1` | `Drag: orbit   Shift-drag or right button: pan   Wheel: zoom   mm`
   - **Trial (`pid=50181`, ended exit 0 via `solid-remote quit`):**
     - `2 sections: Sketch 1, Sketch 2`
     - `about 38.451 x 38.451 x 25 mm, about 22000 mm3`
     - `Mass about 22 g`
     - `about 4790 mm2, centre (0, 0, 13) (approximate)`
     - `approximate: an exact loft needs the sides of the rectangles to be parallel`
   - **Base (`pid=50211`, ended exit 0 via `solid-remote quit`):**
     - `2 sections: Sketch 1, Sketch 2`
     - `about 40 x 40 x 25 mm, about 20000 mm3`
     - `Mass about 20 g`
     - `about 5000 mm2, centre unavailable (approximate)`
     - `approximate: an exact loft needs the sides of the rectangles to be parallel`
2. **Loft 40 × 20 to 30 × 20 over 25 mm, top moved 10 mm along +X, 1 mm Shell top open (`doc2_lean_shell.solid`, `Shell 1` selected):**
   - **Tree (both):** `Part 1, >Loft 1, >>Sketch 1, >>Sketch 2, >Shell 1`
   - **Status bar (both):** `Selected Shell 1` | `Drag: orbit   Shift-drag or right button: pan   Wheel: zoom   mm`
   - **Trial (`pid=50242`, ended exit 0 via `solid-remote quit`):**
     - `about 45 x 20 x 25 mm, about 3410.75 mm3`
     - `Mass about 3.411 g`
     - `about 6925.619 mm2, centre (3.623, 0, 9.812) (approximate)`
     - `approximate: the exact kernel could not offset the shell walls inward by 1 mm`
   - **Base (`pid=50253`, ended exit 0 via `solid-remote quit`):**
     - `about 45 x 20 x 25 mm, about 3000 mm3`
     - `Mass about 3 g`
     - `about 7000 mm2, centre (0, 0, 10) (approximate)`
     - `approximate: the exact kernel could not offset the shell walls inward by 1 mm`
3. **L of 40 × 30 less 15 × 12 lofted 25 mm to 30 × 24 less 10 × 10 at 10× size, 0.05 mm wall top open (`doc3_l10_shell.solid`, `Shell 1` selected):**
   - **Tree (both):** `Part 1, >Loft 1, >>Sketch 1, >>Sketch 2, >Shell 1`
   - **Status bar (both):** `Selected Shell 1` | `Drag: orbit   Shift-drag or right button: pan   Wheel: zoom   mm`
   - **Trial (`pid=50392`, ended exit 0 via `solid-remote quit`):**
     - `about 400 x 300 x 250 mm, about 20752.933 mm3`
     - `Mass about 20.753 g`
     - `about 830171.868 mm2, centre (-14.035, -12.41, 90.256) (approximate)`
     - `approximate: an exact loft needs identical outlines here, directly in line`
   - **Base (`pid=50418`, ended exit 0 via `solid-remote quit`):**
     - `about 400 x 300 x 250 mm, about 20000 mm3`
     - `Mass about 20 g`
     - `about 800000 mm2, centre unavailable (approximate)`
     - `approximate: an exact loft needs identical outlines here, directly in line`
4. **Edit, Undo, Redo, Save, Close, Reopen (`win_edit_doc2.solid`, trial):**
   - First attempt (`pid=50696`, ended exit 0 via `solid-remote quit`) timed out waiting for literal `"3410.750"` when the UI formats `"3410.75 mm3"`.
   - Re-run (`pid=60286`, ended exit 0 via `solid-remote quit`): opened at `about 45 x 20 x 25 mm, about 3410.75 mm3`; edited `Sketch 1` `Length 1 = 40 mm` → `50 mm` (read back with `json=1` before Return) and finished sketch → `Shell 1` rebuilt to `about 50 x 20 x 25 mm, about 3837.15 mm3`, `Mass about 3.837 g`, `about 7778.819 mm2, centre (6.549, 0, 9.288) (approximate)`; **Undo** restored `about 45 x 20 x 25 mm, about 3410.75 mm3`, `about 6925.619 mm2, centre (3.623, 0, 9.812)`; **Redo** restored `about 50 x 20 x 25 mm, about 3837.15 mm3`, `about 7778.819 mm2, centre (6.549, 0, 9.288)`; **Save** wrote `win_edit_doc2.solid` (`2511 → 2720` bytes); reopened in a fresh hidden window (`pid=60425`, ended exit 0 via `solid-remote quit`) and matched every Properties line word for word.

## Item 9: The take-outs, arm checks with the cutter in, and the stack's bound

1. **Take-outs on `crates/engine/src/shell.rs` against `solid-model --test loft_shells` (`run_item9.py`, restored with `git checkout -- crates/engine/src/shell.rs` after every run):**
   - **Baseline clean (`00_baseline_clean`):** started Wed Dec 23 06:43:17 PST 2026, exit `0`, 13 passed / 0 failed, `56.06 s` wall (`user 88.43 s, sys 1.65 s`).
   - **Pair 1 — cutter out of a Loft joined anew's order + `walls_hold` out (`01_pair1_nocutter_nowallshold`):** started 06:44:13 PST 2026, exit `101`, 11 passed / **2 failed**, `61.83 s` wall (`user 121.68 s, sys 7.21 s`):
     - `thread 'every_shell_on_a_loft_of_ls_writes_its_figure_within_its_step' panicked at crates/model/tests/loft_shells.rs:293:5: 1 of 54 Shells on Lofts of Ls: Ls [36.0, 28.0, 12.0, 10.0] to [28.0, 30.0, 14.0, 8.0], lean 10, turned and away, scale 10, wall 6: refused: A picked face is still covered. Try a thinner wall or choose another opening.`
     - `thread 'every_large_shell_on_a_loft_of_ls_is_refused_or_right' panicked at crates/model/tests/loft_shells.rs:530:5: 8 of 144 large Shells on Lofts of Ls: Ls [40.0, 30.0, 15.0, 12.0] to [30.0, 24.0, 10.0, 10.0], lean 0, at the origin, scale 10, wall 0.05: volume written 20600 (step 10), hand 20752.93266011431` (plus 7 more volume/area misses).
     - **Restored:** `every_shell_on_a_loft_of_ls_writes_its_figure_within_its_step` (06:45:15, exit `0`, 1 passed, `5.77 s` wall / `0.24 s` test) and `every_large_shell_on_a_loft_of_ls_is_refused_or_right` (06:45:20, exit `0`, 1 passed, `0.24 s` wall / `0.08 s` test).
   - **Pair 2 — cutter out + sampled hand-back replaced with `verify::failure()` (`02_pair2_nocutter_refuse_sampled`):** started 06:45:21 PST 2026, exit `101`, 12 passed / **1 failed**, `64.48 s` wall (`user 124.42 s, sys 7.85 s`):
     - `thread 'every_shell_on_a_loft_of_ls_writes_its_figure_within_its_step' panicked at crates/model/tests/loft_shells.rs:293:5: 1 of 54 Shells on Lofts of Ls: Ls [36.0, 28.0, 12.0, 10.0] to [28.0, 30.0, 14.0, 8.0], lean 10, turned and away, scale 10, wall 6: refused: The shell did not leave the requested walls and cavity. Try another thickness.`
     - **Restored:** 06:46:25 PST 2026, exit `0`, 1 passed, `5.51 s` wall / `0.25 s` test.
   - **Three single take-outs (all green as the engineer reported):**
     - `walls_hold` out alone (`03_single_nowallshold`): started 06:46:31 PST 2026, exit `0`, 13 passed, `59.10 s` wall (`user 94.17 s, sys 2.24 s`).
     - Sheet check (`d < t / 2.`) out alone (`04_single_nosheet`): started 06:47:30 PST 2026, exit `0`, 13 passed, `66.00 s` wall (`user 101.02 s, sys 2.27 s`).
     - Sampled hand-back → `verify::failure()` alone (`05_single_refuse_sampled`): started 06:48:36 PST 2026, exit `0`, 13 passed, `71.03 s` wall (`user 107.95 s, sys 2.54 s`).
   - **Cutter alone out of a Loft joined anew's order (`06_single_nocutter_only`):** started 06:49:47 PST 2026, exit `0`, **13 passed**, **`772.04 s` wall** (`user 1015.46 s, sys 46.64 s`, test `767.31 s` — 13.8× slower than clean `56.06 s`, because the large thin L shells fall through `walls_hold` to `Construction::Sampled`).
2. **Can a document be made that holds each check of the arm with the cutter in? And can any document reach the stack's bound? (`run_item9_diag.py` at 07:04:01 PST 2026 [54.88 s wall, exit 0]; `run_item9_diag2.py` at 07:06:00 PST 2026 [87.78 s wall, exit 0]; `item9_diag.log`, `item9_diag2.log`):**
   - **What I tried (with the cutter IN, temporary diagnostic prints in `walls_hold` and `stacked`, restored after):** 64 straight/leaning 3-section L Lofts (linear and genuinely bent middle section `[40,30,15,12] → [36,28,14,11] → [28,22,10,8]`, scales `k = 1..1e5`, origin and 100 km out, walls `0.05, 0.5, 1.5*k`), 3 V-notched 3-section Lofts from 4D (`15°/0.5`, `12°/2.0`, `8°/2.5`), `loftcopies`'s separate Linear Pattern of a 20×14 → 10×8 Loft, 6 slightly-twisted 3-section Lofts (`1e-6°..3e-5°`), and 16 extreme convex 3- and 4-section Lofts (tiny `k = 0.02`, grazing bends `1e-5..1e-3 mm`, acute pinches, `F1/F0/F2` up to `k = 1e6`, steep leaning `steep_k1e6_0.05`, and 100 km out).
   - **Arm checks with the cutter IN:**
     - **Deep air (`FAIL_INTERIOR` in `walls_hold`):** **YES — held with the cutter in.** Fired on **12 documents** with the cutter in (`vn3_d4_15deg_t0.5`, `vn3_d4_12deg_t2`, `vn3_d4_8deg_t2.5`, `twist3_deg1e-5_k1_t1`, `L3BENT_lean0_k1e5_t0.05/0.5`, and `L3BENT_lean10_k100/k1e4/k1e5_t0.05/0.5`). On `L3BENT_lean0_k1e5_t0.05`, `wall_layers` leaves the stock whole (`FAIL_INTERIOR depth=1.5`) and `walls_hold` catches it; without deep air it publishes the whole stock.
     - **Sampled hand-back vs refusal:** **YES — held with the cutter in.** On `vn3_d4_15deg_t0.5` (`vw = 6000` step `1000`, hand `5863.728`), `twist3_deg1e-5_k1_t1` (`vw = 3000` step `1000`), and `L3BENT_lean10_k100_t0.5` (`vw = 20000000` step `1e7`), `walls_hold` hands off to `Construction::Sampled`, which builds a valid Shell within step; replacing `Ok(Construction::Sampled)` with `Err(verify::failure())` refuses them.
     - **Kept faces whole (`FAIL_AREA`) and thin sheet (`FAIL_SHEET`):** **NOT triggered** by any of the 70+ cutter-declined documents tested with the cutter in; under Law 1 (local stock-frame Booleans), whenever `wall_layers` failed on a bent 3-section L at `k ≥ 100`, `FAIL_INTERIOR` fired (the floor holes and opening sheets that originally triggered `FAIL_AREA`/`FAIL_SHEET` in round 7 occurred on 2-section Ls before Law 1 + Law M).
     - *(Note: per Finding 1, under N-728 ruling 3 the arm itself fails on sharp V-notched 3-section Lofts, so the head should take arrangement S rather than keeping the arm.)*
   - **The stack's bound (`|vol - expected| <= FACET_ROUNDING * area * size`):** **YES — real documents reach and hold it even since Law 1.**
     - `F1_n3_l10_k1e4_org_0.05` and `F1_n3_l10_k1e4_away_0.05` already exceed the bound (`closed = true`, `diff = 4.434e5`, `bound = 3.233e5`, **`ratio = 1.372`**). (The engineer's single take-out stayed green only because it replaced `FACET_ROUNDING * area * size` with `1e-9 * stock = 1.157e7`, which accepted `F1` at `0.44` steps off.)
     - **`steep_k1e6_0.05`** (3-section convex Loft `(0, 5e7, 2e7, 0) → (1e7, 3e7, 3e7, 4e7) → (2e7, 4e7, 1e7, 8e7)`, `0.05 mm` wall, top open; hand `~3.300e14`): gives `closed = true`, `expected = 3.300e14`, **`diff = 2.996e14`, `bound = 1.664e11`, `ratio = 1800.64`**. Without the stack's bound, `stacked` would publish a closed body missing 91% of its volume (~300 steps out of step); with the bound in, `stacked` rejects it and the Shell is refused cleanly.

## Item 10: Nothing else moves

1. **Every tracked `.solid` part's roots on both trees (`probe_10_tracked.rs`, `compare_tracked.py`, `item10_trial.tsv`, `item10_base.tsv`):**
   - Trial (`1bef9ff2`): started Wed Dec 23 07:08:08 PST 2026, exit `0`, 1 passed, `259.03 s` test (`265 s` wall).
   - Base (`28e2667e`): started Wed Dec 23 07:12:33 PST 2026, exit `0`, 1 passed, `285.24 s` test (`288 s` wall).
   - **1,348 tracked `.solid` files** (`1,035` unique texts, `1,346` files with roots, **`1,525` total roots**: `719 exact`, `88 about`, `87 ERR`, `631 NO_SOLID`): **`1,525` identical, `0` moved** across `route`, `vol`, `vw`, `vs`, `area`, `aw`, `as`, and `sentence`.
2. **Volumes, model tests, and demos (`run_item10_tests.sh`, `item10_*.log`, all on `1bef9ff2`, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, pre-run app test binary count `1`):**
   - `tools/gate/volumes.sh`: started Wed Dec 23 07:18:01 PST 2026, finished 07:19:13 PST 2026 (`72 s` wall, `231.3 s` CPU), exit `0`: `volumes: 39 bodies compared, 0 not compared, all as recorded`.
   - `solid-model --test shell_mitres`: started 07:19:13 PST 2026, finished 07:20:00 PST 2026 (`47 s` wall, `45.21 s` test), exit `0`, 5 passed / 0 failed / 0 ignored (asserts the base's exact totals `[24, 0, 42]`, `[144, 0, 300]`, `[144, 0, 252]`, `[82, 6, 134]` in `crates/model/tests/shell_mitres/main.rs`, unchanged from base).
   - `solid-model --test shell_documents`: started 07:20:00 PST 2026, finished 07:26:16 PST 2026 (`376 s` wall, `373.55 s` test), exit `0`, 30 passed / 0 failed / 0 ignored.
   - `solid-model --test shell_walls`: started 07:26:16 PST 2026, finished 07:26:18 PST 2026 (`2 s` wall, `0.18 s` test), exit `0`, 3 passed / 0 failed / 0 ignored.
   - `solid-model --test shell_corners`: started 07:26:18 PST 2026, finished 07:29:04 PST 2026 (`166 s` wall, `164.72 s` test), exit `0`, 7 passed / 0 failed / 0 ignored.
   - `solid-model --test chamfer_runs`: started 07:29:04 PST 2026, finished 07:29:51 PST 2026 (`47 s` wall, `45.05 s` test), exit `0`, 19 passed / 0 failed / 0 ignored.
   - `solid-model --test sketch_file_roundtrip -- every_tracked_part_round_trips --exact`: started 07:29:51 PST 2026, finished 07:30:08 PST 2026 (`17 s` wall, `14.66 s` test), exit `0`, 1 passed / 0 failed / 0 ignored (6 filtered out).
   - `tools/gate/demos.sh` (`v0.4`, `v0.6`, `v0.9`, `v0.10`, `v0.14`, `v0.16`, `v0.18`, `v0.21`, `v0.23`, `v0.26`, `v0.27`, `v0.28`): started 07:30:08 PST 2026, finished 07:34:40 PST 2026 (`272 s` wall), exit `0`: all 12 `PASS` (`demos: 12 passed, 0 did not`). Every demo script quit its hidden window via its own `stop_app` (`solid-remote quit`).

## Item 11: Cost

`probe_11_cost.rs` (`df_item11_cost`, measuring `CLOCK_PROCESS_CPUTIME_ID`, started Wed Dec 23 06:40:37 PST 2026 on trial [3.63 s wall, exit 0], 06:40:42 PST 2026 on base [56.44 s wall, exit 0]; `item11_trial.tsv`, `item11_base.tsv`):
- **20 Lofts:** Trial total **`0.1580 s` CPU** (max `0.0208 s` on `sq_t44`; twisted Lofts `7–21 ms` vs `0.3–3 ms` on base due to the 0.02 mm mesh; flat Lofts joined anew `0.09–0.19 ms`, faster than base's `0.6–2.6 ms`). Base total **`0.0353 s` CPU** (max `0.0097 s`).
- **20 Shells of Lofts:** Trial total **`6.4482 s` CPU** (all 18 flat-faced shells combined `0.1784 s` CPU; the 2 twisted sampled shells `sh_sq_t1e-4_1.0` = `1.8506 s` and `sh_sq_t20_1.0` = `4.4192 s`). Base total **`91.1794 s` CPU** (max `19.7496 s` on `sh_l3_l10_1.0`, and `sh_sq_t1e-6_1.0` failed with `ERR` on base vs `0.0007 s` OK on trial). **14.1× faster total CPU across all 20 shells, and ~500× faster on flat-faced Lofts joined anew.**
- **`loft_shells` test crate:** `/usr/bin/time -p` on clean `1bef9ff2` (`00_baseline_clean`, started Wed Dec 23 06:43:17 PST 2026, exit 0, 13 passed): `real 56.05 s`, **`user 88.43 s`, `sys 1.65 s` (`90.08 s` total CPU)** (test binary reported `54.95 s`; Item 1 run was `75.27 s` test / `77 s` wall).

## Item 12: Can the code be kept

Read `crates/engine/src/sections.rs`, `crates/engine/src/loft_before.rs`, `crates/engine/src/shell/direct/stack.rs`, and `crates/engine/src/shell.rs` (plus the remaining diffs in `finish.rs`, `mesh_engine.rs`, `convex.rs`):
- **Order (`direct`, `stack`, `cutter`, `arm`):** Not summarized in one place at the top of `exact_shell` (each branch carries local comments, and `prism` sits between `stack` and `cutter`).
- **Thresholds and reasons:**
  - `1e-9` nanometre for "as before" (`sections.rs:601-626`): stated with reason (review CC finding 3).
  - `64` pieces a side (`sections.rs:233-236`): **no comment or reason** where it stands (only `CHANGELOG.md` mentions its consequence above ~1.7 m).
  - Stack's bound (`FACET_ROUNDING * area * size`, `shell.rs:85-91`): stated with reason (N-635, 40 m Loft 60 m out).
  - `SLIGHT_MM = 1e-5`, `TIE = 1e-9`, `1e-7` seam nearness, `1e-12` parallel: documented. `N = 6`, depths `[1.5, 3.]`, `1e-7 * whole` in `walls_hold`, `1e-9` in `stack.rs:133`, `1e-5 * size` in `loft_before.rs:104`: undocumented.
- **Unheld by tests:** stack's bound (since Law 1), every check of the arm with the cutter in (see Item 9), the flat-Loft `direct::resolved` refusal (unreachable under ±1e8 sketch limits), the 64-piece chord cap on large Lofts, and Ruling 3's doubt bound on non-convex multi-section Lofts (broken in Finding 1).

## Item 13: The changelog's passages

Checked `CHANGELOG.md` lines 1057–1186 against `probe_13_changelog.rs` (`df_item13_changelog_checks`, Wed Dec 23 06:39:32 PST 2026, 1.25 s, exit 0) and Items 2–8:
- **Verified true on trial:** `sq20` (`22047.695`, Properties `"about 22000 mm3"`, base `"about 20000 mm3"`), `40x20 → 30x20` leaning 10 mm 1 mm Shell (`3410.750`, window `"about 3410.75 mm3"`), `40x30` L at 10× size 0.05 mm Shell (`20752.933`, base `"about 20000 mm3"`), `40x20 → 20x20` turned `1e-5°` (`3143.3566 ± 0.0009` → `"about 3143.36 mm3"`) and `1e-4°` (`3134.124 ± 89.124` → `"about 3000 mm3"`), 4-section `1.7 mm` wall (`5037.533`), `aboutLoft` `16×8 / 23×11.5 / 30×15` with `0.8` and `1.8 mm` walls (`2195.521`, `4581.107`), `40×20 → 20×20` `0.5 mm` Fillet (`14998.555`) and Chamfer (`14996.634` exact, `14996.643` mesh_only → `"about 15000 mm3"`).
- **Clarification (lines 1094–1096):** "A 30 mm square lofted to one widened by up to a nanometre is built as before; widened by 1e-8 mm, its corners stand 2.5e-9 mm from the old joining's, and it is built as joined" — applies only on the triangle/mesh path; under `build_within` both trees build it via the exact kernel (`exact`, bit-identical).
- **Untrue on trial (`1bef9ff2`) — Finding 2 above:**
  1. Lines 1117–1122: claims the 40 m across, 60 m out Loft with a 0.05 mm wall drops off planes and reads `"about 157700000 mm3"`. Trial builds it via `stack` and reads **`about 157737000 mm3`** (`157737392.921 ± 324.309`, step `1000`).
  2. Lines 1169–1177: claims the L Loft (`40×30` less `15×12` to `30×24` less `10×10` moved 10 mm, `1.3 mm` wall) is hollowed from triangles and reads `"about 5000 mm3"` (`5114.266` built). Trial builds it via `mitres::cutter` (`5115.333740 ± 0.000000`, step `0.001`) and reads **`about 5115.334 mm3`**. (Lines 1181–1183 also overstate the reliability of the measured hollowing arm behind Law M, refuted by Finding 1.)

## Probes not run

- **Whole crates (`solid-engine`, `solid-model`, `solid`) beyond what Items 1 and 10 asked:** not run (the engineer ran `mass_properties::`, the 25 app guards, and the whole engine crate on the merge commit; Item 1 ran `export::`, `loft_joining`, `loft_saved_finishes`, and `loft_shells`; Item 10 ran all 1,348 tracked `.solid` parts, `volumes.sh`, the 6 model binaries, and the 12 Loft/Shell demos).
- **The remaining 22 demo scripts** that do not use a Loft or a Shell: not asked in Item 10.
- **Exhaustive replay of all 1,806 far Shells and all 4,224 sweep rows:** Item 5 built 7 rows from `r8_far17.txt` plus 10 own far Lofts (1–100 km), and Item 6 built 20 moved rows from `r8_sweep_moved.txt` plus the 4 out-of-step rows, as asked.
- **Individual take-out runs for `kept faces whole` (`FAIL_AREA`) and `deep air` (`FAIL_INTERIOR`) alone, and for the stack's bound alone:** Item 9 ran the two pairs, three single take-outs (`walls_hold`, `sheet`, `sampled hand-back`), and `cutter` alone, plus diagnostic probes on 70+ cutter-declined documents with the cutter in (showing `FAIL_INTERIOR` and `sampled hand-back` fire with the cutter in, `FAIL_AREA` and `FAIL_SHEET` did not trigger under Law 1, and `steep_k1e6_0.05` reaches the stack's bound at `ratio = 1800.64`).
- **Large-chord standoff measurements (1.8 m, 3 m, 30 m, 1300×130, 1200×120) and `three circles` (`16235.266`) in `CHANGELOG.md`:** already measured on the branch in Review CC (third read, item F); not re-measured here.

## State at end

Verified at Wed Dec 23 07:35:03 PST 2026:
- Trial worktree (`reviewP`): clean (`git status --short` empty), detached at `1bef9ff2ea231e9b4826a26c959be58e2b56080c`.
- Base worktree (`trialB`): clean (`git status --short` empty), detached at `28e2667e2d85c479ce094d466949b3645524ac18`.
- No commits were made, no branch was switched, all temporary probes compiled inside crates were copied to `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-df/` and removed from both worktrees, and nothing started by this review is still running.
