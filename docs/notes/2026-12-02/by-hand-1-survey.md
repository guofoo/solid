# By-hand session 1: a survey of what is missing (2026-12-02, about 01:40 to 02:20)

A Claude tester (Opus) acting as a mechanical designer with ten years of SolidWorks built
three ordinary parts from a description, on v0.14.5 and, after the architect's mistake
replaced the binary under them at 02:18, again from scratch on v0.19. Findings only. This file
is the architect's record of the report, which was delivered as a message; the pictures and
parts it names were in the session's temporary folder (`scratchpad/survey/`) and may no longer
exist.

**First sentence of the report:** yes, a SolidWorks user could build these three parts today;
what stops them first is that nothing can be placed relative to the part: no reference
planes, no sketch relations or dimensions to model edges, no Through All or Up to Next. Every
position is a coordinate worked out by hand.

## The parts

| Part | Result | Volume expected / shown |
| --- | --- | --- |
| Pipe flange (disc 120 x 12, hub 60 x 30, bore 40, six holes of 9 on a 95 circle, chamfer, fillet, O-ring groove) | Finished on both builds | 161,879.4 / 161,879.379, exact |
| Angle bracket (base 80 x 60 x 6, wall 60 high, fillet 5, two gussets, two slots, two wall holes) | Finished on both builds; the gussets were separate bodies, moved, mirrored and joined | 57,058.4 / 57,058.398, exact |
| Enclosure (box 100 x 70 x 40, corners rounded 6, shell 2, four bosses with holes, five vents, a notch, a chamfer) | Finished on both builds, approximate from the Shell onward | 43,626.7 / "about 43,618" |

## What I reached for and did not find, most costly first

1. **Sketch relations and dimensions to model geometry** (Convert Entities, Smart Dimension to
   an edge, coincident or concentric with an edge): wanted about 8 times; slowed every time.
2. **Reference planes and extrude "from offset"**: 2 or 3 times; slowed; four extra steps for
   the gussets, which then did not follow the part.
3. **Through All / Up to Next / Up to Surface on Extrude Cut**: 4 times; slowed, and gave a
   wrong part without a word (finding 2). The depth is on the hidden tool row and defaults to
   10 mm.
4. **Hole Wizard placed by dimensions from edges**, with counterbore and tapped options: 4
   times. Hole X and Y are measured from the middle of the face's extent. On v0.19 typing X
   before Y was refused while Y was still at the click.
5. **Rib**: once (two gussets).
6. **Sketch linear pattern and sketch mirror**: 3 times.
7. **Centre rectangle, Midpoint and Symmetric relations**: 2 times.
8. **An exact Shell of a rounded box**: once, but it costs every later feature (finding 3).
9. **Diameter dimension, circle by diameter**: about 6 times; a surprise. Sums in fields
   ("120/2") made it painless on v0.19.
10. **Offset Entities**: once.
11. **Mirror plane picked from a face; Mirror Features with the plane chosen first**: 3 times.
12. **A flat chronological feature tree, a rollback bar, double-click a feature to show its
    dimensions, right-click menus**: every part; a surprise.
13. **Measure from a hole's axis or centre; edge-to-edge distance**: 2 times; positions were
    checked from the STL.
14. **Confirm Delete listing child features**: once.
15. **Mass with a material and density**: a surprise.

## v0.19's three new items

- Parallel standard views: work as a SolidWorks user expects; sections now read correctly.
- Units and sums in fields: work (`40mm`, `120/2`, `75/2+3/2`, `2*20`).
- Linear Pattern along an edge: works on an exact body; refused on the approximate enclosure.

## Findings that stop, mislead or are wrong, worst first

1. **Use Pick on a failed Hole puts the hole where you clicked, not in its place, and says
   nothing (v0.19).** Flange: click the hub's outer face, Delete (the hub goes, Hole 1 fails);
   select Hole 1, click the disc's top, Use Pick: the bore lands at X -1.688, Y 1.688, not on
   the axis. The promised status never showed.
2. **A fixed cut depth turns through-cuts into blind pockets without a word (both builds).**
   Enclosure: Shell thickness 2 to 3: the vents and the notch stay 2 deep.
3. **Shelling a rounded box is approximate** ("shelling a composite body uses triangles"), with
   sketch-fillet and feature-fillet corners alike; every later feature reads "about"; the STL
   says "mesh fallback"; a pattern along an edge is refused.
4. **A Delete that breaks child features gives no warning and does not say what it removed
   (v0.19).** Only "Hole 1 failed. 5 features wait for it".
5. (v0.14.5 only) Mirror of a Hole defaulted to the Right plane with Whole body ticked.
6. (v0.14.5 only) Shift-clicking the face just sketched on deselects the body.

Minor: a panel heading read "Position in Chamfer 1" with Circular Pattern 1 selected.

## The check of v0.14.5's Delete and Use Pick, on v0.19

Delete on the hub face removed the hub and kept the part, without explaining the cascade; on
the base feature's face it was refused with words; on a patterned hole's wall it said to use
the tree; on a fillet and on a groove's edge it was correct. Every Undo restored the part
exactly.

## Where it went

The ranked list became the next batch (decision N-055): v0.20 (mirror across a face, pattern
about an axis, Measure, mass), v0.21 (an exact Shell), v0.22 (sketches that refer to the
part), v0.23 (Through All and Up to), v0.24 (reference planes), v0.25 (sketch tools), v0.26
(hole kinds and ribs), v0.27 (STEP import), v0.28 (the tree). Finding 1 was repaired in v0.22,
finding 4 in v0.16's merge round.
