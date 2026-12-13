# `smalls2`, round 3: the architect's message to the engineer (decision N-272), 2026-12-13

On top of `005e67e9`, same branch, same worktree (/Users/edwardtan/git/solid-new/.worktrees/tester).
Round 2 is what was asked, and you did the right thing with the two red demos: you found
where they turned red, said that your reading of why was not shown, and brought it instead
of editing two scripts. The fault is in my ruling: N-256 and N-261 let the bar take a second
and a third line and said "for a status of one line, nothing moves", and never asked what
moves for two.

## The ruling: the view does not move when a sentence arrives

A designer aims at an edge, a sentence of two lines arrives, the canvas is laid out two
lines shorter, the view is fitted again to the shorter rectangle, and the click lands on
something else. That is a wrong pick made by a status, and a demo script is only the first
to meet it. So:

- **The canvas keeps the rectangle it has under a bar of one line, whatever the bar says.**
  Its camera, its fit and every pick are computed from that rectangle and from nothing the
  status can change.
- **The second and third lines of a status are painted over the bottom of the canvas**, on
  the bar's own opaque ground, the bar growing upward over the view. They are paint only:
  they take no click and no pointer move, and what is under them in the view answers the
  pointer exactly as if they were not there. (A dead strip would be worse than the fault:
  the first hover's tip can wrap under the pointer, the pointer would then be on the bar,
  the tip would go, the bar would shrink, and the tip would come back.)
- The first line of the bar is where the tag has it; the panel is not concerned.

## In this order

1. **Show the cause before repairing it**, on `005e67e9`, in a few lines of your hand-back:
   the canvas's rectangle with a status of one line and with one of three (from the
   layout, by the remote's `ui find` or in a test), and for v0.20's failing step the window
   point the script clicks and what is under it on `main` and on your head. If the cause is
   not the canvas's height, stop and bring me what it is: the ruling above is for that
   cause.
2. **The repair**, by whatever the platform gives for painting one widget over another (the
   platform is not edited). If the 3D view is drawn in a pass that nothing can be painted
   over, do not work around it in the viewport on your own: bring me what the platform does
   and what the alternatives cost.
3. **Cells**, each failing with the bar back in the layout's flow:
   - with statuses of one, two and three lines, the canvas's rectangle is the same, and the
     same two window points pick the same two things: one in the middle of the view and one
     inside the strip the lines cover;
   - a pointer move on the covered strip hovers what is under it, and the tip it brings
     does not change what the next move at the same point hovers (no flicker: the same
     target twice, the same status twice);
   - a click on the covered strip picks what is under it, and its receipt says so.
4. **On the real window, hidden** (the GPU backend, not the headless one): a frame grabbed
   with a status of three lines over a part that reaches the bottom of the view: the lines
   are painted over the view, on their ground, legible, and the first line is where the
   tag's bar is. Keep the frame and say where.
5. **The demos:** `v0.20` and `v0.24` pass with their scripts as they are on `main` (if
   round 2 changed either, say what and why). Then all 34 on the final head by
   `tools/gate/demos.sh`: a change to the bar is a change under every one of them.
6. **The changelog piece:** "Known, not repaired: ... the view moves when the bar wraps"
   comes out, and what a long status now does goes in: its second and third lines cover the
   bottom edge of the view until the next status, and the view under them still answers.

## Runs, on the final head (four threads: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`)

The app's crate without the three status modules (you did not run it on round 2's final
head; this run covers both); `bar_fit`, `rename_exits`, `field_numbers` and the new cells;
the notices table; the 34 demos. The engine and the model only if you touch them. Not the
status tables, not the volumes again.

## Hand back

At most 250 words: item 1's two rectangles and the click; how the lines are painted over
the view, in a line; the cells and what fails with the bar back in the flow; the frame's
path; the demos' last line, and v0.20 and v0.24 by name; the runs with counts and
real/user/sys seconds; what you did not run; the head. The rules are as they were: no
`patch` typed (use `git apply` or `/usr/bin/patch`), the app only hidden with private
folders and a file path and stopped with `quit`, never `solid --help`, never `kill`,
nothing left running. If your hand-back call is used up, send the report to "main" as a
message.
