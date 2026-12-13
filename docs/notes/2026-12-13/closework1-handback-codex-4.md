# `closework1`, round 4: the engineer's hand-back (Codex), 2026-12-13, head `9d0111d8`

Its final message and its report, as they reached the architect at 03:49. The message it answers: `closework1-codex-followup-3.txt` (decision N-273). What followed: decision N-276, review AV's third read. The window's words for the five sequences, head and tag, are kept beside this file as `closework1-windows-round4.txt`.

---

## The final message

**Round 4 committed at `9d0111d8`**, clean worktree.

**1. Replay.** All 192 cells passed across twelve acts, eight input sequences and two routes. Vanished buttons, rows, labels, fields, focus targets, meshes, menus, dialogs and inapplicable keys are silently dropped. Continuations require their original target. Valid commands, saves, closes and replies proceed.

Both hidden-window fixtures showed “Solving sketch”, then “Kept as an open path. An outline must be closed to extrude”, followed by:

- Finish twice — sketch summary once.
- Finish–Save — summary, “Saved …”.
- Finish–Undo — summary, “Undo Line. Selected Sketch 1”.
- Row–row — summary, “Selected Sketch 2. Selected Sketch 1”.
- Hole–Undo — drilling prompt, then Undo.

Both saves matched the tag byte-for-byte. Restoring the skip broke 85 cells; removing the drop broke five.

**2.** Cloning the answer saved 23 instead of 24 curves. Removing the stale-reply guard finished the replacement draft.

**3.** Changed-document wording confirms the chain remains open.  
Both stray callers failed the source guard.  
The ceiling comment records shared underpricing.

**4.** The forecast is unchanged. The changelog lists brief unnecessary holds with one arc among 40 lines or a free 63-point polyline.

| Run | Passed | Real/user/sys seconds |
|---|---:|---|
| Sketch | 270 | 223.11/753.09/70.61 |
| Related | 50 | 169.61/289.09/30.33 |
| App | 1,135 | 1214.18/5400.19/268.71 |
| Demos | 2 | 201.96/147.35/15.96 |

Four ignored. Status tables, other demos and volumes excluded. All windows closed.

[Full report and evidence]( /private/tmp/claude-501/s/283008210176/scratchpad/codex/closework1/r4/report.md)

---

## The report

Sun Dec 13 02:59:05 PST 2026

# N-273, round 4 at base 27acd8c5

Read AV second read and ruling. Forecast frozen.

## Method

The same twelve act list as round 3 drives the held table, on 20 arcs (new bound) and 64 (old floor). A real first commit on the worker, then presses sent before harvesting it. The other run uses DRAW_HERE and makes each later press only after the preceding answer. Tool, tree row, Escape, Undo, Save, same, another, Undo then Save. The two picker acts start at the accepted pick tail or at Apply, as before. Their repeats go through the external row and Apply button. File bytes are read for Save and all cases also compare the saved snapshot JSON. The status comparison normalizes only the TempPlace path. Revision values are process-global atomic IDs across documents (crates/model/src/document.rs, next_revision). The oracle checks a new revision was made, and compares history steps, active editor and tool, selection, picker and saved document. Independent equal revision IDs would be a bug.

The original tag in ten private hidden windows gives the first and second answers separately, see tag-windows.txt. On tag Finish then Finish the second press says no such node to the driver, leaving the status alone. The driver waits for the first answer on tag, and sends both presses while the worker runs on head. Each run ends with remote quit and pgrep. The 63 and 90 files are AV's arcs63-row-pt and comp32-row-pt.

Exploratory builds had ambiguous glob imports and one missing Debug implementation in a test assertion, fixed in the tests. The first matrix run exposed global revision IDs, duplicate selections and overlapping joined-side receipts, an extra status between selection and a double-click opening the next sketch, and a different revision on a retained Sweep picker. Work on these is in the following runs.

## Receipt and replay

N-273 retains the path's own words before handing the prepared answer to the act. Only genuine later presses start a list. The act's continuation, the second half of picking a row, start of an interaction and worker notifications alone do not. A solitary command therefore still gives the tag's receipt, including how it deals with refusals. A queued Save is collected after the file reply. An intervening solve keeps the same list. A double click is one answer. Repeated sentences such as the selection after Undo are kept at their first occurrence. The final command keeps its current health and notices.

