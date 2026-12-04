Withdraw v0.34. Cancelling a command can make Delete erase an existing sketch or body, deleting a cutter can silently move a hole 4 mm, and exact volumes can display an incorrect last digit.

# Third independent review of Solid v0.34

Detached tag ae3904c6. Clock readings from `date` were **2026-12-03 17:54:58 PST** and **2026-12-03 19:24:51 PST** (1:29:53 elapsed). Reproducers are in [probes3](probes3/). All 22 original instances were repaired. The archived second-pass probes were replayed against the release crates and the widget dispatcher. Results below record what happened, including old assertions whose preconditions a repair removed.

## Replay of the second pass

| # | Result on this tag |
|---|---|
|1|Repaired for the inward bore. The hidden window refused the pick, and Save after Delete retained Box 1 and Hole 1. Plane still has a separate cancellation defect.|
|2|Repaired. The nested cutter goes with its complete subtree and its dependent Chamfer.|
|3|Repaired, but see finding 6 for a named edge on a resized preview. Twelve preview indices changed on the block, but Finish retained the same bytes and Undo depth. The changed-set worker committed exactly the chosen edges. [Worker receipt](i3logs/finish-exact)|
|4|Repaired. A failure followed by a passing script of the same basename preserved the first script’s evidence at the path printed.|
|5|Repaired. A forked child dropped the inherited TempPlace and the parent still read its result. Independent child, replaced folder and symlink controls passed.|
|6|Repaired. Use Pick in the rolled-back Boolean refused the other branch. The part kept its 47,941.150444 mm³ volume and serialized identically.|
|7|Repaired. Edges lit 12 edges of each all-edge block. One click and Finish saved 11 edges for both the Fillet and Chamfer.|
|8|Repaired. After the two makers exchanged places, the missing name remained a build error. Removing a Hole under a two-edge Fillet reported one lost and preserved the missing rim. Both old postconditions unwrapped a build that now correctly refuses.|
|9|Repaired. Intersect’s surviving cylinder stayed at world X=52 through deletion and reopening. Undo restored the original bytes.|
|10|Repaired. Both the linear and circular two-point Hole repeats reported one repetition. The original volume probes passed.|
|11|Repaired. The as-left probe stopped when it tried to inspect the now-deleted Hole. The adapted probe confirmed all eight choices of maker/end, v38/v42 and end orientation, including one-step Undo to identical bytes.|
|12|Repaired. The loose fixed sketch, joined boss and separate boss were all declared and removed with their support. Each undid to identical bytes.|
|13|Repaired, but see finding 9 for a surviving Intersect operand. The base-plane and reference-plane projections found the same surviving edge after the finish was removed.|
|14|Repaired. The cut’s named edge endpoint brought the dependent Chamfer into the question.|
|15|Repaired for the requested owner plus sketch, but see finding 3 for two owned sketches. The dispatcher removed both rows together.|
|16|Repaired in the pending-worker replay. The late click did not change the submitted edge set, which committed and closed.|
|17|Repaired. The suppressed Fillet refused Edges before picking and gave the Unsuppress instruction.|
|18|Repaired in the dispatcher. Both the healthy joined boss and its fixed control accepted their surviving stock face.|
|19|Repaired, but a helper can still end a demo early. Injecting a final exception after a literal named PASS in the actual v0.16 demo produced exit 1, a release failure and retained evidence. All three hidden app processes exited 0.|
|20|Repaired for the original statements, including the app integration-test directory. New local spelling escapes remain below.|
|21|Repaired for the original comment-split member read. New direct reads still pass below.|
|22|Repaired, but see finding 18 for another legal escape. The escaped absolute path in a remote-client test was detected. New probes below.|

Archive replay output includes two old app assertions that unwrap an exact result where the repaired model returns a missing-edge error, an old model assertion that unwraps a Hole the repaired planner removes, and the former wording “a rib of Part” where the corrected message names Union 1. I inspected those outcomes and reran the affected cases with the new expected state. The files include the original receipts and the adapted controls. [Old app probes](i3logs/app-replay2) · [Old model probes](i3logs/replay-model) · [Radial controls](i3logs/radial-complete) · [Edge controls](i3logs/finish-exact)

## Confirmed findings

Eighteen findings. Three involve loss of work, four wrong geometry or numbers, and eleven wrong behaviour. No cosmetic or suspected findings.

1. **CONFIRMED · Loss of work.** `app/src/planes.rs:245` and `:234`. On a one-box document press Escape to clear selection, press Plane, then Shift-click the top face as the first of two parallel faces. Escape says “Plane cancelled” and clears the face highlight. Delete immediately removes Box 1. Saving produced an empty document. The Cancel Plane button also left the box deletable, with the face still visibly picked. Directly switching to Select or Delete while Plane was asking preserved Box 1. The cancelled Plane left its row in selection after its visit ended. [Four hidden windows and saved files](i3logs/plane-visit)

2. **CONFIRMED · Loss of work.** `app/src/commands/picking.rs:239`. Clear selection, press Revolve Cut, then click the unused sketch. The axis list opens. Press Escape and Delete. The saved file lost the entire sketch. Switching to Select before Delete did the same, as did Delete directly from the axis question. All three also reproduced with Revolve. The command drops its visit record before the axis question takes over, so leaving that question retains the existing sketch for the next command. [Six saved release-window results](i3logs/turn-visit) · [Undo during axis choice also left Sketch 2 deletable](i3logs/turn-more) A command-first cut refused by its worker (“The cut removes no material”) also left the picked sketch deletable. Selecting the sketch before starting the command was the control. [Worker refusal and saved documents](i3logs/worker-pick)

3. **CONFIRMED · Loss of work.** `crates/model/src/document/delete_plan.rs:91`, `crates/model/src/document/deletion.rs:195`. Select the feature row of a two-section Loft and press Delete. The saved file is empty, and the only receipt is “Deleted Loft 1.” Neither section sketch was named. A Sweep did the same to its profile and path. Deleting a leaf without a question is the documented policy. The defect is that the receipt omits the two other rows actually removed, although the planner had identified both. One Undo recovered all three. [Hidden-window receipts](i3logs/owner-turn-window)

4. **CONFIRMED · Wrong geometry.** `crates/model/src/document/delete_plan.rs:181`. Shorten a Ø24 cylinder with a slab. On the slab’s own branch a Cut makes its top face and a Fillet rounds a far corner. Drill the cylinder 9 mm from the end left by the slab. Delete that inner Cut. The release window immediately removed it, named only the cutter and never mentioned Hole 1. The exact build retained Hole 1 and its centre moved **4 mm**, from Y=−5 to Y=−1, including after reopening. The opposite-end control stayed at −5. The cylinder lost precisely 4π·12² mm³ in both trials. Delete follows the cylinder’s stock chain and misses the operation that made the end on the tool branch. Both window Undos restored the exact original bytes. [Model geometry](i3logs/nested-radial) · [Window and files](i3logs/nested-window)

