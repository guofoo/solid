The work stands after repairs to Delete’s ownership and reference handling, Edges’ selection and commit handling, the rejected Hole pick, Replace Reference’s displayed input, the pattern count, the demo verdict and evidence, TempPlace and the three source guards. Keep v0.34 untagged.

# Second independent review of Solid

Detached revision `2906065b`. Clock start **2026-12-03 12:21:19 PST**. All volumes below are in mm³, all coordinates in mm. The evidence includes saved documents from the release window, direct command dispatch through the real widget tree and workers, and model save/delete/undo/save comparisons. The reproducers are in [probes2](probes2/). **22 findings are confirmed.** Five involve data loss (three product edits and two test artefacts), five involve wrong geometry or numbers, and twelve involve wrong behaviour. Finding 6 is confirmed at the model and command interfaces. The attempted release-window route to it is inaccessible. No crash or hang was established.

## Confirmed findings

**Data loss or corruption**

1. **CONFIRMED · A refused Hole pick can delete the existing Hole.** `app/src/commands/picking.rs:465`. Open a block with a through Hole, clear selection, press Hole and click the inside of the bore. The window correctly refuses that start. Press Delete. Hole 1 disappears immediately. Save and the file contains only Box 1. The exception for a completed Hole accepts any selected row of kind Hole, including the row whose face was just refused. Plane and Shell also inherit the refused pick. [Release window](i2bore-click.log) · [Command state](i2app5.log)

2. **CONFIRMED · Delete loses an unlisted cutter, or leaves it behind after promising the entire part will go.** `crates/model/src/document/delete_plan.rs:139`. Cut Box 1 with a filleted Box 2. Chamfer the wall made by Box 2. Delete Cut 1. There is no question. The plan includes the Cut and Fillet, misses the Fillet’s underlying Box 2, and misses the Chamfer that names that box. The ordinary delete removes Cut 1, Fillet 1 and the unlisted Box 2, and leaves the Chamfer failed. Starting instead at Box 1 offers Delete 4 and says the whole part will go. Yes leaves Box 2 as a separate 4,000 mm³ part, which persists on reopening. Both operations undo to identical bytes. [Nested-tool cases](i2moredelete2.log)

3. **CONFIRMED · Finish discards a change to which edge is rounded.** `app/src/edge_edit.rs:83`. Enter Edges on the display preview of a box. Let the exact drawing arrive. Add front/right and remove back/bottom. Both clicks name the correct edges. Finish says “nothing changed” and retains back/bottom. The saved set for comparison still uses the preview’s edge indices. All twelve indices changed. With no clicks, Finish on the same transition changes the file and creates an Undo step. [REBOUND and PREVIEW](i2app5.log)

4. **CONFIRMED · The release check erases a failed demo’s evidence.** `tools/gate/demos.sh:21`. Supply two scripts with the same basename. The first fails and the gate prints where it kept the evidence. The second passes and removes that directory, including the first script’s evidence. Final count is one pass and one failure. [Duplicate names](i2gate-actual.log)

5. **CONFIRMED · A child can remove its live parent’s test folder.** `crates/model/tests/support/temp_place.rs:113`. Create a place containing a result, fork, drop the inherited place in the child, then let the parent read its result. The parent has lost both folder and file. The inherited handle passes the device/inode check. An independently created place in an exec’d child is safe. [Child-process test](i2child.log)

**Wrong geometry or wrong numbers shown**

6. **CONFIRMED at the model and command interfaces · Replace Reference can leave a cut doing nothing inside a later Union.** `crates/model/src/document/attachment.rs:143`. Make a Ø4 × 4 cut in Box 1 and fillet one edge on Box 2. Union the filleted box with the cut box. In the widget dispatcher, roll back before the Union, select the cut’s Sketch 1, dispatch Use Pick, pick the visible top of Box 2, apply and roll forward. Solid accepts the move because both branches share their final root. The Cut still acts on Box 1, while its cutter is now positioned on Box 2. The exact volume goes from 47,941.150444 to 47,991.415927, regaining precisely 16π. An independent plate fixture saved and reopened with its cut similarly erased, restoring all of 36π. Its genuine circular-reference control refused without changing bytes. The release window hides Use Pick on this rolled-back sketch. A normal-window route to this public-model defect remains unconfirmed. [Command sequence](i2branch-ui2.log) · [Model, reopen and control](i2branch.log) · [Visible controls at rollback](i2-window-later.log)

