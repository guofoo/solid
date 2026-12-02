A seventh independent review has tried to break today's fixes and v0.14 (REVIEW; read it in
full). It confirmed twenty-one faults; most are in names and patterns. One finding and one
architecture note are yours. For each I have ruled what must be true afterwards; how is yours.

## Rulings (numbers are the review's)

- **21. Only a person's action disarms a discard confirmation.** Make an edit that fails a
  feature and press New at once: the warning appears; the worker then reports the failed
  build, which clears the pending confirmation, and the second New asks again. A worker's
  result, a status change, a hover or a timer never disarms it; any command, key or click by
  the person does (your `State::begin_interaction`). Find every non-user path that reaches it.
- **First architecture note, your part.** Refreshing a selected Hole whose input is already
  cached calls `HoleFace::from_input` on the UI thread: it resolves the pick, checks
  containment and scans the face's triangles. Give it the same road as the asynchronous
  case (your replacement worker), so that selecting a Hole on a large part costs the UI
  thread nothing that grows with the part; measure it on the bracket. The kernel engineer is
  changing what `HoleFace` computes on another branch (the hole's offset on its face moves
  into the engine): change where it is called from, not what it does.

**Not yours**: everything else in the review.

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
