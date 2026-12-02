I said the last round was the last; a person has since used the result, and four of the things
they tripped over are yours. A second engineer used `v0.6.3` by hand for an hour. The good
news first: every fault of the first session is gone, your section drag and Measure labels
held up, and their verdict on the swap you reworked is "the picture side is good; the shape
never jumped; commands pressed during the preview did what was picked". Their verdict overall
is still "not without a guide yet", and the first reason is finding A below. Their frames are
in FRAMES (path at the end). For each item I have ruled what must be true afterwards; how is
yours. If a ruling is wrong against the code, tell me what you found.

## Rulings

**A. The properties panel never moves a field under the hand.** When the exact body arrives,
the lines that hold size, volume, area and centre get shorter and every field below them
jumps up by 20 to 40 points. The tester clicked where Position X had been, typed -30, and
Position Y changed and the box dropped (`m15-box-preview.png`, `m17-wrongfield.png`; it happens
on the Box, Extrude, Hole and Mirror panels alike).
- The block that holds those numbers has the same height in every state (building, preview,
  checking, exact, about, failed) for every kind of item: three lines of fixed height, say:
  sizes and volume, area and centre, and a third line for a state or a reason ("checking
  exact geometry", or why a body is only "about": the kernel engineer is filling that line
  with a reason on another branch, so reserve it and leave its text as it is today).
- Nothing else in the panel changes its position because a build finished, a number changed
  or a status appeared. Test it as positions in the ui tree before and after the swap, for
  each kind of item, in a demo script and where you can as a pure layout check.

**B. A measurement survives the swap.** In the last round I allowed "work it out again or
clear it"; you cleared it, and a person who measured during the preview saw their
measurement vanish two seconds later with "the measured body changed", having changed
nothing (`ms04-later.png`). Work it out again from the stored picks on the new body, silently,
and clear it with the existing message only when a pick can no longer be found.

**C. A click is not refused because the body is between two pictures.** In the first 0.1 to
0.3 s after an edit, a click on an edge that is lit orange answers "Wait for the body to
rebuild before picking a part" (`sel01-preview.png`). Either the pick is kept as the point
that was clicked and applied when the body's next picture arrives, or nothing lights up as
pickable while a pick would be refused. Prefer the first. Once in that moment Hole also
answered "Pick a flat face for the hole on a body that is not part of another"
(`br07-race-hole.png`); the tester could not repeat it in eleven tries: find the path that
can say it and make it say the right thing.

**D. Escape cancels a Move or Rotate drag**, as it now cancels the section arrow: the body
goes back to where the drag started and no undo step is made.

**Not yours**: why a body stays "about" and the edges of mesh-built bodies (kernel
engineer); Delete's and Mirror's messages, the object list's cut names, the Centre button
(patterns engineer).

## How to work

- `main` is at tag `v0.14`: on top of what you last merged it holds v0.6.2 (the kernel's
  review fixes), v0.6.3 (Sketch Fillet with dimensions, patterns of patterned features, the
  panel during a build) and v0.14 "Names" (a Fillet, Chamfer, Shell or Hole stores a name for
  its face or edge beside the point, resolved on the exact body: decision N-042; a
  fourteenth script, `demos/v0.14.sh`). First `git merge main` into your branch (or start a
  new branch from `main` in your worktree if that is cleaner; say which).
- Two other engineers are working on the session's other findings right now on their own
  branches, and an independent review of v0.14 is running. **Fix, do not rearrange.**
- One item at a time: the test first, seen to fail for the right reason, then the fix, then
  the whole suite. Root cause, not symptom. Nothing beyond the rulings. Never weaken or
  delete an existing test.
- Check on the real window and look at the frames: these findings were all seen by a person.
- Before you hand back: the release build, the whole suite, every script in `demos/`
  (fourteen), each run on the release build. A script reads a value only after waiting for it.
- Do not edit `CHANGELOG.md`, `README.md` or `docs/`. Commit on your branch. Environment
  rules as before (hidden windows only, remote quit, never kill, no network, no file panels,
  never commit on `main`, `CARGO_BUILD_JOBS=5`).

## Report back (your final message, also appended to your REPORT under "Second by-hand session")

Lead with: can the branch be merged, yes or no. Then a table: each item: fixed (with its
test), not reproduced, or not fixed and why. Every text a user or a demo script can see that
changed. Any API you added or changed. The test command with pass and fail counts and the
demo scripts' results. The frames I should look at. Do not paste source.

FRAMES = /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/wander5
