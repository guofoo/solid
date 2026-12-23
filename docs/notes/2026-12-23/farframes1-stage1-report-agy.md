# `farframes1`, stage 1 (every variant of `Solid` and every `BrepOp` made far off and read at home; branch `farframes1` `3ae99eaa`, two test files): the engineer's report (agy), 2026-12-23

Saved by the architect from the engineer's `report.md` as written (a fresh agy engineer, 2026-12-23 03:26 to 05:20; the brief is `docs/notes/2026-12-23/farframes1-stage1-brief.md`; its times in the table of runs are UTC, eight hours ahead of this machine's). Its tables and logs are in `farframes1-stage1-evidence/`. The architect's reading and ruling are decision N-741.

---

# `farframes1` Stage 1 Report (2026-12-23)

This measurement covers all **50** enum variants from the code (**31** `Solid` variants across **41** geometry rows and **19** `makepad_csg_graph::BrepOp` variants: **13** emitted through `Solid` and **6** unemitted measured directly on the exact kernel facade) across **897** total cells (**864** in the bounded test suite + **33** expensive cells in `#[ignore]` tests). On the **`exact` route** (`MeshEngine::new`, **433** `Solid` cells = 405 fast + 28 expensive; plus **31** direct unemitted `BrepOp` cells = 26 fast + 5 expensive), the `Solid` table yields **374 Within, 19 Outside, 38 Refused, and 2 WrongPart** (**352 / 17 / 34 / 2** in the bounded fast suite), and the direct `BrepOp` table yields **24 Within, 0 Outside, 7 Refused, and 0 WrongPart** (**23 / 0 / 3 / 0** fast). On the **`mesh` route** (`MeshEngine::mesh_only`, **433** `Solid` cells, all fast), the table yields **367 Within, 17 Outside, 44 Refused, and 5 WrongPart**.

Table files written beside this report in `/private/tmp/claude-501/s/283008210176/scratchpad/agy/farframes1/`:
- `table_solid_variants.tsv` (31 `Solid` variants: own place / why none, app command, cell counts, per-route verdict summary)
- `table_brep_ops.tsv` (19 `BrepOp` variants: emitted by engine, counted in `moved_through`, own place, app reach, direct cell summary)
- `table_solid_cells.tsv` (all 866 `Solid` cells: 838 fast + 28 expensive)
- `table_brep_op_cells.tsv` (all 31 direct unemitted `BrepOp` cells: 26 fast + 5 expensive)
- Raw logs: `far_frames_dump.tsv`, `probe_raw.tsv`, `run_engine.log`

---

## 1. The list, from the code

Both lists are enforced in `crates/engine/tests/far_frames.rs` by exhaustive `match` functions with **no wildcard arm** (`classify_solid(&Solid) -> SolidKind` over all 31 variants; `classify_brep_op(&BrepOp) -> BrepOpKind` over all 19 variants). Adding a variant to either enum stops compilation of `far_frames.rs` until it is given a row and metadata.

### `Solid` (31 variants in `crates/engine/src/lib.rs`, full metadata in `table_solid_variants.tsv`)

Six variants carry no place of their own:
- `Solid::Box`, `Solid::Cylinder`, `Solid::Sphere`, `Solid::Torus` — primitives centred on `[0, 0, 0]`; carry no position fields (app Position fields wrap them in `Solid::Placed`, which is how they are measured far off).
- `Solid::Tagged` — transparent provenance wrapper (`NodeTag` + inner `Solid`); carries no coordinates of its own (measured wrapping `Placed`).
- `Solid::Invalid` — carries only an error message string; always refuses on both routes.

