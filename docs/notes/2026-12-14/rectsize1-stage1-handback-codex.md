# rectsize1, stage 1 (the measurement): the engineer's report (Codex, gpt-6.3-astra, session 01a2776f), 2026-12-14 18:02 to 18:16, on `main` at `a724febf`

Saved by the architect from the engineer's last message and its report file, unchanged. Its tables, outputs and scripts, and the files of the two losses, are in `rectsize1-stage1-evidence/`.

## Last message

[Full report](</private/tmp/claude-501/s/283008210176/scratchpad/codex/rectsize1/report.md>) · [Measurement table](</private/tmp/claude-501/s/283008210176/scratchpad/codex/rectsize1/all.csv>) · [Dimension trials](</private/tmp/claude-501/s/283008210176/scratchpad/codex/rectsize1/dimensions.csv>)

**I found a separate loss of constraints.** On a fully defined 40 × 20 rectangle drawn from the origin, typing Centre u = 60 drops the origin coincidence and the 40 mm Length. Centre v = 30 drops the coincidence and both Lengths. Both say “Updated outline”. The damage survives reopening. Undo restores the original constraints.

### Measurement

| First entry | Cases |
|---|---:|
| Reached alone | 82 |
| Reached with another unnamed change | 36 |
| Miss acknowledged | 23 |
| **Miss silent** | **43** |
| Total | 184 |

Of the 36 with another change, 14 lost a hold, including two independently drawn confirmations.

The class comprises rectangle Centre u/v, Width and Height, circle Centre u/v and Diameter, Point U/V, and path Corners including slots and arcs. Both Sketch Row spacings passed. Typed drawing sizes create geometry and driving relations. Existing dimensions are controls.

### Silent misses

- **Width and Height.** Origin, fixed neighbour, converted endpoint, normal Point on and Equal. Width 40 for 60 gave 50, 55, 57.5. Height 20 for 40 gave 30, 35, 37.5. Equal squares followed the Width sequence.
- **Rectangle centres.** The four corner holds gave +5, +7.5, +8.75 for +10. Symmetry, full definition and fixed centre also produced silent unchanged values.
- **Circles.** Point on held the centre at zero. With a fixed rim point, Diameter 20 for 30 gave 25, 27.5, 28.75. Centre 10 for 20 gave 15, 17.5, 18.75.
- **Corners.** Nine path cases and two slot cases missed. Four untied rectangle cases became quadrilaterals and lost their scalar fields.

### Repair

All ten silent Width/Height cases reached their targets through Dimension. Across 42 accepted dimension trials, deleting the dimension left the solved coordinates unchanged.

I recommend a model-level temporary target in `Document::edit_sketch`, preserving identities and validating the settled result before commit. The engine already supports temporary size holds. Signed coordinates, complete corner tuples and untied rectangles need additional handling. Solver failure IDs help identify blockers but are sometimes absent. This is a medium repair across app, model and potentially engine.

The single-solve implementation remains unmeasured. The report identifies the proxy trials and limitations.

**All 301 hidden windows quit and were confirmed gone.** Release build succeeded. Worktree clean. No source changes or commits.

## Report

# rectsize1 · stage 1 · 14 December 2026

Measurement on detached main `a724febf1d57acfaee0a94349b538876d5d2d11c`. Release app and local remote client built offline here. All measurements below are millimetres in sketch coordinates.

**Protect the holds before checking the number.** A rectangle can reach exactly the requested centre by deleting the corner's relation and a driving dimension. A check of the final number alone would pass that edit. I would reject a scalar edit that replaces topology or loses an existing relation, then check what the settled sketch actually measures.

## A reproducible loss of work

In a new path-backed document press Sketch Top, Rectangle, click the origin, move up and right, enter `40 x 20` in Size, Pick, pick the bottom side. It is fully constrained. In Properties type **Centre u = 60**, Return. The bar says “Updated outline”. The pick disappears. Pick the new left side. Centre u is 60, Width 40 and Height 20. The rectangle occupies u = 40…80. The origin coincidence and Length 1 = 40 are gone. Length 2 = 20 survives. **Three freedoms**. On another identical drawing, pick the right side and enter **Centre v = 30**. The rectangle occupies v = 20…40. The origin coincidence and **both** Lengths are gone. **Four freedoms**. Save and reopen confirmed both losses. One Undo in each original session restored the initial coordinates and constraints. The saved Undo copies reopened fully constrained. See [reopening readings](reopened.txt) and [u](parts/loss-RU-drawn/) and [v](parts/loss-RV-drawn/) for frames and files. Re-entry used the surviving side, since the initially selected side was removed.

The translation equals exactly one extent. In `crates/model/src/document/sketch/loops.rs`, `LoopSeed::matches` treats a vertex that appears in another old slot as reordering. `set_outline` then takes the replacement path. `append` reuses the coincident old side in reverse and makes three new sides. `remove_unowned_curves` and `remove_curves_keep_points` discard relations to the old points and curves. A now unused datum is discarded too. This is a different failure from the half step. For a scalar edit, keep the ordered point and curve identities even at that exact coordinate. Keep genuine changes of path topology separate.

All 14 overlap runs reached the number and lost a hold. They cover u and v each for origin, fixed neighbour, converted endpoint, Point on, own Length, fully defined and the directly drawn confirmation of fully defined. These are 12 distinct input combinations plus two independent reproductions. Each single hold in the first five cases disappeared. The part geometry itself stayed put. The [loss table](all.csv) records the removed user holds. The base and after files also show the replacement H/V records. A temporary centre equation on the **original** geometry should refuse the fully defined cases. With just one corner held, reaching the new centre would require resizing about that corner. With just a Length, a rigid translation is feasible.

## Results

An entry is one field and one starting sketch. Each starts over. “Other” means the requested number was reached but a second quantity or point moved without being named, or a hold was lost. I count a rectangle's centre shifting during a size edit, another point following a point edit, or a second circle following the first. I exclude the motion inherent in a centre-preserving resize, a rigid centre translation or changing the requested spacing. “Said” means some indication of a limitation. These receipts still fall short of the proposed law. “Silent” always gave **“Updated outline”** on the first Return.

| First entry | Cases | Reached alone | Reached + other | Miss said | Miss silent |
|---|---:|---:|---:|---:|---:|
| Properties grid | 111 | 40 | 20 | 20 | 31 |
| Sketch Row spacings | 24 | 24 | 0 | 0 | 0 |
| Further holds and orientations | 32 | 17 | 2 | 3 | 10 |
| Slot Corners | 3 | 1 | 0 | 0 | 2 |
| Exact overlap including two drawn confirmations | 14 | 0 | 14 | 0 | 0 |
| Total | 184 | 82 | 36 | 23 | 43 |

