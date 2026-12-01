An engineer has now used v0.13 by hand and built a part of their own. One thing on the export
path stopped them, and it is yours. Their files are in FRAMES (path at the end). I have ruled
what must be true afterwards; how is yours. If the ruling is wrong against the code, tell me
what you found.

## Ruling

**A part 92 mm across, centred on the origin, exports to STL, or is refused for the real
reason.** `solid --export-stl` on `mypart-saved1.solid` answers "The model is too far from the
origin for STL". The cause the tester found: a Mirror that keeps its original left six
through-holes shaped like hair-thin lenses, about 0.02 mm across; a triangle of such a wall
collapses when its corners are rounded to STL's 32-bit numbers, and the check in
`crates/engine/src/stl.rs` treats any collapsed triangle as the model being too far away.
(`probe-no-Mirror1.solid`, the same part with the Mirror suppressed, exports.)
- A collapsed sliver is not a reason to refuse. The export is refused only when rounding
  really changes the body: its size or its volume beyond a tolerance you state, or a surface
  that is no longer closed once the collapsed triangles are left out. Say what you do with the
  collapsed triangles and why the file is still a valid closed STL.
- Each refusal names its own cause in plain words: too far from the origin, or too large, or
  a feature too fine for STL to hold, with what to do.
- The earlier round's rule stays: an STL whose body is squashed by 32-bit rounding is still
  refused (its tests keep passing unchanged).

**Not yours**: everything else the by-hand session found.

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
