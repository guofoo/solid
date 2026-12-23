# Review DR: `mirrorfuse1` round 5 on `main` (trial `82ff98d6` against `2c9415f2`). The reviewer's report (a fresh agy reviewer, 2026-12-22 18:06 to 20:10)

Saved by the architect from the reviewer's folder as written (`report.md`; its last message is the same text). Its probes, tables and logs are in `review-dr-mirrorfuse1-r5-evidence/` (files over 300 KB and pictures left out and named in `left-out.txt`). The brief it answers is `review-dr-mirrorfuse1-r5-brief.md`.

---

Not clean

Review DR of `mirrorfuse1` round 5: trial `82ff98d6` (worktree `reviewQ`) against `main` `2c9415f2` (worktree `reviewQm`). Started Tue Dec 22 18:06:53 PST 2026.

## Merge check (`crates/engine/src/exact.rs`)

`82ff98d6` merges `2c9415f2` (main) and `d418600c` (`mirrorfuse1` round 5): 26 files changed (`CHANGELOG.md` plus 25 files of `app/` and `crates/`, nothing under `vendor/`).
- `git diff 82ff98d6^1 82ff98d6 -- crates/engine/src/exact.rs` contains only `mirrorfuse1`'s joined-face recording and `cylinder_ends::complete(&mut mesh, ...)`.
- `git diff 82ff98d6^2 82ff98d6 -- crates/engine/src/exact.rs` contains only `main`'s updated `exactdoubt1` doc comment.
Both sides are whole.

## Findings

### Finding 1: `measure_kept` accepts a crossing copy when an earlier trim on the opposite side leaves the midpoint equal to the uncut seed's middle by accident — silently moving a centred Hole by 1.000 mm where `main` fails in its own words

