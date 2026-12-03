Can this be merged: Yes

`uithread` at `5cf2c5e`. All 31 demos passed unchanged. Release suite passed 1,678 tests (6 ignored). All 33 recorded volumes matched.

`fixtures.py` generated an 8×8 tapered Shell pattern, 500 dimensioned circles, and a STEP box with long entity labels. T means triangles, E edge segments, B bytes.

| Window callback | Before CPU ms / visits | After CPU ms / visits |
| --- | --- | --- |
| Pointer move | 15.00 / 540,288T+60,288E | 0.15 / 143T+28E |
| Face click | 14.60 / 540,288T+60,288E | 0.08 / 143T+28E |
| Shaded edge click | 27.87 / 1,080,576T+60,288E | 0.26 / 1,100T+75E |
| Hidden Wireframe edge | 14.99 / 540,288T+60,288E | 0.09 / 235T+191E |
| Select Other | 14.62 / 540,288T+60,288E | 0.17 / 143T+28E |
| Section on | 17.45 / 540,288T | 0.08 / 0T |
| Section turn | 44.68 / 1,080,576T | 0.06 / 0T |
| Section drag | 0.05 / 0T | 0.10 / 0T |
| STEP Save | 25.68 / 11,862,305B | 0.08 / 0B |
| Add Box | 0.20 / 1 root | 0.31 / 1 root |
| Dimension | 1,380.90 / 500 curves solved | 2.29 publish / 0 solved |
| Sketch on Face reply | 0.22 / 0E scanned | 0.31 / 0E scanned |
| First part display | 3.98 / 540,288T+60,288E packed | 0.19 / 0 packed |

The viewport worker packs and indexes meshes, builds caps and highlights, and resolves Hole support. Picks use the drawn mesh. Caps match scene and plane. The file worker serializes the captured revision. The old sketch stays visible until the dimension worker returns.

Count tests cover picking, packing, caps, highlights, solving, drawing and Hole lookup. Save tests assert worker identity and revision. Neighbors tested include occlusion, clipping, framing after Open, undo/redo, open elsewhere, recovery and held Quit. Large-sketch opening, first selection and editor entry still took 25–640 ms for drawing and constraint inspection.

Shared edits touch `app/src/commands.rs`, `app/src/finish.rs` and `app/src/finish/{face_sketch,hole_points}.rs`. [Logs and Metal frames](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/uithread).
