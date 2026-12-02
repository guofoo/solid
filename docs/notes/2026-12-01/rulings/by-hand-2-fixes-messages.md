`v011` is merged and tagged as v0.6.3, and a second engineer has used it by hand for an hour.
What you built is why their table of the first session's findings reads "gone" eleven times:
the 90 by 60 plate took radii of 8, 20, 5, 29 and 10 with its sides held, in both orders; the
Mirror repeated only the cuts; Remove Feature on the seed was refused by name; their whole
part exported. Thank you. Their verdict overall is still "not without a guide yet", mostly for
reasons that are not yours, but a handful of small things are. Their frames are in FRAMES
(path at the end). For each I have ruled what must be true afterwards; how is yours.

## Rulings

**A. A refused Delete says what holds the item and what to do.** Delete on a sketch under an
Extrude, on a box under a Fillet, or on a Hole answers "the base of a combination cannot be
deleted on its own". None of those is a combination to the person looking at the tree, and
no way out is offered. Name the item that uses it, in the words of the tree, and the way
out: "Sketch 1 is used by Extrude 1. Delete Extrude 1 to remove both", and for a feature
that can be removed, "Remove Feature takes Fillet 1 off and keeps Box 1".

**B. A status names the part by the item at the top of its tree.** "Mirror 1: Circular
Pattern 1 repeated once on Hole 2" names the body by a feature inside it. Use the name a
person sees for that body.

**C. A cancelled command says its own name.** Escape right after pressing Hole answers
"Feature cancelled because its document or selection changed". It was Escape: "Hole
cancelled". Keep the longer text for when the document really changed under the command.

**D. A copy that changes nothing says so.** A Mirror or a pattern in feature mode whose
copies remove or add no material ("repeated once" for a mirrored cut that lands in air)
says that, as the circular pattern's coincidence notice does.

**E. The object list shows whole names.** In a tree ten levels deep the names are cut
("Extrude :", "Sketcl", "Ske": `a14-mirror.png`, `a20-race2.png`). Choose what keeps them
readable at the panel's width (less indent per level, a sideways scroll, or both), keep the
click and double-click behaviour and the accessible names the demo scripts use, and show me
a frame of a ten-level tree.

**F. Small**: `Centre` in the Hole panel looks like a button (it reads as a label today); a
message that begins in lower case ("circle radius must be positive") begins with a capital,
here and wherever the same family of messages is made; the double space in "Move  20, 0, 0
mm" goes. Grep the demo scripts before changing any text and list each expectation you
change.

**Not yours**: the panel jumping when the exact body arrives, a measurement cleared at the
swap, a click refused between two pictures, Escape during a Move drag (view engineer); why a
body stays "about", the edges of triangle-built bodies (kernel engineer). A second copy of
Solid opening the same file without a warning stays a known problem for now.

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
