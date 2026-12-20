# Review CS of mirrorfuse1 on trial a5bd0f4e (main 34fa50b5): the reviewer's report (agy, 21:11 to 23:48), 2026-12-19

Saved by the architect from the reviewer's `report.md`. A selection of its files is in `review-cs-mirrorfuse1-evidence/`; the rest stays in its folder.

---

Not clean — two silent wrong-place regressions introduced by A (`e6652ee2`) on joined faces: marked Radial Holes jump onto another copy when coaxial cylinders fuse (6 of 7 coaxial join cases), and marked Centred Holes (`PickName::is_centred`) jump off their copy onto the joined face's bounding-box centre (3 of 4 join cases; the 4th fails as outside its named face). Both were reproduced in hidden windows of the trial (`a5bd0f4e`) against `main` (`34fa50b5`), where `main` fails honestly with a sentence.

Started Sat Dec 19 21:11:51 PST 2026. Finished Sat Dec 19 23:48:29 PST 2026. Times from `date`.
Trial worktree `/Users/edwardtan/git/solid-new/.worktrees/new/reviewS` at `a5bd0f4e` (`git status --short` empty).
`main` worktree `/Users/edwardtan/git/solid-new/.worktrees/new/reviewSm` at `34fa50b5` (`git status --short` empty).

---

## Findings (trial regressions over `main` and `mirrorframe1`)

Both findings share one root cause: `Mesh::joined_face` (`crates/engine/src/bindings.rs:354-359`) is consulted inside `Mesh::face_index` (`bindings.rs:363`) for every complete marked pick, including picks whose coordinates are measured relative to the **physical face's own extent** instead of `datum_frame`. On `main` and `mirrorframe1`, these cases fail honestly with `"… is gone"`. On the trial, `joined_face` maps the marked copy onto the fused multi-copy face, and the feature silently computes its position from the entire joined face's bounds.

### Finding 1 — Marked `RadialHole` silently moves onto another copy when coaxial cylinders fuse

`RadialHole::resolve` (`crates/engine/src/radial_hole.rs:286`) resolves `self.face` through `mesh.face_index`, then measures `from_end` from `frame.datum[0]` or `frame.datum[1]` — the axial limits of the physical face `i`. `CylinderFrame::for_pick` uses `datum_frame` only for orientation (`axis`, `zero`, `direction`), not axial bounds. When coaxial copies fuse into one cylinder (a Linear Pattern along the cylinder's axis with `spacing <= height`, or a Mirror across the cylinder's end cap with `Keep = true`), `frame.datum` spans all fused copies, so the radial hole silently jumps onto another copy with no warning or failure.

**Hidden window replay (`F1-radial-linz`, ⌀10 × 10 mm cylinder `z ∈ [0, 10]`, Linear Pattern Z `spacing = 20, count = 2`, ⌀2 Radial Hole placed on Copy 2 at `(5, 0, 25.023649)` via `Right` → `Fit` → click → `Hole`, then `Linear Pattern 1` `Spacing` changed `20 → 10`):**
- Hand expectation after `spacing = 10`: Copy 2 spans `z ∈ [10, 20]`, so 5.023649 mm from Copy 2's lower end is `(0, 0, 15.023649)` (`vol = 1539.538278`, `dv = -31.258049`).
- `main` (`34fa50b5`): tree button `Hole 1 (failed)`; status `'Selected Hole 1. Showing Linear Pattern 1. Hole 1: the side of Extrude 1, copy 2 of Linear Pattern 1 along Circle 1 is gone. Press Replace Reference, then click the new cylindrical face.'`; `vol = 1570.796327`, `dv = 0`.
- `trial` (`a5bd0f4e`): tree button `Hole 1`; status `'Selected Hole 1'` (no warning, no failure); `vol = 1539.538277`, `dv = -31.258050`, **`at = (0.000000, 0.000000, 5.023649)` — 10.000000 mm off, drilled through Copy 1**.

**Model probe (`findings-trial.tsv` vs `findings-main.tsv`, 7 coaxial cases, all exact; `main` fails honestly in all 7):**