Of the 36 with another change, 22 preserved all holds. In the grid they were W and H with own, opposite and full (the centre moved by 10), Point U and V with free, own, opposite, Equal and symmetry, Point V with Horizontal alone, both circle centres with symmetry and Diameter with Equal. The other two were Point U and V along a part edge. In the 14 overlap runs a hold actually disappeared. No other broken hold or changed unrelated driving value was found. The only intended changes to pre-existing scalar drivers in the grid were six rectangle Lengths and two circle Diameters, made through the panel's driver routing.

On the second and third entries there were 118 hits, 40 indicated misses and 22 silent misses each time. Four other sketches had ceased to offer the field. The 118 include the previously changed geometry, with no fresh loss on the identical repeat. A successful identical re-entry typically leaves the last Save receipt on the bar because `commit_field` ignores identical text. The row form reports unchanged settings. The 23 first indicated misses were 13 “The constraints kept the outline at its current values”, eight “Point 1 is fully constrained” and two “Point 1 at (0, 15), as far as the constraints allow” or the v equivalent at (20, 0), with sketch state. None consistently names the blocking relation and retained value.

[All readings](all.csv) includes the original value, exact input, file-derived value, Properties, bar for each attempt, and point and driver details where applicable. [Dimension controls](dimensions.csv) includes placement, edit and deletion receipts, moved point IDs and solved coordinates. The compact tables below reproduce both readings wherever equal. The CSV keeps the full Save paths. The folders under [parts](parts/) have the inputs, saved snapshots, raw UI trees and selected remote frames. The numbered snapshots are after the corresponding Return. A Save intervened between entries. Current-value reads use the displayed field precision, up to six decimals, with raw doubles retained in the parts. I compared saved point positions, circle radii, constraint IDs, parameters and residuals including the projected edge anchors, using 0.000001 mm for movement. The largest residual in the ordinary grid, extended cases and row checks was 7.11 × 10⁻¹⁵ mm. The slot and overlap checks compared their specific geometry and relation records separately.

## What a temporary dimension would do

I used fresh documents, selected the geometry in the window, pressed Dimension, entered Value and saved, then deleted the new dimension and saved again. Placement starts at the current value and can be refused before Value exists. In 60 tabulated controls, 42 dimensions were placed and edited and 18 refused at placement. All 42 retained the solved coordinates after Delete, with maximum displacement of an original point **0** in the saved files, unchanged solved radii and the original constraint list. No flip or collapse occurred in these trials. This tests the end result of the UI sequence. A temporary row in a single solver call could choose another branch. No such implementation was tested.

* **Width and Height, ten silent cells.** Origin, held sketch point, converted endpoint and Point on normal to the edit all gave Width 40 → 50 → 55 → 57.5 for 60 and Height 20 → 30 → 35 → 37.5 for 40. The fixed side stayed put. The Length controls moved points 2 and 3 for Width, 3 and 4 for Height, to the full value on the first edit. With adjacent Equal sides, 40 square became 50, 55, 57.5 square for either 60 input. Length made it 60 square. A bottom Length kept point 1 and a right Length kept point 2, moving the other three. This changed the centre. Prefer the centre if free and say when it must move.
* **Ordinary rectangle Centre u and v, eleven silent cells.** With the same four corner holds, +10 gave +5, +7.5, +8.75. The extent grew by 10, 15, 17.5. There is no ordinary centre point to dimension. With a known held side, twice the requested centre-to-side gap gave an equivalent Length of 60 or 40 and reached the centre, resizing as above. A rigid translation is impossible in these cases. With symmetry u stayed 30 for 40 all three times. Length 60 changed the width about the same fixed centre. The v symmetry case indicated the limitation. With both Lengths and origin the centre stayed (20,10) for u = 30 or v = 20, silently on the first entry. New Lengths were redundant and the existing ones were named. Refuse these centre edits. In both extra **Centre Rectangle** cases the real midpoint held at the origin stayed 0 for 10. A point-to-axis dimension was refused and named its origin coincidence.
* **Circles.** The two normal Point on centre edits, 0 → 10, stayed 0 with a silent first receipt. Point to the corresponding datum axis was refused and named Point on. With a separate fixed point on the rim, Diameter 20 for 30 became 25, 27.5, 28.75. A Diameter of 30 moved the centre 5 and reported it. Centre u or v of 10 for 20 became 15, 17.5, 18.75 while diameter became 30, 35, 37.5. Point to axis at 20 worked and made diameter 40. A signed coordinate hold is safer in general since an unsigned distance does not prescribe the side of the axis.
* **Corners, eight grid misses and one along an edge.** Only the first u was changed by +8, with the rest of the tuple specified unchanged. Origin, converted, normal Point on and full left it at 0. A distance to the vertical axis was redundant, naming the origin or Point on where available and giving no blocker for the converted endpoint. Own or opposite Length returned 12 for 18 and the far side moved to 52. Equal returned (13,11) for (18,10), symmetry (12,10). Along the part edge u was 24 for 28. All stayed there on repeats. The distance controls reached 18 or 28 but changed other requested coordinates. They put the far side at 58 with Length, made a square of side 34.666667 with Equal, put the far side at 42 with symmetry and moved the fourth u to 28 along the edge. No single dimension can stand for the full tuple. Validate it as a whole. In the slot, requesting 16 width through Corners left 12 and translating both centres from (0,40) to (10,50) along u produced (0,50). Both first receipts were silent. Arc Dimension was redundant against Diameter 1 = 12, and the first centre-to-axis distance against the origin. Editing the actual diameter driver to 16 worked. Editing the free straight length via Corners reached 60.
* **Four untied rectangles at the origin.** All four scalar fields disappeared on the first edit and Corners appeared. Width 60 left parallel sides 50 and 60, Height 40 left heights 40 and 30. The centre edits made skew quadrilaterals too. The Width control made bottom 60 and top 40. The Height control made right 40 and left 20. Even with only one H or V, where direct field edits succeeded, the control could distort the loop. Check all ties and the resulting shape. Keep a valid direct result if it already meets the request. A lone side Length is insufficient here.

## Window and model paths

