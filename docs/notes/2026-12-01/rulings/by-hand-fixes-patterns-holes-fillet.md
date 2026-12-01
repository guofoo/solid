An engineer has now used v0.13 by hand, the way a SolidWorks user would: the README's tour,
then a part of their own off any script. The tour works and most of what you built did what
they expected (Hole `X`, `Y` and `Centre` exact, the pattern's count and `Whole body`, undo).
But their verdict is "safe to show only if someone guides them", and the first things that
tripped them are in your area. Their frames and files are in FRAMES (path at the end). For
each item I have ruled what must be true afterwards; how is yours. If a ruling is wrong
against the code, or a better small design shows itself, tell me what you found.

## Rulings

**A. Sketch Fillet and dimensions work together, in either order.** This is the plate every
SolidWorks user draws first, and today it cannot be finished: with the rectangle dimensioned
90 by 60, Sketch Fillet on its corners is refused ("The edit requires other points to move");
with the corners rounded first and one side then dimensioned, no radius value is accepted any
more ("The shared radius does not fit the adjoining lines", for 6, 10, 11.9, 12.5 and 15 alike,
frames `p02-fillet-after-dims.png`, `m05-dims.png`, `m09-dim-after-r8.png`).
- Rounding a corner keeps the corner. It stays as a point of its own where the two sides
  would meet, held on both sides' lines, drawn as construction. Every dimension and relation
  that was on the corner stays on it. A 90 by 60 rectangle is still 90 by 60 overall after
  its corners are rounded, whatever the radius, and nothing else moves (N-033).
- The radius can be changed afterwards to any value that fits, with any dimensions on the
  sides, for one corner or for several sharing a radius.
- A person can dimension the overall width of a rounded rectangle: say how (corner to
  corner, or two parallel sides picked), and make one of them work if neither does.
- A sketch with rounded corners saved by an earlier version opens and behaves as it did.
- If this needs something new in the file, the version goes up by one and older versions
  still open.

**B. A pattern of features is itself a feature.** Mirror, Linear Pattern or Circular Pattern
given a pattern or mirror that repeats a feature offers `Whole body` too, and with the box
off repeats those features (every copy) on the same body. Today a Mirror of such a pattern
can only copy the whole part, and where the part lies on both sides of the plane that fills
every hole that is not symmetric, without a word (`m24-mirror.png`, `c15-circ180.png`).
- **Mirror chooses its starting mode by where the body is**: when the item can be mirrored
  as a feature and its body lies on both sides of the mirror plane, the box starts off (the
  person wants the holes on the other side too); when the body lies on one side, it starts
  on (half a part into a whole one), as today. The status says which was done and how to
  switch, as it does now.

**C. The panel never takes typing for the wrong item.** From the moment a command that
selects its result is pressed until that result is shown, the properties panel shows what is
being built and accepts no typing for the item that was selected before. A field whose value
is not ready yet (the new Hole's `X` and `Y`) is not editable until it is. Today "8" typed
right after pressing Hole went into the previous hole's Diameter and the new hole was never
made. This holds for every such command, not only Hole, and it matters more now that an
exact result arrives after the preview.

**D. Small things**
- Sketch Fillet pressed with nothing picked leaves the drawing tool for Pick, so that the
  next clicks pick corners instead of drawing (`m02-after-corner-click.png`).
- Escape in a sketch never finishes the sketch. It cancels what is in progress, then clears
  the picks, then leaves the drawing tool for Pick; Finish Sketch finishes. (Grep the demo
  scripts for a script that relies on Escape finishing; list any change.)
- An empty `X` or `Y` answers as an empty size field does, not "The hole centre must lie on
  its picked face"; `-0` reads `0`.
- After Finish Sketch on a sketch that lies on a face of a body, the status says how to get a
  boss or a cut, not only a separate body ("Extrude makes a separate body. Shift-click a body
  first to add to it or cut into it"), in as few words as will fit the status bar.
- `samples/bracket.solid`: its bore sits 1 mm off the boss's centre, which the new fields now
  show as `X -1`, `Y 1`. Centre it through the app on a hidden window, save, and check that
  the sample still opens and exports.

**Already yours from the review**: Remove Feature on a pattern's seed (the by-hand session
hit it too: `c05-after-remove.png`).

**Not yours**: the STL message, Measure's label, the dashed-looking axis, a boss that merges
by default (later).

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
