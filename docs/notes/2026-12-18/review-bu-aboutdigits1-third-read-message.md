# Review BU, third read of aboutdigits1 stage 2 (round 3, `12d24a41`): the message to the reviewer, 2026-12-18

Your second read (16 December, `3c953d5b`) was not clean by four findings.
Round 3 is in: five commits on `3c953d5b` (`2c3ccadc`, `ec93536d` the
tables; `cbd29818` the product; `c70a604a` diagnostics; `12d24a41` older
tests and the changelog), head `12d24a41`, in this worktree
(`/Users/edwardtan/git/solid-new/.worktrees/new/trialB`). The engineer is
idle; the worktree is yours for the read. Nothing outside the engine's and
the app's crates and `CHANGELOG.md` changed.

## What was ruled since your read (in `docs/DECISIONS.md` of the main checkout, `/Users/edwardtan/git/solid-new`)

- **N-440**: your four findings accepted; the laws made exact.
- **N-441**, withdrawn by **N-443**: no ratio of wall to size separates the
  wrong Shells from the right ones (the first wrong result is the
  platform's Boolean difference). **Law H (d) is now a range: a Shell's
  wall is 0.05 mm to 100000 mm, on both routes; outside it the feature
  fails with a sentence that says so, and the fall from the exact route to
  an unverified mesh is ended.** Thin walls that were right before are
  given up, and the changelog must say so.
- The engineer's hand-back:
  `docs/notes/2026-12-18/aboutdigits1-stage2-round3-handback-codex.md`
  (main checkout), its tables in `aboutdigits1-round3-evidence/final/`
  beside it and whole in
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/aboutdigits1/round3/`.

## The test of this read

The owner's: **a review is clean when it confirms no loss of work and no
wrong part or number.** Your first line is "Clean" or "Not clean — " and
why. Anything else you find is listed with its reach and which side of its
law it is on (a refusal or a wait is the safe side; a wrong figure shown as
right is not).

**This is the third round on this class.** If the read is not clean, the
work goes to a fresh engineer briefed from your report alone. So each
finding carries its document, its steps, what was expected by hand and
what came.

## What to do

1. **Replay your four findings** and the ones you listed as shared with
   `main`, on the head, in hidden private windows where they were found in
   windows.
2. **Put each repair back out** and see its test fail on content (the
   engineer lists twelve take-outs; at least one per law, yours and not its
   script): the range (H (d)), the weld's grouping (H (b)), the doubt step
   and the projected extent (D (e)), the dash in a tuple and the inset
   (D (g)), the three writers of an edge's length (D (e)), the selection's
   stock name (H (c)).
3. **One step to the side on each**, by your own hand figures and not the
   engineer's formulas:
   - H (d): walls at both ends of the range and just outside them, on both
     routes, on stocks its nine kinds do not include; a saved file whose
     Shell wall is outside the range: it opens, the feature fails on its
     stock with the sentence, and the file's bytes are unchanged until the
     person saves (no loss of saved work).
   - The three refusals inside the range (a Box open at both Y ends with a
     5 mm wall on the forced mesh; a Cone with a 0.06 mm wall on both
     routes): the engineer says none displaced a right build on `main`.
     Check that, and look for a fourth: a wall inside the range, right on
     `main`, refused now on the ordinary route.
   - Every figure shown for a Shell inside the range is within one written
     step of its hand value, or is marked approximate with a doubt that
     holds the hand value. The four builds that keep no figure (the Cone at
     0.05 mm) show none.
   - H (b): the limits the engineer names (a notch below the reach,
     opposite coincident faces, an extra reversed shell in a positive
     mesh): does any of them put a wrong figure on a real document without
     a mark?
   - D (e), D (g): a turned thin part at other angles and positions than
     the table's; a centre at 483, 760 and 1320 points with one, two and
     three missing coordinates.
   - The changed expectations (its table "Changed expectations"): each is
     changed by a law, none to make a test pass. The engine's facet table
     at 0.03 mm now refuses and its 0.05 mm figures are new: check two by
     hand.
4. **The changelog on the branch** says what a person loses (walls under
   0.05 mm that built before) and what stays open.
5. **Runs** (four threads: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`): the
   engine's whole crate (`cargo test --release --offline -p solid-engine
   --no-fail-fast`), the app's modules the round touched, the guards, and
   what your probes need. The whole app crate on the head merged with
   `main` is the architect's, on the node.

## Rules of the road (unchanged)

- Hidden private windows only (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file
  path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`), each ended with the
  remote client's `quit`, never `kill`. The `solid` binary has no `--help`:
  `solid --help`, a bare `solid` or an unknown flag opens a real window on
  the owner's screen. Never press Open, Import, Save As or an Export, and
  never Save a document without a path.
- You change no source on the branch. A probe is a file in your folder, or
  a test put in and taken out again: `git status --short` is empty at the
  end. You commit nothing.
- No short bare words as commands (the shell has many aliases): `git
  apply` or `/usr/bin/patch`, `/bin/cp`, `/bin/mv`, `/bin/rm`.
- A run of more than a minute is one you can stop; no wait on the clock.

## Hand back

`report3.md` in your folder
(`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-aboutdigits1/`)
and your last message: the first line; the findings; what held; the
take-outs with their panic lines; the runs (exit, passed, failed, ignored,
seconds); the windows started and that each ended with `quit`; **every
probe you did not run**; `git status --short`. Times from `date`.
