# `copysolo1`, stage 2: the engineer's report (agy), 2026-12-23

Saved by the architect from the engineer's folder as written (`report2.md`; the agy engineer of `copysolo1`, resumed in its own conversation, 2026-12-23 03:34 to 06:19; branch `copysolo1`, head `061b59fc`). Its stage 2 tables and logs are beside this file in `copysolo1-stage2-evidence/tables/` (files over 150 kB as `.gz`; empty error files left out). Paths in the report are the engineer's folder on this machine. Nothing here is checked by the architect yet: decision N-743 is the reading.

---

Law S with rule 2 holds on all tables: **yes** (0 lost from `main`, 0 silently elsewhere on separate-at-made faces, 0 differing from `main` on joined-at-made faces, and all Stage 1 rule-2 losses repaired exact at hand); **item 5 (the window, rule 5) is in** and tested green.

---

## 0. Join `main`

- Merged `main` (`d16d779c2`, holding law M and the sharp Shell corner) into `copysolo1` via `git merge main` on Wed Dec 23 03:36:35 PST 2026: merge commit `3272ca0b4` (*Merge branch 'main' into copysolo1*).
- **Conflicts**: none (clean automatic merge; 0 conflicts).

---

## 1. Rule 2 in the recipe of the instance alone

Implemented in commit `dc6589a60` (*Law S rule 2: replay whole-body tools and keep instance edges/openings in solo build*), plus commit `d14a728d4` (*Law S: preserve split joined face pieces by matching piece borders*, found by the generated `Later(Union, ThroughBoth)` class cell when a Union bar splits a joined cap into two strips).

### How the whole body's tools reach the instance's recipe