| Input in the window | How it acts and where the solve occurs |
|---|---|
| Rectangle Centre u, Centre v, Width, Height | `app/src/sketch_ui.rs::params`, `refresh.rs`, `fields.rs::apply_field`, `features.rs::edit_outline`. Centre translates the four vertices. Size seeds the two sides ±half the difference about the current centre. Centre Rectangle also seeds its diagonal midpoint. `Document::try_sketch_set` → `set_outline` → ordinary solve. The candidate coordinates are guesses. Direct Fix skips reseeding that point. A coincident point can be seeded and then pulled back. |
| Circle Centre u, Centre v, Diameter | Same route. Move the centre leaving radius, or set radius to half Diameter about that centre. `SketchEdit::RetypeCircle` first holds both the centre and circle size, then can release both and solve with only the permanent constraints. This accounts for the rim cases. |
| Path Corners, slot and arc included | `features::edit_outline` calls `sketch_tools::parse_path`. Absolute start, ends and arc through-points give new vertices and arc centres. Same topology normally reuses the old IDs. A changed loop can rebuild the graph. It is solved. No independent Properties slot width, slot length, arc radius, line length or line angle field. Picked line and arc measurements are labels. An open curve has no closed outline field. |
| Point U and V | `dimensions.rs` builds the panel. `apply_field` changes one target coordinate, leaving the other at its current value. `dimensions::move_point` checks freedom, then `sketch_move_point` → `SketchEdit::Drag` → `drag_pose_held` with optional construction anchors. It seeks a feasible point, reports a miss at 0.000001 mm and can move neighbours. The drag preview uses the same geometry route. |
| Existing Value, driver aliases and measured labels | `refresh.rs` calls `Sketch::outline_size_dimension` for indices 2 and 3. Either parallel rectangle side's Length or the circle's Diameter can therefore make the visible field a `Field::Dimension`. A point-to-point Distance or a Radius on a circle does not qualify. `Field::Driving` delegates to an owner Size or Dimension. Axis and round measure choices change measurement conventions. Dimension edits update the actual constraint in `sketch_set_dimension` and solve with preferences. They are controls. Feature size, position, rotation, sketch plane and hole placement fields do not retype sketch-local outline points. |
| Sketch bar Size while drawing | `sketch_ui::size_returned` → `Drawing::typed_with` → `typed_shape` or `typed_line`. Rectangle grows from the first corner toward the pointer, Centre Rectangle around its first click, Circle about the clicked centre, Slot about the two clicked centres by half-width normals. Line advances from the last corner along the pointer or the given heading. `sketch_tools/relations.rs` proposes Lengths, Diameter, H/V or heading, and checks implied or conflicting join sizes. Solves at creation or chain commit, with draft previews beforehand. A next segment has no prior side to resize repeatedly. The release-window controls in `parts/draw-*` saved 60 × 40 for both rectangles, Ø30, slot Ø12 at centres 40 apart, and a 40 × 20 closed Line chain with two Lengths. No separate arc radius entry in Size. |
| Sketch Fillet, Offset, Sketch Row and Ring | `dimensions::sketch_fillet` cuts back the meeting lines and builds tangent contacts and a radius around the new centre, with Equal for a batch. `sketch_fillet_corners` solves holding trimmed points. `sketch_copies::apply_copy` gives `sketch_offset` a signed offset from the picked chain, creating distances or radius differences. These create geometry and stored relations. `sketch_copies/panel.rs::apply_pattern_fields` edits a recipe through `edit_sketch_pattern_members` and `change_sketch_pattern`. Spacing and Second Spacing locate copies relative to the seeds along and across the chosen direction, using translations or guides with Length and Angle. Counts change membership and Ring rotates copies about the pivot. They solve as new geometry. I tested both existing spacings across all holds, independently of the direct pose grid. Counts specify multiplicity, not a requested size. |

**Where to build it.** There is a common transaction in `crates/model/src/document/sketch.rs::edit_sketch`, with different preferences, field routing and success messages above it. `FieldExit::finish_displayed` can wrap edits in `edit_on_part` against the displayed pose. Preserve that and the existing driver route. A small app and model change could stop false success by validating scalar identity, relations, shape and the requested measurement after solve and settle, before committing, then reporting the retained original measurement on rollback. Reaching feasible sizes is a medium change across app, model and possibly engine. Prefer a temporary target on the original candidate, preserve centre or other anchors where feasible, use one undo step and leave no extra relation, datum, label or consumed ID. The engine already offers `SketchGeometry::solve_relation_holding` in `crates/engine/src/sketch/solver.rs`. It adds trial fixes and Length or Radius at **seeded** sizes, with an early exit for an already converged input. It is useful for a reseeded tied rectangle or circle. There is no general model call for an arbitrary independent target removed before commit. `solve_typed_dimension` works on a staged driver, drag inspection uses a point target, and drawing trials can retain stored dimensions. For centres and Corners use signed coordinate or multiple targets, or refuse the edit atomically. Preserve movement notices and route expensive trials through the existing sketch worker. `SolveError.failing` can name rows through `Sketch::solve_with`, but success carries no reason for a missed preference, and failures can have no IDs. `repeated_by` skips its explanation above 64 prior rows. Map named support holds and linked constraints before discarding the trial, and report what is proved. For example, “Width 60 mm was not applied. Width remains 40 mm. Distance 1 holds the two corners 40 mm apart.”

**SolidWorks expectation.** My expectation as a designer is that a fixed corner stays fixed and the free side moves the full distance. Equal or symmetric partners should follow. If another dimension or the part prevents the edit, keep my existing design intact, show the actual value and identify the relation or dimension I would need to change. This is a workflow expectation from prior knowledge. I did not run SolidWorks.

## Scope and verification

The 12 holds were crossed with ten Properties targets. The nine absent cells are H alone, V alone and opposite side for the three circle targets. A circle has no straight side or opposite side. Equal there uses a second circle and symmetry relates two centres about a fixed construction line. For rectangles “free” retains the rectangle tool's intrinsic H/V pairs with no external holds. `loose` removes even those. For Corners free has no ties. H alone is Line 1 only, V alone Line 2 only. In other four-line cases the four H/V ties remain. Own and opposite refer to the measured direction, bottom/top or right/left. Full is origin plus both Lengths, or origin plus Diameter. Equal on a rectangle starts at 40 square. The fixed sketch neighbour is a distinct coincident point with Fix. Converted uses coincidence with a visible converted endpoint. Point on uses a construction reference to the part, normal to the typed direction, with the parallel case under `along`. The projected edges are on an actual extruded plate. The matrix starts from controlled JSON fixtures based on the session's saved files. All field edits and Dimension trials were performed through the release UI, including Save to the supplied path. The draw controls and the independent loss reproductions started from new documents.

This measures the specified representative holds, not every combination, orientation, tolerance or mirrored solution branch. Creation commands have no existing like-for-like field to repeat on the same geometry. I did not matrix-test creation, pattern counts, every arc topology, or downstream volumes. No permanent fix, source edits, commits, test suite, release gate or demo suite. During harness setup some projections missed their pick and one read caught “Saving ...”. Those readings were replaced after correcting the projection and waiting for the save. Where the axis was obscured, I picked its clear extension and checked the selected items. The original failed probe output is separate from the final tables. The slot's long field was read with the full JSON UI value. Four untied cases have no second or third entry because the requested field ceased to exist.

