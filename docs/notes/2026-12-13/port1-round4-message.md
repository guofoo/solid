# `port1`, round 4: the message to the engineer (Opus), 2026-12-13

Written after review AQ's third read of `e579e635` (not clean: a wrong part). Decision N-304.
To the port's engineer (`.worktrees/new/port1`, branch `port1`).

---

Round 4 of `port1`, on top of `e579e635`, same branch, same worktree
(/Users/edwardtan/git/solid-new/.worktrees/new/port1), same rules. Review AQ's third read is
**not clean**, and the fault it found is in my ruling, not in your work: you built N-280 as it
was written. Read the read whole first:
/Users/edwardtan/git/solid-new/docs/notes/2026-12-13/review-aq-port1-third-read.md (its
scripts, logs, the body table's program and five parts are beside it in
`review-aq-3-evidence/`; its folder is
/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-port1/third/ , read only).
Decision N-304 in /Users/edwardtan/git/solid-new/docs/DECISIONS.md is the ruling this message
carries. `git merge main` first: it holds the decision, v0.34.4 as tagged and what has merged
since (Sketch on Face taking the face clicked after its press).

What the read confirms, so that you do not spend time on it: the comparison of the two solver
paths over the model's whole crate (867 passed, 4 ignored), the three guards each failing on
content when taken out, the model plain (867) and the engine (466), 965 of 973 files identical
at the first save with every save and every edited save returning identical, 2,064 bodies in
the same state with the same words on both sides, the reader's five rows, the busy close, the
39 volumes, and your seven corrections of the record.

## The blocker: the port takes a whole part's body away

On the tag's own window, from an empty sketch on Front: Line from the origin, then typed
`10 0`, `2 90`, `5 0`, `0.0000000005 90`, `5 180`, `2.9999999995 90`, `10 180`, `5 270`,
Finish Sketch, Extrude 10, Save. A plate of 10 by 5 with a shelf 5 long and 5e-10 thick. The
tag opens its file again as "about 15 x 5 x 10 mm, about 500 mm3", approximate "a sketch
detail is smaller than the exact surface tolerance". The head opens the same bytes as
"Extrude 1 failed. Two sides of the outline overlap. Nothing of Part 1 is shown". Also a tab
on a part of 15,000 mm3 and a notch in one of 6,000. The line-pair test at the zero
(`crates/engine/src/sketch.rs`, `retraces_at`; the zero is 1.5e-9 on an extent of 15) reads
the shelf's two long sides as one.

## Ruled (N-304)

N-280 said the zero judges "a click, a typed side, a drag, a tie, and a build". A build is two
things, and I ruled them as one.

1. **The port does not narrow what builds.** A feature that is in the document is not being
   made: it is built again, at an open, after Undo, after an edit elsewhere or of its own
   size, **by the tag's tests to the letter** on the pose the window holds (`Judge::AsRead`,
   which you already have for the reader).
2. **The zero stands at the door**: a click, a typed side, a drag, a tie, and **a command's
   acceptance of a new feature**. Extrude pressed on `f1c` after Edit Sketch and Finish
   Sketch is refused at the zero, as N-245 (a) ruled and as the tag refuses; the sketch's
   "Extrude will refuse this sketch" says what the command will do.
3. **Why not a number:** `f1c`'s two sides are 2e-9 apart in its stored pose and its
   relations say they are one; the shelf's are 5e-10 apart because a dimension says so. The
   residue is larger than the size. What separates them is whether the feature is being made
   or is there.

## This round ends at a measurement, not at the whole runs

Rule 1 has another side that neither of us has measured: a stored feature over a pose that
the tag's solver would close may now build where the tag fails. I have ruled on the zero
twice without that kind of number. So:

1. **The list, from the code.** Every place where whether a feature builds is judged at the
   zero, or by any test the tag does not have (`shape`, `contour`, `lobes`,
   `has_three_corners`, `validate_contours`, and any other you find), and for each its
   callers by kind: the build of a feature that is in the document (the display worker, the
   history, the nested worker, export, the volumes); a command's acceptance of a new feature
   (Extrude, Extrude Cut, Revolve, Sweep, Loft and the rest); a hint in the sketch. One
   line each in your hand-back.
