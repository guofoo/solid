Can this be merged: Yes

The failed-build history reply for the 15 mm Chamfer revision triggered a refresh that copied 15 from the document over the focused Size field’s 1. Return then captured 15, so 1 never committed and Save wrote 15.

Panel refreshes and replies write field text through `publish_panel_text` (13 call sites, including new-form resets). If the focused field still edits the same property and its text differs from the last value published, refresh leaves its text, selection and caret alone. Escape restores the latest committed value. Tab and clicks commit to the original owner. A planar Hole offset and the following Save wait in order for refined coordinates.

`take_built` rejects history unless both document and root-build revisions match. Root and nested meshes have separate generation checks. Display replies never write sizes. Requested feature and dimension edits check their revision before changing the document.

On `260b64f1`, 50 consecutive hidden-window runs rebuilt Chamfer 1 and read 1 mm from each saved file. Tests covered both reply orders, sketch solves, Hole offsets and angles, pattern counts, rename, placement, Undo, recovery and switching files.

Shared edits touched `refresh.rs` (`show_field`, `refresh_selection_panels`, `refresh_face_placement`), `replacement.rs` (`hole_coordinate_pending`) and `finish/face_sketch.rs` (`take_face_sketch`). Every release target built. The workspace suite passed 1,995 tests with eight existing tests ignored. All 38 volumes matched. Across 42 demo runs, 39 printed a pass and the other three printed all 16 expected scenario results. All test windows exited. This repair changed only the app and changelog.
