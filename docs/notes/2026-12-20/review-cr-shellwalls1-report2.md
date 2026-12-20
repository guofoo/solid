Clean

Review CR, second read of `shellwalls1` round 2 (`3155ae4f`) on trial `71761573` (parents: `main` `1f8cf908`, `shellwalls1` `3155ae4f`; worktrees `reviewR` at `71761573` and `reviewRm` at `1f8cf908`, both clean, nothing committed). Both findings from read 1 are repaired, no loss of work and no wrong part or number introduced by the branch (N-101), all three take-outs go red and restore green, and all five required runs on `reviewR` pass.

---

## The case that did not end

**Case:** `nested_draft s10_c2.5_t1_12_t2_5.8_open1_bot` — drafted rectangular extrusion `800 × 600 × 400 mm` (`c = 25 mm`, `draft = atan(25/400) ≈ 3.5763°`), outer Shell `t1 = 120 mm` with both Z ends open (tube), then inner Shell `t2 = 58 mm` (`< t1/2 = 60 mm`) with the bottom rim (`z = 0`) open.

**Outcome 1 — the trial ends and `main` does not; the trial's answer is right against the hand figure.**

- On `main` (`1f8cf908`), **none** of the three routes of `s10_c2.5_t1_12_t2_5.8_open1_bot` ended (`mesh_only` was stopped by the architect after 105 minutes / 6,300 s of CPU; `for_command` and `new` each hit `ulimit -t 900` (`SIGXCPU`, signal 24) without producing an answer). Its two-opening neighbour `s10_c2.5_t1_12_t2_5.8_open2_bot_top` (`mesh_only`) also hit `ulimit -t 900` (`SIGXCPU`) on `main`.
- On `trial` (`71761573`), all three routes of `s10_c2.5_t1_12_t2_5.8_open1_bot` finish in **1.16–1.28 s of CPU** and return `mesh_v = 103661401.553573072 mm³`, `mesh_a = 3842382.062799986 mm²` (shown `103661401.55`, `3842382.06`, step `0.01`), matching the independent hand figures `103661401.553568974 mm³` (`vrel = 3.952e-14`) and `3842382.062799955 mm²` (`arel = 8.216e-15`).
- Why: on `trial`, commit `81ad845e` recognises the drafted extrusion as flat so the outer tube is built directly by A2 with clean triangles (and `77159452` retries open inner erosions in reverse order); on `main`, the outer tube comes from `wall_layers` and the nested `wall_layers` erosion at scale 10 explodes in CPU time or fails (`40×–140×` slower even on the smaller scales that do finish).

| Case | Route | `main` (`1f8cf908`) | `trial` (`71761573`) |
| --- | --- | --- | --- |
| `s10_c2.5_t1_12_t2_5.8_open1_bot` | `mesh_only` | did not end; stopped by the architect after 105 minutes of CPU | OK in 1.275 s CPU; `103661401.553573072` vs hand `103661401.553568974` (`vrel=3.952e-14`, `arel=8.216e-15`) |
| `s10_c2.5_t1_12_t2_5.8_open1_bot` | `for_command` | did not end in 900 s CPU (`SIGXCPU`) | OK in 1.162 s CPU; `vrel=3.952e-14`, `arel=8.216e-15` |
| `s10_c2.5_t1_12_t2_5.8_open1_bot` | `new` | did not end in 900 s CPU (`SIGXCPU`) | OK in 1.221 s CPU; `vrel=3.952e-14`, `arel=8.216e-15` |
| `s0.1_c2.5_t1_12_t2_5.8_open1_bot` | `mesh_only` / `for_command` / `new` | OK in 44.591 / 42.401 / 44.299 s CPU; `103.661401554` (`vrel=1.397e-13`) | OK in 1.275 / 1.350 / 1.389 s CPU; `103.661401554` (`vrel=2.220e-16`, `arel=9.881e-15`) |
| `s1_c2.5_t1_12_t2_5.8_open1_bot` | `mesh_only` / `for_command` / `new` | OK in 127.306 / 120.639 / 113.929 s CPU; `103661.401554276` (`vrel=6.821e-12`) | OK in 2.346 / 2.282 / 2.246 s CPU; `103661.401553570` (`vrel=8.216e-15`, `arel=5.773e-15`) |
| `s10_c2.5_t1_12_t2_5_open1_bot` | `mesh_only` / `for_command` / `new` | ERR in 51.265 / 49.536 / 51.005 s CPU ("The shell walls do not close. Change the thickness or choose another opening.") | OK in 1.239 / 1.297 / 1.281 s CPU; `91071454.473522976` vs hand `91071454.473522291` (`vrel=7.550e-15`, `arel=1.221e-14`) |
| `s10_c2.5_t1_12_t2_6_open1_bot` | `mesh_only` / `for_command` / `new` | ERR in 115.285 / 108.599 / 101.904 s CPU ("The body could not be hollowed with 60 mm walls. Try a thinner wall.") | ERR in 0.799 / 0.789 / 0.771 s CPU (same true refusal: `t2 = t1/2 = 60 mm`, zero cavity) |
| `s10_c2.5_t1_12_t2_5.8_open2_bot_top` | `mesh_only` | did not end in 900 s CPU (`SIGXCPU`) | OK in 0.495 s CPU; `103165449.012933493` vs hand `103165449.012931377` (`vrel=2.043e-14`, `arel=1.577e-14`) |
| `s10_c2.5_t1_12_t2_5.8_open2_bot_top` | `for_command` / `new` | not run separately (same triangle path as `mesh_only` above) | OK in 0.493 / 0.514 s CPU (`vrel=2.043e-14`, `arel=1.577e-14`) |
| `s10_c1.2_t1_12_t2_5.8_open1_bot` | `mesh_only` / `for_command` / `new` | ERR in 0.028 / 0.023 / 0.022 s CPU ("The shell must leave a cavity and some material. Reduce its thickness.") | OK in 1.347 / 1.279 / 1.238 s CPU; `105975969.493489966` vs hand `105975969.493490934` (`vrel=9.104e-15`, `arel=2.487e-13`) |

