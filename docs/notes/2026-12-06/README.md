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
