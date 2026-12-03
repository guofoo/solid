Can this be merged: Yes

`habits2` at `2005ac3c` includes `main` through `198fd940`. Two-direction Linear Patterns save as version **34**. The compatibility test rebuilt the same parts from versions 30–33. Version 30 retains sketch-point holes, 31 editable Sketch Rows, 32 the saved drilling direction and Up to Next, and 33 automatic drilling from the plane’s side.

With nothing selected, Revolve says “Pick an unused closed sketch in the tree to revolve it.” With a sketch selected, Revolve uses its sole centreline or opens the axis list and waits when there are zero or several. I verified the prompt, menu, and resulting turn on the hidden window.

All 45 demo runs passed across 33 scripts, including five consecutive runs of [demos/v0.33.sh](/Users/edwardtan/git/solid-new/.worktrees/audit/demos/v0.33.sh). Every release target compiled. The full suite passed 1,809 tests and the solver comparison passed 546. The existing opt-in tests were skipped (8 and 4 respectively). All 38 volumes matched. The cover Mirror test now uses its own fixture copy after an earlier run exposed a conflict with the parallel Hole test. All hidden windows exited.
