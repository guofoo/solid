# Fifth by-hand session on Solid (build of 2026-12-02 18:41, v0.32 release check)

**No: a SolidWorks user still needs a guide. The first thing that trips them is that a profile typed segment by segment keeps every length and angle, so it is over-defined and the first resize is refused ("the constraints cannot all hold") until they delete dimensions; the first thing that stops them is that on a busy machine a new Hole, Cut or Mirror on a part of ten features is dropped after 5 to 16 s with "Exact geometry timed out. Try the build again", with no row in the tree and nothing to press.**

- Start: Wed Dec 2 18:42:55 PST 2026 (read with `date`)
- End: Wed Dec 2 19:52:25 PST 2026 (read with `date`)

All paths are relative to /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/tester5 . Parts in `parts/`, pictures in `pics/`, STEP files in `out/`, logs in `logs/`. Every app was started hidden with private SOLID_DATA_DIR / SOLID_LOCK_DIR and a file path, and stopped with quit, close (answering the bar) or crash (once, for recovery); pgrep shows none left. No file panel was raised. Machine load average was 3 to 11 during the session (other work ran).

## This afternoon's fourteen findings and the morning's two

| # | Verdict | What I saw, and one step to the side |
|---|---|---|
| F1 resized profile goes approximate, 5 features fail | **Repaired** | Copy of old pillow-v1: base 120 -> 160 (and its half 60 -> 80): 215,555.398 exact, nothing failed. Side: boss centre 45 -> 60 too: exact 260,909.59, nothing failed (parts/pillow-160-h60.solid). |
| F2 Revolve never exact | **Repaired** | Knob profile revolved about the vertical axis: 25,564.71 = pi x 8137.5, exact after reopen. Side: the cap profile, 65,345.127 = pi x 20800. But Revolve with no centreline silently takes the horizontal axis (35,342.917, a different part) - see N5. |
| F3 exact-build timeouts block patterns of cuts | **Repaired, but** | 12 flutes exact 22,036.265 in ~30 s; 16 flutes on a 50 head exact. But timeouts now drop new features outright (N1). |
| F4 Up to Next refused by a far curved face | **Repaired** | Copy of old enclosure: 20x10 on the back wall, Up to Next removes 594.417 = area 198.139 x 3. Side: the same over an inside screw boss is refused, naming the boss face (honest). |
| F5 From two edges refuses edges under a joined rim | **Repaired** | Copy of old cover-v1: the plate's outer left and bottom edges taken (Edge 1 = 48, Edge 2 = 12). Side: cover 150 -> 180, the hole stays 48 from the left edge (pics/cover-180.png). |
| F6 typed line length does not chain | **Repaired, but** | "12.5 0", "6 90" ... "24 270" chains and closes, fully constrained. But every length and angle is kept, so a closed chain is over-defined by two and the first resize is refused (N3). |
| F7 Hole will not go on a curved face | **Repaired, but** | Click a round face + Hole: the status explains Plane -> Sketch on Face -> Point -> Hole. Works (knob radial M4, cap grease hole), exact. But five steps, the drill side ignores which side of the part the plane is on (N6), and Reverse Direction + Up to Next into a round bore fails (N2). A Counterbore on the round entry is refused in clear words. |
| F8 Extrude Cut from a free reference plane refused | **Not verified** | Every new cut on my cap was dropped by the timeout (N1), so I could not tell whether it finds the part. |
| F9 mirror copy failure asks for an impossible re-pick | **Repaired** | Copy of old enclosure, one boss moved 5: "Hole copy 2 does not land on the part. Move the seed hole, change the mirror plane or the pattern, or delete the repeat."; Mirror 2: "Mirror 1 failed, so there is no feature to repeat". |
| F10 Sketch Row (Return in Count, not editable) | **Repaired, but** | Return in Count moves to Spacing; Second direction makes the 2 x 8 slot grid; picking the middle of a copied slot's line opens "Edit Sketch Row" and Count 8 -> 12 works. But a click on a point or corner under a dimension label picks the label (N8). |
| F11 hole not drawn during From two edges | **Repaired** | pics/cover-f11.png shows the new hole while picking. |
| F12 origin not pickable where a line passes | **Repaired, but** | Pick line + Shift-pick origin + Midpoint worked on the channel - after turning Marks off; with Marks on, the first click picked "Angle 5". Points snapped to the origin get Coincident. |
| F13 sketch axis click shows Position fields | **Repaired** | "Selected Vertical axis", no Position fields while sketching. |
| F14 minor items | **Repaired, but** | Size list M2...M12, M3.5, M7; M4 countersink 9.4 (an old one reads "M4 custom" 8.3); Alt slot keeps 4 tangents and parallel; Mirror pressed while building: "Mirror is still being built..."; first extrusion still has no End list (Depth + Both sides). Not repaired: the label "Sketch 1 position in Revolve 1 (Part 1, mm)" survives for sketches; a `.solid.<pid>.0.saving` was again left in the data folder, this time by a clean close through the close bar's Save (it was gone after later starts). Rib row lighting not re-checked. |
| Morning #6 Up to Next on a rounded shell | **Repaired** | As F4. |
| Morning #12 recovery time in UTC; STEP named after last feature | **Repaired** | "Recover cap.solid from less than a minute ago (19:12:56)?" local time; MANIFOLD_SOLID_BREP('cap'), PRODUCT('cap'), and the same for knob and channel; re-import arrives as "cap". |