## Window accounting

301 hidden starts including exploratory runs. Every PID returned a successful remote quit, exited with status 0 and was absent in its pgrep check. [Process records](processes.txt) and [build output](build.txt) are local to this folder. The worktree was clean on completion.

## Reading the tables

W and H are Width and Height. RU and RV are the rectangle centre, PU and PV the first point, CU and CV the circle centre, D Diameter and K Corners. SX and SY are the two spacings. The paired readings in the table have been compared. Each single displayed value is both the saved measurement and the panel reading. U means “Updated outline”. S means the preceding Save receipt persisted. C means “The constraints kept the outline at its current values”. P means “Updated the sketch row.” and R means “The sketch pattern already has these settings.” Other receipt codes are expanded below. A dash means the field disappeared. The sort is for the first Return. For a lost pick the panel reading is from reselecting the surviving side.

### Properties

| Field and hold | Before | Typed | First | Second | Third | Bar 1 / 2 / 3 | First outcome |
|---|---|---|---|---|---|---|---|
| W-free | 40 | 60 | 60 | 60 | 60 | U / S / S | reached |
| W-origin | 40 | 60 | 50 | 55 | 57.5 | U / U / U | silent |
| W-held | 40 | 60 | 50 | 55 | 57.5 | U / U / U | silent |
| W-converted | 40 | 60 | 50 | 55 | 57.5 | U / U / U | silent |
| W-on | 40 | 60 | 50 | 55 | 57.5 | U / U / U | silent |
| W-H | 40 | 60 | 60 | 60 | 60 | U / S / S | reached |
| W-V | 40 | 60 | 60 | 60 | 60 | U / S / S | reached |
| W-own | 40 | 60 | 60 | 60 | 60 | 1 / S / S | other |
| W-opposite | 40 | 60 | 60 | 60 | 60 | 1 / S / S | other |
| W-equal | 40 | 60 | 50 | 55 | 57.5 | U / U / U | silent |
| W-mirror | 40 | 60 | 60 | 60 | 60 | U / S / S | reached |
| W-full | 40 | 60 | 60 | 60 | 60 | 2 / S / S | other |
| H-free | 20 | 40 | 40 | 40 | 40 | U / S / S | reached |
| H-origin | 20 | 40 | 30 | 35 | 37.5 | U / U / U | silent |
| H-held | 20 | 40 | 30 | 35 | 37.5 | U / U / U | silent |
| H-converted | 20 | 40 | 30 | 35 | 37.5 | U / U / U | silent |
| H-on | 20 | 40 | 30 | 35 | 37.5 | U / U / U | silent |
| H-H | 20 | 40 | 40 | 40 | 40 | U / S / S | reached |
| H-V | 20 | 40 | 40 | 40 | 40 | U / S / S | reached |
| H-own | 20 | 40 | 40 | 40 | 40 | 3 / S / S | other |
| H-opposite | 20 | 40 | 40 | 40 | 40 | 3 / S / S | other |
| H-equal | 40 | 60 | 50 | 55 | 57.5 | U / U / U | silent |
| H-mirror | 20 | 40 | 40 | 40 | 40 | U / S / S | reached |
| H-full | 20 | 40 | 40 | 40 | 40 | 4 / S / S | other |
| RU-free | 30 | 40 | 40 | 40 | 40 | U / S / S | reached |
| RU-origin | 20 | 30 | 25 | 27.5 | 28.75 | U / U / U | silent |
| RU-held | 30 | 40 | 35 | 37.5 | 38.75 | U / U / U | silent |
| RU-converted | 20 | 30 | 25 | 27.5 | 28.75 | U / U / U | silent |
| RU-on | 20 | 30 | 25 | 27.5 | 28.75 | U / U / U | silent |
| RU-H | 30 | 40 | 40 | 40 | 40 | U / S / S | reached |
| RU-V | 30 | 40 | 40 | 40 | 40 | U / S / S | reached |
| RU-own | 30 | 40 | 40 | 40 | 40 | U / S / S | reached |
| RU-opposite | 30 | 40 | 40 | 40 | 40 | U / S / S | reached |
| RU-equal | 30 | 40 | 40 | 40 | 40 | U / S / S | reached |
| RU-mirror | 30 | 40 | 30 | 30 | 30 | U / U / U | silent |
| RU-full | 20 | 30 | 20 | 20 | 20 | U / C / C | silent |
| RV-free | 20 | 30 | 30 | 30 | 30 | U / S / S | reached |
| RV-origin | 10 | 20 | 15 | 17.5 | 18.75 | U / U / U | silent |
| RV-held | 20 | 30 | 25 | 27.5 | 28.75 | U / U / U | silent |
| RV-converted | 10 | 20 | 15 | 17.5 | 18.75 | U / U / U | silent |
| RV-on | 10 | 20 | 15 | 17.5 | 18.75 | U / U / U | silent |
| RV-H | 20 | 30 | 30 | 30 | 30 | U / S / S | reached |
| RV-V | 20 | 30 | 30 | 30 | 30 | U / S / S | reached |
| RV-own | 20 | 30 | 30 | 30 | 30 | U / S / S | reached |
| RV-opposite | 20 | 30 | 30 | 30 | 30 | U / S / S | reached |
| RV-equal | 30 | 40 | 40 | 40 | 40 | U / S / S | reached |
| RV-mirror | 20 | 30 | 20 | 20 | 20 | C / C / C | said |
| RV-full | 10 | 20 | 10 | 10 | 10 | U / C / C | silent |
| PU-free | 10 | 18 | 18 | 18 | 18 | 5 / S / S | other |
| PU-origin | 0 | 8 | 0 | 0 | 0 | 6 / 6 / 6 | said |
| PU-held | 10 | 18 | 10 | 10 | 10 | 6 / 6 / 6 | said |
| PU-converted | 0 | 8 | 0 | 0 | 0 | 7 / 7 / 7 | said |
| PU-on | 0 | 8 | 0 | 0 | 0 | 8 / 8 / 8 | said |
| PU-H | 10 | 18 | 18 | 18 | 18 | 9 / S / S | reached |
| PU-V | 10 | 18 | 18 | 18 | 18 | 9 / S / S | reached |
| PU-own | 10 | 18 | 18 | 18 | 18 | 10 / S / S | other |
| PU-opposite | 10 | 18 | 18 | 18 | 18 | 10 / S / S | other |
| PU-equal | 10 | 18 | 18 | 18 | 18 | 10 / S / S | other |
| PU-mirror | 10 | 18 | 18 | 18 | 18 | 10 / S / S | other |
| PU-full | 0 | 8 | 0 | 0 | 0 | 11 / 11 / 11 | said |
| PV-free | 10 | 18 | 18 | 18 | 18 | 12 / S / S | other |
| PV-origin | 0 | 8 | 0 | 0 | 0 | 6 / 6 / 6 | said |
| PV-held | 10 | 18 | 10 | 10 | 10 | 6 / 6 / 6 | said |
| PV-converted | 0 | 8 | 0 | 0 | 0 | 7 / 7 / 7 | said |
| PV-on | 0 | 8 | 0 | 0 | 0 | 13 / 13 / 13 | said |
| PV-H | 10 | 18 | 18 | 18 | 18 | 14 / S / S | other |
| PV-V | 10 | 18 | 18 | 18 | 18 | 14 / S / S | reached |
| PV-own | 10 | 18 | 18 | 18 | 18 | 15 / S / S | other |
| PV-opposite | 10 | 18 | 18 | 18 | 18 | 15 / S / S | other |
| PV-equal | 10 | 18 | 18 | 18 | 18 | 15 / S / S | other |
| PV-mirror | 10 | 18 | 18 | 18 | 18 | 15 / S / S | other |
| PV-full | 0 | 8 | 0 | 0 | 0 | 11 / 11 / 11 | said |
| K-free | 10,10; 50,10; 50,30; 10,30 | 18,10; 50,10; 50,30; 10,30 | 18,10; 50,10; 50,30; 10,30 | 18,10; 50,10; 50,30; 10,30 | 18,10; 50,10; 50,30; 10,30 | U / S / S | reached |
| K-origin | 0,0; 40,0; 40,20; 0,20 | 8,0; 40,0; 40,20; 0,20 | 0,0; 40,0; 40,20; 0,20 | 0,0; 40,0; 40,20; 0,20 | 0,0; 40,0; 40,20; 0,20 | U / C / C | silent |
| K-held | 10,10; 50,10; 50,30; 10,30 | 18,10; 50,10; 50,30; 10,30 | 10,10; 50,10; 50,30; 10,30 | 10,10; 50,10; 50,30; 10,30 | 10,10; 50,10; 50,30; 10,30 | C / C / C | said |
| K-converted | 0,0; 40,0; 40,20; 0,20 | 8,0; 40,0; 40,20; 0,20 | 0,0; 40,0; 40,20; 0,20 | 0,0; 40,0; 40,20; 0,20 | 0,0; 40,0; 40,20; 0,20 | U / C / C | silent |
| K-on | 0,15; 40,15; 40,35; 0,35 | 8,15; 40,15; 40,35; 0,35 | 0,15; 40,15; 40,35; 0,35 | 0,15; 40,15; 40,35; 0,35 | 0,15; 40,15; 40,35; 0,35 | U / C / C | silent |
| K-H | 10,10; 50,10; 50,30; 10,30 | 18,10; 50,10; 50,30; 10,30 | 18,10; 50,10; 50,30; 10,30 | 18,10; 50,10; 50,30; 10,30 | 18,10; 50,10; 50,30; 10,30 | U / S / S | reached |
| K-V | 10,10; 50,10; 50,30; 10,30 | 18,10; 50,10; 50,30; 10,30 | 18,10; 50,10; 50,30; 10,30 | 18,10; 50,10; 50,30; 10,30 | 18,10; 50,10; 50,30; 10,30 | U / S / S | reached |
| K-own | 10,10; 50,10; 50,30; 10,30 | 18,10; 50,10; 50,30; 10,30 | 12,10; 52,10; 52,30; 12,30 | 12,10; 52,10; 52,30; 12,30 | 12,10; 52,10; 52,30; 12,30 | U / C / C | silent |
| K-opposite | 10,10; 50,10; 50,30; 10,30 | 18,10; 50,10; 50,30; 10,30 | 12,10; 52,10; 52,30; 12,30 | 12,10; 52,10; 52,30; 12,30 | 12,10; 52,10; 52,30; 12,30 | U / C / C | silent |
| K-equal | 10,10; 50,10; 50,50; 10,50 | 18,10; 50,10; 50,50; 10,50 | 13,11; 51,11; 51,49; 13,49 | 13,11; 51,11; 51,49; 13,49 | 13,11; 51,11; 51,49; 13,49 | U / C / C | silent |
| K-mirror | 10,10; 50,10; 50,30; 10,30 | 18,10; 50,10; 50,30; 10,30 | 12,10; 48,10; 48,30; 12,30 | 12,10; 48,10; 48,30; 12,30 | 12,10; 48,10; 48,30; 12,30 | U / C / C | silent |
| K-full | 0,0; 40,0; 40,20; 0,20 | 8,0; 40,0; 40,20; 0,20 | 0,0; 40,0; 40,20; 0,20 | 0,0; 40,0; 40,20; 0,20 | 0,0; 40,0; 40,20; 0,20 | U / C / C | silent |
| CU-free | 10 | 20 | 20 | 20 | 20 | U / S / S | reached |
| CU-origin | 0 | 10 | 0 | 0 | 0 | C / C / C | said |
| CU-held | 10 | 20 | 10 | 10 | 10 | C / C / C | said |
| CU-converted | 0 | 10 | 0 | 0 | 0 | C / C / C | said |
| CU-on | 0 | 10 | 0 | 0 | 0 | U / C / C | silent |
| CU-own | 10 | 20 | 20 | 20 | 20 | U / S / S | reached |
| CU-equal | 10 | 20 | 20 | 20 | 20 | U / S / S | reached |
| CU-mirror | 10 | 20 | 20 | 20 | 20 | U / S / S | other |
| CU-full | 0 | 10 | 0 | 0 | 0 | C / C / C | said |
| CV-free | 10 | 20 | 20 | 20 | 20 | U / S / S | reached |
| CV-origin | 0 | 10 | 0 | 0 | 0 | C / C / C | said |
| CV-held | 10 | 20 | 10 | 10 | 10 | C / C / C | said |
| CV-converted | 0 | 10 | 0 | 0 | 0 | C / C / C | said |
| CV-on | 0 | 10 | 0 | 0 | 0 | U / C / C | silent |
| CV-own | 10 | 20 | 20 | 20 | 20 | U / S / S | reached |
| CV-equal | 10 | 20 | 20 | 20 | 20 | U / S / S | reached |
| CV-mirror | 10 | 20 | 20 | 20 | 20 | U / S / S | other |
| CV-full | 0 | 10 | 0 | 0 | 0 | C / C / C | said |
| D-free | 20 | 30 | 30 | 30 | 30 | U / S / S | reached |
| D-origin | 20 | 30 | 30 | 30 | 30 | U / S / S | reached |
| D-held | 20 | 30 | 30 | 30 | 30 | U / S / S | reached |
| D-converted | 20 | 30 | 30 | 30 | 30 | U / S / S | reached |
| D-on | 20 | 30 | 30 | 30 | 30 | U / S / S | reached |
| D-own | 20 | 30 | 30 | 30 | 30 | 16 / S / S | reached |
| D-equal | 20 | 30 | 30 | 30 | 30 | U / S / S | other |
| D-mirror | 20 | 30 | 30 | 30 | 30 | U / S / S | reached |
| D-full | 20 | 30 | 30 | 30 | 30 | 17 / S / S | reached |

