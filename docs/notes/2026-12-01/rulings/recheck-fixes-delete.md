The tester who found that Delete removed the whole part has rechecked `v0.14.4`. Their table
for your round reads "gone" for Delete, the cut's depth, the notices and the Line tool, and
every case of the new Delete undid cleanly. Their verdict is "close, but still not without a
guide", and the first reason is now the other side of the same coin, so it is yours again.
Their frames are in FRAMES (path at the end). Branch name: `recheckp`.

## Rulings

**A. Delete acts on what was clicked.** With Select, a person clicks the top face of the
plate (not the boss) and presses Delete: "Removed Union 1 with its tool Extrude 3", and the
boss is gone. A click on a part in the view selects the part's top row, and since v0.14.4
Delete removes that row's feature; the person never looked at the tree.
- **When the selection came from a click in the view and a face or an edge is picked,
  Delete acts on the feature that made that face or edge**, which its name tells (the wall
  of Hole 2, the blend of Fillet 1, the side of the boss that Union 1 added), under the same
  rules as Delete on that feature's row. If the face belongs to the body everything is built
  on, Delete is refused with the words that row's Delete gives today (what uses it, and
  Shift+Delete for the whole part).
- **When what was clicked cannot be told apart** (a body the triangle engine built, a face
  or edge with no name, several picks with different owners), Delete is refused and says to
  select the feature in the tree, or Shift+Delete for the whole part.
- A part with nothing built on it (a box, a cylinder, a plain Extrude) is deleted by click
  and Delete as it always was.
- Delete on a row selected in the tree is unchanged.
- The status always names what was removed, as it does now.

**B. Three small things from the same recheck**
- Delete on Linear Pattern 1, which Mirror 1 repeats, answers "Linear Pattern 1 is repeated
  by Mirror 1. Remove the pattern first". It must name what to remove ("Remove Mirror 1
  first"); check every message of that family for the same slip.
- After Shift+Delete from a nested row, Undo reads "Undo deletion of Hole 3". It names the
  part that was deleted (its top row), or "the part of N items".
- Deleting Union 1 leaves one very long status line (a failed Hole and eight features
  waiting for it). The status names the first failure and counts the rest ("Hole 1 failed;
  8 features wait for it"); the rows and the selected item's reason carry the detail.

**Not yours**: Hole 3 reported as "split" after a Fillet below it is deleted, the status
after Use Pick, the placeholder text in a failed Hole's fields and the blank moment when a
failed feature is selected (kernel engineer). If you need to ask which item made a picked
face and the model or engine does not already answer that, tell me what is missing instead
of adding a second way: the names code is the other engineer's.

## How to work

- `main` is at tag `v0.14.4` (both of this afternoon's by-hand branches merged). Start a new
  branch from it in your worktree with the name given above.
- One other engineer is working on the recheck's other findings on another branch. **Fix, do
  not rearrange.**
- The test first, seen to fail for the right reason, then the change, then the whole suite.
  Root cause; name and test each fix's neighbouring cases. Nothing beyond the rulings. Never
  weaken or delete an existing test; where a ruling changes behaviour a test or a demo script
  pins, change the expectation only and list each.
- Check on the real window and look at the frames.
- Before you hand back: the release build, the whole suite, every script in `demos/`
  (fourteen) on the release build.
- Do not edit `CHANGELOG.md`, `README.md` or `docs/`. Commit on your branch. Environment
  rules as before (hidden windows only, remote quit, never kill, no network, no file panels,
  never commit on `main`, `CARGO_BUILD_JOBS=5`).

## Report back (your final message, also appended to your REPORT under "Recheck of v0.14.4")

Lead with: can the branch be merged, yes or no. Then a table: each item: fixed (with its
test and the neighbours you tested), not reproduced, or not fixed and why. Every text a user
or a demo script can see that changed, and every expectation you changed. Any API or file
format change. The test command with pass and fail counts and the demo scripts' results. Do
not paste source.

FRAMES = /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/wander7
