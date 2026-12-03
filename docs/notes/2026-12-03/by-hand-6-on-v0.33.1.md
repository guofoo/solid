# Sixth by-hand session (2026-12-03, 00:18 to 01:11 by the clock), on main at 197654d (v0.33.1, untagged)

Tester: a Claude subagent acting as a designer with ten years of SolidWorks. It could not
write its report file (the tool refused the write), so this is the architect's record of
the report that came as a message: verdict, marks, tables and every finding as the tester
gave them, in fewer words. Its parts are in `by-hand-6/` beside this file; its pictures and
logs are in the session's scratch folder under `tester6/`. The brief is
`rulings/by-hand-6-brief.md`. Load average during the session: 5 to 22.

**Verdict: No. A SolidWorks user still needs a guide.** The first thing that trips them:
Sketch on Face, on a face that has lost its lasting name after a cut or a Mirror, silently
sketches on the base plane through the origin.

**The tester's marks: 21 of 25 for "it does what it says", 21 of 25 for "it tells the
truth", 15 of 20 for "a SolidWorks user needs no guide".**

## Yesterday's twenty items

17 repaired, 3 "repaired, but", none unrepaired; the one that could not be checked last
time (F8) is repaired.

- Repaired: N1 (no feature was dropped all session: a cut on the old cap made Cut 3 at
  once, a Mirror on the old cover made Mirror 3), N3 (a typed chain gets Horizontal and
  Vertical relations and its closing segment no dimensions; Length 4 from 30 to 40 was
  accepted), N5 ("Revolve needs an axis...", Vertical axis offered first), N6 (a plane at
  Right -30 enters at -X only), N8 (the origin under its "10" label was picked), N9 (zoom
  at the pointer; each notch zooms little), N10, N11 ("Extrude 1 was not deleted: Union 1
  is built on it. Press Shift+Delete..."), N12 ("Fit to view when the part is shown"), N13
  (nothing left in the data folder after crash, Do Not Save, Save, or Save and Quit), N14
  (a circle of 30 and rectangles "6 7.8", "2 26", "80 50" each became dimensions), F3, F6,
  F8 (a sketch on the Front plane with Extrude Cut found the fins by itself), F10 (a copy
  picked gives Edit Sketch Row; 9 to 12 worked), F12, F14.
- Repaired, but: **N2** (the old knob reads exact, 21,954.235; but on the new hub a radial
  M5 with Up to Next from a plane at Right +30 is refused falsely: finding 3). **N4** (a
  point and a Ring of 6 make six points and one Hole drills them all; 6 to 8 and the pitch
  circle 34 to 42 held; but Sketch Mirror refuses points: finding 5). **F7** (a hole on a
  round face works, and still takes a plane, a sketch, a point and Hole).
- Of the ten things reached for last time: a ring of points, typed lines that do not
  over-define, the pick under a label, zoom at the pointer, Revolve asking for its axis,
  Horizontal and Vertical between two points, and Mid Plane are there and would be found.
  Rebuild is only in the menu of a row whose build was given up. The Hole Wizard straight
  on a cylinder, and Delete with children, are not there.

## The three parts: all finished, every volume equal to the hand figure

- **Flanged hub.** Step by step, expected and shown: Revolve 98,763.819; six counterbores
  94,229.596; keyway 93,521.094; fillet 93,802.273; chamfers 93,703.216 (shown .215); the
  M5 hole 93,529.607. Hard changes (flange 110, pitch circle 84, eight holes, hub 40 high,
  bore 25): 127,220.222, the hand figure. To keep diameters as intent two chain lengths
  were deleted and radii dimensioned from the axis; the keyway, dimensioned from the centre
  because a support edge can only be straight, was set by hand (12.8 to 15.3). While the
  keyway was 0.3 deep a chamfer went approximate and the Hole failed, both honestly, and
  both recovered. Roll Back, a chamfer added, Roll Forward: right. A chamfer of 20: a clear
  failure, the stock passed on; Undo, Redo, Undo clean. Crash: "Recover hub.solid ...
  (00:36:41)", local time, and the recovered volume right. Close: all three answers right.
  STEP: `MANIFOLD_SOLID_BREP('hub')`, read back as "hub" at 126,834.985 (126,834.984 by
  hand).
- **Finned block.** 12,000; 21,360; 19,920; 19,738.416: all matched. The base's top had
  lost its name after the cut, so the corner holes were made from the bottom face. Hard
  changes (base 80, twelve fins, the seed moved by hand to 3.25, fins 30 high):
  31,658.416, the hand figure; the row centred, the slot stopping at the base, the holes 4
  from the edges. A value typed, another typed at once, Delete and Save took effect in
  that order. Save and Quit pressed at once, twice: both saves landed. STEP: 'fins',
  31,658.416.
- **Clevis.** 14,400; 22,027.433; 29,654.867; 27,845.309; 26,109.265; 26,225.150;
  26,185.357: all matched. Sketch on Face on the ear fell back to Right (YZ), so the pin's
  point was placed at an absolute 32. Two Fillet features, because the hidden inside edge
  took four tries. Hard changes (base 46 wide and 16 thick, ears 45 above the base, pin
  16): the chamfer failed ("no longer at the stored point") and needed Use Pick; the pin's
  point was moved by hand from 32 to 46; the ear's outline had drifted to 953.422 mm2 and
  its missing tangency was added; then 36,990.888, the hand figure. Intent held only with
  three repairs by hand. STEP: 'clevis', 36,990.888.

## Findings, worst first

1. **A sketch lands silently in a wrong place.** Sketch on Face on a face without a lasting
   name makes the sketch on Top (XZ) at y = 0 or Right (YZ) at x = 0. Fins: open
   `fins-v1.solid`, Top, click the base's top near a corner ("Selected flat face on Cut
   1"), Sketch on Face: the panel says "Top (XZ)" and the toolbar "Part references need an
   exact support body", though the body is exact. Clevis: `clevis-v1.solid`, Right, click
   the ear's face ("flat face on Mirror 1"): the sketch is on "Right (YZ)". With Roll Back
   to before Cut 1 the same face is "the top of Extrude 1" and Sketch on Face works. It
   should sketch on the face itself, or refuse in words. It concerns a Cut (Mid Plane) and
   a Mirror.
2. **Intent lost.** An edge picked on such a face is lost at the next resize: the clevis's
   Chamfer 1 on the rim "edge on Fillet 2" failed after the base went from 40 to 46.
3. **Up to Next refused falsely.** `hub-tapped-utn-fail.solid`: Plane 1 = Right 30, Sketch
   4's point at (0, 25), Hole 2 Tapped M5, Up to Next: "Up to Next meets the curved face
   (the side of Revolve 1 along Line 6) again before the whole profile clears the curved
   face (... Line 4). Choose Blind or Up to Face." With the plane at -30, at Front +30 or
   Front -30 it builds exact; Blind 15 from +30 reads 93,529.607, which is right.
4. **The count of degrees of freedom cannot be trusted.** The clevis's ear had a Tangent to
   one side only and read 1 degree of freedom. After Extrude 1's depth went from 12 to 16
   its outline's area went from 953.429 to 953.422 and each ear lost 0.06 mm3. The same
   Tangent added again was accepted ("already implied") and the sketch then read "Fully
   constrained". A Length on the left line was then accepted ("Dimension added. Sketch 2
   is fully constrained"), against what v0.33.1 says.
5. **Sketch Mirror refuses a free-standing point**, though Ring and Row now copy them.
6. **A typed profile for a Revolve keeps segment lengths, not diameters**: changing the
   bore moves the flange's outside. There is no diameter dimension across a centreline.
7. Minor, words that mislead: after Redo of a failed chamfer the status reads "Hole 1
   failed. 2 features wait for it" while the rows read "(checking)", then settles; "The
   rest of Hole 2 is built without it"; typing the depth of a Mid Plane cut says "Blind
   depth 4 mm" while End stays Mid Plane.
8. Minor, picking and naming: with Fillet or Chamfer pressed first, the panel shows the
   fields of the feature that was selected before; the middle of a 2 mm side picks a
   corner; two rows may both be named "Hole 1"; the origin is "Point 7" in one dimension
   and "Origin" in another; Plane pressed with nothing selected makes Plane 1 from Top at
   0 at once; a plain click with Dimension on a line dimensions its length at once.

## The claims of the top six changelog entries

Works: all of v0.33.1 but one; in v0.33 Trim, Horizontal and Vertical command first,
Coincident and Tangent at the second pick, Row and Ring, Fillet, Chamfer, Mirror and
Extrude Cut command first, Revolve's axis list, Hole on a face or a sketch, Escape and
Undo, Mid Plane; in v0.32.2 actions held during a solve and run in order, Save and Quit
while working, Fit; in v0.32.1 every bullet tried; in v0.32 a Hole from a point on a plane
into a round face and the Depth list; in v0.31.3 a clicked dimension with no noise.
**Does not:** "a redundant dimension is always refused" (finding 4); Sketch Mirror with
points (finding 5); Up to Next from Right +30 (finding 3). Not tried: Sketch Fillet,
Convert and Offset command first; a Linear Pattern's second direction; patterns, Rib and
Shell command first; a Dimension between two support edges; Rebuild (no build was given
up); touching holes.

## Reached for and not found, most costly first

1. A sketch on any face after a cut or a mirror (3 times; slowed, and cost design intent).
2. Sketch Mirror of hole points (once; four points and eight dimensions instead).
3. A diameter, or a doubled dimension, on a Revolve's profile (once; slowed).
4. Select Other, or a reliable pick of a hidden inside edge (once, about six minutes).
5. Revolve and Extrude available while still in the sketch (3 times; surprised).
6. Adding an edge to an existing Fillet (once; surprised).
7. A Dimension that waits for a second pick (twice; slowed a little).
8. Rebuild always in the menu (never needed; surprised).
9. A Plane command that asks for its reference first (once; surprised).
10. A dimension to a round support edge, for the keyway's depth from the bore (once).

## What worked well enough that a SolidWorks user would not notice it

Every exact volume equal to the hand figure to 0.001 on three parts and their hard changes,
and three STEP round trips identical and named after the part; typed chains with
Horizontal and Vertical, typed sizes as dimensions, a Ring and a Row of points and editing
them afterwards; Revolve asking for its axis and a hole drilling from the plane's side;
Fillet, Chamfer, Mirror and Revolve command first; Mid Plane; Roll Back, insert, Roll
Forward; Undo and Redo; the three answers on close; crash recovery; Save and Quit pressed
at once; clear refusals (an angle of 0 or 400, a ring of 0, 1 or 300, Delete of a used
sketch or plane, a chamfer too large); "0.05in + 0.23mm" in a size field giving 1.5.

## Not reached

Sketch Fillet, Convert and Offset command first; a Linear Pattern's second direction; From
two edges, Measure and Section; the refusal of a counterbore on a round entry; Rib;
touching holes; a Dimension between two support edges; a double-click on a label; about
six of the ten minutes of trying to confuse it. The session took 53 of its 100 minutes.
The tester's own slips: two field entries went into the wrong panel (a depth became 30 for
a moment and was undone; a rename landed on a throw-away copy).