7. **CONFIRMED · Editing an all-edge finish silently drops eleven edges.** `crates/model/src/document/finish_edges.rs:68`, `app/src/edge_edit.rs:46`. Open a 40 × 20 × 30 block filleted on all edges, press Edges, click one visible edge and Finish. The editor reports zero initially and “Added” on the first click. The original empty stored list means all sharp edges to the builder. Saving now records one edge. The real window’s fillet volume changes from 23,701.687 to 23,965.664. The corresponding chamfer changes from 23,328 to 23,920. [Window receipts](i2-window-all.log)

8. **CONFIRMED · Edges can silently repair a missing name onto the wrong maker.** `crates/engine/src/edge_set.rs:15`. Exchange the positions of a box and its duplicate behind a Boolean so the copy occupies the missing original edge’s position. The Fillet correctly fails and asks for a replacement. Enter Edges, add a different back edge and Finish. The old slot is silently resolved by position and rewritten as belonging to the copy too. Both new edge names identify maker 2. The original identified maker 1. The exact result is 7,991.415927, the hand volume for rounding two edges of the duplicate. There is also a deletion variant. Delete only the Hole supplying a selected rim, leave the Fillet failed, then add another straight edge. The unresolved rim silently disappears from the saved set. [SWAP and ABSENT](i2app-final.log)

9. **CONFIRMED · Deleting Intersect’s first stock moves the surviving body.** `crates/model/src/document/delete_plan.rs:246`. Put the cylinder operand at local X=2 and place the Intersect at X=50. Delete the stock, confirm Delete 2. The surviving cylinder moves from world X=52 to X=2. The branch that transfers placement to surviving operands runs only when the stock survives. The changed placement saves and reopens. [INTERSECT](i2del.log)

10. **CONFIRMED · The repeat receipt counts holes as feature instances.** `app/src/patterns.rs:729`. Linear or Circular Pattern, count two, of one Hole feature at two sketch points before a Fillet. Four holes result, two original and two new. The status says “Hole 1 repeated 3 times”. The command made one additional instance. Mirror correctly reports one. All three solids agree with 63,863.893783. [REPEAT points](i2app5.log)

**Wrong behaviour**

11. **CONFIRMED · Delete silently moves a radial hole six millimetres when its selected end goes.** `crates/model/src/document/delete_plan.rs:146`. Shorten a cylinder from one end with a Cut, drill 9 mm from that end and delete the Cut. No question names the Hole. The Hole remains built and its centre moves from Y=−5 to −11. Using the opposite end leaves the centre at −5. The changed datums explain both volumes correctly. Delete overlooks that the removed feature supplied the chosen end. The flat-end fixture writes version 38. A second fixture with a slanted cut end actually writes version 42 and moves from Y≈0 to −5.259004 without a question. Its opposite-end control stays at zero. [Eight authored end/maker controls](i2radial-verified.log)

12. **CONFIRMED · A fixed sketch retains a deleted stock as its owner.** `crates/model/src/document/delete_plan.rs:153`. On a fixed face of Extrude 1, leave a sketch loose, or extrude it as a separate body. Delete Extrude 1. The sketch is absent from the plan, survives reopening and still names deleted row 2 as its stock. No face-resolution request flags the missing stock. The drawing plane stays in place. The persisted stock target no longer exists. The loose sketch still has a closed outline, but both the Extrude and Extrude Cut input checks refuse it after deletion. The joined-boss control cascades correctly. [FIXED](i2delete-final.log)

13. **CONFIRMED · Removing an unrelated Fillet breaks a projection of an edge that still exists.** `crates/model/src/document/finish.rs:314`. On a base or reference plane, convert Box 1’s front/right edge from a part finished by a Fillet elsewhere, then dimension to it. Delete the Fillet. The sketch persists and says the Box 1 edge is gone. A fresh query on the surviving stock finds that exact named edge once. The splice updates face attachments but leaves the stored projection target at the deleted Fillet. Reopening preserves the error. [Both plane types](i2source.log)

14. **CONFIRMED · Delete overlooks the named end of a chamfered edge.** `crates/model/src/document/delete_plan.rs:59`. Notch a 60 × 10 × 40 block with a rectangular cutter. Chamfer the 16 mm remainder of the top/right edge. Its saved name explicitly identifies Box 2’s front face as one endpoint. Delete Cut 1. There is no question or option to remove the Chamfer along with it. The Chamfer survives and fails because its endpoint has gone. The planner reads the name’s two supporting faces but skips its endpoint faces. The starting volume of 23,592 matched the hand figure. [Named endpoint and Undo](i2end-edge.log)

15. **CONFIRMED · Selecting an Extrude and its own sketch prevents their deletion.** `crates/model/src/document/delete_plan.rs:41`, `app/src/combine.rs:441`. Select both rows and press Delete in either selection order. No question appears. Solid instructs the designer to select the already selected Extrude to delete both. The document remains unchanged. [OWN](i2app5.log)

