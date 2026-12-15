# loftflip1, stage 1 (a measurement): the hand-back (Codex, gpt-6.3-astra, high effort; 00:58 to 01:12 on 2026-12-15)

Session `01a278ec-428c-7881-addc-100c21bb659e`, worktree `.worktrees/new/reviewP`, branch `loftflip1` at `main` `15c38d57`; no source changed. The last message first, then the report as written (its links point into the session's folder; the tables, scripts, four parts and four pictures kept are in `loftflip1-stage1-evidence/`, the full table gzipped).

## Last message

[Report](</private/tmp/claude-501/s/283008210176/scratchpad/codex/loftflip1/report.md>) · [Full measurement table](</private/tmp/claude-501/s/283008210176/scratchpad/codex/loftflip1/table.tsv>) · [Pictures](</private/tmp/claude-501/s/283008210176/scratchpad/codex/loftflip1/pics>)

**Finding 4 reproduced.** The fault also occurs with ordinary Top and Right sketches paired with offset planes whose world axes agree.

| Result | Cells |
|---|---:|
| Exact | 2,700 |
| Approximate, recoverable by correcting frames | 5,850 |
| Approximate, outside the current exact profile support | 5,130 |
| Correctly refused | 480 |
| **Total** | **14,160** |

All 13,680 built pairs admit a mathematically exact solid. **No wrong Loft volume, twist or mirror reversal was detected.** Every displayed volume was within one display increment of its hand figure.

The tester’s loft measured 17,132.152 mm³ exact and about 17,130 approximate. The Cut measured 64,570 exact and about 64,600 approximate, against 64,570.433 by integration.

Fillet, Chamfer and Linear Pattern remained available but lost precision. Shell became approximate on both inputs. The flipped loft refused a reference plane and produced a fixed face sketch that cannot follow the part.

The principal cause is `crates/engine/src/exact/recipe.rs:414–428`, with a second restriction at `1021–1027`. The recipe compares stored frames and grid origins. The existing facade can accept sections expressed in a common grid.

**Proposed law:** Two separated parallel sections with the same placed outlines must give the same body, exactness and section identities regardless of how either sketch grid was made, turned, reversed or translated.

Estimated repair size is two to four engineer-days for the currently supported profile families, including saved-pick regression checks. The report details the naming risks, evidence and unrun probes.

Release build passed. All 39 hidden windows quit cleanly and were confirmed gone. No source changes, no commit, no test suite run, and `git status --short` is empty.

## The report

# Loft between two sketches on parallel planes

Measurement on 2026-12-15, branch `loftflip1`, `15c38d57cb3c04b1344a186e05d229809e8ec75b`. Stage 1 only. No change to the repository.

**Finding 4 reproduces.** The back face reverses a grid axis. Even a pair with identical world axes can lose exactness. Try Sketch Top and a Plane 40 above Top, or the same on Right. A sideways difference between grid origins gives a third way to lose exactness even when the circles are coaxial. The triangular Loft joined the intended outlines in every measured case. The consequences include an unavailable reference plane, a sketch that stays behind, and coarser measurements on later features.

**Proposed law.** For two separated parallel sections, the same placed outlines must give the same body, exactness and section identities regardless of how either sketch grid was made, turned, reversed or translated.

## Counts and evidence

[Full table](table.tsv) · [Front](Front.tsv) · [Top](Top.tsv) · [Right](Right.tsv) · [counts and arithmetic](stats.txt). Each small table has the first route down the left and second across the top. “10 exact” means ten exact of sixteen, the other six limited by profile. “encoding” means the world axes agree but the stored plane and rotation differ. “origin” means the origins drift sideways. Flip, turn, encoding and origin have zero exact cells. A flip can also include a turn. Counts are by ordered construction, including controls, not weighted by use.

| First axis | Exact | Approximate, same outlines supported in a common grid | Approximate, profile outside today's exact recipe | Refused |
|---|---:|---:|---:|---:|
| Front | 1,220 | 1,630 | 1,710 | 160 |
| Top | 740 | 2,110 | 1,710 | 160 |
| Right | 740 | 2,110 | 1,710 | 160 |
| Total | 2,700 | 5,850 | 5,130 | 480 |

**14,160 cells. 13,680 bodies. 10,980 approximate. Zero wrong bodies or displayed Loft volumes detected.** All 13,680 separated pairs admit an exact mathematical solid. Thus by geometric possibility the approximate split is 10,980 possible and zero impossible. By what can be recovered through today's exact recipe alone the split is 5,850 and 5,130. The latter are differently sized or sideways displaced slots and D profiles. A common grid alone cannot make that branch accept them. None of the 480 invalid pairs produced a body. An invalid pair is outside this Loft command, without any claim about general surface modeling.

| Outline | Exact | Approximate, frame alone | Approximate, shape limited | Refused |
|---|---:|---:|---:|---:|
| Circle | 1,080 | 2,340 | 0 | 120 |
| Rectangle | 1,080 | 2,340 | 0 | 120 |
| Slot | 270 | 585 | 2,565 | 120 |
| D with one arc | 270 | 585 | 2,565 | 120 |

Of the 5,850 recoverable cells, 3,600 have reversed normals, 660 a turn with the same normal, 1,240 aligned axes in different representations and 350 an origin rejected by the perpendicularity test. These are first failing conditions. In the whole table 3,600 built pairs point inward, 2,160 outward, and 7,920 the same way. All inward and outward pairs were approximate. Sketch normals need not point inward to enclose a volume. `normal_relation` records this literally, `separated_parallel` the geometric test, `order` the resulting section order by sketch number. The latter can reverse the click order.

### How to read or repeat the measurement

- The lists come from `crates/engine/src/sketch.rs:26–59` (Xy, Xz, Yz), `app/src/planes.rs:194,227–234,363–375,428–439` and `crates/model/src/document/planes.rs:16–30,64–95` (Base, Face, Midway). The box list is `vendor/csg_brep_model/src/names.rs:96–99`. The probe enumerates the six actual named flat supports with `Mesh::sketch_support` and chooses them by signed normal. Front/back are ±Z, top/bottom ±Y, right/left ±X. See `crates/engine/src/placement.rs:46–66`, `face_plane.rs:210–232,251–332`, `app/src/finish/face_sketch.rs:15–31,45–87`. A face may also be unnamed, measured separately on the Loft.
- Per axis the 17 routes are plain sketch at zero (`base`), Plane from base at 0, positive and negative offsets (`zero`, `+`, `-`), plain sketch moved normally (`moved`), Plane on either face (`face±`), sketch directly on either (`direct±`), Plane midway in either pick order (`mid±`, suffix gives first face), Plane 5 inward or outward from either face (`in±`, `out±`), a sketch turned +90° about the positive normal (`turn`), and a sketch with sideways grid shift (`shift`, +9 or +17 along u). Nonzero stations are 40 for the first route and 80 for the second, negated for `-`. Independent hidden 40 × 20 × 30 boxes are positioned so the requested plane lands at its station. This separates even like routes. The four zero/zero choices per axis remain coplanar.
- All 17 × 17 ordered pairs on each axis, plus each of six ordered unequal axes with base/+ , direct−/mid+ and face+/direct+. Each has four shapes × two sizes × two centre arrangements. The unequal axes are perpendicular. The script constructs real documents through `Document`, resolves supports, draws in each local grid to hold the intended world outlines, calls `loft_candidate`, commits the ordered kind for separated pairs and submits the tagged recipe. Invalid candidates go straight to evaluation without inserting a row. Each cell uses the final `DisplayWorker::poll` reply, including retained previews, with a distinct job ID within the batch. See `crates/engine/src/display_worker.rs:240–254,394–449,455ff`. This bypasses the window's preliminary command check in the matrix. Window probes exercised that check.
- [matrix.rs](matrix.rs) and [extra.rs](extra.rs) produced [raw.tsv](raw.tsv) and [extra.tsv](extra.tsv). The second adds zero and moved in either slot. [compile.py](compile.py) and [extra.py](extra.py) link the locally built release libraries. [summarize.py](summarize.py) combines, checks uniqueness, validates the figures and writes the table and three smaller grids. Set MEASURE_DIR to this folder and run the scripts from the worktree root. The compiler paths in the scripts match this build. Per-cell text is reconstructed from the final mesh and the window formatters, including `shown_volume`, area, centre, mass, description and receipt. An empty notice or build field means no words there. Refusals retain the selection. This is not a transcript of 14,160 windows. Four saved D examples matched all five Properties fields by string comparison. The `.ui` files give actual remote trees, `.trace` files the interactions, and `pics/` the GPU grabs.
- [window.py](window.py), [examples.py](examples.py), [ops.py](ops.py), [picks.py](picks.py), [invalid.py](invalid.py) and [capcheck.py](capcheck.py) cover the window work, some of which was interactive through the remote client. Start from the tester's copied stock or the prepared items in [parts](parts/). The app and remote were built together once, release, offline, both thread limits 4. [Build output](build.txt) has warnings. The warm target held libraries from two Rust versions. Initial probe links failed until I matched the engine fingerprint to the model used by this build. No reinstall or second cargo build.

## Volumes and shape

In the positive base grid the reference points are (2,3) and either (2,3) or (8,0). For D this point is the centre of the semicircle and of the bounding box. Let r = 8, R = 8 or 15, h = absolute station difference. At fraction t the linear scale is r + t(R − r), independent of lateral translation. Integrating the area gives **k h (r² + rR + R²) / 3**. Circle k = π. Rectangle 2r × r gives 2. A slot has width r and cap centres r apart, giving 1 + π/4. D has a rectangle r × 2r to the left of its diameter and a semicircle of radius r on the right, giving 2 + π/2.

| h = 40 mm | Equal hand mm³ | 8 to 15 hand mm³ | Shown common grid | Shown flipped | Shown quarter turn |
|---|---:|---:|---|---|---|
| Circle | 8042.477193 | 17132.151938 | 17132.152 | about 17130 | about 17130 |
| Rectangle | 5120 | 10906.666667 | 10906.667 | about 10906.667 | about 10906.667 |
| Slot | 4570.619298 | 9736.371318 | about 9700 | about 9700 | about 9740 |
| D | 9141.238597 | 19472.742635 | about 19470 | about 19470 | about 19470 |

The three shown columns use Front moved to +, face− and turn, different sizes with centres in line. Raw triangular circle volume there is 17110.415416. Properties adds a facet correction before rounding. See `crates/engine/src/digits.rs:269–301,342–357` and `app/src/mass_properties.rs:29–72,106–124`. The largest absolute displayed miss was 0.546 of a display increment rounded up, within the one-increment rule. Exact raw volumes missed by at most 0.00000067 mm³ in the recorded figures. The “about” figures can differ between equivalent grids.

Every mesh was sliced numerically at half height by intersecting its triangle edges with that plane. The maximum distance residual of those samples against the expected mid-outline was 0.009932 mm for circles and D, 0.006828 mm for slots, and zero to recorded precision for rectangles. The D test checks which side carries the arc. Compare [flip](pics/arc-face--true.png), [turn](pics/arc-turn-true.png) and [control](pics/arc-+-true.png). The flat spine and curved side stay on their respective sides. The mesh maps each point to the common grid, reverses negative winding, starts at the ray to the right of the centroid and matches perimeter fractions including corners (`crates/engine/src/sections.rs:101–136,155–187,223–295`). The small slot difference above is consistent with polygon sampling. No evidence of twisted correspondence in these probes.

## What the window said

I drew both circles and made Loft in hidden release windows, starting with the tester's stock. [Front −40](parts/from-front.solid) stores centres (50,10) and (50,10). [Back-face Plane](parts/from-face.solid) and [direct back sketch](parts/direct.solid) store (50,10) and (−50,10). All put the same circles at world (50,10,0) and (50,10,−40). [Midway](parts/midway.solid) with the front face picked first yielded 8566.076 at h = 20. [Top](parts/base-Top.solid) and [Right](parts/base-Right.solid) plus a positive 40 offset both showed about 17130.

In [the exact window](pics/from-front.png) and [the flipped window](pics/from-face.png) the final bar read “Loft 1: 2 sections: Sketch 3, Sketch 2”, Properties gave “2 sections: Sketch 3, Sketch 2”, and the Loft row had **no settled notice**. During evaluation the tree said “checking exact geometry: the exact body is still being built”. Final Properties were

| Field | Front −40 | Back face |
|---|---|---|
| Measure | 30 x 30 x 40 mm, volume 17132.152 mm3 | about 30 x 30 x 40 mm, about 17130 mm3 |
| Mass | Mass 17.132 g | Mass about 17.13 g |
| Area and centre | area 3842.109 mm2, centre (50, 10, -23.936) | about 3840 mm2, centre (50, 10, -23.9) (approximate) |
| State | empty | approximate: the exact loft needs aligned sections with one outline |

The full table's other sentences and totals are below. These are final states or refusals, independent of which transient previews arrived.

| Count | Words |
|---:|---|
| 8,800 | approximate: the exact loft needs aligned sections with one outline |
| 560 | approximate: the path between sections is not perpendicular to the sketch |
| 1,620 | approximate: these loft sections need triangles |
| 288 | The loft section planes must be parallel. |
| 192 | Two loft sections lie on the same plane. |

The last two appeared in the bar with no Loft row in [invalid.txt](invalid.txt). For words see `app/src/sections.rs:60–70,128–148`, `app/src/combine.rs:109–124,217–231,486–537`, `crates/engine/src/approximation.rs:65–68,86–104` and the recipe below.

## What it costs afterwards

Fresh copies of the same Ø16–30 case, stock and plane hidden to pick the loft, stock present for Cut. Front rim is Ø16, back rim Ø30. Default sizes from `app/src/finish.rs:62–65`. [Operations](ops.txt), [saved pick evidence](picks.txt), [support check](capcheck.txt) and individual trees including [flip Fillet](flip-fillet.ui), [exact Fillet](exact-fillet.ui), [flip pattern](flip-linear.ui), [flip Cut](cut-flip.ui) and [exact Cut](exact-cut.ui).

| Operation | From Front −40 | From back-face Plane |
|---|---|---|
| Fillet 2 on front / back, separately | exact 17104.796 / 17017.324 | about 20000 / about 20000 |
| Chamfer 1 on front / back, separately | exact 17115.182 / 17068.436 | about 17100 / about 17100 |
| Shell 2 opening the small cap | about 6000, kernel offset warning | about 6000, original alignment warning |
| Sketch on small cap | “Sketch on the section cap of Loft 1” | fixed sketch |
| Plane on small cap | “Created Plane 3 from the section cap of Loft 1” | refused, “A plane needs a named flat face on an exact body” |
| Linear Pattern along X, 3 at 40 | exact 51396.456 | about 51400 |
| 100 × 20 × 40 stock minus Loft | exact 64570 | about 64600 |

Both sides created the finish rows. The bar said “Created Fillet 1”, “Created Chamfer 1”, “Created Shell 1”, “Linear Pattern 1: 3 of Loft 1 along X, 40 mm apart” and “Cut 1: Extrude 1 minus 1 body”. The flipped results kept the original alignment warning. “1 edge picked” became “1 edge picked. How far Fillet 1 runs on round the edges tangent to it is not known on an approximate body” with the same sentence for Chamfer 1. See `crates/model/src/document/finish_edges.rs:145`. Even the centre is coarse, (100, 0, 0) on the approximate front Fillet and (0, 0, 0) on the back. The exact input Shell ended with “approximate: the exact kernel could not offset the shell walls inward by 2 mm” (`crates/engine/src/exact.rs:124`). A grid repair alone cannot promise an exact Shell.

The fixed sketch said “Sketch fixed where the face is now. The face has no lasting name because its body is built from triangles. It will not follow the part. Use Replace Reference when the face can be named.” The tool strip read “Fixed sketch: no snaps or dimensions to the part”. On the exact cap the saved sketch is linked, yet the strip also said “Part references need an exact support body” when no edges were available ([capture](pics/support-exact.png), `app/src/refresh.rs:708–722`). Attachment does not guarantee projectable edges. Drawing a circle after the support check worked on both.

Pattern hand volume is 3 × 17132.1519375763 = 51396.455813 mm³. The Cut clips the circles to a 20 mm strip. With depth z from the small end, r = 8 + 7z/40. Removed area is πr² through r = 10, then 2(10√(r²−100) + r² asin(10/r)). Subtract its integral from 80000. Simpson sums with 10,000 and 100,000 intervals both gave 64570.432623 mm³ to six decimals. The approximate Cut's figure is consistent at its precision. The exact Cut's last shown digit is tens.

## Decisions and risk for stage 2

1. `crates/model/src/document/sketch/sections.rs:65–84` orders from the first selected sketch's displayed normal (`crates/engine/src/sections.rs:31–37`). `crates/model/src/document/attachment.rs:445–468` supplies known frames and defers face resolution. `crates/model/src/document/planes.rs:195–213` calls `SketchFrame::reference` in `crates/engine/src/face_plane.rs:160–172`. This returns Xy plus a rotation even for Xz or Yz. Midway uses the first grid. A direct sketch can retain Xz or Yz. Thus Xz with zero rotation and Xy rotated −90° about X can be the very same Top grid. Right gives Yz versus Xy rotated +90° about Y.
2. `crates/engine/src/sections.rs:54–99` checks one simple outline, finite placement, squared cross product of normals ≤ 1e−18, steps of at least 1e−8 and monotone order. It accepts either normal sign. Nonparallel and coplanar pairs fail before any useful body. The triangle builder uses this same geometric check.
3. `crates/engine/src/exact/recipe.rs:414–428` requires exactly two, literal equality of the plane enums and Euler arrays, and one first outline **before** validation. Then `normal_span` at 1021–1027 rejects any component of origin displacement left over by normal projection above 1e−10. That tests the grid origins, not the drawn centres. At 429–487 equal profiles take Extrude. Unequal profiles take only two circles or two rectangles, including exact axis-aligned rectangular paths (`rectangle_bounds`, 1037ff). Mixed round/straight and other unequal paths have separate refusals. `mesh_engine.rs:414–432` retains a successful preview with the unsupported reason.
4. `vendor/csg_brep_model/src/engine.rs:1240–1251,1492–1498` explicitly rejects a graph section's own 3D frame. It constructs a shared basis with origins along its normal, degree one for two sections. Lower-level `ops.rs:386–401` accepts (Sketch, Frame) pairs, flattens the curves, insists on equal counts and calls the capped skin. `vendor/csg_brep/src/sweep/api_surfaces.rs:93–132,162–206` consumes 3D curves. The existing graph route can take re-expressed 2D sections with frame None and signed heights. Equal curve counts alone do not establish correct correspondence. No new kernel route was tried.
5. In a candidate repair, validate first. Using first axes u,v,n and origins o₁,o₂, retain signed height n·(o₂−o₁). For every second point (x,y) take q = o₂−o₁ + x u₂ + y v₂ and coordinates (u·q,v·q). Account for both in-plane translation and determinant sign. Map circle centres and preserve radii. Map rectangle corners before testing rectangularity. For paths preserve line endpoints, arc through-points, orientation, seam and original curve identity. Compare cyclic and reversed outlines geometrically when recognizing a true extrusion. Guard roundoff from quarter turns without merging real offsets, erasing a deliberate rotation or silently converting a rotated rectangle to its bounds. Preserve the existing exact path for unchanged frames, including Right's kernel scale (`sketch.rs:44–59`). Leave unsupported correspondence approximate with the specific reason.
6. The direct equality gate is in the recipe. Other consumers rely on **order and identity**. `crates/model/src/document.rs:994–1019,1052–1058` tags ordered sketch IDs and first-section curves. `crates/engine/src/names.rs:306–315,389–398` tests origin membership and uses the first frame for item-local picks. `vendor/csg_brep_model/src/names.rs:140–149` identifies start/end caps by height. `crates/engine/src/exact/names.rs:162–174` maps Start/Bottom and End/Top to section IDs and drops other Loft roles here. All 2,700 exact meshes had two named faces and zero named edges, every approximate mesh had zero of both. This is the measured head, before the independent Loft side naming work in N-359. Check signed heights, first/last cap ownership, side generator indices, mirrored winding and any reordering against that work before integrating.
7. `app/src/finish.rs:36–44,568,668` keeps name captures. `crates/model/src/file/names.rs:299–342` discards ambiguous legacy Loft names for point-based finishes. See also `document/legacy_picks.rs:25–56` in the model and `crates/engine/src/edge_match.rs:192–222`. Both saved Chamfers use only a point on the same circular rim (x = 42 exact versus 58 approximate). The exact Shell and face sketch store Loft 9, section cap, parent sketch 3. The approximate Shell stores point and normal only. Its sketch stores fixed_face triangles and fixed_stock. See `parts/{exact,flip}-save-{Chamfer,Shell,Sketch}.solid`. Do not silently attach an old fixed sketch, substitute a different rim, or change the meaning of an existing named pick when a file becomes exact.

**Size estimate.** Small for circle pairs alone, a local recipe change and focused controls. Medium for the proposed law over the supported families, roughly two to four engineer-days including tests and saved-pick replay. I would keep the change in the engine and test through model documents and both window routes. No file-format or vendor change appears necessary for those cases. Extending exact skinning to differently sized or displaced curved paths is separate, larger work requiring a correspondence and naming decision. The main risks are a wrong cap or side after reordering, a twist, snapping away a small real difference and changing old point-based finishes or downstream booleans on reopen. This is an estimate from inspection, with no repair implemented.

## Limits and cleanup

All cells in the stated grid ran. Omitted unequal-axis pairs are every route combination outside the three listed for each ordered unequal axis. No arbitrary oblique tilts, near-tolerance perturbations, arbitrary-angle turns beyond the quarter turn, mixed outline types, multiple outlines, more than two sections, self-intersections, or other dimensions and offsets. The matrix uses named box faces. The separate window cases use extruded stock and both exact and unnamed Loft caps. I did not cross every operation with every cell, sweep finish sizes, test circular patterns, drive edits through reopen/Undo/Redo, try STEP/STL, retest the tester's later bevel on the Cut, or independently integrate the finishes and shell. The midsection check samples triangle edges, not a proof of the entire continuous surface. No tests, demos, release gate or rule-out were run in this measurement stage.

Two early Sketch on Face presses while Plane was resolving entered pick mode. I selected Plane 1 when ready to continue. An early circle gesture on the attached cap got “Finding support edges. Click again when ready, or hold Alt to draw freely.” I used Alt, then repeated both cap gestures after the support answer. The initial rejection-fixture script assumed old IDs and failed before opening those two windows. Selecting the sketches by name fixed it and both rejections ran. The first exact Cut grab (`cut-exact`) caught a preview and is excluded. The settled replay is `exact-cut`. The saved helper scripts include the wait and fixture adjustments. Some earlier traces have manual remote steps as described above.

All 39 hidden app PIDs returned zero after remote quit and were absent from pgrep ([record](gone.txt)). No running probe left. Worktree status empty. No source edits, commit, merge or push.