The remaining 25 variants carry coordinates or frames of their own:
- Import / projection / reference wrappers: `Solid::Imported` (Import STEP via Embedded; STEP world coords), `Solid::Embedded` (Import STEP saved in `.solid`; STEP bytes), `Solid::OnFace` (Sketch / Ref Plane / Mirror on face; resolved face frame on support stock), `Solid::OnPlane` (Sketch on ref plane / projected edges; `ProjectionFrame`), `Solid::ExtrudeUntil` (Extrude Boss/Cut Through All / Up to Next / Up to Face; stock + tool frames).
- Generators: `Solid::Extrude` (Extrude `draft == 0`; 2D sketch coords), `Solid::DraftedExtrude` (Extrude `draft != 0`; 2D sketch coords), `Solid::Revolve` (Revolve about vertical axis; 2D `(r, v)` coords), `Solid::RevolveAbout` (Revolve about picked line; 2D profile + axis coords), `Solid::Sweep` (Sweep; profile & path `SketchFrame`s + sketch coords), `Solid::Loft` (Loft; per-section `SketchFrame`s + sketch coords), `Solid::Rib` (Rib; stock + path `SketchFrame`).
- Placements / repeats / Booleans: `Solid::Placed` (Position / Rotation fields, accepts any finite `f64`), `Solid::Mirror` (Mirror; `plane`, `offset`, `keep`), `Solid::Pattern` (Linear / Circular / Grid Pattern; `PatternStep`), `Solid::DeferredRepeat` (Pattern along picked edge/cylinder or Mirror on picked face/plane; resolved edge/face + spacing), `Solid::Boolean` (Combine Union / Cut / Intersect; operand trees).
- Finishes & holes: `Solid::Fillet` (Fillet; world edge picks), `Solid::Chamfer` (Chamfer; world edge picks), `Solid::Shell` (Shell; world open-face picks), `Solid::Hole` (single Hole; world `FacePick`), `Solid::Holes` (patterned Holes; world `FacePick`s), `Solid::SketchHoles` (sketch-point Holes; `SketchFrame` + 2D points), `Solid::RadialHole` (Hole on cylinder wall; face + axial/angular location), `Solid::HoleToNext` (Hole Up to Next; stock + inner Hole).

### `makepad_csg_graph::BrepOp` (19 variants as used in `crates/engine/src/exact.rs` and `vendor/csg_brep_model/src/engine.rs`, full metadata in `table_brep_ops.tsv`)

- **13 emitted by `solid-engine`** (all exercised via `far_frames_solid_table`):
  - Counted in `exact.rs::moved_through` (**only 3 of 13**): `BrepOp::Place`, `BrepOp::Mirror`, `BrepOp::Shell`.
  - **Not counted** in `exact.rs::moved_through` (10): `BrepOp::Box`, `BrepOp::Sphere`, `BrepOp::Cylinder`, `BrepOp::Torus` (no own place); `BrepOp::Extrude`, `BrepOp::Revolve`, `BrepOp::Loft`, `BrepOp::Boolean`, `BrepOp::Fillet`, `BrepOp::Chamfer` (carry sketch/section/world coords or internal frame shifts).
- **6 not emitted by `solid-engine`** (measured directly on `makepad_csg_brep_model::engine::Engine` in `far_frames_brep_op_table` and `far_frames_expensive_brep_ops`):
  - `BrepOp::Sweep` (engine lowers straight Sweep to `Extrude+Place`, curved to mesh), `BrepOp::BevelVertex` (unconditionally refused by facade `refuse_unmade`), `BrepOp::Offset` (not emitted), `BrepOp::Pull` (not emitted), `BrepOp::Hole` (engine lowers Hole to `Cylinder+Place+Boolean`), `BrepOp::Split` (not emitted).

---

## 2. Measurement design

Every measurable row starts from a small part at home (`p = 0`) with closed-form volume, surface area, and centroid computed inside the test (shoelace polygon integrals, frustum/torus/sphere/cylinder closed forms, radial-hole 256-point Gauss/Simpson cross-section integral, and rounded-box offset closed form — never a number copied from a run). Each row is then evaluated at `1 km (1e6)`, `100 km / sketch limit (9.99e7 and 1e8)`, Position distances `1e9` and `3e9`, and `10,000 km (1e10)`, plus Review DJ's exact distances (`3.35e8`, `2e9`, `2.5e9`, `4.5848969577067345e10`, `5.5e12`), on both `MeshEngine::new()` (`exact`, with `LAST_ALLOWANCE = 120 s` CPU) and `MeshEngine::mesh_only()` (`mesh`), across all applicable ways of being far: `WholeFar`, `FeatureFar`, and `OutAndBack`.

---

## 3. Verdicts (and verification of Review DJ + Review DQ)

