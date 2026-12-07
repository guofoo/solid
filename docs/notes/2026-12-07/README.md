# Notes of 2026-12-07

The work goes on from `docs/notes/2026-12-06/README.md` (its last state section is 23:25;
its list of the known problems that no branch writes into the changelog, and the order
to the tag `v0.34.2`, stand). Briefs written on the 6th stay in that folder; what comes
in after midnight is kept here.

## State at 00:16: review Z of `solver1` is in: the code holds, one figure does not

- **Review Z** (`review-z4-solver1.md`; `solver1` at `baafda31`; the reviewer was cut
  once by a server error, HTTP 529, at 23:25 and resumed; no run was cut): the take is
  the same edit (13 things on four closes: Undo, Redo, the names, the next ids, the
  selection, the receipt, the revision; the window's words; the saved bytes); the tables
  139 of 139; the count tests fail with the take out; a copy whose relations differ by
  one fails 30 tests. Its runs, which the engineer had not made: the app's whole crate
  1018 passed, every demo 34, `opens_as_main` 3, `sketch_file_roundtrip` 7.
- **Not clean for the changelog's figure**: the piece gives the test's CPU (20.4 to 13.6
  s) and "about 6 s" an edit; on the window by review AF's probe the close is 41.6 s of
  process CPU on `main` and 28.7 s on the head (25 s and 16.2 s on the clock). Two
  smaller: `Document::take_sketch_edit` is public and unguarded (no caller can misuse it
  today; a stale copy given to it in a private test lost an edit and made another
  sketch refuse its next one); every trial's copy is held until the take.
- **Back to the solver's engineer at 00:17**, same branch: the window's figures in the
  changelog; a guard on the take (a copy not cut from this document as it stands is
  refused and the close solves again), with tests; two copies kept if it is a few lines.
  Then the reviewer's delta, the merge, and `close1`.
- **Running, five places:** `solver1`'s repair (engineer `aab6fa6ab45807002`);
  `sketch10` (last commit 23:47); `status1` (N-159's repairs, last commit 23:30);
  `refgone` (N-158; its runs); `smalls1`.
- **Waiting for a place:** reviewer Z's delta of `solver1`, then `close1`; reviewer AG's
  delta of `refgone`, then `redraw1`; reviewer AI's delta of `status1`; a review of
  `sketch10`. Decisions run to N-159.