16. **CONFIRMED · A click after Finish can leave Edges active inside the next command.** `app/src/edge_edit.rs:70`, `app/src/commands.rs:133`. Submit a two-edge Fillet and click a lit edge before the worker reply. The pick change invalidates the job. Its reply cannot close the submitted edit. Plane then opens with Edges still active and no pending edit job. The next click after Plane explicitly reported “Added edge of Box 1” for the Fillet. Cancel or a fresh Finish is needed to leave it. [Pending click and next Plane click](i2app6.log)

17. **CONFIRMED · A suppressed Fillet rejects its own part’s edges.** `app/src/state.rs:261`, `app/src/edge_edit.rs:67`. Press Edges on a suppressed Fillet, then click the original box’s edge in the view. The status says the edge is on another part. Finish asks for the body to build although the window already shows the completed block. Repair view displays the suppressed row, while Edges accepts only its input row. [Release window](i2-window-suppressed.log)

18. **CONFIRMED · Use Pick refuses a valid same-part sketch face on a healthy joined boss.** `app/src/commands.rs:388`. Start Replace Reference on an attached sketch under a joined boss. Click a remaining portion of the original stock’s top face. Its persistent face owner is Box 1. The command passes the displayed final Union as target and says the sketch depends on itself. A fixed sketch in the same setup is shown the underlying stock and succeeds. [Release window’s selection and refusal](i2-window-healthy2.log) · [Fixed control](i2app5.log)

19. **CONFIRMED · A real demo can fail its final check and still pass release.** `tools/gate/demos.sh:25`, `demos/v0.16.sh:185`. In a scratch copy of the real demo, make the Python step raise after its existing named PASS print. The shell exits nonzero before reaching its own completion call. The release check prints “1 passed, 0 did not” and removes the traceback. All three actual application processes exited normally. [Actual demo](i2gate-actual.log) · [Process receipts](i2gate-real-processes.log)

20. **CONFIRMED · The clock guard misses direct local waits and entire integration-test directories.** `app/src/tests/clocks.rs:73`, `app/src/tests/clocks.rs:140`. A two-line literal receive timeout, a direct sleep used as a wait and a reversed elapsed-time comparison pass in model/tests. A one-line literal receive timeout also passes when placed in app/tests. The last case alone makes the guard return success. None needs a value from a different file. [Clock injections](i2guards2.log)

21. **CONFIRMED · The seam guard misses a direct naming-table read.** `app/src/tests/seam.rs:89`. Write the member selector, a line comment and newline, then `face_names`. Rust still reads the same field. The guard misses it in app/src without passing the name through a helper or another file. [Seam injections](i2guards2.log)

22. **CONFIRMED · The temporary-place guard misses a literal absolute path.** `app/src/tests/temp_places.rs:69`. A remote-client test using `Path::new("\x2ftmp/canary")` has a direct literal for /tmp/canary. The scanner does not decode the escape and misses it. No macro or path concatenation is involved. [Temporary-place injections](i2guards2.log)

## Delete probes

“Same bytes” below means an actual before-save and after-Undo save compared byte for byte. The model probes take the ordinary delete path when the plan would skip its question. A description of an unshown plan is distinguished from text a designer could see. [Delete fixtures and per-row output](i2del.log) · [Reopened survivor histories with their actual states](i2survivors.log) · [Nested tools and tied sketch](i2moredelete2.log) · [Command probes](i2app5.log)

