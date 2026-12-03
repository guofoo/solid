# Review F · v0.30.6 to 447eb819

**11 confirmed findings** — 1 data loss, 4 wrong geometry or numbers, 6 wrong behaviour (including 2 verification defects). One additional responsiveness issue is suspected. No confirmed crash, hang or cosmetic finding. The current 32-body volume table passed.

## Findings, worst first

1. **CONFIRMED · Data loss · held-Quit repair.** `app/src/file_commands.rs:27`, `:389`, `:405`, and `app/src/working_files.rs:274`. The first Quit requests a recovery snapshot. The second permits immediate exit regardless of whether that revision has reached disk. Shutdown says “the recovery copy is kept” even when writing it failed. On a hidden Metal window I opened a copy of the 12-flute knob, made its private recovery folder unwritable, edited Count to 9 and held the private registry gate across Save. The first native Quit displayed the second-Quit prompt. After the second native Quit, the saved part still had 12 flutes and the recovery folder contained only the recent list and its lock. The new failure is the handling and reporting of a failed *requested* recovery write, after the fix for the old periodic-copy gap. Evidence in `window-recovery-native.log` and `held.log`.
2. **CONFIRMED · Wrong geometry · Up to Next.** `crates/engine/src/extrusion_end/first_wall.rs:128`, `:153`, `:275`. The candidate region for a noncylindrical curved face comes from the projected display triangles. A 2 mm plate with one raised step and an R10 spherical rear wall takes a two-outline cut. One outline needs 36 mm to clear the step. The other is a D10 circle that overlaps the projected sphere by 0.01 mm at an azimuth of 13°. The latter re-enters the sphere before the former clears the step, so there is no common stopping depth. Solid accepts the cut as exact, adds a face on the sphere, and removes 0.0018133 mm³ from it. A 0.05 mm clearance leaves the sphere intact. A 0.03 mm overlap produces the proper refusal. The sphere was made by revolving a half-circle, so the incoming stock was exact in every case. See `review_last.rs`, `last.log`.
3. **CONFIRMED · Wrong geometry and exact volume · Revolve.** `crates/engine/src/exact/recipe.rs:473` and `crates/engine/src/exact.rs:194`. Revolve a rectangular radial section from R0.000002 to R10, height 400, through 180°. The hidden Metal window displayed **62,831.845 mm³** as exact. The sector formula gives **62,831.853 mm³**. The half and quarter turns expose only the D20 cylindrical face, while the full turn also exposes the D0.000004 inner cylinder. The 90° error was −0.003998 mm³. Increasing the height to 1,000 raised the 180° error to −0.020001 mm³. The 0.000002 mm radial offset is above the explicit 0.000001 mm snap at `sketch/revolve.rs:66`. The evidence establishes acceptance of an incorrect result, without attributing its construction to unchanged kernel code. See `review_more.rs`, `more.log`, `half-turn.solid`, `half-turn-ui.txt`, `half-turn.png`.
4. **CONFIRMED · Wrong geometry · sketch Hole on a curved rim.** `crates/engine/src/sketch_holes.rs:95`. A flat face is tested against its display triangles. Make a through bore of R10, then place a D3 blind hole 2 mm deep with its centre at R9.999, 3° around that opening. The centre is in air. Solid nevertheless drills a notch and returns a body. At 0° it correctly names the off-part point. The opposite error occurs at the outside edge of an R50 cap. A valid point 0.02 mm inside drills at 0° and 5° but fails at 1°, 2.5° and 13°. A separate straight-edge sweep also found that scaling the face test tolerance by absolute position can lose the point-specific diagnostic before a later refusal. See `review_edges.rs`, `review_last.rs`, `edges.log`, `last.log`.
5. **CONFIRMED · Wrong geometry · sketch Hole merges distinct points.** `crates/engine/src/sketch_holes.rs:63–69`. The coincidence distance grows with the largest absolute coordinate, including the coordinate **normal** to the sketch. On a YZ face at approximately x=100,000,000 mm, two D0.04 mm blind holes 0.08 mm apart produce precisely the same mesh, face count and volume as one hole. At 0.16 mm pitch both holes appear. At x=1,000,000,000, two D0.4 holes 0.8 mm apart and 128 mm deep give 819183.934408 mm³, equal to the single-hole build. Two holes should leave 819167.830091 mm³. The two-hole control at 1.6 mm pitch gives 819167.869995 mm³. This missing cylinder accounts for far more than the triangles' error. The stock comprised two blocks, one at the origin, to retain the large coordinate in the feature's own frame. See `review_far.rs`, `far.log`, and the nearer overlapping-hole cases in `aux.log`.
6. **CONFIRMED · Wrong behaviour · repeat fallback below another feature.** `crates/engine/src/exact.rs:111` and `crates/engine/src/repeat.rs:175`. The exact retry with separate cutters is selected by the outer operation. On `bracket-slots.solid`, mirror Cut 1 about the underside. The redundant Mirror finishes exact at 94200.398495 mm³. Add an unrelated D3 × 2 blind Hole on the underside at (30,0,0). The part becomes approximate at 94189.930986 mm³ and loses eligibility as a full exact STEP body. Removing only the redundant Mirror gives the same hole exact at 94186.261328 mm³. Both variants stay exact on a simpler rectangular control. See `review_edges.rs`, `edges.log`.
7. **CONFIRMED · Wrong behaviour · disconnected repeat warning.** `crates/engine/src/combination.rs:50`. Three separate 4 mm cubes at x=0,10,20 receive a 6 × 2 × 2 boss bridging the first gap. A four-position pattern of that boss at 10 mm pitch joins another gap and leaves a completely detached boss at x=35. Exact volume is 288 mm³. The repeat returns `separate_pieces=false`. Comparing the final component count with the stock's count lets a newly joined component cancel out a newly detached one. See `review_more.rs`, `more.log`.
8. **CONFIRMED · Wrong behaviour · mixed sketch Delete.** `app/src/dimensions.rs:405` and `:426`. Shift-select a free-standing hole point and a line, then press Delete. The Metal window listed “Point 5 at (12, -4)” and “Line 4, 11 mm” together. It deleted only Line 4 and its relation, cleared the selection and saved Point 5 at (12,−4). That point still supplies a Hole position. The mixed branch passes an empty point list to the document. See `window_mixed_verified.py`, `native-mixed-verified.log`, `mixed-made-selection.txt`, `mixed.solid`.
9. **CONFIRMED by code · Wrong behaviour · background exact-build timeout.** `vendor/csg_brep_model/src/work_time.rs:31` and `:38`, `crates/engine/src/display_worker.rs:457`, `crates/engine/src/approximation.rs:7`. A build with a 120 s CPU allowance can terminate after 360 s of wall time even when it has used little CPU. For example, deschedule a partially built job, then let it resume after the wall watchdog has expired. The same status reports that the build failed to finish “in two minutes of processor time” and advises simplifying the part. CPU consumption and watchdog expiry are distinguishable facts before this mapping. I traced both branches and did not induce a six-minute scheduler stall.
10. **CONFIRMED · Wrong behaviour · volume gate.** `crates/model/tests/volumes.rs:251` and `:288`. Start with an exact recorded body. If the new build runs out of time, the comparator puts the change only in its “not compared” appendix, prints “all as recorded” and returns success. A disposable copy with an injected exact baseline and timed-out result reproduced that output and exit code. Skipping volume arithmetic on a timeout makes sense. Reporting a match when an exportable body has disappeared defeats the exactness comparison in N-085. The actual baseline file was untouched. See `review_gate.rs`, `gate-case.log`.
11. **CONFIRMED · Wrong behaviour · subprocess-test repair omitted one caller.** `app/tests/sketch_parity.rs:10` and `:16`. The parity test invokes itself by a hard-coded name and accepts process success alone. Rename or move its test function, as can happen in a split. A disposable copy with exactly that rename printed “running 0 tests” in the child and reported the parent passed. The sample solver check runs under its present name. The omission is in the repair intended to catch future missing coverage. See `review_parity.rs`, `parity.log`.

**SUSPECTED · Responsiveness on edit during a large sketch Hole build.** `crates/engine/src/bindings.rs:540` and `crates/engine/src/sketch_holes.rs:51`. Resolving the entries scans the stock triangles for each point and the accumulated entries for duplicates. Neither loop receives the caller's cancellation predicate. A newer revision can therefore wait behind superseded preparation before its worker takes the next job. To confirm the user impact, submit a replacement revision while a counter shows the first job inside this scan, and count additional triangle visits before the replacement starts. The ordinary knob replacement succeeded. I did not reproduce a hang.

