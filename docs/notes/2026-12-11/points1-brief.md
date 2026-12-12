# Brief: `points1`, two sketch points at one place can be joined

From the architect, 2026-12-11. Decision N-188 (in `docs/DECISIONS.md` on `main`). A repair
for v0.34.4. Read `AGENTS.md` first.

## What the designer met (the thirteenth by-hand session, on v0.34.2 as tagged)

Report: `docs/notes/2026-12-11/by-hand-13-report.md`, finding 2. The steps, on a new
sketch on Front:

1. Line: click (-60,-40), (-30,-40), (-30,-20); Escape.
2. Line from (-60,-40); type `36.0555 33.69`; Return. The end lands on (-30,-20) to the
   eye (0.0001 mm off by arithmetic) and is not joined: the sketch says "open at 4 points".
3. Coincident; click (-30,-20): "Selected Point 11 ..."; click the same place again:
   **"No outline selected. Click a point or a curve for the Coincident relation."**

The designer found no way to join the two ends. v0.34.2's changelog says of `sketch9`:
"the Coincident tool's second click where two points lie at one place takes the one not
yet picked, the origin included (it said "No outline selected")", held by 1,440 cells.
And it lists as known: "Two ends made Coincident where they lie at one place (a typed end
on another outline's open end) leave the outline open: closing it needs the sketch to
merge the two points into one, every curve and relation taking the one kept (review AF's
F3)."

## First: the cause, by a run (no repair before it)

Replay the steps on the hidden window on your branch's build. Then find out, and write
down in your report before you change anything:

- Why does `sketch9`'s repair not take the other point here? (My guess, to be tested and
  not believed: it looks for points at exactly one place, and a typed end is a hair off.
  The 1,440 cells are made from clicks, and a click snaps onto the point exactly.)
- What does a *clicked* end on that same point do (it joins: how, in the document: one
  point shared, or two with a relation)?
- With the two ends made Coincident by any means the code allows (a test may make the
  relation directly), is the outline open or closed, and what does an Extrude of it do?

## What it must do (the rulings)

1. **The Coincident tool's second click takes, among the points within the pick's reach
   of the click, the nearest one not yet picked.** "At one place" is what the pick
   reaches, not equality of coordinates. The words "No outline selected" are never said
   of a click that is on a point.
2. **A typed end that lands within what reads as nothing (0.0005 mm) of an existing point
   that a click there would have joined is joined to it, exactly as that click would
   be**, and the receipt says so and says the length and the angle the side then has, to
   the digits it shows them (the same rule by which a typed length gives way to a close:
   N-168, N-177). A typed end further off than that is left where it was typed, unjoined,
   and nothing is said of a join.
3. **Two ends that are Coincident close the outline.** After ruling 1's second click
   (and wherever else two ends of open outlines are made Coincident), the outline they
   complete is closed: "open at N points" counts them joined, the outline can be
   extruded, and the volume is right by a hand figure. **Before you build this one, send
   your reading to the architect in your report's first section if it needs more than
   the outline's detection following a Coincident between two ends** (for instance a
   merge of the two points into one, every curve and relation taking the one kept): say
   what it would touch and what it would cost, build rulings 1 and 2 with their cells,
   and hand back with "ruling 3: a ruling is needed". Do not build a merge of points
   unasked.

## The cells (a repair is done when its test fails with the repair taken out)

- The table that holds `sketch9`'s repair gains **typed ends**: for each tool that draws
  from a typed length and angle, an end typed onto an existing point at distances of 0,
  0.0001, 0.0004, 0.0006 and 0.01 mm from it, on the origin, on an outline's open end, on
  an outline's corner, on a corner of the part: what is joined, what the receipt says,
  what the Coincident tool's two clicks then do. Generated from the lists that define the
  class (the tools, the kinds of point), asserting on what was built: the saved file's
  points and relations, and for ruling 3 a built volume against a hand figure.
- The designer's own steps as one test through the window's click path, ending in an
  Extrude of the closed outline.
- Each ruling taken out separately fails its cells (show the runs).

## Where, and the rules

Your worktree and branch are given in your prompt, with the rules that are not
negotiable. The sketch tools are under `app/src/sketch_tools/`; UI code reaches geometry
only through `engine`. Another branch in review (`close2`) changes
`app/src/sketch_tools/relations.rs` (the close of a chain) and `close_tests.rs`: stay out
of the close's functions, and say in your report if you had to touch that file.

## Hand back

At most 250 words, **Can this be merged** first; the cause as you found it; the commits;
each ruling with its cells and what they fail without; ruling 3 built or handed back; the
runs with counts and the head each ran on (the app's whole crate, the model's two file
tests, the 34 demos); the changelog piece under v0.34.4 (open that section above v0.34.3's
if it is not there); what you did not run; what is open.
