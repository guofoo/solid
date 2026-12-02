# Solid geometry and window review · `9bfa7a3`

**The first fix should be export publication. I reproduced the loss of a valid document.** Next are two failures that produce plausible, exact-looking parts: Shell accepts the wrong wall, and Mirror can silently switch to another copy’s face.

## Findings, worst first

1. **CONFIRMED · Data loss · v0.18 STEP, shared with STL.** Export checks the destination before writing its temporary file, then replaces whatever occupies that pathname. In a release filesystem probe, a second writer moved a valid Solid document onto `part.step` after the check and while 32 MiB were being staged. Export succeeded, the destination contained export bytes, and the document was gone. Ordinary Save already checks the file displaced by its atomic exchange. `app/src/export.rs:121`, `crates/model/src/file.rs:310`, `crates/model/src/file.rs:374`, `crates/model/src/file.rs:111`.

2. **CONFIRMED · Wrong geometry · v0.21 Shell.** Draft a 30 mm tall circular extrusion from radius 24 to 2 mm and shell it inward by 5 mm. The exact result has inner and outer cone semi-angles of 0.674741 and 0.632749 radians. A constant normal offset must preserve the angle. The closed shell reports **16,434.647 mm³** against **15,698.061 mm³** from the offset cone and cap planes. Picking the small top as an opening produces the same sealed cavity, exported as `BREP_WITH_VOIDS`. The acceptance check detects walls that are too thin but lets this result through. `vendor/csg_brep_model/src/ops.rs:587`, `vendor/csg_brep_model/src/ops.rs:778`.

3. **CONFIRMED · Wrong geometry · v0.20 picked Mirror.** Pattern a 20 mm cube 50 mm along X. Cut away the copy and mirror the survivor across its right face at X=10. Move only the cutter so it removes the original cube instead. The stored face name now resolves to the copy’s right face at **X=60**. The mirror rebuilds as exact and gives no lost-reference warning. Both faces share the generator name, and the resolver accepts whichever is currently unique. `crates/engine/src/exact/names.rs:150`, `crates/engine/src/bindings.rs:57`, `crates/engine/src/bindings.rs:464`.

4. **CONFIRMED · Wrong geometry · v0.19 edge-directed pattern.** Pattern along a 20 mm sketch edge with two instances spaced 30 mm apart. Move its upper endpoint from X=+0.01 to −0.01 mm, keeping the same curve and edge name. In the release engine the copy jumped from roughly +30 to −30 mm in Y. Direction takes its sign from the first non-negligible coordinate, so an edit of 0.02 mm reverses the row. `crates/engine/src/repeat.rs:165`, `crates/engine/src/bindings.rs:457`.

5. **CONFIRMED · Wrong geometry exported · v0.18 STEP.** The revision check ends when the prepared bytes are handed to the destination picker. A pending feature can still commit while the picker is outstanding. A release callback probe prepared a one-body export, changed the document to two bodies, then delivered the destination reply. Export reported success and wrote only the first body. No native panel was opened for this check. `app/src/export.rs:195`, `app/src/main.rs:1372`, `app/src/main.rs:1956`, `app/src/main.rs:2791`.

6. **CONFIRMED · Wrong mass · v0.20.** Union two disjoint 1 cm³ cubes with densities of 1 and 8 g/cm³. The hidden window showed the correct volume of 2,000 mm³ and **2 g**. Reversing selection order gave **16 g**. The two pieces total **9 g**. Union copies the first input’s density and Mass applies it to the entire result without indicating that the second material was reassigned. `crates/model/src/document.rs:371`, `app/src/mass_properties.rs:62`.

7. **CONFIRMED · Wrong distances shown · v0.20 Measure.** A vertical pin axis at X=30 and the top of a 10 mm wide slab centred at X=0 read **0 mm** on the window. The closest point on the actual face is 25 mm away. Measure intersects the unbounded plane. For a straight edge it does the reverse: measuring a plate edge to its own incident front face read **10 mm** or **14.965 mm** according to where I clicked. The status named the same edge and face both times. `app/src/measurement/geometry.rs:91`, `app/src/measurement/geometry.rs:157`, `app/src/measurement/geometry.rs:181`.

8. **CONFIRMED · Wrong geometry · v0.19 numeric fields.** Entering `(1in)in` in a box Width field committed **645.16 mm**. Entering `2in*3in` committed **3,870.96 mm**. Each suffix converts a bare number, so a second conversion or an area passes as a length. Both values were observed in the release window. `app/src/field_number.rs:76`, `app/src/field_number.rs:102`.

9. **CONFIRMED · Wrong geometry shown · v0.19 orthographic view.** Place a smaller box fully behind a solid cover in Front view. Toggling that box initially changed zero canvas pixels. Zoom out and back by equal wheel amounts. At the original magnification, toggling it changed **1,612 pixels** along its now-visible outline. Zoom retains the greatest eye distance, and the edge shader pulls lines forward by a fraction of that distance. `crates/viewport/src/camera.rs:157`, `crates/viewport/src/view.rs:134`, `crates/viewport/src/view.rs:1409`.

10. **CONFIRMED · Wrong geometry shown · v0.19 view, inherited renderer precision.** A 40 × 20 × 30 mm box at X=1,000,000,000 mm disappeared in fitted Front view. Its counterpart at the origin produced 94,548 body-coloured pixels. The translated box produced zero, yet clicking its invisible centre selected the correct 800 mm² face. The renderer narrows absolute world and camera coordinates to 32-bit floats before subtraction. `crates/viewport/src/view.rs:58`, `crates/viewport/src/view.rs:699`, `crates/viewport/src/view.rs:1582`.