| Case | Before (`at`) | Hand after join | Trial after join & reopen (no fault) | Error |
|---|---:|---:|---:|---:|
| `rad_linz_c2_u0_fuse` (2-copy Lin Z `20→10`, `upper=false`, `from_end=5`, Copy 2) | `(0, 0, 25.0)` | `(0, 0, 15.0)` | `(0, 0, 5.0)` | 10 mm off (on Copy 1) |
| `rad_linz_c2_u0_overlap` (2-copy Lin Z `20→8`, `upper=false`, `from_end=5`, Copy 2) | `(0, 0, 25.0)` | `(0, 0, 13.0)` | `(0, 0, 5.0)` | 8 mm off (on Copy 1) |
| `rad_linz_c3_c2_u0_fuse` (3-copy Lin Z `20→10`, `upper=false`, `from_end=5`, Copy 2) | `(0, 0, 25.0)` | `(0, 0, 15.0)` | `(0, 0, 5.0)` | 10 mm off (on Copy 1) |
| `rad_linz_c3_c2_u1_fuse` (3-copy Lin Z `20→10`, `upper=true`, `from_end=3`, Copy 2) | `(0, 0, 27.0)` | `(0, 0, 17.0)` | `(0, 0, 27.0)` | 10 mm off (on Copy 3) |
| `rad_mirror_endcap_u1_fuse` (Mirror `z=10`, `Keep: false→true`, `upper=true`, `from_end=3`) | `(0, 0, 13.0)` | `(0, 0, 13.0)` | `(0, 0, 3.0)` | 10 mm off (on Original) |
| `rad_mirror_endcap_u1_overlap` (Mirror `z=8`, `Keep: false→true`, `upper=true`, `from_end=3`) | `(0, 0, 9.0)` | `(0, 0, 9.0)` | `(0, 0, 3.0)` | 6 mm off (on Original) |
| `rad_mirror_endcap_u0_fuse` (control: outer end coincides with joined end) | `(0, 0, 17.0)` | `(0, 0, 17.0)` | `(0, 0, 17.0)` | 0 mm |

### Finding 2 — Marked Centred Hole (`PickName::is_centred`) silently moves off its copy onto the joined face's centre

