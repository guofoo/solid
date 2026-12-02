# By-hand session on the v0.16-tagged build (2026-12-02, about 05:10 to 05:45)

Build: v0.14.5 plus v0.15 to v0.21, v0.24 and v0.16. Not in it: v0.22, v0.23, v0.25.
Tester: a subagent acting as a designer with ten years of SolidWorks. Pictures and files are in this folder.

**Verdict:** "No, not without a guide, though it is close." All three parts finished; every volume matched the
hand calculation to 0.001 mm3; none read "about"; nothing crashed, hung or lost work.

## Findings, worst first (the tester's numbering)

1. (c) Positions do not follow the part and nothing says so. Bracket: Hole on the wall, X -20, Y 15; wall
   60 to 80: the hole stays at absolute y 45 (35 from the top). The panel then shows X -40, Y 5: the hole did
   not move but its numbers changed, because X and Y are read from the middle of the face. Same for slots
   (bracket 80 to 120) and bosses (enclosure 100 to 140). Pictures b18.png, e13.png. [v0.22 gives the tool;
   the changing readout is still a fault]
2. (b) Hole X/Y refused for points that are on the face, intermittent. Flange: disc 120 dia x 12, hub 60 dia
   x 30 joined, bore. Iso view, click the disc top in front of the hub, Hole: reads X 25, Y -37. Typing X 27,
   then X 40, then Y 0 (with X 40), then Y -45 (with X 0, Y -30): "The hole centre must lie on its picked
   face". 27 and 40 are on the face. After a small accepted change (X 25.5) the same edits went through.
   Pictures f12.png, f13.png.
3. (b) Circles by radius. [v0.25 landed since]
4. (b) Dimension is not a tool: pressed with nothing picked it only says "Dimension needs one line..."; the
   drawing tool stays active, so the next click draws. SolidWorks: command first, then click the entities.
5. (b) No way to place a sketch relative to the origin: the origin is not a point Dimension can use. The
   enclosure ended at x -51..49, z -34..36, under-constrained by 2 for good.
6. (b) Mirror of a boss feature refused: select Extrude 2 (a gusset), Shift-select Plane 2, Mirror: "Select a
   body of its own and one plane for Mirror". Holes and cuts mirror as features; a boss does not.
7. (b) Misleading names: a sketch on the disc's bottom face is labelled "Top (XZ)"; a plane from an end face
   is "from the top of Extrude 1"; the bore wall made by Hole 1 is reported by Measure as "Curved face of
   Hole 2"; "Sketch 5 position in Extrude 5"; edge names in Measure run to a line.
8. (c, low confidence) A stale volume for about 3 s on a failed Cut row after Undo, with no "checking" note.
9. Minor: "1rad" shows "Angle 57.29577951308232 degrees"; when the other copy has saved there is only Save
   As, no reload or overwrite; Delete after clicking a patterned hole says to use the tree; Measure in Top
   view took a slanted edge's projection; over the remote the Line tool ignored clicks with no pointer move
   before them.

## Claims of the eight changelog entries
Tried and working: 22. Not tried: 9 (several Shell openings, plane visibility and Use Pick, Section on a
plane, file versions, mirror on a face, Use Pick for a feature on a deleted side, Separate body and Use Pick
for a sketch, pattern along an edge, the Export STEP button). Failing: none.

## Reached for and not found, most costly first
1. References to the part's edges and to the origin (5 times) [v0.22 landed since; the origin did not]
2. Diameter (7 circles) [v0.25]
3. Smart Dimension as a command that comes first (every dimension)
4. Centre rectangle and a dimension to the origin [v0.25 for the first]
5. Mirror features for a boss
6. Through All and the depth on the cut itself (5 times) [v0.23]
7. Hole placement by a sketch (X/Y from the face centre)
8. Reverse Direction (it is a negative height here)
9. A flat history tree with a rollback bar [v0.28 in work]
