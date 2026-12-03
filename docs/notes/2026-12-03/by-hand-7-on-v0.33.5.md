# Seventh by-hand session (2026-12-03, 03:08 to 04:09 by the clock), on main at 0cca92ed (v0.33.5, untagged)

Tester: a Claude subagent acting as a designer with ten years of SolidWorks. It could not
write its report file (the tool refused the write), so this is the architect's record of
the report that came as a message: verdict, marks, tables and every finding as the tester
gave them, in fewer words. Its parts are in `by-hand-7/` beside this file (with two
pictures of finding 1); its other pictures and logs are in the session's scratch folder
under `tester7/`. The brief is `rulings/by-hand-7-brief.md`.

**Verdict: No. A SolidWorks user still needs a guide.** The first thing that trips them: a
Revolve's profile drawn beside a centreline away from the origin. A corner clicked onto
the centreline gets no relation to it; change a diameter and the solver moves the axis
instead of the profile, and the shaft silently has a bore down its whole length.

**The tester's marks: 22 of 25 for "it does what it says", 19 of 25 for "it tells the
truth", 16 of 20 for "a SolidWorks user needs no guide".** (21, 21 and 15 the night before.)

## Last night's findings

Six of the eight repaired, two "repaired, but"; N2 and N4 now fully repaired; F7 (a hole
straight on a round face) unchanged, as the changelog says.

- **1, a sketch on a face without a name: repaired.** Fins: after the slot the base's top
  reads "the top of Extrude 1"; a hole cut from a sketch on it (19,675.584 = 19,738.416 -
  20 pi) followed the base from 5 to 8 thick. With the base at 8 the slot divided the top
  in two; a boss on the front piece (+125.664) followed to 6 (21,924.931; 21,924.932 by
  hand). At 5 the pieces join again and the sketch fails: new finding 4. Clevis: the
  mirrored ear reads "the end of Extrude 2, copy 2 of Mirror 1"; a circle snapped to the
  round end's centre is fully constrained; a recess followed base 40 to 46 and ear 20 to
  25 (30,666.661, the hand figure with the lens worked out). Tray: "the inner face of
  Shell 1", sketches followed the wall from 2 to 2.5. A pattern's copy: "the top of
  Extrude 2, copy 3 of Linear Pattern 1", a hole followed the spacing from 25 to 20.
- **2, the chamfer lost on a resize: repaired, but.** The old file's chamfer still fails
  at once (listed as known for old files); picked again it held through 46 to 50
  (32,086.764, the hand figure).
- **3, Up to Next: repaired.** 93,529.607 from Right +30, Right -30 and Front +30;
  93,569.168 over the keyway; at 14 high through the fillet's zone 93,529.466, right.
- **4, the count and what is redundant: repaired.** The ear starts at one degree of
  freedom with the free curves blue; a repeated Tangent, an implied Parallel, an implied
  Horizontal and a Length that adds nothing are each refused in words; the status names
  what can still move.
- **5, Sketch Mirror of points: repaired.** Two points mirrored, one Hole drills four.
- **6, diameters: repaired.** Dimension, a line, the centreline, the label across the
  axis: "Diameter 1 = dia 20 mm"; Measure as in Properties. Not offered to the sketch's
  own horizontal axis.
- **7, words: repaired, but.** "Mid Plane depth 30 mm" is right. But with a chamfer set to
  15 the status said "Hole 1 failed. The features after it are being checked" and the
  rows "Hole 1 (failed)", "Fillet 1 (failed)", before settling on "Chamfer 1 failed and
  is left out" with a good reason. New finding 3.
- **8, picking and names: repaired** (the tool's own panel; a duplicate name refused; the
  datums named; Plane asks; Dimension waits for a second click). The middle of a 2 mm
  side: not tried.
- The ten things reached for: eight are there (a sketch on any face, mirrored points,
  diameters, Select Other, Revolve and Extrude in the sketch, Dimension's second pick,
  Rebuild with Cmd+B, Plane's reference). Not there: an edge added to a Fillet (being
  built), a dimension to a round edge (being built).

## The three parts: all finished, every exact volume the hand figure

- **Stepped shaft.** Revolve 60,946.897; chamfers 60,879.877; groove 60,790.341; cross
  hole 59,889.557; flats 59,154.072: each the hand figure. The groove needed a second
  Revolve body and a Cut of bodies: there is no Revolved Cut. Hard change, first try: the
  axis moved 1.25 mm and the shaft was hollow, 110,064.717 against 110,678.309 (finding
  1). With a Fix and a Coincident added: 110,678.309, 110,608.147, 110,419.651,
  109,291.868, and after the flats were moved by hand 108,556.383 (108,556.384 by hand).
  Intent held for the diameters and the groove; not for the cross hole and the flats,
  because a sketch cannot refer to the shaft's end or shoulders. STEP: 'shaft',
  108,556.383, identical.