## Probe outcomes and coverage

The numerical unit below is mm³. Disposable Rust probes used the public document and engine APIs and waited for the display worker's final reply up to the repository's hang limit. A successful diagnostic binary means the experiment ran to completion. Its individual refusals, incorrect answers and approximate results are recorded separately below. Copies of every disposable source and driver are in `probes/` next to this report. The named logs and native documents are in this directory.

- **Holes.** A 100 × 60 × 10 plate minus n cylinders has volume 60000 − nπ(1.5²)10. All 1, 2, 33 and 65 position cases matched within 0.0000005, including Undo, Redo and v30 serialization. For two R2 bores at pitch 0.5 the removed cross-section is 2πr² minus the intersection lens. The exact volume matched to 0.00000002. At pitch 4 the body was approximate, 0.319 above the analytic value. This is a probe result in the already documented tangent-hole area.
- **Plane and edge cases.** A point on a straight edge removed half a cylinder. The M5 counterbore seat broke the edge by 1 mm and matched its clipped-circle formula. A plane 5 mm above the top or below the underside, plus a plane through the middle, named the point and refused the Hole. A plane on the underside drilled inwards. Native Save/Open and Undo/Redo gave identical geometry or the same named refusal on the overlap, tangent, edge, seat, above and below variants. Across those builds the document revision and items stayed unchanged, and one Undo still removed the authored Hole.
- **Identity.** No saved topology reference rebound to a different physical bore in these probes. At 3, 32 and 33 points, deleting a different point kept the chosen rim and Fillet. Deleting the referenced point failed the Fillet by name. Through the 64/65-position group boundary, unrelated deletions lost references, the documented group-naming limitation. Of 32 named top rims in the 64-point grid, all 32 became unresolved after removal of the first point and zero aliased another hole. The human-readable ordinal *does* change: the same surviving point ID 2 went from “Point 2” to “Point 1” after deleting ID 1 (`crates/model/src/document/sketch_holes.rs:17`).
- **History and files.** Owned-sketch deletion was refused. After deleting the Hole the released sketch could be deleted and restored. Native delete/Undo/Redo restored the item lists for Mirror, Pattern, Hole and sketch in turn. Rolled-back insertion under Shell and roll-forward preserved the inputs. A mirrored three-position pattern of two blind holes produced twelve holes at 59745.530995. Its picked edge stayed at (8,16,2) after deleting the other seed, and disappeared with its own seed. The version-29 enclosure reopened at 77973.774294 after edit, Undo, Redo and round trip.
- **Arcs.** All five specified start angles, both directions, at 10°, 180°, 180° ± 10⁻¹² and 359.9° were extruded. Formula for a chord-closed arc was height × r² × |θ − sin θ| / 2. All forty R10 cases through the half-turn boundary were exact, and all ten circles built from two half-arcs were exact. At R10 the 359.9° closing chord is about 0.01745 mm, below the 0.05 mm exact resolution, and all ten gave a qualified preview. At R100 all ten 359.9° controls were exact.
- **Revolves.** At 360°, 180° and 90°, offsets ±0.000001 and ±0.0000001 followed the stated snap, and −0.00001 crossing the axis was refused. +0.00001 retained the bore on a full turn, with qualified previews on the partial turns. The full R0.000002 bore retained both cylinders. Partial turns are finding 3. A two-contact profile (two tips reaching the axis from a concave outline) was exact at 360° and 180°. At 90° it was honestly approximate after the triangle check, even though the full and half controls passed. All three circle-profile torus turns gave the explicit triangle fallback. No arc-wrap error was observed.
- **Time and copies.** Linear cut and boss copies that overlap, one copy in air, their mirrors, and ±0.0000001 mm offsets from the seed face all gave the expected volumes. The ineffective-copy and detached-boss flags were present in the simple controls. The 257 rectangular outlines gave a qualified “more than 256 outlines” result and their exact arithmetic volume 4112. The 12-, 16- and 24-flute designer knobs finished exact, as did the boss and mirror benchmarks. The named 32-body table matched its current baseline.
- **Pending revisions.** On the hidden app, Count 12 was still building when changed to 16. The new row showed the pending status. Save wrote 16. The only settled exact readout observed was 21124.215, the 16-flute answer. A concurrent CLI STEP export of that saved revision wrote one body, which reimported exact at 21124.214730. Saving Count 24 and quitting during that build left 24 on disk. The native Export STEP button was excluded by the no-panel instruction. Its preparation path in `app/src/export/step.rs:38` snapshots the current document, skips cached settled answers for pending roots and encodes on a worker.
- **Up to Next.** Half-overhanging tool plus a second outline, different wall thicknesses, the pocket wholly inside a tool, a cut beginning inside the wall, an off-centre bore and its resize, and both open and closed voids passed. Entry and exit through a chamfer or fillet matched independent integrals. Increasing stock thickness from 10 to 16 preserved the edge-finish and two-outline answers. It roofed the original open pocket, making a second wall before the rest of the tool cleared. The cut then correctly refused. R25 and resized R30 primitive spheres produced explicit approximate cuts (triangle sphere stock), consistent with the faceted control. The exact revolved-sphere re-entry test exposed finding 2.
- **Repair controls.** A spacing below 0.000001 was refused. A failed or pending feature exposed its sketch and hid it again once built. The Point tool, nominal held-Quit recovery with a writable folder, and the source-clock scan passed their focused app tests. The failed recovery-write case of held Quit and the self-forking parity exception are findings 1 and 11.
- **Harness attempts.** The first two pattern runs mishandled the separate “whole body” edit and its undo. I corrected the disposable probe and reran both cut and boss cases in `edges.log`. The first simulated Quit used the remote command that bypasses a native close request. I reran with two native Quit events on Metal. The first mixed-selection attempts did not verify both picks. The final run captured both in the property panel before Delete. The 3 × 2 × 3 follow-on cut on the bracket establishes an approximate result only; its assumed fully embedded cutter volume was not verified and is excluded as a numerical finding.
- I ran focused release regressions and the independent probes. The owner's previously reported full test count and 31 demos are not counted as independent review runs. No open/import/save-as/export native panels were used.

## Split, merges and architecture

- The requested range diff for `app/src` shows 41 files, 6,037 insertions and 5,296 deletions. The split alone, merge `26e9a45`, shows 20 files, 5,435 insertions and 5,226 deletions. Comparing 177 original function bodies after removing whitespace and full-line comments found 170 unchanged under the same name. Of the seven differences, three extracted dispatch helpers (worker replies, commands and actions), one delegated shutdown, one registered the relocated layout, and two adjusted fixture include paths. I read the extractions. Action short-circuits remain in the outer handler, command variants still route to their original arms, and display/reply publication retains the guards and order. The split went beyond file moves. I found no behavioural loss attributable to it. See `probes/split.py` and `split.txt`.
- I inspected the 14 merges and the remerge diffs for all nine named files. The conflict in `12fae87` at `bindings.rs:527–550` kept both the recursive stop predicate and the point IDs written to Hole instance names. The scan inside that call is the separate cancellation question above. The joint behavior is exercised by a reference on a patterned/mirrored sketch Hole and by the first-wall tests. See `merge-resolutions.txt`.
- In `exact.rs` the per-copy retry and copy-effect checks coexist. In `exact/recipe.rs` the separate-cutter path, balanced union and grouped drills coexist. In `exact/names.rs` both the separate-copy state and group offsets are present. In `lib.rs` the new Hole recipe, exact-work counters, minimum pattern step and first-wall face cache survive. `mesh_engine.rs` passes the combined stop predicate into preparation and uses the new allowance. `display_worker.rs` retains revision-based publication, pending notification and the final result. `crates/model/src/file.rs` retains v30 gating, v29 centred picks and checked subprocess dispatch. `app/src/layout.rs` retains Point, Sketch points and the expanded readout. I found no discarded merge hunk in these files. The nested retry defect has a reproducible root-only condition.
- **UI thread.** The new Sketch points conversion calls `mesh.face_at` synchronously from `app/src/finish/hole_points.rs:92`. `crates/engine/src/display.rs:315` computes a closest point on every display triangle before choosing the support. This is geometry work proportional to mesh size inside the command handler. I verified the call path and did not measure a visible frame stall. The normal save and STEP encoding paths use workers. Shutdown's blocking receive is after leaving the event loop. The separate recovery correctness failure is finding 1.
- **Boundaries.** I found no new kernel type crossing into the model, app or viewport, and no added application code parsing topology-name strings to decide which face or edge they denote. Stock selection is UI policy. Projection, drilling and extrusion end decisions run through engine/document APIs. Display builds left the document revision, items and undo history intact in the lifecycle probes.
- **Timing.** The interactive wall watchdog can settle an approximate body before its CPU allowance is spent (finding 9). The display debounce schedules work; the held file-write path waits for a worker result or explicit second Quit. The scan in `app/src/tests/clocks.rs` is syntactic and its green result alone does not establish bounded waits in every subprocess.