| Probe | What the question named, what survived and Undo |
|---|---|
| Base-plane sketch referring to a part edge | Delete Box 1 named Sketch 1 and offered Delete 2. Both went, independent Box 2 stayed exact at 2,000. Reopen succeeded, same bytes. |
| Reference-plane sketch referring to a part edge | Same answer and two rows gone. Box 2 and Plane 1 stayed. Reopen succeeded, same bytes. |
| Same edge supplied through a later finish, on either plane | Removing only the unrelated Fillet asked nothing. The surviving edge and failing sketch are in finding 13. Same bytes. |
| Converted edge belonging to a Mirror copy | Delete Mirror 1 named Sketch 1. Both went, Box 1 stayed. Same bytes. |
| Dimension to the circular rim of Hole 1 | Question named Sketch 1. Hole 1 and Sketch 1 went. Box 1 and Hole 2 stayed. The history finished exact at 46,869.026645 with no failed or waiting row. Same bytes. |
| Maker of a cylindrical face drilled directly | Delete Cylinder 1 named Hole 1. On the shortened cylinder it named Cut 1 and Hole 1, with cutter Box 1. Nothing remained in either case. Same bytes for both end choices and both file versions. |
| Feature making the near end of the drilled cylinder | No question. Cut 1 and Box 1 went. Cylinder 1 and Hole 1 stayed exact at a new drill position. On the flat R12 fixture the hand volumes were 15,305.904915 and 18,020.240968. For the slanted R10 fixture the hand figures were 15,645.210053 and 18,786.802707. The corresponding engine values were 15,645.210199 and 18,786.802931. Same bytes. Finding 11. |
| Feature making the end opposite the chosen datum | Same two rows went, no question and no movement of the drill. Both opposite-end controls preserved their original centre. Volumes matched their respective hand figures within 0.00023 and Undo restored identical bytes in both versions. |
| Fixed sketch with its joined boss when the first stock goes | Bar named Union 1 with Sketch 1, Extrude 2 and Sketch 2. The five named rows went, unrelated Box 1 stayed. Same bytes. |
| Fixed sketch with no feature, or with a separate boss | No question. Extrude 1 and its Sketch 1 went. Unrelated Box 1 and Sketch 2 stayed, plus Extrude 2 in the separate-body case. Dangling stock in finding 12. Same bytes. |
| Sketch on one side of a divided face after the division goes | No question. Cut 1 went with Extrude 3 and Sketch 3. Fourteen rows stayed, including Sketch 7. It resolved on the reunited face at Y=8 without a sketch error. The final part was exact at 28,294.598253 with no failed or waiting row. Same bytes. |
| Point tied to a curve in the sketch that supplied a Hole | Delete Sketch 1 named Hole 1, Delete 2. Hole and sketch both went, including their internal point, curve and tie. Box 1 stayed. Same bytes. |
| Filleted cutter as a Boolean input | Ordinary Delete of Cut 1 removes Box 2 without listing it. Delete of Box 1 instead leaves Box 2. The later named Chamfer and the named sketch variants distinguish the missing ownership from a point-only reference. Same bytes. Finding 2. |
| Named endpoint of a chamfered edge | Deleting the notch’s Cut gave no question and left the Chamfer failed. The named endpoint identified the cutter before deletion. Same bytes. Finding 14. |
| Moved Intersect’s stock | Bar named Intersect 1 and Delete 2. The cylinder stayed at the wrong world coordinate after reopening. Same bytes. Finding 9. |

### Delete question on the window

| Probe | Result |
|---|---|
| Press Delete twice | The same three-row question remained, with the same answer buttons. All three rows were still present. |
| Build running | The hidden window accepted Delete following Rebuild. Separately, the command probe observed pending root, Cut and last-feature jobs immediately before Delete, confirmed Delete 3, got only Box 1 and restored the pre-delete document with one Undo. |
| Uncommitted text | Typed width 47 into focused Box 1 width, pressed Delete without Return, then Cancel and Save. The saved width was 47. |
| Escape | Dismissed the question and preserved the rows. |
| Cancel | Dismissed the question and preserved the rows and committed width. |
| Another command | Sphere dismissed the question, created one Sphere and kept the three pre-existing rows. |
| Click the view | Dismissed the question. Box 1 and Cut 1 were still in the tree. |
| View command | Fit kept the same question. Top, Front and Iso also left the 200-row question answerable. |
| Delete Cut 1 only, then Undo | Removed Cut 1 and its owned Box 2 as the bar described. Kept Box 1 and the dependent Chamfer. The all-dependents path also offered Delete 3. One Undo restored the document. |
| Several selected rows, including a dependent | Box 1 and Chamfer 1 selected together produced one question naming Cut 1 and owned Box 2. Delete 4 removed the union of the requested sets. Undo restored it. |
| A row selected with its own sketch | Both selection orders refused. Finding 15. |
| First feature of a part | The ordinary keyway named the whole part and marked three rows. In the independent-box projection control the unrelated Box 2 stayed. The nested cutter and placed Intersect counterexamples are findings 2 and 9. |
| Two hundred features | The release window named Box 1, Round 1 through Round 4 and “195 more, marked in the tree”, with Delete 200. Nineteen virtualized round rows were exposed to accessibility. Four view commands and Cancel answered. A separate widget assertion counted 200 marked rows. A second real window used 199 enabled, non-duplicating Mirrors. It likewise named four and 195 more, accepted four view commands, deleted exactly 200 rows and restored identical CAD-written bytes on Undo. The final whole part read “about 24000 mm3” and explained the 64-step approximation limit. |

[Question and canvas](i2-window-question.log) · [Field, Escape and command switch](i2-window-field.log) · [Rebuild](i2-window-running3.log) · [200 suppressed-feature case](i2-window-long.log) · [200 active features, canonical file](i2-window-200-canonical.log) · [Active workers and selections](i2app5.log)

