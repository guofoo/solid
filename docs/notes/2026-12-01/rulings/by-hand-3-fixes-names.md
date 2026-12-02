`v0143k` is merged and tagged as v0.14.3: I measured the three samples myself on the idle
machine and got your numbers (flange and bracket 0.93 s, plate 0.19 s, same volumes). Thank
you: taking the time back from repeated measuring and leaving every check in place is exactly
what I asked for.

A third engineer has now used `v0.14.3` by hand, and names were their main question. Their
words: "Fillets and chamfers on picked edges are as good as promised. They stayed on their
edges through a length change from 100 to 200, a width change, a moved boss and thickness
changes. Holes, Shell and anything after a failure are fragile." Save, quit and reopen gave
an identical part, as did 53 undos and redos, and every number they checked matched its
formula. Their verdict is still "not without a guide". What follows is the part of their
list that is yours. Their frames are in FRAMES (path at the end). Branch name for this round:
`byhand3k`.

## Rulings

**A. A Shell that built at 160 mm builds at 200 mm.** A 100 by 60 by 10 plate with a boss
and holes, three vertical corners rounded at 5 mm, Shell with the bottom face open: it
works; with Length changed to 160 it works; at 200: "Shell 1 could not be built: There is no
flat outer face at the picked point [-149.99160119219755, 0.0, 25.224057803410602] mm"
(`p18-mirror-supp.png`, `s01-shell-refused.png`). Use Pick gives the same error, and so does
Remove Feature followed by a new Shell clicked anywhere on the bottom face: the point in the
message is never where the person clicked, and at x = -150 it is not on a plate that ends at
-100. Find what moves the point, fix it, and test a Shell pick on every face of a body
through edits that grow it in each direction. No message shows raw coordinates or more
digits than the panel shows.

**B. A hole stays where it was put.** In the last brief I wrote that a hole's point "moves
with the face", and you kept it at its offset from the face's centre. A person did not
expect that: a hole at X -40, Y -20 slid to x = -90 when the plate grew to the left, and its
Mirror copies fell off the body (`p16-len200.png`). The rule a SolidWorks user assumes
without a dimension: the hole does not move. Its place is fixed in the frame of the item
that made the face (so that moving or turning the part carries it), and it follows the face
only along the face's normal (a plate made thicker lifts it). `X` and `Y` in the panel stay
"from the middle of the face" and so change when the face grows; `Centre` still centres.
Files saved by v0.14 to v0.14.3 open to the same holes as they had when saved.

**C. A failed feature can be repaired wherever it is in the tree.** Today **Use Pick** only
works when the failed feature is the top row: clicking a face selects the top item, so a
failed Hole under a Shell never shows its controls, and while it has failed its `X`, `Y`
and `Centre` are hidden; only Undo got the tester out (`p30-redrawn.png`, `p31a.png`). With
a failed (or suppressed) feature selected in the tree, at any depth, the view shows the body
that feature works on, picks land on that body, and Use Pick, `X`, `Y` and `Centre` are
there. When the repair is done the rest of the tree rebuilds.

**D. Use Pick on a Hole chooses the face, not a new place.** Repairing a Hole whose face was
split moved it from about (-125, 16) to where the tester had clicked to choose the piece,
(-110, 22) (`p41-top-h3.png`). If the hole's place lies on the piece that was picked, it
stays there; only otherwise does it go to the click. And a face that a cut has split asks
for a pick, as the changelog says it does: the tester got "the top of Extrude 1 is gone"
(`p38-groove-moved.png`).

**E. A feature says why it really failed.** When Mirror 1 failed, Fillet 1, Chamfer 1,
Fillet 2 and Shell 1 above it all failed with "Fillet 1: could not verify the edge between
the side of Extrude 1 along Line 1 and ... Line 4 on its input". That edge was fine. An item
whose input failed says that and names it ("Fillet 1 waits for Mirror 1, which failed: ..."),
only the item that failed by itself shows its own reason, and the tree lets a person tell
the two apart. Repairing the one at the root of it brings the others back without touching
them.

**Not yours**: Delete removing the whole part, a cut's depth, notices for combinations that
change nothing or fall apart, the Line tool and Escape, the small wording items (patterns
engineer). If that engineer asks the engine for the number of separate pieces of a body,
that is theirs to add; do not add it too.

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