Count: **9 repaired, 6 repaired but (F3, F6, F7, F10, F12, F14), 0 not repaired, 1 not verified (F8).**

### The ten things reached for last time

| Last time | Now | Would a SW user find it unaided? |
|---|---|---|
| 1 Hole on a curved face / Up To Surface | There (plane + point + Hole); no Up To Surface | Only because the status line spells it out; five steps |
| 2 From two edges on the edges I want | There | Yes |
| 3 Editable sketch/feature pattern, two-direction pattern | Sketch Row editable with a second direction; Circular Pattern Count editable; feature Linear Pattern second direction not checked (known in repair) | Editing the row needs a pick on a copy's curve, not a point: found by trial |
| 4 Coincident/Midpoint to origin | There | Yes, once Marks are off or the label is not on the spot |
| 5 Typed line chaining | There | Yes, but the over-definition bites at the first edit |
| 6 Exact Revolve with an edge on the axis | There | Yes, after choosing "vertical" in Axis |
| 7 Mid Plane on the first extrusion | Not by that name: "Both sides" check box, no End list | Yes, by guess |
| 8 Extrude Cut finding the body from a plane sketch | Not verified (timeouts) | - |
| 9 Distance between two part edges by two clicks | Not tried this time | - |
| 10 Sketch Fillet asking radius then corners | Not there (select corners, press, default 7, type 3) | After one failed try |

## The three parts

### Knob: finished (parts/knob.solid; first state parts/knob-v1.solid)
- Built: Sketch Front, typed chain (12.5/6/7.5/18/20/24), Revolve about "vertical"; Fillet 4 on the head top edge; D bore sketched on the bottom face (circle 6, a line, three Trims, flat dimensioned 2.5 from the centre), Cut Blind 14; flute circle 6 snapped onto the rim on the top face, Cut Blind 18, Circular Pattern 12 (axis Y found); Plane 1 (Right, 20) + Point (3 up, on the axis) + Hole Tapped M4.
- Expected vs shown, step by step: 25,564.710 / 25,564.71; 25,152.504 / 25,152.504; 24,772.418 / 24,772.418; 24,544.406 (one flute 228.013 by integration) / 24,544.406; 22,036.27 / 22,036.265.
- The radial tapped hole: Up to Next drilled into the FLAT side (removed 85.296 = hand for the flat side). To reach the round side, "on the side away from the flat", I needed Reverse Direction, and Reverse + Up to Next fails (N2). Used Blind 10: removed 82.030 (hand 82.031), 21,954.235.
- Hard changes: head 40 -> 50 refused until I deleted a redundant typed length (N3); my own flute sketch had a redundant Distance 20 that the app had accepted silently and which then failed the flutes ("The part references conflict with Distance 1 = 20 mm") - deleting it, the flutes followed the rim, full height. 16 flutes and bore 8: 33,409.439 shown, hand 33,409.553 - the 0.114 difference is all in Revolve 1, which reads 38,288.16 against pi x 12187.5 = 38,288.271 (N7). Flutes on the rim (229.566 each, = integration), tapped hole into the bore: intent held.
- STEP: MANIFOLD_SOLID_BREP('knob'); re-import 33,409.44 (= 33,409.439), row "knob".
- Tree: Plane 1 · Part 1 > Revolve 1 (Sketch 1), Fillet 1, Cut 1 (Extrude 1, D sketch), Cut 2 (Extrude 2, Sketch 2), Circular Pattern 1, Hole 1 (M4 tapped) (Sketch 3).

### Bearing cap: finished (parts/cap.solid; parts/cap-v1.solid, parts/cap-changed.solid)
- Built: typed profile revolved (65,345.127); bore circle 25 on the bottom face, Cut 15 (57,982.019); O-ring groove circles 53/47 on the bottom face, Cut 2 (57,039.542, hand 57,039.541); one Point on PCD 31 + Hole Counterbore M6 (6.6 / 11 / 6.8) + Circular Pattern 4 of the Hole, because Sketch Ring refuses points (N4) (54,303.049); Fillet 2 (54,413.329, hand +110.280); Chamfer 1 (54,351.545, hand -61.785); grease hole Plane Right 30 + Point at 18 + Hole 4.
- Two clashes in the brief, both shown truthfully by the app: the 11 mm counterbore 6.8 deep in an 8 mm flange breaks into the O-ring groove (one hole removes 684.123; hand 687.273 - 3.157 overlap = 684.116 by grid integration); and a 4 mm hole 10 above the flange top (16..20) passes over the 15 deep bore, so Up to Next is refused: "Up to Next finds no void: the drill would go through the part. Choose Through All, or Blind with a depth." I used Blind 20 to the axis: 54,100.532 (hand S(20,2) = 251.013 -> 54,100.532).
- Hard changes (flange 100, PCD 80, boss 30, bore 30): 86,033.975 = hand 86,033.975. Holes on their circle and counterbored, groove unchanged, grease hole still at 18 (10 above the flange): intent held.
- Roll Back to Hole 1, Chamfer 2 inserted, Roll Forward: right at each step. Chamfer 1 = 25 on purpose: clear failure, stock passed on, Undo/Redo/Undo clean. Save/quit/reopen, crash + Open Recovered, the three close answers, Save + Quit at once twice: all kept the work.
- STEP: 'cap'; re-import 85,877.942 = same.
- Tree: Plane 1 · Part 1 > Revolve 1 (Sketch 1), Cut 1 (Extrude 1, Sketch 2), Cut 2 (Extrude 2, Sketch 3), Chamfer 2, Hole 1 (M6 counterbore) (Sketch 4), Circular Pattern 1, Fillet 1, Chamfer 1, Hole 2 (Sketch 5).

