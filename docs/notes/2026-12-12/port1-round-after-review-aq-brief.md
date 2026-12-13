# `port1`: the round after review AQ (2026-12-12, decision N-245)

To the port's engineer. Review AQ (a Codex reviewer, the other kind than you) read your
head `7c75e5f8` on the updated platform and the tag v0.34.2 on the old one, from 10:55 to
15:27. Its verdict is **not clean**. The normal checks on your head are green in its
hands too (kernel 2,589, facade 44, engine 453, model 832, the app's refusal tests 305
and 29 more, 39 volumes, 34 demos), each of your six repairs fails a content assertion
when it is reversed, and every one of the 368 changed record lines has its ruling.

Read first, whole: /Users/edwardtan/git/solid-new/docs/notes/2026-12-12/review-aq-port1.md
(its message and its report). Its ledgers and probes are in
/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-port1/ (read only):
`lines.tsv`, `runs.tsv`, `times`, `side.rs`, `tiny.rs`, `more.rs`, `extend.py`,
`arc-inputs/`, `arc-clone.diff`, `ratios.tsv`, `mismatches.tsv`, `effects.tsv`,
`windows/`. Then decision N-245 in /Users/edwardtan/git/solid-new/docs/DECISIONS.md .

## A. Row 6 (a document v0.34.2 opens, this build opens, with every item it had): three faults, all yours to repair

**A1. A part the tag refuses is built here.** On the unmodified `f1c` part: Edit Sketch,
Finish Sketch, Extrude 10. The tag says "Two sides of the outline overlap: Extrude will
refuse this sketch" and shows no body. Your head says "1 closed outline, area 146.667
mm2" and builds an approximate body of about 1466.667 mm3 that survives a save and a
reopen. Cause, by the reviewer's reading: the stored pose that the fallback keeps has two
sides that should lie on each other 2e-9 mm apart, and the profile's check takes that
separation literally. **Ruled:** this is N-189's rule again: *the engine's own checks do
not depend on the solver's last bits.* Whether two sides of an outline overlap, and
whether a path has three different corners, are judged at the sketch's own zero (the
solver's tolerance times the extent, the same zero row 4 uses), not literally. The cell:
`f1c` by the reviewer's steps is refused with the tag's sentence, and no body is made;
the sketch's readout does not say "1 closed outline" of it. Held on both platforms.

**A2. The fallback loses the designer's point.** `keep_arc_through`
(`crates/model/src/document/sketch.rs`, about line 509) changes the sketch before the
settled outline is validated, and the retry at open (`crates/model/src/file/sketch.rs`,
about line 575) runs on the changed sketch: an authored arc's through-point is lost in 12
of the reviewer's 32 constructed cases (`arc-inputs/`, `extend.py`), all three defining
points being as stored. Its control (`arc-clone.diff`: the stored sketch restored whole
before the retry) keeps the point with identical geometry. **Ruled:** the fallback is the
stored sketch, entire, as it was read: nothing an abandoned attempt changed survives it.
The cells: the reviewer's cases as a table (four centres by the offsets; the controls
with no failing outline and with zero offset unchanged), asserting the saved curve's
through-point and that open-then-save is the stored bytes.