The first draft of the table exposed another difference on a row or heading followed by Undo (matrix3.txt). Refresh had already recorded the pre-row selection as the edit's final selection. The prepared path now lets its command make that selection before publishing the revision. When Apply Sweep reopens the picker it retains the same revision as on the immediate route. matrix4 and matrix5 passed the 20-arc table. matrix5 includes the earlier held-input test, joined receipts by exit (248) and source guard.

### What can still be pressed

* Command and Execute ignore sketch-only tools without an editor and row actions on a vanished item. PickedRow needs the same selection and a closed editor. Chain requires its prepared path. A second Finish has no button after the first.
* Event dispatches against current focus. Missing, hidden or disabled accessibility nodes and unhandled presses are silent. TextAction requires a shown input handling the action. Focus needs a valid area and a field still shown. Actions discard obsolete meshes and rows, and check commands again at dispatch.
* Field needs the same displayed owner, key and field. FieldChoice needs the choice. SketchKey needs an applicable key. Label needs a driving dimension or a live sketch label. DismissInspector and DismissMenu have nothing to dismiss once closed. Interaction uses begin_interaction and syncs only on change.
* SectionPlanes needs the section view. CopyDirections needs the selected copy. HolePoints needs the Hole properties. FileDialog requires the corresponding request. Save, Close, RemoteQuit and Replies have no vanishing control and keep their write, confirmation, quit and service rules.

The source guard includes the callers of finish_sketch, finish_sketch_for_feature, finish_sketch_for_hole, prepare_feature_sketch and write_document. The original five remain guarded even for test helpers. A changed revision during a pending Finish is a mechanism test. No gesture was found to cause it. The forecast diff is a comment only. A price that is too low understates both the route and the count. The changelog lists the two quick commits sent to the worker.
## Windows on 9d0111d8 and v0.34.3

Head had Solving sketch at both presses throughout. On the tag a second Finish found no such node. Saved paths shortened here. Each process exited 0 and pgrep returned 1.

| Part | Sequence | Tag first | Tag settled after second | Head settled |
|---|---|---|---|---|
| arcs63 | finish2 | Kept as an open path. An outline must be closed to extrude. Sketch 1: 64 paths, no closed outline | Kept as an open path. An outline must be closed to extrude. Sketch 1: 64 paths, no closed outline | Kept as an open path. An outline must be closed to extrude. Sketch 1: 64 paths, no closed outline |
| arcs63 | save | Kept as an open path. An outline must be closed to extrude. Sketch 1: 64 paths, no closed outline | Saved <file> | Kept as an open path. An outline must be closed to extrude. Sketch 1: 64 paths, no closed outline. Saved <file> |
| arcs63 | undo | Kept as an open path. An outline must be closed to extrude. Sketch 1: 64 paths, no closed outline | Undo Line. Selected Sketch 1 | Kept as an open path. An outline must be closed to extrude. Sketch 1: 64 paths, no closed outline. Undo Line. Selected Sketch 1 |
| arcs63 | rows | Kept as an open path. An outline must be closed to extrude. Sketch 1: 64 paths, no closed outline. Selected Sketch 2 | Selected Sketch 1 | Kept as an open path. An outline must be closed to extrude. Sketch 1: 64 paths, no closed outline. Selected Sketch 2. Selected Sketch 1 |
| arcs63 | holeundo | Select the sketch and the part to drill (Shift-click the part), then press Hole | Undo Line. Selected Sketch 1 | Kept as an open path. An outline must be closed to extrude. Select the sketch and the part to drill (Shift-click the part), then press Hole. Undo Line. Selected Sketch 1 |
| comp32 | finish2 | Kept as an open path. An outline must be closed to extrude. Sketch 1 has no closed outline to extrude | Kept as an open path. An outline must be closed to extrude. Sketch 1 has no closed outline to extrude | Kept as an open path. An outline must be closed to extrude. Sketch 1 has no closed outline to extrude |
| comp32 | save | Kept as an open path. An outline must be closed to extrude. Sketch 1 has no closed outline to extrude | Saved <file> | Kept as an open path. An outline must be closed to extrude. Sketch 1 has no closed outline to extrude. Saved <file> |
| comp32 | undo | Kept as an open path. An outline must be closed to extrude. Sketch 1 has no closed outline to extrude | Undo Line. Selected Sketch 1 | Kept as an open path. An outline must be closed to extrude. Sketch 1 has no closed outline to extrude. Undo Line. Selected Sketch 1 |
| comp32 | rows | Kept as an open path. An outline must be closed to extrude. Sketch 1 has no closed outline to extrude. Selected Sketch 2 | Selected Sketch 1 | Kept as an open path. An outline must be closed to extrude. Sketch 1 has no closed outline to extrude. Selected Sketch 2. Selected Sketch 1 |
| comp32 | holeundo | Select the sketch and the part to drill (Shift-click the part), then press Hole | Undo Line. Selected Sketch 1 | Kept as an open path. An outline must be closed to extrude. Select the sketch and the part to drill (Shift-click the part), then press Hole. Undo Line. Selected Sketch 1 |