Every cell is classified as:
- **`WITHIN`**: written V, A, Cx, Cy, Cz all within 1 `shown_step(error)` of closed-form hand figures.
- **`OUTSIDE`**: valid geometry whose written V, A, or C differs from hand truth by `> 1` step (recorded with exact step count in `table_solid_cells.tsv`).
- **`WRONG_PART`**: non-positive / negative volume or missing/sealed feature (`|rawV - handV| > 0.25 * feature_delta` outside step), distinguished from a wrong figure.
- **`REFUSED`**: `BuildError` (recorded with exact message).

### Verification of Review DJ's four findings (+ Step 6) and Review DQ's note

All five reproduce **exactly as reported**, both in `crates/engine/tests/far_frames.rs` and via `solid_model::Document` app commands in `crates/model/tests/far_frames_documents.rs`:

| Prior finding | Table row & distance | Exact route | Mesh route | Matches review? |
| --- | --- | --- | --- | --- |
| **DJ 1** (exact Boolean internal shift) | `Solid::Boolean(DJ1-CubeFirst)` `FeatureFar(Tool)` at `2e9` & `2.5e9` | **OUTSIDE**: `7677.595` vs `7677.600` (**5.0 steps off**, `step=0.001`, `exact=true`) | `WITHIN` (`step=10`) | Yes, exact match |
| **DJ 2A** (tilted Sweep far path) | `Solid::Sweep(DJ2-Tilted)` `FeatureFar(Path)` at `1e9, 3e9, 1e10` / `5.5e12` | `WITHIN` up to `1e10`; **OUTSIDE** at `5.5e12`: `5759981.354` (**18,646 steps off**, `exact=true`) | **OUTSIDE**: `5759999.997` (**3.0 steps off** at `1e9..1e10`); **37,292 steps off** at `5.5e12` | Yes, exact match |
| **DJ 2B** (straight Sweep far path) | `Solid::Sweep(DJ2-Straight)` `FeatureFar(Path)` at `4.5849e10` & `5.5e12` | `WITHIN` (`exact=true`) | **WRONG_PART**: negative volume **`-5,760,000`** vs `+5,760,000` | Yes, exact match |
| **DJ 3** (Loft far first section) | `Solid::Loft(DJ3-3sec)` `FeatureFar(Sec0)` at `3.35e8, 1e9, 3e9, 1e10` | **OUTSIDE** (`exact=false`): **4.0 / 4.0 / 17.0 / 67.0 steps off** (`9604400.496..433` vs `9604400.5`) | **OUTSIDE**: **4.0 / 4.0 / 17.0 / 67.0 steps off** | Yes, exact match |
| **DJ 4** (Rib dropped at 10,000 km) | `Solid::Rib(DJ4)` `WholeFar` & `OutAndBack(Mirror)` at `1e10` | `WholeFar`: **WRONG_PART** (`44,000` vs `56,000`, `exact=false`); `OutAndBack`: `WITHIN` (`exact=true`) | Both **WRONG_PART**: entire `12,000 mm³` Rib dropped (`44,000` vs `56,000`) | Yes, exact match (note: `WholeFar` also drops on `exact` route due to Group 6 fallback!) |
| **DJ Step 6** (origin-spanning stock) | `Solid::Boolean(DJ6-SpanWall005)` `FeatureFar(SpanOrigin)` at `1e8` | **WRONG_PART** (`exact=false`): `8000` vs `8020` (erases `0.05 mm` wall) | **WRONG_PART**: `8000` vs `8020` (erases `0.05 mm` wall) | Yes, exact match |
| **DQ Position note** (N-701 e) | `Solid::Shell(DQ-BeveledL)` `WholeFar(Position)` at `1e9` vs `3e9, 1e10` | `1e9`: `WITHIN`; `3e9, 1e10`: **REFUSED** (`The shell did not leave the requested walls and cavity.`) | `1e9`: `WITHIN`; `3e9, 1e10`: **REFUSED** | Yes; `try_sketch_add` caps at `±1e8`, `Document::set_position` takes any finite `f64` |

### Newly discovered faults on `main` (not in Review DJ or Review DQ)

