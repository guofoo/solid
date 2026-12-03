Can this be merged: Yes

`uithread` contains merge `964acc9e` and repairs `f3b2cb6e`, `d8b70959`.

One FIFO gates keyboard, text, accessibility and close events, canvas, tree and panel actions, commands and worker replies. The remote client uses those paths, including Quit. Orbit, pan, zoom and hover stay live. Held sketch clicks retain their projection. Clipboard, IME, selection-handle and OS drop callbacks require live platform dispatch and receive an immediate refusal. A failed or stopped solver leaves the prior revision and replays held input. Stale inputs receive a reason. Save snapshots the revision at its turn. Close and Quit honor write confirmation.

| Circles | UI QR pivot coordinates before → after | UI outlines tessellated before → after |
|---:|---:|---:|
| 500 | 167,041,750 → 0 | 500 → 0 |
| 1,000 | 1,334,833,500 → 0 | 1,000 → 0 |
| 2,000 | 10,672,667,000 → 0 | 2,000 → 0 |

The baseline counts come from the dense QR loop. Exact independent radii bypass it. Inspection and drawing use sketch workers. Outline status and first buffer upload still scale with sketch size. Large active editing can still pause.

Escape clears highlights after the answer. Hole Sketch points reports selection or revision cancellation and uses v0.32’s resolved placement. The viewport keeps drawing and framing the previous mesh while packing. Worker dimensions arm the UI frame trace.

Probes cover both fields, Undo/Redo, drawing keys, Finish/Save/Quit, blocked and gone workers, and pick, Save and Undo parity. All three hidden-window selections passed.

All 32 demos passed as written. Release tests passed 1,741 with six existing ignores. Model comparison passed 531 with two existing ignores. All 33 volumes matched. Earlier radius-field and spherical-Hole failures passed on rerun. All test windows exited.

[Report copy](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/uithread/report-reviewG.md)