5. **CONFIRMED · Wrong number.** `crates/engine/src/digits.rs:144` and `:179`. Drill two orthogonal, centred Ø32 through holes along the 160 and 80 mm axes of a 160 × 80 × 120 block. Inclusion–exclusion gives 1,536,000 − 240π·16² + 16·16³/3 = **1,364,825.880697** mm³. The exact property panel showed **1,364,825.883**. Its estimated bound was 0.000161 on a 0.002076 error before rounding. A standard 40 × 20 × 30 block with Ø18 drills showed 12,619.859 where the correct rounded value is 12,619.860. This finding is the new displayed precision guarantee on the facade, independently of the known kernel issue. [Numerical receipts](i3logs/digits-extra) · [Release windows](i3logs/digit-window)

6. **CONFIRMED · Wrong geometry after a false repair instruction.** `crates/engine/src/edge_set.rs:23`, `app/src/edge_edit.rs:243`. Fillet two named edges of a box, then widen it from 40 to 60. Enter Edges on the new preview. It says the front/right edge “is gone” and enables Take Away Lost. Click it and Finish after the exact mesh arrives. The valid edge has been removed from the document. Both exact names resolved before and after the resize. The two-edge result was 35,982.831853 mm³. The saved one-edge result was 35,987.123890 mm³. The difference is exactly a 20 mm straight round of radius 1. [Preview, exact matches and committed edit](i3logs/new-app) · [Three hidden window sessions, including mesh-only and exact reopen](i3logs/resized-window)

7. **CONFIRMED · Wrong geometry.** `crates/model/src/document/sketch/ties.rs:194`. Draw horizontal and vertical lines crossing at (10.4, 20) and another vertical at grid X=10. Put a point exactly on the first crossing. The dispatcher saved (10, 20), tied to the wrong vertical. With a collinear overlapping horizontal instead of the extra vertical, the same input still moved to X=10 and tied to the two horizontals, leaving the vertical under the pointer unconstrained. The release window reproduced both variants: an isolated target and a closer zoom were correct, while a wider two-crossing view and the overlapping lines saved X=10. The test records both the raw pointer and the actual saved constraints. [Dispatcher clicks and ties](i3logs/app-geometry) · [Saved release-window coordinates and relation IDs](i3logs/near-cross-window)

8. **CONFIRMED · Wrong behaviour.** `crates/model/src/document/extrusions.rs:263`. Make a Revolve Cut about the sketch’s own Horizontal axis, then edit its sketch in the same document. Adding a point, line or circle fails with “Duplicate point 5.” A length dimension fails with “Duplicate constraint 5.” All four edits work after reopening. Commit copies the prepared rows, including a newly materialized horizontal guide, but leaves the sketch ID allocator behind. Delete/Undo of that groove also changed the saved next IDs from [5,5,5] to [7,6,7]. A user-drawn axis control round-tripped through Delete/Undo. [Editing controls](i3logs/turn-edit) · [Delete results](i3logs/table-complete)

9. **CONFIRMED · Wrong behaviour.** `crates/model/src/document/finish.rs:320`. Intersect a 50 mm cube with a smaller box wholly inside it. On a base plane, project the smaller box’s edge and dimension to it. Delete the Intersect. Both boxes stay, the edge has exactly one match on its maker, but the projection now names the larger box as source and reports the smaller box’s edge gone. Reopening preserves the error. The reference-plane variant does the same. Face attachments choose the surviving operand by name two lines below this unconditional projection reassignment. [Projection and reopen controls](i3logs/project-release)

10. **CONFIRMED · Wrong behaviour.** `app/src/commands.rs:386`. Select a sketch and press Use Pick. Click its stock face for the repair and switch directly to Plane. The dispatcher created Plane 1 from that face, with no face selected before Use Pick. With Delete instead it offered Box 1 and everything built on it. Escape cleared the visit. A hidden-window control with an unnamed preview face tried the same stale operand and refused it as unnamed. [Dispatcher](i3logs/matrix-all) · [Window](i3logs/ref-plane-window2) A release window with a loose sketch on the box’s named top face saved a new Plane 1 made from that pick. [File and window receipt](i3logs/replace-exact-window)

11. **CONFIRMED · Wrong behaviour.** `app/src/history.rs:107`, `app/src/combine.rs:681`. Fail the first extrusion of a ten-hole part and attach a separate boss's sketch directly to its face. The hidden tree showed twelve rows waiting for Extrude 1 while the status said ten. A second rebuild on the same file gave twelve. With an intervening reference plane the tree had fourteen waiting rows and the status said eleven. The displayed count depends on which part answers. [Direct support, twice](i3logs/last-windows) · [Plane support](i3logs/failures) After all root and nested jobs finished, five of five direct-face runs still reported ten of twelve. [Drain and count](i3logs/settled-counts)

12. **CONFIRMED · Wrong behaviour.** `crates/model/src/document/part_names.rs:60`. Rename the first part’s heading to “Part 2”, then create a cylinder as a second part. Both headings read “Part 2” and both persist on reopen. Undo and Redo also reproduce it. The default-number search examines item names and reserved numbers but misses the user’s heading. Duplicating the renamed part correctly chose “Part 2 copy”. [Model and saved files](i3logs/names) A second route also produced two Peg headings. Name the second part Peg, Intersect it with the first, rename the visible part Peg, then remove the Intersect. Both operands now display Peg. [Revealed operands](i3logs/names-all) · [Two actual tree buttons after Redo and reopen](i3logs/heads-split)

13. **CONFIRMED · Wrong behaviour, lost display precision.** `crates/engine/src/digits.rs:179`. A rectangular plate 34,567.8987 × 30,432.1689 × 0.3211 mm has an exact volume of 337,789,535.907009 mm³. Direct decimal multiplication gives 337,789,535.907009077073. The computed solid was within 0.00000008. The window showed **337789540**. It rounded to 10 mm³, four decimal places coarser than the panel’s normal 0.001 mm³. The `area × bounding diagonal` rounding allowance is 0.969 mm³ even with no curved faces or fitted edges. Three other flat stock sizes reproduced the increasing loss. The figure is a valid rounding to tens; its precision matters to someone comparing two cuts. [Four exact builds](i3logs/plates) · [Four release windows](i3logs/plate-window)

