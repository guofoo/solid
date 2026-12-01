An engineer has now used v0.13 by hand, the way a SolidWorks user would: the README's tour,
then a part of their own off any script. What you built held up well: circles drawn over a
hole sit on its edge, seven dimensions stay readable, the six views, the section arrow and On
Face all work. Three things in your area tripped them. Their frames are in FRAMES (path at the
end). For each I have ruled what must be true afterwards; how is yours. If a ruling is wrong
against the code, tell me what you found.

## Rulings

**A. Measure's label says what its number is, and sits on a line of that length.** My own
ruling in the v0.12 brief made this worse: between two faces that are not parallel the label
on a 91.55 mm line reads 12.146 mm (`t17-measure.png`), and between two parallel faces the
person saw the slanted 19.198 mm on the line while the 10 mm they wanted was only in the
status bar (`m35-measure.png`; find out why the gap was not on the label there, since v0.10.2
ruled that it is).
- The label names its quantity in a word: "10 mm gap", "12.146 mm to face", "91.55 mm".
- A gap or a distance to a face is drawn as what it is: a line from the first point, square
  to the second face's plane, with the label on it. The line between the two picks stays as
  a fainter guide.
- The status bar's texts do not change (six demo scripts read them).

**B. Axis lines are smooth.** The green vertical axis reads as dashed whenever it is slightly
off vertical (`s-plate-start.png`, `s-plate-axis-crop.png`): it is a hard-edged band about one
and a half points wide that snaps between one and two pixels. Smooth the edges of the axis
and grid lines in their shader so that a thin line keeps an even weight at any angle, at 1x
and 2x. Demo scripts that check pixels on or near an axis: list any that change.

**C. Escape cancels a section-arrow drag**: the plane goes back to where the drag started.

**Not yours**: Sketch Fillet with dimensions, mirrors of patterns, the properties panel, the
STL message.

## How to work

- `main` has moved again: v0.6 "Exact" is merged there (the restored B-rep kernel behind the
  engine interface; every build now shows its mesh preview first and an exact result replaces
  it when the document has been quiet for 200 ms; exact bodies show volume, area and centre
  to three decimals; the demo scripts wait for the final measure line before they read a
  number; there is a thirteenth script, `demos/v0.6.sh`). First `git merge main` into your
  branch and build on that. If the merge conflicts with your own fixes, resolve it: you know
  your side, and the v0.6 entry at the top of `CHANGELOG.md` says what the other side does.
- The other rules are as in my last message: fix, do not rearrange; the test first, seen to
  fail for the right reason; root cause, not symptom; nothing beyond the rulings; check on the
  real window and look at the frame; never weaken a test; do not edit `CHANGELOG.md`,
  `README.md` or `docs/`; commit on your branch; hidden windows only, remote quit, never kill,
  no network, no file panels, never commit on `main`, `CARGO_BUILD_JOBS=5`.
- Before you hand back: the release build, the whole test suite, and every script in `demos/`
  (thirteen).

## Report back (your final message, also appended to REPORT under a heading "By-hand fixes")

Lead with: can the branch be merged, yes or no. Then a table: each item: fixed (with its
test), not reproduced, or not fixed and why. Every text a user or a demo script can see that
changed. Any API you added or changed. The test command with pass and fail counts and the
demo scripts' results. The frames I should look at. Do not paste source.

FRAMES = /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/wander4