Where `main`'s blow-up begins: at `scale = 0.1` (`t2 = 0.58 mm`) `main` already uses 42–45 s CPU per route; at `scale = 1` (`t2 = 5.8 mm`) it grows to 114–127 s CPU; at `scale = 10` (`t2 = 58 mm`, `c_ratio = 2.5`) both 1-opening and 2-opening runs exceed 900 s CPU (`open1_bot` exceeded 6,300 s CPU). On `trial`, every neighbour finishes in 0.49–2.35 s CPU.

---

## 1. Replays of the two findings (engine door and hidden windows)

### Engine door (all 3 routes: `mesh_only`, `for_command`, `new`)

| Case | Hand volume (mm³) | Hand area (mm²) | `main` (`1f8cf908`) | `trial` (`71761573`) |
| --- | ---: | ---: | --- | --- |
| 50° chevron `60×60×30`, wall 4, 1 open | `40041.956512864` | `21090.299441403` | OK (`40041.956512864`, `vrel=2.220e-16`) | OK (`40041.956512864`, `vrel=2.220e-16`, `arel=2.220e-16`, shown `40041.957`) |
| 50° chevron `60×60×30`, wall 4, 2 open | `30576.642130228` | `17218.215575177` | OK (`30576.642130228`, `vrel=2.220e-16`) | OK (`30576.642130228`, `vrel=2.220e-16`, `arel=0.000e0`, shown `30576.642`) |
| 50° chevron 10,000× (`600000×600000×300000`), wall 40000, 1 open | `40041956512863952` | `2109029944140.29` | OK (`40041956512863968`, `vrel=4.441e-16`) | OK (`40041956512863968`, `vrel=4.441e-16`, `arel=2.220e-16`, shown `40041956510000000`, step `10000000`) |
| 50° chevron 10,000×, wall 40000, 2 open | `30576642130227628` | `1721821557517.71` | OK (`30576642130227636`, `vrel=2.220e-16`) | OK (`30576642130227636`, `vrel=2.220e-16`, `arel=1.110e-16`, shown `30576642130000000`, step `10000000`) |
| Drafted `80×60×40`, `c=1.2`, wall 1, both ends open (`draft_3409`) | `10852.808485941` | `22248.257113030` | **WRONG** (`9832.236055456`, `-9.40%`, centre `(-4.014, 1.049, 19.096)`) | OK (`10852.808485941`, `vrel=2.665e-15`, `arel=4.441e-16`, centre `(0, 0, 19.882)`) |
| Mirrored 4-chamfer `80×60×40`, `c=1`, wall 1, bottom open | `17025.141029780` | `35133.541628895` | `17030.185123610` (`sv=17028.042`, `vrel=2.963e-4`) | OK (`17025.141029780`, `vrel=2.220e-16`, `arel=6.661e-16`, shown `17000`, step `1000`) |
| Full draft document class (`draft336_origin`, 278 valid recipes × 3 routes = 834 rows, includes all 37 previously refused) | per recipe | per recipe | 723 OK (3 wrong: `draft_3409`), 111 ERR (37 recipes × 3 routes) | **834/834 OK**, 0 ERR, 0 off hand (`max vrel = 1.910e-13`, `max arel = 1.110e-15`) |