**A3. A file the tag opens and you refuse.** In `f1c-1-input.solid` change only point
3's x from -69.33333333244444 to -69.33333333444446. The tag opens it and settles it;
your head says "This Solid document is damaged: item 1 Outline 1: A path needs at least
three different corners." It is a hand-made file, not a save of the tag; N-189 (2) makes
no such exception. **Ruled:** it opens. Trace which check refuses and at which pose (the
solve's or the stored one); with A1's zero in the corner check it may already open. If it
opens with every item and a row that fails with a true sentence, that is accepted. If it
cannot be opened without taking a solve that is "not the same sketch", stop on it and
send me the trace: I rule, you do not widen the fallback on your own.

## B. The solver comparison (`SOLID_SKETCH_COMPARE=1`): what it may ask on this platform

On the old platform the two paths agree to the last bit (93,418 pairs). On the new one
94,156 pairs agree within 3e-12 mm in every point, and 73 radii differ by more than the
predicate's 1e-9 (at most 5.59e-9; three tests fail strictly). The fast path is nearer
the typed value in 59 of them and farther in 14. The saved radii the reviewer tested are
exact. **Ruled:** the reference path is not the truth to a nanometre, and the predicate
does not compare the two paths' last digits. It asks, of each path by itself, that every
relation is held within the solver's own tolerance (its miss), and of the two together
that they agree within what two such answers can differ by. Derive that bound from the
tolerance (say how), state the margin against the 73 (the largest is 5.59e-9), and do
not pick a constant that merely passes. Then the second half, which is the part that
protects files: **for every compared solve that ends in a stored sketch, the two paths
store the same numbers** (after the engine's own passes that make one what the relations
make one). If that fails anywhere, it comes to me with the case.
And row 11's side effect: with `d863e521` six fast solves of `fully_fixed_edits` end
farther from the typed radius than before (diameter 38.5: a miss of 1.8e-12 becomes
1.75e-9; `effects.tsv`). Show for those six that what is stored is the typed radius
exactly, or say what is stored.

## C. The record and the draft of the changelog piece

The reviewer's seven numbered corrections ("Draft changelog, in order") are taken, each as
written there: the third Fix and not "the next Fix"; the two ratios labelled as examples
and the limit said as it is (the clevis at 27 is already named wrongly by the removal
rule); the equality counts said as "after opening and resaving"; the CPU figures labelled
as one measurement, with the test named; the first-save warning of N-189 and the
channel's Trim added. And of the records commit `5282a742`: it also changes test logic
in three places (two cone assertions, `fully_fixed_edits` iterating `CHANNELS`), which
N-199, N-200 and N-196 allow; say so in the piece, do not call it "records only"; its
prose says "3 settles and 919 iterations" where its own columns say 919 rows; the unused
`MAIN_12_MINUS` goes.

## D. Not the port's: listed in the piece as known, each with the reviewer's case

- **Row 4, a tie of a line's own ends that moves nothing.** A loose line from (0,0) to
  (1e-10,0) takes Coincident between its ends, and the relation is saved, on the tag too.
  My reason for dropping the refusal by structure (N-196, 1: "it holds no cell the check
  does not hold") was wrong: this is the cell. It is not a step back from the tag, so it
  does not go into the port; it is a piece of its own after it (a line shorter than the
  sketch's zero cannot be drawn, typed, dragged to, or made by a tie; the reviewer's
  5e-324 mm line and its 2.49e-7 at an extent of 2500 are its cells).
- **Rows 1 and 12, a relation or a Fix named that removal does not clear.** The clevis's
  dimension 6 set to 27 names Horizontal: Line 2 (at 33 removing it does let the edit
  through; at 27 it does not); the same file with its origin made an ordinary fixed point
  names Fix: Point 8. Both on the tag too. The cut itself is safe on the sample (all 21
  rows it drops of 1,899 fail removal). The piece does not claim that every relation
  named is one whose removal lets the edit through; it says where the claim holds (the
  cells) and gives these two as the known cases. They are cells of `conflict1`.

## E. Then

`git merge main` once v0.34.3 is tagged (it brings `refgone2`'s second read, `close2`,
`points1`, `points1b`: none of their tests has run on the updated platform) and the whole
suite on the merged head, as N-206 said: that run, not this round, is where their tests
meet the new solver. What fails there comes to me as a table before anything is repaired.

## Runs for this round

The engine's and the model's whole crates (you change both); the app's refusal tests and
`part_sketch::`, `dimension_edit::`; the three strict comparison tests; the volumes; the
round trip of tracked parts. Four threads (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`). Each
repair on both platforms, as you have done so far (applied to v0.34.2's tree and built on
the old one). The rules of your first brief stand, all of them.

## Hand back

At most 350 words: A1, A2, A3 each with its cell and what fails with the repair out, and
A3's trace; B's bound, how it is derived, its margin, and the stored-numbers check with
its count; the six radii; C as done; the runs with counts and real/user/sys seconds; what
you did not run; the head.
