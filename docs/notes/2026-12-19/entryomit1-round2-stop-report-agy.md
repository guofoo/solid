# entryomit1 round 2 (N-485): the agy engineer's hand-back, a stop on its tables

Handed back on 2026-12-19 at 02:45; saved here at once. Kept as it came.

---

Stopped before editing source (no file under `crates/model/src` or `app/src` changed): both Phase 1 go-on conditions failed on measurement (`round2_orders.tsv` and `round2_free.tsv`).

Started: `Sat Dec 19 02:21:26 PST 2026`. Stopped: `Sat Dec 19 02:44:33 PST 2026`.
Branch: `entryomit1` at `95290bca` (unchanged; base `9b8bf8aa`).
Report folder: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/`.

---

## 1. Summaries of the three measurement tables and go-on conditions

### Table 1: `round2_orders.tsv` — **STOP CONDITION TRIGGERED**

Go-on condition: *"Go on if the false failure at rest occurs only in orders where an answer asked with the older left-out set is taken after the history. Stop with the table if it occurs in any other order."*

- **Used sketches (`WalkUp used`, `Transitive used`) — go-on holds for used sketches:**
  - `NestedRaw -> Display -> History`: clean (`None`, `300.000` / `192.000`).
  - `Display -> NestedRaw -> History`: clean (`None`, `300.000` / `192.000`).
  - `Display -> History -> NestedRaw`: **false failure** (`"Sketch 1: Box 1 edge (front / right) is gone."` / `"Sketch 2: Extrude 1 edge (Line 3 / end) is gone."`, while Extrude builds `300.000` / `192.000`; cleared by `Edit Sketch` or `next rebuild`).
  - `Display -> Hist1 -> NestedRaw -> Hist2`:
    - `WalkUp used` (`hist1_roots=[3]`, Extrude 1's history before `NestedRaw`): **false failure** (`"is gone"`, `300.000`; cleared by `Edit Sketch` or `next rebuild`).
    - `Transitive used` (`hist1_roots=[3]`, Extrude 1's history before `NestedRaw`, Extrude 2's history `[5]` after `NestedRaw`): clean (`None`, `192.000`), because the owning part's history arrived after `NestedRaw` and cleared `self.failures[sk]`.
  - `... -> NestedOmit`: clean (`None`, `300.000` / `192.000`).
  - **50× unordered (`95290bca`):** `WalkUp_used`: **2/50** false failures (0/50 in first run, 2/50 in second run); `Transitive_used`: **14/50** false failures (11/50 in first run, 14/50 in second run).
- **Free sketches (`WalkUp free`, `Transitive free`) — STOP CONDITION TRIGGERED:**
  - **Every** order without a later `NestedOmit` ends at rest with `"is gone"`, **including orders where `NestedRaw` is taken BEFORE the history** (`NestedRaw -> Display -> History` and `Display -> NestedRaw -> History`), as well as `Display -> History -> NestedRaw` and `Display -> Hist1 -> NestedRaw -> Hist2` (`WalkUp free`: 3/3 pre-omit orders fail; `Transitive free`: 4/4 pre-omit orders fail). Only after `Edit Sketch` or `next rebuild` (`NestedOmit`) does the failure clear.

### Table 2: `round2_free.tsv` — **STOP CONDITION TRIGGERED**

Go-on condition: *"Go on if the only cells that are wrong are those where a feature on the walked-up stock failed and cannot pass its stock on. Stop if a cell that is right today would change, or if the sentence is made in `crates/engine` and cannot be put right from the app's readers: the engine is not this round's."*

Across the 19 routes `on` + `TransitiveWalkUp on` + 2 `!can_pass` routes (22 `on` cells total) and 19 `off` cells (all 19 `off` cells are clean `None`):
- **5 `on` cells are clean (`None`) today:** `MirrorOnPlane`, `SketchOnFace`, `PlaneFromFaceStock`, `PlaneFromFaceFrame`, `PlaneMidwaySecondFace` — solely because those 5 documents contain a `reference_plane` or `sketch_attachment`, which triggers `restored_support` in `app/src/replies.rs:178` and re-runs `nested_builds` with `omitted`.
- **15 `on` cells where the failing feature CAN pass its stock on (`can_pass == true`, omitted in `history.omitted`) are WRONG at rest today:**
  - **13 say `Sketch N (failed) | ... is gone.`:** `CombineBase`, `CombineTool`, `CombineUpToFace`, `PatternWholeSource`, `MirrorSource`, `FollowedEdgeUpstream`, `FollowedEdgeWalkUp`, `RevolveSketchInput`, `SweepPathInput`, `LoftSectionInput`, `RibSketchInput`, `HoleSketchInput`, `TransitiveWalkUp`.
  - **2 say `Sketch 1 (waiting for Fillet 1 / Hole 1)`:** `ModifierSource` (`failed_input = Fillet 1(2)`, omitted `[2]`), `PatternFeatureSeed` (`failed_input = Hole 1(2)`, omitted `[2, 3]`) — falsely waiting on an omitted pass-through feature!
- **Only 2 `on` cells are non-passing (`!can_pass`):** `NonPassingIntersectWalkUp` (`eval_inputs_supports=[1]`, `walked_up_stock=[4]`) and `NonPassingIntersectWithFilletWalkUp` (`eval_inputs_supports=[1]`, `walked_up_stock=[5]`), both currently saying `Sketch 1 (failed) | Sketch 1: Box 1 edge (front / right) is gone.` with `failed_input = None`.

### Table 3: `round2_readers.tsv`

Catalogued all 20 reader groups of sketch supports in `app/src/`:
- **Takes helper (5):** `State::evaluated_inputs` (`app/src/combine.rs:264`, the sole `app/src` caller of `Document::support_ids`), its three downstream consumers (`State::failed_input` `combine.rs:274-275`, `State::input_being_built` `combine.rs:288,295`, `State::nested_bodies` `failed_inputs` `combine.rs:755`), `projection_bodies`/`sketch_projection_query` (`combine.rs:759,808`, already uses `Document::projection_stock`), plus `app/src/replies.rs:198` (late-nested guard for Law V (f)).
- **Keeps stored author / boolean / face-attachment (15):** `entry_projection_changed` (`combine.rs:863,869`, keys `ProjectionStock.owner` against `part_recipe` stored author while `sketch_projection_query` already walks up), `restored_support` (`replies.rs:178`), face-attachment / repair-view readers (`state.rs:271-307`, `actions.rs:394`, `finish/hole_points.rs:24`, `commands/repair.rs:171,269`), boolean presence checks (`combine.rs:65,507,767,790,840`, `features.rs:187,201,270,302`, `editor_entry.rs:67,167,174,398-399`, `edit_gate.rs:121,128`, `refresh.rs:690,824,996,1111,1153`), and local `part_curves` lookup (`part_sketch.rs:168,504`).

---

## 2. What (1) and (2) actually are, against your guess

- **(1) The late answer (used sketches) — your guess was right for used sketches:**
  - For any sketch covered by an installed history (`self.s.history_covers(id)`), the false failure occurs **only** when a pre-recovery `nested_builds` reply (`omitted = {}`) arrives after the owning part's history installs. Because `OnPlane` returns `Ok(mesh)` with `mesh.sketch_error = Some("... is gone.")`, `app/src/replies.rs:198` (`if result.is_err() && self.s.history_covers(id) || self.s.history.row(id).is_some()`) lets it through to `accept_sketch_projection`, which calls `record_failure(id, e)`. Checking `result.is_err() || result.as_ref().is_ok_and(|m| m.sketch_error.is_some())` on `self.s.history_covers(id)` fixes (1) for all used sketches without changing any `jobs_at_opening` count.
- **(2) The free sketch — your guess was only half of it:**
  - For the 2 **`!can_pass`** cells (`NonPassingIntersectWalkUp`, `NonPassingIntersectWithFilletWalkUp`), your guess is exact: `evaluated_inputs` (`app/src/combine.rs:264`) reads `Document::support_ids` (`[1]` = `Box 1`), so `failed_input` never meets `Intersect 1` (`4`) or `Fillet 1` (`5`). Wiring `evaluated_inputs` to the walked-up stock (`projection_stock`) makes `failed_input` return `Intersect 1` and changes the tree sentence from `"is gone"` to `"Sketch 1 (waiting for Intersect 1)"` / `"Sketch 1 waits for Intersect 1, which failed: ..."`.
  - **However, for the 15 `can_pass` (omitted) free-sketch cells**, `evaluated_inputs` is NOT the cause:
    - 12 of the 13 `"is gone"` free-sketch cells ALREADY have `eval_inputs_supports == walked_up_stock`. They sit at `"is gone"` in **every** delivery order because no history owns a free sketch, their initial `nested_builds` ran with `omitted = {}`, and `app/src/replies.rs:178` (`restored_support`) only re-asks `nested_builds` for `reference_plane` and `sketch_attachment` — never for projected-edge sketches.
    - Wiring `evaluated_inputs` to `projection_stock` alone turns `FollowedEdgeWalkUp on` (`free`) from `"Sketch 1 (failed) | ... is gone."` into `"Sketch 1 (waiting for Fillet 1)"` (still a false failure at rest, waiting on an omitted `Fillet 1`, matching the 2 existing false waits on `ModifierSource on` and `PatternFeatureSeed on` because omitted features keep their entries in `self.failures`).
  - **Decision needed from the architect before editing:**
    1. Should this round fix **only** (a) `replies.rs:198` (`sketch_error` guard for `history_covers`, fixing all used sketches in every order) and (b) `evaluated_inputs` using `projection_stock` (fixing `!can_pass` free sketches), leaving the 15 `can_pass` free-sketch cells at rest for a later round / Stage 3? (Note: in that case `FollowedEdgeWalkUp on` `free` shifts from `"is gone"` to `"waiting for Fillet 1"` while `ModifierSource`/`PatternFeatureSeed` already say `"waiting for Fillet 1 / Hole 1"`.)
    2. Or should `restored_support` (`app/src/replies.rs:178`) also re-run `nested_builds` after recovery for **free** projected-edge sketches only (`self.s.doc.parent_of(i.id).is_none() && self.s.doc.has_projected_part_references(i.id)`) — which clears all 15 `can_pass` free-sketch false failures at rest (and leaves all 42 `jobs_at_opening` cells untouched, since every sketch in `jobs_at_opening` is used by a feature)?

---

## 3. Hidden-window count before (`95290bca`)

Ran 10 independent hidden windows (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, private `SOLID_DATA_DIR`/`SOLID_LOCK_DIR`, each ended with `solid-remote <pid> quit`, confirmed `NO_SOLID_RUNNING`) opening `walkup-window.solid` (width 60, failing `Fillet 1` on `Box 1`, `Extrude 1` on `Sketch 1`), waiting for `Fillet 1 (failed)` and no `"checking"`/`"building"`, then clicking `Sketch 1` once without opening Edit Sketch (`round2_window_before.txt`, `02:44:03–02:44:09 PST`, exit 0):

- **Before (`95290bca`):** **`7/10`** say `"is gone"` (`Sketch 1 (failed)`, `"Selected Sketch 1. Sketch 1: Box 1 edge (front / right) is gone. Press Edit Sketch, click the lost curve, then press Delete to remove it..."`) while `Extrude 1` is built (`ext_row=['Extrude 1']`); **`3/10`** (trials 5, 6, 10) are clean (`Sketch 1`).
- **After:** not run (stopped before editing source).

---

## 4. Repair, commits, tests, take-outs, and runs

- **Repair / commits / take-outs:** none made (stopped at Phase 1 go-on gates).
- **Runs executed (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, release):**
  - Temporary probe `editor_entry::tests::round2_probe::` (both `measure_round2_orders` and `measure_round2_free`, `r2-measure.txt`, `02:26:22–02:27:32 PST`): exit `0`, `2 passed, 0 failed, 0 ignored`, `54.63s`.
  - Refined `measure_round2_orders` (`r2-orders-run.txt`, `02:29:13–02:30:13 PST`): exit `0`, `1 passed, 0 failed, 0 ignored`, `60s` (probe deleted and `app/src/editor_entry/tests.rs` restored immediately after).
  - 10 hidden-window trials on `95290bca` (`win_probe.py`, `round2_window_before.txt`, `02:44:03–02:44:09 PST`): exit `0`, `10/10` windows launched and quit cleanly (`7/10` `"is gone"`).
- **Not run (stopped before repair):** `editor_entry:: refresh:: combine:: history::`, the 7 source guards, `projection_history`, `tools/gate/demos.sh`, after-repair hidden windows, and take-outs.

---

## 5. Git state

`git log --oneline 9b8bf8aa..HEAD`:
```
95290bca (HEAD -> entryomit1) entryomit1: check history.row(sk) before opening in walkup app cell
82eeca64 entryomit1: changelog entry for Law V walked-up followed stocks
9d252450 entryomit1: resolve followed-edge stock in one helper for projection and history (Law V)
51a47d13 entryomit1: constrain rectangle curves and use all-edge fillet in walk-up tests
b2623cd5 entryomit1: add Law V tests for walked-up followed stocks (red before repair)
```

`git status --short`: *(empty)*