Both Save files also match the corresponding tag file byte for byte.

## Fault injection on 010edac6

Each variant ran alone on a clean branch, restored in finally with a clean status check before the next. negative.py, negative-output.txt and without-*.txt contain the changes and outcomes. All failed on content (exit 101). The faults in the matrix were exercised on Boundary(20). The unmodified full runs also use Boundary(64).

| Restoration of fault | Failure |
|---|---|
| Skip sketch_status and before_replay on a ready path | 85 of 96. Finish then row says only Selected Sketch 2. |
| Dispatch a missing sketch button | 5 of 96. Finish again, and Finish after Row, Heading, PickedHole or Hole append Select a sketch to edit. |
| Clone path_answer | Saving another vertical Path gives 23 instead of 24 curves. With take the receipt is Saved <file>. Path added: 1 vertical and disk agrees with the snapshot. |
| Resume without path_ready | A draft swapped between delivery and replay is finished. The 22-path summary replaces Replacement line. |
| Old revision mismatch words | The sketch changed. Draw it again instead of The sketch changed. The chain is still open. The command was not carried out. |
| Extra picks.rs function | The caller list shows both picks.rs stray finish_sketch and picks.rs stray prepare_feature_sketch. |
| Publish the prepared edit before the act | 4 failures. Row or Heading followed by Undo or Undo then Save omits Selected Sketch 1. |
| Update the retained Sweep pick's revision | ApplySweep again misses The document changed. Start the feature again. |

## First release pass

On 010edac6 the two sketch modules passed 270/270 (147.99/572.02/64.74 real/user/sys seconds). The related run passed 49 and failed tests::sources::the_walk_reads_every_folder_of_tests (147.70/251.66/27.12). The test observation field was called selection, reserved to the selection layer by selection_fields.rs. The renamed selected_rows is still read from app.s.inputs().rows() and compared in full. All eight tests::sources then passed (9.77/7.12/1.21). No other difference from the rule-out head, see git diff 010edac6 9d0111d8. Logs of the first pass in 010edac6/.

## Final release pass at 9d0111d83d58f0c7d6272d15191c4eedce17a647

Four jobs and four test threads, release offline, serial runs, /usr/bin/time -p real/user/sys in seconds. Worker gates use the repository hang limit. The 192 held cells were run in sketch_tools, again with the related filters and in the crate. The existing 120 taken/refused exit cells stay in sketch_tools. The new matrix uses taken paths. The synthetic replacement and revision change are separate.

| Check | Passed | Real | User | Sys |
|---|---:|---:|---:|---:|
| sketch_tools:: and sketch_ui:: | 270 | 223.11 | 753.09 | 70.61 |
| deferred_input, dimension_edit, disk::, tests::sources, held_exits:: | 50 | 169.61 | 289.09 | 30.33 |
| Release build solid and solid-remote-client | 1 | 2.44 | 1.89 | 0.95 |
| Hidden window, head | 10 | 12.05 | 6.62 | 3.33 |
| Hidden window, tag | 10 | 10.32 | 4.59 | 1.75 |
| Gate demos v0.34 and v0.33 | 2 | 201.96 | 147.35 | 15.96 |
| App excluding requested status filters | 1135 | 1214.18 | 5400.19 | 268.71 |

No failures on final head. App totals comprise 1128 unit, 2 sketch parity and 5 STEP exchange passes. All five new tests passed on each inclusion. Four tests remained ignored by their declarations (two manual controller and replacement timings, hidden sketch latency, all demo parity). The 70 filtered out were the three requested status modules. No other demos, volume run, fresh pricing or platform work. No change to the forecast. The build retained the existing patterns.rs row_notes unused-method warning.

See releases-output.txt, demo-output.txt, whole-output.txt, head-final-windows.txt, tag-windows.txt and final-words.md. Each hidden comparison window closed through remote quit, exit 0, pgrep 1. The head and tag final Save files are identical for each fixture. git diff --check 27acd8c5 HEAD was clean and git status -sb showed closework1 with no edits.
Sun Dec 13 03:49:30 PST 2026