14. **CONFIRMED · Wrong behaviour.** `app/src/finish.rs:518`. Start with two named, live box edges in Edges. In mesh-only mode deliberately remove the front/top edge, then Finish. Where the worker supplies no names in its successful reply, the commit takes that empty answer as authoritative. Commit also erases the name of the untouched back/bottom edge and saves only its point. Resize the box from 40 × 20 × 30 to 40 × 28 × 38. The Fillet fails with “The edge is no longer at the stored point.” Restoring just the saved name makes the identical one-edge edit rebuild to 42,551.415927 mm³, equal to 40·28·38 − 40(1 − π/4). Both edges were live at the start, and this reproduction never invoked Take Away Lost. [Worker/resize control](i3logs/stripped) · [Release window saved without the surviving name](i3logs/resized-window)

15. **CONFIRMED · Wrong behaviour.** `demos/lib/gate.sh:14`, `app/src/tests/demo_lines.rs`. Source a helper that calls `demo_passed` before the caller’s final verification. It exits the calling shell with zero. The verification never runs, the release check reports one pass and erases the run folder. A background child that sources the helper and calls it can also provide the sole success line when the parent exits zero. A nonzero parent, stderr-only output, trailing space and CR all fail correctly. [Executed scripts](probes3/gate_variants.py) · [Verdicts](i3logs/gate-new) Both incomplete scripts ended textually in `demo_passed` and also passed the repository’s demo source guard. [Guard and gate together](i3logs/verdict-guard)

16. **CONFIRMED · Wrong behaviour.** `app/src/tests/clocks.rs:37`. A test importing `Duration as D` and calling `rx.recv_timeout(D::from_secs(2))` passes the guard. Importing `sleep as pause` and calling it outside a loop passes too. The architecture promises coverage of a number written within the file. The repository walk finds the file. [Injections](probes3/guards.py) · [Classifier results](i3logs/guards) The unchanged guard also admitted a thirteenth occurrence of an allowed literal. A tagged modelling test uses a fixed 120-second allowance and asserts exactness at `crates/model/tests/fitted_edges.rs:33`. The repository gives tests 900 seconds. [Compiler check](i3logs/guards-compiled) · [Duplicate allowance](i3logs/guards-extra)

17. **CONFIRMED · Wrong behaviour.** `app/src/tests/seam.rs:79`. Reading `m.r#face_names.len()` in app product code passes, as does comparing a same-function alias for the description against a list of strings. Both use the engine’s naming data directly in the window. The old comment-split read is caught. [Injections](probes3/guards.py) · [Classifier results](i3logs/guards) Even `(&n.description) == "Top"` passed the guard and compiled against the tagged engine. [Compiler check](i3logs/guards-compiled)

18. **CONFIRMED · Wrong behaviour.** `app/src/tests/temp_places.rs:152`. Rust accepts a single string literal spelling the first slash as `\u{2_f}`. The release guard accepted it in a new test crate although the compiled string was exactly `/tmp/file`. Its decoder drops the underscore-containing code point. [Compiler and guard](i3logs/guards-extra)

## Probe results

### Delete and its dependencies

The table records actual removals and the resulting history after reopening the saved file. A hidden question in the model is never counted as a bar shown to the designer. Row numbers are document IDs. “Same” compares files saved before deletion and after one Undo. [Source of fixtures and probe](probes3/i3_table.rs) · [Full receipts](i3logs/table-final)

