Can this be merged: Yes

Committed `cf68686f` on `uithread2` after merging `main`.

One event-loop turn replayed all 151 held items in order, including Save. Replay pauses for a new solve, a file operation, or a document-changing worker. Makepad settles focus before the next input. Independent display and recovery replies can pass the queue.

A new feature row immediately reads “checking exact geometry: the exact body is still being built”. When a build runs out of time, **Rebuild** appears beside the build state in the selected feature’s properties. It uses the same queued command as the tree menu.

A replayed click on another row leaves its selection message, such as “Selected Box 1”. Clicking the already-selected sketch keeps the dimension result. Tests also covered a second solve, Sketch on Face before Save, Hole/Cut/Mirror, and a held Rebuild across a selection change.

The command-first work shares four files with this change. They are `app/src/actions.rs`, `commands.rs`, `layout.rs`, and `state.rs`.

All release targets built. The test suite reported 1,782 passed, 0 failed, and 8 ignored. All 32 demos passed unchanged, all 38 volumes matched, and all test windows exited.
