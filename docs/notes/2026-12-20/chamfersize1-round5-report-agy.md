# chamfersize1, round 5: the engineer's report (agy, 07:11 to 07:52), 2026-12-20

Saved by the architect from the engineer's `report-round5.md`, whole and as written. Its logs and tables are in its session folder (`agy/chamfersize1-r4/`).

---

# `chamfersize1`, round 5 hand-back (decisions N-609, N-595, N-069)

- **Branch / worktree:** `chamfersize1` in `/Users/edwardtan/git/solid-new/.worktrees/new/agyC`
- **Previous head -> Final head:** `4b718598` -> `90f45e7e` (3 commits on `chamfersize1`: `97f504fe`, `111cfa38`, `90f45e7e`)
- **Start / end (`date`):** `Sun Dec 20 07:11:01 PST 2026` -> `Sun Dec 20 07:52:18 PST 2026`
- **No product code under `vendor/`, `crates/`, or `app/` was changed (`git diff 97f504fe..HEAD --stat` touches only `app/src/mass_properties/about.rs` and `CHANGELOG.md`).**

---

## 0. Finding from step 2

**None.** Every exact twin built by `chamfersize1` across all 49 cells of `interpolated_lofts_and_exact_twins` and `review_bq_saved_files` matches its independent closed-form hand figure under the equal-distance (`d = 1` along each adjacent face) law to `< 6e-9` mm³. The three volume mismatches on `F1Chamfer`, `F1Side`, and `F1Bottom` were old-law (`d = 1 / tan(α/2)`) expectations in `Part::volume`, and the six refused exact twins (`F1Pair`, `F1Trio`, `F2Pair`, `F2Trio`, `BPair`, `BTrio`) are Layer B refusing a `9.065°` dihedral-angle swing along the Fillet-to-wall arc of the 3-edge tangent chain.

---

## 1. Merge of `main` (`97f504fe`) and the three joined engine files

Merged `main` (`f4a5bd7e`) into `chamfersize1` (`4b718598`) -> `97f504fe`.

- **Conflict (1 file):** `CHANGELOG.md` — both sides added entries at the top of `v0.34.6`. Kept every entry of both sides whole (`main`'s `**Measurements on approximate bodies**` first, `chamfersize1`'s `**Chamfer cuts Size along each face where both faces stay straight across the bevel**` after it); verified `git diff MERGE_HEAD -- CHANGELOG.md` held only the branch's own lines.
- **Auto-merged engine files (3 files, disjoint edits, no overlap):**
  - `crates/engine/src/display.rs`: `chamfersize1` initializes `chamfer_unmeasured: 0` in `display_vertices` (`Mesh { ... }`, line 85); `main` passes `mesh.facet_bounds` into `facet_shortfall`, adds `chord_sag`, unmatched cavity-wall area credit, and sliver `reach` / `f.sag` projection (lines 187–444).
  - `crates/engine/src/exact.rs`: `chamfersize1` copies `mesh.chamfer_unmeasured = properties.chamfer_unmeasured;` into the built `Mesh` (line 369); `main` re-exports `recipe::supported_length` (line 17), calls `origins.record_face_origins(&faces)` (line 231), and constructs `Makers::from_build(&origins.tags, &face_origins, std::mem::take(&mut origins.merged_originals))` (lines 338–342).
  - `crates/engine/src/lib.rs`: `chamfersize1` adds `pub chamfer_unmeasured: usize` to `pub struct Mesh` (lines 349–350); `main` adds `mod finish_spread;` (line 23) and re-exports `EntryName` and `Place` from `pick_words` (line 32).

---

## 2. Step 2 measurement table (`about_cells.tsv`) — before and after

Saved in full (all 49 cells: 43 in `interpolated_lofts_and_exact_twins`, 6 in `review_bq_saved_files`, on both `main` `f4a5bd7e` and merged head `97f504fe`) at `/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamfersize1-r4/about_cells.tsv` (alongside raw `about_main.tsv` and `about_head.tsv`).