11. **CONFIRMED · Wrong measurement and rejected command · v0.19/v0.20.** Round one vertical corner of a 50 × 20 × 40 mm box to radius 2 mm. A click halfway along the remaining 48 mm front-top straight edge has a unique, correct edge name. Its displayed length is the **89.142 mm** tangent chain, and both picked-pattern paths lose the straight direction. The exact mesh stores geometry by chain even when it stores the clicked name by member. `crates/engine/src/exact.rs:176`, `crates/engine/src/exact.rs:182`, `app/src/measurement.rs:313`, `app/src/patterns.rs:239`.

12. **CONFIRMED · Wrong behaviour · v0.21 Shell missed two supported shapes.** A 3 mm closed Shell on a radius-12 sphere and a 2 mm Shell on a torus of radii 15 and 5 are both marked approximate and omitted from STEP. The engine refuses each primitive as a feature input before Shell reaches the facade. Direct release calls to the same facade accepted both and returned **4,184.601** and **4,737.410 mm³**, respectively, matching the analytic shells. `crates/engine/src/exact/recipe.rs:517`, `crates/engine/src/exact/recipe.rs:621`.

13. **CONFIRMED · Wrong behaviour · v0.19 file lock.** Save As onto a document held by a second editor goes straight to replacement. The app passes the equivalent of Open Anyway without checking for another holder. A synthetic destination reply replaced the held box document with a sphere document and reported Saved. The native picker’s normal replacement confirmation and the other editor’s subsequent ordinary-Save check still apply. `app/src/main.rs:2003`, `app/src/main.rs:2010`, `app/src/disk.rs:188`.

14. **CONFIRMED · Wrong behaviour · v0.19 file lock.** A failure in the temporary lock registry prevents fresh opens and saves to new destinations, including healthy files on other volumes. With a regular file occupying the registry directory name, both normal and override claims failed. A person with unsaved work cannot use Save As anywhere until the registry is repaired. `app/src/disk.rs:166`, `app/src/main.rs:2003`, `app/src/main.rs:2025`.

15. **CONFIRMED · Wrong behaviour · v0.19 file lock.** Save through a symlink whose target does not yet exist. The writer creates the target, but the editor keeps its lease under the symlink’s basename. In a filesystem probe, the new target reopened as a valid document and a second ordinary claim immediately succeeded without the open-elsewhere warning. `app/src/disk.rs:157`, `crates/model/src/file.rs:314`.

16. **CONFIRMED · Wrong behaviour · v0.19 view, inherited zoom limit.** Fit two boxes spaced 1,000,000 mm apart, then scroll one small step **out**. Both boxes disappeared off opposite sides of the hidden window. Fit can set a scale above 200,000 mm, but the first wheel event clamps it to 200,000 and zooms sharply **in**. `crates/viewport/src/camera.rs:148`, `crates/viewport/src/camera.rs:173`.

## Architecture

- **The app interprets persistent names.** The Delete path iterates `name.faces`, extracts generating item IDs and decides ownership. This predates the batch. Measure and picked patterns now also need an engine query identifying the geometric member under a click. Finding 11 shows why the distinction matters. `app/src/parts.rs:140`, `crates/engine/src/bindings.rs:132`.
- **Modelling rules live in the window.** Measure implements closest-point and plane geometry in the app. Pattern preview and insertion independently construct the feature, and the app duplicates the model’s angle and count limits. `app/src/measurement/geometry.rs:53`, `app/src/patterns.rs:76`, `app/src/patterns.rs:103`, `app/src/patterns.rs:636`, `crates/model/src/document/patterns.rs:59`.
- **Sketch dimension solving still runs on the UI thread.** Committing Value calls the document edit, which calls the solver before the callback returns. This is inherited. I found no new synchronous B-rep evaluation, kernel type leaking into the app, viewport or model, or background publication creating a document edit or undo entry in the reviewed paths. `app/src/main.rs:993`, `crates/model/src/document/sketch.rs:454`.

## Eight regression tests

1. Replace a checked export destination with a valid document between staging and publication. Verify the competing document’s bytes survive.
2. Shell the 24-to-2 mm drafted cone with its narrow cap closed and picked open. Check offset slope, volume and opening topology in the exported body.
3. Exchange which of two patterned cubes survives a cut. A saved mirror reference to the removed instance must report its loss.
4. Move a named edge through vertical. Track the signed position of a linear copy and a partial circular copy through the edit.
5. Commit a feature between export preparation and a synthetic destination reply. Check the written body list and revision.
6. Union disjoint cubes of different densities in both selection orders. Check both against their summed input masses.
7. Measure a pin axis outside a trimmed face and an edge on its own face. Check the reported entities, distances and guide endpoints.
8. Toggle a fully occluded body before and after an orthographic zoom round trip. Its visibility must change zero body or edge pixels in either frame.

## Verification

The release engine and model suites and the facade priority-reservation test passed. I found no lost latest-worker reply, leaked priority reservation, non-Shell call to the new mitre selector, or dropped newly added test name in the merge comparison. STEP readback agreed on the oblique rational lofts and their mirrors, and a pair of disconnected hollow boxes exported as two solids. Third-party CAD import and the full demo suite were outside this run.

I used hidden GPU windows and synthetic file-dialog replies. All windows exited through remote quit. I removed the throw-away harnesses from `app/tests/review_b_app/`, `crates/engine/tests/review_b_probe.rs`, `crates/model/tests/review_b_files.rs` and the review output directory. The worktree is clean and nothing was committed.
