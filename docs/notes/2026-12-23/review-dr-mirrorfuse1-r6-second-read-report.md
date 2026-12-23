# Review DR, second read: `mirrorfuse1` round 6 (`93ae37ab`; trial `97f54a3d` against `main` `2c9415f2`). The reviewer's report (the round's agy reviewer in its own conversation, 2026-12-22 23:05 to 2026-12-23 00:26)

Saved by the architect from the reviewer's folder as written (`report2.md`). Its tables, probes and logs are in `review-dr-mirrorfuse1-r6-second-read-evidence/` (its folder `r2/`; pictures, files over 300 KB and the window data and lock folders left out and named in `left-out.txt`; a part is kept under `.solid.unchecked`). The brief it answers is `docs/notes/2026-12-22/review-dr-mirrorfuse1-r6-second-read-brief.md`. The architect's reading is decision N-726.

---

Not clean

Review DR (second read) of `mirrorfuse1` round 6: trial `97f54a3d` (worktree `reviewQ`) against `main` `2c9415f2` (worktree `reviewQm`). Started Tue Dec 22 23:05:46 PST 2026, completed Wed Dec 23 00:25 PST 2026. All round 6 tables, probes, and logs are under `r2/`.

## Findings

All three findings from Read 1 are repaired on `97f54a3d`, and our 10,560-cell table (Item 2) has 0 lost from `main` and 0 silently elsewhere on separate faces. However, Item 4 (one step to the side of the new accounting in `crates/engine/src/names/frames/extent/siblings.rs` and `crates/engine/src/names/frames.rs`) found **three new findings**: two silent moves where `main` fails `"is gone"`, and one group of three losses where `main` builds exact at hand and the trial fails `"is gone"`.

### Finding 1: Joined flat face extent is not clipped to the picked copy's `seed_range` — silent move where `main` fails `"is gone"` (`S_A_joined_f`)

