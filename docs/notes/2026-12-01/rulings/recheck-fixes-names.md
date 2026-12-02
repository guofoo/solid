The by-hand tester has rechecked `v0.14.4`. Your round reads "gone" down the line: the Shell
builds at 200 mm, the holes stay at x = -40 with their Mirror copies at +40, the features
above a failed Mirror read "(waiting)" and name it, a face that a cut splits asks for a pick
and the hole stays in place, and with a redrawn outline they repaired Hole 2, Fillet 1,
Fillet 2 and Shell 1 in place, one Use Pick each, without an Undo. Their own sixteen-item
part saved by v0.14.3 opened to the same volume and area with every hole where it was. Thank
you. Four small things are left from that recheck. Their frames are in FRAMES (path at the
end). Branch name: `recheckk`.

## Rulings

**A. A face that is whole is not reported as split.** On the sixteen-item part, deleting
Fillet 1 (rounds on the plate's vertical corners) from the middle of the tree made Hole 3
fail with "the top of Extrude 1 has split. Pick the piece you want". Nothing split the top:
removing corner rounds changes its border, not its number. Use Pick repaired it
(`k02-h3-repaired.png`). Find why one face resolves as two, or as none, when a finish below
it is removed or added, and test a Hole, a Fillet and a Chamfer on a face through adding,
suppressing and deleting a fillet and a chamfer on that face's border below them.

**B. A repair says what it did.** After a successful Use Pick on a Hole the status reads
"Select a failed or suppressed finishing feature", which reads as a refusal; a Shell's says
"Updated Shell 1". Every repair ends with "Updated <feature>". And when the new pick puts a
feature on a different face than it was on (the tester picked the plate's front side for a
hole that had been on its top: 80 mm sideways through the plate, `m12-sideface.png`), the
status says so in the document's words ("Updated Hole 3. It is now on the front side of
Extrude 1, not its top"). It is the person's pick and one undo step; they should see what
they did.

**C. Cosmetic**
- A failed Hole's empty `X` and `Y` fields show the placeholder "Your text here"
  (`g06-hole2-failed.png`). No field in the app shows that placeholder: empty, or a word that
  belongs there.
- Selecting a failed feature blanks the view for about 0.3 s before the body it works on
  appears (the frames in `seq2/`). The last picture stays until the new one is ready.

**Not yours**: Delete after a click on a face removing the wrong feature, the messages of a
refused Delete, the undo label of Shift+Delete (patterns engineer). That engineer needs to
know which item made a picked face; if what `PickName` and the mesh's name queries offer
today does not answer that for the app in one call, add the smallest thing that does and
say so first in your report, because they are waiting on it.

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
