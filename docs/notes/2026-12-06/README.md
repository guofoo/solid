# Notes of 2026-12-06

The day before: `../2026-12-05/README.md` (its last state is 22:33; the briefs of review AB
and by-hand 10, the integration and the release check's output are in that folder).

## State at 01:15: the candidate passed its release check and is `main`; the tag waits for two reads; the next point release has started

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