### U channel: finished, with one change to the brief (parts/channel.solid; parts/channel-v1.solid, parts/channel-changed.solid, parts/channel-touching-slots.solid)
- Built: typed U profile, Midpoint to origin, Equal flange heights, web distance, Sketch Fillet R3 on the inside corners (area 405.863), Extrude 200 Both sides (81,172.567); one slot on the web face + Sketch Row 8 x 20 along, second direction 2 x 24 (16 slots), Cut Through All; two Points on the +X flange face dimensioned 15 from the top edge and 25 from each end, Hole 9 Through All (through both flanges); notch rectangle snapped to the end edge, 20 x 10, corner 10 from the axis, Cut Through All.
- The brief's slots (14 between centres, 6 wide, 20 pitch) touch end to end: the cut is "approximate: the sketch outlines touch or cross" (about 75,788; hand 75,783.40), a known problem - and then Sketch on Face says "This face has no lasting name. Its sketch plane is fixed", so nothing later could follow the part. I set 13.9 between centres: exact.
- Expected vs shown: 81,172.567 / 81,172.567; slots 75,812.200 / 75,812.199; holes 75,048.792 / 75,048.792; notch 74,448.792 / 74,448.792.
- Hard changes: length 300, grid 12 along (Edit Sketch Row; seed moved by hand to re-centre), flange 60, wall 4: 195,020.239 / 195,020.238. Flange holes 25 from the new ends and ~15 from the new top edge through both flanges, notch on the middle of the end: intent held.
- STEP: 'channel'; re-import 195,020.238 = same.
- Tree: Part 1 > Extrude 1 (Sketch 1), Cut 1 (Extrude 2, Sketch 2), Hole 1 (Sketch 3), Cut 2 (Extrude 3, Sketch 4).

## Findings of kinds (b) and (c), worst first