- **Smallest document** (`r2/dr2_item4b.rs`, `S_A_joined_f`): 10 × 10 × 10 square boss on XY tilted `atan(2/8) = 14.036243°` around Y (`Extrude 1`). `Linear Pattern 1` along Y (`count = 2`, `spacing = 15`). `Circular Pattern 1` about Z (`center = [30, 30, 0]`, `angle = 90°`, `count = 2`). Centred Ø2 × 2 Hole on the top cap of Copy 2 of `Linear Pattern 1` (`local u = 0, v = 15` → world `(2.182821, 15.000000, 8.731283)`, ΔV = −6.283185 mm³). Edit: `Linear Pattern 1` `spacing = 15 → 10` (joining Copy 1 and Copy 2 top caps along Y) and `Circular Pattern 1` `center = [30, 30, 0] → [6.25, 14.25, 0]` (rotating Copy 2 so it crosses Copy 2's `+u` edge only, without touching Copy 1 at `y ∈ [-5, 5]`).
- **Hand figure:** carried with Copy 2 (`local u = 0, v = 10, w = 9`): `(9 sin α, 10, 9 cos α) = (2.182821, 10.000000, 8.731283)`, ΔV = −2π = −6.283185 mm³ (or fail in `main`'s words because a copy took part of Copy 2's top cap).
- **`main` (`2c9415f2`):** fails `"Hole 1: the end of Extrude 1, copy 2 of Linear Pattern 1 is gone. The saved pick needs a replacement."`
- **Trial (`97f54a3d`):** builds exact (`exact=true`, ΔV = −6.283185 mm³) at **`(2.044786, 10.000000, 8.765791)`** — **silently moved 0.142 mm (`Δu = −0.142283 mm`)** with no word.
- **Cause:** `crates/engine/src/names/frames/extent/siblings.rs:348-358` folds the built face span `f` over all boundary trims of the joined face `i` without clipping to the picked copy's `seed_range`. Because Copy 1 (joined to Copy 2 along Y) still reaches `u = +5`, `f[1] = +5 == seed_range[1]` (`beyond = false`), so `sibling_obstructs` returns `false`; `seed_centre` then clips to Copy 2's cell and silently recentres the Hole on the trimmed copy.

### Finding 2: `End::Stock` uses raw `ItemId` order (`f.item < last_repeat`) — a repeat inserted before a partial Cut via `wrap_body` silently moves a Radial Hole 2.500 mm where `main` fails `"is gone"` (`4D_wrap_body_cut_id`)

- **Smallest document** (`r2/dr2_item4.rs`, `4D_wrap_body_cut_id`): Ø10 × 10 cylinder (`Extrude 1`, id 2). `Mirror 1` across XY at `z = 10`, `keep = false`, `whole_body = true` (id 3; copy at `z ∈ [10, 20]`). Partial later Cut (`Cut 1`, id 6) removing `x ∈ [-6, 3.2], y ∈ [-6, 6], z ∈ [17.5, 22.5]` (leaving `x ∈ [3.2, 5]` reaching `z = 20`). Insert `Linear Pattern 1` (`axis = X`, `spacing = 15`, `count = 2`, id 7 > 6) around `Mirror 1` via `wrap_body`. Radial Hole (`Ø2 × 3`, `upper = false`, `from_end = 5`) on the mirrored copy at `[-5, 0, 15]` → built at `(-3.487543, 0.000000, 15.000000)` on both trees. Edit: `Mirror 1` `keep = true` (joins `z = 0..10` and `z = 10..20`) and `Linear Pattern 1` `spacing = 6` (copy at `x = 6` covers `x ≥ 3.0`, closing the `z ∈ [17.5, 20]` ring together with `Cut 1`).
- **Hand figure:** `(-3.487543, 0.000000, 15.000000)` (or fail in `main`'s words because the copy closed the ring).
- **`main` (`2c9415f2`):** fails `"Hole 1: the side of Extrude 1, the copy of Mirror 1 along Circle 1 is gone. Press Replace Reference, then click the new cylindrical face."`
- **Trial (`97f54a3d`):** builds exact (`exact=true`, ΔV = −9.345839 mm³) at **`(-3.487543, 0.000000, 12.500000)`** — **silently moved 2.500 mm** with no word.
- **Cause:** `siblings.rs:341` classifies any trim from an item with `f.item < last_repeat` as `End::Stock`. Because `wrap_body` assigns `Linear Pattern 1` an `ItemId` (7) larger than the later `Cut 1` (6), `Cut 1` is misclassified as a pre-repeat stock feature (`End::Stock`), bypassing `tool_takes_beyond`. (Separately, even without `wrap_body`, `End::Stock` never checks whether a pre-repeat stock feature covers the whole end; on `4D_partial_stock_orig` a partial pre-repeat stock step at `z ∈ [0, 2.5], x ≤ 3.2` jumps 2.500 mm from `z = 5` to `z = 7.5` on both `main` and the trial — listed apart below as shared with `main`.)

### Finding 3: Three classes of accounted ends lost from `main` — `main` builds exact at hand, trial fails `"is gone"` (`4A`, `4B`, `4F`)

In all three cases a later feature (or pair of later features) completely removes the seed beyond an end, so the crossing copy changes nothing of the measure and `main` builds exact at the hand place, while the trial fails `"is gone"`:

1. **Two later Cuts together covering one end (`4A_cyl_lin`, `4A_cyl_mir`, `4A_sq_tilted`):**
   - Smallest document (`4A_cyl_lin`): Ø10 × 10 cylinder, `Linear Pattern 1` along X (`spacing = 15 → 6`, `count = 2`), two later Cuts at `z ∈ [-1, 2]` (`Cut 1` `y ∈ [-6.5, 0.5]`, `Cut 2` `y ∈ [-0.5, 6.5]`, together removing the whole lower section `z ∈ [0, 2]`), Radial Hole (`from_end = 5`, `upper = false`).
   - Hand figure: `(-3.487543, 0.000000, 7.000000)`, ΔV = −9.345839 mm³ (also `4A_cyl_mir` with Mirror `x = 7.5 → 3.0`, and `4A_sq_tilted` tilted 10 × 10 × 10 square cap with two Cuts covering `u ∈ [2, 6]` at hand `(0.727607, 0.000000, 9.095086)`, `local u = −1.5`).
   - **`main` (`2c9415f2`):** exact at hand on all three (`(-3.487543, 0, 7.000000)` and `(0.727607, 0, 9.095086)`).
   - **Trial (`97f54a3d`):** fails `"Hole 1: the side of Extrude 1 along Circle 1 is gone. Press Replace Reference, then click the new cylindrical face."` (and `"the end of Extrude 1 is gone"` for `4A_sq_tilted`).
   - Cause: `siblings.rs:344` requires a single later feature (`one`).
2. **One non-convex (L-shaped) later Cut covering the whole end (`4B_cyl_Lfull_lin`, `4B_cyl_Lfull_mir`, `4B_sq_tilted_Lfull`):**
   - Smallest document (`4B_cyl_Lfull_lin`): Ø10 × 10 cylinder, `Linear Pattern 1` along X (`spacing = 15 → 6`, `count = 2`), one L-shaped later Cut at `z ∈ [-1, 2]` (`[-6, 6]² ∪ [6, 10] × [-6, 0]`, covering the whole cylinder section), Radial Hole (`from_end = 5`, `upper = false`).
   - Hand figure: `(-3.487543, 0.000000, 7.000000)` (and `4B_cyl_Lfull_mir` at `(-3.487543, 0, 7.000000)`; `4B_sq_tilted_Lfull` at `(0.727607, 0, 9.095086)`).
   - **`main` (`2c9415f2`):** exact at hand on all three.
   - **Trial (`97f54a3d`):** fails `"is gone"` on all three.
   - Cause: `tool_takes_beyond` (`siblings.rs:416`) rejects non-convex outlines (`convex(...)`).
3. **A later Pattern or Mirror of a full-section Cut (`4F_cyl_patcut`, `4F_cyl_mircut`):**
   - Smallest document (`4F_cyl_patcut`, `4F_cyl_mircut`): Ø10 × 10 cylinder, `Linear Pattern 1` along X (`spacing = 15 → 6`, `count = 2`), a 12 × 12 full-section later Cut at `z ∈ [-1, 2]` patterned by `Linear Pattern 2` (or at `z ∈ [8, 11]` mirrored across `z = 5` by `Mirror 1` to cut `z ∈ [-1, 2]`), Radial Hole (`from_end = 3`, `upper = false`).
   - Hand figure: `(-3.487543, 0.000000, 5.000000)`, ΔV = −9.345839 mm³.
   - **`main` (`2c9415f2`):** exact at hand `(-3.487543, 0.000000, 5.000000)` on both.
   - **Trial (`97f54a3d`):** fails `"Hole 1: the side of Extrude 1 along Circle 1 is gone. Press Replace Reference, then click the new cylindrical face."` on both.
   - Cause: `record_tool` (`crates/engine/src/names/frames.rs:244`) does not unwrap `Pattern` or `Mirror` of a Cut.

### Faults shared with `main` (not findings against the branch)

- `4D_partial_stock_orig`: partial pre-repeat stock step (`x ∈ [-6, 3.2], z ∈ [0, 2.5]`) on the original cylinder jumps 2.500 mm (`z = 5.0 → 7.5`) when copy 2 crosses `x ≥ 3.0`, on both `main` and `trial`.
- `I11_S1b_after_cross`: Hole made before a repeat inserted via `wrap_body` before a partial Cut jumps 2.500 mm (`z = 5.0 → 7.5`) on both `main` and `trial`.
- `I11_S2c_old_c2_joined`: older file without a copy reference whose cap pick lands on a joined cap (`[-5, 15]`) drills at `(5.0, 0, 9.0)` on both `main` and `trial`.
- Joined-at-made cells (N-615): 412 of 2,640 joined-at-made cells in Item 2 drill at `main`'s exact non-hand place (0 differ from `main`).

---

## Item 1: The three Read 1 findings, by our own probes

Probe: `r2/dr2_item1.rs`, outputs `r2/item1-main.tsv`, `r2/item1-trial.tsv` (23:07:55–23:08:55, 60 s, exit 0 on both trees). **Zero diff** between `main` (`2c9415f2`) and `trial` (`97f54a3d`) across all 34 rows:

- **Read 1 Finding 1 (`3C_cancel_joined_c2`):** `made` and `undone` exact at hand `(3.152963, 15.000000, 8.488747)` (`local x = +1.0, y = 15.0`, ΔV = −6.283185); `edited`, `reopened`, and `redone` fail in `main`'s exact words: `"Hole 1: the end of Extrude 1, copy 2 of Linear Pattern 1 is gone. The saved pick needs a replacement."`
- **Read 1 Finding 2 (`3D_mir_copy_uf`):** `made` and `undone` exact at hand `(-3.487543, 0.000000, 15.000000)` (ΔV = −9.345839); `edited`, `reopened`, and `redone` fail in `main`'s exact words: `"Hole 1: the side of Extrude 1, the copy of Mirror 1 along Circle 1 is gone. Press Replace Reference, then click the new cylindrical face."`
- **Read 1 Finding 3 (all four cells: `h = 10 gap = 1e-8`, `h = 10 gap = 1e-10`, `h = 100 gap = 5e-8`, `h = 1000 gap = 5e-7`):** all four build exact at hand across `made`, `edited(+1)`, `edited(back)`, `reopened`, `undone`, `redone`, matching `main` (`(13.487543, 0, 7.000000)` for `h = 10`; `(13.487544, 0, 10.000009)` for `h = 100`; `(13.487552, 0.000001, 10.001285)` for `h = 1000`).

## Item 2: Nothing lost (10,560-cell table on `97f54a3d`)

Re-ran Read 1's `probes/dr_item2.rs` on `97f54a3d` (23:09:24–23:14:42, 318 s, exit 0, 4 threads), output `r2/item2-trial-r6.tsv`, compared against Read 1's `item2-main.tsv` (`2c9415f2`, unchanged on `main`) and `item2-trial.tsv` (round 5 `82ff98d6`), summary `r2/item2-summary.txt`:

### Picks made on separate faces (`gap > 0`: 7,920 cells)

| Tree | At hand | Failed in `main`'s words | Failed otherwise | Silently elsewhere | Lost from `main` |
|---|---:|---:|---:|---:|---:|
| `main` (`2c9415f2`, Read 1) | 5,688 | 2,016 | 0 | 216 | — |
| Round 5 (`82ff98d6`, Read 1) | 7,128 | 792 | 0 | 0 | 0 |
| Round 6 (`97f54a3d`) | **7,128** | 792 | 0 | **0** | **0** |

### Picks made on an already-joined face (`gap < 0`: 2,640 cells, N-615)

| Tree | At hand | Failed in `main`'s words | Failed otherwise | Silently elsewhere | Lost from `main` |
|---|---:|---:|---:|---:|---:|
| `main` (`2c9415f2`, Read 1) | 1,158 | 646 | 336 | 500 | — |
| Round 5 (`82ff98d6`, Read 1) | 1,188 | 680 | 336 | 436 | 0 |
| Round 6 (`97f54a3d`) | 1,188 | 704 | 336 | 412 | **0** |

All 412 `ELSEWHERE` cells on joined-at-made faces are at `main`'s exact coordinate (`0` differ from `main`); 24 cells that were `ELSEWHERE` in round 5 at `gap = −0.5` now fail in `main`'s words.

## Item 3: Every failure the round added is a failure `main` was owed

Re-ran Read 1's `probes/dr_item3_4.rs`, `dr_item3_4b.rs`, and `dr_item3_4c.rs` on `97f54a3d` (23:15:27–23:16:57, 90 s, exit 0), outputs `r2/dr_item3_4-r6.tsv`, `r2/dr_item3_4b-r6.tsv`, `r2/dr_item3_4c-r6.tsv`, compared against Read 1's `item3_4*-main.tsv` (`2c9415f2`) and `item3_4*-trial.tsv` (`82ff98d6`). **Zero** rows that `main` builds at hand failed on `97f54a3d`:

| Group | Rows | Hand place | `main` (`2c9415f2`) | Trial (`97f54a3d`) |
|---|---|---|---|---|
| 1 | `3D_cut2.5_fe5`, `3D_cut3.0_fe4.5`, `3D_joinedZ_cut2.5_fe5` | `(-3.487543, 0, 5.0)` or `z = 4.5` | Drills 2.5 / 3.0 mm off at `z = 7.500000` | Fails `"Hole 1: the side of Extrude 1 along Circle 1 is gone. Press Replace Reference, then click the new cylindrical face."` |
| 2 | `3C_cancel_orig` | `(3.152963, 0, 8.488747)` (`local x = +1`) | Drills 1.000 mm off at `(2.182821, 0, 8.731283)` (`local x = 0`) | Fails `"Hole 1: the end of Extrude 1 is gone. The saved pick needs a replacement."` |
| 3 | `3A_rect30_linX_*` (free `1e-7..1e-8`; plate `1e-6..1e-8`) & `3A_rect30_edit_to_1e-7..1e-8` | `(3.464102, -2.000000, 5 or 7)` | Drills 0.113 mm off at `(3.407477, -2.098076, 5 or 7)` | Fails `"Hole 1: the side of Extrude N along Line 2 is gone. The saved pick needs a replacement."` |
| 4 | `3E_circX_edit_centre` (`y = 14 → 10.5`) | `(0, 10.500000, 9.0)` | Drills 0.137 mm off at `(0.000025, 10.636745, 9.0)` | Fails `"Hole 1: the end of Extrude 1 is gone. The saved pick needs a replacement."` |

- **The two centre rows that changed to `hole None` at make** (`3E_tilt_mir_centre_box_overlap_apart_trimmed` and `3E_circX_centre_tight_y10.5_trim` in `dr_item3_4b`): this is solely because `dr_item3_4b.rs` called `radial_pick` and `centre_pick` on the same `Document`. In round 5, `radial_pick` had failed (a loss from `main`), leaving `body` a leaf; in round 6, `3E_tilt_mir_radial_box_overlap_apart_trimmed`, `3E_circX_radial_tight_y10.5_trim`, and `3E_mir30_cross_trim_radial` all succeed at hand as on `main`, so `body` already has a child and `d.hole(body, ...)` returns `None` identically to `main`.

## Item 4: The accounting, one step to the side

Probes `r2/dr2_item4.rs`, `r2/dr2_item4b.rs`, `r2/dr2_item4c.rs` on both `trial` (`97f54a3d`) and `main` (`2c9415f2`), outputs `r2/item4{,b,c}-{trial,main}.tsv`:

- **4A (two later Cuts at one end):** `4A_cyl_lin`, `4A_cyl_mir`, `4A_sq_tilted` build exact at hand on `main` and fail `"is gone"` on `trial` (**Finding 3a**). (`4A_sq_lin` and `4A_sq_mir` with coplanar Cut stay at hand on both because the copy is cut under the same Cut.)
- **4B (non-convex L-shaped later Cut covering the whole end):** `4B_cyl_Lfull_lin`, `4B_cyl_Lfull_mir`, `4B_sq_tilted_Lfull` build exact at hand on `main` and fail `"is gone"` on `trial` (**Finding 3b**). (`4B_cyl_circ5_Lfull` and `4B_cyl_circ5_R8_Lfull` fail `"has split"` on both trees.)
- **4C (partial later Cut on Hexagon + Circular 3):** `4C_hex_circ3_partial` (`R = 12 → 5.5`) drills at `(1.399722, 0, 9)` on `main` (off-centre by 4.100 mm) and stays at exact hand `(5.500000, 0, 9.000000)` on `trial` (the copies join symmetrically under the cap without crossing `+Z`).
- **4D (pre-repeat feature and copy at same end; `wrap_body` ID order):** `4D_wrap_body_cut_id` silently jumps 2.500 mm (`z = 15.0 → 12.5`) on `trial` where `main` fails `"is gone"` (**Finding 2**). `4D_partial_stock_orig` jumps 2.500 mm (`z = 5.0 → 7.5`) on both `main` and `trial`.
- **4E (later Hole, Fillet, Chamfer, Shell at the end):**
  - `4E_later_hole_cap`: `main` fails `"The hole entry is outside its named face."`; `trial` stays at hand `(0, 0, 9)`.
  - `4E_later_shell_sq`: `main` moves to `(4, 0, 9.25)`; `trial` stays at hand `(0, 0, 9.25)`.
  - `4E_chamfer_sq_negU`: `main` moves from `u = 0.5` (`2.667892`) to `u = −0.5` (`1.697749`); `trial` fails `"is gone"` in `main`'s words.
  - `4E_fillet_cyl_negX` / `4E_chamfer_cyl_negX`: both trees fail `"could not verify ... on the exact input"`. `4E_later_{fillet,chamfer}_*` with `+X`/`+u` edge picks fail at base (`"The edge is no longer at the stored point."`) on both trees.
- **4F (later Pattern or Mirror of a full-section Cut):** `4F_cyl_patcut` and `4F_cyl_mircut` build exact at hand `(-3.487543, 0, 5.000000)` on `main` and fail `"is gone"` on `trial` (**Finding 3c**).
- **4G (both ends held in different ways):** `4G_cyl_plate_and_topcut` (4 mm plate at bottom + full top Cut at `z = 8`) stays exact at hand `(-3.487543, 0, 6.000000)` on both trees.
- **4H (second axis & joined-face `f`):**
  - `4H_2nd_axis_sq_cap`, `4H_2nd_axis_hex_cap`, `4H_2nd_axis_flat_side_Z`: all three move silently on `main` and fail in `main`'s words on `trial`.
  - `S_A_joined_f` (and `S_A_big`): joined top cap on Copy 2 where a rotated copy crosses Copy 2's `+u` edge only — `main` fails `"is gone"`, `trial` silently moves 0.142 mm to `(2.044786, 10.000000, 8.765791)` (**Finding 1**).

## Item 5: The engineer's class table on `main`

Probe `r2/dr2_item5_6_7.rs` (`ITEM5_CLASS_TABLE`), outputs `r2/item5_6_7-main.tsv`, `r2/item5_6_7-trial.tsv` (23:27:10–23:27:29, 9 s trial / 10 s main, exit 0):

- **All 24 edited cells of `crates/model/tests/copy_frames/class.rs`:**
  - **18 cells at hand on trial (`97f54a3d`):** on `main`, 10 are at hand (8 `Cap` with `side == toward`, 2 `Radial(whole=true)` with `toward = +1`), and **8 silently move 4.250 mm** (`Cap` with `side != toward`: `main` drills at `x = ±5.250000` instead of `±1.000000`). Trial puts all 18 at exact hand.
  - **The 2 `"is gone"` cells on trial** (`Circle Linear toward=+1 Radial(whole=false)` and `Circle Mirror toward=+1 Radial(whole=false)`): hand place is `(-3.487543, 0, 5.000000)`. On `main`, **both silently move 2.000 mm** to `(-3.487543, 0, 7.000000)`. Trial fails `"Hole 1: the side of Extrude 1 along Circle 1 is gone. Press Replace Reference, then click the new cylindrical face."`
  - **The 4 `"has split"` cells on trial** (`Circle {Linear, Mirror} toward=-1 Radial(whole={true, false})`): on `main`, **all 4 fail with the exact same sentence** `"Hole 1: the side of Extrude 1 along Circle 1 has split. Press Replace Reference, then click the new cylindrical face."`
- **Independent hand arithmetic on 6 of the 18 at-hand cells:**
  - Centred Ø2 × 2 Hole: `V = π · 1² · 2 = 6.283185 mm³`, depth midpoint `z = 10 − 1 = 9.000000`.
    1. `Circle Linear toward=+1 Cap(side=+1)`: Cut takes `x ∈ [3, 5]`, remaining `x ∈ [-5, 3]`, midpoint `(-5 + 3)/2 = -1.000000` → hand `(-1.000000, 0, 9.000000)` (matches trial `(-1.000000, 0, 9.000000)`).
    2. `Circle Linear toward=+1 Cap(side=-1)`: Cut takes `x ∈ [-5, -3]`, remaining `x ∈ [-3, 5]`, midpoint `(-3 + 5)/2 = +1.000000` → hand `(1.000000, 0, 9.000000)` (matches trial).
    3. `Square Linear toward=+1 Cap(side=+1)`: remaining `x ∈ [-5, 3]`, midpoint `-1.000000` → hand `(-1.000000, 0, 9.000000)` (matches trial).
    4. `Square Mirror toward=-1 Cap(side=-1)`: remaining `x ∈ [-3, 5]`, midpoint `+1.000000` → hand `(1.000000, 0, 9.000000)` (matches trial).
  - Radial Ø2 × 3 Hole in Ø10 cylinder (`R = 5, r = 1`, depth 3 from `x = -5` to `x = -2`): numerical integration over `y² + z² ≤ 1` of `√(25 − y²) − 2` gives `V = 9.345840 mm³`, radial centroid `OUT = 3.487543 mm`.
    5. `Circle Linear toward=+1 Radial(whole=true)`: whole Cut removes `z ∈ [0, 2]`, `from_end = 5` above `z = 2` → `z = 7.000000`, hand `(-3.487543, 0, 7.000000)` (matches trial).
    6. `Circle Mirror toward=+1 Radial(whole=true)`: identical Cut and end → hand `(-3.487543, 0, 7.000000)` (matches trial).

## Item 6: A copy joined inside the seed's face with outlines apart

Probe `r2/dr2_item5_6_7.rs` (`ITEM6_APART_JOINED_INSIDE`), exact `apart.rs` row (10 × 6 rectangle turned −30°, `Linear X` count 3, spacing `10 / cos 30° + gap`, centred Hole on `Line 2` side):

- **Hand place:** `(4 cos 30°, -4 sin 30°, 5) = (3.464102, -2.000000, 5.000000)`, ΔV = −6.283185 mm³.
- **`gap ∈ {1e-12, 1e-10, 1e-8, 2e-8, 1e-7}`:**
  - **`main` (`2c9415f2`):** drills **0.113249 mm off** at `(3.407477, -2.098076, 5.000000)` (`exact=true`), because the kernel joins copy 2's flush turned side into copy 1's face.
  - **Trial (`97f54a3d`):** fails in `main`'s words: `"Hole 1: the side of Extrude 1 along Line 2 is gone. The saved pick needs a replacement."`
- **`gap ∈ {1e-6, 1e-5}`:** both trees fail identically at pick with `no face_name` (kernel fallback mesh).

## Item 7: The allowance `64 · ε · (1 + max_coord)`

Probe `r2/dr2_item7.rs` (72 cells across `origin`, `at_1000`, `at_1000000`, `size_1e-3`, `size_1e-2`, `size_1e-1`, at `0.5×`, `0.9×`, `1.1×`, `2×`, `10×`, `1000×` of `64·ε·(1 + max_coord)`), outputs `r2/item7-main.tsv`, `r2/item7-trial.tsv` (23:28:55–23:29:25, 15 s trial / 15 s main, exit 0):

- **Zero diff** between `main` (`2c9415f2`) and `trial` (`97f54a3d`) across all 72 cells; no cell landed elsewhere and no cell `main` placed was lost.
  - **`7A_edit` (six cylinders + circular Cut of 1.04 r):** at `origin` (`tol = 2.27e-13`), `at_1000` (`tol = 1.44e-11`), and `size_1e-1` (`tol = 3.55e-14`), both trees fail `"could not verify ... on the exact input"` below the kernel's separation threshold (`≤ 10× tol` at `origin`/`size_1e-1`; `≤ 1.1× tol` at `at_1000`) and build exact at hand above it (`≥ 2× tol = 2.89e-11` at `at_1000`, `≥ 1000× tol` at `origin`/`size_1e-1`). At `at_1000000` and `size_1e-3`/`size_1e-2`, both trees return `Wait for the exact face before placing a round Hole.` (kernel exact B-rep limit at those scales).
  - **`7B_sq` (tilted square boss + partial `-u` Cut, edited to `0.5×..1000× tol`):** at `origin`, `at_1000`, `at_1000000` (`0.5×..10×`), and `size_1e-1`, both trees build exact at hand (`(x0 + 3.152963, 0, 8.488747)` / `(0.315296, 0, 0.848875)`). At `size_1e-3` (`0.01 mm` box), both trees return `no face_name` (kernel limit); at `at_1000000` `1000×`, both fail `"could not verify the end of Extrude 1 on its input."`.

## Item 8: Take-outs (all eight, each alone, red, restored, green)

Driver `r2/dr2_takeouts.py`, logs `r2/takeout-*.log`, summary `r2/takeouts-summary.txt` (23:30:59–23:34:04, 186 s total). Each take-out was applied alone to `crates/engine/src/names/frames/extent/siblings.rs`, tested, and immediately restored with `git checkout --` and verified with `git diff --quiet`:

1. **`allowance` on Finding 3 (`apart::cylinders_a_hundred_millionth_apart_in_a_plate_take_a_radial_hole`)** — start `23:30:59`, exit `0`, 58.5 s (`1 passed; 0 failed`): **CONFIRMED** the engineer's report — restoring the old allowance leaves Finding 3's four cells green (because the plate is `End::Stock`).
2. **`allowance` on law (8) (`apart::cylinders_a_hundred_millionth_apart_keep_a_radial_hole_above_a_later_cut`)** — start `23:31:57`, exit `101`, 4.1 s (`0 passed; 1 failed`): **CONFIRMED RED** — `panicked at crates/model/tests/copy_frames/apart.rs:45:74: called Result::unwrap() on an Err value: BuildError { message: "Pick the cylinder again.", ... }`.
3. **`unaccounted` (`class::a_cut_and_a_copy_across_the_mirrored_end_fail_in_mains_words`)** — start `23:32:01`, exit `101`, 6.9 s (`0 passed; 1 failed`): `panicked at crates/model/tests/copy_frames/class.rs:288:5: assertion left == right failed: left: At([-3.4875431793320684, 1.013377505876974e-8, 12.500000004791838]) right: Gone("Hole 1: the side of Extrude 1, the copy of Mirror 1 along Circle 1 is gone. Press Replace Reference, then click the new cylindrical face.")`.
4. **`given_back` (`class::a_cut_and_a_copy_across_a_joined_cap_fail_in_mains_words`)** — start `23:32:08`, exit `101`, 5.7 s (`0 passed; 1 failed`): `panicked at crates/model/tests/copy_frames/class.rs:253:5: assertion left == right failed: left: At([2.182820625238428, 10.000000000554683, 8.73128250151911]) right: Gone("Hole 1: the end of Extrude 1, copy 2 of Linear Pattern 1 is gone. The saved pick needs a replacement.")`.
5. **`moved` (`class::a_cut_and_a_copy_across_a_joined_cap_fail_in_mains_words`)** — start `23:32:14`, exit `101`, 5.3 s (`0 passed; 1 failed`): `panicked at crates/model/tests/copy_frames/class.rs:253:5: assertion left == right failed: left: At([2.182820625238428, 10.000000000554683, 8.73128250151911]) right: Gone("Hole 1: the end of Extrude 1, copy 2 of Linear Pattern 1 is gone. The saved pick needs a replacement.")`.
6. **`later_alone` (`class::a_cut_of_the_whole_section_holds_the_end_under_a_turned_copy`)** — start `23:32:19`, exit `101`, 6.5 s (`0 passed; 1 failed`): `panicked at crates/model/tests/copy_frames/class.rs:320:74: called Result::unwrap() on an Err value: BuildError { message: "Pick the cylinder again.", ... }`.
7. **`tool` (`class::a_cut_and_a_copy_across_the_mirrored_end_fail_in_mains_words`)** — start `23:32:26`, exit `101`, 7.0 s (`0 passed; 1 failed`): `panicked at crates/model/tests/copy_frames/class.rs:288:5: assertion left == right failed: left: At([-3.4875431793320684, 1.013377505876974e-8, 12.500000004791838]) right: Gone("Hole 1: the side of Extrude 1, the copy of Mirror 1 along Circle 1 is gone. Press Replace Reference, then click the new cylindrical face.")`.
8. **`joined_inside` (`apart::a_flush_copy_takes_part_of_the_side_and_the_pick_fails_in_mains_words`)** — start `23:32:33`, exit `101`, 7.5 s (`0 passed; 1 failed`): `panicked at crates/model/tests/copy_frames/apart.rs:209:5` (empty reason string instead of `"is gone"`).
9. **`whole` (`class::a_whole_side_of_a_notched_octagon_keeps_its_centred_hole_on_both_copies`)** — start `23:32:41`, exit `101`, 5.7 s (`0 passed; 1 failed`): `panicked at crates/model/tests/copy_frames.rs:12:9: row 4 failed: Some("Hole 1: the side of Extrude 1 along Line 8 is gone. The saved pick needs a replacement.")`.
- **Restored (`copy_frames`):** start `23:32:46`, exit `0`, 78.0 s (`35 passed; 0 failed`).

## Item 9: Files and hidden window

### Cross-opening saved files (`r2/dr2_item9_11.rs`, `r2/item9_11-{trial,main}.tsv`)

Saved documents in `r2/files/finding{1,2,3}-{main,trial}.solid.unchecked` opened on the opposite tree and re-serialized via `to_json()`:

- **Finding 1 (`3945` bytes, `main`→`trial` and `trial`→`main`):** both show `"Hole 1: the end of Extrude 1, copy 2 of Linear Pattern 1 is gone. The saved pick needs a replacement."`, `resave_diff = false` (0 bytes changed).
- **Finding 2 (`3341` bytes, `main`→`trial` and `trial`→`main`):** both show `"Hole 1: the side of Extrude 1, the copy of Mirror 1 along Circle 1 is gone. Press Replace Reference, then click the new cylindrical face."`, `resave_diff = false` (0 bytes changed).
- **Finding 3 (`3021` bytes, `main`→`trial` and `trial`→`main`):** both build exact at `(13.487543, 0.000000, 7.000000)` (ΔV = −9.345839 mm³), `resave_diff = false` (0 bytes changed).

### Hidden window on trial (`97f54a3d`, `r2/dr2_item9_win.py`, `r2/win/finding1-win.solid.unchecked`)

- **On open and selecting `Hole 1 (failed)`** (`r2/win/finding1-before.png`):
  - Tree row: **`Hole 1 (failed)`**
  - Initial status: `"Opened finding1-win.solid.unchecked. Hole 1 lost its face and failed. Hole 1: the end of Extrude 1, copy 2 of Linear Pattern 1 is gone. The saved pick needs a replacement. Showing Cut 1"`
  - Selected status: `"Selected Hole 1. Showing Cut 1. Hole 1: the end of Extrude 1, copy 2 of Linear Pattern 1 is gone. The saved pick needs a replacement. Press Use Pick, then click the new flat face"`
  - Volume: `3480 mm3` (body without failed `Hole 1`).
- **Replace Reference (`Use Pick`, as the words say)** (`r2/win/finding1-after.png`):
  - Pressed `Top`, pressed `Use Pick` (status: `"Click the new flat face. ..."`), clicked `(650, 450)` on the 3D view canvas.
  - Tree row recovered to **`Hole 1`**.
  - Status: `"Updated Hole 1. It moved from the end of Extrude 1, copy 2 of Linear Pattern 1 to the side of Extrude 1, copy 2 of Linear Pattern 1 along Line 3. Kept the hole centre on the new face."`
  - Volume: `3476.858 mm3`.
  - Saved to `r2/win/finding1-win.solid.unchecked` (status `"Saved ..."`).

## Item 10: Runs on trial (`97f54a3d`)

Every cargo run used `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, `--release --offline`, one at a time in the foreground. Engine whole crate left unrun as instructed (runs on another machine).

| Run | Start (`date`) | Exit | Counts | Seconds |
|---|---|---:|---|---:|
| `r2/dr2_item1.rs` (main + trial) | Tue Dec 22 23:07:55 PST 2026 | 0 | 34 rows × 2 trees (0 diff) | 60 s |
| `probes/dr_item2.rs` (trial `97f54a3d`) | Tue Dec 22 23:09:24 PST 2026 | 0 | 10,560 cells (0 lost, 0 sep elsewhere) | 318 s |
| `probes/dr_item3_4{,b,c}.rs` (trial) | Tue Dec 22 23:15:27 PST 2026 | 0 | 114 + 39 + 36 rows | 90 s |
| `r2/dr2_item4.rs` (trial + main) | Tue Dec 22 23:19:07 PST 2026 | 0 | 58 rows × 2 trees | 24 s |
| `r2/dr2_item4b.rs` (trial + main) | Tue Dec 22 23:22:56 PST 2026 | 0 | 22 rows × 2 trees | 11 s |
| `r2/dr2_item4c.rs` (trial + main) | Tue Dec 22 23:24:39 PST 2026 | 0 | 8 rows × 2 trees | 8 s |
| `r2/dr2_item5_6_7.rs` (trial + main) | Tue Dec 22 23:27:10 PST 2026 | 0 | 84 rows × 2 trees | 19 s |
| `r2/dr2_item7.rs` (trial + main) | Tue Dec 22 23:28:55 PST 2026 | 0 | 76 rows × 2 trees | 30 s |
| `r2/dr2_takeouts.py` (8 take-outs + restored) | Tue Dec 22 23:30:59 PST 2026 | 0 | 1 green + 8 red + 35/35 restored | 186 s |
| `r2/dr2_item9_11.rs` (trial + main) | Tue Dec 22 23:36:06 PST 2026 | 0 | 22 rows × 2 trees | 12 s |
| `cargo build --release --offline -p solid -p solid-remote-client` | Tue Dec 22 23:37:00 PST 2026 | 0 | built `solid` & `solid-remote` | 17 s |
| `tools/gate/volumes.sh` | Tue Dec 22 23:40:48 PST 2026 | 0 | 39 bodies compared, 0 not compared, all as recorded (264.8 s CPU) | 123 s |
| `solid-model` tests (`copy_frames`, `copykept`, `copywords`, `hole_copies`, `removealone1`, `repeatin1`, `repeattoggle1`) | Tue Dec 22 23:43:26 PST 2026 | 0 | 35 + 13 + 4 + 29 + 5 + 6 + 5 = **97 passed, 0 failed** | 1229 s |
| `solid-model` `every_tracked_part_round_trips` | Wed Dec 23 00:03:55 PST 2026 | 0 | **1 passed, 0 failed** | 21 s |
| App test binary count check | Wed Dec 23 00:04:40 PST 2026 | 0 | count = `1` (≤ 1, cleared to run) | 1 s |
| `solid --bin solid` (`patterns::`, `mass_properties::`, `export::`, 25 filters of `notes/app-source-guards.txt`) | Wed Dec 23 00:05:01 PST 2026 | 0 | **285 passed, 0 failed** (1,428 filtered; 1,021.19 s test time) | 1090 s |

## Item 11: The three sentences for the changelog (`r6/changelog-sentences.md`)

Probed in `r2/dr2_item9_11.rs` (`ITEM11_CHANGELOG`) plus Item 4 findings:

1. **Sentence 1 (Hole made before the repeat):** **Needs correction.**
   - It says *"it is read on the original **as main reads it**"*. Disproved by `I11_S1a_after_linZ` (10 mm cylinder, Radial Hole 3 mm from upper end at `z = 7`, then `Linear Z` spacing 10 joining a second cylinder end-to-end): **`main` reads it at `z = 17.000000`**, while **the trial keeps it at `z = 7.000000`**.
   - Also, where `wrap_body` inserts a repeat after a partial Cut (giving the repeat a higher `ItemId`), `I11_S1b_after_cross` still jumps 2.500 mm (`z = 5.0 → 7.5`) on both `main` and the trial (same `ItemId`-order bug as Finding 2).
2. **Sentence 2 (File saved by an older version without a copy reference):** **Needs correction.**
   - It says *"opens and builds **as on main**: the same pick on the original, **at the same place** where its face is whole or crossed by nothing"*. Disproved by Read 1 Item 6 (`main`'s saved file of the two cylinders end-to-end without a copy reference opens at `z = 17` on `main` and `z = 7` on the trial — 10 mm apart, NOT at the same place as `main`). On `I11_S2b_old_unaccounted`, `main` jumps to `z = 7.5` while trial fails `"is gone"`; on `I11_S2c_old_c2_joined` (copy reference stripped from a joined cap pick), both `main` and trial drill at `(5.0, 0, 9.0)`.
3. **Sentence 3 (Copy covering part of the picked face):** **False on `97f54a3d`.**
   - It says *"it is never moved by what a copy took"*. Disproved by **Finding 1 (`S_A_joined_f`)**, where a copy covering part of Copy 2's joined cap silently moves the Hole 0.142 mm (`main` fails `"is gone"`), and **Finding 2 (`4D_wrap_body_cut_id`)**, where a copy closing a ring with a `wrap_body`-ordered partial Cut silently moves the Hole 2.500 mm (`main` fails `"is gone"`).
   - Its clause *"or a later feature whose convex tool takes all of the face beyond the end"* matches the code's current restriction, which causes the three losses against `main` in **Finding 3** (two later Cuts, non-convex L Cut, and Pattern/Mirror of a Cut).

## Windows opened and how each was ended

All windows ran with `MAKEPAD_HIDE_WINDOWS=1`, `--remote <file>`, private `SOLID_DATA_DIR` / `SOLID_LOCK_DIR`, and were ended only with `solid-remote <pid> quit`:

1. `finding1-trial` (pid `52518`, 23:38:20, 3 s): read tree/status/buttons; ended by `solid-remote 52518 quit`, exit `0`.
2. `finding1-trial` (pid `53554`, 23:39:03, 3 s): entered `Use Pick` mode; ended by `solid-remote 53554 quit`, exit `0`.
3. `finding1-trial` (pid `54122`, 23:39:54, 9 s): opened `finding1-win.solid.unchecked`, verified tree/status, ran `Use Pick` and clicked replacement flat face, verified `Hole 1` recovered and saved; ended by `solid-remote 54122 quit`, exit `0`.

## Probes not run and why

- `cargo test --release --offline -p solid-engine`: not owed per brief ("The engine's whole crate is run on another machine: leave it.").
- `size_1e-3` (`0.01 mm` box / `Ø0.01 mm` cylinder) in Item 7: probed on both trees, but the kernel itself does not produce exact face names at that scale (`no face_name` / `Wait for the exact face` on both `main` and `trial`); tested `size_1e-1` (`1 mm`) as well, where exact B-rep succeeds on both trees.
- Pure pre-repeat stock step on a mirrored copy (`S_B_stock_mir` / `S_B_bot` without `wrap_body`): `radial_pick` on the mirrored copy with `whole_body = false` over a stock step hit `"the drill centre misses its cylindrical face"` at `before` on both trees; left unchased because Finding 2 (`4D_wrap_body_cut_id`) already proves the `End::Stock` bug cleanly with a 2.500 mm silent move where `main` fails `"is gone"`, and `4D_partial_stock_orig` already shows the pre-repeat partial-stock jump on the original.

## State of both trees and processes

- `reviewQ` (trial): detached at `97f54a3d`, `git status --short` is empty (clean).
- `reviewQm` (`main`): detached at `2c9415f2`, `git status --short` is empty (clean).
- Nothing of ours is still running (no background tasks, no app windows, no probe processes).