## Edges probes

| Probe | Result |
|---|---|
| Add an edge | Release-window keyway fixture lit the new edge, rebuilt and restored the one-edge feature on Undo. |
| Remove an edge | A lit edge was taken away, with the volume and stored set following the removal. Removing the last edge was refused. |
| Do both in one visit | Added back/top and removed front/top, finished with Return, saved just back/top. Redo restored that same point after Undo. Finding 3 covers the same action across a drawing replacement. |
| Same edge twice | With the drawing stable, add then remove returned the original set and an unchanged undo description. |
| Edge of another part | Explicitly selected a second built Box’s edge. The editor refused it and retained the original set. Finding 17 covers a false refusal on the feature’s own part. |
| Bad additional edge | A valid R2 round on a big block plus a 1 mm cube was changed to include the cube’s edge. Feature became failed with the 1 mm clearance reason. One Undo restored identical bytes and exact 23,966.663706, the original hand figure. |
| Untouched Finish | Stable drawing gave the same file, revision and undo description. Preview replaced by exact gave a spurious edit on a box and a holed box. Finding 3. |
| Escape and Cancel Edges | Restored the feature, cleared the highlights and added no feature change. |
| Another command before Finish | A row pick or a modelling command ended the unsubmitted edit. Fit kept it. A command after submission normally allowed the submitted edit to complete. A second click while submitted breaks that sequence, finding 16. |
| Undo and Redo | Saved one-visit edge replacement and Redo match. Existing-edge and added-edge selections both carried lasting names. |
| Resize the stock | Lengthened the 40 mm block to 44. Two parallel unit-radius rounds rebuilt to 26,381.115038. The two unit chamfers rebuilt to 26,356. Both equal the hand figures. |
| Repeated Fillet under Mirror | One edge to two, exact 47,982.831853 to 47,965.663706. Undo restored the first, Redo restored both. After resize, exact 52,762.230077 matched the two-copy figure. |
| Repeated Fillet under Linear Pattern | Same two-copy hand figures, same Undo, Redo and resize result. |
| Chamfer | Explicit-edge set changed 23,980 to 23,960 and Undo restored it. The all-edge Chamfer lost eleven edges, finding 7. |
| Fillet on a Hole’s rim | Filleting the second rim gave 22,983.300915, versus 22,988.995633 for one rim. After stock resize it gave 25,383.300915. Both stored names survived. |
| Missing named edge with another maker at the same coordinates | An unrelated addition wrote the substitute into the old slot. Finding 8. |
| Suppressed Fillet | Its own visible input was reported as another part, finding 17. |

For a straight radius-r edge of length L the removed volume is Lr²(1−π/4). For a chamfer of leg a it is La²/2. The circular-rim test integrates the swept quarter-circle cross-section at its changing radius. [Hand formulas](probes2/edge_geoms2.rs) · [Window steps 5–6](i2-window-demo.log) · [One visit, Undo and Redo](i2-window-onevisit.log) · [All edges](i2-window-all.log) · [Worker and exact-body results](i2app6.log)

## Command ownership

| Probe | Result |
|---|---|
| Switch between the original feature commands | The repository’s actual command-pair test and all 20 picking tests passed. Both command-first Linear and Circular Pattern refused the round rim and retained the staged selection. |
| Existing tools left for a new neighbouring command | Twelve open tools with a held input, each followed by Delete, Edges or Extrude, gave 36 clean switches on the ordinary two-box/point-sketch fixture. No unexpected edit, staged job or surviving pick. |
| Hole first, valid round face, then another command | Clicking the exterior cylinder created Hole 1. Plane retained that completed row as the result and had zero face picks. |
| Hole first, refused round face, then another command | Clicking inside the existing bore produced a refusal, yet Delete removed the old Hole. Plane and Shell also inherited the face. Edges left the stale pick behind after declining the Hole row. Finding 1. |
| Plane first | Leaving staged Plane for Delete, Edges or Extrude retained no input. Selecting the face before Plane started a plane query normally. |
| Delete question then another command or pick | Cancelled the question. The ordinary view click did not commit deletion. The rejected-bore input was the destructive exception at entry to Delete. |
| Edges then a feature command | Before Finish, the next modelling command exited Edges. A stale submitted edit can consume Plane’s next click, finding 16. |
| Sketch point selected then Extrude | In an open sketch with an entity picked, Extrude used the sketch, closed its editor and selected the created Extrude. The select-first control gave the same result. |
| Sketch point selected then Revolve | Without a centreline the axis question appeared. With one authored centreline a valid open-sketch Revolve and its select-first control each returned 1,206.371579, equal to 6π(10²−6²). Neither retained an entity pick. |
| Select first with no tool open | Fourteen entry paths consumed the intended ordinary selection. Fillet, Chamfer, Shell, Hole, Mirror, Linear and Circular Pattern, Rib, Extrude Cut, Sweep and Loft submitted work. Plane requested face geometry, Revolve without a centreline requested its axis and Extrude created its body. These are command-entry checks. The matrix of subsequent builds is below. |

