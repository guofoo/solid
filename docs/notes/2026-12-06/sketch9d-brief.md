# `sketch9d`: the cue made again when the view moves, and the window's "has left" held by a test (sent 19:04)

To the engineer of `sketch9c` (`aecaea091ffab9bcf`, `.worktrees/tester`). `sketch9` is
merged (`d3063f02`) after reviewer AF's sixth read, Clean (`review-af-sketch9-6.md`).
Decision N-153. A new branch `sketch9d` from `main` as it stands, in the same worktree.

1. **C1.** Line, click (0,0) and (20,0); resize the window to 1100 x 760 without moving
   the pointer: the status still says "2 corners. A click here places nothing: move the
   pointer to the next corner", and a press and release at the same pixel makes
   (20,0)-(59,-10) (`review-af-6-parts/resize-then-press.solid`). On `main` before the
   merge the status there was "Segment 0 mm, 2 corners", also false. *The rule:* whatever
   changes what is under the pointer makes the cue again, by the same one query of the
   view: a move of the pointer, and a change of the view (the window resized, Fit, a
   zoom, a pan, a turn, by mouse or by key). The engineer lists every way the view can
   change while a tool is drawing, from the code, and the test is made from that list.
   Fit's own words ("Fit to view") may stand for that one status; the click after it
   does what the next cue would say.
2. **T1.** The table runs with no window, so the view's snap is replaced by the last
   report and the window's own measure of "has left" (8 px through the view) is held by
   no test: the reviewer made it "leaves only under Alt" (`sketch_ui.rs:447`) and all 11
   stay tests passed. A test on the real path (the view's query with a pointer and a
   view of its own, or the hidden window if it cannot be had without one) that fails
   when the measure is broken grossly and when it is 16 px for 8; shown failing both
   ways.
3. The tail guard at `sketch_ui.rs:485` fails nothing when taken out (the tie is already
   filtered where the cue is placed): take it out, or say what it guards.

Not here: the close's cost (N-153, 1) goes to the solver's engineer.

Runs: the app's whole crate, the viewport's crate, every demo, on the final head. Hand
back at most 200 words, "Can this be merged: Yes" or "No" first; reviewer AF reads the
delta.