`HolePlacement::centred` (`crates/engine/src/hole_placement.rs:174-180`, invoked by the panel's `Centre` button) keeps `fixed_to` on the copy's `PickName` and sets `location = PickLocation::Centre`. When the copy's face joins the other copies, `named_face_pick` → `named_face_index` → `face_index` → `joined_face` returns the joined face `i`, and `project_named_entry` (`crates/engine/src/bindings.rs:500-502`) computes `outer_rim_centre(i)` / `grid_centre(i)` over the entire joined face instead of the copy's face.

**Hidden window replay (`F2-centred-lin1d`, 100×100×10 plate + 10×10×10 boss at `(−20, −15)`, Linear Pattern X `spacing = 20, count = 3`, ⌀2 × 2 Hole placed on Copy 3 at `(20, −15, 20)` then `Centre` pressed, then `Linear Pattern 1` `Spacing` changed `20 → 10`):**
- Hand expectation after `spacing = 10`: Copy 3 spans `x ∈ [−5, +5]`, centred at `(0, −15, 19)` (`vol = 103000 − 2π = 102993.716815`).
- `main` (`34fa50b5`): tree button `Hole 1 (failed)`; status `'Selected Hole 1. Showing Linear Pattern 1. Hole 1: the end of Extrude 2, copy 3 of Linear Pattern 1 is gone. The saved pick needs a replacement. Press Use Pick, then click the new flat face'`; `vol = 103000.000000`, `dv = 0`.
- `trial` (`a5bd0f4e`): tree button `Hole 1`; status `'Selected Hole 1'` (no warning, no failure); `vol = 102993.716815`, `dv = -6.283185`, **`at = (−10.000000, −15.000000, 19.000000)` — 10.000000 mm off, drilled in the centre of Copy 2**.

**Model probe (`findings-trial.tsv` vs `findings-main.tsv`, 4 centred-Hole join cases; `main` fails honestly in all 4):**

| Case | Before (`at`) | Hand after join | Trial after join & reopen | Result |
|---|---:|---:|---:|---|
| `centred_mirror_fuse` (Mirror `x=−15`, `Keep: false→true`, Copy at `(−10, −15)`) | `(−10, −15, 19)` | `(−10, −15, 19)` | `(−15, −15, 19)` (no fault) | **5 mm off (on seam)** |
| `centred_mirror_overlap` (Mirror `x=−17`, `Keep: false→true`, Copy at `(−14, −15)`) | `(−14, −15, 19)` | `(−14, −15, 19)` | `(−17, −15, 19)` (no fault) | **3 mm off (on mirror plane)** |
| `centred_lin1d_c3_fuse` (Lin X `count=3`, `20→10`, Copy 3 at `(20, −15)`) | `(20, −15, 19)` | `(0, −15, 19)` | `(−10, −15, 19)` (no fault) | **10 mm off (on Copy 2)** |
| `centred_circ_c4_90to80` (Circ picked `count=4`, `90°→80°`, Copy 4 at `(15, −20)`) | `(15, −20, 19)` | `(11.299, −22.301, 19)` | Fails: `"The hole entry is outside its named face."` | Joined bbox centre misses arc |

*(Note: `PickName::offset()` in `bindings.rs:506-508` uses `grid_for_name(i)` likewise; normal captures on this build never write `offset` with `fixed_to`, only `anchor` or `centred`.)*

---

## 1. Hidden-window replays (Item 1)

26 hidden windows (13 `trial`, 13 `main`) in `win_replays.py`, plus 4 hidden windows (2 `trial`, 2 `main`) in `win_findings.py` above: **30 hidden windows total**, each started with `MAKEPAD_HIDE_WINDOWS=1`, private `SOLID_DATA_DIR` / `SOLID_LOCK_DIR`, stopped only via `solid-remote <pid> quit` (exit 0).

All 6 class replays built exact on the trial at hand volumes and centroids after edit, Undo, Redo, and save+reopen, while failing on `main` with untrue `"is gone"` sentences though the face was present:

1. **M1 (`M1-across-hole`)** — Plate + boss `(−20, −15)`, Mirror across boss side `x = −15`, `Keep = false`; ⌀2 × 2 Hole on copy top `(−10, −15, 20)`; edit: tick `Keep Original` on.
   - Hand: `made` / `undo` `vol = 101000 − 2π = 100993.716815`, `dv = −6.283185`, `at = (−10, −15, 19)`; `edit` / `redo` / `reopen` `vol = 102000 − 2π = 101993.716815`, `dv = −6.283185`, `at = (−10, −15, 19)`.
   - `trial`: `edit`, `redo`, `reopen` exact `101993.716815`, `dv = −6.283185`, `at = (−10.000000, −15.000000, 19.000000)`, status `'Selected Hole 1'`; `undo` `100993.716815` at `(−10, −15, 19)`.
   - `main`: `edit`, `redo`, `reopen` `vol = 102000.000000`, `dv = 0`, sentence: `"Hole 1: the end of Extrude 2, the copy of Mirror 1 is gone. The saved pick needs a replacement."` (UI status: `'Selected Hole 1. Showing Mirror 1. Hole 1: the end of Extrude 2, the copy of Mirror 1 is gone. The saved pick needs a replacement. Press Use Pick, then click the new flat face'`). `undo` recovers `100993.716815`.
2. **M2 (`M2-overlap-ext`)** — Plate + boss `(−20, −15)`, Mirror YZ `offset = −17`, `Keep = false`; Sketch (`Centre Rectangle` 2×2 snapped to `(−13, −15)`) + Extrude depth 2 (`dv = +8`); edit: tick `Keep Original` on (fused boss `16×10×10 = 1600 mm³`).
   - Hand: `made` / `undo` `vol = 101008`, `at = (−13, −15, 21)`; `edit` / `redo` / `reopen` `vol = 101608`, `dv = +8`, `at = (−13, −15, 21)`.
   - `trial`: `edit`, `redo`, `reopen` exact `101608.000000`, `dv = +8.000000`, `at = (−13.000000, −15.000000, 21.000000)`, status `'Selected Union 2'`; `undo` `101008.000000`.
   - `main`: `edit`, `redo`, `reopen` `vol = 101600.000000`, `dv = 0`, sentence: `"Sketch 3: the end of Extrude 2, the copy of Mirror 1 is gone. Pick a flat face."` (plus `Extrude 3 waits for Sketch 3…` and `Union 2: its tool Extrude 3 failed`). `undo` recovers `101008.000000`.
3. **M3 (`M3-whole-hole`)** — Standalone 10×10×20 boss `(−20, −15)`, Whole-body Mirror YZ `offset = −15`, `Keep = false`; ⌀2 × 2 Hole on copy top `(−10, −15, 20)`; edit: tick `Keep Original` on.
   - Hand: `made` / `undo` `vol = 2000 − 2π = 1993.716815`; `edit` / `redo` / `reopen` `vol = 4000 − 2π = 3993.716815`, `dv = −6.283185`, `at = (−10, −15, 19)`.
   - `trial`: `edit`, `redo`, `reopen` exact `3993.716815`, `dv = −6.283185`, `at = (−10.000000, −15.000000, 19.000000)`, status `'Selected Hole 1'`; `undo` `1993.716815`.
   - `main`: `edit`, `redo`, `reopen` `vol = 4000.000000`, `dv = 0`, sentence: `"Hole 1: the end of Extrude 1, the copy of Mirror 1 is gone. The saved pick needs a replacement."`.
4. **C1 (`C1-picked-hole`)** — Plate + ⌀10 post + boss `(−20, −15)`, Circular Pattern (picked post axis) `Angle = 90°, Count = 4`; ⌀2 × 2 Hole on Copy 4 at `(15, −20, 20)`; edit: `Angle 90 → 80`.
   - Hand: Copy 4 at 80° is `(-20 cos 80° + 15 sin 80°, -20 sin 80° - 15 cos 80°, 19) = (11.299153, −22.300878, 19)`; stock at 80° `104736.735431`, minus `2π` = `104730.452246`. At 90°: `100000 + 250π + 4000 − 2π = 104779.114978` at `(15, −20, 19)`.
   - `trial`: `edit`, `redo`, `reopen` exact `104730.452246`, `dv = −6.283185`, `at = (11.299153, −22.300878, 19.000000)`, status `'Selected Hole 1'`; `undo` `104779.114978` at `(15, −20, 19)`.
   - `main`: `edit`, `redo`, `reopen` `vol = 104736.735431`, `dv = 0`, sentence: `"Hole 1: the end of Extrude 3, copy 4 of Circular Pattern 1 is gone. The saved pick needs a replacement."`.
5. **C2 (`C2-origin-ext`)** — Plate + boss `(−20, −15)`, Circular Pattern (Z origin) `Angle = 45°, Count = 2`; Sketch (`Centre Rectangle` 2×2 snapped to `(−3, −24)` on Copy 2 at 45°) + Extrude depth 2 (`dv = +8`); edit: `Count 2 → 3` (Copy 2 rotates by `−22.5°`).
   - Hand: rotating `(−3, −24)` by `−22.5°` gives `(−3 cos 22.5° − 24 sin 22.5°, 3 sin 22.5° − 24 cos 22.5°, 21) = (−11.956041, −21.025058, 21)`; stock `102828.396333` + `8` = `102836.396333`.
   - `trial`: `edit`, `redo`, `reopen` exact `102836.396333`, `dv = +8.000000`, `at = (−11.956041, −21.025058, 21.000000)`, status `'Selected Union 2'`; `undo` `102008.000000` at `(−3, −24, 21)`.
   - `main`: `edit`, `redo`, `reopen` `vol = 102828.396333`, `dv = 0`, sentence: `"Sketch 3: the end of Extrude 2, copy 2 of Circular Pattern 1 is gone. Pick a flat face."`.
6. **C3 (`C3-picked-cut`)** — Plate + ⌀10 post + boss `(−20, −15)`, Circular Pattern (picked post axis) `Angle = 60°, Count = 3`; Sketch (`Centre Rectangle` 2×2 snapped to `(−9, −22)` on Copy 2 at 30°) + Extrude Cut depth 2 (`dv = −8`); edit: `Angle 60 → 45` (Copy 2 rotates by `−7.5°`).
   - Hand: rotating `(−9, −22)` by `−7.5°` gives `(−9 cos 7.5° − 22 sin 7.5°, 9 sin 7.5° − 22 cos 7.5°, 19) = (−11.794580, −20.637051, 19)`; stock `103613.794496` − `8` = `103605.794496`.
   - `trial`: `edit`, `redo`, `reopen` exact `103605.794496`, `dv = −8.000000`, `at = (−11.794580, −20.637051, 19.000000)`, status `'Selected Cut 1'`; `undo` `103777.398163` at `(−9, −22, 19)`.
   - `main`: `edit`, `redo`, `reopen` `vol = 103613.794496`, `dv = 0`, sentence: `"Sketch 4: the end of Extrude 3, copy 2 of Circular Pattern 1 is gone. Pick a flat face."`.
7. **B in a hidden window (`B-mirror`)** — Plate + boss `(−20, −15)`, Mirror YZ `offset = 0`, `Keep = true`; Sketch + Extrude on copy top `(20, −15, 20)`; select `Mirror 1` → `Delete` → `Delete Mirror 1 only`.
   - `trial`: tree labels `'Sketch 3 (failed)'`, `'Extrude 3 (waiting for Sketch 3)'`; status on Sketch 3: `'Selected Sketch 3. Sketch 3: the end of Extrude 2, a copy of Mirror 1 (removed) is gone. Pick a flat face. Press Use Pick, then click the new flat face. Union 2 and Sketch 3 failed. Showing Union 1. 1 feature waits for them'`; status on Extrude 3: `'Selected Extrude 3. Extrude 3 waits for Sketch 3, which failed: the end of Extrude 2, a copy of Mirror 1 (removed) is gone. Pick a flat face. Union 2 and Sketch 3 failed. Showing Union 1. 1 feature waits for them'`; `vol = 101000.000000`.
   - `main`: same tree labels; status on Sketch 3: `'Selected Sketch 3. Sketch 3: the end of Extrude 2 is gone. Pick a flat face. Press Use Pick, then click the new flat face. Union 2 and Sketch 3 failed. Showing Union 1. 1 feature waits for them'`; `vol = 101000.000000`.

---

## 2. Take-outs (Item 2)

Each taken out alone in `reviewS` while nothing else ran, run in release/offline at 4 threads, then restored with `git checkout -- <file>`:

1. **A out** (`reduced.insert(f.clone(), base.clone());` removed in `crates/engine/src/exact/names.rs:307`):
   - Exit 101, 0 passed, 2 failed (`copy_frames`), 0.33 s:
   - `joined::keep_joins_the_marked_top_to_the_original` panicked at `crates/model/tests/copy_frames/joined.rs:79:9`:
     `Sketch at [-10.0, -15.0, 20.0]: [Some("Sketch 3: the end of Extrude 2, the copy of Mirror 1 is gone. Pick a flat face.")]`
   - `joined::changing_the_sweep_or_count_joins_consecutive_tops` panicked at `crates/model/tests/copy_frames/joined.rs:79:9`:
     `Sketch at [-15.436230849243554, -19.66526829638644, 20.0]: [Some("Sketch 4: the end of Extrude 3, copy 2 of Circular Pattern 1 is gone. Pick a flat face.")]`
2. **B out** (removed-repeat `.or_else(...)` removed in `crates/model/src/document.rs:781-787`):
   - `copy_frames`: Exit 101, 0 passed, 1 failed, 0.04 s:
     `joined::deleting_a_marked_repeat_names_it_but_does_not_retarget_the_pick` panicked at `crates/model/tests/copy_frames/joined.rs:306:13`:
     `assertion left == right failed` — `left: Some("Sketch 3: the end of Extrude 2 is gone. Pick a flat face.")`, `right: Some("Sketch 3: the end of Extrude 2, a copy of Mirror 1 (removed) is gone. Pick a flat face.")`
   - `removealone1`: Exit 101, 0 passed, 1 failed, 0.05 s:
     `controls_copy_unqualified_and_recessed_shell` panicked at `crates/model/tests/removealone1.rs:1143:13`:
     `ctrl_copy/Boss/Linear2D/Hole: got ["Hole 1: the end of Extrude 2 is gone. The saved pick needs a replacement."], expected "Hole 1: the end of Extrude 2, a copy of Linear Pattern 1 (removed) is gone. The saved pick needs a replacement."`
3. **`SketchHoles` descent out** (`Self::SketchHoles(_holes) => {}` at `crates/engine/src/names/frames.rs:230`):
   - Exit 101, 0 passed, 1 failed, 0.00 s:
   - `names::frames::copy_path_before_sketch_holes_resolve_their_entries` panicked at `crates/engine/src/names/frames.rs:333:5`:
     `assertion left == right failed: SketchHoles lost the stock's repeat path` — `left: []`, `right: [2]`
4. **Restored together:** `git status --short` empty; all three suites re-run and passed (`copy_path_before_sketch_holes_resolve_their_entries`: 1 passed; `copy_frames::joined::*`: 3 passed in 29.09 s; `removealone1::controls_copy_unqualified_and_recessed_shell`: 1 passed in 0.60 s).

---

## 3. One step to the side (Item 3)

Run with `cs-probe` compiled against both `reviewS` (trial) and `reviewSm` (`main`):

- **Linear Pattern (1D & 2D) and Nested Repeats (`linear-nested-trial.tsv` vs `linear-nested-main.tsv`):** 380 states (5 rows × edit/reopen/undo/redo across 1D fuse `pitch=10` & overlap `pitch=8` on copies 2–3; 2D grid `10×10` fuse, `8×8` overlap, `10×20` X-only fuse on 3 copies; nested Mirror-of-Linear inner/outer/both join, Linear-of-Mirror inner/both join, Mirror-of-Circular inner join).
  - Trial: **335 / 380 OK**, 45 failed; `main`: **95 / 380 OK**, 285 failed; **0 regressions, 240 improvements**.
  - All 335 OK cells built exact at hand volumes and centroids, round-tripped byte-for-byte, and undid byte-for-byte.
  - All 45 trial failures are `lin2d_fusex_only` (2 of 4 grid copies fuse per row; `main` fails identically — see "`main` has it too").
- **Exactly one (`exactone-trial.tsv` vs `exactone-main.tsv`):** 23 rows per build.
  - API guards: `set_pattern(spacing = 0)` and `1e-9` both return `false`; `set_pattern(angle = 720)` returns `false`; `angle = 360` distributes evenly at `360 / count` without coinciding.
  - `circ_near360` (`359.99°`, `359.9999°`, `359.999999°`, `count = 3`, copy 3 coincides with copy 1 while copy 2 stands apart): fails cleanly (`"copy 3 of Circular Pattern 1 is gone"`) on both trial and `main` (9/9 rows).
  - `split_two_joined_faces` (grooved standalone boss with two coplanar top pieces; Mirror `Keep: false → true` joins both pieces, so one contributor maps to two joined faces → `joined_faces` stores `None`): fails cleanly (`"is gone"`) on both trial and `main` across all 5 row kinds (5/5 rows); never silently picks one piece.
  - `mirror_symmetry` and `mirror_sym_offcenter` (Mirror moved to boss symmetry plane `x = −20` with `Keep = true`; pick made on copy 1 at `(18, −15)`): trial resolves copy 1's unique contributor to the single face and places material at `(−22, −15)` (the exact reflected image of `(−18, −15)` across `x = −20`); `main` fails as gone (7/7 rows).
- **Priority (`priority-trial.tsv`):** **70 / 70 OK** across all 5 row kinds.
  - Circular cycle: `90° (apart) → 80° (join) → 120° (part) → 70° (join) → Undo ×3 (bytes equal to made) → Redo ×3 → Reopen`: 50/50 exact at hand volumes and centroids.
  - Mirror cycle: `x=−15 Keep=false → Keep=true (join) → Keep=false (part) → x=0 Keep=true (part) → x=−17 Keep=true (overlap join)`: 20/20 exact at hand volumes and centroids.
- **Damaged marks on joined faces (`damaged-trial.tsv`):** **45 / 45 OK**.
  - Single joined Mirror (`fixed_to: [6]`): 5 damages (`[6, 999]`, `[999]`, `[6, 6]`, `[]`, `["1"]`) × 5 row kinds = 25/25 (Plane refused as damaged; Sketch/Hole/Extrude/Cut open with unreadable-name notice, drop `fixed_to`, stay at saved plane/point, never jump).
  - Nested 2-repeat joined face (`fixed_to: [6, 7]`): reversed `[7, 6]` valid with no notice at exact hand place (5/5); cut to `[6]`, cut to `[7]`, foreign `[6, 7, 999]` × 5 row kinds = 15/15 (Plane refused; Sketch/Hole/Extrude/Cut open with unreadable-name notice and drop `fixed_to`).
- **Law F (N-510, `lawf-trial.tsv` vs `lawf-main.tsv`):** **32 / 32 `main`-saved documents** (Mirror apart/joined/became-joined, Circular joined/became-joined, Linear 1D/2D joined, legacy deleted Mirror, across all 5 row kinds): 32/32 open with zero notices, save byte-for-byte identical to `main`, and produce identical exactness, volumes, centres, and failure sentences word for word.
- **B's sentence (`b-trial.tsv` vs `b-main.tsv`):** **131 rows** across Mirror, Linear 1D, Linear 2D, Circular, and Nested (5 marked row kinds + unmarked Fillet & Shell):
  - All 40 marked `delete_alone` and `delete_reopen` cells + nested `del_outer` name `"a copy of <Repeat> (removed)"` (e.g., nested `del_outer`: `"Sketch 3: the end of Extrude 2, copy 2 of Linear Pattern 1, a copy of Mirror 1 (removed) is gone. Pick a flat face."`); reopen saves byte-for-byte.
  - All 8 unmarked `Fillet`/`Shell` `delete_alone` cells, all 20 `suppress` (keeps live repeat name, never `(removed)`), 20 `resume`, 20 `undo_delete` (`bytes_eq = true`), 20 `delete_with_deps`, and nested `del_inner`/`del_both` refusals match `main` word for word (90/90 identical).
- **Other doors (`doors-trial.tsv`, `doors-main.tsv`, `findings-trial.tsv`):**
  - `SketchHoles` (2-circle Sketch Cut and 2-point `hole_at_sketch_points` on mirrored copy top joining via `Keep = true`): both build exact at `(−10, −15, 19)`, `dv = −4π = −12.566371` (`main` fails as gone).
  - Hollow `HoleToNext` (side-open 2 mm shelled boss mirrored `Keep: false → true`): builds exact at `(−10, −15, 19)`, `dv = −2π = −6.283185` (`main` fails as gone).
  - Side-face joins (Mirror `x=−15` and Linear 1D `spacing 20 → 10`, picking side face `y = −10` which fuses into a single 20×10 / 30×10 side face): 10/10 (`Sketch`, `Hole`, `Plane`, `Extrude`, `Cut` × 2 repeats) build exact at hand places (`main` fails 10/10).
  - `Up to Face` (unmarked): unchanged from `main` (fails as gone on join).
  - **`RadialHole` (coaxial joins) and Centred `Hole` (`is_centred`)**: **Findings 1 and 2 above**.

---

## 4. Changelog against the build (Item 4)

Read `CHANGELOG.md:725-748` (`Sketches, Holes and Planes on copies` and `Still open`):
- Paragraph sentences:
  - *"Pick a distinct face on a mirrored or patterned copy for a sketch, Hole or Plane. The row follows the copy when you edit the repeat and stays on it when you change Keep original."* — True for anchored Holes, Sketches, and Planes.
  - *"If the edit joins that face to the others, Solid can still find the copy you picked."* — **False as written without qualification due to Findings 1 and 2**: a Radial Hole on a coaxial fused cylinder and a Centred Hole on a joined flat face silently jump off the picked copy.
  - *"If you delete the repeat, the failed row names the removed repeat (decision N-554)."* — True (verified in window and 131 model rows).
  - *"Files with these copy references need a version of Solid that reads file version 46."* — True (`"version": 46` written on marked docs; `main` v45 unchanged for unmarked docs).
- First `Still open` bullet (earlier-version rows): consistent with Law F (32/32 verified).
- Second `Still open` bullet (already-joined face & 6-boss example): verified on both `main` and `trial` (`changelog-trial.tsv` / `changelog-main.tsv`):
  - 6 bosses centred on Z, first boss at `(−20, −15)`, span `30°`: last boss at `(−9.820508, −22.990381)`, 2 mm³ Extrude stored unmarked (`fixed_to` absent), `vol = 102662.305031`, `at = (−9.820508, −22.990381, 21.000000)`.
  - Span changed `30° → 90°`: last boss moves to `(15.000000, −20.000000)`; Extrude stays at `(−9.820508, −22.990381, 21.000000)`, `vol = 105015.572396`, `dv = 2.000000`, `exact = true`, zero faults on both builds. Every figure in the changelog matches to the printed precision.

---

## 5. Merged regions (Item 5)

Compared trial `a5bd0f4e` against merge-base `500f7abe`, `main` (`34fa50b5`), and `mirrorfuse1` (`81a1dbb8`):
- `crates/engine/src/display.rs`: `main` edits `display_vertices` (`line 186`) and `facet_shortfall` (`lines 204-443`); `mirrorfuse1` adds `joined_faces:Default::default(),` in `Mesh` initialisation (`line 87`). Exact union, ~100 lines apart, do not meet.
- `crates/engine/src/exact.rs`: `main` adds `pub(crate) use recipe::supported_length;` (`line 17`); `mirrorfuse1` changes `face_origins` → `face_origins_with_copies` (`lines 228-235`) and populates `mesh.joined_faces` (`lines 388-395`). Exact union, >200 lines apart, do not meet.
- `crates/engine/src/lib.rs`: `main` adds `mod finish_spread;` (`line 23`); `mirrorfuse1` (with `mirrorframe1`) updates `item_frames` and adds `joined_faces` on `struct Mesh` (`lines 354-357`). Exact union, >320 lines apart, do not meet.
- `CHANGELOG.md`: `main` added `Measurements on approximate bodies (N-412)` and its Still open bullets above `v0.34.5`; `mirrorfuse1` added `Sketches, Holes and Planes on copies` and its Still open bullets right above `v0.34.5`. Clean union, no conflict.

---

## 6. `main` has it too (apart)

- **Subset merges of a repeat (`lin2d_fusex_only`, 45 cells; `circ_near360`, 9 cells):** where only a subset of a repeat's copies fuse into one face (`common_surface` requires all copies), the merged face gets no common name and marked rows fail as `"is gone"`. Both `main` and trial behave identically (same class as the 540 untrue failures left open in N-579).
- **Split-joined faces (`split_two_joined_faces`, 5 cells):** when one copy contributes to two separate joined physical faces, both `main` and trial fail as `"is gone"`.
- **Picks made on an already-joined face** (6-boss 30°→90° example): unmarked fixed-coordinate Extrude stays at `(−9.82, −22.99)` with no warning on both `main` and trial (queued on `fuseplace1` / law M).
- **`Up to Face` (unmarked)** on a copy face that joins: fails as `"is gone"` on both `main` and trial.

---

## 7. Runs (Item 6)

All on trial `a5bd0f4e`, release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one run at a time:

| Run | Start (PST) | End (PST) | Exit | Passed | Failed | Ignored | Seconds |
|---|---|---|---:|---:|---:|---:|---:|
| `solid-engine` whole crate | 22:01:28 | 22:07:46 | 0 | 490 | 0 | 0 | 378 |
| Seven app source guards | 22:08:23 | 22:10:08 | 0 | 44 | 0 | 0 | 105 |
| `solid` `patterns::` | 22:10:27 | 22:12:49 | 0 | 68 | 0 | 0 | 142 |
| `tools/gate/volumes.sh` | 22:13:20 | 22:16:10 | 0 | 39 bodies | 0 | 0 | 170 |
| `tools/gate/demos.sh` (`v0.11`, `v0.20`, `v0.24`, `v0.34`) | 22:16:35 | 22:19:46 | 0 | 4 demos | 0 | 0 | 191 |
| `solid-model` whole crate (`--no-fail-fast`) | 22:20:13 | 23:47:38 | 0 | 934 | 0 | 4 | 5245 |

`exact_profiles` passed on the first try inside `solid-model`; no standalone rerun was needed.

---

## 8. Probes not run

- App's whole test crate and the other demo scripts (explicitly out of scope per brief item 6).
- Hidden-window replays of `Plane` creation/reopen, Linear/Nested joins, or `RadialHole` across Mirror end cap (probed in `cs-probe`, not windows; `RadialHole` on Linear Z and Centred `Hole` on Linear X were reproduced in hidden windows).
- Full 34,760-state recount of `mirrorfuse1-round1-evidence/stage2_*.tsv.gz` (already recounted in N-579; not unpacked).
- Holes positioned by two edge distances (`at_edge_distances`) on a joined face, or hand-edited files combining `fixed_to` with `offset` (`PickLocation::Offset`).
- `LinearEdge` and `LinearCylinder` pattern variants joining faces (only axis-aligned `Linear`, `LinearGrid`, `Circular`, `CircularPick`, and `Mirror` were probed).