[Repository command tests](i2native-picks.log) · [New switches, valid radial pick, revolve volume and selection receipts](i2app6.log)

## Repeats on picked references

Each table cell is the final exact volume after the later Fillet. Each column used an actual picked reference on the displayed final part. Every tested history was checked independently: the Fillet’s input became the repeat, the repeat’s input was the original operation, and its row and the sketch/tool rows preceded the Fillet. Selecting the inner Extrude of the Cut correctly repeated the Cut.

| Seed before a later Fillet | Linear on picked straight edge | Circular about picked axis | Mirror across picked face | Hand volume |
|---|---:|---:|---:|---:|
| Hole at two sketch points | 63,863.893783 | 63,863.893783 | 63,863.893783 | 63,863.893783 |
| Up to Next Hole from an offset reference plane | 75,662.831853 | 75,662.831853 | 75,662.831853 | 75,662.831853 |
| Radial blind Hole in a flanged cylinder | 52,730.715538 | 52,730.715538 | 52,730.715538 | 52,730.715538 |
| Attached Extrude Cut | 63,813.628301 | 63,813.628301 | 63,813.628301 | 63,813.628300 |
| Attached Rib | 60,198.831853 | 60,198.831853 | 60,198.831853 | 60,198.831853 |

The common block and boss contribute 64,000, with 400(1−π/4) removed by the finish. Each two-point pattern instance removes 8π. The Ø4 blind cut removes 16π per instance. A second plate supplies a real intervening void for Up to Next, adding 12,000 to stock and leaving a 10 mm drill through the first plate, removing 40π per instance. On the flange, the drill’s curved entry uses the half-intersection of perpendicular cylinders and its flat bottom at radius 17. The L bracket adds 2,700 per rib, before subtracting the finish.

For the planar fixtures the original entry at (25,5,0) had its linear copy at (25,5,10), its 180° copy at (−5,5,20), and its mirrored copy at (−45,5,0). The radial hole bottoms moved from (17,−8,0) to (17,−4,0), (−17,−8,0) and (17,8,0) respectively. In the two-point case all four expected centres were present. The wrong status count is finding 10. [Calculated reference values and fixtures](probes2/repeats2.rs) · [Final worker receipts, positions and row order](i2app6.log)

## Replace Reference

| Case in the hand-back or neighbouring path | Result |
|---|---|
| Attached joined boss, another part | Refused and preserved bytes, stock, extents and volume. The fixed joined-boss variant was also refused by the model. Its normal repair view exposed just its stock. |
| Cut, another part | Refused at model entry and retained the cut volume and position. The later common-Union exception at the model interface is finding 6. |
| Hole at sketch points, another part | Refused with the Hole’s name and original part. The Hole’s solid and the document stayed the same. |
| Rib, another part | Refused with “Rib 1 is a rib of Part 1”. The valid starting L bracket and rib gave 57,516. No bytes changed. |
| Named face on the same original stock | The direct model move succeeded. The normal release window explicitly said “Selected the top of Box 1”, then refused that same stock face on a healthy joined boss. Finding 18. |
| Face genuinely made by its own feature | Refused as circular and kept the same document bytes. |
| Free sketch, no feature built | Moved across parts. Subsequent join and drill inputs referred to the new part. |
| Separate boss | Moved with its sketch, remained separate and named the new part. |
| First sketch of a part | Moved the whole part with it and kept that part separate. |
| The old supporting face is gone | Changed the old Box into a sphere, then chose another part’s top face. Use Pick repaired the loose sketch. Removing the old stock entirely also worked and named the removed stock. |
| Repair a fixed sketch | The fixed joined-boss sketch accepted an actual face of its underlying stock and became attached. Same document before Undo and after Redo as at the respective original steps. |
| Face of a Duplicate | Rejected for the held sketch as another part. |
| Face of a pattern’s copy | Accepted by the model as the same part. The boss cap was at Y=43 and volume was 48,000+27π. |
| A piece removed whole | The engine’s widened-slot case reported the selected piece gone. The surviving-piece case kept its identity. |
| Undo, Redo and disk | Accepted moves reversed and replayed exactly. The original file tests also saved after the refusal, move, Undo and Redo and checked the files. |
| Different input to a later Union | Two independent geometries recovered precisely the lost cut volume on the model/command path. A hidden-window control established that the rolled-back sketch has no Use Pick button. Finding 6 distinguishes that limit. |

