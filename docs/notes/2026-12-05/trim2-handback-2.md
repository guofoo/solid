# trim2, second round: the hand-back, and the architect's reading

By the same Claude engineer (Opus), 01:31 to 03:51 on 2026-12-05, from the rulings in
`trim2-round2-brief.md` (review T's findings). The architect's record of the engineer's
message. The first hand-back of 03:3x was an interim stop while its own tests ran; this
is the round's one hand-back.

**Can this be merged: Yes.** Rulings A, B and D hold, each with its tests and the faults put back; C is done; E is listed in the changelog. Head **2551aba9**, worktree clean.

**The uncommitted file** (the architect had asked): it belonged to the round and had been left out by mistake. The `dimensions` tests pass with it (94 passed), and it is committed as 2551aba9.

**Commits after 84127167:** b3bfdc76 (merge main), 9e674a2f, a304136b, 2be34b6d, a9765ea6, 2551aba9.

**Replay of findings 1 to 5:** all five reproduced at 84127167. On the new head each behaves as on main.

**A (the same files open the same):**
- `solver.rs` is back to main's equations.
- Form (a), a shared end, where the touch is at an end. The lever writes plain Tangent and saves as version 35.
- Form (b), a new kind `tangent_at`, under version 43. Trim writes it, and so does the Tangent command when the point is clicked first.
- The round-round equation does not divide by the centre distance.
- Corpus: 537 files compared, all the same. Folders: fixtures, gate parts, samples, by-hand-8, by-hand-9, review-t-work.
- Table: 288 sketches authored through the commands, plus the freedoms invariants. Both records were made with a `git archive main` build.
- With the old solver change put back, 56 of 288 cells fail, findings 1 to 4 by name, and 67 files differ.

**B:** a 22-cell table (each relation kind by on the span, at its end, beyond). With the fix taken out, the 6 "beyond" cells fail (finding 5).

**C and D:** each fault put back fails its test: finding 7 (hand-on of a deleted piece's relations); finding 9 (Row or Ring named in the receipt); finding 10 (Point on kept); finding 12 (weld reason, and centreline: 2 tests fail). Finding 8 (the cutter keeps its length) has a test.

**Lever on the window:** 2514.416 -> 2917.227 (diameter 36) -> 3474.982 mm2 (100 apart), fully constrained; reopened the same. The slot and belt tests pass.

**Keyhole:** circle first passes in demo v0.25. Line first passes in a scratch copy of the same demo: 23432.366 mm3 both ways.

**Runs:** model with `SOLID_SKETCH_COMPARE=1`: 734 passed, 0 failed; engine: 147 passed; app, whole crate: 879 passed, 1 failed (the Tangent prompt expectation), fixed, and the 94 `dimensions` tests pass; the whole crate was not run again. Volumes: 39 bodies, all as recorded. Demos: 34 passed, 0 did not. `exact_profiles` failed twice in an earlier full run on the loaded machine and passed alone.

**Expectations changed (old -> new):** keyhole and two-circle tests: the second click is on the whole circle, not on a split piece; `split_rounds`: a click at (10,0) is now refused, and the point stays as Point on; `imported_step`: the "newer" version is 43 -> 44; the Tangent prompt.

**Left:** findings 6, 11 and 13 are in the known problems. The sketch's axes do not cut. The same reviewer should replay its probes on the new head.

## The architect's reading (03:52)

- **What the round did is what was ruled**: the solver's equations are `main`'s again
  (the cause of review T's findings 1 to 4), and what Trim needs is written as a new
  saved kind under file version 43, with 537 real files and 288 authored sketches
  compared against a build of `main`. That comparison, the branch against `main`, is
  the check the project did not have (the solver comparison compares two paths of one
  build).
- **To be checked by the reviewer, not taken from the hand-back**: the app's whole
  test crate was not run again after its one failure was repaired; `exact_profiles`
  failed twice under load and passed alone, which no test may do (decision N-078: a
  test never depends on the clock), so why; `split_rounds`' changed expectation (a
  click that split a round is now refused): is the refusal right and said truly; a
  file with `tangent_at` opened by a build of `main` (it must say the file is newer,
  and lose nothing).
- **Next**: the replay by reviewer T (Codex, the same session, worktree `reviewB`),
  when a place is free; then the merge with the architect's check of the merged tree.
