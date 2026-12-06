# trim2, the fifth round: hand-back at `3fc56c09` (received 18:55)

From the Claude engineer of the fourth round, on `trim2-round5-brief.md` (rulings 1 and
2 from review Y, the small findings, file version 45). Trim's repair is not in v0.34.1
(N-121); this round is for the next batch.

## The hand-back, as received

Can this be merged: Yes. The cells, tables and drag checks below would each fail if their rule were broken, and the mutation runs show it.

**Commits on trim2:** 99fae069 (merge main), 81670590, 61832373 (engine), bb702d86, e894846e, 3086b66a (changelog), f8af4458 (merge main, notes only), 3fc56c09. Head is 3fc56c09.

**Ruling 1**
- **The loop.** It saved a Tangent at a point as a plain Tangent once its point became the shared end of a line and an arc, so the file stayed at the lower version. It ran over every Tangent at a point in the sketch. It now runs only on those that name a piece of this cut at one of this cut's new ends.
- **The invariant** (`tests/support/trim_check.rs`), now used by every test that trims:
  - every relation that names nothing of the cut is unchanged field for field;
  - each new relation names a piece, or is the single tie of its new end;
  - an uncut curve keeps its points;
  - uncut curves keep their freedoms (projected), less one for each new end that is another curve's end, unless something went.
- **Cells added:** 66 (22 relation kinds × on a shared end, touching a neighbour, far away), plus the reviewer's shared-w-tangent part.
- **With the repair out:** 3 of 66 cells and the shared-w-tangent case fail.

**Ruling 2**
- **The rule:** a new end is tied to the curve with the lowest id among those through the place (`Sketch::cutter`). The receipt names it ("…is held on Line 2 only").
- **The freedoms check** ran on 742 Trims.
- **The table** has 40 cells: 1–4 curves × 5 kinds × click side. Cells with two or more curves also run the reviewer's drag. The three-crossing case goes from 16 freedoms to 15, and the drag of Line 4 leaves its other end where it was.
- **With the repair out:** 30 of 40 cells, 9 of 189 fate cells and the three-crossing case fail. With the one-tie checks disabled, the freedoms check alone still fails 26 cells.

**Small findings**
- **Finding 3:** the platform's drag solver depends on row order. Its first move stops short wherever the point is placed on circle 2 before circle 1, and at some targets in every order. I added an engine retry in 2, 4 and 8 steps for a round-round Tangent at a point. 1085 drags out of 1085 now go; 46 are refused with the retry out. Main's plain Tangent with two Point on refuses more often (6 of 9 targets); that is listed in the changelog, not repaired.
- **Finding 6:** a relation written again keeps its old id; it fails with that reuse out.
- **Finding 5:** listed in the changelog.
- **Finding 4:** version 43 is refused; listed.

**Version 45:** 43 stays refused in main's words. Four fixtures moved from 43 to 45.

**Merge:** file.rs, imported_step.rs and the changelog met main. exact2 is not on main, so opens_as_main was not re-recorded.

**Expectations changed:** imported_step now refuses 46 with "reads up to version 45" (was 44), and refuses 43 (was read).

**Runs, one at a time:**

| Run | Result |
| --- | --- |
| Build, all targets | clean |
| model | 768 passed, 0 failed |
| engine | 444 passed, 0 failed |
| app | 915 passed, 4 ignored |
| volumes | 39 of 39 as recorded |
| demos | 34 passed, 0 did not |

**Left:** the merge with exact2 once it lands on main, and re-recording opens_as_main against it.

## The architect's reading

- The head holds `main` through `d45a6715` (`kernel2`, `cpaxis`, `fillet2` at
  `5cf94c13`); a trial merge into `main` is clean in text; a trial merge with `exact2`
  conflicts in one file. Nothing under `vendor/`.
- **It goes back to reviewer Y** (`review-y-replay-brief.md`), who held the fourth
  round and wrote none of the branch. If that read is clean, Trim is the first piece
  of the next batch; it merges after `exact2` if `exact2` is clean first, and then
  the engineer of whichever merges second resolves the one file and makes
  `opens_as_main` again, and the reviewer reads that delta.
- **Three things the reviewer is asked about beyond its own findings:**
  1. Ruling 1's repair fails only 3 of its 66 new cells when taken out. That may be
     right (the old loop touched only a Tangent at a point on a shared end of a line
     and an arc), but a table that mostly passes without its repair proves little:
     the invariant itself is what holds the rule, so it is the invariant that is
     attacked (a Trim made to rewrite, re-id or reorder a relation it did not cut:
     does `trim_check` fail every time, and can a test trim without it?).
  2. "The lowest id among those through the place" is a rule of the file, not of the
     drawing. Is it one a designer can predict, and what does it do when the
     lowest-id curve is a construction line, a reference from the part, or goes
     later?
  3. The drag's retry "in 2, 4 and 8 steps" works around the platform solver's
     dependence on row order, in the engine, for one pairing. It must not move
     anything a single step would not have moved, must not run on the UI thread, and
     must be bounded in work. `exact2` changes how a drag settles (its commits
     `5a1be3b5`, `5d48141f`), so this is where the two branches will meet.