### Beyond the grid

| Field and hold | Before | Typed | First | Second | Third | Bar 1 / 2 / 3 | First outcome |
|---|---|---|---|---|---|---|---|
| CU-along | 20 | 30 | 30 | 30 | 30 | U / S / S | reached |
| CU-rim | 10 | 20 | 15 | 17.5 | 18.75 | U / U / U | silent |
| CV-along | 15 | 25 | 25 | 25 | 25 | U / S / S | reached |
| CV-rim | 10 | 20 | 15 | 17.5 | 18.75 | U / U / U | silent |
| D-along | 20 | 30 | 30 | 30 | 30 | U / S / S | reached |
| D-radius | 20 | 30 | 20 | 20 | 20 | C / C / C | said |
| D-rim | 20 | 30 | 25 | 27.5 | 28.75 | U / U / U | silent |
| H-along | 20 | 40 | 40 | 40 | 40 | U / S / S | reached |
| H-center | 20 | 40 | 40 | 40 | 40 | U / S / S | reached |
| H-loose | 20 | 40 | 40 | 40 | 40 | U / S / S | reached |
| H-looseOrigin | 20 | 40 | 0,0; 40,-10; 40,30; 0,30 | — | — | U / — / — | silent |
| H-span | 20 | 40 | 20 | 20 | 20 | C / C / C | said |
| K-along | 20,0; 60,0; 60,20; 20,20 | 28,0; 60,0; 60,20; 20,20 | 24,0; 60,0; 60,20; 24,20 | 24,0; 60,0; 60,20; 24,20 | 24,0; 60,0; 60,20; 24,20 | U / C / C | silent |
| PU-along | 20 | 28 | 28 | 28 | 28 | 18 / S / S | other |
| PU-loose | 10 | 18 | 18 | 18 | 18 | 19 / S / S | reached |
| PV-along | 15 | 23 | 23 | 23 | 23 | 20 / S / S | other |
| PV-loose | 10 | 18 | 18 | 18 | 18 | 21 / S / S | reached |
| RU-along | 40 | 50 | 50 | 50 | 50 | U / S / S | reached |
| RU-center | 0 | 10 | 0 | 0 | 0 | U / C / C | silent |
| RU-loose | 30 | 40 | 40 | 40 | 40 | U / S / S | reached |
| RU-looseOrigin | 20 | 30 | 0,0; 50,0; 50,20; 10,20 | — | — | U / — / — | silent |
| RU-span | 30 | 40 | 40 | 40 | 40 | U / S / S | reached |
| RV-along | 25 | 35 | 35 | 35 | 35 | U / S / S | reached |
| RV-center | 0 | 10 | 0 | 0 | 0 | U / C / C | silent |
| RV-loose | 20 | 30 | 30 | 30 | 30 | U / S / S | reached |
| RV-looseOrigin | 10 | 20 | 0,0; 40,10; 40,30; 0,30 | — | — | U / — / — | silent |
| RV-span | 20 | 30 | 30 | 30 | 30 | U / S / S | reached |
| W-along | 40 | 60 | 60 | 60 | 60 | U / S / S | reached |
| W-center | 40 | 60 | 60 | 60 | 60 | U / S / S | reached |
| W-loose | 40 | 60 | 60 | 60 | 60 | U / S / S | reached |
| W-looseOrigin | 40 | 60 | 0,0; 50,0; 50,20; -10,20 | — | — | U / — / — | silent |
| W-span | 40 | 60 | 40 | 40 | 40 | C / C / C | said |