| Case and selected ID | Visible question or immediate receipt | Gone | Remaining rows | Rebuild after reopen | Undo bytes |
|---|---|---|---|---|---|
| Loft [1] | Delete Sketch 1 and what is built on it: Loft 1? Sketch 2 goes with them. That is all of Part 1, as Shift+Delete | [1, 2, 3] | Empty | No body | Same |
| Loft [2] | Delete Sketch 2 and what is built on it: Loft 1? Sketch 1 goes with them. That is all of Part 1, as Shift+Delete | [1, 2, 3] | Empty | No body | Same |
| Loft [3] | No bar. Deleted Loft 1 | [1, 2, 3] | Empty | No body | Same |
| Rib [4] | Delete Union 1 and what is built on it: Rib 1 and Sketch 2? Box 1 goes with them | [3, 4, 5, 6] | 1 Sketch 1, 2 Extrude 1 | Built | Same |
| Rib [5] | Delete Sketch 2 and what is built on it: Rib 1? | [5, 6] | 1 Sketch 1, 2 Extrude 1, 3 Box 1, 4 Union 1 | Built | Same |
| Rib [6] | No bar. Removed Rib 1. Union 1 and its Rib sketch stay | [6] | 1 Sketch 1, 2 Extrude 1, 3 Box 1, 5 Sketch 2, 4 Union 1 | Built | Same |
| Sweep [1] | Delete Sketch 1 and what is built on it: Sweep 1? Sketch 2 goes with them. That is all of Part 1, as Shift+Delete | [1, 2, 3] | Empty | No body | Same |
| Sweep [2] | Delete Sketch 2 and what is built on it: Sweep 1? Sketch 1 goes with them. That is all of Part 1, as Shift+Delete | [1, 2, 3] | Empty | No body | Same |
| Sweep [3] | No bar. Deleted Sweep 1 | [1, 2, 3] | Empty | No body | Same |
| chamfer-on-groove [5] | Delete Cut 1 and what is built on it: Chamfer 1? Revolve 2 and Sketch 2 go with them | [3, 4, 5, 6] | 1 Sketch 1, 2 Revolve 1 | Built | Same |
| duplicate-independent [3] | No bar. Removed Union 1 with its tool Cylinder 1. Box 1 stays | [1, 3] | 2 Box 1, 4 Box 2, 5 Cylinder 2, 6 Union 1 copy | Built | Same |
| duplicate-reverse [6] | No bar. Removed Union 1 copy with its tool Cylinder 2. Box 2 stays | [5, 6] | 1 Cylinder 1, 2 Box 1, 3 Union 1, 4 Box 2 | Built | Same |
| line-axis [1] | Delete Cylinder 1 and what is built on it: Union 1 and Linear Pattern 1? | [1, 3, 4] | 2 Box 1 | Built | Same |
| line-axis [2] | Delete Box 1 and what is built on it: Union 1 and Linear Pattern 1? Cylinder 1 goes with them. That is all of Part 2, as Shift+Delete | [1, 2, 3, 4] | Empty | No body | Same |
| line-axis [3] | Delete Union 1 and what is built on it: Linear Pattern 1? Cylinder 1 goes with them | [1, 3, 4] | 2 Box 1 | Built | Same |
| line-edge [1] | Delete Cylinder 1 and what is built on it: Union 1? | [1, 3] | 2 Box 1, 4 Linear Pattern 1 | Built | Same |
| line-edge [2] | Delete Box 1 and what is built on it: Union 1 and Linear Pattern 1? Cylinder 1 goes with them. That is all of Part 2, as Shift+Delete | [1, 2, 3, 4] | Empty | No body | Same |
| line-edge [3] | No bar. Removed Union 1 with its tool Cylinder 1. Box 1 stays | [1, 3] | 2 Box 1, 4 Linear Pattern 1 | Built | Same |
| mirror-face [1] | Delete Cylinder 1 and what is built on it: Union 1? | [1, 3] | 2 Box 1, 4 Mirror 1 | Built | Same |
| mirror-face [2] | Delete Box 1 and what is built on it: Union 1 and Mirror 1? Cylinder 1 goes with them. That is all of Part 2, as Shift+Delete | [1, 2, 3, 4] | Empty | No body | Same |
| mirror-face [3] | No bar. Removed Union 1 with its tool Cylinder 1. Box 1 stays | [1, 3] | 2 Box 1, 4 Mirror 1 | Built | Same |
| ring-axis [1] | Delete Cylinder 1 and what is built on it: Union 1 and Circular Pattern 1? | [1, 3, 4] | 2 Box 1 | Built | Same |
| ring-axis [2] | Delete Box 1 and what is built on it: Union 1 and Circular Pattern 1? Cylinder 1 goes with them. That is all of Part 2, as Shift+Delete | [1, 2, 3, 4] | Empty | No body | Same |
| ring-axis [3] | Delete Union 1 and what is built on it: Circular Pattern 1? Cylinder 1 goes with them | [1, 3, 4] | 2 Box 1 | Built | Same |
| shaft [3] | Delete Sketch 2 and what is built on it: Cut 1 and Revolve 2? | [3, 4, 5] | 1 Sketch 1, 2 Revolve 1 | Built | Changed (finding 8) |
| shaft [4] | Delete Revolve 2 and what is built on it: Cut 1? Sketch 2 goes with them | [3, 4, 5] | 1 Sketch 1, 2 Revolve 1 | Built | Changed (finding 8) |
| shaft [5] | No bar. Removed Cut 1 with its tool Revolve 2, Sketch 2. Revolve 1 stays | [3, 4, 5] | 1 Sketch 1, 2 Revolve 1 | Built | Changed (finding 8) |
| shell [1] | Delete Cylinder 1 and what is built on it: Union 1? | [1, 3] | 2 Box 1, 4 Shell 1 | Built | Same |
| shell [2] | Delete Box 1 and what is built on it: Union 1 and Shell 1? Cylinder 1 goes with them. That is all of Part 2, as Shift+Delete | [1, 2, 3, 4] | Empty | No body | Same |
| shell [3] | No bar. Removed Union 1 with its tool Cylinder 1. Box 1 stays | [1, 3] | 2 Box 1, 4 Shell 1 | Built | Same |
| shift [3] | Delete Sketch 2 and what is built on it: Cut 1 and Revolve 2? | [3, 4, 5] | 1 Sketch 1, 2 Revolve 1 | Built | Same |
| shift [4] | Delete Revolve 2 and what is built on it: Cut 1? Sketch 2 goes with them | [3, 4, 5] | 1 Sketch 1, 2 Revolve 1 | Built | Same |
| shift [5] | No bar. Removed Cut 1 with its tool Revolve 2, Sketch 2. Revolve 1 stays | [3, 4, 5] | 1 Sketch 1, 2 Revolve 1 | Built | Same |
| tray-hole-and-its-support [6, 8] | No bar. Removed Union 1 with its tool Extrude 2, Sketch 2. Shell 1 stays. Removed Hole 1. Shell 1 and Sketch 3 stay | [4, 5, 6, 8] | 1 Sketch 1, 2 Extrude 1, 7 Sketch 3, 3 Shell 1, 9 Sketch 4, 10 Extrude 3, 11 Cut 1, 12 Linear Pattern 1, 13 Sketch 5, 14 Extrude 4, 15 Cut 2, 16 Sketch 6, 17 Extrude 5, 18 Union 2 | Body built. Loose Sketch 3 failed | Same |

Additional deletion cases follow.

- **Radial Hole datum and angle zero.** On both file versions 38 and 42, deleting the cylinder's maker named Hole 1, removed it, and left no orphan. Direct deletion of the end-making Cut also named it, from either end. All eight Undos restored the bytes. With the end generated inside the cutter’s branch the bar disappeared and the still-built Hole moved, as in finding 4. [Eight original variants](i3logs/radial-complete) · [Nested variant](i3logs/nested-radial)
- **Local sketch geometry.** A Revolve’s axis is a curve in the owning sketch, or one of its datum axes. Both sketch and Revolve are counted when the Cut depends on them. A direct dimension or point relation to another sketch’s curve cannot be constructed in this file model. Constraint IDs resolve within one sketch. The supported external dimension goes through a projected part edge. Base-plane and reference-plane projections were exercised, including the wrong Intersect survivor in finding 9. [Projection receipts](i3logs/project-release)
- **Plane offset.** Selecting an existing user plane and pressing Plane offered a base plane, a flat face or two parallel faces. It created no new row. The model supports Base, Face or Midway at an offset. A user plane offset directly from another user plane was therefore not run. [Actual command](i3logs/first-select)
- **Loose sketch on the tray.** Explicitly deleting Hole 1 and the Boolean that supplied its support left Sketch 3. On opening the result, the tree showed “Sketch 3 (failed)” and selecting it named the removed top of Extrude 2. The main body rebuilt. One Undo restored the original bytes. [Saved window](i3logs/last-windows)
- **Independent corpus.** On 29 committed designer, demo and regression documents, 2,529 individual and paired selections produced no removal outside the planner's row list. Comparing the planner with itself cannot detect a wrong datum or an incomplete user receipt. The nested-hole and Loft/Sweep probes checked the actual position or the visible receipt. On the 200-row part, the release bar named the first four Mirrors plus 195 more, Delete removed all 200 rows and Undo restored the same file and the displayed 24,000 mm³. [Corpus results](i3logs/corpus)

### A tool's selections

Every line below used the widget command entry points. The Plane, Revolve, Revolve Cut, Hole and Replace Reference cases also used hidden release windows. The refusal, Escape, switch and Undo columns of the dispatcher log are separate fresh documents. Each ended by issuing Delete. A legitimate preselected feature can still be deleted by that final command. [Full exit matrix](i3logs/matrix-all) · [Select first](i3logs/first-select) · [Edges and Delete visits](i3logs/special-visits)

