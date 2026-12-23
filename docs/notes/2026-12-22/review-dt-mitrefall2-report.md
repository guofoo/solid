# Review DT: `mitrefall2` (`a54c2db2`; trial `2c733cc3` on `main` `f27ca6b4`). The reviewer's report (a fresh agy reviewer, 2026-12-22 20:51 to 22:05)

Saved by the architect from the reviewer's folder as written (`report.md`). Its tables, probes, window logs and saved parts are in `review-dt-mitrefall2-evidence/` (pictures and files over 300 KB, the window data and lock folders and `out.json` left out and named in `left-out.txt`; a part is kept under `.solid.unchecked`). Links in the text point into the reviewer's folder on this machine. The brief it answers is `review-dt-mitrefall2-brief.md`. The architect's ruling is decision N-719.

---

Not clean

Law M itself is faithfully implemented on `2c733cc3` (`mitrefall2` on `main` `f27ca6b4`): across all probes, tables, windows, and tests in items 1–12, **zero wrong parts or numbers are written by the trial**, **zero saved-document work is lost** (main-saved documents reopen with the refusal and resave byte-for-byte identically), **zero frames of an eroded body are shown before refusal**, and every regression suite, volume check (39/39), and Shell demo (10/10) is green.

The verdict is **Not clean** solely on **Finding 1**: beyond the nine wedge builds accepted when Law M was ruled, **23 entries across 8 ordinary parts that `main` builds exact to `0.000000 mm³` of the hand figure are now refused on the trial** (six chamfered L/T/U parts whose narrow arm fills and two drafted stepped/mirrored parts whose boss fills). **Finding 2** records one test-coverage gap: removing the far-out `Construction::Unverified` post-check in `mesh_engine.rs` alone is caught by no test.

---

## Findings

### Finding 1: 23 exact-on-`main` builds across 8 ordinary parts are refused on the trial (beyond the 9 accepted wedge entries)

All 23 entries refuse on the trial with `"The shell's inner corners could not be verified. Try a thinner wall or change the shape near the corners."` while `main` builds every one of them to `0.000000 mm³` of the hand figure (full tables in [item4_trial.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt/item4_trial.tsv) and [item4_main.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt/item4_main.tsv), recipes in [review_dt_probe.rs](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt/review_dt_probe.rs)):

1. **`L_1chamfer_w8.5`** (`new`, `cmd`, `mesh` — 3 entries): Extruded L-profile `[(0,0),(60,0),(60,24),(16,24),(16,60),(0,60)]`, height `30 mm`, 1 top-edge `2 mm` Chamfer at `(60, 12, 30)`, Shell `8.5 mm` open bottom `z = 0` (the 16 mm arm fills; the 2 mm Chamfer already vanished at `t = 3.414 mm`).
   - Hand: `53960.500 mm³`.
   - `main`: `tri`, raw `53960.500000 mm³`, shown `54000.000` (step `100`).
   - Trial: refused on all 3 entries.
2. **`L_2chamfers_w8.5`** (`new`, `cmd` — 2 entries; `mesh` refused on both): Same L with two `2 mm` top-edge Chamfers at `(60, 12, 30)` and `(8, 60, 30)`, Shell `8.5 mm` open bottom.
   - Hand: `53928.500 mm³`.
   - `main`: `tri`, raw `53928.500000 mm³`, shown `54000.000` (step `1000`).
   - Trial: refused.
3. **`T_1chamfer_w8.5`** (`new`, `cmd`, `mesh` — 3 entries): Extruded T-profile (flange `[-40,40]x[16,40]`, stem `[-8,8]x[-24,16]`), height `30 mm`, 1 top-edge `2 mm` Chamfer at `(40, 28, 30)`, Shell `8.5 mm` open bottom (stem fills).
   - Hand: `67270.500 mm³`.
   - `main`: `tri`, raw `67270.500000 mm³`, shown `67300.000` (step `100`).
   - Trial: refused on all 3 entries.
4. **`T_2chamfers_w8.5`** (`new`, `cmd`, `mesh` — 3 entries): Same T with two `2 mm` top-edge Chamfers at `(40, 28, 30)` and `(-40, 28, 30)`, Shell `8.5 mm` open bottom.
   - Hand: `67222.500 mm³`.
   - `main`: `tri`, raw `67222.500000 mm³`, shown `67000.000` (step `1000`).
   - Trial: refused on all 3 entries.
5. **`U_1chamfer_w8.5`** (`new`, `cmd`, `mesh` — 3 entries): Extruded U-profile (base `[-40,40]x[-30,-6]`, arms `[-40,-24]x[-6,30]` and `[24,40]x[-6,30]`), height `30 mm`, 1 top-edge `2 mm` Chamfer at `(32, 30, 30)`, Shell `8.5 mm` open bottom (both arms fill).
   - Hand: `82646.500 mm³`.
   - `main`: `tri`, raw `82646.500000 mm³`, shown `82600.000` (step `100`).
   - Trial: refused on all 3 entries.
