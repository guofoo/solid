# Brief: `arc1`, Arc pressed in a Line chain is tangent to the chain

From the architect, 2026-12-11. Decision N-188 (in `docs/DECISIONS.md` on `main`). A repair
for v0.34.4. Read `AGENTS.md` first.

## What the designer met (the thirteenth by-hand session, on v0.34.2 as tagged)

Report: `docs/notes/2026-12-11/by-hand-13-report.md`, finding 1, and the first line of its
ranked list ("what I reached for and did not find"). The steps, on a new sketch on Front:
Line; click (0,0); click (30,0); press Arc; click (30,20): the cue says "Arc: click a
point on the arc"; click (45,10): "Arc radius 10.833 mm"; Escape. The relations are
"Horizontal: Line 1 | Coincident: Point 1, Origin". **A three-point arc, and no Tangent.**
A link's outline cost the designer three Tangents and a radius added by hand.

v0.34.2's changelog lists, from the twelfth session (on a build of 2026-12-06 or 07):
"Arc pressed in the middle of a chain reads "Arc: click the end", with no preview and no
word of tangency until the end is clicked; the arc is then made tangent by itself." The
thirteenth session found that false on the tagged build. So either the behaviour changed
between those builds, or the twelfth session's arc happened to be tangent.

## First: what changed, by runs (no repair before it)

Replay the steps on the hidden window, on three builds: `v0.34.1` (the tag), the tag
`v0.34.2`, and your branch. (A frozen build of v0.34.2 is at
`/private/tmp/claude-501/s/283008210176/scratchpad/main-bin-v0.34.2/`; build v0.34.1 in a
private copy with a target of its own if you need it.) Write down, before you change
anything: what Arc pressed in a chain did on each (the cue, the clicks it asks, the
relations it adds), and, if it changed, the commit that changed it and what that commit
was for. If a tangent arc was made on v0.34.1 and lost since, say which test should have
held it and did not.

## What it must do (the rulings)

1. **Arc pressed while a Line chain has a last side** starts an arc at the chain's last
   end, **tangent to that side**: the cue says so before any click ("Arc tangent to
   Line N: click its end"), one click (or a typed radius and angle, if the tool takes
   typed sizes today) ends it, a Tangent between the side and the arc and the join of
   the two at the shared point are added with it, and the receipt says both. The chain
   goes on from the arc's end: the next click draws a line from there, as the Line tool
   was doing. This is what a SolidWorks user means by an arc in a chain.
2. **After an arc in a chain, Arc pressed again** is tangent to the arc the same way.
3. **Arc with no chain in progress** stays what it is today (the three-point arc),
   and its cue says which it is.
4. **Where the tangent arc to the clicked end does not exist or is degenerate** (the end
   on the side's own line ahead of it: a straight line; behind it: a half turn or more),
   the cue says what will be made before the click and the click makes that or nothing,
   in words; never an arc that is not tangent under a cue that says tangent.
5. **Thin first, and said:** no preview of the arc before its end is asked for here (it
   is listed as a known problem and stays one, in true words); Undo takes the arc and its
   relations as the Line tool's sides are taken today.

## The cells (a repair is done when its test fails with the repair taken out)

- A table through the window's click path: the last side at each of the eight compass
  directions and two odd angles, the arc's end in each quadrant about the chain's end and
  on the degenerate lines of ruling 4, by a click and after a snap onto an existing
  point: the saved arc's centre, radius and ends against a hand figure (the tangent arc
  through two points with a given start direction is one circle: work it), the Tangent
  and the join in the saved relations, the cue's words before the click, the receipt
  after it.
- The designer's link outline as one test: two lines and two tangent arcs closed into
  one outline with no relation added by hand, extruded, its volume against a hand
  figure.
- The ruling taken out (Arc in a chain back to three points) fails the table.

## Where, and the rules

Your worktree and branch are given in your prompt, with the rules that are not
negotiable. The sketch tools are under `app/src/sketch_tools/`; UI code reaches geometry
only through `engine`. Another branch in review (`close2`) changes
`app/src/sketch_tools/relations.rs` (the close of a chain) and `close_tests.rs`: stay out
of the close's functions. A chain that an arc ends on its first corner is a close: it
must go through the close's rule as it stands, and you say in your report what it does
there.

## Hand back

At most 250 words, **Can this be merged** first; what changed between the builds, as you
found it; the commits; the cells and what they fail without; the designer's steps now
(cue, receipt, relations, the link's volume); the runs with counts and the head each ran
on (the app's whole crate, the model's two file tests, the 34 demos); the changelog piece
under v0.34.4, with the known problem's sentence on the arc made true; what you did not
run; what is open.
