Your fix for surfaces joined by rounding is on `main` and shipped in v0.6.3. A seventh
independent review has since tried to break today's fixes, and it found the two neighbours of
that one: a case it still lets through, and valid parts it now refuses. Both are yours. I have
ruled what must be true afterwards; how is yours.

## Rulings (numbers are the review's)

- **3. A gap that rounding closes is refused whatever the shapes of the two faces.** A 10 mm
  cube and an 8 mm cube with facing surfaces 0.002 mm apart, 75,000 mm from the origin, export
  with a gap of zero: the smaller face lands inside the larger one, so no boundary edge is
  doubled and your check has nothing to see. The check must not depend on edges coinciding:
  what matters is that two sheets which were apart before rounding are not apart after it.
- **13. A part that was touching before rounding is not refused for touching.** Two boxes
  that share an edge export; the same two with one of them turned 360 degrees about X are
  refused as "too far from the origin", and with face contact as "too fine". The comparison
  of the surface before and after rounding takes trigonometric roundoff in the placement for
  real separation. Compare with a tolerance that is derived from the numbers involved, state
  it, and test 0, 90, 180, 270 and 360 degrees about each axis, edge contact and face
  contact, near the origin and far from it.
- These two pull in opposite directions; the report must say how one rule satisfies both.

Your branch `dialogs` still contains the merge I withdrew from `main` this afternoon. Start a
clean branch for this round: in your worktree, `git checkout -b stlfix main`.

## How to work

- The review is REVIEW (path at the end): read it in full; its throw-away tests, window
  drivers, failing documents and frames are in PROBES. Turn the probes for your findings into
  permanent tests.
- Build on your branch as it stands after your last round (it contains `main` at `v0.14`). If
  `main` has moved when you start, `git merge main` first.
- Other engineers are fixing the review's other findings right now on their own branches.
  **Fix, do not rearrange.**
- One finding at a time: first the test that shows the fault, seen to fail for the reason the
  review gives, then the fix, then the whole suite. If you cannot reproduce a finding, say so
  and move on. Root cause, not symptom: every one of these is the neighbour of a case that
  was fixed earlier today, so for each fix ask what its own neighbours are, test them, and
  say which you tested. Nothing beyond the rulings. Never weaken or delete an existing test.
- Before you hand back: the release build, the whole suite, every script in `demos/`
  (fourteen) on the release build.
- Do not edit `CHANGELOG.md`, `README.md` or `docs/`. Commit on your branch. Environment
  rules as before (hidden windows only, remote quit, never kill, no network, no file panels,
  never commit on `main`, `CARGO_BUILD_JOBS=5`).

## Report back (your final message, also appended to your REPORT under "Seventh review")

Lead with: can the branch be merged, yes or no. Then a table: each finding assigned to you:
fixed (with its test), not reproduced, or not fixed and why; and for each fix the neighbouring
cases you tested. Every text a user or a demo script can see that changed. Any API or file
format change. The test command with pass and fail counts and the demo scripts' results. Do
not paste source.

REVIEW = /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/review7/findings.md
PROBES = /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/review7