- **Angle bracket.** 57,600; 59,475; 61,350; 60,255.218; 58,954.279 (58,954.280 by hand);
  59,046.987 (.988). The gusset's corner had to be Fixed: a sketch on a reference plane
  cannot snap, Convert or dimension to the part. Width 100: 73,485.616, right; gussets 10
  in from each end, holes and slot centred. Wall 55, base 10, gussets 30: 96,165.92, the
  hand figure as modelled (the gussets' tops at 38, intent lost through the Fix). Roll
  Back, a chamfer, Roll Forward: right. A chamfer of 15: a clear failure, the rest built.
  Crash and recovery: right. The three answers on close: right. STEP: 'bracket',
  96,115.921 where the window shows 96,115.92 and the hand figure is 96,115.9203.
- **Tray.** 108,000; 21,312; 23,322.619; 23,096.425; 23,048.425; 22,520.425 (a Linear
  Pattern of 6 by 5 with a second direction of 2 by 20); 22,200.425; 22,440.425: each the
  hand figure. Hard change: 35,726.925, the hand figure; standoffs 8 from the inner
  walls, holes concentric, vents through the floor, rib between the rows, notch in the
  middle. STEP: 'tray', identical.

## Findings, worst first

1. **A silent wrong part: the Revolve's axis moves and leaves a hidden bore.** New
   document, Sketch on Front; a centreline from (-40, 0) to (40, 0); a Line (-20, 0),
   (-20, 10), (20, 10), (20, 0), back to (-20, 0); Dimension the top line to the
   centreline with the label across the axis: dia 20; Revolve: 12,566.371. Edit Sketch,
   Diameter 1 = 30, Finish: Revolve 1 reads 25,132.741, a tube of 30 with a bore of 10,
   where a solid cylinder is 28,274.334. No relation ties the profile to the centreline:
   the corner clicked on it gets no point-on relation, the bottom line no collinear one;
   the solver moved the centreline, not the edited line; nothing warns. Starting the
   profile at the origin does give coincident relations, so the trap is only off the
   origin, where every real shaft starts. Files `axis-drift-before.solid`,
   `axis-drift-after.solid`; pictures `d-section.png`, `d-after-front.png`.
2. **A boss from a "(fixed)" face sketch becomes a part of its own.** In `probe.solid`
   the plate is made approximate with two touching holes; Sketch on Face gives "Sketch 5
   (fixed) ... Parallel to Top, 10 mm from it"; a circle of 6, Extrude 3: a Part 2 of
   84.823 mm3, the status only "Depth 3 mm"; it stays separate after Replace Reference.
   The changelog says "Draw and extrude as usual". The rest works: "(fixed)" is said
   clearly and truly; Replace Reference attached the sketch (at the second try: the
   button had gone the first time) and it then followed the plate from 10 to 12.
3. **The status blames the wrong feature while the part is checked.** Bracket, Chamfer 1
   to 15: "Hole 1 failed. The features after it are being checked", rows "Hole 1
   (failed)" and "Fillet 1 (failed)", then "Chamfer 1 failed and is left out". The claim
   of v0.33.3 does not hold here.
4. **"The top of Extrude 1 is gone" when the face is whole.** The fins' base from 8 to 6
   to 5: the two pieces of the top join again and the sketch on one piece fails and calls
   the face gone; Use Pick repairs it. It should follow the face that is whole again, or
   say that the pieces joined. Both pieces also read the same name in the status.
5. **A sketch cannot refer to the part where a SolidWorks user expects to.** In a sketch
   on a reference plane Convert does nothing, a corner does not snap to the part and
   Dimension cannot pick an edge of the part. A round edge seen edge on (the shaft's end
   and shoulders) cannot be dimensioned to. A distance to the sketch's own horizontal
   axis cannot be a diameter. No number was wrong; intent was lost three times.
6. **No Revolved Cut.** A Revolve of a sketch makes a new part; the groove needed a Cut
   of bodies.
7. Minor: Fix does not work command first; Undo inside Edit Sketch goes past the
   sketch's own edits into "Undo creation of Revolve 1" while the sketch is open (Redo
   put it all back); the slot's volume shows .279 against .2800 by hand, and the
   bracket's STEP reads .921 against .920; Hole cannot be pressed in an open sketch; a
   blind Hole has no drill point. From driving the app by script, not findings of the
   product: the remote `quit` closed a recovered, unsaved document without asking and
   removed its recovery copy (the window's close asks properly).

## The claims of the top four changelog entries

Works: all of v0.33.5 but two; all of v0.33.4 that was tried; all of v0.33.3 but one; all
of v0.33.2 that was tried; and the five things the last visit did not reach (Sketch
Fillet, Convert and Offset pressed first; From two edges, 95,919.571; Measure; Section; a
Dimension between two edges of the part). **Does not:** "Draw and extrude as usual" on a
fixed sketch (finding 2); "the status no longer says a feature failed while it is being
checked" (finding 3); and the words when two pieces join again are false (finding 4). Not
tried: a sketch on a changed part starting from its earlier shape; a corner winning a
click only close to it; a distance from Origin to a support edge; a Hole repeated with
features after it; Rib, Sweep and Loft pressed in the sketch.

## Reached for and not found, most costly first

1. A coincident relation when a profile's corner is clicked onto a centreline (twice; a
   wrong part).
2. Revolved Cut (once; slowed).
3. Convert, snap or a dimension to the part's edges in a sketch on a plane (twice; intent
   lost).
4. A dimension to a round edge seen edge on, the shaft's end (twice; intent lost).
5. Fix pressed first (once; surprised).
6. A diameter to the sketch's own axis (once). 7. Hole pressed in the sketch (once).
8. Merge Result for a boss from a fixed sketch (once). 9. A drill point (once, noticed).

## What worked well enough that a SolidWorks user would not notice it

Typed sizes; diameters across a centreline; Chamfer, Fillet, Shell, Mirror and patterns
command first with "Under the pointer"; Select Other; Sketch Mirror of points and curves;
a Linear Pattern with a second direction; holes at points snapped to rim centres; Up to
Next; a Plane from a face; Mid Plane; Roll Back and Forward; Undo and Redo; crash
recovery; the three answers on close; clear refusals; every exact volume right to 0.001
and the STEP names kept.

## Not reached

Rib, Sweep and Loft pressed in the sketch; a Hole repeated with features after it; the
middle of a 2 mm side; a sketch on a changed part; Cmd+Q on a hidden window. The session
took 61 of its 100 minutes. The tester's own slips: a field typed into the wrong index
renamed a row (undone); an undimensioned width collapsed once (undone).
