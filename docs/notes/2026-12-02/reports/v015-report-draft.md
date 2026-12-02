Can this be merged: Yes

`v015` includes the integration with v0.19 at `4657ec4`. Select a named flat face, choose **Sketch on Face**, draw the circle and press **Extrude**. The tree contains one Union. **Extrude Cut** makes a pocket in the same body. **Separate body** in the finished sketch’s properties keeps the extrusion independent.

| Ruling | Result and evidence |
|---|---|
| 1. Face ownership | The release demo changes the 60 × 40 plate from 10 to 4 to 20 mm. At 4 and 20 mm the 8 mm boss gives 11208.495 and 49608.495 mm³. The 3 mm pocket gives 8996.814 and 47396.814 mm³. These are 2400 times the thickness, plus 512π or minus 192π. The model test repeats the edits after reopening. |
| 2. Position on the face | The grid origin and axes belong to the generating item. Rigid transforms carry them, and resizing projects the origin along the face normal. Engine tests grow all six faces. Model tests widen one end of an outline, turn the plate under its boss and reverse a signed extrusion. The demo turns the parent by 90° and widens a side under a boss. |
| 3. Split face | The engine test cuts a gap through the support. Both named pieces still define one sketch plane, including over the gap. The same pick for a feature requiring one piece remains ambiguous. Removing the entire cap makes the plane query fail. |
| 4. Failure and repair | The demo cuts away the original top face, checks the named sketch failure and the waiting Extrude, then selects the sketch, picks the replacement face and presses **Use Pick**. The status names the old and new faces and the boss rebuilds. Another test removes a separate support, saves, reopens and undoes. |
| 5. Default body | The demo creates both boss and pocket without Shift-click. App tests cover **Separate body**, base-plane sketches and explicit body selection. |
| 6. Insertion under later features | The command wraps the picked stock in its current tree slot. Model tests insert under an existing feature, consume a downstream cap, undo, and delete a border fillet while its top survives. |
| 7. Cycles | The window demo tries to attach a sketch to its own result after reopening. The part and its clean flag stay unchanged. Model tests reject an indirect loop introduced by insertion and a cyclic file. |
| 8. Preview and edit history | The preview reuses a verified plane for an unchanged support and can place simple changed caps immediately. For a changed composite it can retain the previous picture until exact evaluation. Tests cover a turned cap, a reversed extrusion, an indistinguishable redrawn outline, cancellation after a new pick, and flushing the read-only placement fields without editing the document. |
| 9. Files | Only documents with attached sketches write version 16. Edge-directed patterns alone still write version 15. Tests reopen a document containing both and compare both results. The window demo edits an older fixed-plane file, explicitly attaches it, saves and reopens the plate examples. |
| 10. Engine interface | The engine owns face-name matching and the generating-item grid. The document passes a tagged support recipe and the stored grid. The worker returns the evaluated sketch frame for drawing and modeling. No kernel identifiers or evaluated placements are written back by a build. |
| 11. Future references | Edge projection will need a named source edge, its evaluated curve and trim range projected into this grid. A dimension to a body edge will need that edge reference, a point or parameter for measuring it, and a one-way constraint in the sketch solver. Both can use the support dependency and cycle check. |
| 12. Demo | All requested edits, repair, legacy-file placement, save and reopen are exercised in `demos/v0.15.sh`. |

**Checks.** The offline release build of `solid` and `solid-remote-client` passed with four build jobs. `CARGO_BUILD_JOBS=4 cargo test --release --offline --no-fail-fast` passed 1,016 top-level tests, with zero failures and one existing ignored manual timing test. Seven of those tests also ran a successful child-process check, giving 1,023 passes if those runs are counted separately. A separate hidden-window check operated the **Separate body** checkbox, changed the plate thickness and reopened the independent boss at the same centre. An early development run exposed a placement-field flush that dirtied the document after a refused repair. The fix has a regression test and the window demo checks the clean flag.

**Exact build times in milliseconds**

| Sample | v0.14.5, owner’s idle run | v0.14.5, same session | v0.19, same session | v015, same session | Exact volume, mm³ |
|---|---:|---:|---:|---:|---:|
| Flange | 926 | 1005 | 1009 | 1010 | 77851.393 |
| Bracket | 954 | 1032 | 997 | 1022 | 116586.568 |
| Plate | 201 | 206 | 206 | 205 | 39001.150 |

The same-session figures are medians of six fresh-process STL exports per sample and build, with execution order rotated. They measure the engine trace. Volumes and triangle counts matched in all 54 runs. These sample files have no attached sketches, so their builds skip support-plane resolution. The session was busier than the supplied idle run. The v015 and v0.14.5 timing ranges overlap on all three.

**Scope and integration.** Triangle-only and unnamed flat faces still start a fixed-plane sketch and the status says so. A changed composite support can keep its previous picture until the exact build finishes. In mesh-only mode a composite attachment can report that it cannot verify the face. Nested cross-tree sketch references are limited to 32. Projection and external dimensions remain future work. The shared files to watch for v0.16/v0.17 are the document’s recipe traversal, input splicing, sketch serialization, app command selection, sketch display and failure handling. v0.18’s exact backend and the viewport needed no v0.15 edits. The changelog, README tour and architecture paragraph are updated. On tagging, mark v0.15 complete on the roadmap and qualify N-021 for fixed sketches, N-042 for coplanar pieces, and N-044 for the sketch grid. AGENTS.md needs no change.

Relative to v0.19, the only older demo changed for this version is `demos/v0.4.sh`. Its Finish Sketch expectation changed from “Extrude makes a separate body. Shift-click a body first to add or cut” to “Extrude adds to the support body. Choose Separate body for a new part”. The matching status test changed with it. The two newer-file refusal tests now use version 17.

**Three things to try by hand**

1. Put an off-centre boss on a side face, widen the plate from one end, then rotate the plate. Check the boss’s tangential position and save/reopen.
2. Cut a groove that splits the support, then widen the cut until the face disappears. Repair with **Use Pick** and undo the repair.
3. Insert a pocket under an existing boss, then try to attach the pocket’s sketch to a face of its own result. Check the tree, the refusal and the document’s clean flag.