**N1 (c, LOSES WORK: the command is dropped) - New features are dropped with "Exact geometry timed out. Try the build again." on a busy machine, and nothing in the window retries.**
- Steps A (cover): copy old/cover-v1.solid (exact 50,774.978), Top, click the plate top inside the rim, press Hole. After a few seconds: "Exact geometry timed out. Try the build again." - no Hole row at all. Then Mirror, Front plane: "Mirror 3 could not be built: Exact geometry timed out..." (parts/cover-fresh-hole-timeout.solid). On the cover with a Hole 2 made earlier, Mirror of Hole 2 on Right or Front plane: dropped at 5-6 s, no row, same after save, quit and reopen (parts/cover-mirror-timeout.solid). An Extrude Cut of a 10 mm circle sketched on a plane 20 above Top: dropped, no row (parts/cover-planecut-timeout.solid).
- Steps B (cap, ten features): copy parts/cap.solid, Top, click the flange top, Sketch on Face, Circle 6, Finish, Extrude Cut: "Building Extrude Cut" then at 6 s "Exact geometry timed out. Try the build again.", no Cut row; again after a fresh start. A circle on a plane 50 above: 16 s, then dropped, twice. The same cap took holes, fillet, chamfer and pattern half an hour earlier.
- Control: a new 60 x 40 x 10 box takes the same cut in 2 s.
- Load average 5 to 8 at the time.
- Should (by v0.31.1's own words): the build goes on in the background and only a build past two minutes of CPU is given up; and v0.31.2: a build stopped by its elapsed limit tells you to save and reopen. Here the feature is never created, the message offers nothing, and save/reopen does not help because there is nothing to rebuild.

**N2 (c) - Hole from a point on a plane, Reverse Direction + Up to Next into a round bore: "Hole 1 failed. Exact geometry timed out" every time, part shown approximate.**
- Steps: knob (parts/knob-hole-timeout.solid): Plane 1 (Right, +-20), Sketch 3 with one Point 3 up on the axis, Hole 1 Tapped M4 Up to Next (drills into the flat side, exact 21,950.969). Tick Reverse Direction: "The hole drills from the other side. Hole 1 failed. Exact geometry timed out. Try the build again. Showing Circular Pattern 1", "about 22051 mm3 (approximate)" though the pattern alone is exact 22,036.265. Same after save, quit, reopen, and with the plane on either side.
- Blind 10 instead builds exact at once (21,954.235 = hand). So it is the Up to Next calculation, not the geometry.
- Should: an exact hole into the round side of the bore, as the non-reversed one is.

**N3 (b, blocks the first design change) - A closed outline typed segment by segment keeps every length and angle: it is over-defined by two, and the first resize is refused.**
- Steps: Sketch Front, click origin, type "12.5 0", "6 90", "7.5 0", "18 90", "20 180", "24 270" (Return after each). "Fully constrained". Edit Sketch, Length 3 = 7.5 -> 12.5: "Refused: the constraints cannot all hold. Conflicts with Length 1 = 12.5 mm, Angle 1 = 0° ... Angle 6 = 270°".
- Deleting two lengths still leaves it "Fully constrained" (cap, channel), which shows the redundancy.
- Should: drop the closing segment's dimensions (or make them driven), or give Horizontal/Vertical relations instead of absolute angles, as SolidWorks does.
- Related: a redundant Distance 20 added to a circle already "Point on" the rim was accepted silently ("Dimension added", DOF unchanged) and failed the flutes on the next resize.

**N4 (b, stopped) - Sketch Ring will not pattern a Point, so Hole Wizard positions on a pitch circle cannot be ringed.**
- Steps: cap, sketch on the flange top, Point at 31 on the X axis, Pick the point, Shift-pick the origin, Sketch Ring, Apply Ring: "Sketch Ring copies curves. Pick drawing curves and keep just one point as the ring centre."
- Workaround: one point, Hole, then Circular Pattern of the Hole (worked; intent held at PCD 80).

**N5 (b, silently a different part) - Revolve with no centreline takes the horizontal axis without asking.** Knob profile with its left edge on the vertical axis: Revolve -> Axis "Horizontal axis", 35,342.917 mm3 (the profile spun about X). SolidWorks asks for an axis. The list offers "vertical" / "Horizontal axis" (inconsistent capitals).

**N6 (b) - A Hole from a point on a plane drills from the side the sketch faces, not from where the plane is.** Plane Right +20 or -20: the hole enters at +X both times (pics/knob-hole-bottom.png, plane drawn right; pics/knob-plane-m20.png, plane drawn left, hole still right). The changelog says the axis is a line, but a SW user who puts the plane on the far side expects the hole there.

**N7 (c, small wrong number) - After an edit, an exact Revolve reads 0.11 mm3 low.** Knob, Length 3 = 7.5 -> 12.5 (after deleting Length 5): Revolve 1 "volume 38288.16 mm3", exact by its label; pi x 12187.5 = 38,288.271. The saved points are exact to 1e-13. Every later volume carries the 0.11 (final 33,409.439 against 33,409.553). The 40 mm head read exactly. parts/knob.solid.

**N8 (b, slowed every sketch) - Dimension labels win the pick over the geometry under them, with Marks on or off.** Clicking the hole point picked "Distance Point 1 to Horizontal axis = 0 mm"; clicking an inside corner picked "Distance Point 5 to Line 1"; clicking the slot's line picked "Distance 1 = 14 mm" and its arc "R3". I zoomed in every time.

**N9 (b, slowed) - Wheel zoom in a sketch zooms about the sketch origin, not the pointer.** pics/ch-zoom2.png: the pointer on the slot, the slot pushed off the screen. The README says "zoom at the pointer". Needed a right-drag pan.

**N10 (b) - Horizontal/Vertical between two points refused**: "Horizontal needs one or more lines". SolidWorks allows it (used to put the flute centre level with the origin).

**N11 (b, minor) - Delete on a base feature gives a confusing message**: select Revolve 1, Delete: "Revolve 1 is used by Fillet 1. Remove Feature takes Fillet 1 off and keeps Revolve 1." Nothing is deleted, which is safe, but the sentence reads backwards. SW asks whether to delete the children too.

**N12 (b, minor) - On opening a file the view is empty for several seconds; a Fit pressed then fits only the planes** (pics/capp-front.png, cover-top.png).

**N13 (c, minor) - A `.solid.<pid>.0.saving` copy of the Recent list was left in the data folder by a clean close with the close bar's Save** (pid 83381, logs/cap4.log); later starts removed it.

**N14 (b, minor) - Typed sizes are not dimensions**: a circle of typed Size 6 leaves its radius free (1 DOF); a slot of typed width leaves 4 DOF. SW users expect a typed value to stick.

Known problems hit (one line each): two touching slots make the part approximate (the brief's slot grid); Hole does not make its own plane over a round face.

## Claims of the top five changelog entries

| Entry | Claim | Verdict |
|---|---|---|
| v0.32 | Hole into a round face from a point on a plane | works (knob, cap) |
| v0.32 | Hole Depth list Blind / Through All / Up to Next; Up to Next ends in the bore; drill through a solid block refused | works; **does not** with Reverse Direction into a round bore (N2) |
| v0.32 | Counterbore/Countersink on a round entry refused in words | works |
| v0.32 | From two edges takes any parallel edge of the part, follows resize | works |
| v0.32 | Hole shown while edges are picked | works |
| v0.32 | Round face + Hole explains the way | works |
| v0.32 | Review F repairs in sketch-point holes | not tried |
| v0.32 | Files version 32 | works (knob.solid is 32) |
| v0.31.3 | Approximate volume right when holes touch | works (about 75,788 vs 75,783.4) |
| v0.31.3 | Triangle cut checked against stock and tools | not tried |
| v0.31.3 | Clicked dimension stores no solver noise | works (values clicked read 12, 77, 14; a clicked 20.022 was a true 20.022) |
| v0.31.2 | Mirrored/patterned cut stays exact with later features | not tried |
| v0.31.2 | Loose piece reported | not tried |
| v0.31.2 | Partial Revolve checked | not tried |
| v0.31.2 | Elapsed-limit timeout tells you to save and reopen | **does not**: "Try the build again", nothing else (N1, N2) |
| v0.31.2 | Up to Next sphere/chord cases | not tried |
| v0.31.2 | Line: typed length and angle chain, closes, keeps dimensions | works (but N3) |
| v0.31.2 | Origin and points take pick priority; Coincident to origin | works for curves; dimension labels still win (N8) |
| v0.31.2 | Sketch Row: Return moves to Spacing, Second direction, editable rows | works |
| v0.31.2 | Row/Ring explain a free-standing point | works (but a ring cannot copy a point, N4) |
| v0.31.2 | Part fields hidden while sketching | works |
| v0.31.2 | Extrude Cut from a free plane finds the part | not judged (N1) |
| v0.31.2 | Alt slot keeps its own relations | works |
| v0.31.2 | Volumes table / parity test | not tried (developer tools) |
| v0.31.2 | Quit held by a Save | works (two Save + Quit at once kept both saves) |
| v0.31.2 | Countersink presets ISO 15065; Size list | works |
| v0.31.2 | STEP named after the part | works |
| v0.31.2 | Recovery time local | works |
| v0.31.2 | Mirror copy that misses says so | works |
| v0.31.2 | Position fields name the part | works for features; **does not** for sketches ("Sketch 1 position in Revolve 1 (Part 1, mm)") |
| v0.31.2 | Copies named as copies | not tried |
| v0.31.2 | Rib row lights only the rib | not tried |
| v0.31.2 | Second press while building ignored | works (Mirror) |
| v0.31.1 | Resized profile stays exact (pillow 160) | works |
| v0.31.1 | Revolve with an edge on the axis exact | works (N7 after an edit) |
| v0.31.1 | Up to Next through the first wall | works |
| v0.31.1 | Pattern of cuts no longer times out (12/16 flutes) | works |
| v0.31.1 | Many-hole sketches faster | not tried |
| v0.31.1 | Exact build past 5 s goes on in the background | **does not** for new Hole / Cut / Mirror on a busy machine (N1) |
| v0.31 | Hole at the points of a sketch, kinds and sizes | works |
| v0.31 | Sketch points / Edit points | not tried |
| v0.31 | Holes follow their points and edges | works (cap PCD 62 -> 80, channel 300 long) |
| v0.31 | A point off the part fails and is named | works (as Up to Next "no void"; point-not-over-part not tried) |
| v0.31 | Faces named by point | not tried |
| v0.31 | More than 32 holes exact | not tried |

## What I reached for and did not find (most costly first)

1. A way to make a dropped feature build: SW's Rebuild (Ctrl+B / Ctrl+Q). "Try the build again" with nothing to press - 6 times; **stopped** each time (N1, N2).
2. Circular sketch pattern of Hole Wizard points - 1 time; **stopped**, used a feature pattern.
3. Typed sketch lines that do not over-define (SW gives H/V relations, no closing dimension) - 3 parts; **slowed**, deleted two dimensions each time.
4. Selecting geometry under a dimension label (or dragging the label away) - 5 times; **slowed**, zoomed in.
5. Zoom to the pointer in a sketch - 2 times; **slowed**, panned.
6. Hole Wizard directly on a cylinder (or a plane made by the Hole) - 2 times; slowed (plane, sketch, point, then Reverse that failed).
7. Revolve asking for its axis - 2 times; surprised (it took the wrong one once).
8. Horizontal/Vertical between two points - 1 time; slowed.
9. Up To Surface / Up To Vertex / Mid Plane by name - 2 times; only surprised.
10. Delete a base feature with its children (SW's "Also delete child features") - 1 time; only surprised.

## What worked well enough that a SolidWorks user would not notice it

- Every exact volume I checked matched my hand figure to 0.001 mm3, except N7; three finished parts and three STEP round trips identical, named after the part.
- Typed line chains, origin picks, Midpoint/Equal, Sketch Fillet on two corners, Trim for a D profile.
- Sketch Row with a second direction, and editing its Count afterwards; 16 linked slots following one dimension.
- Holes at sketch points dimensioned to the face's edges, through both flanges, following a 300 mm length and a 60 mm flange.
- Hole Kind/Size presets (M6 counterbore, M4 tapped), the round-face refusals in plain words, Up to Next "no void" refusal.
- Roll Back + insert + Roll Forward; a failed chamfer passing the stock on; Undo/Redo; the close bar; crash recovery in local time; Open Anyway/Cancel for a file open elsewhere; "abc" and "-5" refused in words.

## My marks

- **It does what it says: 18 of 25.** All three parts finished and the hard changes held their intent, and most v0.31-v0.32 claims work; but the background exact build claim fails badly - new Holes, Cuts and Mirrors are dropped - and Reverse + Up to Next fails.
- **It tells the truth: 20 of 25.** Volumes are right to the third decimal almost everywhere and every refusal I met was honest; but a feature that is dropped leaves only a status line, a Revolve reads 0.11 mm3 low after an edit, and Revolve silently took the wrong axis once.
- **A SolidWorks user needs no guide: 13 of 20.** Sketching is now close to habit (chains, origin, rows), but over-defined typed profiles, labels stealing picks, zoom about the origin, no ring of points and the five-step radial hole each need a hint.

## What I did not get to

- F8 (cut from a free plane finding its part) could not be judged because of N1.
- Rib row lighting, patterned-copy names in Measure, "Edit points", faces named by point, >32 holes, a two-direction feature Linear Pattern.
- Distance between two part edges by two clicks (last time's #9).
- Expressions in fields (`1in + 2mm`), Section, Measure on the new parts.
- The full ten minutes of trying to confuse it: done were bad values ("abc", -5, 0, a 30 mm fillet on a 25 rim), deleting the base feature, the same file opened twice, Save + Quit at once, a double Mirror press.

## Working notes (raw, as I go)

- F6 (typed line chain): Sketch Front, Line, click origin, type "12.5 0" Return, "6 90", "7.5 0", "18 90", "20 180", "24 270": chain continues, closes, "Fully constrained", area 435. REPAIRED. Dimensions are Length + absolute Angle pairs (no Horizontal/Vertical relations) - a SW user would expect H/V.
- Revolve with no centreline: silently takes "Horizontal axis" (volume 35342.917 = profile about X) though the profile has an edge on the vertical axis. SW asks for an axis. Choose axis list offers "vertical" / "Horizontal axis". (b)
- F2 Revolve exact: vertical axis -> 25,564.71 (hand pi*8137.5 = 25,564.71), exact after reopen. REPAIRED.
- Fillet 4 on head top edge: 25,152.504 (hand 25,152.504). Fillet default radius 2, typed 4.
- D bore: circle on the bottom face by typed size 6 leaves 1 DOF (typed size is not a dimension). Line + Trim x3 works. Dimension click near arc/line junction gave "Distance 1 = 3 mm" centre-to-arc (acts as radius). Flat dimension: Distance Point 1 to Line 1. 2.5 -> area 27.149 (hand 27.149). Cut Blind 14: 24,772.418 (hand 24,772.42).
- My slip: after a Dimension the Value field is the 3rd field, under the sketch Name; my typed 2.5 renamed the sketch to "2.5" (status "Renamed to 2.5"). Undoable, but the Name field directly above Value invites it.
- Flute: circle snapped "Point on" the rim; Distance 20 added without reducing DOF (redundant but accepted silently); Horizontal between the centre and origin refused: "Horizontal needs one or more lines" (SW allows Horizontal between two points). Cut Blind 18: 24,544.406 (as last visit).
- F3 Circular Pattern 12: axis Y found by itself; exact 22,036.265 in about 30 s wall (hand 24,772.418 - 12 x 228.012 = 22,036.27). REPAIRED.
- Radial M4 tapped hole: Plane (Right, -20), Sketch on Face, Point (0,3) dimensioned 3 and 0 to axes, Hole -> default Simple Through All 5. Tapped/M4/Up to Next -> 21,950.969 (removal 85.296 = hand for the FLAT side: S(12.5,1.65) - pi r^2 2.5 = 85.296).
- The drill side does not follow the plane: plane at Right -20 or +20 both drill from +X (Bottom wireframe pics/knob-hole-bottom.png and pics/knob-plane-m20.png: plane drawn left, hole on the right). (b)
- Reverse Direction to reach the round side of the bore with Up to Next: "Hole 1 failed. Exact geometry timed out. Try the build again. Showing Circular Pattern 1"; part shows "about 22051 mm3 (approximate)" (the exact pattern was 22,036.265). Same after save, quit, reopen; same with plane at -20. File parts/knob-hole-timeout.solid. Blind 10 instead works: 21,954.235 (hand round side 82.031 removed -> 21,954.234). (c)
- Knob hard change head 40 -> 50: Length 3 = 7.5 -> 12.5 is REFUSED: "the constraints cannot all hold. Conflicts with Length 1 ... Angle 6". A closed chain typed with lengths keeps all six lengths and angles, so it is over-defined by two; I had to delete Length 5 first. (b) design-intent trap of the F6 repair.
- My flute sketch had both "Point on" the rim and a Distance 20 the app accepted without calling it redundant; at head 50 it failed "Sketch 2: The part references conflict with Distance 1 = 20 mm." and Circular Pattern 1 failed. Clear message; deleting the distance fixed it and the flutes followed the rim.
- Head 50: Revolve 1 reads 38,288.16 mm3, exact by its label, where pi x 12187.5 = 38,288.271 (saved points exact to 1e-13). 0.11 mm3 low and carried into every later volume (final 33,409.439 vs hand 33,409.553). At head 40 the same profile read exactly. (c, small)
- 16 flutes, bore 8: flutes on the rim and full height (each 229.566 = hand by integration 229.566), hole still into the bore. Intent held except my own redundant dimension.
- Label "Sketch 1 position in Revolve 1 (Part 1, mm)" / "Sketch 2 position in Extrude 2 (Part 1, mm)": the old F14 label survives for sketches.
- CAP built (parts/cap-v1.solid): profile typed (40 0 / 8 90 / 20 180 / 20 90 / 20 180 / 28 270), area 720; I deleted Length 3 and Length 6 so boss dia and height drive (still "Fully constrained" after deleting two - the typed chain is over-defined by two). Revolve vertical 65,345.127 (hand pi*20800 = 65,345.127). Bore circle 25 on bottom face, Cut 15: 57,982.019 (hand). Groove circles 53 and 47, Cut 2: 57,039.542 (hand 57,039.541).
- Holes: Sketch Ring REFUSES a Point: "Sketch Ring copies curves. Pick drawing curves and keep just one point as the ring centre." So Hole Wizard positions on a PCD cannot be ringed in the sketch. (b) Also the "0" dimension label sat on the point, and every click on the point picked the label (old F10 side), even with Marks off. Workaround: one point (Distance 31 + Point on Horizontal axis), Hole Counterbore M6 (6.6 / 11 / 6.8 deep), Circular Pattern 4 of the Hole.
- One M6 counterbore removes 684.123; hand 687.273 minus 3.157 where the 11 mm counterbore (to 6.8 deep in an 8 mm flange) breaks into the O-ring groove = 684.116 (grid integration). The brief's numbers clash; the app is right and does not warn (SW does not either).
- Pattern x4: 54,303.049 (hand 54,303.05). Fillet 2 junction: 54,413.329 (hand +110.281). Chamfer 1 boss top: 54,351.545 (hand -61.785). Edges picked in Iso, named "Revolve 1 edge (Line 3 / Line 4)".
- Grease hole: Plane Right 30, point at 18 / 0, Hole 4 Up to Next -> "Hole 2: Up to Next finds no void: the drill would go through the part. Choose Through All, or Blind with a depth." Right: at 10 above the flange the 4 mm hole (y 16..20) passes over the 15 deep bore (ends y 15) - the brief's numbers cannot reach the bore. Used Blind 20 (to the axis): 54,100.532 (hand S(20,2) = 251.013 removed -> 54,100.532).
- Cap hard changes (flange R40->50, boss 20->30, bore 25->30, PCD 31->40): 86,033.975 = hand 86,033.975 exactly (counterbores no longer clash with the groove). Holes on their circle and counterbored, groove where it was, grease hole still at 18 (sketch on a plane is absolute; flange top fixed at 8). Intent held.
- Roll Back to Hole 1 (88,985.612 shown, hand), Chamfer 1 mm on the flange top edge inserted as Chamfer 2 above Hole 1 (88,829.579, hand -156.033), Roll Forward 85,877.942 (hand). Works.
- Chamfer 1 = 25 on purpose: "Chamfer 1 could not be built: A 25 mm chamfer reaches across the centre of this 20.000 mm radius rim." Row "(failed)", stock passed on: Hole 2 builds, 85,939.727 (= +61.785). Undo restores, Redo re-fails, Undo again. Works.
- Save, quit, reopen: same 85,877.942. Crash after an unsaved edit: "Recover cap.solid from less than a minute ago (19:12:56)?" - LOCAL time now (F12 repaired); Open Recovered gives the edit back (85,414.034), title "cap.solid *".
- Close with unsaved changes: Cancel keeps the window; Do Not Save closes, recovery folder empty; Save writes and closes (reopened value right). Save then Quit at once, twice: both saves landed.
- A stray `.solid.83381.0.saving` (a copy of the Recent list) was left in the data folder by the run I closed with the close bar's Save (pid 83381, a clean close, not a crash). (c minor; the changelog lists it only for an unclean end)
- STEP: cap.step and knob.step: MANIFOLD_SOLID_BREP('cap') / PRODUCT('cap'), 'knob' (F12 STEP name repaired). Re-import: cap 85,877.942 = same; knob 33,409.44 = same (import took >10 s, "Importing STEP ..."). Tree row named "cap" / "knob".
- CHANNEL: profile typed from a click at (-30,0) (snapped), 8 typed segments, area 402 (hand 2400-1998). Midpoint Origin/Line 1 (origin picked where the line passes - F12 side REPAIRED, but only after turning Marks off: with Marks on the click picked "Angle 5"). Deleted L4,L5,L6,L8, added Equal(Line 2, Line 8) and web distance 3 (Shift-click line, click line): "Dimension added (some already implied ...)" yet fully constrained. Sketch Fillet on the 2 inside corners: default 7, typed 3. Extrude 200 Both sides: 81,172.567 (hand 405.8628 x 200).
- Picking in a sketch: dimension labels sit on points/corners and win the click (P5 under its "3", the hole point under its "0"), with Marks on or off. I zoomed in to pick. (b)
- Wheel zoom in a sketch zooms about the sketch origin, not the pointer (pics/ch-zoom2.png: pointer at the slot, slot pushed off screen). README says "zoom at the pointer". Needed a right-drag pan. (b)
- Slot: two centre clicks + width 6 typed; 4 DOF left (typed width not a dimension). Dimensioned 14 / R3 / 12 / 77. Selecting the slot's 4 curves at fit zoom picked the "14" and "R3" labels instead; had to zoom.
- Sketch Row with Second direction: Count 8 Spacing 20 Direction Y, Second Count 2 Spacing 24 (no second Direction field; it took X): "Created 60 linked sketch curves", 16 slots, area 1,796.389 (hand). Works well.
- The brief's slots (14 between centres + 6 wide = 20 long, at 20 pitch) touch end to end: Cut Through All "approximate: the sketch outlines touch or cross", about 75,788 (hand 75,783.40). Known problem. Consequence not in the known list: Sketch on Face on that part says "This face has no lasting name. Its sketch plane is fixed." so nothing later can follow the part (parts/channel-touching-slots.solid). I changed Distance 1 to 13.9: all 16 linked slots followed, exact 75,812.199 (hand 75,812.200).
- Flange holes: Sketch on the +X flange face, two Points dimensioned to the face's top edge (15) and end edges (25): "Added Distance Point 1 to Line 1 = 15 mm" etc. Hole 9 Through All goes through both flanges: 75,048.792 (hand -4 x 190.852 = 763.407).
- Notch: Rectangle snapped to the end edge ("Point on: Point 5, Line 1"), width 20, depth 10 to the edge, corner 10 from the vertical axis; clicked width read 20.022 until typed. Cut Through All: 74,448.792 (hand -600). Tree: Part 1 > Extrude 1, Cut 1 (slots), Hole 1, Cut 2 (notch).
- Channel hard changes: Extrude 1 200 -> 300: 115,035.075 (hand). Slot row: picking the middle of a copied slot's line opens "Edit Sketch Row" (Count 8, Spacing 20, Direction Y, Second Count 2): Count 12 + Apply Row -> "Updated the sketch row." (F10 REPAIRED). Grid centring needs the seed moved by hand (77 -> 116.95), as in SW without a symmetric pattern. Flange 40 -> 60 and wall 3 -> 4 (Length 2, Length 3, Length 7, web distance): 195,020.238 (hand 195,020.239). Holes 25 from the new ends and about 15 from the new top edge (Right view pics/ch-right-changed.png, measured on the picture), 4 x 4 mm of flange cut; notch at the new end, middle. Intent held.
- Channel STEP: MANIFOLD_SOLID_BREP('channel'); re-import 195,020.238 = same.
- F1 pillow (copy of old/pillow-v1.solid): Length 1 120 -> 160 and the 60 -> 80: 215,555.398 exact (= changelog, = 191,555.398 + 40x12x50). Boss centre 45 -> 60: exact 260,909.59, nothing failed. REPAIRED. (parts/pillow-160-h60.solid)
- F4 Up to Next (copy of old/enclosure.solid): rectangle on the back wall next to the opening, Up to Next: 594.417 removed = 198.139 x 3 exact (77,379.357). REPAIRED. Side step: the same rectangle further left over an inside screw boss: "Cut 4 failed. Up to Next would change the side of Extrude 2 along Circle 1 beyond the first wall. Choose Blind or Up to Face." - honest refusal (Blind 10 there cut 782 = wall + boss).
- F5/F11 (copy of old/cover-v1.solid): click plate top inside the rim, Hole, From two edges: the new hole is drawn while edges are picked (F11 REPAIRED, pics/cover-f11.png). Picked the plate's outer left edge and outer bottom edge under the rim: Edge 1 = 48, Edge 2 = 12, right (F5 REPAIRED). Cover 150 -> 180: hole stays 48 from the left edge (pics/cover-180.png). Once the Edge 1/2 fields were drawn empty right after the rebuild; a regrab showed them.
- F14: Size list now M2 ... M12, M3.5, M7 (REPAIRED). The old M4 countersink reads "M4 custom" 8.3; choosing M4 gives 9.4 (REPAIRED). Mirror pressed twice: "Mirror is still being built. Wait for it to finish..." (REPAIRED).
- NEW (c): Mirror of a 5 mm through Hole (Hole 2) on the cover, Right plane or Front plane: after 5 to 6 s the status says "Exact geometry timed out. Try the build again." and NO Mirror row is created; the command is simply lost. Same after save, quit, reopen. parts/cover-mirror-timeout.solid. Load average 7 to 8. The v0.31.1 claim is that a build past its first 5 s goes on in the background for up to two minutes of CPU; here it is dropped at 5 s.
- NEW (c), same cause, worse: on a fresh copy of old/cover-v1.solid (exact 50,774.978), click the plate top, Hole: "Exact geometry timed out. Try the build again." and NO Hole row at all (19:41:03). Then Mirror (Front plane) -> "Mirror 3 could not be built: Exact geometry timed out..." -> "Mirror 3 (failed)". On my modified cover an Extrude Cut of a 10 mm circle from a sketch on Plane 1 (20 above Top) also ended "Exact geometry timed out" with no Cut row (parts/cover-planecut-timeout.solid). Twenty minutes earlier the same Hole on the same cover was created in about 10 s. So on a busy machine (load 5 to 8) a new Hole/Mirror/Cut on the vented cover is dropped at its first 5 s, and the window offers no way to "try again". F8 itself (the cut finding its part) could therefore not be judged.
- F13: while editing a sketch, clicking the vertical axis says "Selected Vertical axis" and the panel shows no Position fields. REPAIRED.
- The timeout is not the cover's alone. On copies of my finished cap (parts/cap.solid, which at 19:05-19:15 took holes, a fillet, a chamfer and a pattern without trouble), at 19:43-19:46 three new cuts were all dropped with "Exact geometry timed out. Try the build again." and no tree row: a 8 mm circle on a plane 50 above Top, Extrude Cut (twice; 16 s of "Building Extrude Cut", then dropped), and a 6 mm circle on the flange's top face, Extrude Cut (6 s, also after a fresh start, parts/cap-probe2.solid not saved). Load average 5 to 7. Control: on a new 60x40x10 box the same circle cut worked in 2 s (23,717.257 = 24,000 - pi x 9 x 10). So on a busy machine a part of ten features cannot take a new feature at all. (c) - the command is lost; the sketch stays.
- F7: click the round boss, Hole -> "A hole on a round face is drilled from a point on a plane over it: press Plane ..., Sketch on Face with the plane selected, Point ..., Finish Sketch, then Hole". REPAIRED BUT: five steps, and the drill side ignores which side the plane is on (knob).
- F8: could not be judged on the cap (all new cuts dropped, above).
- Opening a file: for several seconds the view shows nothing but planes; a Fit pressed then fits the planes only (pics/capp-front.png vs capp-front2.png). (b, minor)