### Hidden windows word for word (at rest, `pgrep_gone=True`, `exit=0`, quit via `solid-remote <pid> quit`)

1. **`docs/finding1_chev600m.solid.unchecked` (50° chevron at 10,000×, wall 40,000, 1 opening):**
   - `main` (`1f8cf908`) and `trial` (`71761573`) write **identical text word for word**:
     - `"about 600000 x 600000 x 300000 mm, about 40041956510000000 mm3"`
     - `"Mass about 40041956510 kg"`
     - `"about 2109030000000 mm2, centre (0, 623.992, 119269.961) (approximate)"`
     - `"approximate: the exact kernel could not verify this shape"`
   - (In read 1 on `1d1879a0`, the trial refused this part.)
2. **`docs/finding2_draft_wrong.solid.unchecked` (drafted `80×60×40`, `c=1.2`, wall 1, both Z ends open):**
   - `main` (`1f8cf908`):
     - `"about 80 x 60 x 40 mm, about 9832.236 mm3"`
     - `"Mass about 9.832 g"`
     - `"about 20256.774 mm2, centre (-4.014, 1.049, 19.096) (approximate)"`
     - `"approximate: this draft needs a circular sketch for an exact build"`
   - `trial` (`71761573`):
     - `"about 80 x 60 x 40 mm, about 10852.808 mm3"`
     - `"Mass about 10.853 g"`
     - `"about 22248.257 mm2, centre (0, 0, 19.882) (approximate)"`
     - `"approximate: this draft needs a circular sketch for an exact build"`

---

## 2. The three take-outs, each alone on `reviewR` (restored and verified green)

1. **`c9078725` out** (`git show c9078725 | git apply -R` — V5 extended-plane mitre measure removed):
   - `solid-model --test shell_documents`: **FAILED** (9 passed, 1 failed); `solid-engine --test shell_flat`: 6 passed, 0 failed.
   - Panic line:
     - `thread 'chevrons::sharp_mitres_are_material' panicked at crates/model/tests/shell_documents/chevrons.rs:101:45: chevron [50] scale=1 t=4 openings=1 The shell did not leave the requested walls and cavity. Try another thickness.`
   - Restored with `git checkout -- crates/engine/src/shell/verify.rs` (`git status --short` empty).

