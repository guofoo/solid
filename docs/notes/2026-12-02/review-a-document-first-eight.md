# Solid document review at `9bfa7a3`

**18 confirmed findings.** The first three can cost unsaved work or leave a saved file unreadable. The next two produce a successful solid with the wrong material or connectivity.

## Findings, worst first

1. **CONFIRMED · Crash with unsaved work · v0.24.** Shift-select two reference planes and press **Loft** or **Sweep**. Both commands panic on the UI thread. The selection filter admits every non-body, then both paths unwrap a sketch. I reproduced both panics in the release app command code. `app/src/sections.rs:101`, `:51`, `:115`.

2. **CONFIRMED · File corruption · v0.15.** An accepted hand-edited v16 file has sketch 2 attached to missing body 3 and its next ID set to 3. Extrude that sketch with **Separate body** enabled. The extrusion receives ID 3 and owns the sketch that now refers back to it. Save successfully replaced the file. Open then rejected it as cyclic. The allocator considers live item IDs and overlooks IDs reserved by missing supports. `crates/model/src/document.rs:274`, `crates/model/src/file.rs:249`, `:508`.

3. **CONFIRMED · File corruption · v0.24.** Open a v19 file whose plane names the top of a two-island extrusion without specifying which island. Open accepts the name, then its migration clears it and says the plane will use a stored point. Save writes a plane with no face name. The next Open rejects the file with “needs a name for each of its plane faces.” I reproduced this with an ambiguous input name. `crates/model/src/file.rs:505`, `:735`, `crates/model/src/file/names.rs:277`.

4. **CONFIRMED · Wrong geometry · v0.17.** Extrude a 40 × 20 mm rectangle with a 2 mm radius hole by 10 mm. Delete one outside edge. The plate becomes a solid plug occupying the former hole. Its volume falls from **7,874.336 to 125.664 mm³**, and evaluation succeeds. The surviving inner circle satisfies the test for a closed profile, so the last good plate is discarded. `crates/model/src/document/sketch.rs:623`, `app/src/combine.rs:36`.

5. **CONFIRMED · Wrong geometry · v0.24 × v0.15.** Make a plane on a box face, sketch a boss on it, join it to the box and duplicate the finished part. The copied sketch still resolves through the original box's plane. The copy's stock moves 20 mm in X and Z while its boss stays behind. The geometry engine reported one connected original and separate pieces in the copy. `crates/model/src/document.rs:681`, `:692`, `crates/model/src/document/planes.rs:221`.

6. **CONFIRMED · Hang in history evaluation · v0.16 × v0.24.** Extrude a circle on Top +20 mm, make a later Hole miss, and select the Fillet above it. The hidden release window stayed at **“Checking feature history”**. Recovery requests a drawing recipe for the base-plane sketch, gets no recipe and exits without sending an answer. The app has already recorded the request for that revision. `crates/model/src/document/history.rs:58`, `crates/model/src/document/planes.rs:237`, `app/src/combine.rs:503`, `:515`.

7. **CONFIRMED · Wrong geometry · v0.24.** Set X to 100 mm on an independent extrusion made on Top +20 mm. The property accepts and stores 100. The local mesh moves by −100 mm, leaving its world centre at X = 0. The parent-frame inversion cancels the editable part placement. `crates/model/src/document/planes.rs:221`, `crates/model/src/document/attachment.rs:148`, `app/src/main.rs:1700`.

8. **CONFIRMED · Wrong geometry · v0.17.** Delete opposite sides of a rectangle, then close each surviving side into its own triangle. Whichever triangle is closed first inherits the old rectangular cap. Reversing the drawing order moves the old face name to the other triangle. This ambiguous split can redirect a downstream face pick. `crates/model/src/document/sketch/topology.rs:127`, `:191`.

9. **CONFIRMED · Wrong geometry · v0.24.** Extrude a radius-2 mm circle 4 mm from Right +40 mm, then press **Box**. Automatic placement puts the box at X = 22…62 mm, overlapping the extrusion at X = 40…44 mm. Their measured intersection was **25.133 mm³**. Placement uses the sketch's stored base frame and misses the plane offset. `crates/model/src/document.rs:595`, `crates/model/src/document/sketch.rs:646`.

10. **CONFIRMED · Wrong geometry · v0.24 × v0.15.** Check **Separate body** on a face-backed plane sketch, then use **Use Pick** to attach it directly to a face. The command copies the flag only from an existing direct attachment and clears the plane link. The next Extrude joins the stock. `crates/model/src/document/attachment.rs:117`, `:123`, `app/src/features.rs:456`.

11. **CONFIRMED · Wrong number · v0.20.** Set the finished holed part's density to 7.85 g/cm³, then remove the Hole. The splice transfers placement, visibility and colour. It exposes the underlying box's old density of 1. The surviving 24,000 mm³ box reads **24 g** where the part's chosen density gives **188.4 g**. `crates/model/src/document/finish.rs:241`, `app/src/mass_properties.rs:62`.

12. **CONFIRMED · Wrong geometry · v0.16 × v0.15.** Make a separate boss on the top face of a holed box, then edit the Hole to miss. The box recovers, but the boss waits for its sketch. History visits ownership children and misses the support in the other root. Passing the recovered support's omitted Hole to the same recipe rebuilt the boss at **50.265 mm³**. `crates/model/src/document/history.rs:47`, `app/src/combine.rs:515`.