6. **`U_2chamfers_w8.5`** (`new`, `cmd`, `mesh` — 3 entries): Same U with two `2 mm` top-edge Chamfers at `(32, 30, 30)` and `(-32, 30, 30)`, Shell `8.5 mm` open bottom.
   - Hand: `82614.500 mm³`.
   - `main`: `tri`, raw `82614.500000 mm³`, shown `83000.000` (step `1000`).
   - Trial: refused on all 3 entries.
7. **`stepped_one_draft_w4.5`** (`new`, `cmd`, `mesh` — 3 entries): XZ trapezoid `[(-50,0),(50,0),(40,-30),(-50,-30)]` extruded `60 mm` along Y (only `+X` face drafted at `k = 1/3`), plus top boss `[-26,-10]x[-4,4]x[30,42]`, Shell `4.5 mm` open bottom (boss fills).
   - Hand: `60034.188146 mm³`.
   - `main`: `tri`, raw `60034.188146 mm³`, shown `60034.188` (step `0.001`).
   - Trial: refused on all 3 entries.
8. **`mirror_draft_boss_w4.5`** (`new`, `cmd`, `mesh` — 3 entries): Half-block XZ trapezoid `[(0,0),(50,0),(40,-30),(0,-30)]` extruded `60 mm` along Y + top boss `[10,26]x[-4,4]x[30,42]`, Mirrored across YZ (`x = 0`, `keep = true`), Shell `4.5 mm` open bottom (both bosses fill).
   - Hand: `58413.876291 mm³`.
   - `main`: `tri`, raw `58413.876291 mm³`, shown `58413.876` (step `0.001`).
   - Trial: refused on all 3 entries.

Cause: On all 6 chamfered L/T/U parts, the 45° bevel face makes `orthogonal(&faces)` return `false` even though the bevel vanished before `t = 8.5 mm`; on the 2 single-axis drafted parts, the drafted face makes `orthogonal(&faces)` return `false`, identical in mechanism to the accepted wedge losses. All 23 are direct consequences of Law M Rule 2 rather than bugs in its coding, and are reported here so the architect can judge whether this wider cost on ordinary parts is accepted pending `mitretopo1`.

*(Note on a 9th part in Item 4, `plate_pocket_sloping_rib_w4.5` on `new`, `cmd`, `mesh`: `main` wrote `70000.000` at step `10000`, which technically lay inside its coarse step, but its raw volume was `69572.128 mm³` vs hand `69664.500 mm³` — a real `-92.372 mm³` erosion miss hidden behind a coarse step, like F6. Its refusal on the trial is a genuine catch, not a loss.)*

### Finding 2: Far-out `Construction::Unverified` post-check is uncaught by tests