[Model tests](i2native-model.log) · [Real controls](i2-window-healthy2.log) · [Command suite](i2app6.log) · [Rib and true cycle](i2branch.log) · [Removed-piece test](i2pieces.log)

## Source guards, demo gate and TempPlace

The guard injections went into a disposable copy of the layout. I ran the repository’s actual three guard implementations against that copy. The repository’s source and test directory lists were used by the guards themselves. [Driver](probes2/guards2.py) · [Detected lines](i2guards-final.log) · [Reach across directories](i2guard-reach.log)

| Probe | Result |
|---|---|
| Seam, earlier cases | Caught all seven earlier forms in app/src. |
| Seam, five new cases | Caught comparison with a constructed String, reversed equality, method equality and matches on dereferenced text. Missed the direct field access with a line comment after the dot in both app/src and crates/viewport/src. |
| Clocks, earlier cases | Caught all six earlier local deadline, named duration, constructor, comparison and named-seconds examples. |
| Clocks, five new cases | Caught an elapsed-vs-duration comparison and a literal expression inside a timeout. Missed a multiline literal timeout, a direct sleep as the sole wait and a comparison with elapsed time on the right. |
| Clocks, integration-test directory | A separate app/tests injection containing just a direct, single-line literal timeout made the entire guard pass. The matrix confirmed the same gap in tools/remote/tests and a new unlisted crate. The four existing crates all caught the eight expected lines. |
| Temporary places, earlier cases | The listed/self-test forms, spaced alias and /var/tmp path were found. The harmless inline comment was ignored. The assembled concat! path still passed, as documented. The same 37 lines were detected in the app, model, engine, viewport, worker, remote-client and new unlisted crate test directories. |
| Temporary places, five new cases | Caught a comment inside a direct call, var_os reading TMPDIR, a raw string with three hashes and an environment iterator comparing to TMPDIR. Missed a directly encoded literal /tmp path. |
| Architecture paragraph | The stated limits are too narrow for all three guards. Each missed an example that stays entirely in one file, without an indirect API or macro. Findings 20–22. |
| Old generic PASS followed by a failure | Both the release runner and the default-folder wrapper rejected it and retained evidence. A genuine named completion passed. |
| Named PASS followed by a failed step | Both wrappers accepted it. An injected final assertion in the actual v0.16 demo reproduced it with the actual hidden app. Finding 19. |
| Application exits and script goes on | A simulated child exit 86 followed by successful script steps passed. A real hidden Solid process was then quit and reaped, its next remote request failed, and a script that continued still passed. A literal crash of the CAD process was **not induced**. The real test exercised the lost-process condition while obeying remote-only shutdown. |
| Helper prints the last line | A helper printed the canonical line, the parent exited 7, and both wrappers reported pass. |
| Simultaneous demos from one working folder | Two concurrent release invocations got distinct output directories and each passed its own test. |
| Simultaneous demos given the same explicit output folder | A synthetic producer made a frame. While it was alive a second demo that made no frame passed by reading that one. The release runner, giving the reader its own fresh directory, failed it correctly. An explicit shared folder gives the caller shared files. |
| All 34 checked-in demo prologues | All parsed under sh. On a scratch copy of each actual prologue, recursive launch, successful private cleanup, retention after premature zero exit and preservation of caller-supplied output all passed. [34 prologues](i2prologues.log) |
| Duplicate basename in one release invocation | A failed case and a subsequent successful case shared the same runner subdirectory. The successful case deleted the failed case’s evidence. Finding 4. |
| TempPlace, original proposed test 7 | Removing an old place before allocating the next same-label place did not reuse the old name. A manually created successor at the *exact old pathname* kept its file when the old owner dropped. |
| TempPlace, replaced by symlink | Both the replacement symlink and the target’s result survived dropping the old owner. |
| TempPlace, dropped in a child | An exec’d child cleaned its own folder and preserved its parent’s file. The fork-with-inherited-owner variation removed the live parent’s file, finding 5. |

[Gate variants](i2gate.log) · [Actual v0.16 failure and duplicate names](i2gate-actual.log) · [Concurrency and app exit](i2gate-shared.log) · [Folder identity controls](i2child-final.log)

## Architecture

