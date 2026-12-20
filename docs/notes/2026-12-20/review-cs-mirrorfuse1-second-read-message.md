# Review CS, second read: mirrorfuse1 round 3 (`6b342a9a`) on its new trial (message to the same reviewer), 2026-12-20 (decisions N-592, N-596, N-614, N-101)

Your two findings went back to the engineer and round 3 is in. It is
yours to read again, in your own session, with nothing of the
engineer's but its report, its tables and what it was asked (in your
folder; the header says where).

## What is read

- Your worktree `reviewS` is now the new trial, `76b7c16f`: today's
  `main` (`5caca27e`) with `mirrorfuse1` at `6b342a9a`. `reviewSm` is
  that `main`. No conflict.
- The branch no longer stands on `main` alone. Since your read it
  merged the head of the second batch (`fe5a3058`: `main` with
  `mirrorframe1`, `entryomit1` and `chamfersize1`) in `63cc068d`, so
  the trial holds those three as well. Two things follow.
  - Two of the app's tests are red on this tree for a cause that is
    not this branch's: `mass_properties::about::interpolated_lofts_and_exact_twins`
    and `mass_properties::about::review_bq_saved_files` hold the old
    exact Chamfer's figures and are `chamfersize1`'s to move
    (N-609). They are known; do not run `mass_properties::`.
  - The merge's own hand is in two files, `crates/engine/src/exact.rs`
    and `crates/engine/src/exact/names.rs`: one walk of the collapses
    now fills `main`'s set of merged originals and reports this
    branch's copies with the common name each was reduced to. The
    code under the three repairs you took out in your first read
    changed with it.