1. **`Solid::Extrude` `OutAndBack(Sketch->Placed)` (`exact=true`)**: **OUTSIDE** by **1.0 / 5.0 / 22.0 steps** at `1e9 / 3e9 / 1e10` (`5762640.299 / .305 / .278` vs `5762640.300`, `step=0.001`, `err=2.374e-8`).
2. **`Solid::Revolve` `OutAndBack` (`exact=true`)**: **OUTSIDE** by **4.4 steps** at `1e10` (`395840.67` vs `395840.674352`, `step=0.001`).
3. **`Solid::Loft(2sec-Frac)` `OutAndBack(Sketch->Placed)` (`exact=true`) & `FeatureFar(Sec1)` (both routes)**: **OUTSIDE** by **1.4 / 4.6 / 12.6 steps** (`OutAndBack` exact at `1e9 / 3e9 / 1e10`), **5.6 / 9.4 steps** (`FeatureFar` exact at `3e9 / 1e10`), and **1.4 / 3.6 / 23.4 steps** (`FeatureFar` mesh at `1e9 / 3e9 / 1e10`).
4. **`Solid::Pattern` `WholeFar` at `1e10` (both routes)**: **REFUSED** (`The approximate result of this join could not be trusted: it holds 20,000 mm3, where this stock and tool allow 7,998 to 16,002 mm3`).
5. **`Solid::Holes`, `Solid::SketchHoles`, `Solid::ExtrudeUntil` at `1e10` (`mesh`, and `exact` fallback on `WholeFar`)**: **OUTSIDE** by **2.0 steps** (`Holes` / `SketchHoles`: `5609400` vs `5609203.55`, `step=100`) and **4.9 steps** (`ExtrudeUntil`: `5722350` vs `5722300.89`, `step=10`).
6. **Universal `WholeFar` exact-route rejection at `>= 1e8`** (`exact=false` on every `WholeFar` body at `1e8..1e10`): refuses `Solid::OnFace`, `Solid::RadialHole`, `Solid::HoleToNext`, `Solid::DeferredRepeat`, and native `StepFile` export from `1e8` onward, and forces `Solid::Rib` `WholeFar 1e10` onto triangles where the Rib is dropped.

---

## 4. Root causes (by file, function, and law broken)