| Tool | Result |
|---|---|
| Hole | An inward bore pick was refused. Delete preserved the prior hole. An accepted cylindrical pick created and selected a new Hole, which remained selected after a switch. Exiting a partial points visit cleared its staged operands. Selecting a flat face first staged the Hole build. |
| Plane | A preselected flat face staged plane resolution. Refusal and direct tool switch were clean. With the first of two parallel faces picked, Escape or Cancel Plane followed by Delete removed the box, finding 1. |
| Revolve | A point-only sketch was refused and Delete removed nothing. An accepted command-first sketch survived neither Escape, switching, direct Delete nor Undo followed by Delete while its axis was asked for. A sketch selected before Revolve correctly fed the axis chooser. |
| Revolve Cut | Same axis-menu results as Revolve. A command-first cut refused by the build worker also left the input sketch selected. Selecting the sketch before starting the command and pressing Revolve Cut in the open sketch both worked. [More refusal and Undo controls](i3logs/turn-more) · [Release window](i3logs/turn-visit) |
| Mirror | Incomplete visits dropped refused and staged operands on exit. Select first retained the body and asked for the mirror plane. The completed picked-face control produced the measured mirror. |
| Linear Pattern | Refusal, Escape, switching and Undo left no unrelated deletable input. Select first staged the chosen body. The replay also measured a pattern along a picked straight edge. |
| Circular Pattern | Same exit and select-first results. A round rim was refused at the direction pick. A picked cylindrical axis produced the expected count and volume. |
| Fillet | Tested staged and refused edge picks before each exit. Delete inherited no tool-picked body. A deliberate edge selected first staged the Fillet job. |
| Chamfer | Same four exits. A deliberate edge selected first staged the Chamfer job. |
| Shell | Same four exits for face picks. Selecting an open face first staged Shell. |
| Rib | Same four exits for partial visits. Selecting the open line sketch and its stock first staged the actual Rib build. |
| Edges | Accepting a groove rim then escaping or switching discarded the edit. A foreign edge was refused. Subsequent Delete removed only the explicitly preselected Chamfer. Undo left nothing selected. Select first opened its saved set. |
| Replace Reference / Use Pick | Escape cleared the face. A refused edge, a switch to Hole or Plane, or Delete could transfer the repair pick. Undo cleared it. A sketch selected before Use Pick was the repair target. Shift-selecting an additional face before pressing Use Pick instead produced “Select a failed or suppressed finishing feature.” In the release window, selecting Sketch 1 in the tree, then normally clicking the right face **before** pressing Use Pick correctly moved it from the top to the right face and saved that attachment. [Select-first release control](i3logs/select-ref-window) Findings 10 and the Cut/Intersect controls below explain the outcomes. |
| Delete question | The input Cut was explicitly selected. A view command retained the question. Escape or switching dismissed it, and another Delete asked again about the same four rows. Undo cleared it. No click in this question is a feature operand. No unrelated item disappeared. |
| Extrude Cut and Sweep | Additional dispatcher controls dropped partial picks on exit. The results for a sketch tool giving way to a feature and a preselected profile are in the archived command probes. [Replay](i3logs/app-replay2) |

### Edges

| Probe | Result |
|---|---|
| Two different feature makers | Kept Box 1 back/bottom and Box 2 front/top. Hand and build both 24,797.317477 mm³. |
| Mirror’s copy | Kept the original and copy 2 as distinct names. Hand and build both 47,995.707963 mm³. |
| Two rims cut by a groove | The distinct intersections with Revolve 2 lines 4 and 2 survived Finish. Hand and build both 17,295.877334 mm³. |
| Chamfer on a boss’s rim | Kept the block edge and Cylinder 1 top/wall. Hand and build both 24,540.982623 mm³. [Four geometry checks and names](i3logs/app-geometry) |
| Edge splits | Increasing the upstream cutter’s depth from 8 to 24 mm split the named edge, as did moving the notch across it. Rebuild reported a split. Edges showed one lost and one live and kept both until Take Away Lost. |
| Edge joins | Moving the notch back made the former piece disappear as a distinct edge. Rebuild refused the old name. After explicitly dropping that slot, the live edge still cut 7.5 mm³, leaving 17,920.5 mm³ in both translated-notch controls. Changing the depth instead gave 17,464.5 when split and 17,800.5 when rejoined, as calculated from the box and the overlap of the cutter. [Resize both ways](i3logs/resize-topology) |
| Every edge, then an upstream gain | Input grew from 12 to 24 edges. An untouched “every” set remained “every” and grew with it. A set edited to eleven stayed eleven. The all-edge non-box build returned an approximate mesh, so no exact volume is claimed for it. [Topology changes](i3logs/edge-change) |
| Genuine lost versus unnamed preview | One genuine loss plus one live name behaved correctly. A valid name moved by a dimensional resize could be erased as “lost” when the new preview arrived, finding 6. |
| Double Finish | Two submissions produced one stored edit. One Undo returned the old set and Edges reopened on that set. The second press could report “Press Edges on a Fillet or a Chamfer first.” [Dispatcher](i3logs/new-app) |
| Rapid clicks across the worker reply | Six toggles, exact replacement at each of seven boundaries. All seven saved the same three edge names. Hand volume 24,000 − 120(1 − π/4) = 23,974.247780 mm³. [All transitions](i3logs/rapid) |
| Commit still running | A late click left the submitted set intact. A no-click Finish across differently numbered preview/exact meshes caused no Undo step. The changed-set control committed the two intended edges on both tools. [Worker](i3logs/finish-exact) |

### Revolve Cut

For a shaft of radius 12 and length 40 with bore radius b, the stock is 40π(144 − b²). A rectangular tool removes fπL(R² − r²), where L and the two radii are clipped to the stock and f is the angle divided by 360°. I checked the same removal by multiplying the rectangle’s area L(R − r) by its centroid travel fπ(R + r), then checked the exact solid and its STEP readback. All values below are mm³. [Fixtures, dimensions and second calculation](probes3/i3_revolve.rs) · [Exact builds and STEP](i3logs/revolve)