2. **The change:** the first kind by `Judge::AsRead`, the second and third at the zero. A
   commit of its own.
3. **The table that holds the class**, from that list: for every check whose test differs
   between the tag and the head, a document made on the tag's own window that the tag
   builds. At least: the reviewer's tab of 500 (`tab-500-fromblank5.solid.unchecked`), the
   tab of 15,000, the notch of 6,000, your two slivers and the two lobes. Each cell asserts
   the state, the words and the volume the tag's program shows for that file (record them
   with the frozen program, /Users/edwardtan/git/solid-new/.worktrees/keep/main-bin-v0.34.3/
   or main-bin-v0.34.4/ ; `solid` and `solid-remote` are there), and for the whole-size parts
   the hand figure (500, 15,000, 6,000 to the shown digits). And two cells for the door:
   `f1c`, Edit Sketch, Finish Sketch, Extrude: refused; the eight typed sizes above on the
   head: refused at the close, as today.
4. **The measurement.** The reviewer's body table (`bodies.rs` and `bodies.sh` in the
   evidence folder; its results for the tag's side are the `*-bodies.tsv` files in its
   folder, which you read and do not change) run on your changed head as a probe of your
   own, not committed: all 2,064 results. **Every state and every sentence as the tag's?**
   Give the counts as the reviewer's table gives them (exact, approximate, failed on both,
   by population), and **every result that differs from the tag's in either direction**: the
   file, the feature, the tag's state and words, yours, and for an overlap or a corner the
   gap and the extent. If none differs, say so with the count.
5. **One probe, no repair:** on the head, the tab of 500 opened: Extrude 1's depth typed to
   20 (the body must stay, about 1000); then in its sketch a far corner dragged, and Length 1
   typed from 10 to 12. What is accepted, what is refused and in which words, and whether the
   body is there after each. I want to know whether a designer can still work on such a part.
6. **Narrow runs only**, four threads: the engine's whole crate, `read_as_tag`, your new
   table, the model's sketch and opening tests by filter, the app's tests that press Extrude
   on a sketch (by filter). **Not** the whole crates, the comparison, the demos or the
   volumes: those are the next step, after I have ruled on point 4 and after `main` has
   taken what is about to merge into it, so that they are run once.

**Hand back at that point**, with points 1 to 5, the runs with counts, the head, and what you
did not run. If point 4 shows no difference I answer at once with the final step: merge
`main`, the record's corrections below, the whole runs. If it shows differences I rule on
them first.

## For the final step (do not start it now; listed so that you know what is coming)

- The record, from the read's section 7: the piece's first sentence ("Every file v0.34.3
  opens" against the exception it keeps); 957 sketch files and 1,991 sketches where it says
  950; the sliver paragraph, which after this round says that such parts build as the tag
  builds them; `every_tracked_part_round_trips` prints "384 product files saved to their own
  bytes" where 377 are at the first save (older than the port: the line says what the test
  checks).
- Listed in the piece as known, not the port's: a neck of 8,000 mm3 and 2e-9 wide that the
  tag itself loses when its file is opened again (both readers move two points and the
  Extrude then fails for overlap); and whatever point 5 shows.
- Then the whole runs on the merged head: the app's crate with its three status modules,
  the model plain and with `SOLID_SKETCH_COMPARE=1`, the engine, all 34 demos, the volumes.
  The kernel's and the facade's tests only if `git diff cdf09fb0 HEAD -- vendor` is no
  longer empty.

## Rules

As in your brief and every round since: four threads (`CARGO_BUILD_JOBS=4`,
`RUST_TEST_THREADS=4`), one heavy run at a time, each as a task you can stop and never
detached; the binary has no `--help` (it, a bare `solid` or an unknown flag opens a real
window); windows only hidden, with a file path and private `SOLID_DATA_DIR` and
`SOLID_LOCK_DIR`, stopped by the remote client's `quit`; never the shell's `patch`; nothing
under `vendor/`; the platform's checkouts are read-only; commits local, on `port1` only.
