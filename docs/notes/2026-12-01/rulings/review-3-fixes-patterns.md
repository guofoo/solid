A seventh independent review has tried to break today's fixes and v0.14 (REVIEW; read it in
full). It confirmed twenty-one faults. The worst one is in a thing you added on your own
initiative in the first fix round, and I am ruling it out rather than repaired. Four findings
and two architecture notes are yours. For each I have ruled what must be true afterwards; how
is yours. If a ruling is wrong against the code, tell me what you found.

## Rulings (numbers are the review's)

- **1, and the third architecture note: the document no longer keeps a "last good recipe".**
  To show a failed pattern's previous row after reopening, a pattern's last successful recipe
  is stored in the file. The review saved an ordinary document that Solid then refused to
  open ("invalid retained pattern preview"), and showed that a build finishing changes what
  will be saved (the version went from 11 to 10) without the document being modified. Both
  break rules that matter more than the feature: a file Solid wrote always opens, and a build
  never changes the document. So:
  - Nothing a build produces is stored in the document or the file. Remove the retained
    recipe from the model and the writer.
  - **17. One rule for every feature that fails**, patterns included, by every road (made,
    undo, redo, reopened): it shows the body below it, the part as it would be without the
    failed feature, built fresh. In the session, a last good mesh may stay on screen as it
    does today.
  - The reader ignores a retained recipe in a file written today and never refuses a file
    because of one; the review's `nested-save-window.solid` opens. A document writes version
    11 only for what still needs it (a suppressed Cut or Union).
- **12. A status is computed from what was built.** "All copies coincide" appeared beside six
  distinct bores, because the status tested where the hole was clicked and the builder used
  where the hole is. Every notice about a pattern's copies (coincide, remove nothing,
  repeated N times) comes from the same resolved positions the builder uses.
- **19. A part that only touches the mirror plane lies on one side of it.** A plate turned
  90 degrees with its side on the plane was taken for a part on both sides, by roundoff.
  Compare with a tolerance that scales with the part, state it, and test a part touching the
  plane after rotations of 90, 180 and 270 degrees about each axis.
- **First architecture note, your part**: Finish Sketch does not scan a body's triangles on
  the UI thread to choose its hint. Bound it, cache it, or ask the worker; say which and
  measure it on the bracket.

**Not yours**: names, lofts, the boolean check and Extrude Cut's threshold (kernel engineer),
the STL writer, the discard confirmation and the Hole panel's own scan (view engineer).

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