| Group | Affected cells | File & function | Law broken | Engine action around kernel/platform |
| --- | --- | --- | --- | --- |
| **1. Uncounted exact generator reach & `Place` departure** | `Extrude` `OutAndBack` (`exact` 1e9..1e10), `Revolve` `OutAndBack` (`exact` 1e10), `Loft(2sec)` `OutAndBack` & `FeatureFar` (`exact` 1e9..1e10), `Sweep(DJ2-Tilted)` (`exact` 5.5e12) | `crates/engine/src/exact.rs:1012-1080` (`moved_through`), `exact/recipe.rs:413-417` (`Place`), `exact/recipe/loft.rs:50-75` | **The count** (N-650) | `moved_through` only inspects `BrepOp::{Place, Mirror, Shell}`, ignores sketch coordinates in `Extrude`/`Revolve`/`Loft`, and only takes `place.at` after a child exists. Either count sketch/section reach & path-origin offset in `moved_through`, or normalize sketches/paths to local frame before `BrepOp::{Extrude, Revolve, Loft}` and emit an explicit `BrepOp::Place`. |
| **2. Exact `BrepOp::Boolean` internal shift uncounted (DJ 1)** | `Boolean(DJ1-CubeFirst)` `FeatureFar(Tool)` (`exact` 2e9, 2.5e9) | `vendor/csg_brep/src/boolean/merge/p1.rs:886` (`temporary_brep_transform` shifts both operands by `-center` and `+center` when `\|center\| > 1000`); `crates/engine/src/exact.rs:1012-1080` (`moved_through`) | **The count** (N-650) | Kernel is unchanged. Engine must add a `BrepOp::Boolean` arm in `moved_through` recording the common-box center reach `r = max(\|lo_i + hi_i\|/2)` (twice: shift in and shift back) whenever operands span far apart (or when a `Boolean` sits on operands whose combined midpoint exceeds 1000 mm). |
| **3. Triangle `Sweep` and `Loft` frame projection & winding flip (DJ 2 & 3)** | `Sweep(DJ2-Tilted)` `FeatureFar(Path)` (`mesh` 1e9..5.5e12), `Sweep(DJ2-Straight)` (`mesh` 4.5849e10, 5.5e12 **WrongPart**), `Loft(DJ3-3sec)` (`3.35e8..1e10` both routes), `Loft(2sec)` `FeatureFar(Sec1)` (`mesh` 1e9..1e10) | `crates/engine/src/sweep.rs:144-156, 248, 279` (`sweep_frames`, `profile_on_plane` calls platform `Region::transformed`); `crates/engine/src/sections.rs:246-282` (`loft_mesh` projects all sections onto `sections[0].frame`) | **The count** (N-650) & **Law 1** (N-676 d) | Platform `Region::transformed` is unchanged. In `sweep.rs`: express path increments relative to `path.start` (remove path world origin before sweeping, so the path's own far translation never enters `sweep_frames` or `Region::transformed`) and record path-frame reach in `count_moves`. In `sections.rs`: compute `loft_mesh` in the common centroid frame of the sections (not `sections[0].frame`) and record max section-origin spread in `count_moves`. |
| **4. Triangle Booleans bypassing Law 1 `boolean_in_stock_frame` (DJ 4, DJ 6, Pattern)** | `Rib(DJ4)` `WholeFar`/`OutAndBack` (`1e10` **WrongPart**), `Pattern` `WholeFar` (`1e10` **Refused**), `Boolean(DJ6-SpanWall005)` (`1e8` **WrongPart**) | `crates/engine/src/mesh_engine.rs:782` (`Solid::Rib` calls `csg::Op::Boolean` directly, skipping both `boolean_in_stock_frame` and `check_boolean`); `mesh_engine.rs:1126` (`Solid::Pattern` calls `csg::Op::Boolean` directly, skipping `boolean_in_stock_frame`); `mesh_engine.rs:1148` (`boolean_in_stock_frame` gives up when `lo[i] <= 0 && hi[i] >= 0`, so origin-spanning stock falls back to world coords with huge `plane_tolerance`) | **Law 1** (N-676 d) | Platform `csg::Op::Boolean` is unchanged. Route `Solid::Rib` and `Solid::Pattern` through `boolean_in_stock_frame` + `check_boolean` (and for `Rib`, subtract stock midpoint before union). For origin-spanning stocks (`DJ6`), shift by the **tool's** (or overlap-box's) center rather than skipping the shift when the stock's box happens to contain `0`, and keep `check_boolean` active. |
| **5. Far extruded bore face-patch breakup loses `facet_shortfall`** | `Holes`, `SketchHoles`, `ExtrudeUntil` at `1e10` (`mesh`, and `exact` fallback) | `crates/engine/src/display/faces.rs:9, 196-224` (`MIN_NORMAL_DOT = 1 - 1e-10`, `FLAT_AREA_RATIO = 8.0`); `crates/engine/src/display.rs:297` (`facet_shortfall` skips flat patches) | **The count** (N-650) | Engine-only (`display/faces.rs`). At `1e10`, `1 ulp ≈ 1.9e-6 mm` tilts long-vs-short triangles on a far circular bore past `1 - 1e-10`, splitting the cylindrical bore into 140+ isolated triangles; `FLAT_AREA_RATIO = 8.0` then marks the large bore strips as flat, hiding `~47.8 mm³` of cylindrical chord shortfall and shrinking `v_err` from `~500` to `~43`. Fix: translate vertices by patch/mesh center before computing triangle normals in `flat_patches`, or scale normal-dot tolerance with `rounding(reach)`. |
| **6. Exact acceptance `f32` bounds check rejects all `WholeFar` exact bodies `>= 1e8`** | `OnFace`, `RadialHole`, `HoleToNext`, `DeferredRepeat` (`exact` `1e8..1e10` **Refused**), `StepFile` export `>= 1e8` (**Refused**), `Rib` `WholeFar 1e10` (forced to `mesh` **WrongPart**), all `WholeFar` bodies `>= 1e8` (`exact=false`) | `crates/engine/src/exact.rs:416-428` (`lost_display_facets` compares `exact_bounds` to `display_bounds` computed from `f32` GPU vertices in `display.rs:111, 148`); at `1e8`, `f32` ulp is `8 mm >> 2 * CHORD (0.1 mm)` | **Law 1** / frame discipline | Engine-only (`exact.rs` / `display.rs`). The `f32` vertex buffer cannot represent `>= 1e8 mm` in world space without `8 mm` quantization; check exact tessellation bounds in `f64` (before `f32` GPU packing) or store display meshes relative to a per-mesh `f64` origin offset so GPU `f32` vertices stay local. |
| **7. Unbounded `Position` vs sketch limit & direct `BrepOp` kernel limits (DQ note)** | `Shell(DQ-BeveledL)` (`3e9, 1e10` **Refused**); direct `BrepOp::BevelVertex` (**Refused**), `BrepOp::Offset` (`1e8..1e10` **Refused**/timeout), `BrepOp::Hole` (`3e9..1e10` **Refused**/timeout) | `crates/engine/src/sketch.rs:16-19` (`MAX_COORDINATE = 1e8`) vs `crates/model/src/document.rs:1566` (`set_position` allows any finite `f64`); `crates/engine/src/shell.rs:334` (`stock_rounding > PLANE_TOLERANCE = 2e-6` refuses past `~2.25e9 mm`); kernel `offset_brep` / `BrepOp::Hole` at `>= 1e8 / 3e9` | Frame discipline / kernel limit | `Shell` fallback can localize the stock to its center before building flat shells (eliminating the `~2.25e9` cutoff), OR `Document::set_position` can cap position consistently with `MAX_COORDINATE`. Direct kernel `Offset`/`Hole` slowdowns/failures at `>= 1e8` can only be avoided by localizing the operand to origin around the kernel call. |

