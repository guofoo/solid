# Third by-hand session (2026-12-02, about 09:55 to 10:40), on main at 9ade55d (v0.30.4, untagged)

Tester: a subagent acting as a designer with ten years of SolidWorks. Pictures are in
`/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/tester3/pics/`;
the parts (flange.solid, bracket.solid, enclosure.solid, repro.solid) in the folder above it.

**Verdict: No, not without a guide.** The tester's own marks: 15 of 25 for "it does what it
says", 10 of 20 for "a SolidWorks user needs no guide".

What held: the flange finished exact (156,043.557 mm3) and kept its intent through three
hard changes; the enclosure finished exact (43,730.241), exported to STEP and came back
identical, and a hole drilled in the imported part was right; every exact volume matched a
hand calculation to 0.001 mm3; open-and-redraw of an outline, Trim, a failed feature passing
its stock on, Roll Back and insert, Reverse Direction, Delete by a clicked face, undo and
redo, save and reopen, and crash recovery all worked.

## Findings, worst first (the tester's numbering)

1. **A Rib over a filleted inside corner is approximate, and that blocks the part.** L profile
   60/6/60/6 on Front, Extrude 80 "Both sides"; Fillet 5 on the inside corner; Plane -10 from
   the end face; on it a line (6,36) to (36,6); Rib 6. Panel: "about 57,819 mm3 ...
   approximate: a curved Rib contact requires a tessellated section". Then
   `solid --export-step` refuses the part ("No exact bodies to export"), Sketch on Face on
   the base says "Part references need an exact support body" (b13.png), and Hole From two
   edges says "Two edge distances need an exact support body".
2. **A sketch dimensioned to part edges fails when the part grows.** In that bracket, rolled
   back to before Rib 1: sketch on the base's top face; a Slot (Size 9); radius 4.5, length
   20, point to edge 23, end edge to arc centre 20; a Centreline on the horizontal axis; Sketch
   Mirror of the four slot curves; Extrude Cut Through All; Roll Forward; Extrude 1 Depth 80
   to 120: "Sketch 3 ... cannot follow its part references ... exceeds the absolute tolerance
   of 0.000001 mm", the cut waits, the slots are gone. 84 works; 90 and 100 fail. Edit Sketch
   shows the referenced edges at their old places (b30.png). A minimal case (a circle with
   the same edge dimensions and a mirror on a plain plate) does not fail. See finding 8,
   which may be its cause.
3. **A Hole placed with Centre does not stay centred.** Enclosure: Hole on a boss's top,
   Tapped M3, 12 deep, Centre (X 38, Y 23); Mirror twice; outline 100 to 140: "The hole entry
   is outside its named face"; the hole and both mirrors fail; the hole is still at X 38 and
   the boss at 58. Centre again repairs it.
4. **From two edges never finishes while rolled back.** Bracket, Rib 1 selected, Roll Back;
   Left view; click the wall; Hole 7; From two edges: "Checking the hole's input edges", and
   every edge click answers "The repair input is still building. Pick it when it appears."
   for over a minute, with nothing running (b24.png).
5. **Measure between two hole axes is wrong, silently.** flange.solid (six M8, later M10,
   counterbored holes on a 95 pitch circle from one Hole and a Circular Pattern), Top, Fit,
   Measure: click the drill rim of the hole at +X ("through (47.5, 0, 0)"), then the next
   hole's rim (alone: "(23.75, 0, -41.136)"): "Axis ... to Axis ...: 18.868 mm"; true 47.5.
   Opposite holes: 78.816; true 95. Bore axis to hole axis: 40.986; true 47.5. No guide is
   drawn (m2.png, m3.png). On the build of five hours earlier the same reading was right.
6. **Up to Next fails on a shelled box with rounded corners.** Enclosure after Shell and the
   bosses: a vent sketch on the outer long wall, Extrude Cut, End "Up to Next": "Up to Next
   needs an exact body with flat faces." The body is exact; the wall is flat.
7. **Mirror takes the Right plane without asking.** Rib 1's row selected, Mirror: "Mirror 1:
   Rib 1 repeated once"; the copy is a loose triangle behind the wall, inside the same part,
   with no warning (b11.png). A Hole mirrored into air does warn.
8. **A click on a part's edge adds a driving Length on that edge.** With Dimension as the
   tool, clicking a part edge that a dimension already refers to adds "Length 1 = 80 mm" on
   the bracket's own edge, silently. It contradicts the part as soon as the part is resized.
   The tester found and deleted two of these.
9. Sketch Row ignores "5 8 X" without a message; only "5, 8, X" works.
10. "Snapped to the part" on a Centre Rectangle's centre leaves no relation (2 degrees of
    freedom stayed free).
11. The hidden fourth vertical edge of a box cannot be picked, in Wireframe either; there is
    no Select Other.
12. Minor: closing with unsaved changes only says "Close again to discard them" in the status
    bar; finished sketches stay drawn through the solid (b7.png, e2.png); the recovery offer
    gives the time in UTC; a reversed cut into air removes nothing and says nothing; the
    status says "Selected Circular Pattern 1" when a face of another feature was picked; a
    STEP file's solid is named after the last feature ("Chamfer 1"), not the part.

## Reached for and not found, most costly first

1. A Hole placed by a sketch point or a concentric relation (2 times; stopped)
2. An exact Rib over a fillet, and edge-referenced features after a rib (3; stopped)
3. Up to Next working (2; slowed)
4. Mirror asking for its plane (2; once a wrong part)
5. Reordering features by dragging in the tree (2; slowed)
6. Select Other (1; slowed)
7. Mirror Entities about a sketch axis or any line, without drawing a centreline (1; slowed)
8. A list to choose an end condition from, and a dialog for a Sketch Row: today typed words
   and a comma syntax (every cut; slowed)
9. A typed length while drawing a line (1; surprised)
10. Save / Don't Save on close; sketches hidden once used (surprised)
