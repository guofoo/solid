Not yet without a guide: the first trip is that an Extrude from a plane sketch makes a separate part to be Unioned by hand; the worst is that redrawing one sketch line, or "Delete ... only", breaks later features with words that call an edge on screen "gone".

# By-hand session 10 on Solid (build bc746045), running notes

Start: Sun Dec  6 01:03:07 PST 2026

## Step 1: last evening's findings

- **Trim on the lever's web** (`parts/lt1.solid`, copy of `old/lever-trim-refused.solid`, which holds two circles, four tangent lines and two chords joining each circle's tangent points):
  - Trim the two circles' inner pieces first: each cut is made (at the chords), receipts name the Point on relations removed; then trimming the chords leaves "0 closed outlines, area 0 mm2", "The outline is open at 4 points" (pics/lt1-trim4.png). Known problem "two ends held by a Coincident are still two ends": true as written, but a SolidWorks user trims in any order and hits it.
  - Undo x4, then chords first, then circles: 4 clicks, "1 closed outline, area 2514.416 mm2" (hand 2514.4163), Fully constrained, all four Tangents and both diameters kept (pics/lt1-trim-chordsfirst.png). REPAIRED (in that order).
  - Distance 80->110: 3263.35 (hand 3263.3502); Ø30->40: 4099.044 (hand 4099.0439). Tangents held, fully constrained.
  - Extrude pressed in the open sketch: Blind 10, 40990.439 (hand). Save, quit, reopen: fully constrained; file holds 4 tangent, distance, 2 diameters.
  - Drag of tangent point / small centre when fully constrained: "Point 6 is fully constrained". After deleting the Distance: "1 degree of freedom left. Arc 1 can still turn about its centre" - the freedom is the small centre sliding on the axis (wrong words, small). Dragging the tangent point pulled the small circle in to d~31.6, tangents held. Undo x3.
