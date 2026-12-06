# Notes of 2026-12-06

The day before: `../2026-12-05/README.md` (its last state is 22:33; the briefs of review AB
and by-hand 10, the integration and the release check's output are in that folder).

## State at 01:07: the candidate passed its release check and is `main`; the tag waits for two reads; the next point release has started

- **The release check** of `bc746045` (N-123) ran alone 23:26 to 01:01: fail=0 (34 demos,
  2311 tests, 4 extra runs, 794 with the solver comparison, 39 volumes):
  `../2026-12-05/release-check-v0.34.1-cut.txt`. `main` was fast-forwarded to it, then:
  `92ac5f55` (notes), `fbd91829` (the changelog in the order of the cut), `e8ed997d`
  (the two briefs filled in). The checked build is frozen at
  `/private/tmp/claude-501/s/283008210176/scratchpad/main-bin-bc746045/`.
- **Between `main` and the tag `v0.34.1`:** review AB of the whole (a fresh Claude
  reviewer, worktree `.worktrees/v016` at `fbd91829`, due 02:45, report
  `S/reviewAB/review-ab-final-tree.md`; it also answers N-125: does v0.34 have the
  suppressed Hole under a Mirror of a Mirror) and by-hand session 10 (a fresh Claude
  designer, the frozen build, `S/tester10`, reading `.worktrees/v017` detached at
  `fbd91829`, due 03:00). Then: the changelog's results paragraph and the eighth grade,
  the README's status line, the ROADMAP's rows, the annotated tag.
- **The next point release (N-126), five places in use with the two reads:**
  - `seedoff` (fresh Claude engineer, `.worktrees/tester`, branch `seedoff` at
    `e8ed997d`): `seedoff-brief.md`.
  - `exact2a` (the engineer of `exact2`, `.worktrees/v015`): the first head `be062280`
    merged with `main`, then its runs; `exact2-filter-answers.md` has why the filter is
    held. Reviewer Z (`.worktrees/reviewB`) reads it when it is handed back and a place
    is free.
  - `step2` (`.worktrees/reviewA`): second round per `../2026-12-05/step2-round2-brief.md`,
    then a merge of `main` and its runs; then the architect's N-085 reading.
- **Waiting for a place:** the cause of the load-sensitive tests in
  `app/src/refresh/tests.rs` (N-125); `solid --help` prints the usage and exits; the
  words piece; `finalexact`; `edges2`; the import closure check (step2's ruling E).
- **Open with the owner, none blocking:** the npm cache folder left by the `patch` slip;
  whether a release check may share the machine; the architect's readings N-107 and
  N-109 to N-126; `measure` shelved; whether `docs/notes/` should be ignored by git;
  whether the tag `v0.34` stays.

## State at 01:52: review AB holds the tag (N-127); `seedoff` is the one thing in the way

- **Review AB, first hour (01:03 to 01:49): HELD.** `review-ab-final-tree.md`, with its 51
  parts of part 3b and its probes in `review-ab-work/`. The suppressed-seed wrong part is
  new since v0.34 (built from the tag: right in 13 of 13), brought by `cpaxis`
  (`c84ea8e3`, the `Solid::Placed` arm of `Repeat::feature`). Everything else it ran held:
  review N's five parts and review R's chain at their hand figures, 21 files round-tripped,
  Trim's receipts, Delete on counted Hole rows, four exits of Circular Pattern.
- **Its three rule breaks, told to the owner:** three runs on a stale build (re-run on the
  candidate; only the re-runs are reported); one Save pressed on an Untitled document
  ("Save cancelled", nothing written that it can find); twice a stuck probe ended with
  TaskStop, which ended the hidden app it had started without `quit`. The rules were
  restated to it with a check for each.
- **AB's second hour** (resumed at about 01:55, due 03:00): the parts it did not run (most
  of part 2, part 4, the rest of part 1), appended to its report under "Second hour".
- **`seedoff`** (`seedoff-brief.md`, `seedoff-cause-and-ruling.md`): told at about 01:53
  that it holds the tag, with AB's bisect, cases and files, and the ruling that both sides
  of the seam say it (N-127).
- **Unchanged:** by-hand 10 (due 03:00), `exact2a` (merging `main`, then its runs),
  `step2` (second round). Waiting for a place: `refreshflake-brief.md`; reviewer Z for
  `exact2a`.
- **The changelog** says "in work, not tagged" again, names the holder in true words, and
  has the Right-plane bullet once.

## State at 01:55: by-hand 10 is in (19, 20, 13); its two wrong numbers are being checked against v0.34

- **By-hand session 10** (01:03 to 01:51, on the candidate's frozen build):
  `by-hand-10/by-hand-10.md` with 22 parts and 50 pictures. Three parts finished, about
  40 volumes at their hand figures, every unedited save the same bytes, Undo and Redo
  always whole, crash recovery works, every Delete bar counted right. No loss of work.
  Marks 19/25, 20/25, 13/20 (session 9: 21, 21, 14). Its worst: a redrawn sketch line, or
  "Delete Union 1 only", fails later sketches with "... edge is gone" while the edge is
  on screen; a 2 mm boss fillet refused on a part drawn wholly in the app (the changelog's
  "every size" was narrowed and the case added to the known problem); Circular Pattern
  refuses a round face that a later feature split; a Tangent refused as redundant that is
  not; the Edges panel's length (60.829 for 121.66); Through All writes 23119.999 for 23120.
  It could not write `report.md` and its STEP export from the command line was refused by
  the session's permission check twice; it did not work round either, so no STEP figures.
- **Triage** (`triage-10-brief.md`, a fresh Claude engineer, read-only, `.worktrees/v017`,
  due about 75 minutes after 01:55): for the Through All digit, the Edges length and the
  false "redundant", whether v0.34 (built from the tag) has each, the first build that
  does, and the cause. N-125 then says whether either number holds the tag beside
  `seedoff`.
- **Five places:** AB's second hour, `seedoff`, `exact2a`, `step2`, the triage.
  `exact2a`'s engineer was asked to try the session's `link-r2-fails.solid` on its head.

## State at 02:02: AB's second hour found nothing more that holds; `refreshflake` started

- **Review AB, second hour (01:51 to 02:01):** appended to `review-ab-final-tree.md`;
  parts, probes and logs in `review-ab-work/`. The loss-of-work replays held (a tool
  body's face then Delete; Plane with a face picked, left two ways; Revolve and Revolve
  Cut left three ways each; Edges open with another row pressed; "Delete Union 1 only" at
  its hand figure 56640; a size typed during a rebuild). Two new parts at their hand
  figures (72026.542, 75523.887, 55995.752), each out to STEP and back at the same volume.
  Small: a Trim receipt that says a pair of lines twice; one left-out copy given two true
  reasons on two rebuilds; Undo of a sketch edit gives back the sketch but not the file's
  id counters (v0.34 the same). Not run: the lever as a new part; a recent file while a
  tool waits; Use Pick; the plate's repair after "only"; one file with everything new.
- **So the tag waits for `seedoff`**, and for the triage's answer on by-hand 10's two
  numbers. AB replays its 37 cases on `seedoff` when it is handed back.
- **`refreshflake`** (fresh Claude engineer, `.worktrees/v018`, branch `refreshflake` at
  `41359b2f`): `refreshflake-brief.md`.
- **Five places:** `seedoff`, `exact2a`, `step2`, the triage, `refreshflake`.