| Probe | Result |
|---|---|
| External shaft groove | Stock 18,095.573685, tool overlaps radii 9–12 for 4 mm. Cut 1 reads 17,303.892336. |
| Groove inside a bore | Bore radius 4. Tool overlaps radii 4–7 for 5 mm. Result 15,566.591599. |
| Ring off the end | Tool extends beyond X=20. Only 4 mm of full end stock is removed. Result 16,286.016316. |
| Partial angle | A 90° groove on the bored shaft leaves 16,713.272917. The separately driven release demo also measured a quarter of its own full groove. |
| Sketch’s own axis | Horizontal and Vertical both produced 17,303.892336. The new Horizontal-axis guide prevented further sketch edits in the same session, finding 8. |
| Centreline away from the origin | Offset 26 mm, ordinary centreline, result 16,851.502994. A second axis through (16, −8) with direction (0.8, 0.6) gave 17,303.892336, within 0.000000005 of its hand figure. A profile entirely on the negative side gave the same volume as its positive-side control. |
| Profile touching the axis | A rectangular profile sharing an edge with the axis left 17,982.476349. For a cone touching at a point and a conical ring sharing one apex, the independent removals π·10·64/3 and π·10·(64 − 16)/3 agreed with exact builds. [Oblique and touching controls](i3logs/groove-oblique) |
| Profile crossing the axis | Refused with a one-side instruction. Document unchanged. |
| Tool outside the stock | Refused “The cut removes no material.” Document unchanged by the cut. The next Delete can still consume the command-first sketch, finding 2. |
| Open profile | Refused for lack of a closed outline. Document unchanged. |
| Tool removes everything | Refused “The cut removes the entire base body.” Document unchanged. |
| Tool divides the stock | The release tree had one Part 1 heading and one Cut 1. Its panel read 17,190.795 mm³. [Visible tree and volume](i3logs/heads-split) STEP read two solids, 7,690.618816 + 9,500.176184. The unannounced split is already listed. |
| Edit Sketch | The demo changed the groove bottom from 18 to 17 and the removed volume rose from 89.535391 to 130.768794. New point, line, circle and length dimension after using Horizontal exposed finding 8. |
| Roll Back / Roll Forward | Roll Back before Cut 1 marked the Cut, tool, sketch and downstream Chamfer as rolled back. Roll Forward returned Chamfer 1 at 17,294.598 mm³. [Window](i3logs/last-windows) |
| Undo / Redo | A separate hidden release window changed the angle to 90°, undid to 17,303.892336 at 360°, then redid to 17,897.653348 at 90°. Saving again gave identical post-edit bytes. [Angle Redo](i3logs/groove-redo) Delete/Undo of the user-drawn-axis version gave identical bytes. Horizontal-axis Delete/Undo changed the sketch counters. [Demo](i3logs/rev-demo) · [Counter test](i3logs/table-final) |
| Delete with Chamfer on groove | The bar named Cut 1, Chamfer 1, Revolve 2 and Sketch 2. Those four went. Sketch 1 and Revolve 1 rebuilt. One Undo gave identical bytes on the reopened fixture. |
| Mirror | Mirroring the offset groove across X=8 clips 6 mm of the copy to the stock. 16,851.502994 − 6π(144 − 100) = 16,022.122533, as built. |
| Circular Pattern | Second non-overlapping 90° groove removed another 251.327412. Built 16,461.945505. |
| Hole into groove | Ø0.6 blind hole 2 mm into the flat groove wall removed 0.18π. The exact build matched. |
| Save, reopen, save | The seven successful rectangular-tool fixtures each produced identical bytes on the second save. This is a separate operation from the failing Delete/Undo test. |
| STEP out and in | Seven model-API STEP round trips agreed with both closed forms. Six came back as one solid, the divided one as two. No native file panel was involved. |

The four Edges hand figures were also recalculated using only stock dimensions, independent of the engine’s reported lengths and volumes. With r=0.5 and q=r²(1−π/4), the first two removals are 50q and 80q. The groove starts at π[144·40−4(144−81)] and loses 4π[(12−r)q+r³/6]. The boss starts at 24,000+175π and loses 40r²/2+π(5r²−r³/3). All agreed within 0.000000023 mm³. [Independent arithmetic](i3logs/hand-volumes)

### Verdict, folders and guards

| Probe | Result |
|---|---|
| Background child prints the line | The parent did no verification. Its child called the shared helper, the parent returned zero and the gate passed. The planned final marker did not exist. |
| Last line has a trailing space | Gate failed and retained the run folder. |
| Last line ends in CR | Gate failed and retained the run folder. |
| PASS written only to stderr | Gate failed with no success line on stdout. |
| Helper calls demo_passed early | Sourcing the helper exited the main shell with zero before the later failing step. Both the source guard and gate passed, finding 15. Running that helper in a subshell and then actually exiting nonzero correctly failed even with PASS as the last stdout line. |
| Failed and successful runs reuse a basename | The failed run’s evidence and its printed path remained intact after the successful run. |
| Concurrent runs share a parent folder | Two failed runs produced two distinct retained folders, each with its own evidence. [Verdict variations](i3logs/gate-new) · [Old failure replay](i3logs/gate-replay) · [Guard plus gate](i3logs/verdict-guard) |
| Actual v0.16 late failure | A real exception injected after the older success print failed the gate. Its three hidden app processes exited normally. [Process receipts](i3logs/gate-processes) |
| TempPlace child | An independently executed child cleaned its own place and retained the parent's result. A forked child explicitly dropped the inherited helper and preserved the live parent’s result. |
| TempPlace replacement | A distinct folder, a replacement at exactly the old path, and a symlink in its place all survived the former owner's drop. The symlink's target retained its data. [All ownership controls](i3logs/child) |
| Old guard inputs in each applicable tree | The clock corpus produced 11 detections per location, temp places 38, and the seam corpus 12 in app and viewport product source. Tested app integration, model, engine, viewport, worker, remote client and an unregistered future crate for clocks and temp places. [Matrix](i3logs/guards-extra) |
| Five new clock spellings | A hex literal in recv_timeout was caught. Aliased sleep, a Duration alias, a parenthesized constructor, and elapsed-seconds comparison with .ge() passed. These forms compile. [Injection run](i3logs/guards) · [Rust compilation](i3logs/guards-compiled) |
| Five new seam spellings | Description bytes directly compared and .eq_ignore_ascii_case() were caught. A raw field identifier, direct parenthesized comparison and array membership through a same-function alias passed and compiled. |
| Five new temp-place spellings | A line-continued literal, hex-escaped TMPDIR, a raw identifier and a nested import alias were caught. Constructing TMPDIR with concat! passed and is covered by the documented assembly exception. A sixth input, one Unicode-escaped literal with an underscore, passed despite decoding to /tmp/file. [Injection run](i3logs/guards) · [Literal execution](i3logs/guards-extra) |
| The twelve allowed clocks | Twelve entries exist and the baseline guard checks that each occurs. Repeating one in the same file created a thirteenth literal clock the guard accepted. It checks presence per entry, not uniqueness per site. |
| All members walked | The common walker reached source in every real checkout member and the test-only future crate. Its manifest check reads only the first line starting with members. A package whose library source lives elsewhere raised “member … was not read” with a one-line members array. The same manifest with a multiline array passed. The actual current manifest is single-line. [Manifest controls](i3logs/guard-manifest) |

The five new injections for each guard were compiled or classified separately. “Caught” means the guard test failed and named the injected line. The same-format baseline passed. [Exact snippets](probes3/guards.py) · [Results](i3logs/guards)