13. **CONFIRMED · Wrong geometry · v0.16 × v0.24.** Mirror a box across a plane on a second part with **Keep Original**, then delete the second part. Losing the mirror plane also removes the healthy 24,000 mm³ seed from the evaluated history. A later Fillet waits. The pass-through rule excludes whole-body mirrors even when the original was retained. `crates/model/src/document/history.rs:95`, `:139`.

14. **CONFIRMED · Wrong behaviour · v0.24.** Define a plane on the flat top of a box after drilling a hole elsewhere on the top. Remove the Hole feature. The box and its top survive, but the plane reports “the top of Box 1 is gone.” The splice retargets direct sketch attachments and ownership inputs while leaving the plane pointed at the removed Hole. `crates/model/src/document/finish.rs:249`.

15. **CONFIRMED · Wrong behaviour · v0.24 × v0.15.** Loft between parallel circular sections on a box face at Y = 10 and a base datum at Y = 30. With the face section first in the candidate, evaluation says the sketch lost its support. Reversing the same sections builds a 251.009 mm³ loft. The base-datum step expects a plain Loft after the face step has wrapped it. The UI sorts the sections before building the candidate. `crates/model/src/document/attachment.rs:222`, `crates/model/src/document/planes.rs:237`, `app/src/sections.rs:66`.

16. **CONFIRMED · Wrong behaviour · v0.16.** Roll back before a Cut, keep its displayed stock selected, Shift-select an independent tool and press **Union**. Adding the tool clears rollback. Union then says “Choose separate bodies to combine. Box 1 is part of Cut 1.” The Boolean commands bypass the document's insertion operation. `app/src/history.rs:217`, `app/src/combine.rs:87`, `:98`.

17. **CONFIRMED · Wrong number shown · v0.16.** Roll back before a Cut and select its cylinder tool in the tree. The tool belongs to the excluded Cut, yet the properties report **28,274.334 mm³**. Only the anchor and its ancestors are marked rolled back. The tool subtree stays measurable while the window shows the pre-cut stock. `app/src/history.rs:152`, `app/src/combine.rs:289`.

18. **CONFIRMED · Wrong behaviour · v0.16.** Suppress a feature Mirror whose Hole seed has failed. Recovery records both the Hole and the suppressed Mirror as failed. Export's omitted-feature list consequently blames a feature the user switched off. The missing-seed check still runs on the suppressed repeat. `crates/model/src/document/history.rs:95`, `:125`, `app/src/export.rs:251`.

## Architecture

- **The app interprets face names to decide deletion.** It reads each incident face's item ID, walks owning features and chooses which Boolean row a picked surface represents. This makes the UI responsible for the meaning of a persistent name in a destructive command. `app/src/parts.rs:110`, `:140`.
- **Modelling rules live in the app.** The app chooses extrusion direction and test depth, defines the material-removal tolerance, and sorts loft sections using cached frames. The model has separate section and placement logic. The explicit Boolean path also bypasses the common wrap operation in finding 16. `app/src/features.rs:133`, `:295`, `app/src/sections.rs:46`, `crates/model/src/document/sketch/sections.rs:60`.
- **Adding a primitive does geometry work on the UI thread.** It walks existing bodies to place the primitive and reconstructs sampled sweep rails for bounds. Cost grows with the existing rail. I traced the synchronous call path without timing a stall. I found no kernel type exposed in the model or app and no display/history rebuild that dirtied the live document or added an undo step. `crates/model/src/document.rs:595`, `:1035`, `crates/engine/src/sweep.rs:144`.

## File format and verification

All 128 combinations of edge pattern, attached sketch, drawing flag, density, picked-face mirror, plane and multi-opening Shell chose the expected writer version and reopened to identical serialized content. The respective thresholds were **15, 16, 17, 18, 18, 19 and 20**. Both legacy v15 picked-mirror and picked-axis records reopened and rewrote as v18. Version 21 was refused. An unknown additive field in a supported version opened without a warning and disappeared on serialization. A plane-to-mirror cycle was refused after Undo/Redo and on file input. I did not run historical binaries to compare every pre-v15 body.

The release model suite passed. I ran 18 independent model probes and two release app-command probes, and reproduced finding 6 in a hidden GPU window. I did not rerun the 22 demos. The temporary probes at `crates/model/tests/review_a_probe.rs` and `app/tests/review_a_ui/` and their fixtures were removed. The window exited through remote Quit. The worktree is clean.

## Eight regression tests

1. Open both damaged-reference fixtures from findings 2 and 3, edit, save over the original and reopen. Require every accepted save to remain readable.
2. Run Loft and Sweep on mixed plane/sketch selections and on two planes. Require a refusal and an unchanged document.
3. Edit a holed plate's outer loop, then split a loop in both completion orders. Check volume, cap identities and downstream picks across Undo/Redo and reopen.
4. Duplicate a joined plane-backed boss, move its separate-body counterpart and add a primitive beside it. Check world bounds, connectivity and clearance.
5. Exercise history on a base-datum extrusion and on a separate face-supported boss with a failed Hole. Require a terminal answer, the surviving volume and correct export omissions.
6. Lose the plane of a Keep Original mirror, then suppress a repeat on a failed seed. Check geometry and diagnostics separately.
7. Remove a Hole with a plane on a surviving face and a non-default part density. Re-pick a separate sketch. Check the support, mass and Separate body flag.
8. Roll back before a Boolean, inspect its excluded tool and insert an independent tool. Check measurement availability, insertion order, Undo/Redo, full-history Save and export refusal.