### Row spacing

| Field and hold | Before | Typed | First | Second | Third | Bar 1 / 2 / 3 | First outcome |
|---|---|---|---|---|---|---|---|
| SX-H | 65 | 85 | 85 | 85 | 85 | P / R / R | reached |
| SX-V | 65 | 85 | 85 | 85 | 85 | P / R / R | reached |
| SX-converted | 65 | 85 | 85 | 85 | 85 | P / R / R | reached |
| SX-equal | 65 | 85 | 85 | 85 | 85 | P / R / R | reached |
| SX-free | 65 | 85 | 85 | 85 | 85 | P / R / R | reached |
| SX-full | 65 | 85 | 85 | 85 | 85 | P / R / R | reached |
| SX-held | 65 | 85 | 85 | 85 | 85 | P / R / R | reached |
| SX-mirror | 65 | 85 | 85 | 85 | 85 | P / R / R | reached |
| SX-on | 65 | 85 | 85 | 85 | 85 | P / R / R | reached |
| SX-opposite | 65 | 85 | 85 | 85 | 85 | P / R / R | reached |
| SX-origin | 65 | 85 | 85 | 85 | 85 | P / R / R | reached |
| SX-own | 65 | 85 | 85 | 85 | 85 | P / R / R | reached |
| SY-H | 55 | 75 | 75 | 75 | 75 | P / R / R | reached |
| SY-V | 55 | 75 | 75 | 75 | 75 | P / R / R | reached |
| SY-converted | 55 | 75 | 75 | 75 | 75 | P / R / R | reached |
| SY-equal | 55 | 75 | 75 | 75 | 75 | P / R / R | reached |
| SY-free | 55 | 75 | 75 | 75 | 75 | P / R / R | reached |
| SY-full | 55 | 75 | 75 | 75 | 75 | P / R / R | reached |
| SY-held | 55 | 75 | 75 | 75 | 75 | P / R / R | reached |
| SY-mirror | 55 | 75 | 75 | 75 | 75 | P / R / R | reached |
| SY-on | 55 | 75 | 75 | 75 | 75 | P / R / R | reached |
| SY-opposite | 55 | 75 | 75 | 75 | 75 | P / R / R | reached |
| SY-origin | 55 | 75 | 75 | 75 | 75 | P / R / R | reached |
| SY-own | 55 | 75 | 75 | 75 | 75 | P / R / R | reached |

### Exact overlap