2. **`81ad845e` out** (`git show 81ad845e | git apply -R`, keeping `77159452`'s `let nested = direct::supported(solid) && ...` — document wrapper planar recognition removed):
   - `solid-model --test shell_documents`: **FAILED** (5 passed, 5 failed); `solid-engine --test shell_flat`: 6 passed, 0 failed.
   - Panic lines:
     - `thread 'drafted_document_has_a_centred_cavity' panicked at crates/model/tests/shell_documents/../../../engine/tests/shell_flat/table.rs:30:9: draft 3409 raw volume 9832.236055455649 expected 10852.808485941263`
     - `thread 'mirrored_chamfers_keep_their_insets' panicked at crates/model/tests/shell_documents/../../../engine/tests/shell_flat/table.rs:30:9: mirror raw volume 17028.041866003077 expected 17025.141029780265`
     - `thread 'table::flat_plane_controls_including_vanishing_partners' panicked at crates/model/tests/shell_documents/../../../engine/tests/shell_flat/table.rs:136:30: called Result::unwrap() on an Err value: BuildError { message: "The shell did not leave the requested walls and cavity. Try another thickness.", ... }`
     - `thread 'table::flat_stocks_by_wall_bevel_and_openings' panicked at crates/model/tests/shell_documents/../../../engine/tests/shell_flat/table.rs:101:39: cell 3366 draft scale=1 wall=0.5 c=0.275 open=1 The shell did not leave the requested walls and cavity. Try another thickness.`
     - `thread 'shell_of_a_drafted_tube' panicked at crates/model/tests/shell_documents/main.rs:194:14: called Result::unwrap() on an Err value: BuildError { message: "The shell walls do not close. Change the thickness or choose another opening.", ... }`
   - Restored with `git checkout -- crates/engine/src/shell.rs crates/engine/src/shell/direct/mod.rs crates/engine/src/shell/verify.rs` (`git status --short` empty).

3. **`77159452` out** (`git show 77159452 | git apply -R` — reverse-order retry on nested flat Shell removed):
   - `solid-model --test shell_documents`: **FAILED** (9 passed, 1 failed); `solid-engine --test shell_flat`: 6 passed, 0 failed.
   - Panic line:
     - `thread 'shell_of_a_drafted_tube' panicked at crates/model/tests/shell_documents/main.rs:194:14: called Result::unwrap() on an Err value: BuildError { message: "The shell did not leave the requested walls and cavity. Try another thickness.", ... }`
   - Restored with `git checkout -- crates/engine/src/shell.rs` (`git status --short` empty).

After restoring all three, `solid-model --test shell_documents --test shell_walls` passed 13/13 and `solid-engine` passed 497/497 (see Runs below).

---

## 3. One step to the side: (a) to (d)

### (a) V5's extended-plane measure (`c9078725`)

- **All 17 lip controls at origin** (16 flat bevel lips `2126–2179` + rounded lip `6630`, 51 route rows): **51/51 refused on `trial`** (`"The shell did not leave the requested walls and cavity. Try another thickness."`), whereas `main` returned the solid wrong body `133.867` on `lip_2170` (3 routes).
- **All 17 lip controls moved `(1000, -700, 300)` and turned `[30°, 30°, 0°]` *inside* `Solid::Shell`** (`3a_lip17_inside`, 51 route rows): **51/51 refused on `trial`** (42 with the V5 sentence, 6 `lip_2170/2171` with `"could not be hollowed with 1 mm walls"`, 3 `lipR_6630` with `"walls do not close"`). On `main`, **five** of them (`lip_2155` `169.50`, `lip_2167` `188.10`, `lip_2168` `133.94`, `lip_2169` `121.94`, `lip_2173` `185.00` — 15 route rows) slipped through as wrong bodies! Zero wrong bodies passed on `trial`.
- **17 adversarial non-convex stocks forced onto older constructions** (`adv_v5`, 51 route rows: L at 1× and 0.1×, U, slotted block, 6-tooth comb with top chamfers and bottom lip chamfers, curved `lipR_6630` with cylindrical through-hole, rotated L with top chamfers): **29/51 OK matching `main` to the last digit, 22/51 refused matching `main`'s refusals, 0 regressions, 0 wrong solid/partly-solid bodies passed**.
- **Cells refused on round 1 (`1d1879a0`) and built on round 2 (`3155ae4f`)**: audited `notes/shellwalls1-round2-evidence/r9_flat.tsv.gz` — **0** transitions from refused to built (`Transitions: {}`, `refused -> built: 0`, `built -> refused: 0`). In `r9_chev.tsv`, the only 30 route rows that moved from refused (round 1) to built (round 2) are the 10 sharp-mitre chevron recipes (3 routes each) that were right on `main`, and all 30 match hand figures.

### (b) The retry (`77159452`) — Shell over a flat Shell, by documents

- **`nested_draft`** (drafted tube at scales `0.1, 1, 10`, `c_ratio ∈ {1.2, 2.5}`, `t1_base ∈ {6, 12}`, `t2_base ∈ {0.5, 1, 2, 5, 5.8, 6, 6.5}`, 1 opening and 2 openings in both pick orders `bot_top` / `top_bot`, 267 route rows):
  - **249/249 valid rows (`t2 < t1/2`) OK on `trial`**, **0 off hand** (`max vrel = 2.027e-11`, `max arel = 1.394e-12`), both opening pick orders identical.
  - **18/18 over-limit rows (`t2 >= t1/2`: `t2 = 6, 6.5`) refused** with the true sentence `"The body could not be hollowed with 6 [or 6.5] mm walls. Try a thinner wall."`.
  - Contrast with `main`: dozens of false refusals, 2 hung cases (`>900 s` CPU), and **18 wrong bodies with no word** (e.g. `s10_c1.2_t1_6_t2_0.5_open1_bot` and `t2_2_open2_bot_top` returning solid tube `60312530.92` vs hand `10668488.69` / `40208353.94`; `s1_c1.2_t1_12_t2_5_open2_*` returning `109094.69` vs hand `90912.24`, `+20%`) — **all repaired on `trial`**.
- **`nested_box`** (`80×60×40` box tube `t1 = 12`, `t2 ∈ {0.5, 2, 5, 5.9, 6, 6.5}`, 1 opening and 2 openings in both pick orders, 54 route rows): **36/36 valid rows OK** (`max vrel = 2.776e-15`, `max arel = 9.104e-15`, both pick orders identical); **18/18 over-limit rows (`t2 = 6, 6.5`) refused** with the true sentence.
- **`nested_cup`** (`80×60×40` cup `t1 = 10` top open, then `t2 = 2` outer bottom open vs inner floor open): outer bottom builds exact `50112.000000000 mm³` (hand `132000 - (76×58×36 - 64×50×24) = 50112`); inner floor refuses cleanly on both `main` and `trial` ("Only the outermost face can be opened...").
- **Zero cases** closed wrong on the first order and skipped a needed retry; **zero** `main` true refusals turned into wrong bodies.

### (c) The wrappers' misses (Chamfer 26/72, Rib 24/72)

Audited `r9_wrap.tsv`, `r9_rib.tsv`, and independently replayed `chamfer_box_t1_n2`, `chamfer_draft_t0.5_n1`, and `rib_draft_t0.5_n1` on `main` and `trial`:

- **Chamfer (72 readings):** 46 right, **26 not right**, **0 refusals**, **26 return a body with no word**, **0 moved** between `main` and `trial`:
  - **2 outside written step** (`wrap:chamfer:box:1:2` and `wrap:chamfer:straight:1:2`, exact route 0): `11020.000` vs hand `11023.431` (`-0.031%`, step `0.001`) — `main`'s exact-kernel bevel drop (`shelldrop1`).
  - **24 within written step, tiny raw miss** (`wrap:chamfer:draft:*`, all 3 routes): e.g. `7625.074` vs hand `7625.064` (`1.3e-6–1.8e-6` relative), written `7600` at step `100` — `main`'s triangle chamfer on a leaning drafted edge (`chamfersize1`). Independent replay `chamfer_draft_t0.5_n1` returned identical `7620.976259628` on `main` and `trial`.
  - *(Bonus observation from our independent `chamfer_box_t1_n2` with `±Y` open and chamfer on `+X/+Y` lip: `main` refused it, while `trial`'s A2 built `14178.000000000 mm³`, matching hand `191980 - (78×60×38 - 38) = 14178` exactly.)*
- **Rib (72 readings):** 48 right, **24 not right**, **0 refusals**, **24 return a body with no word (all 24 outside written step)**, **0 moved** between `main` and `trial`:
  - All 24 are `wrap:rib:draft:*` (all 3 routes): e.g. `8006.971` vs hand `8007.189` (`-0.218 mm³`, `-2.7e-5`, step `0.001`), identical to 12 digits on `main` and `trial` (the rib's end meets the leaning drafted wall rather than a vertical wall).
- Every single one of the 26 Chamfer and 24 Rib misses is `main`'s own; the branch moved **0** of them.

### (d) Away from the origin `(1000, -700, 300)` and turned `[30°, 30°, 0°]` (N-602)

Tested both document placement paths across 19 Item-1 cases (50° chevron at `1×` and `10,000×` for 1 & 2 openings, `draft_3409`, 13 additional drafted Shells across scales `0.1/1/10`, and `mirror_chamfer4`) × 3 routes = 57 rows each:

- **`3d_before`** (`doc.set_position`/`set_rotation` on stock before `shell_faces`, so `Shell` inherits placement): **57/57 OK on `trial`**, 0 errors, `max vrel <= 1.3e-14`, `max arel <= 6.7e-16`.
- **`3d_inside`** (`doc.set_position`/`set_rotation` on stock after `shell_faces` with transformed face picks, placing `Solid::Placed` *inside* `Solid::Shell` so Shell operates on the moved & turned body): **57/57 OK on `trial`**, 0 errors, `max vrel <= 1.3e-14`, `max arel <= 6.7e-16`, with centres properly moved and rotated (e.g. `draft_3409` centre `(1008.609, -709.941, 314.911)`). On `main`, `draft_3409` still returned wrong `9832.236` and 5 of the `s0.1` drafted recipes were still refused.

---

## 4. The 365 and the three (`shellnotch1`)

Audited all 365 off-hand rows in `r9_chev.tsv` (**100% identical between `main` and `trial`**) and replayed 12 spread over all notch angles plus the 3 non-wall-limit refusals with independent hand arithmetic:

- **254 of the 365 rows (`[130]`, `[140]`, `[150]`, `[160]` = 50 each; `[170]` = 54):**
  - **The triangle body is NOT wrong on `mesh_only`/`for_command`!** Our independent probe showed `mesh.volume == hand_v` to `<= 3.55e-15` (and `mesh.area == hand_a` to `<= 2.22e-16`) on every checked angle `[130]..[170]`:
    - `130° t=0.5`: `mesh_v = 5317.850125891`, `hand_v = 5317.850125891` (`vrel = 0.0`), while `shown_volume(0.)` reports `sv_v = 7011.742` (`sh_v = 10000`, `v_step = 10000`).
    - `140° t=2`: `mesh_v = 20192.352480879`, `hand_v = 20192.352480879` (`vrel = 5.55e-16`), `sv_v = 21529.220` (`sh_v = 20000`, `v_step = 10000`).
    - `150° t=0.5`: `mesh_v = 5307.543264554`, `hand_v = 5307.543264554` (`vrel = 3.55e-15`), `sv_v = 5269.206` (`sh_v = 10000`, `v_step = 10000`).
    - `160° t=0.5`: `mesh_v = 5306.244455167`, `hand_v = 5306.244455167` (`vrel = 0.0`), `sv_v = 5295.107` (`sh_v = 10000`, `v_step = 10000`).
    - `170° t=0.5`: `mesh_v = 5307.253648885`, `hand_v = 5307.253648885` (`vrel = 8.88e-16`), `sv_v = 5305.878` (`sh_v = 10000`, `v_step = 10000`); on `new` (exact), `mesh_v = 5307.289388523` (`+0.036 mm³`, `vrel = 6.734e-6`, same on `main` and `trial`).
  - Cause: `shown_volume(0.)` misclassifies the shallow obtuse notch as a faceted arc (`flatdoubt1`/`coarsestep1`), shifting `sv_v` and forcing `v_step = 10000`.
- **63 of the 365 rows (`[20]` across `t = 0.5, 2, 4, lim`):** **Genuinely wrong inside shape** (hand figure verified independently: `a = 22·tan(10°) = 3.879193576`, `h = 22`, mitre ratio `1/sin(10°) = 5.75877`, which hits the 2D offset mitre cap and truncates the inner sharp tip). Identical on `main` and `trial`:
  - `20° t=0.5 n=1`: built `5812.404531303` vs hand `5841.853515162` (`-29.449 mm³`, `-0.504%`, `arel = 5.011e-3`).
  - `20° t=2.0 n=1`: built `22088.856973895` vs hand `22536.082220308` (`-447.225 mm³`, `-1.984%`, `arel = 1.937e-2`).
  - `20° t=4.0 n=1`: built `41194.350877616` vs hand `42855.473221437` (`-1661.122 mm³`, `-3.876%`, `arel = 3.686e-2`).
- **48 of the 365 rows (`[30]`, `[40]`, `[50]`, `[40, 110]` at `wall = 0 = 0.999 × limit`, 12 rows each):** **Genuinely wrong inside shape** right at the closing shoulder thickness, identical on `main` and `trial`:
  - `30° lim n=1`: built `96204.631` vs hand `99378.054` (`-3.193%`).
  - `40° lim n=1`: built `92600.089` vs hand `95438.280` (`-2.974%`).
  - `50° lim n=1`: built `88776.072` vs hand `91030.089` (`-2.476%`).
  - `[40, 110] lim n=1`: built `165275.092` vs hand `168708.812` (`-2.035%`).
- **The 3 non-wall-limit refusals (`[20]`, `scale = 10000`, `t = 20000 mm`, `n = 1`, all 3 routes):**
  - Refused on **both** `main` and `trial`. Geometrically a valid cavity fits (hand volume `22536082220308496 mm³`; the same geometry at `scale = 1, t = 2` builds `22088.857`).
  - `main` says `"The shell must leave a cavity and some material. Reduce its thickness."` — untrue geometrically.
  - `trial` says `"The shell did not leave the requested walls and cavity. Try another thickness."` — factually truer about what the build produced, though still a scale-10,000 failure on a valid wall (`main`'s own, queued under `shellnotch1`).

---

## 5. What is kept

- **30 documents with a later feature on a triangle Shell (`later30/d01..d30` saved by `main`):**
  - **30/30 save byte-for-byte identically** (`byte_eq = true`).
  - **90/90 root builds OK** across all 3 routes, **0** `"is gone"`, identical shown volume on 29/30 (`d23_cut` is exact `429.200500000` on both `main` and `trial` with a `.0005` ULP tie-break `429.201` vs `429.2`; `d05_fillet` is `448.162` vs `448.164`, both shown `450` at step `10`).
- **15 exact Shells in `probe_p2` (`more_exact`):** 15/15 identical between `main` (`1f8cf908`) and `trial` (`71761573`).
- **109 tracked Shells (327 route rows):** **109/109 final (`new`) answers 100% identical** between `main` (`1f8cf908`) and `trial` (`71761573`). Across all 327 rows, 322/327 are byte-identical in every field; the 5 differences are `mesh_only`/`for_command` on 3 box-based parts (`tour.solid`, `tray-v1.solid`, `tray.solid`) where A2 produces 64 triangles instead of 40 with identical raw volume, raw area, shown volume, shown area, and steps.
- **1,482 route rows (`probe_p1`):** **0 regressions**. The only 3 `main OK -> trial ERR` rows are the decided cell-2170 lip bevel (`lip_bevel_8x6x4_c07_t1`, where `main` returned solid `133.867`). Every change from round 1 (`1d1879a0`) to round 2 (`3155ae4f`) was a repair: Finding 1's 2 chevron rows (`ERR -> OK`), 57 drafted-document rows (`ERR -> OK`), and 177 drafted-document rows now built via direct A2 (including repairing Finding 2).

---

## 6. The changelog against the build (`CHANGELOG.md`, `Shell on flat faces`)

- **"This also works after a move or a mirror."** — Matches the build: verified on all 57 `3d_before` and 57 `3d_inside` moved/turned readings (`vrel <= 1.3e-14`) and on `mirror_chamfer4` (`17025.141029780` vs hand `17025.141029780`).
- **"If a selected opening cannot reach the cavity, Shell tries the older cut. It checks the result. If it detects missing material or a missing cavity it tells you 'The shell did not leave the requested walls and cavity. Try another thickness.'"** — Matches the build: verified on `covered_L_7984_7736` (falls back to older cut), `L_thin_arm_plus_bottom_t2` (builds exact `6832.000000000 mm³`), and `lip_2170` (refused with that exact sentence).
- **Still open — covered opening (`7984 mm³` and `7736 mm²`, `shellcover1`):** Matches the build on all 3 routes (`mesh_v = 7984.000000000`, `mesh_a = 7736.000000000`, `sh_v = 7984`, `sh_a = 7736`, step `0.001`, identical on `main` and `trial`).
- **Still open — notches (`20°` notch `22 mm` deep, `60×60×30`, top open, `0.5 mm` walls: `5812.405 mm³` vs `5841.854 mm³`):** Matches the build to all 6 digits (`5812.404531` -> `5812.405`, hand `5841.853515` -> `5841.854`). *(Note, not a finding: the bullet does not separately mention the 3 scale-10,000 `t = 20000 mm` refusals on that same 20° notch, or that shallow `130°–170°` notches have exact triangle meshes shifted only by `shown_volume`.)*

---

## `main` has it too (apart)

- **Nested drafted tube hang/blow-up:** `s10_c2.5_t1_12_t2_5.8_open1_bot` (all 3 routes) and `open2_bot_top` (`mesh_only`) do not finish in 900 s CPU on `main` (and `open1_bot` `mesh_only` did not finish in 105 min CPU); smaller scales take 42–127 s CPU on `main` and 18 `nested_draft` rows return wrong bodies with no word on `main`. All repaired on `trial`.
- **Lip bevels moved/turned (`3a_lip17_inside`):** `main` passes 5 wrong bodies (`lip_2155/2167/2168/2169/2173`); `trial` refuses all 17/17.
- **Wrapper misses (Item 3c):** 26/72 Chamfer (2 exact `shelldrop1`, 24 drafted `chamfersize1`) and 24/72 Rib (`wrap:rib:draft:*`, `-0.218 mm³`) — identical on `main` and `trial`.
- **Notches (`shellnotch1`) & shallow-angle `shown_volume` (`flatdoubt1`/`coarsestep1`):** all 365 off-hand chevron rows and 3 scale-10,000 20° refusals — identical on `main` and `trial`.
- **Covered opening (`shellcover1`):** `7984 mm³` / `7736 mm²` — identical on `main` and `trial`.
- **`side_prism` `gon32/33/40` at `t = 0.05` (`probe_p1`):** identical on `main` and `trial`.

---

## Runs on `reviewR` (release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time)

| Run | Start (`date`) | End (`date`) | Exit | Passed | Failed | Ignored | Wall s |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| `cargo test --release --offline -p solid-engine` (49 result lines) | Sun Dec 20 08:52:27 PST 2026 | Sun Dec 20 08:58:56 PST 2026 | 0 | 497 | 0 | 0 | 389 |
| `cargo test --release --offline -p solid-model --test shell_documents --test shell_walls` (2 result lines) | Sun Dec 20 08:59:37 PST 2026 | Sun Dec 20 08:59:51 PST 2026 | 0 | 13 | 0 | 0 | 14 |
| `tools/gate/volumes.sh` (39 bodies compared, 0 not compared, 251.4 s CPU) | Sun Dec 20 09:00:31 PST 2026 | Sun Dec 20 09:01:46 PST 2026 | 0 | 39 | 0 | 0 | 75 |
| Seven guards (`cargo test --release --offline -p solid -- tests::seam:: ... tests::demo_lines::`, 4 result lines) | Sun Dec 20 09:02:22 PST 2026 | Sun Dec 20 09:03:40 PST 2026 | 0 | 49 | 0 | 0 | 78 |
| Nine Shell demos (`tools/gate/demos.sh demos/v0.4.sh ... v0.28.sh`) | Sun Dec 20 09:04:10 PST 2026 | Sun Dec 20 09:08:47 PST 2026 | 0 | 9 | 0 | 0 | 277 |

---

## Times (`date`) and worktree state

- Rebuilds of `reviewR` (`71761573`) and `reviewRm` (`1f8cf908`): `Sun Dec 20 04:55:40` – `04:56:57 PST 2026`.
- First `probe_r2` on `main` (stopped at 07:28 after 105 min CPU on `s10_c2.5_t1_12_t2_5.8_open1_bot`): `05:00` – `07:28 PST 2026`.
- Go-on resumed: `Sun Dec 20 07:30:47 PST 2026`; `hang_focus` on `trial` finished `07:35:13`; full `probe_r2` on `trial` finished `07:38:21`; `main` neighbours & remaining groups finished `08:06:01`; `probe_r2_extra` (`trial` + `main`) finished `08:14:14`; hidden windows finished `08:16`; `probe_p2` (`trial` + `main`) & `probe_p1` (`trial`) finished `08:23:53`; three take-outs finished `08:29:55`; `main` `for_command` and `new` 900 s CPU checks finished `08:51:27`; five required runs on `reviewR` `08:52:27` – `09:08:47 PST 2026`; report written `Sun Dec 20 09:09:35 PST 2026`.
- Worktrees verified clean: `reviewR` at `71761573` (`git status --short` empty), `reviewRm` at `1f8cf908` (`git status --short` empty), no `solid` processes running (`pgrep` empty).

---

## Probes not run

- `s10_c2.5_t1_12_t2_5.8_open2_bot_top` on `main` for `for_command` and `new` separately (after `mesh_only` hit `SIGXCPU` at 900 s CPU; drafted tubes take the same triangle path on all three routes, as confirmed on `open1_bot` where all three routes hit `>900 s` CPU).
- `solid-model` whole crate and `solid` whole crate (explicitly excluded by the second-read message as run on the batch).
- The non-Shell demos outside the nine listed (`v0.4, v0.6, v0.9, v0.14, v0.16, v0.21, v0.23, v0.26, v0.28`).
- `probe_p1.rs` was not re-run on `reviewRm` (`1f8cf908`) separately; `probe_p1_trial2.tsv` (`71761573`) was compared against `probe_p1_main.tsv` (`eed3b512`) and `probe_p1_trial.tsv` (`f20a2edb`), while `probe_p2.rs`, `probe_r2.rs`, `probe_r2_extra.rs`, and all hidden windows were run on both `reviewRm` (`1f8cf908`) and `reviewR` (`71761573`).
- Hidden-window replay of `covered_L_7984_7736` (verified at the engine door on all three routes; hidden-window replays were run on `finding1_chev600m` and `finding2_draft_wrong` on both builds as asked).
