# `close1`, fifth round (the fresh engineer's second): decision N-177

To the engineer of `close1`'s fourth round, resumed in
/Users/edwardtan/git/solid-new/.worktrees/v015 , branch `close1` at `b5d4f334`. The
rules of `close1-brief-4.md` bind as before, every one.

## What came back

Review AK (Fable 5.2) read `b5d4f334` and it is **not clean, on one finding**; all of
review Z's are repaired, nothing earlier is undone, your rule-out counts reproduce to
the figure, and your check over every cell is "not decoration" (277 lines fail when a
first corner is moved behind it). The finding is my rule's edge again, not your code.

Read first, both on `main` in /Users/edwardtan/git/solid-new :
`docs/notes/2026-12-07/review-ak-close1.md` (AK-1, S1 to S5, and its item 10) and
**decision N-177** in `docs/DECISIONS.md`, which replaces N-172 (1) and (3). The
reviewer's probes and parts:
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAK/ (`hz/app/src/sketch_tools/
rak_tests.rs`: `rak_typed_slant_far`, `rak_more`, `rak_words`, `rak_one_test`,
`rak_retrace`; `act/slant3015-ret.act`, `act/slant3015-click.act`; `parts/`).

**AK-1.** Line from the origin; typed 30 to the right; typed 40 up; typed 30.15 with
the pointer at (0, 37); the pointer on the first corner. Cue "Segment 37 mm, vertical,
4 corners. A click here closes the outline"; receipt with no sentence; the last corner
saved at (0, 36.996252), 0.004 mm from where it was drawn; with Alt held 0.038 and
0.129 mm. Rule (c) calls the close square already because the hair reads as nothing;
the side before has a typed length and a free direction, so the Vertical is accepted
by the trial (it takes the one freedom), no length is traded, and the solver swings
the corner by the hair over the sine of the slant. Your `close_claims` flags every row
of it; no cell drew it.

## What to build (N-177)

With d the last corner's distance from the closing axis through the first corner, in
`close_square`, in this order:

- **(a)** d within the model's smallest length: `Already` (as today).
- **(b)** the last corner moved alone, to a place found without a solve, within
  N-168's bound (the closing side's length times tan 2 degrees):
  - along a line before it whose length was not typed: **unchanged**;
  - **new, and only where d reads as nothing**: the side before has a typed length and
    no held direction (not squared, no typed angle; `SideBefore` needs to carry that
    and the corner before), the last corner tied to nothing: it goes to the point of
    the closing axis at the typed length from the corner before, the nearer of the
    two; none where the circle does not reach the axis or the move is beyond the
    bound. `Moves`, always; said where the move reads as more than nothing, by the
    words (b) has today; the cue is the segment from the moved corner ("Segment
    36.996 mm, vertical, 4 corners. A click here closes the outline and moves the last
    corner 0.004 mm to (0, 36.996)", by whatever your cue for (b) says today).
- **(c)** otherwise `Already` only where d reads as nothing, the last corner is tied to
  nothing, and **the chain is typed in full**: every side before the closing one has
  its typed length and a held direction (squared, or a typed angle). Ruling 1 then
  answers as today (a length named, or "follows from the lengths").
- **(d)** otherwise `Not`. `unsquared_words` gains a third form for a difference that
  reads as nothing both ways: "less than 0.001 mm off vertical" (cue: ", less than
  0.001 mm off vertical"; receipt: "The closing side is less than 0.001 mm off
  vertical and was not squared").

So a tied last corner a hair off, an arc before it, a D, a chain with a clicked side:
all (d) unless (a) or (b). **N-172 (3)'s accepted limit is withdrawn**: its cell (the
slanted fixed line at 30 and 5 degrees) now records a close left unsquared and no
corner moved.

**Cells** (each by the saved document, the cue and the receipt word for word, and your
check over every cell):
1. AK-1's rows from `rak_typed_slant_far` and `rak_more`: 30.15 toward (0, 37); 2.5
   and 3 degrees; 30 and 45 degrees; the Alt rows (0.5 and 0.05 degrees); the hair on
   the other side of the axis (29.9996: the circle does not reach); a slide beyond the
   bound; "the 40 clicked and only the 30 typed".
2. A chain typed in full with a hair (20, 10, 20.0001: still "Line 3 ... follows from
   the close") beside the same chain with one side clicked (now unsquared and said).
3. A tie a hair off: to a fixed point, a fixed line, a fixed circle (S1); 0.0003 mm on
   40 mm and on 1000 mm; a side of 0.5 mm held 0.0004 off (S3: "0.046 degrees off
   vertical", no longer "vertical").
4. (a) alone: a tied last corner exactly on the axis is squared and the file holds the
   direction.
5. **Each of (a), (b)'s new arm, (c)'s "typed in full" and (d)'s third form taken out
   fails cells** (S5: at `b5d4f334` rule (a) out failed nothing).

**The changelog**, as a commit of its own: line 524 said truly (a typed length is
kept; where the close swings the last corner to keep it, the cue and the receipt say
so); the limit's bullet gone, with what a tied corner a hair off now gets; the count
"square already to the smallest length 4" replaced by yours; the Path's four refusals
on its first corner now said without "Outline 1: ", as the Line's always were (S2);
every quoted sentence and number one you ran.

**Not in this round** (N-177 says so): the cue for a close the click will refuse (a
retrace, three corners in a line); S4's hygiene, except what you touch anyway.

If any of (a) to (d) cannot be read where `close_square` is asked (the cue has no
solve), or leaves a case of yours without an answer, **stop and ask me in one line
before building**, as you did for N-173.

## Order, done, hand-back

As in `close1-brief-4.md`: code and cells first, **the head's hash in one line the
moment it is settled and committed**; then the changelog's hash; then the rule-outs,
the window runs (AK-1 by the reviewer's own script, by Return and by a click; the
edit after: Length 1 from 30 to 32, word for word) and the whole runs on the final
head: the app's whole crate, the 34 demos, the model's two file tests. Hand back in at
most 250 words, **Can this be merged** first.

For your planning, not to be traded against a cell or a run: v0.34.2 is tagged at
14:00 with what is merged by then (N-167); what is not goes to v0.34.3.