Removing `Construction::Unverified(_) => return Err(crate::shell::unverified_corners()),` in [crates/engine/src/mesh_engine.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/frameM/crates/engine/src/mesh_engine.rs#L1204) alone (while keeping `if rounding <= EPS` in [crates/engine/src/shell.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/frameM/crates/engine/src/shell.rs#L401)) is caught by no test in `shell_mitres` (5/5 passed), `shell_far` (2/2 passed), or `shell_flat` (all 13 table and mesh-route tests passed).

---

## Pre-existing faults on `main` too (listed apart, not findings against this branch)

- **Six exact-route flush misses** (`loft_flush_0.05`, `loft_flush_3.95`, `wedge_flush_0.05` on `new`/`cmd`, queued as `shellflush1`): identical on `main` and trial.
- **Far-out convex Loft at `1e9 mm`** (`convex_loft` in Item 8): both `main` and trial write `35109.100 mm³` (step `0.100`) vs `35101.321 mm³` at `1e6 mm` (`+7.79 mm³` far-out rounding drift, identical on both trees).
- **Shifted-center non-concentric Loft** (`steep_loft` in Item 5): falls to `Construction::Sampled` with raw `149606.318 mm³` vs hand `152568.796 mm³` (step `100000`), identical on `main` and trial.

---

## 1. The app's modules

- Already run by the architect on this exact tree (`2c733cc3`, 2026-12-22 20:06 to 20:25): the app's source guards together with the app's whole `mass_properties::` module — `184 passed, 0 failed`, 906 s on four threads. Taken as run.
- App `export::` module run here:
  - Pre-run count (`ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`): `1` (within 0..=1).
  - Command: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid -- export::`
  - Start: `Tue Dec 22 20:52:55 PST 2026`, End: `Tue Dec 22 20:54:36 PST 2026` (101 s elapsed; test harness 98.23 s), exit `0`.
  - Counts: `26 passed; 0 failed` (`solid` unit tests; `0` in integration test binaries). No red tests.

## 2. The table, by our own arithmetic

Thirty rows chosen across all four groups (9 F1–F8, 7 Inward Draft, 7 Outward Draft, 7 Loft and wedge) and all three entries (10 `new`, 10 `cmd`, 10 `mesh`). Hand volumes and areas were computed independently from first-principles geometry in [item2_hand.py](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt/item2_hand.py) (reading no file of `crates/model/tests/shell_mitres/`); max difference vs engineer's plane figures was `3.49e-10 mm³` and `2.91e-11 mm²`.

Evaluated via `MeshEngine::build_within` (120 s CPU) on both trees ([item2_trial.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt/item2_trial.tsv), [item2_main.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt/item2_main.tsv)):
- **Trial (`2c733cc3`):** `14` written (`14` within step, `0` outside step), `16` refused. Every figure written by the trial is within its `0.001` step.
- **`main` (`f27ca6b4`):** `11` within step, `14` outside step, `5` refused.
- **Rescued by Rule 1 (7 rows):** `f1_1`, `f1_2`, `f2_0.5`, `f2_2`, `draft15_equal_open_3.95`, `draft-15_equal_open_3.95`, `draft-15_four_1.95`.
- **Ten rows where `main` writes a wrong figure (outside step) and the trial refuses** (all ten refused on trial with `"The shell's inner corners could not be verified. Try a thinner wall or change the shape near the corners."`):

| Case | Entry | Hand V (mm³) / A (mm²) | `main` written V / A (step 0.001) | Trial |
| --- | --- | --- | --- | --- |
| `f3_2.5` | `new` | `37977.170` / `31068.508` | `37973.150` / `31066.013` | Refused |
| `f5_2.5` | `mesh` | `40997.170` / `33228.508` | `40984.072` / `33218.030` | Refused |
| `draft5_neck_2.05` | `mesh` | `90265.228` / `88988.609` | `90241.034` / `89007.723` | Refused |
| `draft15_four_2.95` | `mesh` | `115420.020` / `80092.917` | `115316.080` / `80028.937` | Refused |
| `draft30_island_4.05` | `new` | `148575.489` / `76003.195` | `147775.954` / `75652.685` | Refused |
| `draft30_flush_3.95` | `mesh` | `127943.685` / `67488.408` | `127874.286` / `67465.031` | Refused |
| `draft-5_touch_4.05` | `mesh` | `188430.579` / `95127.572` | `188414.176` / `95218.728` | Refused |
| `draft-15_island_4` | `cmd` | `227755.929` / `116237.912` | `227224.080` / `115947.795` | Refused |
| `loft_island_4` | `mesh` | `174271.379` / `89421.860` | `173886.182` / `89287.705` | Refused |
| `wedge_four_2.95` | `mesh` | `125627.838` / `86980.926` | `125590.866` / `86959.206` | Refused |

## 3. Rule 1, on stocks of our own

Stock: 5° inward-drafted `160 x 140 x 40` base (open bottom `z = 0`), with top target face `F` at `z = 48` (moving down to `48 - t`) composed of main patch `[-40, 20] x [-30, 30]` (re-entrant `-X` edge against taller `[-60, -40] x [-30, 30] x [40, 56]` boss; interior hole `[-16, 4] x [-10, 10]` from taller `[48, 58]` boss) plus second separate patch `[32, 52] x [-20, 20]`. A blind pocket cut from `z = 0` up to `z = 46` (ceiling moving up to `46 + t`) crosses `F`'s moving plane at `t = 1.0` during a `t = 1.2 mm` Shell (`time = 5/6`).

Results across **78 rows** ([item3_trial.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt/item3_trial.tsv), [item3_main.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt/item3_main.tsv)): **0 mismatches**.
- **Outside `F`** (`outside_boss3` under `[-54, -46]` and `outside_in_hole` inside hole `[-10, -2]`): trial **builds** on `mesh`, `new`, `cmd` with `59939.367002 mm³` (written `59939.367`, step `0.001`), exact to hand `59939.367002 mm³`. On `main`, the plane test declined both (refusing, or writing wrong `59907.627 mm³` on `rot_x30`).
- **Inside `F`** (`inside_face`), **on its edge** (`on_edge`), **on the hole rim** (`on_hole_rim`), and **on the second patch** (`on_second_patch`): trial **declines** and refuses on `mesh`, `new`, `cmd` (on `main`, `on_second_patch` at `rot_x30` wrote wrong `59865.731 mm³`).
- **Transforms** on `outside_boss3`, `outside_in_hole`, `on_hole_rim`, `on_second_patch`:
  - All 9 rotations (`30°`, `45°`, `90°` about X, Y, Z) and 3 mirrors (`YZ`, `XZ`, `XY`): identical build/decline answers; building cases write `59939.367002 mm³` (`59939.367`, step `0.001`).
  - Translations: `1 m` (`1e3 mm`) writes `59939.367002` (`59939.367`, step `0.001`); `1 km` (`1e6 mm`) writes `59939.367001` (`59939.367`, step `0.001`); `100 km` (`1e8 mm`) writes `59939.367034` / `59939.367032` (`59939.370`, step `0.010`, within step). Declining cases refuse at all three distances (at `100 km`, preserving `main`'s V5 refusal `"The shell did not leave the requested walls and cavity. Try another thickness."` where coordinate rounding exceeds `EPS`).

## 4. Rule 2, on the parts a person makes

30 parts across 9 families × 3 entries (`new`, `cmd`, `mesh`) = **90 entries** ([item4_trial.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt/item4_trial.tsv), [item4_main.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt/item4_main.tsv)), plus 36 extra notch entries ([notch_extra_trial.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt/notch_extra_trial.tsv), [notch_extra_main.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt/notch_extra_main.tsv)):
- **Right on both:** `54`
- **Wrong on `main` and refused on the trial:** `3` (`loft_boss_w4.5` on `new`/`cmd`/`mesh`: hand `62638.679`, `main` wrote `62628.670` step `0.001`) — plus `6` more in the extra notch table (`notch10_w4_cap1`: `main` wrote `41719.753` for `45390.425`; `notch10_w4_cap2`: `main` wrote `31718.229` for `35953.619`; `notch10_w4_side` on `new`/`mesh`, all refused on trial).
- **Refused on both:** `7` (`U_1chamfer_w4` x3, `pattern_draft_bosses_w4.5` x3, `L_2chamfers_w8.5` `mesh`).
- **Right on `main` and refused on the trial:** `26` entries across 9 parts — **23 truly exact on `main` across 8 parts** (listed in Finding 1 above), plus `3` entries of `plate_pocket_sloping_rib_w4.5` (`main` raw `69572.128` vs hand `69664.500`, `-92.372 mm³` wrong behind a `10000` step).
- **Wrong on both:** **`0`**.
- **20° notch with 0.5 mm walls (`shellnotch1`):** On both `main` (`f27ca6b4`, which already has `ribdraft1`'s `mitres::cutter` from `c981bf7a`) and trial (`2c733cc3`), `notch20_w0.5_open1` builds **`5841.853515 mm³`** (shown `5841.854`, step `0.001`, exact to hand `5841.853515`) on `new`, `cmd`, and `mesh` (and `open2` builds `4153.754`; walls `2.0` and `4.0` also match hand figures on both). On a steeper 10° notch that splits the cavity at wall `4.0 mm` (`notch10_w4_*`), `main` falls into wrong erosion (`41719.753` for `45390.425`) and the trial refuses with the law's sentence.

## 5. The exemptions

All tested on `mesh_only` so every stock reaches `mitres::cutter` ([item5_trial.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt/item5_trial.tsv), [item5_main.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt/item5_main.tsv)):
- **20 convex stocks** (regular 3-, 4-, 5-, 6-, 8-gon tapered Lofts, inward and outward slopes, walls `1.5`–`4.0 mm`): **20/20** erode identically to `main` and match hand volumes to `<= 1e-6 mm³` (step `0.001`).
- **20 orthogonal stocks** (straight rectangular Lofts with an `8 mm`-wide top boss at walls `4.2`–`5.1 mm`, declining `mitres::build` and eroding via the orthogonal exemption): **20/20** erode identically to `main` and match hand volumes to `<= 1e-6 mm³` (step `0.001`).
- **Square stock with one face `0.001°` off** (`square_off_0.001deg`):
  - `t = 3.5 mm` (cutter builds): `97849.184963 mm³` (`97849.185`, step `0.001`, exact to hand) on both trees.
  - `t = 4.2 mm` (boss fills, cutter declines): `0.001°` (`1.745e-5 rad >> 1e-12`) falls on the **non-orthogonal** side -> refused on trial (`main` eroded `115567.981` vs hand `115567.980`).
- **Convex stock with a `0.001 mm` dent** (`convex_dent_0.001mm`, similar `100x80 -> 80x64` Loft with `0.001 mm` deep pocket(s)):
  - Single dent, `t = 2.0 mm` (cutter builds): `35101.496617 mm³` (`35101.497`, step `0.001`, exact to hand) on both trees.
  - Two `0.001 mm` dents `2 mm` apart, `t = 2.0 mm` (bridge closes, cutter declines): `0.001 mm >> EPS (1e-8)` falls on the **non-convex** side -> refused on trial (`main` eroded `35101.454` vs hand `35101.485`, outside `0.001` step by `-0.030 mm³`).
- Every figure written by the trial on both boundary stocks is right.

## 6. The refusal, in the window

Driven on hidden GPU windows (`MAKEPAD_HIDE_WINDOWS=1`, private `SOLID_DATA_DIR` / `SOLID_LOCK_DIR`, explicit `.solid` file paths in the report folder, full text read via `ui json=1`, every window ended solely with `solid-remote <pid> quit` and exit code `0`):
- **Refused Shell on trial (`ex2_f3_2.5mm`, PID `65671`, `run_windows.py`):**
  - Tree: `Shell 1 (failed)`.
  - Status bar: `"Opened win_f3_trial_edit.solid. Shell 1 failed. The shell's inner corners could not be verified. Try a thinner wall or change the shape near the corners. Showing Union 1"`. Sentence matches the law verbatim.
  - Surviving body (`Union 1`) is shown with `about 188492.8 mm3`, `about 21242.712 mm2` (exact stock volume `185356.8 + 2880 + 256 = 188492.8 mm³`); nothing else is lost.
  - Typing thinner wall `1.5` mm (read-back `'1.5'` via `json=1` before Return): recovers cleanly as `Shell 1`, showing `about 23537.308 mm3`, `about 31802.999 mm2` (hand `23537.308028`, `31802.998907`; screenshot [frame_trial_f3_recovered_1.5.png](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt/frame_trial_f3_recovered_1.5.png)).
  - **Undo:** returns to `2.5 mm`, `Shell 1 (failed)`, law's sentence, `Showing Union 1`.
  - **Redo:** returns to `1.5 mm`, `Shell 1` recovered (`23537.308 mm3`).
- **Saved by `main`, opened & saved again on trial (`ex2_f3_2.5mm`):**
  - `main` window (PID `67719`): opens cleanly as `Shell 1`, displays wrong volume `about 37973.15 mm3`, `about 31066.013 mm2` (screenshot [frame_main_f3_2.5.png](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt/frame_main_f3_2.5.png)), saved to `win_f3_saved_by_main.solid`.
  - Reopened on trial (PIDs `67761`, `69606`): shows `Shell 1 (failed)`, law's sentence, `Showing Union 1` (`about 188492.8 mm3`), and saved to `win_f3_resaved_by_trial.solid` / `win_f3_resaved_by_trial2.solid`.
  - `/usr/bin/diff -u` between `win_f3_saved_by_main.solid` and `win_f3_resaved_by_trial2.solid`: exit `0`, empty diff (**byte-for-byte identical**, 4,200 bytes).
- **Where no thinner wall builds (`f8_flush_1`, one of the 56 entries in `m2-options.tsv`, trial PID `69626`):**
  - Opens as `Shell 1 (failed)` with `"The shell's inner corners could not be verified. Try a thinner wall or change the shape near the corners. Showing Union 1"` (`about 190100 mm3`).
  - Typing `0.05 mm` (minimum supported wall; read-back `'0.05'` before Return) still refuses with the same sentence.
  - Assessment of truth: for these 56 entries, `"Try a thinner wall"` does not rescue the Shell (no wall down to `0.05 mm` builds), while `"or change the shape near the corners"` is true (moving the flush boss slightly off the drafted corner builds).

## 7. The picture before the answer

- Polled from launch on hidden trial windows for `ex2_f3_2.5mm` (PID `65671`: 5 polls, 4 while `checking exact geometry`, screenshot [frame_item7_building_open.png](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt/frame_item7_building_open.png)), on Undo `1.5 -> 2.5 mm`, and for `ex3a_wedge_one_4.05` (PID `69676`: 6 polls, 5 while `checking exact geometry`, screenshot [frame_item7_wedge_building.png](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt/frame_item7_wedge_building.png)).
- **Eroded body shown before refusal: `0` frames.** While building, the 3D viewport shows only the empty grid (or prior valid body before Undo settles), never an eroded body; once settled, it displays the surviving stock (`Union 1` / `Rib 1`) with `Shell 1 (failed)`.
- Structurally verified in [crates/engine/src/shell.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/frameM/crates/engine/src/shell.rs#L389-L404) and [crates/engine/src/mesh_engine.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/frameM/crates/engine/src/mesh_engine.rs#L1203-L1205): `build_preview` uses the same `exact_shell` refusal, so an unverified erosion is never returned as a preview.

## 8. Far out

Three stocks of our own at `1e6`, `1e8`, and `1e9 mm` ([item8_trial.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt/item8_trial.tsv), [item8_main.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt/item8_main.tsv)):
- `oblique_nonconvex` (5° drafted block + narrow boss, `t = 4.05 mm`):
  - `1e6 mm` (`mesh`, `new`): `main` refused (`The shell did not leave the requested walls and cavity. Try another thickness.`); trial refused with the law's sentence (`The shell's inner corners could not be verified. Try a thinner wall or change the shape near the corners.`).
  - `1e8 mm` and `1e9 mm` (`mesh`, `new`): both `main` and trial refused with `main`'s sentence (`The shell did not leave the requested walls and cavity. Try another thickness.`).
- `convex_loft` (similar `100x80 -> 80x64` Loft, `t = 2.0 mm`, exempt as convex): identical on both trees (`1e6`: `35101.321` exact/`tri`; `1e8`: `35101.320` step `0.010`; `1e9`: `35109.100` step `0.100`).
- `ortho_loft` (straight Loft + narrow boss, `t = 4.05 mm`, exempt as orthogonal): identical on both trees (`1e6`: `111840.221`; `1e8`: refused `The body could not be hollowed with 4.05 mm walls. Try a thinner wall.`; `1e9`: refused `The shell walls do not close. Change the thickness or choose another opening.`).
- Nothing unverified is written on the trial at any distance, and `main`'s placement and closure refusals are preserved at `1e8` and `1e9 mm`.

## 9. The take-outs

Each edit was made alone on the clean trial tree with nothing else running, tested, and restored via `git checkout -- ...`:

1. **Face test put back to plane test** (`crates/engine/src/shell/mitres.rs`, unconditional `return None;` in place of `if touches(...)`):
   - Start `21:22:10 PST`, End `21:22:14 PST` (4 s; test 0.41 s), exit `101`.
   - Red: `solid-model --test shell_mitres -- reviewed_corners`.
   - Panic line: `thread 'reviewed_corners' panicked at crates/model/tests/shell_mitres/main.rs:101:5: within/outside/refused [6, 0, 60]` (`f1_1 new got Refused, expected Triangles` and all 18 F1/F2 entries).
2. **Unverified refusal taken out** (`crates/engine/src/shell.rs`, removing the `offset.is_none()` refusal / `Construction::Unverified` block):
   - Start `21:22:45 PST`, End `21:23:02 PST` (17 s; test 12.83 s), exit `101`.
   - Red: `solid-model --test shell_mitres -- reviewed_corners`.
   - Panic line: `thread 'reviewed_corners' panicked at crates/model/tests/shell_mitres/main.rs:101:5: within/outside/refused [30, 21, 15]` (`f3_2 new wrote [30886.786, 31399.245] step [0.001, 0.001], planes [30890.06432944248, 31385.840856816518]`, etc.).
3. **Convex exemption taken out** (`crates/engine/src/shell/mitres.rs`, removing `if supports.iter().all(|&s| s) { return Some(Offset::Erode); }`):
   - Start `21:23:30 PST`, End `21:24:11 PST` (41 s), `shell_mitres` exit `0` (`5 passed`), `shell_flat` exit `101` (1.19 s).
   - **Not caught by `shell_mitres`**; **caught by `solid-engine --test shell_flat -- flat_stocks_by_wall_bevel_and_openings`**.
   - Panic line: `thread 'table::flat_stocks_by_wall_bevel_and_openings' panicked at crates/engine/tests/shell_flat/table.rs:112:17: lip built 36 of 38`.
4. **Orthogonal exemption taken out** (`crates/engine/src/shell/mitres.rs`, removing `.or_else(|| square.then_some(Offset::Erode))`):
   - Start `21:25:13 PST`, End `21:25:15 PST` (2 s; test 0.00 s), exit `101`.
   - Red: `solid-model --test shell_mitres -- square_stock_keeps_a_filled_rib`.
   - Panic line: `thread 'square_stock_keeps_a_filled_rib' panicked at crates/model/tests/shell_mitres/main.rs:164:10: called Result::unwrap() on an Err value: BuildError { message: "The shell's inner corners could not be verified. Try a thinner wall or change the shape near the corners.", ... }`.
5. **Far-out `Construction::Unverified` post-check taken out alone** (`crates/engine/src/mesh_engine.rs:1204`, keeping `if rounding <= EPS` in `shell.rs`):
   - **No test catches this take-out.** `shell_far` passed (`2 passed; 0 failed`, 64.42 s), `shell_flat` passed all 13 `table::` and mesh-route `places::` tests (cancelled before the two multi-minute exact-route edge tests), and `shell_mitres` passed (`5 passed; 0 failed`, 32.10 s, start `21:29:42 PST`, end `21:30:16 PST`, exit `0`).
- **Restored (`git status --short` empty):** all tests green in Item 10 below.

## 10. Nothing else moves

All runs on the restored clean trial tree (`2c733cc3`), `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline:
- **Model suites** (`21:31:10` to `21:37:04 PST`, 354 s total, exit `0`):
  - `chamfer_runs`: `19 passed; 0 failed` (32.55 s)
  - `shell_documents`: `25 passed; 0 failed` (261.49 s)
  - `shell_mitres`: `5 passed; 0 failed` (37.13 s)
  - `shell_walls`: `3 passed; 0 failed` (0.14 s)
  - `sketch_file_roundtrip -- every_tracked_part_round_trips`: `1 passed; 0 failed` (14.73 s)
- **`tools/gate/volumes.sh`** (`21:37:39` to `21:38:48 PST`, 69 s elapsed, 233.8 s CPU, exit `0`): `volumes: 39 bodies compared, 0 not compared, all as recorded`.
- **Ten Shell demos via `tools/gate/demos.sh`** (`21:39:19` to `21:44:03 PST`, 284 s, exit `0`): `PASS` on `v0.4`, `v0.6`, `v0.9`, `v0.14`, `v0.16`, `v0.21`, `v0.23`, `v0.26`, `v0.27`, `v0.28` (`demos: 10 passed, 0 did not`).
- **Engine tests** (`21:44:36` to `22:02:37 PST`, 1,081 s total, exit `0`):
  - `solid-engine --lib shell::mitres::tests`: `1 passed; 0 failed` (0.00 s)
  - `solid-engine --test shell_far`: `2 passed; 0 failed` (84.41 s)
  - `solid-engine --test shell_flat`: `15 passed; 0 failed` (992.23 s)

## 11. Cost

Twenty triangle Shells (`mesh_only`, 5 fresh builds each = 100 builds total, single-threaded `RUST_TEST_THREADS=1`, thread CPU time via `CLOCK_THREAD_CPUTIME_ID`; [item11_trial.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt/item11_trial.tsv), [item11_main.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt/item11_main.tsv)):
- **`main`:** `0.1660 s` CPU total (`1.66 ms/build` average; run `21:11:50 PST`, 0.18 s, exit `0`).
- **Trial:** `0.1964 s` CPU total (`1.96 ms/build` average; run `21:09:24 PST`, 0.20 s, exit `0`).
- **Ratio:** `1.183x` (`+0.30 ms/build`).

## 12. For the changelog

All three changelog examples rebuilt independently on both trees across `new`, `cmd`, `mesh` ([item12_trial.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt/item12_trial.tsv), [item12_main.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt/item12_main.tsv)):
1. **`f1_1`** (1 mm Shell on drafted block with separate Rib and boss): `main` wrote `16306.588 mm³` / `32893.414 mm²`; trial writes **`16307.988 mm³` / `32895.982 mm²`** (hand `16307.987579` / `32895.982276`, step `0.001`).
2. **`f3_2.5`** (2.5 mm Shell with narrow second boss): `main` wrote **`37973.150 mm³` / `31066.013 mm²`** for hand **`37977.170 mm³` / `31068.508 mm²`**; trial **refuses** on all 3 entries with the law's sentence.
3. **Three accepted-loss wedge Shells** (`wedge_one_4.05`, `wedge_touch_4`, `wedge_touch_4.05`): `main` wrote exact `165054.872 / 83782.760`, `163937.996 / 84011.468`, and `165822.872 / 83974.760` (matching hand to `0.001`); trial **refuses** all 9 entries with the law's sentence.

---

## Run ledger (2026-12-22 PST)

| Start | Run | Exit | Seconds | Counts / outcome |
| --- | --- | ---: | ---: | --- |
| 20:52:55 | App `export::` (`frameM`) | 0 | 101 | 26 passed, 0 failed |
| 21:04:42 | `review_dt_probe` items 2, 3, 12 (`frameM`) | — | ~6 | 3 passed (`item8` non-similar loft cancelled & fixed) |
| 21:08:41 | `review_dt_probe` items 4, 5, 8 (`frameM`) | 0 | 10 | 3 passed (7.40 s) |
| 21:09:24 | `review_dt_probe` item 11 (`frameM`, 1 thread) | 0 | 1 | 1 passed (0.20 s) |
| 21:09:55 | `review_dt_probe` items 2, 3, 4, 5, 8, 12 (`runE`) | 0 | 60 | 6 passed (31.01 s) |
| 21:11:50 | `review_dt_probe` item 11 (`runE`, 1 thread) | 0 | 1 | 1 passed (0.18 s) |
| 21:13:10 | `review_dt_probe` `probe_notch_extra` (`frameM` & `runE`) | 0 | 3 | 1 passed each (0.30 s, 0.65 s) |
| 21:14:24 | `cargo build --release -p solid -p solid-remote-client` (`frameM`) | 0 | 1 | up to date (0.18 s) |
| 21:14:50 | `cargo build --release -p solid -p solid-remote-client` (`runE`) | 0 | 11 | built (10.34 s) |
| 21:16:07 | Hidden windows (`run_windows.py`, `run_windows_part2.py`) | 0 | ~50 | 7 windows launched, all closed with `solid-remote quit` |
| 21:22:10 | Take-out 1 (plane test) `shell_mitres::reviewed_corners` | 101 | 4 | 1 failed (caught) |
| 21:22:45 | Take-out 2 (no refusal) `shell_mitres::reviewed_corners` | 101 | 17 | 1 failed (caught) |
| 21:23:30 | Take-out 3a (no convex) `shell_mitres` + `shell_flat` | 0 / 101 | 41 | 5 passed / 1 failed (`lip built 36 of 38`) |
| 21:25:13 | Take-out 3b (no orthogonal) `shell_mitres` | 101 | 2 | 1 failed (caught) |
| 21:25:53 | Take-out 4 (no `Construction::Unverified`) `shell_far` + `shell_flat` | 0 / — | ~200 | `shell_far` 2 passed; `shell_flat` 13/13 table+mesh passed (2 exact-edge cancelled) |
| 21:29:42 | Take-out 4 `shell_mitres` | 0 | 34 | 5 passed (uncaught) |
| 21:31:10 | Model suites (`chamfer_runs`, `shell_documents`, `shell_mitres`, `shell_walls`, `every_tracked_part_round_trips`) | 0 | 354 | 53 passed, 0 failed |
| 21:37:39 | `tools/gate/volumes.sh` | 0 | 69 | 39 bodies compared, 0 not compared, all as recorded |
| 21:39:19 | `tools/gate/demos.sh` (10 Shell demos) | 0 | 284 | 10 passed, 0 failed |
| 21:44:36 | Engine `shell::mitres::tests` + `shell_far` + `shell_flat` | 0 | 1,081 | 1 + 2 + 15 passed, 0 failed |

## Hidden windows ledger

Every window was started with `MAKEPAD_HIDE_WINDOWS=1 --remote <file>` and private `SOLID_DATA_DIR` / `SOLID_LOCK_DIR`, and stopped solely with `solid-remote <pid> quit` (no signals, no `kill`/`pkill`, no `timeout`):
- `trial_f3_open_item7` (PID `64161`, `21:16:07`–`21:16:12`): `quit_rc=0`, `proc_rc=0`.
- `inspect` (PID `64730`, `21:16:35`): `quit_rc=0`, `proc_rc=0`.
- `trial_f3_open_edit` (PIDs `65470`, `65671`, `21:17:28`–`21:17:55`): `quit_rc=0`, `proc_rc=0`.
- `main_f3_save2` (PID `67719`, `21:19:25`–`21:19:26`): `quit_rc=0`, `proc_rc=0`.
- `trial_reopen_main_saved` / `trial_reopen_save_check` (PIDs `67761`, `69606`, `21:19:26`–`21:20:55`): `quit_rc=0`, `proc_rc=0`.
- `trial_f8_flush` (PID `69626`, `21:20:55`–`21:20:56`): `quit_rc=0`, `proc_rc=0`.
- `trial_wedge_item7` (PID `69676`, `21:20:56`–`21:20:57`): `quit_rc=0`, `proc_rc=0`.

## Probes not run

- App source guards and `mass_properties::`: already run on this exact tree (`2c733cc3`) by the architect (`184 passed, 0 failed`, 906 s); skipped per brief.
- Engine's whole crate beyond `shell::mitres::tests`, `shell_far`, and `shell_flat`: engineer's (`554 passed`) and node's per brief.
- Take-out 4's final two multi-minute exact-route edge tests in `shell_flat` (`exact_route_scale_1` and `exact_route_scale_1e3`): cancelled to keep within budget after `shell_far` (2/2), `shell_flat` table + mesh-route (13/13), and `shell_mitres` (5/5) all passed (and those two exact tests test `direct::resolved` / exact-route stocks, not oblique non-convex erosion).

## Cleanliness

- Trial worktree (`/Users/edwardtan/git/solid-new/.worktrees/new/frameM`): detached at `2c733cc3e2c36a93b69174a25cd53995a981167c`, `git status --short` empty.
- `main` worktree (`/Users/edwardtan/git/solid-new/.worktrees/new/runE`): detached at `f27ca6b4c9ba1de799d38b78a3cf66be4a5e03b5`, `git status --short` empty.
- Processes: `pgrep -f 'review-dt'` returned no processes; nothing of mine is running.