- **On `main` (`f4a5bd7e`):** **49 / 49 PASS** (all 49 cells have an exact twin matching `main`'s old-law `Part::volume` figures).
- **On merged head `97f504fe` (before test update):** **40 / 49 PASS, 9 FAIL**:
  - **31 cells identical to `main`** to 9 decimal places (`Stock`, `Fillet`, `Shell`, `Hole`, `Cut`, `Pattern`, `Mirror` across `F1`/`F2`/`R1`/`R2`, plus `F1Square`, `BFillet`, `BShell`), all **PASS**.
  - **18 cells differ between `main` and `97f504fe`** (all listed below):
    - **12 cells with exact twins on both sides** (non-90° straight-face Chamfers moving from `d = 1 / tan(α/2)` to `d = 1`): 3 fail the `F1` exact-twin check (`F1Chamfer`, `F1Side`, `F1Bottom`), while the other 9 (`F2Chamfer`, `R1Chamfer`, `R1Pair`, `R1Trio`, `R2Chamfer`, `R2Pair`, `R2Trio`, `BChamfer`, `BSide`) had already passed `check()` only because the approximate step (`100` or `1000` mm³) hid the old-vs-new difference.
    - **6 cells with no exact twin on `97f504fe`** (`F1Pair`, `F1Trio`, `F2Pair`, `F2Trio`, `BPair`, `BTrio`): refused by Layer B (`"The exact kernel reports that an exact chamfer needs an edge whose angle stays the same along its length."`).
- **On final head `90f45e7e` (after `111cfa38`):** **49 / 49 cells PASS** (plus all 6 fallback builds explicitly checked -> 55 checks in all, 0 failures).

| Cell | Op | Round / k / File | `main` exact & twin V (mm³) | `97f504fe` exact & twin V (mm³) | Twin A (mm²) & Centre (`97f504fe`) | Old expected V -> New hand V (mm³) | Before (`97f504fe`) | After (`90f45e7e`) |
|---|---|---|---:|---:|---|---:|---|---|
| `F1Chamfer` | Chamfer | flat, k=1 | true, 10888.945189900 | true, 10891.781651016 | 3338.474, (0, 23.915, -0.010) | 10888.945189900 -> 10891.781651016 | **FAIL** (+2836.8 steps: `Chamfer 30 x 40 x 14.913 mm, volume 10891.782 mm3 vs 10888.945189900345`) | **PASS** (0.35 steps on twin; 0.34 on mesh) |
| `F1Side` | Side | flat, k=1 | true, 10886.893046674 | true, 10886.289750018 | 3337.904, (-0.021, 23.944, -0.014) | 10886.893046674 -> 10886.289750018 | **FAIL** (-603.0 steps: `Side 30 x 40 x 15 mm, volume 10886.29 mm3 vs 10886.893046673818`) | **PASS** (0.25 steps on twin; 0.34 on mesh) |
| `F1Bottom` | Bottom | flat, k=1 | true, 10899.930543519 | true, 10898.639226815 | 3348.729, (0, 23.954, -0.003) | 10899.930543519 -> 10898.639226815 | **FAIL** (-1291.5 steps: `Bottom 30 x 40 x 15 mm, volume 10898.639 mm3 vs 10899.930543519402`) | **PASS** (-0.23 steps on twin; 0.50 on mesh) |
| `F2Chamfer` | Chamfer | flat, k=2 | true, 87111.561519203 | true, 87134.253208131 | 13353.897, (0, 47.830, -0.020) | 87111.561519203 -> 87134.253208131 | PASS (old exp hidden by step 1000; 0.35 steps) | **PASS** |
| `R1Chamfer` | Chamfer | round, k=1 | true, 17068.435912875 | true, 17086.942805904 | 3843.257, (0, 23.895, 0) | 17068.435912869 -> 17086.942805899 | PASS (old exp hidden by step 1000; 0.34 steps) | **PASS** |
| `R1Pair` | Pair | round, k=1 | true, 17041.079505695 | true, 17059.586398725 | 3816.259, (0, 23.932, 0) | 17041.079505678 -> 17059.586398708 | PASS (old exp hidden by step 1000; 0.39 steps) | **PASS** |
| `R1Trio` | Trio | round, k=1 | true, 16255.681342294 | true, 16274.188235324 | 4405.307, (0, 24.218, 0) | 16255.681342281 -> 16274.188235310 | PASS (old exp hidden by step 1000; 0.41 steps) | **PASS** |
| `R2Chamfer` | Chamfer | round, k=2 | true, 136547.487303002 | true, 136695.542447233 | 15373.028, (0, 47.790, 0) | 136547.487302956 -> 136695.542447191 | PASS (old exp hidden by step 10000; 0.49 steps) | **PASS** |
| `R2Pair` | Pair | round, k=2 | true, 136328.636045563 | true, 136476.691189799 | 15265.035, (0, 47.864, 0) | 136328.636045426 -> 136476.691189661 | PASS (old exp hidden by step 10000; 0.50 steps) | **PASS** |
| `R2Trio` | Trio | round, k=2 | true, 130045.450738355 | true, 130193.505882591 | 17621.227, (0, 48.436, 0) | 130045.450738246 -> 130193.505882481 | PASS (old exp hidden by step 10000; 0.27 steps) | **PASS** |
| `BChamfer` | Chamfer | flat, k=1, `chamfer-large` | true, 10888.945189900 | true, 10891.781651016 | 3338.474, (0, 23.915, -0.010) | 10888.945189900 -> 10891.781651016 | PASS (old exp hidden by step 100; 0.34 steps) | **PASS** |
| `BSide` | Side | flat, k=1, `chamfer-side` | true, 10886.893046674 | true, 10886.289750018 | 3337.904, (-0.021, 23.944, -0.014) | 10886.893046674 -> 10886.289750018 | PASS (old exp hidden by step 100; 0.33 steps) | **PASS** |
| `F1Pair` | Pair | flat, k=1 | true, 10873.374203004 | **false** (refused) | — (hand: 3322.755, (-0.021, 23.967, -0.014)) | twin -> hand 10875.453024 | **FAIL** (`NO_TWIN`: varying angle) | **PASS** (`exact_refused` + fallback & mesh vs hand, max 0.32 steps) |
| `F1Trio` | Trio | flat, k=1 | true, 10087.979624799 | **false** (refused) | — (hand: 3911.764, (-0.022, 24.276, -0.015)) | twin -> hand 10090.058449 | **FAIL** (`NO_TWIN`: varying angle) | **PASS** (`exact_refused` + fallback & mesh vs hand, max 0.28 steps) |
| `F2Pair` | Pair | flat, k=2 | true, 86986.993801468 | **false** (refused) | — (hand: 13291.022, (-0.041, 47.935, -0.028)) | twin -> hand 87003.624194 | **FAIL** (`NO_TWIN`: varying angle) | **PASS** (`exact_refused` + fallback & mesh vs hand, max 0.33 steps) |
| `F2Trio` | Trio | flat, k=2 | true, 80703.837188026 | **false** (refused) | — (hand: 15647.056, (-0.044, 48.552, -0.030)) | twin -> hand 80720.467594 | **FAIL** (`NO_TWIN`: varying angle) | **PASS** (`exact_refused` + fallback & mesh vs hand, max 0.44 steps) |
| `BPair` | Pair | flat, k=1, `together` #6 | true, 10873.374203004 | **false** (refused) | — (hand: 3322.755, (-0.021, 23.967, -0.014)) | twin -> hand 10875.453024 | **FAIL** (`NO_TWIN`: varying angle) | **PASS** (`exact_refused` + fallback & mesh vs hand, max 0.32 steps) |
| `BTrio` | Trio | flat, k=1, `together` #7 | true, 10126.346924913 | **false** (refused) | — (hand: 3796.800, (-0.243, 24.201, -0.229)) | twin -> hand 10128.425785 | **FAIL** (`NO_TWIN`: varying angle) | **PASS** (`exact_refused` + fallback & mesh vs hand, max 0.28 steps) |

(Also verified 6th saved file `BShell`, `m-rect-top-shell.solid.unchecked` #5: exact twin `5012.094691704` on both `main` and `97f504fe`, stock 16 triangles, triangle Shell refused with `"close"` and `"thickness"`, **PASS**.)

---

## 3. Step 3: Independent hand sums for all five Chamfer figures in `Part::volume`

Stock constants (`k = 1`, height `y ∈ [0, 40]`):
- Flat Loft (`16×8` at `y = 0` to `30×15` at `y = 40`, slopes `a = 7/40`, `b = 7/80`): `F = 40·(128 + 240 + 450)/3 = 10906.666666666666` mm³.
- Round Loft (`r = 8` at `y = 0` to `R = 15` at `y = 40`, slope `a = 7/40`): `R = 40·π·(64 + 120 + 225)/3 = 17132.151937576338` mm³.

1. **Flat top Chamfer loss (`Chamfer`, edge `(0, 40, 7.5)`):**
   - Interior dihedral angle `α = π/2 − atan(7/80) = 84.999355402°` (acute).
   - **Old law (`17.721476766321`):** setback `d_old = 1/tan(α/2) = 1.091320825646`.
   - **New law (`d = 1` along each face):** cross-section in `(y, z)` has area `(1/2)·1²·sin(α)` and centroid `y_c = 40 − sin(α)/3`; width `16 + 0.35·y` is linear in `y`, so
     `loss = (sin(α)/2)·(30 − 0.35·sin(α)/3) = 14.885015650279602` -> **`14.885015650280`** mm³.
   - Body volume `F − loss = 10891.781651016387` mm³ vs exact twin `10891.781651016` mm³ (**diff `-3.87e-10` mm³**).
2. **Round top Chamfer loss (`Chamfer`, rim `(0, 40, 15)`):**
   - Interior dihedral angle `α = π/2 − atan(7/40) = 80.073754493°` (acute).
   - **Old law (`63.71602470688`):** setback `d_old = 1/tan(α/2) = 1.190197025212`.
   - **New law (`d = 1` along each face):** cap rail `r_cap = 14`, axial drop `dy = 1/hypot(1, 7/40) = 0.9850368416`, wall rail `r_w = 15 − (7/40)·dy = 14.8276185527`; frustum difference
     `loss = (π·dy/3)·((15² + 15·r_w + r_w²) − (14² + 14·r_w + r_w²)) = 45.209131677434549` -> **`45.209131677435`** mm³.
   - Body volume `R − loss = 17086.942805898903` mm³ vs exact twin `17086.942805904` mm³ (**diff `+5.10e-9` mm³**; also holds `R1Pair` `17059.586398708` vs `17059.586398725` and `R1Trio` `16274.188235310` vs `16274.188235324`).
3. **Flat `Bottom` whole body (edge `(0, 0, 4)`):**
   - Interior dihedral angle `α = π/2 + atan(7/80) = 95.000644598°` (obtuse).
   - **Old law (`10899.930543519402`):** setback `d_old = 1/tan(α/2) = 0.916320825646` (loss `6.736123147265`).
   - **New law (`d = 1` along each face):** `loss = (sin(α)/2)·(16 + 0.35·sin(α)/3) = 8.027439852130996` -> `F − loss = 10898.6392268145355` -> **`10898.639226814536`** mm³.
   - Exact twin `10898.639226815` mm³ (**diff `+4.64e-10` mm³**).
4. **Flat `Side` whole body (edge `(11.5, 20, 5.75)`):**
   - Outward normals `n_x = (1, −a, 0)/hypot(1, a)` and `n_z = (0, −b, 1)/hypot(1, b)` give interior dihedral angle `α = π − acos(a·b/(hypot(1,a)·hypot(1,b))) = 90.860951208°` (obtuse), edge length `L = 40·hypot(1, 7/40, 7/80) = 40.758434709886` mm.
   - **Old law (`10886.893046673818`):** setback `d_old = 1/tan(α/2) = 0.985085343131` (loss `19.773619992850`).
   - **New law (`d = 1` along each face):** by Cavalieri's principle between parallel caps `y = 0` and `y = 40`, `loss = L·sin(α)/2 = 20.376916648818224` -> `F − loss = 10886.2897500178478` -> **`10886.289750017848`** mm³.
   - Exact twin `10886.289750018` mm³ (**diff `+1.53e-10` mm³**).
5. **Flat `Square` whole body (`16×8×40` box, edge `(0, 40, 4)`):**
   - Dihedral angle `α = 90°`; `1/tan(45°) = 1`, both laws agree: `16·8·40 − 16/2 =` **`5112.0`** mm³ (unchanged; exact twin `5112.000000000`, diff `0`).

---

## 4. Step 4: The six cells with no exact twin (`F1Pair`, `F1Trio`, `F2Pair`, `F2Trio`, `BPair`, `BTrio`)

### Which part of the edge Layer B refuses on, and why it is the intended reach

On the flat Loft with `Fillet 1` (radius `R = 2` on bottom `+Z` edge `(0, 0, 4)`), the side-edge Chamfer pick at `(11.5, 20, 5.75)` expands via tangent continuity to a **3-edge chain** of total length **`48.053818` mm** (verified on `main` via `FinishRun { owner: 6, picked: 1, edges: 3, length: 48.05381817603918 }`, matching our closed-form sum `48.053818362` mm):

1. Straight side edge (`+X` wall / `+Z` wall, `y = 1.825666..40`): `38.898152` mm, constant dihedral angle `90.860951°`.
2. **Fillet-to-`+X`-wall arc** (`y = 0..1.825666`, where `Fillet 1`'s cylindrical surface meets the tilted `+X` plane): `2.988308` mm. Along this arc, the Fillet normal rotates smoothly from the `+Z` wall normal to the bottom cap normal while the `+X` wall normal stays fixed, so the interior dihedral angle swings continuously from **`90.860951°`** to **`99.926246°`** — a **`9.065294°` variation along a single edge**.
3. Bottom `+X` edge (`y = 0`, `z = -4..2.167358`, bottom cap / `+X` wall): `6.167358` mm, constant dihedral angle `99.926246°`.

Layer B (`chamfer_prepare` -> `inspect_chamfer_edge`) refuses edge 2 with `"The exact kernel reports that an exact chamfer needs an edge whose angle stays the same along its length."` **This is the exact reach Layer B was meant to have (N-465, N-477):** no single constant-radius rolling ball can keep `Size = 1` along both faces across a `9.065°` angle swing (and one adjacent face is the curved Fillet cylinder). On `main`, the exact kernel rolled a radius-1 ball round all three edges, cutting `0.985` mm on edge 1, varying along edge 2, and `0.840` mm on edge 3.

### How all six cells are held in `app/src/mass_properties/about.rs`

No assertion was deleted and no cell was dropped. For all six cells (`F1Pair`, `F1Trio`, `F2Pair`, `F2Trio`, `BPair`, `BTrio`):

1. `exact_refused(&d, id)` runs `MeshEngine::new().build_within(...)`, asserts `!m.exact`, and asserts `m.approximation_reason() == Some("The exact kernel reports that an exact chamfer needs an edge whose angle stays the same along its length.")`.
2. `flat_pair_trio_hand(hole, k)` computes an **engine-independent 9-field reference** `[30k, 40k, 15k, V, V/1000, A, Cx, Cy, Cz]` by singularity-free composite Simpson quadrature (`n = 400` per sub-interval, parameterized by Fillet arc angle `φ ∈ [0, φ_max]` to avoid the vertical-slope singularity at `y = 0`, plus `y ∈ [y_tan, 40]` split at the off-centre hole exit `y = 120/7`; verified against `n = 1000` to `dV ≤ 1.73e-6` mm³, `dA ≤ 4.15e-3` mm², `dC ≤ 1.19e-9` mm):
   - `F1Pair` / `BPair` (`k = 1`): `V = 10875.453024`, `A = 3322.755497`, `C = (-0.020606, 23.967257, -0.013759)` (triangle build: `10875.444089`, `-0.0089` mm³; written `about 10900 mm3 | Mass about 10.9 g | about 3000 mm2, centre (0, 24, 0)` holds within `0.32` of a step — and also within `0.32` of a step of the 3-edge `d = 1` estimate `~10870.94` mm³).
   - `F1Trio` (`k = 1`, centred dia-5 hole): `V = 10090.058449`, `A = 3911.763907`, `C = (-0.022210, 24.276055, -0.014830)` (written `about 10100 mm3 | Mass about 10.1 g | about 4000 mm2, centre (0, 24, 0)`, max `0.28` steps).
   - `F2Pair` (`k = 2`): `V = 87003.624194`, `A = 13291.021988`, `C = (-0.041212, 47.934514, -0.027519)` (max `0.33` steps).
   - `F2Trio` (`k = 2`): `V = 80720.467594`, `A = 15647.055630`, `C = (-0.044420, 48.552111, -0.029659)` (max `0.44` steps).
   - `BTrio` (`k = 1`, off-centre dia-5 hole at `[3, 3]`): `V = 10128.425785`, `A = 3796.800182`, `C = (-0.243392, 24.201446, -0.229364)` (max `0.28` steps).
3. Both the `MeshEngine::new()` fallback build (`*Fallback`) and the `MeshEngine::mesh_only()` build are checked through `check(...)` against `flat_pair_trio_hand` across all 9 Properties fields.

---

## 5. Step 5: Repository-wide search for figures moved by our law (N-595)

Exhaustively scanned all 1,218 `.rs`, `.sh`, `.txt`, `.md`, `.solid`, and `.solid.unchecked` files across `README.md`, `demos/`, `tools/gate/`, `samples/`, `app/`, `crates/`, and `vendor/csg_brep_model/tests/`, plus all 235 tracked `.solid` files containing `"chamfer"` (0 new `.solid` chamfer files added on `main` since round 4).

| File | Line(s) | Figure(s) | Law | Changed in round 5? | Why |
|---|---|---|---|---|---|
| `app/src/mass_properties/about.rs` | 136 | Round Loft top Chamfer loss `63.71602470688` -> `45.209131677435` | old -> new | **Yes (`111cfa38`)** | 80.074° acute conical Loft rim; was `1/tan(α/2)`, updated to closed-form `d = 1` |
| `app/src/mass_properties/about.rs` | 138 | Flat Loft top +Z Chamfer loss `17.721476766321` -> `14.885015650280` | old -> new | **Yes (`111cfa38`)** | 84.999° acute tapered Loft cap edge; was `1/tan(α/2)`, updated to closed-form `d = 1` |
| `app/src/mass_properties/about.rs` | 150 | `Bottom` whole body `10899.930543519402` -> `10898.639226814536` | old -> new | **Yes (`111cfa38`)** | 95.001° obtuse tapered Loft bottom edge; was `1/tan(α/2)`, updated to closed-form `d = 1` |
| `app/src/mass_properties/about.rs` | 151 | `Side` whole body `10886.893046673818` -> `10886.289750017848` | old -> new | **Yes (`111cfa38`)** | 90.861° obtuse tapered Loft side edge; was `1/tan(α/2)`, updated to closed-form `d = 1` |
| `app/src/mass_properties/about.rs` | 152 | `Square` whole body `5112.` | both | No | 90° rectangular box edge; both laws equal |
| `crates/model/tests/loft_grids.rs` | 670–671 | Conical Loft rims `17108.249129`, `17086.942806` | new | No (already updated in round 4 `1ae9eb91`) | Already updated to `d = 1` closed-form hand figures in round 4 |
| `crates/engine/tests/chamfer_size.rs` & `vendor/csg_brep_model/tests/chamfer_size.rs` | whole files | 60°/120°/150° prisms, cone rims, wedge, Fillet chains | new | No | Branch's own new-law tests |
| `crates/model/tests/chamferend.rs` & `chamferend/cells.txt` | 280; 114 rows | Chamfer removed volumes ending up to conical Loft / torus arc | both | No | Chamfer is on a 90° box edge ending up to the Loft/torus wall; both laws equal |
| `crates/model/tests/refsay.rs` & `refsay/cells.txt` | 13–24, 86–87 | Chamfer ending at Loft/Sweep/cylinder side (`50.000`, `76450`) | both | No | Chamfer is on a 90° box/extrusion edge; both laws equal |
| `crates/model/tests/loftsides.rs` & `loftcopies.rs` | 270; 149 | Tapered Loft top-edge Chamfer reopen check | n/a | No | Asserts reopen == saved self-consistency only; no hardcoded volume/area/centre/size |
| `crates/model/tests/loftnames.rs` | 272–288 | Straight square Loft side Chamfer (`10.`) | both | No | Equal-square straight Loft, 90° edge; both laws equal |
| `app/src/mass_properties/about/digits.rs` | 378 | `oblique_support_planes` Chamfer 3 at `(0, 0, 10)` (`cy = 139/39`) | both | No | Right-triangular prism, Chamfer on the 90° `(0, 0, z)` edge; both laws equal |
| `crates/model/tests/copywords/chamfer.solid` | item 6 | Straight 10×10 Loft + perpendicular Hole rim Chamfer | both | No | 90° hole rim on straight Loft; both laws equal |
| `tools/gate/volumes.txt` | 20, 31, 38–42 | 7 Chamfer bodies (`bracket`, `enclosure`, `pb2`, `pillow*`) | both | No | All 90° flat/cylinder-rim edges; all 39 bodies match `volumes.txt` |
| `demos/v0.4.sh`, `v0.6.sh`, `v0.9.sh`, `v0.14.sh`, `v0.16.sh`, `v0.21.sh`, `v0.26.sh`, `v0.28.sh`, `v0.34.sh` | various | Demo Chamfer volumes | both | No | All Chamfers on 90° box/plate/flange/hole-rim edges (34/34 demos passed) |
| `README.md` | 6, 57, 117 | Tour & sample descriptions | n/a | No | No numeric Chamfer volume/area/centre/size figure |
| 235 tracked `.solid` files with `"chamfer"` | all | 249 Chamfer rows | both | No | 0 non-90° exact Chamfers across all 235 tracked `.solid` files (0 new since round 4) |

No other test, fixture, demo, table, or doc file in the repository holds a figure moved by our law.

---

## 6. Runs on final head `90f45e7e`

All runs with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, in the foreground:

| Run | Command | Start -> End (`date`) | Exit | Passed | Failed | Ignored | Wall seconds | Notes |
|---|---|---|---:|---:|---:|---:|---:|---|
| 1 | `cargo test --release --offline -p solid -- mass_properties::` | `07:33:19` -> `07:46:54` | 0 | 39 | 0 | 0 | 762 s (`12m42s`) | Includes 64 s build + 695.00 s tests; `interpolated_lofts_and_exact_twins` and `review_bq_saved_files` both `ok` |
| 2 | `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | `07:46:54` -> `07:48:52` | 0 | 49 | 0 | 0 | 57 s | 56.85 s tests; all seven guards `ok` |
| 3 | Step 5 touched tests | — | — | — | — | — | — | None outside `app/src/mass_properties/about.rs` (covered by Run 1) |

---

## 7. Take-outs (each restored immediately)

1. **Old Chamfer figures put back in `app/src/mass_properties/about.rs` on final head `90f45e7e`** (`63.71602470688`, `17.721476766321`, `10899.930543519402`, `10886.893046673818`):
   - Command: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid -- mass_properties::about::interpolated_lofts_and_exact_twins --exact`
   - Result: **FAILED** (exit 101, 0 passed, 1 failed, 0.06 s test):
     ```text
     thread 'mass_properties::about::interpolated_lofts_and_exact_twins' panicked at app/src/mass_properties/about.rs:382:25:
     Chamfer 30 x 40 x 14.913 mm, volume 10891.782 mm3 vs 10888.945189900345
     ```
   - Restored immediately via `git checkout HEAD -- app/src/mass_properties/about.rs`.
2. **New Chamfer figures put into `main`'s copy of `app/src/mass_properties/about.rs` on `main`'s engine/facade** (`45.209131677435`, `14.885015650280`, `10898.639226814536`, `10886.289750017848`):
   - Command: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid -- mass_properties::about::interpolated_lofts_and_exact_twins --exact`
   - Result: **FAILED** (exit 101, 0 passed, 1 failed, 48 s wall / 0.06 s test):
     ```text
     thread 'mass_properties::about::interpolated_lofts_and_exact_twins' panicked at app/src/mass_properties/about.rs:355:21:
     Chamfer 30 x 40 x 14.905 mm, volume 10888.945 mm3 vs 10891.781651016387
     ```
   - Restored all 8 files immediately via `git checkout HEAD -- ...`.

The figures distinguish the two laws cleanly in both directions.

---

## 8. Checks not run

- Whole crates of `solid`, `solid-model`, `solid-engine`, and `makepad-csg-brep-model`, `tools/gate/volumes.sh`, `tools/gate/demos.sh`, and hidden app windows (explicitly excluded from this round's runs; no product code under `vendor/`, `crates/`, or `app/` changed in this round).

---

## 9. Git state on hand-back

`git log --first-parent --oneline 4b718598..HEAD` (`git log --oneline 4b718598..HEAD` lists 259 commits: these 3 plus the 256 commits from `main` `f4a5bd7e` merged in `97f504fe`):

```text
90f45e7e (HEAD -> chamfersize1) Note tapered Loft side-edge chamfer over fillet opening as about in CHANGELOG (N-609)
111cfa38 Update mass_properties::about chamfer hand figures and refused-twin checks (N-609)
97f504fe Merge branch 'main' into chamfersize1
```

`git status --short`:

```text
(empty)
```