| Field and hold | Before | Typed | First | Second | Third | Bar 1 / 2 / 3 | First outcome |
|---|---|---|---|---|---|---|---|
| loss-RU-converted | 20 | 60 | 60 | 60 | 60 | U / S / S | other |
| loss-RU-drawn | 20 | 60 | 60 | 60 | 60 | U / S / S | other |
| loss-RU-full | 20 | 60 | 60 | 60 | 60 | U / S / S | other |
| loss-RU-held | 30 | 70 | 70 | 70 | 70 | U / S / S | other |
| loss-RU-on | 20 | 60 | 60 | 60 | 60 | U / S / S | other |
| loss-RU-origin | 20 | 60 | 60 | 60 | 60 | U / S / S | other |
| loss-RU-own | 30 | 70 | 70 | 70 | 70 | U / S / S | other |
| loss-RV-converted | 10 | 30 | 30 | 30 | 30 | U / S / S | other |
| loss-RV-drawn | 10 | 30 | 30 | 30 | 30 | U / S / S | other |
| loss-RV-full | 10 | 30 | 30 | 30 | 30 | U / S / S | other |
| loss-RV-held | 20 | 40 | 40 | 40 | 40 | U / S / S | other |
| loss-RV-on | 10 | 30 | 30 | 30 | 30 | U / S / S | other |
| loss-RV-origin | 10 | 30 | 30 | 30 | 30 | U / S / S | other |
| loss-RV-own | 20 | 40 | 40 | 40 | 40 | U / S / S | other |

### Slot Corners

| Field and hold | Before | Typed | First | Second | Third | Bar 1 / 2 / 3 | First outcome |
|---|---|---|---|---|---|---|---|
| slotwidth | 0,-6; 40,-6; 46,0 ~ 40,6; 0,6; -6,0 ~ 0,-6 | 0,-8; 40,-8; 48,0 ~ 40,8; 0,8; -8,0 ~ 0,-8 | 0,-6; 40,-6; 46,0 ~ 40,6; 0,6; -6,0 ~ 0,-6 | 0,-6; 40,-6; 46,0 ~ 40,6; 0,6; -6,0 ~ 0,-6 | 0,-6; 40,-6; 46,0 ~ 40,6; 0,6; -6,0 ~ 0,-6 | U / C / C | silent |
| slotlength | 0,-6; 40,-6; 46,0 ~ 40,6; 0,6; -6,0 ~ 0,-6 | 0,-6; 60,-6; 66,0 ~ 60,6; 0,6; -6,0 ~ 0,-6 | 0,-6; 60,-6; 66,0 ~ 60,6; 0,6; -6,0 ~ 0,-6 | 0,-6; 60,-6; 66,0 ~ 60,6; 0,6; -6,0 ~ 0,-6 | 0,-6; 60,-6; 66,0 ~ 60,6; 0,6; -6,0 ~ 0,-6 | U / S / S | reached |
| slotshift | 0,-6; 40,-6; 46,0 ~ 40,6; 0,6; -6,0 ~ 0,-6 | 10,-6; 50,-6; 56,0 ~ 50,6; 10,6; 4,0 ~ 10,-6 | 0,-6; 50,-6; 56,0 ~ 50,6; 0,6; -6,0 ~ 0,-6 | 0,-6; 50,-6; 56,0 ~ 50,6; 0,6; -6,0 ~ 0,-6 | 0,-6; 50,-6; 56,0 ~ 50,6; 0,6; -6,0 ~ 0,-6 | U / C / C | silent |

### Receipt key

| Code | Exact bar text |
|---|---|
| 1 | Length 1 = 60 mm. Sketch 1 has 3 degrees of freedom left. Point 1 can still move |
| 2 | Length 1 = 60 mm. Sketch 1 is fully constrained |
| 3 | Length 1 = 40 mm. Sketch 1 has 3 degrees of freedom left. Point 1 can still move |
| 4 | Length 2 = 40 mm. Sketch 1 is fully constrained |
| 5 | Point 1 at (18, 10). Sketch 1 has 4 degrees of freedom left. Point 1 can still move |
| 6 | Point 1 is fully constrained. Sketch 1 has 2 degrees of freedom left. Point 2 can still move |
| 7 | Point 1 is fully constrained. Sketch 2 has 2 degrees of freedom left. Point 2 can still move |
| 8 | Point 1 at (0, 15), as far as the constraints allow. Sketch 2 has 3 degrees of freedom left. Point 1 can still move |
| 9 | Point 1 at (18, 10). Sketch 1 has 7 degrees of freedom left. Point 1 can still move |
| 10 | Point 1 at (18, 10). Sketch 1 has 3 degrees of freedom left. Point 1 can still move |
| 11 | Point 1 is fully constrained. Sketch 1 is fully constrained |
| 12 | Point 1 at (10, 18). Sketch 1 has 4 degrees of freedom left. Point 1 can still move |
| 13 | Point 1 at (20, 0), as far as the constraints allow. Sketch 2 has 3 degrees of freedom left. Point 1 can still move |
| 14 | Point 1 at (10, 18). Sketch 1 has 7 degrees of freedom left. Point 1 can still move |
| 15 | Point 1 at (10, 18). Sketch 1 has 3 degrees of freedom left. Point 1 can still move |
| 16 | Diameter 1 = 30 mm. Sketch 1 has 2 degrees of freedom left. Point 1 can still move |
| 17 | Diameter 1 = 30 mm. Sketch 1 is fully constrained |
| 18 | Point 1 at (28, 0). Sketch 2 has 3 degrees of freedom left. Point 1 can still move |
| 19 | Point 1 at (18, 10). Sketch 1 has 8 degrees of freedom left. Point 1 can still move |
| 20 | Point 1 at (0, 23). Sketch 2 has 3 degrees of freedom left. Point 1 can still move |
| 21 | Point 1 at (10, 18). Sketch 1 has 8 degrees of freedom left. Point 1 can still move |

### Control for each silent miss

Where the field represents a tuple or has no pickable centre, the control is a proxy. For ordinary rectangle centres the tested Length is equivalent only with one side fixed. A dash under movement is a refusal before entry. The [raw dimension table](dimensions.csv) gives the exact sentences and coordinates for the additional successful and refused controls.