---

## 5. The table as a test (commits and budget)

Committed in two commits of their own on branch `farframes1`:
- `d59bc848d` — `crates/engine/tests/far_frames.rs`:
  - `every_solid_variant_and_brep_op_has_metadata_and_sketch_limit_holds`: verifies all 31 `Solid` + 19 `BrepOp` entries, `check_coordinate` `1e8` limit, and `StepFile` `1e8` refusal.
  - `far_frames_solid_table`: runs 838 fast cells (405 `exact` + 433 `mesh`) with `LAST_ALLOWANCE` (120 s CPU); holds every broken cell by exact name and count in `KNOWN_SOLID_OUTSIDE` (34 entries), `KNOWN_SOLID_WRONG_PART` (7 entries), and `KNOWN_SOLID_REFUSED` (78 entries), so any repair turns the test red until the fixed cell name is removed.
  - `far_frames_brep_op_table`: runs 26 fast direct unemitted `BrepOp` cells and holds `KNOWN_BREP_REFUSED` (3 entries).
  - Bounded well inside 10 minutes of CPU: ran in **70.87 s** inside the whole `solid-engine` suite (**86.12 s** standalone with `FARFRAMES_DUMP=1`).
  - `#[ignore]` tests hold the **33** expensive cells (28 curved-surface `exact` Solid cells at `1e9..1e10` in `far_frames_expensive_solid_cells` + 5 direct kernel `BrepOp::{Offset, Hole}` cells at `1e8..1e10` taking 27–127 s each in `far_frames_expensive_brep_ops`), all named explicitly in `EXPENSIVE_SOLID_CELLS` and `EXPENSIVE_BREP_CELLS`.
- `3ae99eaa9` — `crates/model/tests/far_frames_documents.rs`:
  - 5 tests (0.05–0.07 s) reproducing Review DQ's `Document::try_sketch_add` vs `Document::set_position` (`1e9` vs `3e9`) and all four Review DJ findings through `solid_model::Document` commands.

---

## 6. Repair priority plan (one page)

Repairs are ordered by severity (**WrongPart** first, then **Outside**, then **Refused / fallback**), grouped by root cause:

1. **Priority 1 — Group 4 (Law 1: `Rib`, `Pattern`, and origin-spanning `Boolean` — eliminates 5 of 7 `WrongPart` cells + `Pattern` refusal)**:
   - *Smallest change*: In `crates/engine/src/mesh_engine.rs`, route `Solid::Rib` (line 782) and `Solid::Pattern` (line 1126) through `boolean_in_stock_frame` and `check_boolean`. In `boolean_in_stock_frame` (line 1148), when `stock` spans the origin (`lo[i] <= 0 && hi[i] >= 0`) but `tool` (or the overlap box) is far off, shift both by the tool/overlap center instead of skipping the shift.
   - *Origin digit cost*: **0 digits** near the origin (`boolean_in_stock_frame` is a no-op when `|center| <= 1` and adds zero spread at home).