- **`WholeTools` recorded during the whole-body exact build (`crates/engine/src/exact.rs`, `exact/recipe.rs`, `lib.rs`)**:
  - `Exact::build` collects a `WholeTools` record alongside the normal whole-body B-rep build at **zero extra kernel cost** and stores it on `Mesh::whole_tools: Option<Arc<WholeTools>>` (populated only when the tree contains repeats or tools).
  - For **drills** (`Solid::Hole`, `Solid::Holes`, `Solid::HoleToNext`, `Solid::RadialHole`), `exact/recipe.rs` lowers the whole-body drill cutters in `exact/drill.rs` (where entry-on-material and depth-to-next checks are already performed against the whole body) and records the placed cutter `Vec<Solid>` keyed by `(drill_step_id, tool_index)` in `WholeTools::drills`.
  - For **ribs** (`Solid::Rib`), the whole-body placed rib prism `Solid` (bounded by the whole body's pocket walls) is recorded in `WholeTools::ribs`.
  - For **edge finishes** (`Solid::Fillet`, `Solid::Chamfer`), the resolved whole-body edge polylines (sampled 3D chords of each finished edge) are recorded in `WholeTools::finishes`.
  - For **shells** (`Solid::Shell`), the resolved whole-body opened face triangles/planes are recorded in `WholeTools::shells`.
- **Replaying in the solo build (`ResolveInput::Solo(Arc<WholeTools>)` -> `Exact::build_solo` in `exact.rs` & `exact/recipe.rs`)**:
  - `reduce_to_instance` in `crates/engine/src/names/frames/solo.rs` matches **every** `Solid` variant exhaustively (no wildcard) and reduces repeats on the pick's path to the picked instance while preserving every later step in recipe order.
  - **First half of rule 2 (placed tools)**:
    - `Solid::Boolean` (`Cut` / `Union` / `Intersect`): if a tool's 3D bounding box does not meet the solo body's bounding box, `Cut`/`Union` leaves the solo body unchanged (meeting nothing is not a failure); if a `Union` tool creates a disconnected piece, `split_pieces` retains the piece(s) meeting the solo body. `Intersect` is applied directly (empty result fails in `main`'s words per rule 4).
    - `Solid::Hole` / `Solid::Holes` / `Solid::HoleToNext` / `Solid::RadialHole`: instead of re-checking entry on the solo stock, solo lowering replays the recorded whole-body cutters from `WholeTools::drills` (filtering to those whose 3D bounding box meets the solo body; if none meet it, the step is a no-op). Thus a drill entered on Copy 1 that stops inside Copy 1 is skipped on Copy 2, while a drill entered on Copy 1 that runs through Copy 2 replays its exact whole-body cylinder cutter and cuts Copy 2's faces.
    - `Solid::Rib`: replays the recorded whole-body rib prism from `WholeTools::ribs` if its 3D bounding box meets the solo body, otherwise skips it.
  - **Second half of rule 2 (edge/face-naming steps)**:
    - `Solid::Fillet` / `Solid::Chamfer`: matches the solo body's B-rep edges against the whole-body edge polylines in `WholeTools::finishes`. Edges belonging only to the join crease or another copy are absent on the solo body and dropped; if no edges remain, the finish step is left out.
    - `Solid::Shell`: matches the solo body's B-rep faces against the whole-body opened faces in `WholeTools::shells`. Opening faces belonging to another copy are dropped; if no matched opening faces remain on the solo body (`names.is_empty()`), the Shell step is left out (`Ok(source)`), leaving Copy 1's outer faces intact for `4.1g` while still shelling Copy 2 when a shared opening face (such as a plate bottom in `4.1h`) is present on the solo body.
  - **Where the engine cannot have a whole-body tool**:
    - If a step's whole-body tool was not recorded (e.g., an approximate fallback or unrecorded cutter) or if an edge/face step still fails on the solo body, `Exact::build_solo` returns an error and rule 4 converts it to `main`'s words (`"… is gone"`), never falling back to `main`'s measure on the joined body.
    - `Mesh::joined_faces` was widened from `HashMap<SurfaceName, Option<usize>>` to `HashMap<SurfaceName, Vec<usize>>` (`d14a728d4`) so that when a later `Union` splits a joined face into two strips, the pick disambiguates its strip by normalized piece `ends` instead of collapsing both pieces to `None`.

---

## 2. The class as a table that is a test

Implemented in `crates/model/tests/copy_frames/law_s_class.rs` (commits `d334d50ba` and `061b59fc4`), wired into `crates/model/tests/copy_frames.rs`.

- **Generated from the model's own lists** (no hand-written ad-hoc matrix):
  - `ALL_REPEATS` (7): `BodyLinear`, `BodyCircular`, `BodyMirrorKeep`, `BodyMirrorDrop`, `FeatureLinear`, `FeatureMirrorKeep`, `RepeatOfRepeat` (Pattern of Pattern).
  - `ALL_READERS` (6): `Centre`, `Offset`, `TwoEdges`, `RadialHole`, `SketchOnFace`, `ReferencePlane`.
  - `ALL_LATER_KINDS` (13), exhaustively checked against `solid_model::Kind` via a wildcard-free `classify_model_kind(&Kind)` match: `None`, `Cut`, `Union`, `Intersect`, `Hole`, `SketchHoles`, `RadialHole`, `HoleToNext`, `Fillet`, `Chamfer`, `Shell`, `Rib`, `ExtrudeUntil`.
  - `ALL_SITES` (4): `OnPickedCopy`, `OnOtherCopy`, `OnJoin`, `ThroughBoth`.
  - `ALL_STATES` (5): `MadeApart`, `EditedToJoin`, `Undone`, `Redone`, `Reopened` (saved and reopened via `TempPlace`).
- Every makable cell builds a real `Document` via `solid_model` commands and asserts the built feature's place against the hand place carried with the picked copy (or `main`'s words when the place is covered/gone). Cells that cannot be constructed (`OnJoin` while apart, `Intersect` on one copy, `RadialHole` on flat box, `HoleToNext` through both, `Shell` on picked/through-both without splitting cap, `Rib` without L-wall pocket) return explicit reasons; `Rib` is also covered by a dedicated L-wall test `law_s_later_rib_on_other_copy`.
- **Required Stage 1 & N-735 cases** (`law_s_stage1_and_n735_required_cases`):
  - `two_copies_seq_holes_c1_then_c2` in **both** orders (`c1` then `c2`, and `c2` then `c1`), both exact at hand.
  - `4.1c` (join-edge Chamfer + Hole on Copy 1 side), `4.1k` (Cut on join-edge Chamfer bevel + Hole on Copy 1 side), `4.1g` (Shell opening Copy 2 outer face + Hole on Copy 1 outer face) — all 3 exact at hand.
  - All 6 rows of `S2_fillet_after_pattern_centre_copy2` and `S2_chamfer_after_pattern_centre_copy2` (`edit`, `redo`, `reopen`) — all 6 exact at hand `(-20, -5, 19)`.
  - `P4` (20 joining bosses, 3 sequential Holes on Copy 1, Copy 10, Copy 20 — all 3 exact at hand) and `P5` (20 cylinders + Cut + 3 Radial Holes — Hole 1 exact, Hole 2 fails in `main`'s words at the 16-copy kernel naming limit).
  - **N-735 drill-through-Copy-2 case**: a Ø8 through-all Hole entered on Copy 1's `-X` face at `z = 8` running horizontally through Copy 2, followed by a centred Hole on Copy 2's `+X` face (`x = 15`): the drill notches the top of Copy 2's `+X` face from `z = 10` down to `8 - sqrt(16 - 9) = 5.354249`, shifting the face's vertical midpoint from `z = 5.0` to `z = 2.677124`, and Law S builds at `[14.0, 0.0, 2.677124]` exact (both live and after save/reopen).
- **Runtime**:
  - Ordinary run (`cargo test --release --offline -p solid-model --test copy_frames`): **23 passed, 0 failed, 2 ignored in 74.49 s** wall (well under 120 s).
  - Full Cartesian `#[ignore]` test (`law_s_class::law_s_class_table_full`): **1 passed, 0 failed in 223.66 s**.

---

## 3. The reviewers' corpus stays as tests (N-029)

Committed in `d334d50ba` under `crates/model/tests/copy_frames/`:
- `class.rs`: `mirrorfuse1`'s `crates/model/tests/copy_frames/class.rs` adapted to Law S — all 20 non-split edited cells, `3C_cancel_joined_c2`, `3D_mir_copy_uf`, turned/circular cuts, and the notched octagon assert exact hand places; the 4 kernel-split cells assert `main`'s `"has split"` words.
- `corpus.rs`: Review DR Read 1 & Read 2 cells (`dr2_item1`, all 8 cells lost by round 6 in `dr2_item4{,b,c}`, Read 2 silent-move findings `4D_wrap_body_cut_id`, `4H_joined_f_suspectA`, `S_A_joined_f`, `4E_chamfer_sq_negU`, covered-centre `main`'s words) and Review DN Read 3 cells (`S4_shell`, `S10_hole_copy2_then_shell`, `dn_chain`).
- `item2_table.rs`: `#[ignore] fn dr_item2_full_10560_cells` running the full 10,560-cell `dr_item2.rs` table (separate-at-made: 0 silently elsewhere, 0 lost from `main`, >= 7,326 at hand; joined-at-made: 0 lost from `main`).

---

## 4. Take-outs (N-103)

Each piece was removed alone, run on `copy_frames`, observed failing with its panic line, then restored and verified green (`tables/stage2-takeouts.log`):

1. **Measure on the instance alone** (`crates/engine/src/names/frames/solo.rs` — disable solo path so joined face is measured directly):
   - Test: `class::a_cut_and_a_copy_across_a_joined_cap_keep_the_hand_place` (exit 101)
   - Panic line: `thread 'class::a_cut_and_a_copy_across_a_joined_cap_keep_the_hand_place' panicked at crates/model/tests/copy_frames/class.rs:233:5: At([2.182820625272842, 5.000000000570535, 8.731282501495802])` (drilled on the joined cap's `y = 5` midpoint instead of Copy 2's `y = 10`).
2. **Rule 2, first half — a placed tool that meets nothing** (`crates/engine/src/exact/recipe.rs` — disable whole-body drill cutter replay/skip when a drill misses the solo body):
   - Test: `law_s_class::law_s_stage1_and_n735_required_cases` (exit 101)
   - Panic line: `thread 'law_s_class::law_s_stage1_and_n735_required_cases' panicked at crates/model/tests/copy_frames/law_s_class.rs:882:46: called Result::unwrap() on an Err value: "Hole 2: the end of Extrude 1, copy 2 of Linear Pattern 1 is gone. The saved pick needs a replacement."` (`two_copies_seq_holes_c1_then_c2` failed).
3. **Rule 2, second half — an edge the instance does not have** (`crates/engine/src/exact/recipe.rs` — disable filtering finished edges to those present on the solo body):
   - Test: `law_s_class::law_s_stage1_and_n735_required_cases` (exit 101)
   - Panic line: `thread 'law_s_class::law_s_stage1_and_n735_required_cases' panicked at crates/model/tests/copy_frames/law_s_class.rs:907:51: called Result::unwrap() on an Err value: "Hole 1: the side of Extrude 1 along Line 4 is gone. The saved pick needs a replacement."` (`4.1c` join-edge Chamfer failed).
4. **Rule 3 — verify the solo place sits on the named face of the body as built** (`crates/engine/src/bindings.rs` — disable `point_inside_face` verification on the built body):
   - Test: `corpus::review_dr_read2_silent_moves_repaired_at_hand` (exit 101)
   - Panic line: `thread 'corpus::review_dr_read2_silent_moves_repaired_at_hand' panicked at crates/model/tests/copy_frames/corpus.rs:226:38: called Result::unwrap_err() on an Ok value: Mesh { exact: true, ... }` (covered centre drilled into the covering copy instead of failing `"is gone"`).
5. **Restored**: all 3 tests run together -> **3 passed; 0 failed** in 48.12 s (exit 0).

---

## 5. The window (Rule 5)

Implemented in commits `8aa27f1f0` (*Law S rule 5: show solo placement, fields and cylinder guide from worker*) and `2960ac710` (*App: avoid shadowing description local name in cylinder_hole_guide seam guard*).

### Design (through `solid-engine` interface only; zero kernel types in `app`; zero UI-thread builds)

- **Engine interface (`crates/engine/src/`)**:
  - `SoloFace`: opaque value carrying the solo-measured flat-face grid/centre/frame or cylindrical frame + axial ends for one picked face.
  - `Mesh::prepared_source`: stores the prepared `Arc<Solid>` on exact meshes **only** when `face_instances` contains at least one repeat (zero overhead on non-repeated parts).
  - `Mesh::needs_solo_pick(&PickName) -> bool` and `Mesh::hit_needs_solo(MeshHit) -> bool`: O(1) queries checking whether another repeat instance meets the picked face.
  - `MeshEngine::solo_face_for_pick(&mut self, mesh: &Mesh, pick: &PickName) -> Result<Option<SoloFace>, BuildError>` and `MeshEngine::solo_face_for_hit(&mut self, mesh: &Mesh, hit: MeshHit)`: build the solo body on a `MeshEngine` (worker thread) and return `SoloFace`.
  - `HolePlacement::with_solo` / `HolePlacement::on_piece_with_solo` (`hole_placement.rs`) and `Mesh::cylinder_hole_pick_with_solo` / `Mesh::cylinder_hole_guide_with_solo` (`radial_hole.rs`): compute the marker, offset fields, edge-hole placement, and cylinder guide span from `SoloFace` when present, falling back identically to `&Mesh` when `None`.
- **Model helpers (`crates/model/src/document/`)**:
  - `Document::cylinder_hole_guide_with_solo` (`radial_holes.rs`) and `Document::cylinder_hole_with_solo` (`surface_picks.rs`).
- **App wiring (`app/src/`)**:
  - **Flat-face Holes (`finish/hole_position.rs`, `finish/edge_hole.rs`, `finish.rs`, `replacement.rs`, `replies.rs`, `state.rs`)**: when the selected/edited Hole's stock mesh reports `needs_solo_pick`, the app schedules a solo measurement job on the background worker (`prepare_replacement` / `modifier_worker`, never the UI thread), caches the returned `SoloFace` keyed by `(hole_id, Arc::ptr_eq(mesh), face_name)`, and feeds it to `HolePlacement::with_solo` so the viewport marker, Centre action, and X/Y position fields all show the exact Law S place before and during editing.
  - **Cylindrical / Radial Holes (`finish/radial_hole.rs`, `commands/picking.rs`, `commands/repair.rs`, `main.rs`)**: when creating or replacing a Radial Hole on a face with `hit_needs_solo`, `start_cylinder_hole_async` measures `solo_face_for_hit` + `cylinder_hole_pick_with_solo` on the worker (`prepare_replacement`) and caches `shown_cylinder_solo` so `cylinder_hole_guide` and the `From end` / `Other end` fields display the solo axial span.
- **Cost**: 0 extra work when `needs_solo_pick` / `hit_needs_solo` is false (every non-repeated or apart-copy pick); on a joined repeat pick, 1 asynchronous solo build on the worker (~0.04–0.08 s CPU on a 20-copy part), cached across panel refreshes until the stock mesh or pick changes.
- **App tests (`app/src/finish/tests.rs`)**:
  - `finish::tests::law_s_rule5_4_5c_shown_centre_equals_built_place`: builds Stage 1's `4.5c` (already-crossed side face of two 45°-rotated overlapping boxes), checks that the marker & fields shown via `HolePlacement::with_solo` equal the built Hole's centre `(2.828427, 2.828427, 5.0)` both before and after separating the copies (within `1e-4`), whereas `HolePlacement::new` without solo shows the moved trimmed midpoint `(1.793, 3.864, 5.0)`.
  - `finish::tests::law_s_rule5_joined_cylinder_guide_matches_built_place`: checks that the shown `CylinderHoleGuide` span and `From end` on a joined 2-cylinder pattern match the solo-built Radial Hole's axial span `[0, 10]` (length 10 mm) instead of the joined 20 mm bar.
  - Both pass (`2 passed, 0 failed` in 0.37 s alongside `tests::seam::`).

---

## 6. The tables again (`main` vs round 6 `93ae37ab` vs Trial S `64f49ef4b` vs Stage 2 `061b59fc4`)

All tables are saved under `/private/tmp/claude-501/s/283008210176/scratchpad/agy/copysolo1/tables/`:
- `stage2-4way-summary.tsv`, `stage2-vs-trials-diffs.txt`
- `dr_item2-stage2.tsv`, `fast-runs-stage2.tsv`
- `dr2_item1-stage2.tsv`, `dr2_item4{,b,c}-stage2.tsv`, `dr2_item5_6_7-stage2.tsv`, `dr_item3_4{,b,c}-stage2.tsv`, `dn_{item3,item5,s1,cl,bare,chain}-stage2.tsv`
- `item4-stage2.tsv`, `item4_extra-stage2.tsv`, `item5-stage2.tsv`, `item5_extra-stage2.tsv`

*(Note on `main` baseline: `main` as merged into this branch is `d16d779c2`, whose code changes over Stage 1's `main` `d0ec362f` are solely `crates/engine/src/{shell.rs, shell/mitres.rs, mesh_engine.rs}` and `vendor/csg_brep_model/src/ops.rs`. Stage 2 `061b59fc4` includes `d16d779c2` and is bit-identical to `d0ec362f` on all 894 tracked `.solid` roots and identical on every Shell cell in `dr2_item4`, `dn_item5`, and `item4` except `4.1g` which Rule 2 repaired. The `main` column below uses the live `d0ec362f` corpus tables from Stage 1; round 6 `dr_item2` is `notes/review-dr-mirrorfuse1-r6-second-read-evidence/item2-trial-r6.tsv.gz`.)*

| Suite | Tree | At hand | Failed in `main`'s words | Failed otherwise | Silently elsewhere | Lost from `main` |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `dr_item2` separate (`gap > 0`, 7,920) | `main` | 5,688 | 2,016 | 0 | 216 | — |
| | round 6 (`93ae37ab`) | 7,128 | 792 | 0 | 0 | 0 |
| | Trial S (`64f49ef4b`) | 7,326 | 594 | 0 | 0 | 0 |
| | **Stage 2 (`061b59fc4`)** | **7,326** | **594** | **0** | **0** | **0** |
| `dr_item2` joined (`gap < 0`, 2,640, N-615) | `main` | 1,158 | 646 | 336 | 500 | — |
| | round 6 (`93ae37ab`) | 1,188 | 704 | 336 | 412 | 0 |
| | Trial S (`64f49ef4b`) | 1,252 | 616 | 336 | 436 (`0` ≠ `main`) | 0 |
| | **Stage 2 (`061b59fc4`)** | **1,252** | **616** | **336** | **436** (`0` ≠ `main`) | **0** |
| `class.rs` (24 edited via `dr2_item5_6_7`) | `main` | 10 | 4 (`has split`) | 0 | 10 | — |
| | round 6 (`93ae37ab`) | 18 | 6 | 0 | 0 | 0 |
| | Trial S (`64f49ef4b`) | 20 | 4 (`has split`) | 0 | 0 | 0 |
| | **Stage 2 (`061b59fc4`)** | **20** | **4 (`has split`)** | **0** | **0** | **0** |
| `dr2_item1` (Read 1 findings, 34 rows) | `main` | 28 | 6 | 0 | 0 | — |
| | round 6 (`93ae37ab`) | 28 | 6 | 0 | 0 | 0 |
| | Trial S (`64f49ef4b`) | 34 | 0 | 0 | 0 | 0 |
| | **Stage 2 (`061b59fc4`)** | **34** | **0** | **0** | **0** | **0** |
| `dr2_item4{,b,c}` (`:after`, 36 cells) | `main` | 13 | 16 | 0 | 7 | — |
| | round 6 (`93ae37ab`) | 9 | 23 | 0 | 4 | **8** |
| | Trial S (`64f49ef4b`) | 25 | 11 | 0 | 0 | 0 |
| | **Stage 2 (`061b59fc4`)** | **25** | **11** | **0** | **0** | **0** |
| Review DN `item3`+`s1`+`cl`+`bare` (76 rows) | `main` | 46 | 24 | 0 | 6 | — |
| | round 6 (`93ae37ab`) | 76 | 0 | 0 | 0 | 0 |
| | Trial S (`64f49ef4b`) | 76 | 0 | 0 | 0 | 0 |
| | **Stage 2 (`061b59fc4`)** | **76** | **0** | **0** | **0** | **0** |
| Review DN `item5` `S2_*_copy2` (`edit`/`redo`/`reopen`, 6 rows) | `main` | 0 | 6 | 0 | 0 | — |
| | round 6 (`93ae37ab`) | 6 | 0 | 0 | 0 | 0 |
| | Trial S (`64f49ef4b`) | 0 | 6 | 0 | 0 | 0 |
| | **Stage 2 (`061b59fc4`)** | **6** | **0** | **0** | **0** | **0** |

### Every cell that differs between Trial S (`64f49ef4b`) and Stage 2 (`061b59fc4`)

Full verbatim list in `tables/stage2-vs-trials-diffs.txt`. Every single difference is a **strict improvement** from `FAIL "is gone"` on Trial S to **exact AT HAND** on Stage 2 (zero regressions anywhere):

1. **Reviewers' corpus (`dr_item2` 10,560 cells + 14 fast probes)**: **6 cells** differ — all 6 in `dn_item5`:
   - `S2_fillet_after_pattern_centre_copy2` (`edit`, `redo`, `reopen`): Trial S `FAIL "is gone"` -> Stage 2 exact AT HAND `(-20.000000, -5.000000, 19.000000)`, `dv = -6.283185`, `exact = true`, `bytes_same = true`.
   - `S2_chamfer_after_pattern_centre_copy2` (`edit`, `redo`, `reopen`): Trial S `FAIL "is gone"` -> Stage 2 exact AT HAND `(-20.000000, -5.000000, 19.000000)`, `dv = -6.283185`, `exact = true`, `bytes_same = true`.
   - Every other cell in `dr_item2` (10,560/10,560), `dr2_item1`, `dr2_item4{,b,c}`, `dr2_item5_6_7`, `dr_item3_4{,b,c}`, `dn_item3`, `dn_s1`, `dn_cl`, `dn_bare`, `dn_chain`: **0 cells differ**.
2. **Stage 1 one-step-to-the-side probes (`item4` + `item4_extra`)**: **3 cells** differ (all 3 Stage 1 losses from `main` eliminated):
   - `4.1c_chamfer_on_join_edge_flat_side`: Trial S `FAIL "is gone"` -> Stage 2 **OK exact AT HAND** `(-2.828427, -2.828427, 5.000000)`.
   - `4.1g_shell_open_copy2_outer_hole_copy1_left`: Trial S `FAIL "is gone"` -> Stage 2 **OK exact AT HAND** `(-4.750000, 0.000000, 5.000000)`.
   - `4.1k_cut_on_join_chamfer_bevel_hole_side`: Trial S `FAIL "is gone"` -> Stage 2 **OK exact AT HAND** `(-2.828427, -2.828427, 5.000000)`.
3. **Stage 1 large-parts & multi-pick probes (`item5` + `item5_extra`)**: **2 cells** improved from FAIL to exact OK (plus `P5_apart` at 5 s moved from timeout to `OK(exact=false)`):
   - `P4_pat20_3picks_joined` (20 joining bosses, 3 sequential Holes): Trial S `FAIL` on Hole 2 -> Stage 2 **OK exact** (`vol = 19981.150`, `solos = 3`, `cpu120 = 0.2642 s`, `cpu5 = 0.2600 s`).
   - `two_copies_seq_holes_c1_then_c2`: Trial S `FAIL` on Hole 2 -> Stage 2 **OK exact** (`vol = 1987.434`, `solos = 2`, `cpu = 0.1444 s`).

- **Required checks**:
  - Lost from `main`: **0** across the entire corpus AND across all Stage 1 Item 4/5 cases.
  - Silently elsewhere on separate-at-made faces: **0**.
  - Joined-at-made faces (`dr_item2` `gap < 0`): all 436 `ELSEWHERE` cells match `main`'s exact coordinate to the bit (`0` differ from `main`).

---

## 7. Cost and what else moves

### Corpus CPU (user + sys via `os.wait4`, never wall clock)

| Workload | `main` (`d0ec362f`) CPU (s) | Trial S (`64f49ef4b`) CPU (s) | Stage 2 (`061b59fc4`) CPU (s) |
| --- | ---: | ---: | ---: |
| 14 fast corpus probes (`fast-runs-*.tsv`) | 192.802 | 194.297 | **138.538** |
| `dr_item2` 10,560 cells (4 threads) | 1,019.774 | 1,182.308 | **942.776** |
| **Total corpus** | **1,212.576** | **1,376.605** | **1,081.314** |

*(Stage 2 ran on a quieter machine at 05:00 PST, hence lower raw CPU than Stage 1's 02:00 PST `main` run; the solo overhead per joined build remains ~0.04–0.08 s CPU.)*

### Five large parts (`tables/item5-stage2.tsv`, `tables/item5_extra-stage2.tsv`, cold `MeshEngine::new()`, `CLOCK_PROCESS_CPUTIME_ID`)

| Part | `main` 120 s CPU / result | Stage 2 120 s CPU / solos / result | `main` 5 s | Stage 2 5 s |
| --- | --- | --- | --- | --- |
| `P1a_pat20_boss_apart` | 0.7836 s / OK exact | 0.4937 s / **0** / OK exact | OK exact | OK exact (0.488 s) |
| `P1a_pat20_boss_joined` | 0.0894 s / FAIL `"is gone"` | **0.0971 s / 1 / OK exact** | FAIL | **OK exact (0.095 s)** |
| `P1b_pat20_cyl_apart` | 4.4053 s / OK exact | 2.9064 s / **0** / OK exact | OK exact | OK exact (2.919 s) |
| `P1b_pat20_cyl_joined` | 0.6397 s / FAIL `"is gone"` | 0.4168 s / 0 / FAIL `"is gone"` (16-copy kernel limit) | FAIL | FAIL |
| `cyl_join_N=12` | — | 0.3911 s / **1** / **OK exact** | — | OK |
| `P2a_pat100_single_node` | 0.0435 s / OK approx | 0.0266 s / **0** / OK approx | OK approx | OK approx |
| `P2b_pat10x10_100_apart` | 5.4303 s / OK exact | 3.6032 s / **0** / OK exact | OK approx | OK exact (3.461 s) |
| `P2b_pat10x10_100_joined` | 0.0813 s / FAIL `"is gone"` | 0.0528 s / 0 / FAIL `"is gone"` (16-copy kernel limit) | FAIL | FAIL |
| `boss_grid_3x3=9` | — | 0.0419 s / **1** / **OK exact** | — | OK |
| `P3_circ6_linZ4_apart` | 3.4195 s / OK exact | 2.1320 s / **0** / OK exact | OK exact | OK exact (2.090 s) |
| `P3_circ6_linZ4_joined` | 1.5434 s / FAIL `"is gone"` | 1.0623 s / 0 / FAIL `"is gone"` | FAIL | FAIL |
| `P4_pat20_3picks_apart` | 1.4750 s / OK exact | 0.7780 s / **0** / OK exact | OK exact | OK exact (0.778 s) |
| `P4_pat20_3picks_joined` | 0.1759 s / FAIL on Hole 2 | **0.2642 s / 3 / OK exact (`vol=19981.150`)** | FAIL | **OK exact (0.260 s)** |
| `P5_pat20_cyl_cut_3radial_apart` | 9.0987 s / OK exact | 5.3799 s / **0** / OK exact | timed out | OK approx (5.106 s) |
| `P5_pat20_cyl_cut_3radial_joined` | 6.2900 s / FAIL on Hole 2 | 3.7931 s / **1** / FAIL on Hole 2 (16-copy kernel limit) | timed out | FAIL |

Zero builds that `main` finishes inside either 5 s or 120 s run out on Stage 2. Every apart build executes **0 solo builds**.

### Nothing else moves

- **All 1,348 tracked `.solid` parts (`tables/stage2-tracked-list.txt`, 894 body roots)**: `tables/stage2-tracked-roots-stage2.tsv` vs `tables/tracked-roots-main.tsv` — **`cmp -s` exit 0**: 894/894 roots identical to the bit across route, raw 64-bit volume hex, written volume, and sentence.
- **`tools/gate/volumes.sh`**: `volumes: 39 bodies compared, 0 not compared, all as recorded` (`267.3 s` CPU, exit 0, `tables/stage2-volumes.log`).

---

## 8. Words for the changelog

A feature placed on a face of a Linear Pattern, Circular Pattern, or Mirror copy now keeps its place on that copy even when the copies are edited to overlap or join, and the marker, fields, and cylinder guide shown before creation match what is built. For example, a centred Hole on copy 2 of two 10 mm bosses spaced 15 mm apart moves cleanly with copy 2 to `x = 10.000 mm` when the spacing is closed to `10 mm` instead of failing with `"is gone"` or drifting to the joined bar's `5.000 mm` midpoint; if another copy covers the Hole's entry, the feature still fails in the existing words rather than drilling somewhere else. Three upstream limits shared with earlier builds remain and continue to fail cleanly in the existing words: sixteen or more copies merged into a single face, overlapping drill floors merged by the parallel cutter pass, and picks on faces newly created by a later feature after the repeat (such as a Shell's inner wall).

---

## Runs

All cargo commands ran one at a time in the foreground with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 --release --offline` (no app window started).

| Run | Start (`date`) | App count before | Exit | Counts / result | Seconds |
| --- | --- | ---: | ---: | --- | --- |
| Rule 5 app tests (`law_s_rule5_`) on `8aa27f1f0` | Wed Dec 23 04:13:24 PST 2026 | 1 | 0 | 2 passed, 0 failed | 0.46 s test |
| `solid-model --test copy_frames` on `d334d50ba` | Wed Dec 23 04:50:01 PST 2026 | — | 0 | 23 passed, 0 failed, 2 ignored | 66.82 s test |
| 4 take-outs + restored run (`tables/stage2-takeouts.log`) | Wed Dec 23 04:52:57 PST 2026 | — | 101×4, 0 | 4/4 failed as expected; restored 3 passed, 0 failed | 48.12 s restored |
| Build 15 measurement probes (`--examples`) | Wed Dec 23 04:57:24 PST 2026 | — | 0 | compiled 15 probe binaries | 5.49 s |
| 14 fast corpus probes + `p_item4` + `p_item4_extra` (`stage2`) | Wed Dec 23 04:58:07 PST 2026 | — | 0 (13/14; `dn_s1` fixed next) | 571 + 66 + 8 rows | 142 s wall / 134.92 s CPU (13 fast) |
| `dn_s1` (after `mkdir -p`) + `p_item5` + `p_item5_extra` (`stage2`) | Wed Dec 23 05:01:07 PST 2026 | — | 0 | 6 + 13 + 14 rows | 73 s wall (`dn_s1` 4.685 s CPU) |
| `dr_item2` 10,560 cells (`stage2`, 4 threads) | Wed Dec 23 05:02:58 PST 2026 | — | 0 | 10,560 rows | 231.20 s wall / 942.78 s CPU |
| `p_tracked` 1,348 `.solid` files / 894 roots (`stage2`, 4 threads) | Wed Dec 23 05:07:17 PST 2026 | — | 0 | 894/894 bit-identical (`cmp -s` 0) | 405.39 s wall / 1,583.46 s CPU |
| `tools/gate/volumes.sh` (`tables/stage2-volumes.log`) | Wed Dec 23 05:15:38 PST 2026 | — | 0 | 39 bodies compared, 0 not compared, all as recorded | 96 s wall / 267.3 s CPU |
| `solid-model` (`copy_frames`, `copykept`, `removealone1`) (`tables/stage2-model.log`) | Wed Dec 23 05:17:46 PST 2026 | — | 0 | 23 (+2 ignored) + 13 + 5 = 41 passed, 0 failed | 83.72 s + 23.08 s + 15.75 s |
| `solid-model --test sketch_file_roundtrip every_tracked_part_round_trips` | Wed Dec 23 05:20:49 PST 2026 | — | 0 | 1 passed, 0 failed | 18.39 s |
| `solid` app tests (`mass_properties::`, `law_s_rule5_`, 25 guard filters) (`tables/stage2-app-tests.log`) | Wed Dec 23 05:21:47 PST 2026 | 1 (at 05:21:23) | 101 | 186 passed, 1 failed (`tests::seam::the_window_asks_the_engine_for_pick_meaning` local name collision) | 1,140.70 s test (19m30s wall) |
| `solid` app rerun (`tests::seam::`, `law_s_rule5_`) after `2960ac710` (`tables/stage2-app-seam-rerun.log`) | Wed Dec 23 05:42:31 PST 2026 | 0 (at 05:42:09) | 0 | 8 passed, 0 failed | 0.37 s test |
| `solid-engine` whole crate (`tables/stage2-engine.log`) | Wed Dec 23 05:43:35 PST 2026 | — | 0 | 57 binaries/doctests, **557 passed, 0 failed, 0 ignored** | 1,443 s wall (24m03s) |
| `solid-model --test copy_frames law_s_class_table_full -- --ignored` (`tables/stage2-law-s-full.log`) | Wed Dec 23 06:10:09 PST 2026 | — | 0 | 1 passed, 0 failed | 223.66 s |
| `solid-model --test copy_frames` on final HEAD `061b59fc4` (`tables/stage2-copy_frames-final.log`) | Wed Dec 23 06:14:21 PST 2026 | — | 0 | 23 passed, 0 failed, 2 ignored | 74.49 s |
| `solid` app source/clock/temp_places guards on final HEAD `061b59fc4` (`tables/stage2-app-head-guards.log`) | Wed Dec 23 06:16:54 PST 2026 | 0 (at 06:16:17) | 0 | 38 passed, 0 failed | 2.27 s test |

## Not run and why

- The application window and `demos/*.sh`: not run per brief ("It needs no window: do not start the application").
- `solid-model`'s whole test crate: explicitly left to the devhub node's run per brief ("The model's whole crate is left to the node's run").
- Re-running the full 10,560-cell `dr_item2` on `main` `d16d779c2` separately from `d0ec362f` and on `item2_table::dr_item2_full_10560_cells` via `--ignored`: `d16d779c2` only modified Shell mitre/corner code and `vendor/csg_brep_model/src/ops.rs`, Stage 2 (which merges `d16d779c2`) already ran the full 10,560-cell `dr_item2` probe (`tables/dr_item2-stage2.tsv`) and proved bit-identity across all 894 tracked `.solid` roots, and `dr_item2_full_10560_cells` is marked `#[ignore]` for the reviewer / release check.

---

## Files changed over `main` (`d16d779c2..061b59fc4`) and guards (N-551)

33 files changed (+4,861 / −87 lines), 0 files under `vendor/`, 0 files under `crates/engine/tests/`, 0 files under `crates/viewport/`:

- **`crates/engine/src/`** (13 files): `bindings.rs`, `display.rs`, `exact.rs`, `exact/names.rs`, `exact/recipe.rs`, `face_plane.rs`, `hole_placement.rs`, `hole_shape.rs`, `lib.rs`, `mesh_engine.rs`, `names/frames.rs`, `names/frames/solo.rs`, `radial_hole.rs`.
- **`crates/model/src/`** (2 files): `document/radial_holes.rs`, `document/surface_picks.rs`.
- **`crates/model/tests/`** (5 files): `copy_frames.rs`, `copy_frames/class.rs`, `copy_frames/corpus.rs`, `copy_frames/item2_table.rs`, `copy_frames/law_s_class.rs`.
  - Guards run on these files: `solid-model --test copy_frames` (23 passed, 2 ignored), `law_s_class_table_full --ignored` (1 passed), and `solid --bin solid -- tests::sources:: tests::clocks:: tests::temp_places::` (38 passed, covering all test files).
- **`app/src/`** (13 files): `commands.rs`, `commands/picking.rs`, `commands/repair.rs`, `finish.rs`, `finish/edge_hole.rs`, `finish/hole_position.rs`, `finish/radial_hole.rs`, `finish/tests.rs`, `main.rs`, `patterns.rs`, `replacement.rs`, `replies.rs`, `state.rs`.
  - Guards run on these files: all 25 guard filters in `notes/app-source-guards.txt` plus `mass_properties::` and `finish::tests::law_s_rule5_` (`186+1` fixed -> `8/8` rerun on `tests::seam::` + `law_s_rule5_`, and `38/38` on `tests::sources::` + `tests::clocks::` + `tests::temp_places::` on final HEAD).

---

## Branch state and housekeeping

- **Branch HEAD**: `061b59fc4d1bc1a6a89a44c4373914050066b657` (`copysolo1`)
- **Commits over merged `main` (`d16d779c2`)**:
  - `de9ed1236` Trial S: measure repeat face picks on picked instance built alone
  - `64f49ef4b` Trial S: match undivided solo face when pick was split only by another copy
  - `3272ca0b4` Merge branch 'main' into copysolo1
  - `dc6589a60` Law S rule 2: replay whole-body tools and keep instance edges/openings in solo build
  - `8aa27f1f0` Law S rule 5: show solo placement, fields and cylinder guide from worker
  - `d14a728d4` Law S: preserve split joined face pieces by matching piece borders
  - `d334d50ba` Tests: Law S generated class table, stage 1/N-735 cases, and reviewers' corpus
  - `2960ac710` App: avoid shadowing description local name in cylinder_hole_guide seam guard
  - `061b59fc4` Tests: adjust Centre hand place for trimmed caps in law_s_class_table_full
- **`git status --short`**: *(empty — working tree clean)*.
- **Stage 1 files**: `report.md` and all Stage 1 tables left untouched.
- **Processes**: nothing of ours is still running.