| Silent cell | Requested control | Result after Value, or placement refusal | Original points moved | After removal |
|---|---|---|---|---|
| W-origin | Length 60 | Length 1 = 60 mm. Sketch 1 has 1 degree of freedom left. Point 3 can still move | 2,3 | Same pose |
| W-held | Length 60 | Length 1 = 60 mm. Sketch 1 has 1 degree of freedom left. Point 3 can still move | 2,3 | Same pose |
| W-converted | Length 60 | Length 1 = 60 mm. Sketch 2 has 1 degree of freedom left. Point 3 can still move | 2,3 | Same pose |
| W-on | Length 60 | Length 1 = 60 mm. Sketch 2 has 2 degrees of freedom left. Point 1 can still move | 2,3 | Same pose |
| W-equal | Length 60 | Length 1 = 60 mm. Sketch 1 has 2 degrees of freedom left. Point 1 can still move | 2,3,4 | Same pose |
| H-origin | Length 40 | Length 1 = 40 mm. Sketch 1 has 1 degree of freedom left. Point 2 can still move | 3,4 | Same pose |
| H-held | Length 40 | Length 1 = 40 mm. Sketch 1 has 1 degree of freedom left. Point 2 can still move | 3,4 | Same pose |
| H-converted | Length 40 | Length 1 = 40 mm. Sketch 2 has 1 degree of freedom left. Point 2 can still move | 3,4 | Same pose |
| H-on | Length 40 | Length 1 = 40 mm. Sketch 2 has 2 degrees of freedom left. Point 1 can still move | 3,4 | Same pose |
| H-equal | Length 60 | Length 1 = 60 mm. Sketch 1 has 2 degrees of freedom left. Point 1 can still move | 1,3,4 | Same pose |
| RU-origin | Length 60 | Length 1 = 60 mm. Sketch 1 has 1 degree of freedom left. Point 3 can still move | 2,3 | Same pose |
| RU-held | Length 60 | Length 1 = 60 mm. Sketch 1 has 1 degree of freedom left. Point 3 can still move | 2,3 | Same pose |
| RU-converted | Length 60 | Length 1 = 60 mm. Sketch 2 has 1 degree of freedom left. Point 3 can still move | 2,3 | Same pose |
| RU-on | Length 60 | Length 1 = 60 mm. Sketch 2 has 2 degrees of freedom left. Point 1 can still move | 2,3 | Same pose |
| RU-mirror | Length 60 | Length 1 = 60 mm. Sketch 1 has 2 degrees of freedom left. Point 1 can still move | 1,2,3,4 | Same pose |
| RU-full | Length 60 | The driving dimension is redundant. Conflicts with Length 1 = 40 mm. Sketch 1 is fully constrained | — | — |
| RV-origin | Length 40 | Length 1 = 40 mm. Sketch 1 has 1 degree of freedom left. Point 2 can still move | 3,4 | Same pose |
| RV-held | Length 40 | Length 1 = 40 mm. Sketch 1 has 1 degree of freedom left. Point 2 can still move | 3,4 | Same pose |
| RV-converted | Length 40 | Length 1 = 40 mm. Sketch 2 has 1 degree of freedom left. Point 2 can still move | 3,4 | Same pose |
| RV-on | Length 40 | Length 1 = 40 mm. Sketch 2 has 2 degrees of freedom left. Point 1 can still move | 3,4 | Same pose |
| RV-full | Length 40 | The driving dimension is redundant. Conflicts with Length 2 = 20 mm. Sketch 1 is fully constrained | — | — |
| K-origin | Axis distance 8 | The driving dimension is redundant. Conflicts with Coincident: Point 1, Origin. Sketch 1 has 2 degrees of freedom left. Point 2 can still move | — | — |
| K-converted | Axis distance 8 | The driving dimension is redundant. Sketch 2 has 2 degrees of freedom left. Point 2 can still move | — | — |
| K-on | Axis distance 8 | The driving dimension is redundant. Conflicts with Point on: Point 1, Line 5. Sketch 2 has 3 degrees of freedom left. Point 1 can still move | — | — |
| K-own | Axis distance 18 | Distance Point 1 to Vertical axis = 18 mm. Sketch 1 has 2 degrees of freedom left. Point 1 can still move | 1,2,3,4 | Same pose |
| K-opposite | Axis distance 18 | Distance Point 1 to Vertical axis = 18 mm. Sketch 1 has 2 degrees of freedom left. Point 1 can still move | 1,2,3,4 | Same pose |
| K-equal | Axis distance 18 | Distance Point 1 to Vertical axis = 18 mm. Sketch 1 has 2 degrees of freedom left. Point 1 can still move | 1,2,3,4 | Same pose |
| K-mirror | Axis distance 18 | Distance Point 1 to Vertical axis = 18 mm. Sketch 1 has 2 degrees of freedom left. Point 1 can still move | 1,2,3,4 | Same pose |
| K-full | Axis distance 8 | The driving dimension is redundant. Conflicts with Coincident: Point 1, Origin. Sketch 1 is fully constrained | — | — |
| CU-on | Axis distance 10 | The driving dimension is redundant. Conflicts with Point on: Point 1, Line 2. Sketch 2 has 2 degrees of freedom left. Circle 1 can still change radius | — | — |
| CV-on | Axis distance 10 | The driving dimension is redundant. Conflicts with Point on: Point 1, Line 2. Sketch 2 has 2 degrees of freedom left. Circle 1 can still change radius | — | — |
| CU-rim | Axis distance 20 | Distance Point 1 to Vertical axis = 20 mm. Sketch 1 has 1 degree of freedom left. Point 1 can still move | 1 | Same pose |
| CV-rim | Axis distance 20 | Distance Point 1 to Horizontal axis = 20 mm. Sketch 1 has 1 degree of freedom left. Point 1 can still move | 1 | Same pose |
| D-rim | Diameter 30 | Diameter 1 = 30 mm. Sketch 1 has 1 degree of freedom left. Point 1 can still move. Point 1 moved 5 mm to make room for Diameter 1. Fix it to hold it. | 1 | Same pose |
| H-looseOrigin | Length 40 | Length 1 = 40 mm. Sketch 1 has 5 degrees of freedom left. Point 2 can still move | 2,3 | Same pose |
| K-along | Axis distance 28 | Distance Point 1 to Vertical axis = 28 mm. Sketch 2 has 2 degrees of freedom left. Point 2 can still move | 1,4 | Same pose |
| RU-center | Axis distance 10 | The driving dimension is redundant. Conflicts with Coincident: Point 5, Origin. Sketch 1 has 2 degrees of freedom left. Point 1 can still move | — | — |
| RU-looseOrigin | Length 60 | Length 1 = 60 mm. Sketch 1 has 5 degrees of freedom left. Point 2 can still move | 2 | Same pose |
| RV-center | Axis distance 10 | The driving dimension is redundant. Conflicts with Coincident: Point 5, Origin. Sketch 1 has 2 degrees of freedom left. Point 1 can still move | — | — |
| RV-looseOrigin | Length 40 | Length 1 = 40 mm. Sketch 1 has 5 degrees of freedom left. Point 2 can still move | 2,3 | Same pose |
| W-looseOrigin | Length 60 | Length 1 = 60 mm. Sketch 1 has 5 degrees of freedom left. Point 2 can still move | 2 | Same pose |
| slotwidth | Radius 8 | The driving dimension is redundant. Conflicts with Diameter 1 = 12 mm. Sketch 1 has 1 degree of freedom left. Arc 1 still has a free centre | — | — |
| slotshift | First centre to axis 10 | The driving dimension is redundant. Conflicts with Coincident: Point 6, Origin. Sketch 1 has 1 degree of freedom left. Arc 1 still has a free centre | — | — |