2. **Priority 2 — Group 3 (`Sweep` and `Loft` local frames — eliminates the remaining 2 `WrongPart` negative-volume cells + 16 `Outside` cells)**:
   - *Smallest change*: In `crates/engine/src/sweep.rs`, build sweep path points relative to `path.start` (subtract `path_origin` before `sweep_frames` / `Region::transformed`) and add path-frame reach to `count_moves`. In `crates/engine/src/sections.rs`, project all loft sections into the common centroid frame of the sections rather than `sections[0].frame`, and record max section-origin spread in `count_moves`.
   - *Origin digit cost*: **0 digits** near the origin (when path/sections are within ~1e3 mm of origin, added `rounding(reach) < 1e-12`, invisible at the `0.001` display floor).
3. **Priority 3 — Group 1 & Group 2 (Exact `moved_through` for `Boolean`, `Extrude`, `Revolve`, `Loft`, `Sweep` — eliminates 13 `Outside` exact-route cells including DJ 1)**:
   - *Smallest change*: In `crates/engine/src/exact.rs::moved_through`, add arms for: (a) `BrepOp::Boolean`: add `2 * rounding(mid_reach)` whenever the union box midpoint of the operands exceeds `1000.0` (matching `vendor/csg_brep/src/boolean/merge/p1.rs:886`); (b) `BrepOp::{Extrude, Revolve, Loft}`: count max sketch/section coordinate reach as initial `standing`; (c) `BrepOp::Place`: count departure from `0` even on a leaf generator.
   - *Origin digit cost*: **0 digits** near the origin (`Boolean` threshold is `> 1000 mm`, and `rounding(1000) * area ≈ 1e-9 mm³ << 0.001` step; for `1e6` parts at most 0–1 digit only when genuinely out-and-back at `>= 1e8`).
4. **Priority 4 — Group 5 (`display/faces.rs::flat_patches` normal precision — eliminates 7 `Outside` cells on far bores)**:
   - *Smallest change*: In `crates/engine/src/display/faces.rs`, subtract the mesh/triangle centroid (in `f64`) before computing edge cross-products and face normals, or relax `MIN_NORMAL_DOT` by `O(rounding(reach) / edge_len)` so `1 ulp` vertex quantization at `1e10` cannot shatter curved bore strips into "flat" triangles.
   - *Origin digit cost*: **0 digits** near the origin (at home, normal precision is unchanged; at `1e10` restores the true curved shortfall and honest `step=1000`).