| Guard | Single injection | Outcome |
|---|---|---|
| Clocks | Import sleep as pause, then call pause with a literal duration outside a loop. | Missed |
| Clocks | recv_timeout with a hex literal number of seconds. | Caught |
| Clocks | Import Duration as D and call D::from_secs(2). | Missed |
| Clocks | Parenthesize Duration::from_secs, then call it with 3. | Missed |
| Clocks | Compare elapsed seconds using .ge(&2). | Missed |
| Seam | Directly read m.r#face_names. | Missed |
| Seam | Compare (&n.description) with "Top". | Missed |
| Seam | Compare n.description.as_bytes() with a byte string. | Caught |
| Seam | Compare the description using .eq_ignore_ascii_case(). | Caught |
| Seam | Alias the description locally and search an array for it. | Missed |
| Temp places | Spell /tmp across a backslash-continued literal. | Caught |
| Temp places | Read the key produced by concat!("TMP", "DIR"). | Missed, within the disclosed exception |
| Temp places | Hex-escape the M in TMPDIR. | Caught |
| Temp places | Call std::env::r#temp_dir(). | Caught |
| Temp places | Use a nested import alias for env, then call temp_dir. | Caught |

### Replace Reference, ties and naming

| Probe | Result |
|---|---|
| Replace between the operands of Cut | A sketch consumed by an earlier cut could not move to the other operand of a later Cut. Its error named the original stock. File content and 19,886.902664 mm³ were unchanged. |
| Replace between the operands of Intersect | Same refusal on Intersect; file content and 4,000.000000 mm³ were unchanged. [Both Booleans](i3logs/replace-boolean) |
| Use Pick under a boss joined to a pattern copy | Moved the sketch from the left of its stock to the right face made by copy 2. The stock ID stayed the patterned stock, the attachment changed and the body still measured 48,037.699112 mm³. Undo and Redo restored identical before/after content. [Named copy](i3logs/replace-copy) |
| Refused drag | The original immovable point did not acquire a relation. The window named the constrained point, another free point and three remaining freedoms. Saving showed unchanged geometry. A drag that could reach the curve created the tie. [Window](i3logs/tie-drag) · [Accepted control](i3logs/tie-original) |
| Point on arc | The original hover promised Arc 1 and the click saved (26,22) with one coincident relation. The saved point remained on the arc. [Window and file](i3logs/tie-arc) |
| Isolated off-grid crossing | The original line-chain corner was tied to both actual lines. In the calibrated release window, the isolated crossing saved X=10.4 with both intended IDs. The wide view of two nearby crossings saved X=10 and the other vertical. In the collinear case the click nearer X=10.4 saved X=10 tied to two horizontals. Two distant parallel supports also stayed distinct. Adding another support through the nearby grid point exposed finding 7. [Original cases](i3logs/tie-original) · [Neighbouring crossings](i3logs/app-geometry) |
| Twenty entities and dimensions | Twenty separately clicked points on a centreline stayed under-constrained with no redundant relation. All 19 pitch dimensions succeeded. A second sketch used 20 connected line segments with 21 endpoints alternately on two centrelines. All 19 independent pitch dimensions succeeded, leaving eight freedoms and zero redundant constraints. [Points](i3logs/new-app) · [Lines](i3logs/zigzag) |
| Duplicate | A user-named Part 2 duplicated as Part 2 copy. Distinct imported names and the copy suffix stayed distinct. Undo removed the copy. |
| Rename and new stock | A duplicate rename was refused without mutation. Renaming the first heading to Part 2 then adding a cylinder created two Part 2s, including after save/reopen and Undo/Redo. Exposing a second Peg by deleting Intersect was another collision. Finding 12. |
| STEP import and Undo | Shaft and Collar imported separately, Duplicate gave Shaft copy, and an attempted rename to Shaft was refused. Undo restored the two original bodies. Equal STEP product names reproduced the existing documented exception and are excluded from the findings. [Names and import](i3logs/names-all) |

### Written digits and failure status

The six families below went through the exact engine and the release window. The tolerance check compared the panel’s actual numeral with the rounded closed form. Trailing zeros in the UI are suppressed. [Engine values and bounds](i3logs/digits) · [Window values](i3logs/digit-window)

| Stock and closed form, mm³ | True volume | Window | Result |
|---|---:|---:|---|
| Rectangular stock, 39.1234·12.0023·2.4321 | 1,142.043103 | 1,142.043 | Correct |
| Cylinder, π·8.571²·37.891 | 8,744.780845 | 8,744.781 | Correct |
| Ø6.4 through a 20 mm thickness, 24,000 − 20π·3.2² | 23,356.601825 | 23,356.602 | Correct |
| Two crossing Ø4 holes, 24,000 − 60πr² + 16r³/3 | 23,288.684430 | 23,288.684 | Correct numeral. Actual engine error exceeds its advertised bound. |
| Two crossing Ø8 holes, same formula | 21,325.404386 | 21,325.404 | Correct numeral. Actual engine error exceeds its advertised bound. |
| Ø5 drill along a 40 mm, R2 fillet. Remove the rounded corner and only the disk that intersects the remaining stock. | 23,291.826655 | 23,291.827 | Correct |

For the fillet check, with r = 2, h = 2.5 and C = h² acos(r/h) − r√(h² − r²), the removed cross-section is (1 − π/4)r² + πh² − (π/4)(h² − r²) − C. For the crossed holes, the common volume 16r³/3 follows by integrating the square cross section 4(r² − z²) from −r to r.

- **Eleven additional crossed-drill dimensions.** The window wrote 1,490,475.803 instead of .804, 1,364,825.883 instead of .881, and 12,619.859 instead of .860. The second exceeds two complete units of the last displayed decimal. A fourth missed at hundredths, writing 21,325,404.38 instead of .39. The other seven met their displayed precision. [Per-body rounding calculation](i3logs/hand-volumes) [Closed forms](i3logs/digits-extra) · [Actual readouts](i3logs/digit-window)
- **Four flat plates.** All four were exact. Two were displayed to tens of mm³, four decimal places coarser than the usual thousandth, even though the computed volumes agreed with multiplication to better than 0.0000001 mm³. Finding 13. [Exact](i3logs/plates) · [Windows](i3logs/plate-window)

| Twelve-row rebuild probe | Settled rows and status |
|---|---|
| First solid feature failed | Broke the extrusion’s profile. “Extrude 1 (failed)” and ten Holes waiting for Extrude 1. The independent input sketch remained selectable. Status counted ten. |
| Middle failed | Moved Hole 5 outside the stock. Only Hole 5 failed. The status said it was left out and every other feature built. |
| Last failed | Moved Hole 10 outside. Only Hole 10 failed. Status named its missing intersection and said it was showing Hole 9. |
| Two at once | Moved Holes 5 and 10 outside. Both failed. Final status named both and said it was showing Hole 9. [Release snapshots](i3logs/failures) |
| First part holds another on its face | The separate Satellite Sketch and Satellite Boss correctly waited for the first part’s failed extrusion. Both queues emptied with twelve waiting rows and a status count of ten. Adding an intervening plane gave fourteen waiting rows and a count of eleven. Finding 11. [Direct support twice on the window](i3logs/last-windows) · [Ten drained worker runs](i3logs/settled-counts) |