- **Recipe (`3C_cancel_joined_c2` in `probes/dr_item3_4.rs`):**
  - 10 × 10 × 10 mm boss extruded from an XY sketch rotated `+atan(2/8) = 14.036243°` around Y (so world `+X * √68` equals `(+8, 0, +2)` in the boss's local `(u, v, w)` frame).
  - Inner `Linear Pattern 1` along Y: count 2, spacing 15 mm.
  - Outer `Linear Pattern 2` along X: count 2, spacing 25 mm.
  - Cut after the patterns removing local `x ∈ [-5, -3]` (the left 2 mm of the top caps).
  - Centred Hole Ø2 × 2 mm on the top cap of copy 2 of `Linear Pattern 1` (at `y = 15`).
  - Before the edit: copy 2's top cap spans local `x ∈ [-3, +5]`, so both trees place the Hole at local **`x = +1.000000, y = 15.000000`** (world `(3.152963, 15.000000, 8.488747)`, exact, ΔV = −6.283185 mm³).
  - Edit `Linear Pattern 1` spacing `15 → 10` (joining the top caps along Y) and `Linear Pattern 2` spacing `25 → √68 = 8.246211` (so the outer copy shifts by local `(+8, 0, +2)` and covers local `x ∈ [+3, +5]` of copy 2's top cap).
- **Hand place carried with copy 2:** local `x = +1.000000, y = 10.000000` (world `(3.152963, 10.000000, 8.488747)`), or fail in `main`'s words (Case 3, since another copy took part of the face).
- **`main` (`2c9415f2`):** fails in its own words: `"Hole 1: the end of Extrude 1, copy 2 of Linear Pattern 1 is gone. The saved pick needs a replacement."`
- **`trial` (`82ff98d6`):** builds silently at local **`x = 0.000000, y = 10.000000`** (world `(2.182821, 10.000000, 8.731283)`, exact, ΔV = −6.283185 mm³) — **1.000000 mm off** from the hand place with no warning.
- **Cause:** `siblings.rs:244` overrides a crossing copy whenever `measure_kept` (`extent.rs:248`) returns `true`. `measure_kept` only checks whether the remaining part's midpoint equals the *uncut* seed face's midpoint (`part == whole`). Because the Cut removed `[-5, -3]` and the crossing copy removed `[+3, +5]`, the remaining `[-3, +3]` has midpoint `0.0 == whole`, fooling `measure_kept` even though the pre-join face centre was `+1.0` and the crossing copy shifted the Hole by 1 mm.

### Finding 2: A later Cut removing the rest of a ring already crossed by a parallel cylinder silently moves a Radial Hole by 2.500 mm where `main` fails in its own words

- **Recipe (`3D_mir_copy_uf` in `probes/dr_item3_4c.rs`):**
  - Ø10 × 10 mm cylinder on XY (`z ∈ [0, 10]`).
  - `Mirror 1` across XY at `z = 10` with `keep = false` (mirrored copy stands at `z ∈ [10, 20]`).
  - `Linear Pattern 1` along X: count 2, spacing 15 mm.
  - Later Cut after `Linear Pattern 1` removing `x ∈ [-6, 3.2], y ∈ [-6, 6], z ∈ [17.5, 22.5]` (removes the top 2.5 mm of the `-X` side of the mirrored copy; at spacing 15, the `+X` arc `x ∈ [3.2, 5]` still reaches `z = 20`).
  - Radial Hole Ø2, depth 3, on the mirrored copy at angle 180° (`-X`), `upper = false` (measured downward from `z = 20` in the reflected frame), `from_end = 5.0`.
  - Before the edit: both trees drill exact at **`(-3.487543, 0, 15.000000)`**, ΔV = −9.345839 mm³.
  - Edit `Mirror 1` `keep: false → true` (joining original and mirrored copy end to end) and `Linear Pattern 1` spacing `15 → 6` (copy at `x = 6` swallows `x ≥ 3.0` of the mirrored copy; together with the Cut on `x ≤ 3.2`, the entire ring `z ∈ [17.5, 20]` is gone and the mirrored copy's upper rim drops from `z = 20` to `z = 17.5`).
- **Hand place carried with copy:** `(-3.487543, 0, 15.000000)`, or fail in `main`'s words (Case 3).
- **`main` (`2c9415f2`):** fails in its own words: `"Hole 1: the side of Extrude 1, the copy of Mirror 1 along Circle 1 is gone. Press Replace Reference, then click the new cylindrical face."`
- **`trial` (`82ff98d6`):** builds silently at **`(-3.487543, 0, 12.500000)`** (exact, ΔV = −9.345839 mm³) — **2.500000 mm off** with no warning.
- **Cause:** `siblings.rs:228-244` skips parallel crossing cylinders whenever `covers_circle(&arcs)` is false on the *siblings' arcs alone*. It does not account for a later Cut removing the complementary arc at one end; the sibling plus the Cut close the ring and shift the cylinder's end limit.

### Finding 3: Radial Hole refused on separate cylinders in a plate (lost from `main`) when the gap is smaller than `1e-9 * (1 + height)`

- **Recipe (`3A_cyl_circ6_plate_1e-8`, `3A_cyl_h100_plate_5e-8`, `3A_cyl_h1000_plate_5e-7` in `probes/dr_item3_4.rs` and `dr_item3_4b.rs`):**
  - Six Ø10 cylinders of height `H` standing in a 4 mm plate (`z ∈ [0, 4]`), Circular Pattern of 6 around Z at `R = 10 + gap`, Radial Hole Ø2 depth 3 on the original cylinder (`from_end = 3` for `H = 10`, `from_end = 6` for `H = 100, 1000`).
  - Tested `(H, gap)`: `(10, 1e-8)`, `(10, 1e-10)`, `(100, 5e-8)`, `(1000, 5e-7)`.
- **Hand place:** `(13.487543, 0, 7.000000)` for `H = 10`, `(13.487543, 0, 10.000000)` for `H = 100, 1000`, ΔV = −9.345840 mm³.
- **`main` (`2c9415f2`):** builds **exact** at hand in all four cases (`(13.487543, 0, 7.000000)`, `(13.487543, 0, 7.000000)`, `(13.487544, 0, 10.000009)`, `(13.487552, 0.000001, 10.001285)`).
- **`trial` (`82ff98d6`):** refuses all four at `cylinder_hole_pick` with `"Pick the cylinder again."` (Controls just above the threshold — `(10, 2e-8)`, `(100, 2e-7)`, `(1000, 2e-6)` — build on both trees.)
- **Cause:** `siblings.rs:87` sets `tol = 1e-9 * (1. + (z1 - z0).abs() + lift.abs())` — scaling the 2D outline clearance allowance by the cylinder's *axial height* — so `gap = 1e-8 < 1.1e-8` (at `H = 10`) or `5e-7 < 1.001e-6` (at `H = 1000`) fails `apart(&moved, tol)`. Then `d = 10 + gap >= 2 * radius` misses the `d < 2. * radius` guard for `Relation::Arc` and falls through to `Relation::Crossing(true)`, which fails because the plate trims `own_ends` below `seed_limits`.

### Faults also present on `main` (listed apart, not findings against this branch)
- `3D_cut2.5_fe5`, `3D_cut3.0_fe4.5`, `3D_joinedZ_cut2.5_fe5` (same Cut + crossing sibling ring closure on the *original* cylinder): both `main` and `trial` jump from `z = 5.0` (or `4.5`) to `z = 7.5`.
- `3C_cancel_orig` (same Cut + sibling cancellation on an unjoined original top cap): both `main` and `trial` jump from local `x = 1.0` to `0.0`.
- `3A_rect30_edit_to_1e-7`, `2e-8`, `1e-8`: at gaps `1e-8..1e-7` mm the kernel already fuses the flush rotated rectangles (`0.23 mm` overlap on the side), shifting the centred Hole by `0.115 mm` to `(3.407477, -2.098076, 5)` on both `main` and `trial`. At `1e-10` and `0`, `trial` refuses in `main`'s words while `main` drills `0.115 mm` off.
- `3E_circX_edit_centre_orig` (`y = 14 → 10.5` on the original of a 6-copy Circular Pattern about `Axis::X`): both `main` and `trial` shift by `0.137 mm` to `(0.000025, 10.636745, 9.0)` (whereas on `copy1`, `trial` repairs `main`'s silent `0.137 mm` shift by failing in `main`'s words).

## Item 1: The finding, replayed, in a window and through documents

### Hidden windows (six Ø10 × 10 cylinders on R = 12, 2 mm gaps; hand volume 4703.043140 mm³)
All 6 windows ran hidden (`MAKEPAD_HIDE_WINDOWS=1`, private `SOLID_DATA_DIR` / `SOLID_LOCK_DIR` under `win/`) and ended via `solid-remote <pid> quit` with exit 0 (script `probes/win_item1.py`, 18:14:09–18:14:27 PST):
- **Trial (`82ff98d6`), Hole made by clicking** (Top view, Hole, click cylinder, Diameter 2, Depth 3, From end 5; pid 57909): row `Hole 1`, volume **4703.043 mm³**, Angle 35.970504, saved to `win/trial-six-clicked.solid.unchecked`. Reopened (pid 58084): row `Hole 1`, `Selected Hole 1`, **4703.043 mm³**.
- **`main`'s saved files opened on trial** (pids 58126, 58180): both copy (`main-six-copy2.solid.unchecked`, 120° slot 2) and original (`main-six-orig.solid.unchecked`, 0° slot 0) open as `Hole 1`, `Selected Hole 1`, **4703.043 mm³**.
- **Control (`main`'s saved files opened on `main` `2c9415f2`, pids 58222, 58286)**: both `Hole 1`, `Selected Hole 1`, **4703.043 mm³**.

### Documents (`probes/dr_item1.rs`, `item1-main.tsv`, `item1-trial.tsv`)
- `main` (`2c9415f2`, 18:12:33–18:12:52, 19 s, exit 0): **102 / 102 AT** (exact, position error ≤ 2.0e-7 mm, ΔV error ≤ 7.5e-7 mm³).
- `trial` (`82ff98d6`, 18:13:21–18:13:40, 19 s, exit 0): **104 / 104 AT** (all 102 cases plus opening `main`'s two saved six-cylinder files; position error ≤ 2.0e-7 mm, ΔV error ≤ 7.5e-7 mm³).
- Covered: six cylinders on R = 12 (free and in 4 mm plate, copy and original); eight Ø10 × 10 pins on a circle at gaps 2, 0.5, and 0.1 mm (free and in 4 mm plate, slots 0, 1, 7); row of 4 pins along a 45° line at gaps 2, 0.5, and 0.1 mm (free with 45°-turned sketch + Linear X, and in a 45°-edged plate via `pattern_on_edge`, slots 0 and 3). Each checked at made, reopen, Undo/Redo.

## Item 2: Nothing `main` places at hand is lost (independent table)

Generator: `probes/dr_item2.rs`, classifier: `probes/compare_item2.py`, outputs: `item2-main.tsv`, `item2-trial.tsv`, `item2-summary.txt`.
- **Matrix:** 4 seeds (hexagon, rounded-end slot, D-shape, concentric tube), 5 repeats (Circular of 5, Circular of 7, Linear at 45°, Mirror + Linear Pattern of both, Pattern of a Pattern), 4 gaps (−0.5, 0.05, 1, 3 mm), free and in a 4 mm plate, 7 readers (Radial Hole, Hole by Centre on cap, Hole by Centre on flat side, Hole by Offset, Hole by two edges on hex, Sketch on face, Plane on face), original and last copy, 6 states (`made`, `edit_join`, `edit_away`, `undo`, `redo`, `reopen`). Total: **1,760 jobs = 10,560 cells** (4 threads, `MeshEngine::build_within(120 s)`).
- Runs:
  - `main` (`2c9415f2`): 18:19:14–18:23:14, exit 0, 240 s.
  - `trial` (`82ff98d6`): 18:23:43–18:28:02, exit 0, 259 s.

### Picks made on separate faces (`gap > 0`: 7,920 cells)

| Tree | At hand | Failed in `main`'s words | Failed otherwise | Silently elsewhere | Lost from `main` |
|---|---:|---:|---:|---:|---:|
| `main` (`2c9415f2`) | 5,688 | 2,016 | 0 | 216 | — |
| `trial` (`82ff98d6`) | 7,128 | 792 | 0 | **0** | **0** |

### Picks made on an already-joined face (`gap < 0`: 2,640 cells, counted apart per N-615)

| Tree | At hand | Failed in `main`'s words | Failed otherwise | Silently elsewhere | Lost from `main` |
|---|---:|---:|---:|---:|---:|
| `main` (`2c9415f2`) | 1,158 | 646 | 336 | 500 | — |
| `trial` (`82ff98d6`) | 1,188 | 680 | 336 | 436 | **0** |

- All 336 "Failed otherwise" cells at `gap = −0.5` are identical `MAKE_ERR` rows on both trees (144 top-cap centres falling in the empty centre of an overlapping ring, 120 joined/trimmed cylinders with no lasting name, 48 swallowed side faces, 24 swallowed edges).
- Every one of the 436 "Silently elsewhere" cells on `trial` at `gap = −0.5` is also "Silently elsewhere" on `main` (0 where `main` was not `OFF`).
- **0 cells lost from `main`, 0 cells silently elsewhere on picks made on separate faces.**

## Item 3: Each new rule from both sides

Probes: `probes/dr_item3_4.rs`, `probes/dr_item3_4b.rs`, `probes/dr_item3_4c.rs`; outputs `item3_4-{main,trial}.tsv`, `item3_4b-{main,trial}.tsv`, `item3_4c-{main,trial}.tsv`.

- **Outlines apart (`1e-8`, `1e-10`, `0` mm, plus controls `1e-6`, `1e-7`, `2e-8`):**
  - Free cylinders (`3A_cyl_circ6_free_*`): at `1e-6` through `1e-10` both trees build exact at `(13.487543, 0, 5)` (`seed_face_whole` short-circuits on `trial`); at `0` (exact touching) both fail `"Wait for the exact face before placing a round Hole."`.
  - Cylinders in a 4 mm plate (`3A_cyl_circ6_plate_*`): at `1e-6`, `1e-7`, `2e-8` both build exact at `(13.487543, 0, 7)`. At **`1e-8` and `1e-10`** (and for height 100 mm at `5e-8`, height 1000 mm at `5e-7`), **`main` builds exact at hand and `trial` refuses (`"Pick the cylinder again."`)** — **Finding 3**.
  - Turned 10 × 6 rectangles at −30° (`3A_rect30_linX_*` and `3A_rect30_edit_*`, flush spacing `10 / cos 30° + gap`): at `1e-10` and `0` (`main` drills `0.115 mm` off at `(3.407477, -2.098076, 5)`), `trial` refuses in `main`'s words (`is gone`). At `1e-7`, `2e-8`, `1e-8` the kernel already fuses the flush sides, so both trees drill `0.115 mm` off (same as `main`).
- **Crossing cylinders (3, 4, 6, 12 copies; just open vs just closed; angle into wedge):**
  - Circular patterns of 3, 4, 6, and 12 crossing Ø10 × 10 cylinders (1 mm overlap, free and in a 4 mm plate): all 8 build exact at hand on both `main` and `trial`.
  - Surrounded cylinder in a 3 × 3 grid (`3B_grid3x3_*`, made at spacing 15, angle 22.5°, edited to `8.0`, `7.08` just open vs `5√2 = 7.0711`, and `7.06` just closed): on both trees, `8.0` and `7.08` fail `"has split. Press Replace Reference..."`, and `7.06` (ring closed) fails `"is gone. Press Replace Reference..."` — exact match.
  - **Radial Hole whose angle points into the wedge another copy took** (`3B_wedge_orig_deg*` and `3B_wedge_c1_deg*`, Linear X spacing `40 → 8`, wedge `|angle| ≤ acos(0.8) = 36.87°`):
    - Original (`deg = 10°, 20°, 35°, 36.8°, 37.5°`): before edit all build exact at hand; after edit both `main` and `trial` fail cleanly with `"Hole 1: the drill centre misses its cylindrical face. Change From end or Angle, or pick another cylindrical face."` (including `37.5°` just outside the crease where the Ø2 drill overlaps copy 1). At `45°` (drills into the crease slightly), both drill identically at `(2.469618, 2.467046, 5)`, ΔV = −9.366161 (same on both trees). At `90°` and `180°`, both stay exact at hand (`(0, 3.487543, 5)` and `(-3.487543, 0, 5)`).
    - Copy 1 (`deg = 170°, 160°, 145°, 143.2°, 142.5°, 135°, 0°`): before edit all build exact at hand; after edit both `main` and `trial` fail identically with `"has split. Press Replace Reference, then click the new cylindrical face."`
    - Never silently drilled at a wrong place on either tree.
- **`measure_kept`:**
  - Even cut across full height (`3C_hex_even_360`, 3 hexagons at R = 6, 360°): both build exact at `(2.669873, 0, 5)`.
  - Uneven cut (`3C_hex_uneven_250`, sweep changed to 250°): `main` silently shifts to `y = 0.057587`; `trial` fails in `main`'s words (`"Hole 1: the side of Extrude 1 along Line 3 is gone. The saved pick needs a replacement."`).
  - Asymmetric remainder keeping bounding-box midpoint by accident:
    1. L-shaped top cap (`3C_corner_L_sp9` and `3C_cover_centre_sp5.5`, sibling covering one corner of a 10 × 10 top cap): at `sp = 9` (corner covered, centre exposed) both stay at `(0.056124, -3.238105, 8.397114)` (hand place); at `sp = 5.5` (centre itself covered) both fail `"The hole entry is outside its named face."`.
    2. **Opposite-side Cut + crossing sibling cancelling to seed midpoint (`3C_cancel_joined_c2`):** `main` fails in its own words (`is gone`); **`trial` silently jumps by 1.000 mm** — **Finding 1**.
- **Later Cut removing the rest of a ring already crossed by copies:**
  - On the mirrored copy (`3D_mir_copy_uf`): `main` fails in its own words (`is gone`); **`trial` silently jumps by 2.500 mm** (from `z = 15.0` to `12.5`) — **Finding 2**.
  - On the original (`3D_cut2.5_fe5`, `3D_cut3.0_fe4.5`, `3D_joinedZ_cut2.5_fe5`): both `main` and `trial` jump to `z = 7.5` (fault shared with `main`).
- **Non-parallel copies:**
  - Tilted Mirror (30° around Y across YZ): `apart_whole`, `apart_trim`, `boxov_whole`, `boxov_trim` (apart copies, Radial and Centre) all build exact at hand on both trees. When copies cross and are trimmed (`3E_mir30_cross_trim_radial`, `mir_vol = 1105.706 < 1570.796`), `main` builds exact at `(-0.020299, 0, 6.939925)` while `trial` refuses `"Pick the cylinder again."` (expected under Round 5 Rule 3: non-parallel crossing copies where the face is not whole cannot be told apart and fail).
  - Circular Pattern about `Axis::X` (6 cylinders, sweeps in YZ): `apart` (`y = 14`) builds exact on both trees. On edit `y = 14 → 10.5` (copies cross): Radial stays at hand on both; Centre on `copy1` silently shifts `0.137 mm` on `main` and fails in `main`'s words (`is gone`) on `trial`; Centre on `orig` shifts `0.137 mm` on both trees (shared with `main`); on trimmed `y = 10.5` (`3E_circX_radial_tight_y10.5_trim`, crossing non-parallel), `trial` refuses `"Pick the cylinder again."` per Rule 3.

## Item 4: A piece with no test of its own (`seed_face_whole`)

**`seed_face_whole` is NOT dead weight — there is a concrete case where it alone decides and preserves a build that `main` places at hand.**

- **Case (`probes/dr_item4_oct.rs`, `oct_x12_orig` and `oct_x12_copy`):**
  - A notched octagon in XY (`[-10, 10]²` with 5 mm corner chamfers and a `[6, 10] × [-2, 2]` notch on `u = +10`, giving two collinear straight sides `v ∈ [-5, -2]` and `v ∈ [2, 5]` on `u = +10`), extruded 4 mm, rotated `[0, 30, 45]`, mirrored across `Plane3::Yz` at `x = 12.0` (`keep = true`).
  - The two copies are strictly apart (exact volume `2672.000 = 2 × 1336` mm³, zero contact) and non-parallel, yet their oriented bounding boxes overlap because the octagon's corners are empty.
  - Centred Hole Ø1.5 × 2 mm on the upper-right collinear flat side (`u = +10, v ∈ [2, 5]`), on either the original or the mirrored copy.
  - Because the copies are non-parallel, `relation()` returns `Relation::Unknown`; because the outline has two collinear sides on `u = +10`, `Extent::flat_side()` returns `None`, so `measure_kept()` returns `false`. Only `seed_face_whole()` sees that face `i` is whole.
- **Result (`item4_oct-{main,trial,no-whole}.tsv`):**
  - `main` (`2c9415f2`): `orig` OK exact at `(3.743585, 8.693332, -2.767949)`, `copy` OK exact at `(20.256415, 8.693332, -2.767949)`, ΔV = −3.534292.
  - `trial` (`82ff98d6`, with `seed_face_whole`): `orig` and `copy` OK exact at the exact same coordinates.
  - `trial` with `seed_face_whole` forced to `return false;` (and then restored): **both fail** — `Hole 1: the side of Extrude 1 [the copy of Mirror 1] along Line 8 is gone. The saved pick needs a replacement.` (Same at `x = 12.5`.)

## Item 5: Take-outs of round 5 section 5

Script: `probes/dr_takeouts.py`; logs under `takeouts/`, summary `item5-takeouts.txt`. Each take-out ran alone on `reviewQ` with `cargo test --release --offline -p solid-model --test copy_frames apart::` (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`), restored with `git checkout`, and confirmed green.

| Take-out | Start | Exit | Result | Seconds | Panic line |
|---|---|---:|---|---:|---|
| Whole repair (`65ad912e` engine) | 18:49:28 | 101 | 1 passed, 4 failed | 6.8 | `apart.rs:45:74: called Result::unwrap() on an Err value: BuildError { message: "Pick the cylinder again.", ... }` (and `copy_frames.rs:12:9: row 4 failed: Some("Hole 1: the side of Extrude 1, copy 6 of Circular Pattern 1 along Line 1 is gone. ...")`) |
| Restored after whole repair | 18:49:35 | 0 | 5 passed, 0 failed | 25.7 | — |
| Arc union (`Relation::Arc` → `crossed = true`) | 18:50:00 | 101 | 4 passed, 1 failed | 23.5 | `apart.rs:45:74: called Result::unwrap() on an Err value: BuildError { message: "Pick the cylinder again.", ... }` |
| Carried outlines apart (`false && apart`) | 18:50:24 | 101 | 4 passed, 1 failed | 19.2 | `apart.rs:45:74: called Result::unwrap() on an Err value: BuildError { message: "Pick the cylinder again.", ... }` |
| Full-height rule (`full_height &= tall && false`) | 18:50:44 | 101 | 4 passed, 1 failed | 31.9 | `copy_frames.rs:12:9: row 7 failed: Some("Hole 1: the side of Extrude 2 along Line 4 is gone. The saved pick needs a replacement.")` |
| `measure_kept` (`false && measure_kept`) | 18:51:16 | 101 | 4 passed, 1 failed | 30.1 | `copy_frames.rs:12:9: row 4 failed: Some("Hole 1: the side of Extrude 1 along Line 4 is gone. The saved pick needs a replacement.")` |
| `flat_side` (`return None`) | 18:51:46 | 101 | 4 passed, 1 failed | 30.1 | `copy_frames.rs:12:9: row 4 failed: Some("Hole 1: the side of Extrude 1 along Line 4 is gone. The saved pick needs a replacement.")` |
| Clearance allowance (`< -gap`) | 18:52:17 | 101 | 4 passed, 1 failed | 30.0 | `apart.rs:209:5` (`assert!` on `a_flush_copy_takes_part_of_the_side_and_the_pick_fails_in_mains_words`) |
| Whole-first alone (`false && seed_face_whole`) | 18:52:47 | 0 | 5 passed, 0 failed | 29.2 | stays green on `apart::` (fails on Item 4's notched octagon) |
| Whole + outlines-apart + `measure_kept` together | 18:53:17 | 101 | 2 passed, 3 failed | 11.6 | `copy_frames.rs:12:9: row 4 failed: Some("Hole 1: the side of Extrude 1 along Line 4 is gone. ...")` |
| Final restored | 18:53:28 | 0 | 5 passed, 0 failed | 34.8 | — |

## Item 6: What held before still holds

Probe: `probes/dr_item6.rs`, outputs `item6-main.tsv`, `item6-trial.tsv` (18:55:26–18:55:33, exit 0 on both trees).

| Case | Hand | `main` (`2c9415f2`) | `trial` (`82ff98d6`) |
|---|---|---|---|
| Stock wall under boss (copy 2, joined/reopen/undo-redo) | `(−18, −5, 19)`, 159193.717 mm³ | fails (`copy 2 of Linear Pattern 1 is gone`) | `(−18.000000, −5.000000, 19.000000)`, exact, all states |
| Cut after pattern on original cylinder (joined/reopen) | `z = 6` | `(0, 0, 6.000000)`, exact | `(0, 0, 6.000000)`, exact |
| Mirror's copy cut 2 mm (joined/reopen) | `z = 14`, 1382.459 mm³ | fails (`the copy of Mirror 1 along Circle 1 is gone`) | `(0, 0, 14.000000)`, exact, 1382.459 mm³ |
| Three bosses spacing 15 → 12 → 10 (last boss, reopen) | `x = 10 → 4 → 0`, `(0, −15, 19)`, 102993.717 mm³ | OK at 15, 12; fails at 10 (`copy 3 ... is gone`) | `(10 → 4 → 0, −15, 19)`, exact, 102993.717 mm³ |
| Radial Hole made before repeat (`wrap_body`, 3 from upper end, spacing 20 → 10) | `z = 7` | moves to `z = 17.000000` (exact) | stays at `z = 7.000000` (exact, also on reopen) |
| `main`'s saved file (Hole at `z = 17`) opened on trial | `z = 7` | — | `z = 7.000000` (exact, 1561.450 mm³) |

## Item 7: Runs and windows

### Runs on trial (`82ff98d6`, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline)
App-test binary count checked before starting: `1` at Tue Dec 22 18:56:10 PST 2026.

| Run | Start | Exit | Counts | Seconds | Log |
|---|---|---:|---|---:|---|
| App: `patterns::` (74), `mass_properties::` (46), `export::` (26), 25 guard filters (138) | 18:56:32 | 0 | 284 passed, 0 failed, 0 ignored | 1,168 | `logs/app-tests.log` |
| `tools/gate/volumes.sh` | 19:19:02 | 0 | 39 bodies compared, 0 not compared, all as recorded | 74 | `logs/volumes.log` |
| Model: `copy_frames`, `copykept`, `copywords`, `hole_copies`, `removealone1`, `repeatin1`, `repeattoggle1` | 19:20:50 | 0 | 28 / 13 / 4 / 29 / 5 / 6 / 5 passed (90 total, 0 failed, 0 ignored) | 1,161 | `logs/model-tests.log` |
| Model: `every_tracked_part_round_trips` | 19:40:11 | 0 | 1 passed, 0 failed, 0 ignored | 105 | `logs/model-roundtrip.log` |
| Engine, whole crate (`cargo test --release --offline -p solid-engine`) | 19:42:24 | 0 | 57 binaries: 556 passed, 0 failed, 0 ignored | 1,680 | `logs/engine-whole.log` |

### Hidden windows: three bosses, spacing typed 15 → 12 → 10
Script: `probes/win_item7.py` (19:16:30–19:16:41, private data/lock dirs under `win/three-{trial,main}`, each ended by `solid-remote <pid> quit` exit 0, field readbacks via `json=1`). Saved files measured in `probes/dr_item8.rs` (`item8-{trial,main}.tsv`).

- **Trial (`82ff98d6`, pid 91594, ended by `quit` exit 0):**
  - Spacing 15: row `Hole 1`, `Selected Hole 1`, volume **102993.717 mm³**.
  - Spacing 12: row `Hole 1`, `Selected Hole 1`, volume **102993.717 mm³**.
  - Spacing 10: row `Hole 1`, `Selected Hole 1`, volume **102993.717 mm³**.
  - Saved file (`win/three-trial/three-bosses-trial-win.solid.unchecked`): exact at **`(0.000000, −15.000000, 19.000000)`**, volume `102993.716815 mm³`, ΔV = `−6.283185 mm³` (at hand).
- **`main` (`2c9415f2`, pid 91728, ended by `quit` exit 0):**
  - Spacing 15 and 12: row `Hole 1`, `Selected Hole 1`, volume **102993.717 mm³**.
  - Spacing 10: row `Hole 1 (failed)`, `"Hole 1: the end of Extrude 2, copy 3 of Linear Pattern 1 is gone. The saved pick needs a replacement. Press Use Pick, then click the new flat face"`, volume **103000 mm³**.
  - Saved file (`win/three-main/three-bosses-main-win.solid.unchecked`): fails with `"Hole 1: the end of Extrude 2, copy 3 of Linear Pattern 1 is gone. The saved pick needs a replacement."`

## Item 8: The changelog (`CHANGELOG.md`, "Sketches, Holes and Planes on copies")

Probe: `probes/dr_item8.rs`, outputs `item8-main.tsv`, `item8-trial.tsv` (19:18:06–19:18:17, exit 0 on both trees).

| Changelog sentence / example | True on trial? | Probe evidence (`trial` vs `main`) |
|---|---|---|
| Three-boss pattern shortened 20 → 10 mm: centred Hole on last boss moves `x = 20 → 0` mm | **True** | `8a_20to10`: `(20, −15, 19) → (0, −15, 19)`, exact, 102993.717 mm³ (`main` fails at 10). |
| Join two 10 mm cylinders end to end: radial Hole 5 mm up the second stays at 15 mm from base | **True** | `8b_two_cyl`: `z = 25 → 15`, exact, 1561.450 mm³ (`main` fails at 10). |
| "A Hole made on a boss or cylinder before a Pattern or Mirror, or saved by an older version without a copy reference, can move without warning when the faces join. A radial Hole 7 mm up a 10 mm cylinder can end up 17 mm up when a second cylinder joins it end to end (barejoin1)." | **False for Holes made before a Pattern/Mirror and for files saved by `main` without `fixed_to` (which still carry `instance 0` in `parents`)** | `8c1_before_pat_cyl`, `8c1b_before_mir_cyl`, `8c2_before_pat_boss_centre`: all stay at hand on `trial` (`z = 7`, `z = 7`, `x = −20`), whereas `main` moves them (`z = 17`, `z = 17`, `x = −15`). Files without `fixed_to` on the original (`8c3_old_no_ref_orig_cyl`, `orig_boss`) also stay at `z = 7` and `x = −20` on `trial` (`17` and `−15` on `main`). Files without `fixed_to` on copy 2 (`8c3_old_no_ref_copy2_*`) fail (`is gone`) on both trees rather than moving silently. (Bare empty-`parents` pre-`instance 0` file listed under Not run.) |
| "If another copy covers part of the picked face, Solid can refuse a centred or radial Hole. For example, tilt a 10 mm cube by 30° and reduce the horizontal spacing from 25 to 8 mm. The centred Hole on the original top then says its face is gone." | **True for the tilted cube example; caveats apply** | `8d_tilted_cube`: at spacing 25 `(4.5, 0, 7.794229)`; at spacing 8 `trial` fails `"Hole 1: the end of Extrude 1 is gone. The saved pick needs a replacement."` (`main` silently moves to `(3.169873, 0, 8.562178)`). Note: round 5 no longer refuses copies that stand apart (except Finding 3 below `1e-9*(1+height)`), parallel crossing cylinders that don't close the ring, or symmetric full-height flat-side cuts; and Findings 1–2 show two cases where a crossing copy silently moves the Hole instead of refusing. |
| "repeat a 10 mm square extrusion with a small bore at one corner, or a 10 mm long tube along its axis. Reducing spacing from 20 to 10 mm can leave the centred Hole on the second square or the radial Hole on the second tube unbuilt. A Hole located by two edges can also fail if the join removes those edges." | **True** | `8e_bore_sketch` (2-outline sketch), `8e_bore_cut` (Extrude Cut before Pattern), `8e_tube_sketch` (concentric tube), and `8e_two_edges`: all four build at spacing 20 and fail `"is gone"` at spacing 10 on `trial` (and `main`). |
| "If you pick a face after copies overlap or fuse with the original... put a 2 mm³ Extrude on the last boss of a six-position circular pattern centred on the Z axis. With the first boss at (−20, −15) mm, changing the sweep from 30° to 90° leaves the Extrude at (−9.82, −22.99) mm while the boss moves to (15, −20) mm." | **True** | `8f_overlap_pick`: at 30° `(−9.820508, −22.990381, 21)`, ΔV = +2.000000; at 90° stays at `(−9.820508, −22.990381, 21)` while the last boss moves to `(15, −20)`. |

## All runs summary (release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time)

| Run | Start | Exit | Counts / Result | Seconds |
|---|---|---:|---|---:|
| Build `solid` + `solid-remote-client` (`reviewQ`) | 18:09:01 | 0 | built | 22 |
| Build `solid` + `solid-remote-client` (`reviewQm`) | 18:09:53 | 0 | built | 26 |
| Item 1 probe (`dr_item1`, `main`) | 18:12:33 | 0 | 102 / 102 AT | 19 |
| Item 1 probe (`dr_item1`, `trial`) | 18:13:21 | 0 | 104 / 104 AT | 19 |
| Item 1 hidden windows (`win_item1.py`, 6 windows) | 18:14:09 | 0 | 6 / 6 quit exit 0 | 18 |
| Item 2 table (`dr_item2`, `main`, 4 threads) | 18:19:14 | 0 | 10,560 cells | 240 |
| Item 2 table (`dr_item2`, `trial`, 4 threads) | 18:23:43 | 0 | 10,560 cells | 259 |
| Items 3–4 probe (`dr_item3_4`, `main`) | 18:34:27 | 0 | completed | 32 |
| Items 3–4 probe (`dr_item3_4`, `trial`) | 18:35:25 | 0 | completed | 31 |
| Items 3–4b follow-up (`dr_item3_4b`, `main`) | 18:38:02 | 0 | completed | 14 |
| Items 3–4b follow-up (`dr_item3_4b`, `trial`) | 18:38:50 | 0 | completed | 13 |
| Items 3–4c follow-up (`dr_item3_4c`, `main` + `trial`) | 18:41:07 | 0 | completed | 14 |
| Item 4 probe (`dr_item4`, `main` + `trial`) | 18:42:49 | 0 | completed | 10 |
| Item 4 notched-octagon (`dr_item4_oct`, `main` + `trial` + no-whole) | 18:45:21 | 0 | completed | 12 |
| Item 5 take-outs (`dr_takeouts.py`, 11 test runs) | 18:49:28 | 0 | 8 red, 1 green (whole-first alone), 2 restored green | 276 |
| Item 6 probe (`dr_item6`, `main` + `trial`) | 18:55:26 | 0 | completed | 7 |
| Item 7 app tests (`patterns::`, `mass_properties::`, `export::`, 25 guards) | 18:56:32 | 0 | 284 passed, 0 failed, 0 ignored | 1,168 |
| Item 7 hidden windows (`win_item7.py`, `trial` + `main`) | 19:16:30 | 0 | 2 / 2 quit exit 0 | 10 |
| Item 8 changelog probe (`dr_item8`, `main` + `trial`) | 19:18:06 | 0 | completed | 11 |
| Item 7 `tools/gate/volumes.sh` | 19:19:02 | 0 | 39 bodies, all as recorded | 74 |
| Item 7 model tests (7 targets) | 19:20:50 | 0 | 90 passed, 0 failed, 0 ignored | 1,161 |
| Item 7 model `every_tracked_part_round_trips` | 19:40:11 | 0 | 1 passed, 0 failed, 0 ignored | 105 |
| Item 7 engine whole crate | 19:42:24 | 0 | 57 binaries, 556 passed, 0 failed, 0 ignored | 1,680 |

## All windows started (8 total)

Every window ran hidden (`MAKEPAD_HIDE_WINDOWS=1`) with private `SOLID_DATA_DIR` / `SOLID_LOCK_DIR` and was ended cleanly via `solid-remote <pid> quit` with exit 0:
- `trial-six-click` (pid 57909): `quit`, exit 0
- `trial-six-reopen` (pid 58084): `quit`, exit 0
- `trial-open-main-copy2` (pid 58126): `quit`, exit 0
- `trial-open-main-orig` (pid 58180): `quit`, exit 0
- `main-open-main-copy2` (pid 58222): `quit`, exit 0
- `main-open-main-orig` (pid 58286): `quit`, exit 0
- `three-trial` (pid 91594): `quit`, exit 0
- `three-main` (pid 91728): `quit`, exit 0

## Not run

- **Not owed:** the kernel's and facade's crates, the model's whole crate, and the demos (run on another machine per brief).
- **Item 8c bare empty-`parents` legacy file:** probed `main`-saved files without `fixed_to` (which retain `instance 0` in `parents`) on both original and copy 2, plus Holes made before Pattern/Mirror; did not synthesize an even older pre-`instance 0` JSON file with empty `parents` on the original (by inspection of `extent.rs:95-115`, `joined_instance` requires an `instance` parent, so a pick with empty `parents` would still follow the joined face).
- **Item 3E non-parallel copy with `Offset` / `Sketch` / `Plane` readers:** probed `Radial` and `Centre` on tilted Mirror and Circular Pattern about `Axis::X`; did not separately probe `Offset`, `Sketch`, and `Plane` on non-parallel copies.
- **Item 1 six-cylinder copy 2 at 60°:** `dr_item1.rs` tested 0-indexed `slot = 2` (120°, copy 3) and `slot = 0` (0°, original) matching `apart.rs`, plus 8-pin rings at 0°, 45°, 315°; did not separately test 60° (symmetric to 120° on the 6-ring).

## Housekeeping

- Finished Tue Dec 22 20:10:48 PST 2026.
- `reviewQ` (`82ff98d6`): `git status --short` is empty (all temporary examples removed, take-out edits restored).
- `reviewQm` (`2c9415f2`): `git status --short` is empty (all temporary examples removed).
- Nothing of mine is still running (`ps -p 57909,58084,58126,58180,58222,58286,91594,91728` returns no processes).
- All probes, tables, saved `.solid.unchecked` files, screenshots, and logs are in `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dr/`.