5. **Priority 5 — Group 6 & Group 7 (Exact `f32` acceptance check + flat `Shell` localization — eliminates `>= 1e8` exact-route refusals and Review DQ's `3e9` flat-Shell refusal)**:
   - *Smallest change*: In `crates/engine/src/exact.rs:416-428`, compare exact B-rep bounds against `f64` tessellation vertices (not post-`f32` GPU vertices), and carry a `f64` mesh origin offset for GPU rendering. In `crates/engine/src/shell.rs`, localize the stock mesh to its centroid before running the flat-Shell fallback (removing the `~2.25e9 mm` cutoff), and decide in Stage 2 whether `Document::set_position` should also enforce a coordinate ceiling like `sketch.rs` (`±1e8`).
   - *Origin digit cost*: **0 digits** near the origin.
6. **Cannot be repaired without the platform or kernel**:
   - Kernel `vendor/csg_brep`: internal `temporary_brep_transform` shift loss in `boolean/merge/p1.rs`, `offset_brep` failures/timeouts (`BrepOp::Offset` at `>= 1e8`), `BrepOp::Hole` timeouts (`>= 3e9`), `BrepOp::BevelVertex` unimplemented (`refuse_unmade`), and slow curved-surface adaptive tessellation at `3e9..1e10`. Engine workarounds can localize single-body operations (`Offset`, `Hole`, `Shell`, curved primitives) to the origin around the kernel call and count the round-trip, or count the kernel's `Boolean` midpoint shift in `moved_through`, without editing `vendor/`.
   - Platform `makepad_csg`: `Region::transformed` signed-area cancellation (worked around by keeping `sweep.rs` paths local) and `csg::Op::Boolean` world-scale `plane_tolerance` (worked around by `boolean_in_stock_frame` on every triangle Boolean).

---

## 7. Nothing else moves

No source file outside `crates/engine/tests/far_frames.rs` and `crates/model/tests/far_frames_documents.rs` was modified or added. `vendor/` is untouched. `tools/gate/volumes.sh` reports all 39 tracked bodies identical to `tools/gate/volumes.txt`.

---

## Runs on final head (`3ae99eaa9`)

All runs executed offline, release profile, in the foreground, one at a time, with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`:

| Run | Start (UTC) | End (UTC) | Wall (s) | Exit | Counts |
| --- | --- | --- | --- | --- | --- |
| `FARFRAMES_DUMP=1 cargo test --release --offline -p solid-engine --test far_frames -- --nocapture --test-threads=1` (pre-commit identical source) | 2026-12-23T12:35:43Z | 2026-12-23T12:37:11Z | 88 (test 86.12s) | 0 | 3 passed, 0 failed, 2 ignored |
| `cargo test --release --offline -p solid-engine` (whole engine crate, includes `far_frames` in 70.87s) | 2026-12-23T12:44:38Z | 2026-12-23T13:10:14Z | 1536 | 0 | 58 binaries: 560 passed, 0 failed, 2 ignored |
| `cargo test --release --offline -p solid-model --test far_frames_documents` | 2026-12-23T13:10:40Z | 2026-12-23T13:10:40Z | 0.26 (test 0.07s) | 0 | 5 passed, 0 failed, 0 ignored |
| `cargo test --release --offline -p solid-model -- every_tracked_part_round_trips` | 2026-12-23T13:11:23Z | 2026-12-23T13:13:19Z | 116 | 0 | passed (0 failed) |
| `tools/gate/volumes.sh` | 2026-12-23T13:13:54Z | 2026-12-23T13:14:59Z | 65 (235.4s CPU) | 0 | 39 bodies compared, 0 not compared, all as recorded |
| App test binary count check (`ps -Ao command \| /usr/bin/grep -c ...`) | 2026-12-23T13:15:40Z | 2026-12-23T13:15:40Z | <1 | 0 | 0 running |
| N-551 source guards: `cargo test --release --offline -p solid --bin solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 2026-12-23T13:16:01Z | 2026-12-23T13:17:07Z | 66 (test 56.09s) | 0 | 56 passed, 0 failed, 0 ignored, 1657 filtered out |

### Changed files and N-551 guards run

- Changed files (`git diff --name-only main...HEAD`):
  - `crates/engine/tests/far_frames.rs`
  - `crates/model/tests/far_frames_documents.rs`
- N-551 guards run and passed (56/56): `tests::seam::`, `tests::clocks::`, `tests::temp_places::`, `tests::sources::`, `tests::new_features::`, `tests::window::`, `tests::demo_lines::`.

### What was not run and why

- **The app binary, any GUI window, and `demos/*.sh`**: forbidden by brief ("The app, a window and the demos are not yours to run").
- **Whole `solid-model` crate and whole `solid` app test binary** (beyond `far_frames_documents`, `every_tracked_part_round_trips`, and the N-551 source guards): not asked by the brief and no product code in `solid-model` or `solid` was modified.
- **Re-running the 2 `#[ignore]` expensive tests (`far_frames_expensive_solid_cells` and `far_frames_expensive_brep_ops`) on the final head**: omitted from the default suite to stay well inside the 10-minute CPU budget; all 33 expensive cells were previously measured at full `LAST_ALLOWANCE` (120 s) during the initial probe (`probe_raw.tsv`) and first full `far_frames` run (`620.24 s`), and their measured verdicts are recorded in `table_solid_cells.tsv`, `table_brep_op_cells.tsv`, and the ignored test assertions.
- **Any file outside the six permitted directories** (e.g. `../mp/makepad` sources): not read per workspace boundary rules; `BrepOp` variants and behavior were inspected via `vendor/csg_brep_model/src/engine.rs` and `crates/engine/src/exact.rs` inside the current worktree.

---

## Branch state

`git log --oneline main..HEAD`:
```
3ae99eaa9 (HEAD -> farframes1) Add document-level far-frames reproductions for Review DJ and DQ
d59bc848d Add exhaustive far-frames table test over Solid and BrepOp
```

`git status --short`:
```
(clean — no untracked or modified files)
```

Nothing of mine is still running.