## Architecture and scope of each repair

| Work | What the review established |
|---|---|
| delete2 | Ordinary row inputs, named-face ancestry, edge ends, sketch attachments, supported planes and explicit selections now have a shared dependency enumeration. The table enumerates the *type* of a radial end dependency but its implementation follows only the main stock input. The Boolean's tool can make that datum. The immediate deletion path also bypasses the planner's fuller receipt for a Loft and Sweep. The projection update after Intersect chooses a different survivor from the face attachment update. Findings 3, 4 and 9. |
| edges2 | A named set survives renumbering, genuine splits and joins, and inserted upstream edges. An unnamed preview is still treated as sufficient evidence of loss. Independently, a successful unnamed worker reply replaces all retained names. Those two decisions occur at different boundaries and require separate checks. Findings 6 and 14. |
| fixh2 | The feature picker correctly distinguishes a newly made Hole from an existing Hole, and the repeat count is correct on both two-point pattern replays. Plane cancellation, the Revolve axis chooser/worker refusal, and the sketch repair picker have their own exit paths. Picks continue to cross those boundaries. Findings 1, 2 and 10. The new source walk fixed crate coverage; the matching rules still have counterexamples inside individual statements. |
| replaceref2 | Cut and Intersect preserve the original consuming stock; a boss can use the correct named face of a pattern copy. I found no remaining part-containment error in these cases. The face picked for a sketch can still be consumed by another command before the repair completes. |
| tmpnames3 | TempPlace ownership survived fork, separate execution, replacement and symlink tests. The release runner and per-demo cleanup agree on exit status and stdout. The common completion helper can still end the caller early and a child can supply the line. It cannot establish that the demo reached its final verification. |
| Revolve Cut | The model represents the feature as a Cut and a Revolve, so the existing history, dependent Chamfer, Hole, Mirror, Circular Pattern, file format and STEP machinery worked. The transactional commit copies the prepared rows and next item ID but omits sketch allocator state. Finding 8. |
| snaprel2 | The arc and refused-drag repairs went through the real pointer path. A crossing is calculated centrally in the model; its final location can nevertheless be replaced by a grid point lying on a different pair of curves. Finding 7. |
| digits2 | The engine owns the error estimate, and the app formats it. Both the crossed-hole underestimate and flat-plate overestimate propagate through that interface into the visible numeral. Findings 5 and 13. I did not inspect or re-report the vendored implementation. |
| words5 | The history correctly distinguishes the failed row from rows waiting on it. The tree and status count different sets when the wait spans parts. The name check protects explicit renames and normal Duplicate, but heading generation and exposure of a Boolean operand can create collisions. Findings 11 and 12. |

**Thread and geometry boundaries.** I found no added kernel type in model, app or viewport, no new direct kernel build or file operation on the UI thread, and no instance of the window inferring a geometrical pick by parsing its description in these changes. Edges synchronously matches names against an already delivered display mesh, and sketch hover calls the model’s support/intersection search. Those calls do geometric lookup on the UI thread. The measured edge transitions and the 200-row Delete window remained responsive to the tested commands. They establish no upper bound for larger topology. [200-row release window](i3logs/active200) · [Edge transitions](i3logs/rapid)

**What the guards actually hold.** The common file walk reached newly added crates. A one-line Cargo members array is assumed by the membership assertion. Seam and clocks remove comments and join source text; temp places uses its own lexer with the same file walk. The local-name, local-number, decoded-string and exact twelve-site claims in the architecture paragraph are stronger than the observed checks. The same-file direct expressions compiled and passed. The stated exclusions for interprocedural analysis, assembled paths and hand-run demos remain relevant. The demo checker detects a literal nonstandard success print in the scanned scripts and verifies the last source line. It does not prove that the last source line ran. None of the synthetic guard violations was present in, or committed to, the reviewed product. [Guard inputs](probes3/guards.py) · [Reach and exemptions](i3logs/guards-extra) · [Multiline workspace](i3logs/guard-manifest)

## Coverage and cleanup

I exercised the requested geometry, worker, persistence, verdict and interaction cases through the interfaces identified above. Two proposed Delete cases have no representation in v0.34: a constraint naming another sketch’s curve directly, and a user reference plane attached directly to a second user reference plane. The external solid-edge and reference-plane-to-sketch controls ran. I did not run a full release demo sweep or the entire workspace suite. STEP exchange used the model interface. The gate's injected failure used a scratch copy of the real v0.16 demo.

On the clean tag all 50 selected model integration tests passed, as did 55 selected app tests. All 130 engine library tests and 104 model library tests passed, including the six Revolve Cut tests also run as a focused group. The 17 temporary integration entry files were copied byte for byte and removed from the worktree. [Model integrations](i3logs/shipped-model) · [App and focused Revolve Cut](i3logs/shipped-app) · [Full engine and model libraries](i3logs/shipped-libraries) · [Archived entries](probes3/installed/) · [Clean-worktree receipt](i3logs/clean) · [Window process audit](i3logs/process-clean)

## Eight tests to keep

1. A command-exit table with document bytes before and after Delete. Include Plane’s pending parallel-face pick, both Revolve axis choosers, a rejected worker reply, and Use Pick switching to Plane. Exercise Escape, Cancel, switching and Undo against an explicitly preselected control.
2. A Delete table driven by the **observed** removal, survival and world placement. Include the nested end-making cutter, an inner operand’s projected edge after Intersect, and the immediate Loft/Sweep receipt. Compare saved bytes after Undo.
3. A named two-edge Fillet on an input that goes through preview, exact, and mesh-only commit. Check “lost” on each body, the stored name of the untouched edge and its subsequent resized volume.
4. A Revolve Cut using a fresh Horizontal guide. Immediately add a point, line and dimension, then check Delete/Undo and reopen against the same saved IDs.
5. A precision table comparing the **rendered** numeral with closed forms for scaled, equal-radius crossing bores and thin rectangular stock. Include a failing last decimal and the plate that lost four places.
6. A pointer placed exactly at an off-grid crossing adjacent to another crossing or two overlapping collinear supports. Check coordinates and both saved relation targets.
7. A failed stock with a separate dependent body. Drain every worker in different completion orders, and compare the final number in the status with the visible waiting rows.
8. A demo-verdict test for an early helper and for a background child. Require evidence of executing the verification after the helper, and check the path of retained evidence on failure.

The detached worktree ended clean. Every release app started by this review was stopped, and the final process check found none still running.