## Eight regression tests worth retaining

1. Hold a named Save, inject a failed recovery write and issue two native Quit requests. Assert what the user is told, and verify which revision actually exists after exit.
2. Move a circular cutter across the true silhouette of a revolved sphere with a second outline requiring a deeper exit. Assert refusal before any second-wall material is removed.
3. Compare full, half and quarter turns of a tall narrow-bore annulus against analytic volume and both cylindrical radii. Include the concave two-contact profile as a triangle-validation control.
4. Parameterize sketch Hole membership and coincidence over curved inner/outer rims, azimuths and translated support frames. Assert drill count as well as volume.
5. On the bracket-slots fixture, put a named blind Hole after the mirrored cut. Check exactness, mass and STEP eligibility against the geometrically identical control.
6. Pattern bosses that both bridge old pieces and create a new detached component. Assert the detached-piece warning independently of total component count.
7. Select a point plus a line in the sketch editor. Verify both selections disappear in one Delete, that Undo restores both, and that the downstream Hole loses and regains the correct bore.
8. Feed the volume comparator an exact-to-timeout transition. Assert that its machine-readable result and summary distinguish it from a match.

## Individual probe ledger

The next lines give one outcome per measured case or control. `exact=false` means the worker qualified the result. A reference volume alongside an expected refusal describes the attempted construction only. The deliberately resized closed pocket and the unverified bracket cutter expectation are annotated. Angles are degrees. Bore diameters and coordinates are in mm.


### edges.log