- **Trim probes** (`parts/trimprobe.solid`): keyhole (Ø20 circle + slot 8 wide whose end centre is the circle's centre): circle bottom piece, slot's inner end arc, then the two slot-line overhangs inside the circle (4 clicks, the slot's lines run into the circle): 1 closed outline 501.48 (hand 314.159+240+25.133-77.812 = 501.480). T: cut where the stem's end lies on the bar. Three lines through one point: "Its new end where Line 7 and Line 8 meet is held on Line 7 only". Centreline beside a line: "Line 9 is construction geometry ... not cut itself", the line is cut at it. Undo/Redo/save/quit/reopen all hold.
- **Circular Pattern** (`parts/bush1.solid`, from old/bushing-built.solid, pattern deleted): Hole 1 selected, Circular Pattern: asks "click a round face or a round edge ..., a straight edge ..., or choose X, Y or Z"; NOTHING built before the answer (REPAIRED). Escape: "Circular Pattern cancelled", nothing made. Another command (Fillet): "Circular Pattern cancelled". Undo while asking: cancels and undoes the previous edit (the pattern delete) - acceptable.
  - **FINDING**: click the bore's round face (split by the groove) -> "Pattern: the side of Revolve 1 along Line 8, the piece beside the side of Revolve 2 along Line 4 has split. Choose X, Y or Z in Axis, or recreate the pattern with another pick." No pattern is made, the tool ends, and there is no Axis to choose in. Click the flange's outer rim (hover: "Revolve 1 edge (Line 4 / Line 5)") -> "Pattern: Revolve 1 edge (Line 4 / Line 5) is gone." The edge is on screen under the pointer; the notch (Cut 2, LATER in the tree) splits it. Only the sleeve's end rim (Line 6/Line 7) is taken: 6 of 6, 42229.916 (hand .9156). pics/cp-bore.png.
  - Axis X from the menu (tilts the copies): row "Circular Pattern 1 (1 of 6 cut)", each copy's reason given (off the part, lands in an opening, begins inside the part). Honest. Undo back.
- **Delete on the bushing**: Fillet 1 goes at once ("Removed Fillet 1"), Hole 2 (grease) kept, 41578.14 (hand 41677.635-99.494 = 41578.141). REPAIRED. Groove Cut 1: "Delete Cut 1 together with Revolve 2 and Sketch 2?" [Delete 3 | Cancel], grease hole kept, 42038.13 (hand 42038.133). Undo gives 41677.64. REPAIRED.
- **Delete Union 1 only** (`parts/plate6.solid`, from old/plate6.solid): bar "Delete Union 1 and what is built on it: Hole 1, Sketch 4 and Chamfer 1? Extrude 2 and Sketch 2 go with them" [Delete 6 | Delete Union 1 only | Cancel]. Only: 35280 (right). Hole 1 (failed): "its sketch Sketch 4 failed. Select Sketch 4, press Edit Sketch, click the lost curve, then press Delete to remove it. Press Use Pick, then click the new flat face" (the Use Pick sentence is the known problem). Edit Sketch 4 says the same, names no missing button. Clicked each lost circle ("Selected construction curve. Press Delete to remove it"), Delete, Finish: Hole 1 (2 of 2 cut), 34940.708 (hand 35280 - 2·π·3²·6 = 34940.708). REPAIRED. Rib 1 (failed) and Chamfer 1 (failed) keep their marks through Edit Sketch/Finish unchanged of Sketch 3 and Sketch 4 (REPAIRED). Edit Sketch 4 shows "Fully constrained" on a sketch whose curves are lost (small).
- Five more deletes on the plate, every bar read: Fillet 1 goes at once (34987.062 = +46.354, right; Undo back to 34940.708); Extrude 1 "Delete 10 ... That is all of Part 1, as Shift+Delete. Extrude 1 cannot go alone: Rib 1 is built on it" (10 counted right); Sketch 3 "Delete 2 ... cannot go alone: Rib 1 is built on it"; Cut 1 "together with Extrude 3 and Sketch 5" Delete 3; Sketch 1 Delete 10. Cancel: "Delete cancelled. Nothing was deleted". All words match the counts.
- **Lever's fillet** (`parts/lever-ch.solid` from old/lever-changed.solid, web 8, boss Ø36, centres 100): Fillet 1 (2 edges, R3) BUILDS: 31752 (31661.841 without it; +90.16; a full 170.8° ring would be +107.5 by Pappus, and the fillet is cut short where the web narrows near the tangent points, so plausible; not worked exactly). R5: "failed. The wall of Extrude 2 is 4 mm high beside this edge. A 5 mm fillet needs 5 mm" (true, clear). R1: 31672.4; R4: 31819 (builds, wall is 4); R4.5 and R20 fail in the same clear words. REPAIRED. Small: the volume is written "31752" and "31819" with no decimals, "31672.4" with one, on the same part.
- **"abc"** typed into the Fillet's Radius: status "\"abc\" is not a number", field back to 3. REPAIRED (pics/abc.png).
- **Clamp Edges** (`parts/clamp.solid` from old/clamp.solid): Chamfer 1 > Edges: "Picked: 2 edges, 60.829 mm in all". Each rim is 20π less the 2 mm slit's arc = 60.829 mm, so two rims are 121.66 mm. Take the front rim out: "Picked: 1 edge, 14.706 mm in all" (the remaining rim, 60.829 long). The hover line for the rim reads "Edge between Extrude 1 and Extrude 2, 14.706 mm". NOT REPAIRED: wrong lengths (wrong number). Both rims are chamfered (pics/clamp-back.png); the volume 42349.6 is right. Escape: "Chamfer 1 kept its edges. Edges cancelled".
- **Escape on Revolve Cut's list of axes** in an open sketch (new Sketch Front, rectangle, Revolve Cut): asks "needs an axis ... Vertical axis or Horizontal axis"; Escape: "Revolve Cut cancelled", the sketch stays open. REPAIRED.

## Step 2: parts

### Connecting link (`parts/link-built.solid`, then `parts/link.solid`)
- Sketch Top: Circle at origin typed 40, Circle at ~(90,0) typed 24; Line clicked on each circle ("The point goes on Circle 1, at ..."), x2; Tangent line-then-circle x4 (all took); Dimension centre to centre 89.72 -> 110: fully constrained. Trim the two inner pieces: 2 clicks, "1 closed outline, area 4383.826 mm2" (hand 4383.8264), fully constrained, tangents kept. REPAIRED in the case that matters.
- Extrude pressed in sketch, End Mid Plane, 8: 35070.611 (hand 35070.6112).
- Large boss: Sketch Top, Circle snapped to "the Origin and the centre of the part's Extrude 1 edge (Arc 1 / top)", 40, Extrude -> a NEW PART "Part 2" (known: no Merge). Mid Plane 20. Union (Part 1, Shift-click Part 2): 50150.256 (hand 50150.256). Small boss the same (centre snapped to the part's Arc 2 centre), Mid Plane 14, Union 2: 52864.592 (hand 52864.592).
- Bores: Hole first, two clicks (one per boss top), Ø22 and Ø12, Centre: 43678.575 (hand 43678.5751). Small: the Centre button sits at the panel's right edge, cut to "Ce" (pics/cp-asked.png shows it). Note: the volume cannot tell a hole off centre inside its boss.
- Window: Sketch on Face pressed first, then the web's top clicked -> only "Selected the top of Extrude 1"; a second press of Sketch on Face was needed (command first does not work for Sketch on Face). Centreline from boss centre to boss centre (snaps to the part's rim centres), circles Ø10 at 40 and 70 on it, lines clicked on the circles' tops/bottoms.
  - **FINDING (b)**: Tangent, line then circle, where the line was drawn exactly tangent (ends snapped on the circle tops): "The relation is redundant. The sketch already holds it." It does not: no Tangent is in the list and the DOF count stays 6. The next clicks went out of step and added "Tangent: Circle 2, Circle 1" (two Ø10 circles on one line), which pulled the window's circles together (pics/link-win1.png). Undo, then Tangent with the point first (point, line, circle) works for all four.
  - Midpoint (point, the long centreline) works. Midpoint of the same point to the short centreline (between the arc centres, lying on the long one) said "redundant" (it took the long one: two lines on top of each other). Used Dimension 15 from the window's centre point to an arc centre instead: fully constrained.
  - My own slip: typing into Properties field 1 renamed the sketch to "15" ("Renamed to 15"); Undo put it back. Not the program's fault.
  - Trim of the arcs' inner halves: the centrelines cut them (by design, as in SolidWorks), so 4 clicks, not 2: "1 closed outline, area 378.54 mm2" (hand 378.540), fully constrained.
  - Extrude Cut pressed in sketch: "Cut 1 is Blind at 10 mm"; Through All: 40650.257 (hand 40650.2566).
- Fillet first, R2: top halves picked in Iso (big junction half "Extrude 1 edge (Arc 1 / top)" 29.96 mm, small junction 39.446 mm), Bottom view while the tool is open, then right button > Select Other for the bottom ones ("2. Edge of Extrude 1, 29.96 mm (Extrude 1 edge (bottom / Arc 1))", "2. Edge between Extrude 1 and Extrude 3, 39.446 mm ..."). Apply: 4 edges, 40802 (hand 40801.889: four fillets, each a surface of revolution about its boss cut off by the web's side planes, integrated numerically: big 45.918, small 29.898 per side; the same integral reproduces the lever's R1/R3/R4 figures 10.550/89.881/156.890 against the window's +10.559/+90.16/+157.16 within its digits).
- Chamfer first, C1, the four bore rims by Top view + Select Other ("1. Edge between Extrude 2 and Hole 1, 69.115 mm ..."): "Picked: 4 edges, 213.628 mm in all" (right: 2x69.115+2x37.699), 40691 (hand 40690.886).
- **Hard change** (centres 110->140, Ø40->50 in the web sketch and the boss sketch, web 8->6, fillets 2->3):
  - Web sketch: Distance 140, Diameter 50: fully constrained, area 6410.291 (hand 6410.2906): tangents held.
  - After Finish with the boss still Ø40: "Sketch 4 failed ... Extrude 1 edge (Arc 1 / top) is gone" (the window's centreline end referred to the rim's centre); the boss sketch to Ø50 and it came back by itself. Survivable, but frightening for a moment.
  - Boss Ø50: "Fillet 1 failed": "The exact kernel reports that the 2 mm fillet cannot end at (2.321, -4.000, 24.892), where the selected edge ends" - the tangent point at the underside of the large boss (cos α = 13/140).
  - Cut 1 stage 65344.27 (hand 65344.2704, web 8); web 6: 58112.538 (hand 58112.5383). Window stays midway (Midpoint to the boss-to-boss centreline held), pics/link-ch-win.png.
  - Fillet R3: builds, 58498 (hand 58498.064); Chamfer 58387 (hand 58387.061). Design intent held.
  - **FINDING (c)**: R2 on the changed link fails ("cannot end at (2.321, -3.000, 24.892), where the selected edge ends", and "Press Use Pick, then click the new edges", which is no repair: the edges are right), R2.5 and R3 build. R2 built at 20/12/110 with web 8. Saved as `parts/link-r2-fails.solid` (Fillet 1 R2 failed). The kernel2 repair claims the junction fillet at a boss as wide as the web's end builds "at every size"; this one (boss 25, small end 12, 140 apart, 7 mm step, R2) does not. Hand R2 figure would be 58287.464.
- **Change of mind on the link**:
  - **FINDING (c), loses design intent**: Edit Sketch 1 (web), select the upper tangent line, Delete ("Deleted Line 2 and 2 relations"), Line from the free arc end to the other (snaps "on Point 6", "on Point 7"), Tangent point-first at both ends: fully constrained, area 6410.291 as before. Finish Sketch: Sketch 2, Sketch 3 and Sketch 4 (the two bosses and the window) all FAIL, "Extrude 1 edge (Arc 1 / top) is gone" / "(Arc 2 / top) is gone", and with them Union 1, Union 2, both Holes, Cut 1, Fillet 1, Chamfer 1 (11 rows failed or waiting). The arcs were not touched; only the line was replaced. The window's repair for the boss sketches is "click the lost curve, then press Delete" (the boss loses its centre). Saved as `parts/link-redraw-broken.solid`, pics/link-redraw.png. Undo x4 (one per sketch edit) gives everything back.
  - Delete Fillet 1: at once, 58001.535 (hand 58387.061-385.526 = 58001.535). Undo.
  - Delete Extrude 1: "Delete 15 ... That is all of Part 1 ... cannot go alone: Union 1 is built on it"; Cancel. Delete Union 1: "Hole 1 and Chamfer 1? Extrude 2 and Sketch 2 go with them" [Delete 5 | Delete Union 1 only | Cancel]. Hole 1: [Delete 2 | Delete Hole 1 only | Cancel]. Sketch 4: Delete 3, "cannot go alone".
  - "Delete Union 1 only": Hole 1, Fillet 1, Chamfer 1 fail (the bar named only Hole 1 and Chamfer 1), and also Sketch 4 (window) fails with "Extrude 1 edge (Arc 1 / top) is gone", and Cut 1 waits: not said before. The web's rim edge IS there. Followed the window: Edit Sketch 4, click the lost green arc, Shift-click the web's rim, Replace Reference: "Reference updated to Extrude 1 edge (Arc 1 / top)" (the very name it called gone), Finish: Cut 1 builds, 38226.257 (hand 38461.744+3619.115-1583.363-2271.239 = 38226.257). The repair can be followed with the buttons there. Undo back to the whole link, 58387.
- STEP round trip: NOT DONE. `solid --export-step out.step part.solid` (the form the brief allows) was refused twice by this session's permission system ("Undermining Oversight"); I did not try to get round it. So no STEP figures for any part.
- Open, Save with no edit, cmp: `parts/link.solid` byte-identical.
- Roll Back at Hole 1 ("Rolled back to before Hole 1. Roll Forward shows the whole part", panel 69569.794 = hand 69569.7941), Hole pressed first, click on the web: "Created Hole 3" (Ø5 at (70, 8)), inserted before the rolled-back rows; Roll Forward: whole part, 58269 (hand 58387.061 - π·2.5²·6 = 58269.251).
- Crash: Save, Hole 3 Ø7 (unsaved), `crash`; restart: "Recover link.solid from less than a minute ago (01:31:43)?" [Open Recovered | Discard]; Open Recovered: Hole 3 is Ø7, title "link.solid *". Works.
- Fillet open waiting for a pick (Hole 3 selected), Recent > plate6.solid: opens, then Delete: "Select something to delete". Nothing gone. Works.

### Bearing cover (`parts/cover-built.solid`, `parts/cover-changed.solid`): finished
- Sketch Top, Circle at origin typed 90, Extrude (Blind 10): 63617.251 (hand π·45²·10 = 63617.251).
- Select the disc's top, Sketch on Face, Circle snapped to the rim's centre, 50, Extrude in sketch: "Union 1 made from Extrude 2" (a sketch on a face joins: good), Depth 6: 75398.224 (hand).
- Hole first on the spigot, Ø30, Centre: 64088.49 (hand 64088.490).
- Hole first on the flange at (36, 0), Kind Counterbore (fills M6 6.6/11/6.8), Diameter 5.5, Bore diameter 10, Bore depth 5.5: row "Hole 2 (M6 custom counterbore)", 63549.609 (hand 63549.6088).
- Hole 2 selected, Circular Pattern, click the bore's top rim ("edge at Extrude 2 top / Hole 1 wall"): built at once, 6 of 6, 60855.202 (hand 60855.2022). Choosing the axis as in SolidWorks works on a part where nothing later splits the rim.
- Flat: Sketch on Face (flange top), Rectangle 40..55 x -50..50, Dimension origin to the line = 40, Extrude Cut in sketch (Blind 10), Through All: 59487.279 (hand 63617.251+11780.972-11309.734-6·538.881-1390.404+22.481 = 59487.279). The counterbore at 0° is broken by the flat (pics/cover-built.png); the row reads "Circular Pattern 1 (6 of 6 cut)", which is true: all six are cut.
- Hole first on the spigot face at (20, 0), Ø4.2, Depth Blind, 8: 59376.444 (hand); Circular Pattern about the bore rim, Count 2: "Circular Pattern 2 (2 of 2 cut)", 59265.609 (hand 59265.6086).
- Fillet first, right button > Select Other "3. Edge between Extrude 1 and Extrude 2, 157.08 mm", Radius 1, Apply: 59299.619 (hand: Pappus, 0.214602·2π·25.22337 = 34.011; 59299.6193).
- **Hard change**: Ø90->100: 71525.061 (hand 71525.0610, still pitch 36 and flat 40). Seed X 36->40 typed by hand (nothing ties a hole to a pitch circle): Hole 2 stage 78472.174 (hand). Count 6->8: "Circular Pattern 1 (8 of 8 cut)", 74700.005 (hand 74700.0047). Flat 40->42: 71874.24 at the cut (hand 71874.2401), final 71686.58 (hand 71686.5801). Only the counterbore at 0° is broken (its cbore and its through hole both run past 42); the row says 8 of 8 cut, which is true.
- Change of mind: Delete Hole 2 (seed): "Delete Hole 2 and what is built on it: Circular Pattern 1? Hole 2 cannot go alone: Circular Pattern 1 repeats it" [Delete 2 | Cancel] -> 75879.882 (hand 79011.055-2943.513-221.671+34.011 = 75879.882). Delete Cut 1 (flat): "together with Extrude 3 and Sketch 3?" [Delete 3] -> 74512.345 (hand). Undo each: 71686.58.

### Slotted base plate (`parts/plate-built.solid`): finished, but the mirrored row is not drilled
- Sketch Top, Centre Rectangle at origin, typed "120 70", Extrude 12: 100800.
- Step: select the top, Sketch on Face, Rectangle past the edge, Dimension origin to its inner line 15, Extrude Cut in sketch (Blind 10 offered), 5: 88800 (hand).
- Hole first on the top near a corner (landed at -46, -25; typed X -45), Kind Counterbore (M6 fills 6.6/11/6.8), Bore depth 6.5: 87994.119 (hand 88800 - (π·5.5²·6.5 + π·3.3²·5.5) = 87994.1187).
- Linear Pattern pressed with the Hole selected: built at once along X, 20, 3 (sensible); Spacing 30, Count 4: "Linear Pattern 1 (4 of 4 cut)", 85576.475 (hand).
- **Mirror of the whole row**: Mirror, press Hole 1's row, Shift-click Linear Pattern 1's row ("Picked: 2 objects"), Plane: typed "Front" (the field has no list), Apply: "For Mirror, select a part of its own." NOT REPAIRED (last visit's item 12): two features cannot be mirrored at once, and the words do not say why.
- Mirror of Linear Pattern 1 alone across Front: "Mirror 1 (4 of 8 cut)": every mirrored counterbore is LEFT OUT, "over a lower face or an opening, with no face at the seed's level for its counterbore or countersink to seat on". Volume unchanged, 85576.475. By the changelog's own rule (a counterbore needs a whole seat at the seed's level), so said and not silent; but in SolidWorks the mirrored row would be cut into the step (shallower counterbores). A designer who wants holes on the step must add a new Hole there. (b), costly.
- After that, every later status line repeats Mirror 1's four long "left out" sentences (e.g. "Added Centre Rectangle. Mirror 1: 4 of 8 holes cut. At the mirrored copy, the hole at point 1 ..." four times): noise that pushes the real message off the line.
- Pocket: Sketch on Face, Centre Rectangle "30 16", Extrude Cut, 4: 83656.475 (hand).
- Slots: Sketch on Face, Slot centres (29.5,0)-(45.5,0) and mirror image, Size 8: "2 closed outlines, area 356.531 mm2" (hand 2·(16·8+16π) = 356.531); Extrude Cut Through All: 79378.103 (hand). Not dimensioned to the pocket or the ends (my choice).
- Fillet first: three upright corners clicked in Iso (12, 12, 7 tall: "Picked: 3 edges, 31 mm in all"), the hidden fourth via Top view + right button > Select Other "1. Edge of Extrude 1, 7 mm". R3: 79304.709 (hand 79378.103 - 9(1-π/4)·38 = 79304.709).
- Chamfer first, round the top at both levels: one click picks one straight edge only (114 mm; no tangent propagation), so 10 picks (6 in Iso, 4 by Top view + Select Other): "Picked: 10 edges, 374.85 mm in all" (hand 356 + 4·4.712 = 374.850), C1: 79118.332 (hand 79304.709 - 0.5·356 - 4·0.5·(π/2)·(3-1/3) = 79118.331).
- **Hard change** (`parts/plate-changed.solid`): Length 120->150: Chamfer 1 failed, "edge at Extrude 2 bottom / Fillet 1 blend is gone" (10 edges, 4 lost). Cause found: MY step rectangle ran only to ±65 and was not tied to the ends, so the step stopped 10 mm short of each end at 150 (Cut 1 removed 13000, not 15000). Not the program's fault; its "lost" was true. Dragged the rectangle's corners to ±85: Fillet stage 101504.709 (hand), the chamfer came back by itself: 101288.332 (hand 101288.331).
  - Spacing 30->36, Count 4->5: "Linear Pattern 1 (4 of 5 cut). Copy 5 lands off the part and removes nothing" (x = 99, true); "Mirror 1 (4 of 10 cut)", every reason given. Pattern stage 107776.475 (hand).
  - Step 20->30 (Distance 15->5): 94148.332 (hand 103500-3223.525-1560-4278.372-73.394-216.378 = 94148.331; the pocket loses its 3 mm strip that now lies in the step). Copies over the step: all five mirrored (four "no seat", one off the part). Over the pocket: none. Off the plate: copy 5 and its mirror. Every row says what it did.
- Change of mind: Delete Mirror 1 at once ("Removed Mirror 1"), same volume (it cut nothing): right. Undo. Delete Cut 1 (step): "Delete Cut 1 and what is built on it: Chamfer 1? Extrude 2 and Sketch 2 go with them" [Delete 4 | Delete Cut 1 only | Cancel]. Only: the mirrored row now drills ("Mirror 1 (8 of 10 cut)"), Fillet stage 113261.87 (hand 126000-8·805.881-1920-4278.372-9(1-π/4)·48 = 113261.870); Chamfer 1 failed with 5 lost edges, the window's repair (Edges, Take Away Lost five times, one a press, Finish) works: "Chamfer 1 now has 5 edges", 113045.492 = 0.5·416 + 4·2.094 removed, i.e. the whole top loop of 8 edges is chamfered (pics/plate-nostep-chamfer.png) while the panel says "5 edges" (the tangent chain is taken whole, as SolidWorks would, but the count does not say so). Small.
- Resave of the changed plate with no edit (stop, start on it, Save): `cmp` IDENTICAL. Same for the link and the cover (above).
- STEP round trip (all three parts): NOT DONE. `solid --export-step ...` was refused twice by the session's permission check; not retried, not worked around.

## Step 5: trying to confuse it (`parts/probe2.solid`, `parts/box-throughall-23119.999.solid`)
- Box 40x20x30, Sketch on Face, a 2x22 rectangle, Extrude Cut Through All: 23119.999; the same cut Blind 20 (the box's height) or 30: 23120 (hand 24000-880 = 23120). Through All writes a 1e-3 short last digit. Small, wrong digit.
- A second cut 2 wide across the whole depth: "Cut 2: The cut leaves the part in 2 pieces that do not touch", on the status and in Properties; 21920 (hand). Last evening's item 9 (split-cut announcement): REPAIRED.
- Depth typed -5: "Depth must be positive. Use Reverse Direction to change sides."; 0: "Depth must be positive"; "5+5" -> 10; "1e1" -> 10; "2*3" -> 6; "" -> "\"\" is not a number", the field keeps 30. All sensible (expressions as in SolidWorks).
- Six Undo then six Redo pressed as fast as the remote allows: the state came back whole (depth 30, 21920), no hang.
- Delete Box 1: "Delete 7 ... That is all of Part 1, as Shift+Delete. Box 1 cannot go alone: Cut 1 is built on it", no "only" offered, with the reason. Cancel. Right.
- Typed 50 into a field of a row's panel, no Return, then changed selection: not kept. Right.
- Part 1 selected, Fillet pressed: refused at once at the default 2 mm, "The face of Extrude 1 is 2 mm wide beside this edge. Two 2 mm fillets need 4 mm.", and the tool ENDS, so the radius cannot be lowered there (b: in SolidWorks you set the radius, then pick). Fillet pressed with nothing selected, Radius 0.5, then the Part row, Apply: Fillet 1 on every edge of the two-piece body, 21889.878 (hand 21889.861 without the eight corners where the hole's rims meet its upright edges; the gap, 0.017, is of that size). Right.

## Step 4: the claims of v0.34.1 (CHANGELOG lines 471-670) and its known problems

| Claim | Verdict |
| --- | --- |
| Fillet/Chamfer at a boss: a pick of a boss junction follows changes to boss Ø, centre distance, web thickness | works (link: centres 110->140, Ø40/24->50/50, web 8->6; R3 and the chamfer rebuilt to the hand figure) |
| Failed fillet reports the shortage across the adjoining face | works (lever R5/R4.5/R20 "wall ... 4 mm high ... needs 5 mm") |
| 6 mm foot fillet on a 10 mm plate builds | not tried |
| Kernel words shown, engineering status to the log | works (no status codes seen) |
| Opening a file does not change a fillet's recipe | works (resaves byte-identical) |
| kernel2: the foot fillet at a boss as wide as the web's end "builds at every size" | does not: the changed link (centres 140, both bosses Ø50, web 6, Mid Plane 8 high, R2) fails "cannot end at (2.321,-3.000,24.892), where the selected edge ends"; R2.5 and R3 build. Steps: parts/link-r2-fails.solid, select Fillet 1, set 2 |
| Delete: a Hole on a round face is asked about only when what goes makes its end | works (bushing Fillet 1 goes alone, 41578.14) |
| "Delete ... only" offered wherever it can be; withheld with the reason | works as offered (Union 1 only, Cut 1 only; seed "cannot go alone: Circular Pattern 1 repeats it"; Box 1 "cannot go alone: Cut 1 is built on it"); but what follows "only" on the link is wrong (Sketch 4 says "Extrude 1 edge (Arc 1 / top) is gone" while it is there) |
| A lost curve's repair named as it is where you are | works (plate6 Sketch 4) |
| A failed row stays marked | works (Rib 1, Chamfer 1 (failed) on plate6 and the plate) |
| A receipt says what went | works ("Removed Cut 1 with its tool Extrude 2, Sketch 2", "Removed Mirror 1") |
| Trim at a tangent point, touch, end-on-curve, crossing | works |
| A centreline cuts but is not cut; clicked, Trim says so | works (but on the link's window a centreline through the arcs doubled the clicks, 4 for 2) |
| Only the clicked curve changes; relations and dimensions kept | works (lever, link: tangents and diameters kept through size changes) |
| Keyhole is two clicks in either order | does not quite: my keyhole (slot lines running into the circle) took 4 clicks, the two overhangs being separate pieces; the result was right (501.48) |
| Lever is two clicks on the circles' inner pieces | works only chords-first; circles-first leaves 0 outlines (the known problem, true as written) |
| Three lines: new end held on one, receipt says so | works ("held on Line 7 only") |
| Tangent made by the Tangent command when the point is clicked first | works; the other order (line, then circle) on an already tangent line says "The relation is redundant. The sketch already holds it" with no Tangent in the list, then the clicks go out of step (finding 5) |
| Drag of a Tangent's own point; Sketch Row/Ring receipt | not tried |
| Circular Pattern asks for its axis; nothing built first | works |
| Click a round face or rim for its axis | does not on a face or rim split by a later feature (bushing bore: "...has split. Choose X, Y or Z in Axis..." with no pattern and no Axis field; flange rim: "Revolve 1 edge (Line 4 / Line 5) is gone"); works on an unsplit rim (bushing sleeve end, cover bore) |
| Straight edge for an axis; X/Y/Z | X works; straight edge not tried |
| Escape keeps the selection | works |
| Select Other works inside a tool, for hidden edges | works (plate: fourth upright corner, back edges for the chamfer) |
| Mirror of a Linear Pattern row "cuts N of M" with reasons | works (honest counts) |

Known problems met:
- "Trim: two ends held by a Coincident are still two ends to the outline finder" (circles first leaves the lever open): true as written.
- "A fillet at the foot of a boss whose side cuts into the web's side ... by 4e-11 mm or more is refused" ("cannot end at ..., where the selected edge ends"): the words match my R2 failure, but the entry says the app's own sketch builds today; my link was drawn wholly in the app and is refused at R2. True of the mechanism, not of its reach.
- "A long receipt is cut off at the right edge of the status line": true (Mirror 1's four "left out" sentences fill every later status).
- Extrude of a sketch on a base plane makes a new part; Union is needed (known): true.
- A counterbore copy needs a whole seat at the seed's level (lines 344-362): true; the mirrored row on the plate's step is left out.
- STEP read-back refusal: not reached (no export).

## Summary

End: see the last line.

**Can a SolidWorks user use it without a guide?** Not yet. The first trip is that an Extrude from a plane sketch makes a separate part that must be Unioned by hand (no Merge result); the worst is that ordinary sketch edits (redraw a line) or "Delete ... only" break the features after them with words that say an edge is gone when it is on screen.

**Parts**
- Link: finished; every stage to the hand figure (final 40691, hand 40690.886); hard change 58387 (hand 58387.061) after one workaround (the R2 junction fillet failed; R3 built).
- Bearing cover: finished; 59299.619 (every stage to hand); changed 71686.58 (hand).
- Slotted base plate: finished; 79118.332 (hand 79118.331), but the mirrored counterbore row on the step is not drilled (said, by design); changed 94148.332 (hand 94148.331).

**Findings, worst first**
1. (c) Link: delete one tangent line of the web sketch, draw it again, re-tangent (same area, fully constrained), Finish: Sketches 2, 3, 4 fail "Extrude 1 edge (Arc 1 / top) is gone"; 11 rows fail or wait. Undo restores. Design intent lost on an everyday edit. parts/link-redraw-broken.solid.
2. (c) Link: Delete Union 1 only: the window sketch (Sketch 4) fails "Extrude 1 edge (Arc 1 / top) is gone" though the edge is there; the bar did not warn. Replace Reference to the same-named edge repairs it (38226.257, hand).
3. (c) Changed link: R2 junction fillet fails ("cannot end at ..."), R2.5 and R3 build; against kernel2's "every size". parts/link-r2-fails.solid.
4. (b/c) Circular Pattern: a round face or rim split by a later feature is refused with "has split"/"is gone" and "Choose X, Y or Z in Axis" when no pattern or Axis field exists.
5. (b) Tangent line-then-circle on a tangent line: "redundant, already holds it" (false), then the clicks go out of step and a circle-circle Tangent collapses the window.
6. (c) Clamp Edges: "2 edges, 60.829 mm in all" for 121.66; one edge "14.706 mm" for 60.829. Not repaired.
7. (a/b) Mirror of two features: "For Mirror, select a part of its own". No plane list. Not repaired.
8. (b) Plate: the mirrored counterbore row lands on the step and none is drilled (by design: no seat at the seed's level); SolidWorks would drill them. Workaround: a new Hole on the step.
9. (b) Fillet with the body selected refuses at the 2 mm default and ends; the radius must be typed before the pick.
10. Small: Through All writes 23119.999 for 23120; Mirror 1's long "left out" sentences repeat in every later status; Sketch on Face is not command-first; drag words "Arc 1 can still turn about its centre"; volume digits vary (31752 / 31672.4); the Hole tool stays open after a hole; a chamfer's panel says "5 edges" for an 8-edge chain; Edit Sketch shows "Fully constrained" on a sketch whose curves are lost.

**Reached for (ranked)**
1. Merge result on Extrude (and Extrude from a plane sketch joining the part).
2. Mirror of several features, and a list of planes in Mirror's field.
3. A Hole positioned by a sketch tied to the pitch circle (on the cover, the seed's X was typed, so a disc change does not move it).
4. A temporary axis / any cylindrical face as a pattern axis.
5. Tangent applied in any order, and Trim in any order.
6. Tangent propagation for a chamfer's straight edges (10 picks for the plate's top).
7. Fillet: set radius after picking the body.
8. Hole Wizard's per-face placement for the step (counterbore on a lower face).

**What worked**
Every volume I checked, about 40, matched my hand figure to the last digit shown; resaves byte-identical; Undo/Redo always restored; crash recovery; every Delete bar counted right and Cancel kept everything; Circular Pattern asks before building; Trim keeps tangents and dimensions; repairs of lost picks (Take Away Lost, Replace Reference) work and say what they did; Select Other finds hidden edges; every pattern row says how many it cut and why each copy is left out; odd typed values answered sensibly.

**Marks**: does what it says 19/25; tells the truth 20/25; usable by a SolidWorks user without a guide 13/20.

**Not done**: the STEP round trip (refused by the session's permission check); last evening's item 13 (raw 15-digit coordinates in Edges) and item 11 ("about") not met; Loft/Sweep delete; a 6 mm foot fillet on a 10 mm plate; straight-edge pattern axis; Tangent point drags and Sketch Row receipts; opening a second file from Recent while a command waits was done on the link (nothing deleted).
End: Sun Dec  6 01:51:37 PST 2026