- The round's own commits: `8bf930d0` (the repair:
  `crates/engine/src/bindings.rs`, `hole_placement.rs`,
  `names/frames.rs`, `names/frames/extent.rs` (new), `radial_hole.rs`),
  `5dbd4a86` (tests: `crates/model/tests/copy_frames.rs`,
  `copy_frames/extents.rs`), `9adfc4dc` (the changelog), `6b342a9a`
  (`crates/model/tests/copykept.rs`, a test's tables changed).
- What the engineer says. 892 states (the edit, reopening, Undo and
  Redo of 23 flat configurations at 9 placements and 16 axial ones):
  553 right, 213 failed and 126 silently elsewhere on the merge; 691
  right, 201 failed and none silent after the repair, the 201 in
  `main`'s words. Your seven radial cases and four centred cases all
  build at hand. 34,760 older snapshots: 18,030 right where `main`
  has 14,565; saves byte for byte; six take-outs red. Engine 504, the
  three controls 38, guards 49, the model's crate 969 and 4 ignored,
  39 volumes (I counted its last logs: they say so). It opened no
  window: it works without them.

## What to do

**0. First, and written down first: the picks with no mark.** The
engineer's table (`both-after.tsv`, the rows whose pick is `bare`)
has thirteen picks that carry no copy mark and no slot, which is what
an older file holds and what a file written by hand can hold. It
grades seven of them `silent`: the row builds, with no word, away
from where the original's own extent puts it. One of them: a Radial
Hole 3 mm from the upper end of the original cylinder, by hand at
z = 7, is cut at z = 17 once the copies fuse along the axis. The
engineer says the batch's head does the same and that it left it. It
did not measure `main`.

Measure the thirteen on `reviewSm` and on `reviewS`, by documents,
with hand figures of your own. Write the result into
`first.md` in your folder as soon as you have it, before anything
else, in three lines: how many of the thirteen are right, refused
and silently elsewhere on `main`; the same on the trial; and for each
silent one whether `main` builds it at the same wrong place, at the
right place, or refuses it. Then go on. (It decides something about
another branch that is in a run now, which is why it is first.)

**1. Your two findings, replayed with your own figures.** The Radial
Hole on copy 2 of the ⌀10 × 10 cylinder with the spacing changed from
20 to 10, and the centred Hole on copy 3 of the 10 × 10 boss with the
spacing changed from 20 to 10: in hidden windows on both builds, the
row and the bar word for word, the volume and the place; after the
edit, Undo, Redo, and a save and reopening. Your eleven cases by your
own probe (seven coaxial, four centred).

**2. The repairs taken out, each alone.** The engineer names six
pieces (radial, flat, the failure of two edges, the lookup, the
removed label, `SketchHoles`) and the test each makes red; its script
is `take.sh` in its evidence. Take each out by your own hand, after
reading what the piece removes: which tests go red, with their panic
lines; restored and green. The last three are the ones you took out
before; the code under them changed in the merge.

**3. One step to the side. These six are asked; add your own.**

- (a) **The copy's own extent is a new measure**
  (`crates/engine/src/names/frames/extent.rs`). By the report it
  measures boxes, straight cylinders and extrusions of one outline as
  they were before the repeat, and declines the rest. Look for seeds
  it measures wrongly and seeds it declines: an L-shaped outline and
  a round-cornered one (where is Centre?); an outline with a hole in
  it; a seed with a Fillet, a Chamfer or a draft before the pattern;
  a seed of two features (a boss with a Cut in it, a boss on a boss);
  a Revolve; a Loft; a seed on a tilted plane or on a face of another
  body; a seed that the stock cuts, so that its extent in the body is
  less than its outline (a boss half off the plate's edge). For each,
  by hand, where Centre, an offset written by hand and a Radial
  Hole's distance from an end should land on the copy; what the trial
  does; what `main` does. Right, or refused in words that are true.
  A row that builds somewhere else without a word is the finding.
- (b) **Away from the origin and turned** (N-602): the replays of
  item 1 and a sample of (a) with the stock moved by
  (1000, −700, 300); a pattern direction that is no axis; a Circular
  Pattern about a picked axis away from the origin; a Mirror across a
  plane that is no principal plane.
- (c) **A changed expectation.** `6b342a9a` changed the tables of
  `crates/model/tests/copykept.rs`. In the engineer's first whole run
  two of its tests were red
  (`a_group_keeps_the_name_at_removal_even_if_undo_goes_back_further`,
  `a_repeat_leaving_writes_its_copys_words_as_they_are_then_for_every_holder`),
  because a Sketch's and a Plane's pick on a copy now carry the mark,
  and the tables now expect the kept label for them. Read the test's
  diff: is any unmarked check dropped or weakened. Then in hidden
  windows on both builds: a sketch and a Plane on a copy; the repeat
  removed, and switched off; Undo past it; a group renamed. What the
  row and the bar say on each build, whether each sentence is true
  and its advice works, and whether anything `main` said rightly is
  lost.
- (d) **What the Hole panel offers.** The report says that for Centre
  and an offset on a joined face "the merged triangles no longer
  suggest automatic row spacing". The engineer could not look. In a
  window on both builds: what a person is offered when a new Hole, or
  a row of them, is placed on a joined face and on a face that is not
  joined; nothing that `main` offered rightly may be lost.
- (e) **The readers that still fail.** Two edges and Up to Face fail
  in 69 of 92 states each, "in `main`'s words". A sample of twenty,
  spread over the two readers and the three kinds of repeat: is the
  sentence true, and does its advice (Replace Reference, pick two
  edges again) work when followed in a window.
- (f) **A join that comes and goes.** A pattern of a pattern and a
  Mirror of a pattern, the inner one edited so that the faces join,
  part and join again; a second Hole made on a joined face while it
  is joined, then the join undone. Every row at hand or refused in
  true words at every step, and after reopening.

**4. What your first read passed, still passed.** Your six replays of
the class in hidden windows, the priority cycles, the damaged marks
and law F byte for byte, by your own probes on the new trial; the
counts beside your first read's.

**5. The changelog.** `9adfc4dc`'s lines against what you saw: is
each what a person meets, is anything that is still open left out
(the seven of item 0 among them), and which lines are worded for an
engineer and not for a user.

**6. Runs, on `reviewS`.** The engine's whole crate; the model's
`--test copy_frames --test removealone1 --test copykept` and your
probes; `tools/gate/volumes.sh`; then the seven guards, the app's
`patterns::` and the four demos of your first read, under the
header's rule for the app's tests.

## Hand back

`report2.md` in your folder. Its first line says whether the read is
clean by N-101's measure: no loss of work, and no wrong part or
number. Then item 0's three lines; each finding with its replay
(steps, hand figure, what each build does); the take-outs; the side
probes with their counts; what you did not run and why.