- plate mirror: exact=true volume=15640.000000000000 expected=15640.000000000000 delta=0.000000000000 faces=10 edges=24 detached=false ineffective=true
- second cut on mirror control=false: exact=true volume=15626.500000000000 expected=15626.500000000000 delta=0.000000000000 faces=15 edges=36 detached=false ineffective=false
- plate mirror: exact=true volume=15640.000000000000 expected=15640.000000000000 delta=0.000000000000 faces=10 edges=24 detached=false ineffective=true
- second cut on mirror control=true: exact=true volume=15626.500000000000 expected=15626.500000000000 delta=0.000000000000 faces=15 edges=36 detached=false ineffective=false
- mirror of three rows of two point blind holes: exact=true volume=59745.530994987494 expected=59745.530995059227 delta=-0.000000071734 faces=30 edges=36
- blind hole on bracket source 11: exact=true volume=94186.261327783141 expected=94186.261327912216 delta=-0.000000129075 faces=19 edges=37
- blind hole on bracket source 17: exact=false volume=94189.930986157153 expected=94186.261327912216 delta=3.669658244937 faces=19 edges=21 reason=Some("the exact kernel could not verify this shape")
- repeated bore has name Some("Hole 1 edge (floor / wall)")
- cut after accepted mirror: exact=false volume=94195.050216481613. Exactness observed only, unverified numeric expectation discarded.
- repeat after unrelated delete Ok(Some([8.000000000000002, 16.0, 2.0]))
- rim 0 r49.98 Ok((true, 78532.67276234833))
- rim 0 r49.999 Ok((true, 78532.7867579372))
- rim 0 r50.001 Err("Hole 1: Point 1 of Sketch 1 is not on the part.")
- repeat after own delete Err(BuildError { message: "Edge: Hole 1 edge (floor / wall) is gone. Pick the piece you want on the input, then press Use Pick.", feature: Some(ErrorFeature { label: "Edge", detail_start: Some(6) }), kind: MissingPick })
- rim 1 r49.98 Err("Hole 1: Point 1 of Sketch 1 is not on the part.")
- rim 1 r49.999 Err("Hole 1: Point 1 of Sketch 1 is not on the part.")
- rim 1 r50.001 Err("Hole 1: Point 1 of Sketch 1 is not on the part.")
- rim 2.5 r49.98 Err("Hole 1: Point 1 of Sketch 1 is not on the part.")
- rim 2.5 r49.999 Err("Hole 1: Point 1 of Sketch 1 is not on the part.")
- rim 2.5 r50.001 Err("Hole 1: Point 1 of Sketch 1 is not on the part.")
- rim 5 r49.98 Ok((true, 78532.67276236486))
- rim 5 r49.999 Ok((true, 78532.78675795619))
- rim 5 r50.001 Err("Hole 1: Point 1 of Sketch 1 is not on the part.")
- rim 13 r49.98 Err("Hole 1: Point 1 of Sketch 1 is not on the part.")
- rim 13 r49.999 Err("Hole 1: Point 1 of Sketch 1 is not on the part.")
- rim 13 r50.001 Err("Hole 1: Point 1 of Sketch 1 is not on the part.")
- 64 grouped names: initial named=32; after deleting first correct=0 alias=0 missing=32
- 257 outlines: exact=false volume=4112.000000000000 expected=4112.000000000000 delta=0.000000000000 faces=1542 edges=3084 reason=Some("more than 256 outlines in the sketch")
- arc 179.9999999999 -10: exact=true volume=0.176949506501 expected=0.176949506501 delta=0.000000000000 faces=4 edges=6
- 1 holes roundtrip undo redo: exact=true volume=59929.314165292351 expected=59929.314165294229 delta=-0.000000001877 faces=7 edges=14
- cut row 3: exact=true volume=7904.000000000000 expected=7904.000000000000 delta=0.000000000000 faces=11 edges=24 detached=false ineffective=false
- arc 179.9999999999 -180: exact=true volume=628.318530717679 expected=628.318530717959 delta=-0.000000000280 faces=4 edges=6
- arc 179.9999999999 -179.999999999999: exact=true volume=628.318530717672 expected=628.318530717952 delta=-0.000000000279 faces=4 edges=6
- cut row 3 mirrored: exact=true volume=7808.000000000000 expected=7808.000000000000 delta=0.000000000000 faces=15 edges=36 detached=false ineffective=false
- 2 holes roundtrip undo redo: exact=true volume=59858.628330582607 expected=59858.628330588457 delta=-0.000000005850 faces=8 edges=16
- arc 179.9999999999 -180.000000000001: exact=true volume=628.318530717686 expected=628.318530717966 delta=-0.000000000279 faces=4 edges=6
- cut row 20: exact=true volume=7904.000000000000 expected=7904.000000000000 delta=0.000000000000 faces=16 edges=36 detached=false ineffective=true
- arc 179.9999999999 -359.9: exact=false volume=1255.044023321300 expected=1256.637061258698 delta=-1.593037937398 faces=3 edges=2 reason=Some("a sketch detail is smaller than the exact surface tolerance")
- cut row 20 mirrored: exact=true volume=7807.999999999999 expected=7808.000000000000 delta=-0.000000000001 faces=24 edges=60 detached=false ineffective=false
- 2 half arcs 179.9999999999 sign -1: exact=true volume=1256.637061434901 expected=1256.637061435917 delta=-0.000000001016 faces=4 edges=4
- cut face mirror 5: exact=true volume=7952.000000000000 expected=7952.000000000000 delta=0.000000000000 faces=11 edges=24 detached=false ineffective=true
- arc 179.9999999999 10: exact=true volume=0.176949506501 expected=0.176949506501 delta=0.000000000000 faces=4 edges=6
- cut face mirror 5.0000001: exact=true volume=7952.000000000000 expected=7952.000000000000 delta=0.000000000000 faces=11 edges=24 detached=false ineffective=true
- arc 179.9999999999 180: exact=true volume=628.318530718218 expected=628.318530717959 delta=0.000000000259 faces=4 edges=6
- arc 179.9999999999 179.999999999999: exact=true volume=628.318530718211 expected=628.318530717952 delta=0.000000000259 faces=4 edges=6
- cut face mirror 4.9999999: exact=true volume=7952.000000000000 expected=7952.000000000000 delta=0.000000000000 faces=11 edges=24 detached=false ineffective=true
- arc 179.9999999999 180.000000000001: exact=true volume=628.318530718225 expected=628.318530717966 delta=0.000000000259 faces=4 edges=6
- boss row 3: exact=true volume=8096.000000000000 expected=8096.000000000000 delta=0.000000000000 faces=11 edges=24 detached=false ineffective=false
- arc 179.9999999999 359.9: exact=false volume=1255.044023321301 expected=1256.637061258698 delta=-1.593037937397 faces=3 edges=2 reason=Some("a sketch detail is smaller than the exact surface tolerance")
- boss row 3 mirrored: exact=true volume=8192.000000000000 expected=8192.000000000000 delta=0.000000000000 faces=15 edges=36 detached=false ineffective=false
- 2 half arcs 179.9999999999 sign 1: exact=true volume=1256.637061434902 expected=1256.637061435917 delta=-0.000000001015 faces=4 edges=4
- boss row 20: exact=true volume=8144.000000000000 expected=8144.000000000000 delta=0.000000000000 faces=22 edges=48 detached=true ineffective=false
- arc -179.9999999999 -10: exact=true volume=0.176949506501 expected=0.176949506501 delta=0.000000000000 faces=4 edges=6
- arc -179.9999999999 -180: exact=true volume=628.318530717679 expected=628.318530717959 delta=-0.000000000279 faces=4 edges=6
- boss row 20 mirrored: exact=true volume=8288.000000000000 expected=8288.000000000000 delta=0.000000000000 faces=36 edges=84 detached=true ineffective=false
- arc -179.9999999999 -179.999999999999: exact=true volume=628.318530717672 expected=628.318530717952 delta=-0.000000000279 faces=4 edges=6
- boss face mirror 5: exact=true volume=8048.000000000000 expected=8048.000000000000 delta=0.000000000000 faces=11 edges=24 detached=false ineffective=true
- arc -179.9999999999 -180.000000000001: exact=true volume=628.318530717686 expected=628.318530717966 delta=-0.000000000279 faces=4 edges=6
- boss face mirror 5.0000001: exact=true volume=8048.000000000000 expected=8048.000000000000 delta=0.000000000000 faces=11 edges=24 detached=false ineffective=true
- arc -179.9999999999 -359.9: exact=false volume=1255.044023321301 expected=1256.637061258698 delta=-1.593037937397 faces=3 edges=2 reason=Some("a sketch detail is smaller than the exact surface tolerance")
- boss face mirror 4.9999999: exact=true volume=8048.000000000000 expected=8048.000000000000 delta=0.000000000000 faces=11 edges=24 detached=false ineffective=true
- 2 half arcs -179.9999999999 sign -1: exact=true volume=1256.637061434901 expected=1256.637061435917 delta=-0.000000001016 faces=4 edges=4
- BORE h=0.000001 angle=360 diameters=[20.0]
- axis 360 0.000001: exact=true volume=1256.637061439593 expected=1256.637061435905 delta=0.000000003688 faces=3 edges=2
- arc -179.9999999999 10: exact=true volume=0.176949506501 expected=0.176949506501 delta=0.000000000000 faces=4 edges=6
- BORE h=-0.000001 angle=360 diameters=[20.0]
- axis 360 -0.000001: exact=true volume=1256.637061439593 expected=1256.637061435905 delta=0.000000003688 faces=3 edges=2
- arc -179.9999999999 180: exact=true volume=628.318530718218 expected=628.318530717959 delta=0.000000000260 faces=4 edges=6
- BORE h=0.0000001 angle=360 diameters=[20.0]
- axis 360 0.0000001: exact=true volume=1256.637061439593 expected=1256.637061435917 delta=0.000000003676 faces=3 edges=2
- arc -179.9999999999 179.999999999999: exact=true volume=628.318530718212 expected=628.318530717952 delta=0.000000000260 faces=4 edges=6
- BORE h=-0.0000001 angle=360 diameters=[20.0]
- axis 360 -0.0000001: exact=true volume=1256.637061439593 expected=1256.637061435917 delta=0.000000003676 faces=3 edges=2
- arc -179.9999999999 180.000000000001: exact=true volume=628.318530718225 expected=628.318530717966 delta=0.000000000260 faces=4 edges=6
- arc -179.9999999999 359.9: exact=false volume=1255.044023321302 expected=1256.637061258698 delta=-1.593037937397 faces=3 edges=2 reason=Some("a sketch detail is smaller than the exact surface tolerance")
- BORE h=0.00001 angle=360 diameters=[20.0, 2e-5]
- axis 360 0.00001: exact=true volume=1256.637061438336 expected=1256.637061434661 delta=0.000000003676 faces=4 edges=4
- axis 360 -0.00001: ERROR The outline must lie on one side of the axis it turns about (the sketch's vertical axis)
- 2 half arcs -179.9999999999 sign 1: exact=true volume=1256.637061434901 expected=1256.637061435917 delta=-0.000000001016 faces=4 edges=4
- arc 0 -10: exact=true volume=0.176949506501 expected=0.176949506501 delta=0.000000000000 faces=4 edges=6
- BORE h=0.000002 angle=360 diameters=[20.0, 4.000000000000001e-6]
- axis 360 0.000002: exact=true volume=1256.637061439543 expected=1256.637061435867 delta=0.000000003676 faces=4 edges=4
- 33 holes roundtrip undo redo: exact=true volume=57667.367454511259 expected=57667.367454709580 delta=-0.000000198321 faces=39 edges=78
- torus 360: exact=false volume=630.052867077692 expected=631.654681669719 delta=-1.601814592027 faces=1 edges=0 reason=Some("revolving a circle uses triangles")
- arc 0 -180: exact=true volume=628.318530718218 expected=628.318530717959 delta=0.000000000259 faces=4 edges=6
- arc 0 -179.999999999999: exact=true volume=628.318530718214 expected=628.318530717952 delta=0.000000000263 faces=4 edges=6
- two contacts 360: exact=true volume=1239.881900620487 expected=1239.881900616772 delta=0.000000003716 faces=5 edges=3
- arc 0 -180.000000000001: exact=true volume=628.318530718222 expected=628.318530717966 delta=0.000000000256 faces=4 edges=6
- BORE h=0.000001 angle=180 diameters=[20.0]
- axis 180 0.000001: exact=true volume=628.318530718338 expected=628.318530717952 delta=0.000000000385 faces=5 edges=8
- arc 0 -359.9: exact=false volume=1255.044023321301 expected=1256.637061258698 delta=-1.593037937397 faces=3 edges=2 reason=Some("a sketch detail is smaller than the exact surface tolerance")
- BORE h=-0.000001 angle=180 diameters=[20.0]
- axis 180 -0.000001: exact=true volume=628.318530718338 expected=628.318530717952 delta=0.000000000385 faces=5 edges=8
- 2 half arcs 0 sign -1: exact=true volume=1256.637061434901 expected=1256.637061435917 delta=-0.000000001016 faces=4 edges=4
- BORE h=0.0000001 angle=180 diameters=[20.0]
- axis 180 0.0000001: exact=true volume=628.318530718338 expected=628.318530717959 delta=0.000000000379 faces=5 edges=8
- arc 0 10: exact=true volume=0.176949506501 expected=0.176949506501 delta=0.000000000000 faces=4 edges=6
- BORE h=-0.0000001 angle=180 diameters=[20.0]
- axis 180 -0.0000001: exact=true volume=628.318530718338 expected=628.318530717959 delta=0.000000000379 faces=5 edges=8
- arc 0 180: exact=true volume=628.318530717679 expected=628.318530717959 delta=-0.000000000280 faces=4 edges=6
- BORE h=0.00001 angle=180 diameters=[]
- axis 180 0.00001: exact=false volume=627.521347782513 expected=628.318530717330 delta=-0.797182934818 faces=75 edges=21 reason=Some("the exact kernel could not verify this shape")
- arc 0 179.999999999999: exact=true volume=628.318530717668 expected=628.318530717952 delta=-0.000000000283 faces=4 edges=6
- axis 180 -0.00001: ERROR The outline must lie on one side of the axis it turns about (the sketch's vertical axis)
- arc 0 180.000000000001: exact=true volume=628.318530717690 expected=628.318530717966 delta=-0.000000000276 faces=4 edges=6
- BORE h=0.000002 angle=180 diameters=[20.0]
- axis 180 0.000002: exact=true volume=628.318450718338 expected=628.318530717934 delta=-0.000079999596 faces=5 edges=8
- arc 0 359.9: exact=false volume=1255.044023321302 expected=1256.637061258698 delta=-1.593037937396 faces=3 edges=2 reason=Some("a sketch detail is smaller than the exact surface tolerance")
- torus 180: exact=false volume=315.026433538854 expected=315.827340834859 delta=-0.800907296005 faces=3 edges=2 reason=Some("revolving a circle uses triangles")
- 2 half arcs 0 sign 1: exact=true volume=1256.637061434901 expected=1256.637061435917 delta=-0.000000001016 faces=4 edges=4
- arc 90 -10: exact=true volume=0.176949506500 expected=0.176949506501 delta=-0.000000000000 faces=4 edges=6
- two contacts 180: exact=true volume=619.940950308984 expected=619.940950308386 delta=0.000000000599 faces=7 edges=13
- arc 90 -180: exact=true volume=628.318530717679 expected=628.318530717959 delta=-0.000000000280 faces=4 edges=6
- BORE h=0.000001 angle=90 diameters=[20.0]
- axis 90 0.000001: exact=true volume=314.159265359141 expected=314.159265358976 delta=0.000000000165 faces=5 edges=9
- BORE h=-0.000001 angle=90 diameters=[20.0]
- axis 90 -0.000001: exact=true volume=314.159265359141 expected=314.159265358976 delta=0.000000000165 faces=5 edges=9
- arc 90 -179.999999999999: exact=true volume=628.318530717676 expected=628.318530717952 delta=-0.000000000276 faces=4 edges=6
- BORE h=0.0000001 angle=90 diameters=[20.0]
- axis 90 0.0000001: exact=true volume=314.159265359141 expected=314.159265358979 delta=0.000000000162 faces=5 edges=9
- arc 90 -180.000000000001: exact=true volume=628.318530717683 expected=628.318530717966 delta=-0.000000000283 faces=4 edges=6
- BORE h=-0.0000001 angle=90 diameters=[20.0]
- axis 90 -0.0000001: exact=true volume=314.159265359141 expected=314.159265358979 delta=0.000000000162 faces=5 edges=9
- arc 90 -359.9: exact=false volume=1255.044023321301 expected=1256.637061258698 delta=-1.593037937397 faces=3 edges=2 reason=Some("a sketch detail is smaller than the exact surface tolerance")
- BORE h=0.00001 angle=90 diameters=[]
- axis 90 0.00001: exact=false volume=313.760673891256 expected=314.159265358665 delta=-0.398591467409 faces=41 edges=15 reason=Some("the exact kernel could not verify this shape")
- 2 half arcs 90 sign -1: exact=true volume=1256.637061434901 expected=1256.637061435917 delta=-0.000000001016 faces=4 edges=4
- axis 90 -0.00001: ERROR The outline must lie on one side of the axis it turns about (the sketch's vertical axis)
- arc 90 10: exact=true volume=0.176949506500 expected=0.176949506501 delta=-0.000000000000 faces=4 edges=6
- BORE h=0.000002 angle=90 diameters=[20.0]
- axis 90 0.000002: exact=true volume=314.159225359141 expected=314.159265358967 delta=-0.000039999826 faces=5 edges=9
- arc 90 180: exact=true volume=628.318530717679 expected=628.318530717959 delta=-0.000000000279 faces=4 edges=6
- torus 90: exact=false volume=157.513216769426 expected=157.913670417430 delta=-0.400453648004 faces=3 edges=2 reason=Some("revolving a circle uses triangles")
- arc 90 179.999999999999: exact=true volume=628.318530717676 expected=628.318530717952 delta=-0.000000000276 faces=4 edges=6
- two contacts 90: exact=false volume=309.577198239682 expected=309.970475154193 delta=-0.393276914511 faces=7 edges=13 reason=Some("the exact surface failed its triangle check")
- arc 90 180.000000000001: exact=true volume=628.318530717683 expected=628.318530717966 delta=-0.000000000283 faces=4 edges=6
- arc 90 359.9: exact=false volume=1255.044023321301 expected=1256.637061258698 delta=-1.593037937397 faces=3 edges=2 reason=Some("a sketch detail is smaller than the exact surface tolerance")
- 2 half arcs 90 sign 1: exact=true volume=1256.637061434901 expected=1256.637061435917 delta=-0.000000001016 faces=4 edges=4
- arc 359.9999999999 -10: exact=true volume=0.176949506501 expected=0.176949506501 delta=0.000000000000 faces=4 edges=6
- arc 359.9999999999 -180: exact=true volume=628.318530718218 expected=628.318530717959 delta=0.000000000259 faces=4 edges=6
- arc 359.9999999999 -179.999999999999: exact=true volume=628.318530718211 expected=628.318530717952 delta=0.000000000259 faces=4 edges=6
- arc 359.9999999999 -180.000000000001: exact=true volume=628.318530718225 expected=628.318530717966 delta=0.000000000260 faces=4 edges=6
- arc 359.9999999999 -359.9: exact=false volume=1255.044023321301 expected=1256.637061258698 delta=-1.593037937397 faces=3 edges=2 reason=Some("a sketch detail is smaller than the exact surface tolerance")
- 2 half arcs 359.9999999999 sign -1: exact=true volume=1256.637061434901 expected=1256.637061435917 delta=-0.000000001017 faces=4 edges=4
- arc 359.9999999999 10: exact=true volume=0.176949506501 expected=0.176949506501 delta=0.000000000000 faces=4 edges=6
- arc 359.9999999999 180: exact=true volume=628.318530717679 expected=628.318530717959 delta=-0.000000000280 faces=4 edges=6
- arc 359.9999999999 179.999999999999: exact=true volume=628.318530717672 expected=628.318530717952 delta=-0.000000000280 faces=4 edges=6
- arc 359.9999999999 180.000000000001: exact=true volume=628.318530717686 expected=628.318530717966 delta=-0.000000000280 faces=4 edges=6
- arc 359.9999999999 359.9: exact=false volume=1255.044023321301 expected=1256.637061258698 delta=-1.593037937397 faces=3 edges=2 reason=Some("a sketch detail is smaller than the exact surface tolerance")
- 2 half arcs 359.9999999999 sign 1: exact=true volume=1256.637061434902 expected=1256.637061435917 delta=-0.000000001016 faces=4 edges=4
- 65 holes roundtrip undo redo: exact=true volume=55405.420743649876 expected=55405.420744124931 delta=-0.000000475055 faces=71 edges=142
- two holes spacing 0.5: exact=true volume=59854.388499926892 expected=59854.388499946472 delta=-0.000000019580 faces=9 edges=20
- two holes spacing 4: exact=false volume=59748.991460886871 expected=59748.672587712819 delta=0.318873174052 faces=7 edges=16 reason=Some("the exact kernel could not verify this shape")
- plane z 10: ERROR Hole 1: Point 1 of Sketch 1 is not on the part.
- plane z -10: ERROR Hole 1: Point 1 of Sketch 1 is not on the part.
- plane z 0: ERROR Hole 1: Point 1 of Sketch 1 is not on the part.
- plane z -5: exact=true volume=59874.336293835222 expected=59874.336293856410 delta=-0.000000021188 faces=7 edges=14

### more.log

- sphere second wall penetration -0.02: ERROR Up to Next needs an exact input.
- cavity open=false inside=false resized=20: exact=true volume=27858.628330584874 expected=27858.628330588461 delta=-0.000000003587 faces=13 edges=26 detached=false ineffective=false
- sphere second wall penetration -0.005: ERROR Up to Next needs an exact input.
- sphere second wall penetration 0: ERROR Up to Next needs an exact input.
- first wall exit chamfer edge: exact=true volume=8801.000000000002 expected=8800.999999999998 delta=0.000000000004 faces=11 edges=27 detached=false ineffective=false
- cavity open=false inside=false resized=28: exact=true volume=40573.805328929353 expected=40573.805328941533 delta=-0.000000012180 faces=14 edges=26 detached=false ineffective=false
- sphere second wall penetration 0.005: ERROR Up to Next needs an exact input.
- sphere second wall penetration 0.02: ERROR Up to Next needs an exact input.
- cavity open=true inside=false resized=20: exact=true volume=25858.628330584877 expected=25858.628330588461 delta=-0.000000003583 faces=12 edges=26 detached=false ineffective=false
- sphere second wall penetration 0.1: ERROR Up to Next needs an exact input.
- first wall exit fillet edge: exact=true volume=8869.557088850963 expected=8869.557088854221 delta=-0.000000003258 faces=11 edges=24 detached=false ineffective=false
- r100 arc 179.9999999999 -359.9: exact=true volume=125663.706125660712 expected=125663.706125869809 delta=-0.000000209096 faces=4 edges=4
- cavity open=true inside=false resized=28: exact=true volume=38573.805328929353 expected=38573.805328941533 delta=-0.000000012180 faces=13 edges=26 detached=false ineffective=false
- two bridge plus loose repeats: exact=true volume=288.000000000000 expected=288.000000000000 delta=0.000000000000 faces=37 edges=84 detached=false ineffective=false
- r100 arc 179.9999999999 359.9: exact=true volume=125663.706125687953 expected=125663.706125869809 delta=-0.000000181855 faces=4 edges=4
- cavity open=false inside=true resized=20: exact=true volume=27915.176998343624 expected=27915.176998353076 delta=-0.000000009451 faces=14 edges=26 detached=false ineffective=false
- r100 arc -179.9999999999 -359.9: exact=true volume=125663.706125676719 expected=125663.706125869809 delta=-0.000000193089 faces=4 edges=4
- cavity open=false inside=true resized=28: exact=true volume=40715.176998343624 expected=40715.176998353076 delta=-0.000000009451 faces=14 edges=26 detached=false ineffective=false
- r100 arc -179.9999999999 359.9: exact=true volume=125663.706125671888 expected=125663.706125869809 delta=-0.000000197921 faces=4 edges=4
- DETAIL bore angle=360 height=40 area=3141.593156249643 diameters=[20.0, 4e-6] 
- tall annulus h40 a360: exact=true volume=12566.370614388539 expected=12566.370614358671 delta=0.000000029868 faces=4 edges=4
- r100 arc 0 -359.9: exact=true volume=125663.706125687866 expected=125663.706125869809 delta=-0.000000181943 faces=4 edges=4
- DETAIL bore angle=180 height=40 area=2370.796166795372 diameters=[20.0] 
- tall annulus h40 a180: exact=true volume=6283.184507182064 expected=6283.185307179336 delta=-0.000799997271 faces=5 edges=8
- DETAIL bore angle=90 height=40 area=1585.398003397305 diameters=[20.0] 
- tall annulus h40 a90: exact=true volume=3141.592253588589 expected=3141.592653589668 delta=-0.000400001079 faces=5 edges=9
- r100 arc 0 359.9: exact=true volume=125663.706125660654 expected=125663.706125869809 delta=-0.000000209155 faces=4 edges=4
- DETAIL bore angle=360 height=400 area=25761.06478597483 diameters=[20.0, 4e-6] 
- tall annulus h400 a360: exact=true volume=125663.706143417803 expected=125663.706143586707 delta=-0.000000168904 faces=4 edges=4
- r100 arc 90 -359.9: exact=true volume=125663.706125661440 expected=125663.706125869809 delta=-0.000000208369 faces=4 edges=4
- DETAIL bore angle=180 height=400 area=20880.528279714734 diameters=[20.0] 
- tall annulus h400 a180: exact=true volume=62831.845072219781 expected=62831.853071793354 delta=-0.007999573572 faces=5 edges=8
- r100 arc 90 359.9: exact=true volume=125663.706125661352 expected=125663.706125869809 delta=-0.000000208456 faces=4 edges=4
- DETAIL bore angle=90 height=400 area=14440.26333985736 diameters=[20.0] 
- tall annulus h400 a90: exact=true volume=31415.922537912036 expected=31415.926535896677 delta=-0.003997984641 faces=5 edges=9
- r100 arc 359.9999999999 -359.9: exact=true volume=125663.706125695913 expected=125663.706125869809 delta=-0.000000173895 faces=4 edges=4
- 3 Fillet initial Ok((59787.68181716679, true))
- DETAIL bore angle=360 height=1000 area=63460.1841696734 diameters=[20.0, 4e-6] 
- tall annulus h1000 a360: exact=true volume=314159.265369801084 expected=314159.265358966775 delta=0.000010834308 faces=4 edges=4
- r100 arc 359.9999999999 359.9: exact=true volume=125663.706125722121 expected=125663.706125869809 delta=-0.000000147687 faces=4 edges=4
- DETAIL bore angle=180 height=1000 area=51730.08180165123 diameters=[20.0] 
- tall annulus h1000 a180: exact=true volume=157079.612678277947 expected=157079.632679483388 delta=-0.020001205441 faces=5 edges=8
- sphere 25 through: exact=false volume=61364.784912088944 expected=61562.391847769468 delta=-197.606935680524 faces=2 edges=2 flags=Some(CombinationReport { unchanged_tool: None, separate_pieces: false, ineffective_copy: false }) reason=Some("a ball inside a combination is built from triangles")
- DETAIL bore angle=90 height=1000 area=35865.03890082516 diameters=[20.0] 
- tall annulus h1000 a90: exact=true volume=78539.806321030570 expected=78539.816339741694 delta=-0.010018711124 faces=5 edges=9
- sphere 30 through: exact=false volume=108071.454665753481 expected=108417.824577048290 delta=-346.369911294809 faces=2 edges=2 flags=Some(CombinationReport { unchanged_tool: None, separate_pieces: false, ineffective_copy: false }) reason=Some("a ball inside a combination is built from triangles")
- 3 other deletion name Ok(Some([-21.0, -25.000000000000004, 5.0])) fillet Ok((59858.36765187234, true))
- 3 own deletion name Err(BuildError { message: "Edge: edge at Box 1 front / Hole 1 wall is gone. Pick the piece you want on the input, then press Use Pick.", feature: Some(ErrorFeature { label: "Edge", detail_start: Some(6) }), kind: MissingPick }) fillet Err("Fillet 1: edge at Box 1 front / Hole 1 wall is gone. Pick the piece you want on the input, then press Use Pick.")
- 32 Fillet initial Ok((57737.79261049721, true))
- 32 other deletion name Ok(Some([24.0, -7.0, 5.0])) fillet Ok((57808.47844520275, true))
- 32 own deletion name Err(BuildError { message: "Edge: edge at Box 1 front / Hole 1 wall is gone. Pick the piece you want on the input, then press Use Pick.", feature: Some(ErrorFeature { label: "Edge", detail_start: Some(6) }), kind: MissingPick }) fillet Err("Fillet 1: edge at Box 1 front / Hole 1 wall is gone. Pick the piece you want on the input, then press Use Pick.")
- 33 Fillet initial Ok((57667.10677578668, true))
- 33 other deletion name Ok(Some([-39.0, -1.0000000000000016, 5.0])) fillet Ok((57737.79261049223, true))
- 33 own deletion name Err(BuildError { message: "Edge: edge at Box 1 front / Hole 1 wall is gone. Pick the piece you want on the input, then press Use Pick.", feature: Some(ErrorFeature { label: "Edge", detail_start: Some(6) }), kind: MissingPick }) fillet Err("Fillet 1: edge at Box 1 front / Hole 1 wall is gone. Pick the piece you want on the input, then press Use Pick.")
- 64 Fillet initial Ok((55475.845899625514, true))
- 64 other deletion name Err(BuildError { message: "Edge: edge at Box 1 front / Hole 1 wall is gone. Pick the piece you want on the input, then press Use Pick.", feature: Some(ErrorFeature { label: "Edge", detail_start: Some(6) }), kind: MissingPick }) fillet Err("Fillet 1: edge at Box 1 front / Hole 1 wall is gone. Pick the piece you want on the input, then press Use Pick.")
- 64 own deletion name Err(BuildError { message: "Edge: edge at Box 1 front / Hole 1 wall is gone. Pick the piece you want on the input, then press Use Pick.", feature: Some(ErrorFeature { label: "Edge", detail_start: Some(6) }), kind: MissingPick }) fillet Err("Fillet 1: edge at Box 1 front / Hole 1 wall is gone. Pick the piece you want on the input, then press Use Pick.")
- 65 Fillet initial Ok((55405.160064909694, true))
- 65 other deletion name Err(BuildError { message: "Edge: edge at Box 1 front / Hole 1 wall is gone. Pick the piece you want on the input, then press Use Pick.", feature: Some(ErrorFeature { label: "Edge", detail_start: Some(6) }), kind: MissingPick }) fillet Err("Fillet 1: edge at Box 1 front / Hole 1 wall is gone. Pick the piece you want on the input, then press Use Pick.")
- 65 own deletion name Err(BuildError { message: "Edge: edge at Box 1 front / Hole 1 wall is gone. Pick the piece you want on the input, then press Use Pick.", feature: Some(ErrorFeature { label: "Edge", detail_start: Some(6) }), kind: MissingPick }) fillet Err("Fillet 1: edge at Box 1 front / Hole 1 wall is gone. Pick the piece you want on the input, then press Use Pick.")

### last.log

- pocket wholly under tool exit: exact=true volume=15000.000000000000 expected=15000.000000000000 delta=0.000000000000 faces=10 edges=24 detached=false ineffective=false
- bore rim 9.99 angle 0: Err("Hole 2: Point 1 of Sketch 2 is not on the part.")
- bore rim 9.99 angle 3: Err("Hole 2: Point 1 of Sketch 2 is not on the part.")
- bore rim 9.999 angle 0: Err("Hole 2: Point 1 of Sketch 2 is not on the part.")
- bore rim 9.999 angle 3: Ok((false, 21855.07857936093))
- bore rim 10.001 angle 0: Ok((true, 21851.10765318281))
- bore rim 10.001 angle 3: Ok((true, 21851.107653183357))
- beyond flat end x=40 offset=0.0001 Err("Hole 1: Point 1 of Sketch 1 is not on the part.")
- beyond flat end x=40 offset=0.001 Err("Hole 1: Point 1 of Sketch 1 is not on the part.")
- beyond flat end x=40 offset=0.003 Err("Hole 1: Point 1 of Sketch 1 is not on the part.")
- beyond flat end x=10000 offset=0.0001 Err("The hole axis no longer meets the body.")
- beyond flat end x=10000 offset=0.001 Err("The hole axis no longer meets the body.")
- beyond flat end x=10000 offset=0.003 Err("Hole 1: Point 1 of Sketch 1 is not on the part.")
- beyond flat end x=50000 offset=0.0001 Err("The hole axis no longer meets the body.")
- beyond flat end x=50000 offset=0.001 Err("The hole axis no longer meets the body.")
- STOCK sphere -0.05 exact=true volume=27588.79020472614
- beyond flat end x=50000 offset=0.003 Err("The hole axis no longer meets the body.")
- v29 enclosure renamed undo redo reopen: exact=true volume=77973.774294072908 expected=77973.774294072908 delta=0.000000000000 faces=73 edges=148
- revolved second wall overlap -0.05: exact=true volume=26979.321229914425 expected=26979.321229929723 delta=-0.000000015298 faces=14 edges=28 detached=false ineffective=false
- STOCK sphere 0.001 exact=true volume=27588.79020472603
- revolved second wall overlap 0.001: exact=true volume=26979.321229914312 expected=26979.321229929610 delta=-0.000000015298 faces=14 edges=28 detached=false ineffective=false
- STOCK sphere 0.005 exact=true volume=27588.79020472603
- revolved second wall overlap 0.005: exact=true volume=26979.321229914312 expected=26979.321229929610 delta=-0.000000015298 faces=14 edges=28 detached=false ineffective=false
- STOCK sphere 0.01 exact=true volume=27588.79020472603
- revolved second wall overlap 0.01: exact=true volume=26979.319416628525 expected=26979.321229929610 delta=-0.001813301085 faces=15 edges=29 detached=false ineffective=false
- STOCK sphere 0.03 exact=true volume=27588.790204725985
- revolved second wall overlap 0.03: ERROR Up to Next meets the curved face (the side of Revolve 1 along Arc 1) again before the whole profile clears the front of Box 2. Choose Blind or Up to Face.
- STOCK sphere 0.2 exact=true volume=27588.790204725497
- revolved second wall overlap 0.2: ERROR Up to Next meets the curved face (the side of Revolve 1 along Arc 1) again before the whole profile clears the front of Box 2. Choose Blind or Up to Face.

### aux.log

- translated single x40 spacing=0 points=1 Some("At the point of Sketch 1")
- translated single at 40: exact=true volume=7985.862833059145 expected=7985.862833058846 delta=0.000000000299 faces=14 edges=26
- translated pair x40 spacing=0.000000032 points=2 Some("At the 2 points of Sketch 1")
- translated pair at 40: exact=true volume=7985.862833059145 expected=7985.862832866846 delta=0.000000192300 faces=14 edges=26
- translated single x50000 spacing=0 points=1 Some("At the point of Sketch 1")
- overlap Undo Redo native reopen identical Ok((59854.38849992689, true))
- translated single at 50000: exact=false volume=7985.880769674976 expected=7985.862833058846 delta=0.017936616130 faces=14 edges=26 reason=Some("the exact surface failed its triangle check")
- translated pair x50000 spacing=0.00004 points=2 Some("At the 2 points of Sketch 1")
- translated pair at 50000: exact=false volume=7985.880769674976 expected=7985.862593058846 delta=0.018176616130 faces=14 edges=26 reason=Some("the exact surface failed its triangle check")
- translated single x1000000 spacing=0 points=1 Some("At the point of Sketch 1")
- tangent Undo Redo native reopen identical Ok((59748.99146088687, false))
- translated single at 1000000: exact=false volume=7985.880769674976 expected=7985.862833058846 delta=0.017936616130 faces=14 edges=26 reason=Some("the exact surface failed its triangle check")
- translated pair x1000000 spacing=0.0008 points=2 Some("At the 2 points of Sketch 1")
- translated pair at 1000000: exact=false volume=7985.880769674976 expected=7985.858033058903 delta=0.022736616073 faces=14 edges=26 reason=Some("the exact surface failed its triangle check")
- translated single x10000000 spacing=0 points=1 Some("At the point of Sketch 1")
- translated single at 10000000: exact=false volume=7985.880769689878 expected=7985.862833058846 delta=0.017936631031 faces=14 edges=26 reason=Some("the exact surface failed its triangle check")
- translated pair x10000000 spacing=0.008 points=2 Some("At the 2 points of Sketch 1")
- edge Undo Redo native reopen identical Ok((59937.16814698816, true))
- translated pair at 10000000: exact=false volume=7985.880769689878 expected=7985.814833115734 delta=0.065936574143 faces=14 edges=26 reason=Some("the exact surface failed its triangle check")
- broken seat Undo Redo native reopen identical Ok((59488.669486977655, true))
- above Undo Redo native reopen identical Err("Hole 1: Point 1 of Sketch 1 is not on the part.")
- below Undo Redo native reopen identical Err("Hole 1: Point 1 of Sketch 1 is not on the part.")
- delete feature 5 Undo+Redo identical
- delete feature 4 Undo+Redo identical
- delete feature 3 Undo+Redo identical
- delete feature 2 Undo+Redo identical
- survivor 2 display Some("Point 2") -> Some("Point 1")
- STEP reimport notes []
- saved 16-flute STEP reimport: exact=true volume=21124.214729501324 expected=21124.214599999999 delta=0.000129501324 faces=40 edges=89

### far.log

- translated normal-X one x1000000 spacing0.0008 D0.0004: exact=false volume=819200.000000000000 expected=819199.999983915011 delta=0.000016084989 faces=12 edges=24 reason=Some("the exact kernel could not verify this shape")
- translated normal-X two dropped x1000000 spacing0.0008 D0.0004: exact=false volume=819200.000000000000 expected=819199.999967830139 delta=0.000032169861 faces=12 edges=24 reason=Some("the exact kernel could not verify this shape")
- translated normal-X two accepted x1000000 spacing0.0016 D0.0004: exact=false volume=819200.000000000000 expected=819199.999967830139 delta=0.000032169861 faces=12 edges=24 reason=Some("the exact kernel could not verify this shape")
- translated normal-X one x10000000 spacing0.008 D0.004: exact=false volume=819199.998477617861 expected=819199.998391504516 delta=0.000086113345 faces=21 edges=48 reason=Some("the exact kernel could not verify this shape")
- translated normal-X two dropped x10000000 spacing0.008 D0.004: exact=false volume=819199.998477617861 expected=819199.996783009148 delta=0.001694608713 faces=21 edges=48 reason=Some("the exact kernel could not verify this shape")
- translated normal-X two accepted x10000000 spacing0.016 D0.004: exact=false volume=819199.996952374815 expected=819199.996783009148 delta=0.000169365667 faces=29 edges=69 reason=Some("the exact kernel could not verify this shape")
- translated normal-X one x100000000 spacing0.08 D0.04: exact=false volume=819199.839675903320 expected=819199.839150456130 delta=0.000525447191 faces=14 edges=26 reason=Some("the exact kernel could not verify this shape")
- translated normal-X two dropped x100000000 spacing0.08 D0.04: exact=false volume=819199.839675903320 expected=819199.678300912259 delta=0.161374991061 faces=14 edges=26 reason=Some("the exact kernel could not verify this shape")
- translated normal-X two accepted x100000000 spacing0.16 D0.04: exact=false volume=819199.679000854492 expected=819199.678300912259 delta=0.000699942233 faces=16 edges=28 reason=Some("the exact kernel could not verify this shape")
- translated normal-X one x1000000000 spacing0.8 D0.4: exact=false volume=819183.934407552122 expected=819183.915045613656 delta=0.019361938466 faces=14 edges=26 reason=Some("the exact surface failed its triangle check")
- translated normal-X two dropped x1000000000 spacing0.8 D0.4: exact=false volume=819183.934407552122 expected=819167.830091227195 delta=16.104316324927 faces=14 edges=26 reason=Some("the exact surface failed its triangle check")
- translated normal-X two accepted x1000000000 spacing1.6 D0.4: exact=false volume=819167.869995117188 expected=819167.830091227195 delta=0.039903889992 faces=16 edges=28 reason=Some("the exact surface failed its triangle check")

### resize.log

- resize overhang and second outline depth10: exact=true volume=15477.256661174339 expected=15477.256661176918 delta=-0.000000002579 faces=11 edges=26 detached=false ineffective=false
- resize overhang and second outline depth16: exact=true volume=24763.610657869613 expected=24763.610657883070 delta=-0.000000013457 faces=11 edges=27 detached=false ineffective=false
- enter chamfer depth10: exact=true volume=8801.000000000000 expected=8801.000000000000 delta=0.000000000000 faces=11 edges=27 detached=false ineffective=false
- resize pocket depth10: exact=true volume=15000.000000000000 expected=15000.000000000000 delta=0.000000000000 faces=10 edges=24 detached=false ineffective=false
- resize pocket depth16: ERROR Up to Next meets the front of Box 2 again before the whole profile clears the front of Box 1. Choose Blind or Up to Face. (correct refusal after stock roofs the pocket)
- enter chamfer depth16: exact=true volume=14153.000000000000 expected=14153.000000000000 delta=0.000000000000 faces=11 edges=27 detached=false ineffective=false
- enter fillet depth10: exact=true volume=8869.557088862384 expected=8869.557088858741 delta=0.000000003643 faces=11 edges=24 detached=false ineffective=false
- enter fillet depth16: exact=true volume=14221.557088864500 expected=14221.557088861802 delta=0.000000002698 faces=11 edges=24 detached=false ineffective=false

### regression.log

- patterns_of_cuts_and_bosses_and_their_neighbours_are_exact_and_count_their_work — ok (measurements in raw log)
- where_the_time_goes — ignored
- a_bolt_circle_uses_the_offset_axis_and_cuts_six_holes_from_a_flange — ok
- a_circular_hole_pattern_turns_the_pick_about_the_offset_axis_of_one_flange — ok
- a_cut_copy_that_changes_the_bracket_is_exact_or_says_why_not — ok
- a_cut_copy_that_only_touches_the_bracket_leaves_it_exact_as_it_was — ok
- a_hole_copy_in_free_space_cannot_snap_back_along_its_axis — ok
- a_hole_copy_outside_the_plate_names_its_instance_and_uses_the_copy_budget — ok
- a_literal_version_five_solved_sketch_keeps_its_points_constraints_and_parent — ok
- a_nested_pattern_feeds_a_fillet_and_keeps_new_items_clear_of_its_bounds — ok
- a_new_body_clears_every_tool_in_a_nested_feature_union — ok
- a_pattern_step_too_small_to_tell_the_copies_apart_is_refused — ok
- a_quarter_circle_includes_both_ends_and_rotates_the_source — ok
- a_rotated_source_stays_put_and_its_copies_move_along_world_x — ok
- both_pattern_kinds_and_mirror_round_trip_with_their_properties — ok
- changing_the_count_rebuilds_the_row_of_holes_in_the_plate — ok
- copies_touching_a_block_keep_it_exact_and_say_when_they_change_nothing — ok
- document_copy_budget_checks_creation_inner_edits_duplicates_and_open — ok
- each_pattern_kind_numbers_its_own_names_and_open_keeps_an_older_name — ok
- identical_blind_bore_bottom_rims_refuse_the_same_limiting_fillet — ok
- invalid_arguments_and_unchanged_properties_leave_geometry_and_history_alone — ok
- linear_and_circular_patterns_repeat_both_bores_of_a_feature_mirror_after_reopen — ok
- mirroring_a_placed_blind_hole_reflects_its_entry_and_its_normal — ok
- mirroring_half_an_l_doubles_its_volume_and_can_feed_a_fillet — ok
- opening_each_feature_requires_one_existing_unshared_body — ok
- opening_rejects_invalid_pattern_and_mirror_properties — ok
- patterning_a_drilled_hole_removes_four_holes_from_one_plate — ok
- patterns_and_mirrors_can_use_the_last_file_id_only_once — ok
- removing_and_duplicating_patterns_and_mirrors_operates_on_the_whole_tree — ok
- suppressing_and_releasing_either_feature_preserves_the_placed_source — ok
- suppression_of_a_boolean_seed_requires_a_reader_that_understands_it — ok
- switching_a_boolean_repeat_keeps_placement_history_and_all_tools — ok
- a_hole_on_a_face_takes_its_positions_from_a_new_sketch_and_undo_puts_it_back — ok
- a_named_hole_face_stays_on_its_point_and_is_gone_with_it — ok
- a_point_on_the_centre_of_a_boss_rim_is_a_concentric_hole_that_follows_the_boss — ok
- a_sketch_on_a_plane_drills_where_the_plane_touches_the_part — ok
- four_points_dimensioned_to_the_edges_make_one_counterbored_hole_feature — ok
- neighbours_at_the_edge_of_the_face — ok
- neighbours_none_one_forty_and_two_in_one_place — ok
- rolled_back_mirrored_undone_and_deleted — ok
- the_top_of_a_plate_drilled_at_sketch_points_can_carry_a_new_sketch — ok
- a_boss_aimed_at_the_round_side_names_it_and_asks_for_a_flat_face — ok
- a_cutter_inside_a_round_opening_does_not_hit_the_facets_of_its_rim — ok
- a_perpendicular_drill_follows_the_bore_on_or_off_axis_from_air_or_inside_material — ok
- a_round_backing_that_the_tool_just_grazes_cannot_be_cut_as_a_second_wall — ok
- a_round_tool_excludes_its_box_corners_and_detects_a_post_just_inside_its_circle — ok
- an_up_to_next_cut_inserted_at_the_rollback_position_survives_roll_forward — ok
- one_outline_can_clear_its_wall_exactly_as_another_reaches_the_next_face — ok
- separate_outlines_clear_different_thicknesses_and_an_overhanging_outline_only_cuts_material — ok
- the_back_wall_cut_clears_the_wall_with_the_chamfer_before_it_or_after_it — ok
- the_oil_hole_leaves_the_first_wall_into_the_bore — ok
- the_raised_pillow_block_and_larger_bore_accept_the_same_oil_hole_from_a_higher_plane — ok
- every_part_builds_to_the_recorded_table_of_volumes — ok (measurements in raw log)

### app-checks.log

- finish::hole_points::tests::the_point_tool_places_one_point_per_click — ok
- features::tests::a_sketch_is_shown_while_its_feature_has_failed_or_waits_and_hidden_once_it_builds — ok
- working_files::tests::a_held_quit_or_close_brings_the_recovery_copy_up_to_date_and_a_second_quit_keeps_it — ok
- tests::clocks::no_test_waits_on_a_literal_clock_outside_the_allowed_places — ok

### Window, gate and source checks

- Release build of solid and solid-remote-client — passed offline.
- Inspect the hidden 12-flute knob and wait for the pending row — row appeared.
- Edit Count 12→16 before settlement — pending row appeared for 16.
- Save revision 16 while pending — file contained 16.
- Export saved revision 16 concurrently through the CLI — one body, 319484 bytes.
- Observe exact volumes during replacement — only 21124.215 appeared in the settled samples.
- Save revision 24 and quit before settlement — process exited and file contained 24.
- Held Save, first native Quit with unwritable recovery directory — app remained open and displayed the held-Quit prompt.
- Same Save, second native Quit — process exited, disk retained 12 rather than 9 and no recovery document existed.
- Open the annular half-turn on hidden Metal — exact readout 62831.845, analytic 62831.853.
- Shift-select Point 5 and Line 4 on hidden Metal — both present in the property panel.
- Delete, finish sketch and save — line gone and Point 5 present in the native file.
- Synthetic exact baseline versus timed-out result — comparator printed “all as recorded” and exited zero.
- Renamed sample parity function — child selected zero tests and parent passed.
- Descheduled-before-CPU-limit status — confirmed by control flow, scheduler delay not injected.
- Normalized function-body comparison and dispatch reading — 170 identical of 177, seven accounted for.
- Merger comparison of the nine named files — both sides retained at the manually resolved product conflict.
- Whole-suite and 31-demo rerun — not performed as part of this review. Existing ignored CPU diagnostic remained ignored.

Verified the disposable test sources against their preserved copies before removing them. Final git status was clean, no commit was made, and no review app or remote client remained running.
