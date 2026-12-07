# `close1`: the closing side of a typed outline keeps its direction (decision N-157, ruling 1)

To the solver's engineer, on the head of `solver1` once its review is clean (a new branch
`close1` cut from it, in the same worktree). Drafted 2026-12-06 21:10, before `solver1`
handed back: where this brief and what `solver1` built disagree, say so first.

## Why

A designer drew on `main` this evening
(/Users/edwardtan/git/solid-new/docs/notes/2026-12-06/by-hand-12/by-hand-12.md , finding
1, "SILENTLY A WRONG PART"; parts in `by-hand-12/parts/`). An outline typed by lengths
reads "fully constrained", and the first change of a typed length slants its closing
side without a word:

- the changelog's own stepped shaft (Sketch Front, Line from the origin, 10, 30, 5, 40,
  3, 25, 12 with Return, Return to close: "3 horizontal, 4 vertical, 7 length dimension,
  1 coincident with the origin"): Length 1 10 to 12 tilts the line on the axis from (0,0)
  to (95,2); the Revolve gives 64884.36 mm3 where the shaft meant is pi x 20780 =
  65281.42, a cone-shaped hole along the axis that only a section shows
  (`shaft12-axis-tilts.solid`);
- the L bracket (60, 8, "52 180", 32, "8 180", 40 on the first corner): Length 1 60 to 70
  runs the back side from (0,0) to (10,40) (`lbracket-70-slanted.solid`).

The cause is my rule (N-136, rule 2, `Relations::add_only_what_holds` in
`app/src/sketch_tools/relations.rs`): a direction is added only if the sketch has one
freedom fewer with it, the closing side asked last. In a chain typed by lengths the
closing side is always held by the lengths before it, so it never gets its direction.

## What is ruled (N-157, ruling 1)

**At the close a direction outranks a typed length.** When the closing side's direction
(the one the cue said) would be left out because typed lengths of the same chain hold it:

1. the direction is kept, and one typed length is left out in its place: **the last
   typed length of the chain whose segment is not parallel to the closing side**;
2. the trade is taken only if the sketch has the same freedom after it as before it (the
   direction in, that length out): one trial, no more;
3. the receipt says it: the counts are those of what was made, followed by which length
   was not added and why, in a sentence a designer can act on ("... The last length, 12
   mm, follows from the close and was not added": your words, true of the case);
4. if the trade does not hold, today's answer stands, and the receipt says the closing
   side is not held ("... The closing side follows from the lengths"), so that nothing
   is left out silently either way.

With it the stepped shaft reads 4 horizontal, 4 vertical, 6 lengths, fully constrained,
and Length 1 10 to 12 makes the last step 14: pi x 20780 = 65281.42. The L reads 3
horizontal, 3 vertical, 4 lengths; 60 to 70 leaves the back vertical and makes the top
18.

This is what SolidWorks does with the dimension that over-defines a sketch: the relation
stays and the dimension becomes driven.

### 1b, added 2026-12-07 00:50: a clicked close that is squared moves no corner the cue did not name

`sketch10` (another engineer; `docs/notes/2026-12-07/sketch10-handback.md`) made a squared
click store its corner where the cue drew it, so that the solver has nothing to move. It
left one case, which is in your file: **"a close within 2 degrees of an axis is still
squared when the chain is added"**. The closing side's two ends are corners that exist,
so the direction added after the fact makes the solver move them (the twelfth by-hand
session's finding 3: both ends to their mean, a corner clicked on the grid half a
millimetre off it). Review AF is measuring its size on `sketch10`'s head.

*Ruled, to be checked against the code like ruling 1:* when the closing side is squared,
**the last corner alone is moved, before the relations are added, to where the closing
side's axis through the first corner meets the line of the side before it**; the first
corner and every earlier corner stay where the cues drew them, and the solver has nothing
to move. Where the side before it is parallel to the closing axis, or its length was
typed, ruling 1 decides (the typed length gives way and the receipt says it). The cue of
the closing click says the side as it will be made. If that corner cannot be so moved
(it is tied to something), the closing side is not squared and the cue does not call it
horizontal or vertical. Held by the same table as ruling 1, with clicked chains added:
after the close every corner but the last is where its cue drew it, in the saved file.

## Check the ruling against the code first

Before building, at most 200 words back to me if any of these is so: the last typed
length that is not parallel is not the one whose removal frees the close (give the chain);
a chain with a typed angle, an arc, a tie to another outline or a start on a line makes
the rule pick wrong (give the case and what you would pick); the one trial costs a whole
solve on the heavy sketch that `solver1` just saved (say what it costs in solves and CPU
seconds on `channel-staircase-head.solid`, and whether the solved copy of N-156 can
answer it by inspection). If none is so, build.

## Done means

- A table generated from its lists, on real documents, asserting on the saved file and on
  a built volume: chains (the stepped shaft; the L; a U; a staircase of 20; one with a
  typed angle; one closed by a click on the first corner, by Return on it, by a typed
  length that lands on it) by which length is then edited (each typed one, in turn, by
  +2 mm) by the closing side's direction (horizontal, vertical): after every edit every
  side that the cue called horizontal or vertical is so in the saved file, the sketch is
  fully constrained where it was, and for the shaft and the L the Revolve's and the
  Extrude's volume is the hand figure.
- The table fails with the trade taken out (show the cells), and no cell of `sketch9`'s
  or `solver1`'s tables is dropped or re-recorded without its old and new value in the
  hand-back. The receipts that change are listed, old and new.
- The cost: the count test beside `settle_cost.rs` holds the close of the heavy sketch at
  no more solves than `solver1` left, or at one more with the reason.
- The changelog: the claim about the stepped shaft with its new receipt; "A direction is
  added only if ..." reworded to what is now true; the designer's finding and its repair.
- On the hidden window, the designer's two cases by their own steps, before
  (/private/tmp/claude-501/s/283008210176/scratchpad/main-bin-9e8ca03a ) and after, with
  the volumes.

## Not yours

Where a click lands, what the cue says and what Return reads (`sketch10`, another
engineer, in `app/src/sketch_tools/next.rs` and the tools): it does not touch
`relations.rs`; if you need a change outside it, say so. The health and the status
(`status1`). The edge names (`refgone`).

## Runs, rules, hand-back

As in your brief for `solver1`: the app's whole crate, the model's, every demo, the two
file tests, one at a time, logs whole with the commit at the top. The app is started only
hidden with `--remote` and a file, never in any other form (it has no `--help`), and
stopped with the remote client's `quit`; never `patch`; "stand still" means start
nothing. Hand back at most 300 words, leading with **Can this be merged: Yes or No**.
