# `smalls1`: hand-back of the repairs of review AJ (N-166) (in hand at 09:42; head `0c4c694f`)

From the engineer of `smalls1` (`a59d41d1cd0748b32`, `.worktrees/v019`), who had review
AJ's report and decision N-166.

Can this be merged: Yes, after review AJ reads it. The app's whole crate has not been run
on 0c4c694f: you moved it to the head after status1. volumes.sh was not run either: the
engine change only sets failure kinds and keeps General's retry.

Commits: merge dd2ef1c0; F0 f4e32dda, and 0c4c694f, which puts back the demos' executable
mode; F1 8a6e8204; F2 a52a72dc; F3 e80ac0ee; F5 3f7d5ba7; F4 fd15ce30.

What fails with each repair taken out (logs out2-run.log and t-repair-out.log):
- F0: 5 of 13 repair cells ("Sketch: no button") and `a_repair_tells_its_order`.
- F1:
  - 48 of 624 table cells;
  - 12 of 23 rows of real parts that lose a pick;
  - 1 of 3 rows deleted alone (AJ's case, C-on Sketch 2: "...is gone. Pick a flat
    face.", no button).
- F2: 64 of 1100 fields. The twelve sites now take their text from `fields::shown`,
  which the table calls.
- F3: 8 of 16 cells. The sentence now reads "every edge of Part 1" and the pick "Picked:
  Part 1".
- F4: the changelog only.
- F5: not built (see below).

Changed lines, old then new:
- v0.1.1-checks:324: `radius 12.346` became `12.34567`.
- v0.12:496: `8.202` became `8.201903`.
- The item-1 table: "every edge of Hole 1" became "Part 1".
- The two `repairs` tests check a failed sketch and a failed plane again.

Runs on 0c4c694f:
- demos: 34 passed, 0 did not.
- model and engine crates: 127 binaries, 1277 passed, 0 failed, 4 ignored. The two file
  tests: 3 and 7 passed.
- Run before committing, on the same code: the touched modules plus the 11 earlier
  failures, 74 passed.

Still open:
- 3c.
- F5: a typed length that moves drawn geometry says nothing. Naming every drawn point a
  size moves would name every rectangle's far corners, so it is listed, not built.

## The architect's reading (09:42)

- As N-166 rules, one commit a finding. **F5 listed, not built, and that is accepted**:
  the reason is sound (every rectangle's far corner moves when its length is typed; a
  notice on every such edit is noise), N-166 (5) allowed it, and the changelog must say
  the rule as it is: reviewer AJ checks that sentence. With `close1` in, the bracket's
  case of the reviewer (the closing side slanting) no longer arises at all.
- **Not run on this head, by my instruction:** the app's whole crate (made once, on
  the head that holds `status1`'s last). **Not run by the engineer:** the volumes; the
  reviewer runs them (item 8 of its brief).
- Review AJ's second read (`review-aj-brief-2.md`) waits for a place: five are at work
  (reviews AG and AI, the engineers of `refgone` and `status1` on their runs, and
  `close1`'s engineer, released at 09:42 after holding since 08:58 for the cap).

## A correction from the engineer (09:56): which count belongs to which repair

Some of the repairs-out counts were credited to the wrong finding. The code and all the
runs are unchanged.

Only one count comes from a run with one repair out: F1's 48 of 624 table cells, with F1
alone out. Every other app count comes from one run with F0, F1, F2 and F3 all out
together (out2-run.log). By reading each failure's message, that run splits like this:
- F0: 2 of the 13 repair cells ("Sketch: no button", "Plane: no button"). Also 1 row in
  each lost-pick table: clamp Chamfer 1 says the advice, but its button is not shown.
- F1: the other 3 of the 13 repair cells ("failed: no repair" for FixedSketch, and for
  Midway twice). Also `a_repair_tells_its_order` (repairs.rs:10: a failed sketch's panel
  has no advice), which I had credited to F0. Also 11 of 23 lost-pick rows, and C-on
  Sketch 2 in the deleted-alone test.
- The deleted-alone test had 2 of 3 rows wrong in that run, not 1: C-on Sketch 2 (F1) and
  clamp Chamfer 1 (F0).
- F2's 64 of 1100 and F3's 8 of 16 stand. Their tests read only their own repair.

Not run: F0 out alone and F1 out alone for the app tests.

**The architect's reading:** a correction made unasked, which is what the record is for.
F0 alone out and F1 alone out are reviewer AJ's to run (item 7 of its brief asks for each
repair out by the reviewer); it is told of this correction when it starts.
