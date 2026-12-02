A third engineer has used the product by hand, this time `v0.14.3`, the build meant to be
shown. Everything the second session found in your area is gone, and their list of what
worked is long: the tour word for word, refusals that are clear, field input, 53 undos and 53
redos back to the same part. Their verdict is still "not without a guide", and the first
reason is a decision of mine that I am now reversing, in code you know. Their frames are in
FRAMES (path at the end). Branch name for this round: `byhand3p`.

## Rulings

**A. Delete removes the feature that is selected, not the part (this replaces half of
decision N-020).** A SolidWorks user selects "Chamfer 1" in the tree, presses Delete, and
expects the chamfer to go. Today the whole part goes, seven items, with "Deleted 1 object"
(`d01-deleted-chamfer.png`); and on a row in the middle of the tree Delete is refused. From
now on:
- **Delete on a Fillet, Chamfer, Shell or Hole, or on a pattern or mirror that repeats a
  feature**, at the top or in the middle of a part's tree: that feature goes and the part
  stays, as Remove Feature does it, with the same refusals (a hole a pattern repeats). One
  undo step. The status says what went and what stayed ("Removed Chamfer 1. Fillet 1 is the
  part's last feature now").
- **Delete on a Cut or a Union**: the cut or the addition goes: the first input (the body)
  stays in its place, and the tools go with their sketches ("Removed Cut 1 with its tool
  Extrude 3. Box 1 stays"). **On an Intersect, or on a pattern or mirror of a whole body**:
  it goes and its inputs stay, as separate bodies.
- **Delete on a body nothing is built on** (a primitive, an Extrude, a Revolve, a Sweep, a
  Loft at the root): it goes, with its sketches, as today. On a body or a sketch that
  something is built on: refused, with the message you wrote last round.
- **The whole part in one step: Shift+Delete** (the key, and the Delete button with Shift
  held), from any row of the part. The status after an ordinary Delete on a feature mentions
  it once per session, not every time.
- Several rows selected: each is treated by its own rule, all or nothing, one undo step.
- Undo restores exactly what was there, selection included.
- Demo scripts and tests that delete a whole part through its top feature change to
  Shift+Delete: the expectation only, each listed.

**B. A cut's depth is a depth.** The tool of an Extrude Cut shows its size as `Depth`, a
positive number, and keeps cutting into the body whatever is typed: typing 3 where it read
10 makes a 3 mm pocket, not a block in the air above the part (`p35-groove.png`,
`p36-groove3.png`). An Extrude that is not a cut's tool keeps `Height` and its sign. Files
keep their meaning.

**C. A combination that changes nothing, or falls apart, says so.** After any edit: a Cut
that removes no material, a Union whose tool adds none, and a Union whose bodies do not
touch (the tester's boss left floating 5 mm above a plate made thinner, `p22-front-thin.png`,
whose Union read "Union of 2 bodies" with the volumes summed) each show a notice in the
item's properties and in the status, in the same family of words as your pattern notices.
If telling "do not touch" needs something from the engine (how many separate pieces a body
has), add it there, small and additive, for both engines, and list it.

**D. A new pattern starts where the body is.** A Linear Pattern of a hole made with default
values answered "The hole axis no longer meets the body" until a negative spacing was typed
(`p07-pattern.png`). The first values put the copies on the body: choose the direction and
spacing from where the seed is and how far the face extends.

**E. Escape in the Line tool keeps what was drawn.** Two testers in a row lost a line this
way ("Outline cancelled", `c03-escapes.png`). With one segment or more drawn, Escape keeps
the chain as an open path, exactly as the Path tool would have made it, and the status says
so ("Kept as an open path. An outline must be closed to extrude"). With nothing drawn it
leaves the tool as today.

**F. Small**
- A face or edge that a command has used is no longer lit as picked afterwards
  (`t08-cut-settled.png`, `t11-box.png`).
- A Shell that is suppressed does not read "(failed)".
- "a body that is not part of another" becomes plain words in every message that has it
  ("a part of its own", or name the item it is part of and what to select instead).
- "Circle radius must be positive" for a circle that is too small becomes what a person can
  act on ("The circle is too small to draw").
- Every undo step has a name: find the steps that read only "Undo" or "Redo" and name them.

**Not yours**: the Shell that will not build after the plate is lengthened, where a Hole
sits when its plate grows, repairing a failed feature in the middle of a tree, and what a
feature says when the one below it failed (kernel engineer).

## How to work

- `main` is at tag `v0.14.3` (on top of what you last merged: the kernel engineer's share of
  the third review, a fillet on a joined boss ending exact, limits of 32, a reason for every
  "about", the **Use Pick** repair, and the exact build's speed back with retries on a
  timeout). Start a new branch from it in your worktree: `git checkout -b <name> main`, with
  the name given below.
- One other engineer is working on this session's other findings right now on another
  branch. **Fix, do not rearrange.**
- One item at a time: the test first, seen to fail for the right reason, then the change,
  then the whole suite. Root cause, not symptom; for each fix name and test its neighbouring
  cases. Nothing beyond the rulings. Never weaken or delete an existing test; where a ruling
  changes behaviour that a test or a demo script pins, change the expectation only and list
  each.
- Check on the real window and look at the frames: every one of these was seen by a person.
- Before you hand back: the release build, the whole suite, every script in `demos/`
  (fourteen) on the release build.
- Do not edit `CHANGELOG.md`, `README.md` or `docs/`. Commit on your branch. Environment
  rules as before (hidden windows only, remote quit, never kill, no network, no file panels,
  never commit on `main`, `CARGO_BUILD_JOBS=5`).

## Report back (your final message, also appended to your REPORT under "Third by-hand session")

Lead with: can the branch be merged, yes or no. Then a table: each item: fixed (with its
test and the neighbours you tested), not reproduced, or not fixed and why. Every text a user
or a demo script can see that changed, and every demo or test expectation you changed. Any
API or file format change. The test command with pass and fail counts and the demo scripts'
results. The frames I should look at. Do not paste source.

FRAMES = /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/wander6