- `app/src/commands/picking.rs:465` decides that a chosen Hole is the command’s result from its kind. N-089 assigns the meaning of what a command built to a typed result. The distinction is observable in finding 1.
- `app/src/edge_edit.rs:83` decides two edge selections are the same by comparing draw IDs across mesh revisions. The engine can distinguish the two physical edges on both meshes. Finding 3 shows the loss. `app/src/patterns.rs:729` likewise derives the number of feature repeats from the worker’s count of drill entries. Finding 10 shows why those meanings need separate values.
- `app/src/patterns/attached.rs:32` works out that a row and a reference are on the same part using the window’s own root lookup and pick list. The document already exposes part ownership. The fifteen tested combinations gave the right geometry.
- The edge rebuild and pattern Boolean run on workers. Entering Edges still resolves each stored pick on the UI thread at `app/src/edge_edit.rs:46`. Name binding searches candidates at `crates/engine/src/bindings.rs:256` and the coordinate fallback scans rendered edges at `crates/engine/src/display.rs:328`. Delete plans synchronously, repeatedly walking dependencies at `crates/model/src/document/delete_plan.rs:130`, tries a deletion on a document snapshot at line 219, and plans again at confirmation at line 230. These are synchronous geometry lookup and document work. No blocked kernel build, UI-thread file operation or unresponsive window was observed in the reviewed paths. The 200-row control answered all four view commands.
- No vendor kernel type was found crossing into the model, app or viewport in the four changes. The engine-owned StraightEdge proof type is passed across the public interface. Its caller cannot construct its private payload.

## Eight tests worth keeping

1. Reject a Hole-first click on an existing bore, then press Delete, Plane or Shell. Require the original file and an empty incoming pick set. Keep the successfully created radial Hole as a positive control.
2. Delete the Cut of a filleted cutter, then repeat from the first feature. Compare the plan’s exact IDs against removed rows and the surviving world poses, including the Intersect variant. Require identical saved bytes after one Undo.
3. Table-test deleted stock and named references with a radial end, fixed stock, named edge endpoint and a surviving projection. Check the bar, surviving attachment and next modelling command.
4. Seed Edges from the all-sharp representation, on Fillet and Chamfer. Count and identify the lit edges, remove one, and verify the saved set and exact volume.
5. Replace preview with exact while Edges is open. Test untouched Finish and a swap of edges whose numeric IDs collide. Include a missing name at another maker’s edge and require an explicit replacement.
6. Test Replace Reference against the feature’s actual stock at its place in history. Accept the healthy stock face, reject a genuinely circular face and prevent a cut from vanishing onto another branch of the same final Union.
7. Apply a picked-reference repeat to a two-point Hole before a Fillet. Assert the instance count, all four centres, final volume and row order for linear, circular and mirrored copies.
8. Feed the release runner a checked-in demo’s early canonical marker followed by an actual failed step. Require failure and its traceback to survive a second input with the same basename.


## Verification limits

The release binary ran on hidden windows with review-owned data, lock and document paths. The fifteen picked-reference repeats and their native worker results ran through the app command/state layer. A separate GPU replay of all fifteen cells was **not run**. The full workspace suite and all 34 complete demo workflows were **not rerun**. This pass targeted the four merges, including the real v0.34 Edges/Delete steps, the injected real v0.16 failure, all 34 script prologues, 28 existing model tests, 20 existing command-picking tests, nine existing face-sketch tests and the widened-slot engine test.

Two controls prevented false findings. The authored flat-ended radial part writes version 38, so the version-42 check uses a slanted rim and asserts the actual saved version and exact-end field. An untouched hand-written 200-row fixture retained its original compact spelling on initial Save. After Undo the writer emitted explicit default suppression fields. Comparing CAD-written files on both sides gave identical bytes. The part at 200 active operations also explicitly reports the 64-step approximate result, which was used as the terminal condition.

### Reproducing the checks

The standalone model files in [probes2](probes2/) use the repository’s test support module. [The archive check](probes2/archive_check.py) maps each one to its integration-test filename. [The widget harness](probes2/make_harness.py) makes a review-owned copy of the app source to reach private command entry points. It adds one temporary app integration-test entry. The release application itself used the unmodified repository source. With the harness created, the widget tests use `I2_PROBES=$O/probes2 cargo test --release --offline -p solid --test review_i2_app ri2_`. The Python guard and gate drivers use the private folder provided by [the TempPlace runner](probes2/place_runner.rs). Each hidden-window driver sends remote quit and waits for the process to exit.

The three native guards passed on the cleaned tree, with four seam, two clock and six temporary-place tests. [Seam](i2clean-seam.log) · [Clocks](i2clean-clocks.log) · [Temporary places](i2clean-places.log)

All seven temporary worktree test files matched their archived copies before removal. Git status is clean at `2906065b`. The temporary runner directory is empty and no review app remains. [Cleanup and process check](i2cleanup.log)

**Clock** 2026-12-03 12:21:19 PST to 2026-12-03 13:23:56 PST. Elapsed 1:02:37.
