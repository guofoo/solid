#!/usr/bin/env python3
"""The tag's edits to CHANGELOG.md and README.md for v0.34.2 (not the grade: that follows a
by-hand session on the tagged build). Prepared on 2026-12-07 while the tag waited for the owner.

  python3 tag-v0.34.2.py <repo root> <out dir>    # writes <out dir>/CHANGELOG.md and README.md

It never writes into the repository: the two files are read from <repo root> and the edited
copies written to <out dir>; they are copied over by hand at the tag.
"""
import sys

root, out = sys.argv[1], sys.argv[2]


def once(s, old, new):
    assert s.count(old) == 1, (s.count(old), old[:60])
    return s.replace(old, new)


c = open(root + "/CHANGELOG.md").read()

c = once(c, "## v0.34.2: repairs (in work, not tagged)\n", "## v0.34.2: repairs (2026-12-07)\n")

c = once(
    c,
    """The repairs that missed v0.34.1's cut, and the worst finding of the tenth by-hand session
(decision N-133). No new command. Each piece below was read and run on its branch by an
engineer who did not write it before it merged (decision N-101).
""",
    """The repairs that missed v0.34.1's cut, most of them in the sketcher. No new command. Each
piece below was read and run on its branch by an engineer who did not write it before it
merged (decision N-101).

**The worst finding of the tenth by-hand session, a sketch that calls an edge of the part
"gone", is not repaired in this release.** Its repair was read six times, and the sixth read
was not finished when the release's box closed (decisions N-167, N-179 and N-183). It is the
first of the known problems at the end of this entry and it leads v0.34.3.

The release check on the tagged tree's program (`bd3727bd`), alone on the machine: 34 demo
scripts, each judged by its exit status and its last line; 2500 tests passed and none failed
(8 ignored); v0.34's demo four more times; the solver comparison (828 passed); the table of
volumes (39 bodies as recorded). The last piece below (`close1`) merged on a read that is
not clean of one fault: that fault is listed in the piece, `main` had it to the last digit
of the saved file, and where the two differ in the twenty chains its reviewer played on
both, `main` is the one that moves a corner without a word or leaves a wrong part
(decision N-182).
""",
)

c = once(
    c,
    """  named with the value typed, and no corner moves by more than reads as nothing (less than
  0.0005 mm); that holds where (b), (c) or (d) answers, and (a) is the exception (AK-3, below).
""",
    """  named with the value typed, and no corner moves by more than reads as nothing (less than
  0.0005 mm) but the last corner under (b), whose move is said; that holds where (b), (c) or
  (d) answers, and (a) is the exception (AK-3, below).
""",
)

known = """**Known problems of the release as a whole** (beside those each piece above lists; v0.34.1's
stand unless a piece above says it repaired one)

- **Built and read, and not in this release** (the box closed; each leads v0.34.3):
  - *A sketch calls an edge of the part "gone" that is on the screen* (v0.34.1's first known
    problem, the tenth by-hand session's worst finding) stands as v0.34.1 lists it. The
    twelfth by-hand session met it on a plain change of a dimension as well: on a bracket,
    Length 1 of the first sketch from 50 to 60 fails a sketch and a Fillet with "Extrude 1
    edge (Line 4 / Line 5) is gone" while the corner is on the screen; back to 50, or three
    Undos, builds everything again. And where a hole is deleted, or a feature that cut an edge is
    moved away, a Fillet or a Chamfer on that edge takes the edge as it now stands and says
    nothing (decision N-158). The repair (`refgone`, then `refgone2`) says so in the row and in
    the Edges panel: on its branch the reviewer's part goes from 25 mm to 65 mm of fillet
    with the words "65 mm now". Not measured on this build.
  - *A close within a millionth of a millimetre of square, on a last side typed with Alt*,
    moves corners by thousandths of a millimetre without a word: the last known problem of
    the piece above (`close1`). The repair keeps a closing side's direction only where the
    solve moved nothing that reads (`close2`, decision N-182); it was started and is not
    built.
  - *The small repairs of the tenth and twelfth by-hand sessions* (`smalls1`), read twice
    and not clean on one finding (decision N-178). So, as before: a finished sketch that is
    healthy reads "Press Use Pick, then click the new flat face" with a Use Pick button;
    the Corners field of a picked outline can show a number with all its digits
    ("60,0.000000000000000024000478382742...").
  - *A curve deleted and drawn again is a new curve* to everything that named the old one
    (`redraw1`, decision N-155): not started.
- **From the twelfth by-hand session** (2026-12-06, on the build before this release's
  last sketch pieces; none of these is repaired by a piece above):
  - No Midpoint is inferred while drawing: a centreline's end clicked on the middle of a
    side is told "The point goes on Line 4, at (0, 30)" and gets a Point on; the Midpoint
    is added by hand after.
  - A sketch point cannot be made Coincident with an edge of the part ("No sketch curve or
    point here"), though the Line tool snaps to the same edge.
  - A drag in the Line tool orbits the view ("Orbited view"), where SolidWorks draws a
    line.
  - Arc pressed in the middle of a chain reads "Arc: click the end", with no preview and no
    word of tangency until the end is clicked; the arc is then made tangent by itself.
  - "1e6" typed as a size makes a segment 1 km long without a question.
  - A radius typed on an arc that is free along an axis can throw the arc far (64.6 mm on
    the designer's link) without a word.
  - "... moved N mm to make room for X. Fix it to hold it." is said in fully constrained
    sketches where the move is what the sketch's own relations ask for.
  - While a heavy sketch's close is being solved ("Solving sketch") it cannot be
    cancelled; a row pressed meanwhile is held and done afterwards, and the chain's own
    receipt is then not shown (seen before `solver1`; not tried again on this build).
- **Undo steps through a visit to a sketch one sketch edit at a time**; there is no one
  Undo for the whole visit.
- **Not made by hand on the window for this release:** a Mirror, a Circular Pattern, the
  Hole wizard's Hole and a radial Hole after `status1` (the path they share with a Linear
  Pattern and a Hole at points, which were made, was read); a pattern whose count is said
  while its exact body is still being built.
- **The tagged build has not been used by hand.** The grade is given after a by-hand
  session on it and added to this entry.

"""
c = once(c, "## v0.34.1: repairs only (2026-12-06)\n", known + "## v0.34.1: repairs only (2026-12-06)\n")
open(out + "/CHANGELOG.md", "w").write(c)

r = open(root + "/README.md").read()
r = once(
    r,
    "**Status (2026-12-06): v0.34.1 is the newest tag: repairs only, for the faults of v0.34 that lost work or built a wrong part.** A tool's picks are no longer what Delete takes,",
    "**Status (2026-12-07): v0.34.2 is the newest tag: repairs, most of them in the sketcher.** Lines drawn square stay square, typed or clicked, and the words beside the pointer say what the next click will do; a chain closed on its first corner is squared only where that moves nothing unsaid, and a typed length gives way to the close, so the part does not turn into another at its first edit; what two relations put at one place is stored as one; the status bar says every failure wherever it stands; the designer's link and lever go to STEP and read back. `v0.34.1` (2026-12-06) was repairs only, for the faults of v0.34 that lost work or built a wrong part: a tool's picks are no longer what Delete takes,",
)
r = once(
    r,
    'first, that a sketch can call an edge of the part "gone" after a line of another sketch is redrawn,',
    'first, that a sketch can still call an edge of the part "gone" after a line of another sketch is redrawn or a dimension is changed (its repair missed v0.34.2\'s cut),',
)
open(out + "/README.md", "w").write(r)
print("written to", out)
