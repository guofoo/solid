# Fourth by-hand session on Solid (build of 2026-12-02 13:16, v0.30.6 release check)

**No: a SolidWorks user still needs a guide. The first thing that trips them is the sketch: a typed line length places one segment and ends the chain, the origin cannot be picked where a line passes over it, and a size typed for a circle or rectangle is not a dimension. The first thing that hurts them is worse: editing one dimension of a fully defined profile can turn the base extrusion "approximate" and make five later features fail.**

All paths below are relative to this folder: /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/tester4 . Parts are in `parts/`, pictures in `pics/`, STEP files in `out/`. The app was the fixed build in .worktrees/tester. Each instance was started hidden with private SOLID_DATA_DIR and SOLID_LOCK_DIR, and each was stopped with quit, close or crash. pgrep shows no process left. The session ran about 2 h 40 min, well over the 100 minutes the brief allowed.

## This morning's twelve findings

| # | Verdict | What I saw, and one step to the side |
|---|---|---|
| 1 Rib over a filleted corner | **Repaired** | I rebuilt it from scratch in parts/f1.solid: L 60/6/60/6, 80 Both sides, Fillet 5, Plane -10 and Rib 6. It reads 57,817.013 exact (hand 57,817.01), and `--export-step` exports 1 body. Side steps: Fillet 12 gives 59,706.797 (hand 59,706.80) and Thickness 10 gives 61,383.187 (hand 61,383.19). After the rib, a Hole on the base with From two edges works and lands in the right place (pics/f1-hole3.png). The pillow block's gussets over 3 mm fillets were exact too. |
| 2 Slot dimensioned to part edges fails when the part grows | **Repaired** | On the old bracket I changed the depth 120 → 160 → 70 → 100. Nothing failed and the slots kept 20 from the end (pics/b2-depth160.png, b2-depth70.png). |
| 3 Hole placed with Centre does not stay centred | **Repaired** | Old enclosure: I pressed Centre and changed the outline 140 → 100. The hole sits on the boss axis (Measure axis to axis: 0 mm). Side step: I moved one boss 5 mm. The seed hole followed, but both Mirrors failed with "Hole copy 2: The face is no longer at the stored point. Pick it again.", and nothing in the window lets you pick it. All three copies vanished. |
| 4 From two edges never finishes while rolled back | **Repaired** | Rib 1 Roll Back, Left view, Hole 7, From two edges: both picks were accepted and the edges edited to 20 and 20. The hole survives Roll Forward (pics/b4-e2.png). |
| 5 Measure between hole axes wrong | **Repaired** | Flange: adjacent holes read 47.5, opposite holes 95, counterbore seat to drill rim 95 and bore to hole 47.5. All are right, and the guide is drawn (pics/m5-a.png). The patterned copy is still labelled "Hole 1". |
| 6 Up to Next on a rounded shell | **Repaired, but** | On the old enclosure I sketched a 20x10 rectangle on the flat back wall, then Extrude Cut with End set to Up to Next. It was **refused**: "Up to Next could not clear the curved face (the blend of Chamfer 1)". Chamfer 1 is the 1 mm chamfer on the bottom outer edge, far from the profile. The same cut inserted with Roll Back before the chamfer works (600 mm3) and survives Roll Forward. On the pillow block, Up to Next from a reference plane down to the bore was refused for "the side of Extrude 1 along Arc 1". |
| 7 Mirror takes the Right plane silently | **Repaired** | A bar asks: Plane ▾ / Front plane / Top plane / Right plane / Cancel Mirror (pics/pb-mirror-ask.png). A redundant mirror says "The copies remove no additional material". |
| 8 Click on a part edge adds a driving Length | **Repaired** | The click now adds "Length 2 = 100 mm (reference)", drawn as (100), and it reads 110 after the part grows. Clicking edge A and then edge B gives two lengths, not the distance between them; the distance needs Shift. |
| 9 Sketch Row ignores "5 8 X" | **Repaired** (now a panel) | Sketch Row now has Count, Spacing and a Direction list. But Return in Count applies the row at once with the default spacing of 10. Once applied, the row cannot be edited as a row (no Count or Spacing on a copy). |
| 10 Centre Rectangle snapped leaves no relation | **Repaired** | The snapped centre keeps an "On" relation to the edge. A Centre Rectangle clicked on the sketch origin of a Top sketch still leaves 2 degrees of freedom: the centre is not tied to the origin. |
| 11 No Select Other; hidden edge not pickable | **Repaired** | Right-click, Select Other lists "1. Flat face … (the top …)" and "2. … (the bottom …)". In Wireframe I picked the rear pedestal junction edge directly. |
| 12 Minor items | **Repaired, but** | Closing with unsaved changes now asks in the window: Save / Do Not Save / Cancel, and all three work. A reversed cut into air says "The cut removes no material". The status names the face. Used sketches are hidden. **Not repaired:** the recovery offer still gives UTC ("from less than a minute ago (22:22:39 UTC)" at 14:22 local), and a STEP solid is still named after the last feature (MANIFOLD_SOLID_BREP('Rib 1'), PRODUCT('Solid')). |

Count: **10 repaired, 2 repaired but (6 and 12), 0 not repaired.**

## The three new parts

### Pillow block: finished (parts/pillow-v1.solid)
- Expected 191,555.398 by hand; shown 191,555.398 exact. Every step matched by hand: extrude 193,580.197, fillets +193.142, rib 1,584.549 each, slot 2,460.398 each, oil hole 354.192 (numerical), chamfers 56.025 each.
- How it was built. One Front profile (lines, a 3-point arc, tangents, a circle) dimensioned to the axes with 0 mm dimensions. Extrude 50 Both sides. Fillet 3 on both junctions, picked in Wireframe. Rib on Front at (30,32)-(50,12), thickness 8, then Mirror on the Right plane. A slot on the base top, dimensioned 40 / 10 / R5.5, Through All, then Mirror on Right. The oil hole: Plane 75 from Top, a 6 mm circle, Extrude Cut Blind 13 (see findings F7 and F8). A 1 mm chamfer on both bore edges.
- Hard changes:
  - Bore 35 → 40 and depth 50 → 70 held. 248,503.239 = hand 248,503.239. The gussets stayed mirrored against the pedestal and the slots stayed 45 from the middle.
  - **Base 120 → 160: design intent lost** (finding F1). **Boss centre 45 → 60: same.**
  - The oil hole's plane is not tied to the boss top. If the boss rose, the cut would land in the bore void; this is the price of the workaround.
- STEP round trip: 191,555.398 → 191,555.398. The 160 version exports nothing ("No exact bodies to export").
- Tree: Plane 1 · Part 1 › Extrude 1 (Sketch 1), Fillet 1, Rib 1 (Sketch 2), Mirror 1, Cut 1 (Extrude 2, Sketch 3), Mirror 2, Cut 2 (Extrude 3, Sketch 4), Chamfer 1.

### Vented cover: finished (parts/cover-v1.solid, parts/cover-6x4.solid)
- Expected 50,774.979 by hand; shown 50,774.978 exact.
- How it was built. Centre Rectangle 150x90 with Sketch Fillet R8, Extrude 4. Rim: Convert the face boundary, Offset -2, Extrude 3. Vents: a circle dimensioned 59 / 18, then Sketch Row 5 at 12 in X and Row 4 at -12 in Y, cut Through All. Window: Centre Rectangle 40x24 dimensioned 40 / 0, Sketch Fillet R3, Through All. Holes: M4 Countersink by X/Y (-67, 37), then Mirror on Front and on Right.
- Hard changes:
  - 180 long and 6 thick: 91,407.92 = hand 91,407.93. The rim followed, and the vents and window stayed where they were relative to the middle.
  - **The corner holes stayed at X ±67, so they are 23 from the ends.** From two edges refused every edge of the plate top (finding F5), which forced X/Y placement.
  - Grid 5x4 → 6x4: there is no Count to edit. I added a column with a second Row and moved the first circle 59 → 65.
  - The build then said "approximate: the exact build timed out" and stayed approximate for more than 40 s. After save, quit and reopen it was exact, 90,936.681 = hand 90,936.68.
- STEP round trip: 90,936.681 → 90,936.681.
- Tree: Part 1 › Extrude 1 (Sketch 1), Union 1 (Extrude 2, Sketch 2), Cut 1 (Extrude 3, Sketch 3), Cut 2 (Extrude 4, Sketch 4), Hole 1 (M4 countersink), Mirror 1, Mirror 2.

### Knob: not finished
- Revolve did not work exactly. The profile edge lies on the axis, and the part stayed "approximate: the exact kernel could not verify this shape", with either axis (the centreline or the sketch's vertical axis), after waiting and after reopening (parts/knob-revolve-approx.solid). I rebuilt it as two extrusions instead (parts/knob2.solid).
- Step by step against hand:
  - Neck and head: 25,564.71, exact.
  - Fillet 4: 25,152.504 (hand 25,152.503).
  - D bore 14 deep: circle, line, three Trims, then dimensions. 24,772.418 (hand 24,772.42).
  - One flute, 6 dia at R20, Blind 18: 24,544.406 (hand 24,544.39 by numerical integration).
  - Circular Pattern of the flute, Count 12, axis Y found by itself: "approximate: the exact build timed out", about 22,051 against hand 22,036.11. The build retried and timed out again, and still did after save, quit and reopen. `--export-step` says "No exact bodies to export".
- The radial M4 tapped hole and the hard changes (head 50, 16 flutes, bore 8) were **not done**.
- Crash recovery was tested on this part. I changed Count to 8 without saving and pressed `crash`. On restart the window offered "Recover knob2.solid from less than a minute ago (22:22:39 UTC)?". Open Recovered brought back Count 8. Close, then Do Not Save, closed the window and retired the recovery copy.

## Findings of kinds (b) and (c), worst first

**F1 (c, silently loses design intent) — Editing a dimension of the pillow profile makes the plain extrusion approximate, and five features fail.**
- Feature: Extrude 1 / Sketch 1.
- Steps: open parts/pillow-v1.solid (all exact), select Sketch 1, Edit Sketch, click the 120 label and type 160, then click the 60 label and type 80. Finish Sketch.
- What happens: Extrude 1 reads "about 217581 mm3 … approximate: the exact kernel could not verify this shape". Fillet 1, Cut 1, Sketch 3, Mirror 2 and Chamfer 1 are "(failed)", each saying "could not verify Extrude 1 edge (Line 1 / Line 2) on its input". The fillets, slots and bore chamfers disappear from the model. `--export-step` says "No exact bodies to export".
- What I tried around it:
  - Symmetric 150 fails the same way.
  - Asymmetric 160 (base -100..60 or -85..75) is exact; symmetric 120 is exact again.
  - Boss height 45 → 60 alone fails.
  - Bore 35 → 40 and depth 50 → 70 are fine.
  - A freshly drawn 160 profile with tangents and no edits is exact (parts/mini.solid). So the failure needs an edit of a dimensioned sketch.
- Should: a plain extrusion of lines and arcs stays exact at any size.
- Files: parts/pillow-160-approx.solid, parts/pillow-h60-approx.solid.
- The geometry is not wrong (it says "about"), but a resize, the most ordinary edit there is, stops the part.

**F2 (c) — A simple Revolve is never exact.**
- Steps: Sketch Front. Line through (0,0) (12.5,0) (12.5,6) (20,6) (20,24) (0,24) and Return. A Centreline on the Y axis. Dimension it to area 435. Revolve.
- What happens: "approximate: the exact kernel could not verify this shape", about 25,532 against hand 25,564.710. Axis set to "vertical" makes no difference, and neither does reopening.
- File: parts/knob-revolve-approx.solid. The same solid made from two extrusions is exact.

**F3 (c) — Exact build timeouts block patterns of cuts.**
- The knob with 12 flutes (Circular Pattern of a cut) times out every time, including after reopening, so it cannot be exported to STEP (parts/knob2.solid).
- The cover's 6x4 grid timed out in the session that edited it, and became exact only after save, quit and reopen (parts/cover-6x4.solid).
- Load average was 3 to 5 throughout.
- Should: either the build finishes, or the window says how to retry without a reopen.

**F4 (b) — Up to Next is refused by a curved face that the profile never reaches.** Repro in the table above (#6). Picture: pics/e6-chamfer.png shows where Chamfer 1 is.

**F5 (b, forced a workaround that lost intent) — Hole From two edges refuses every edge of a face bounded by a joined rim.**
- Steps: cover-v1 before the holes. Top view. Click the plate top inside the rim, Hole, From two edges. Pick the rim's inner edge (zoomed in; pics/cv-zoom2.png), then the other.
- What happens: "Pick a named straight edge of the input face. Pick the first edge again." It happens in both orders.
- Should: accept the face's own boundary edges, or the outer edges of the part.

**F6 (b) — A typed line length does not chain.**
- Steps: Line, click the start, type "60 0" and Return.
- What happens: "Kept as an open path". Each next segment needs a click on the last end point. A chain closed by typed lengths stays "open at 2 points" (pics/sk6.png).

**F7 (b) — Hole will not go on a curved face** ("Pick a flat face for the hole on a part of its own"), and Up to Next from a plane to a curved bore is refused. The oil hole needed a Plane, a sketch and a Blind depth worked out by hand.

**F8 (b) — Extrude Cut from a sketch on a free reference plane is refused** with "For Extrude Cut, select an unused sketch with a closed outline and a part of its own". It works only after Shift-selecting the Part 1 row.

**F9 (b) — A Mirror copy that no longer lands on material reports a face pick that cannot be repaired** ("Hole copy 2: The face is no longer at the stored point. Pick it again.") — row #3 above.

**F10 (b) — Sketch Row details.**
- Return in Count applies immediately with the default spacing.
- The applied row is a set of separate "Pattern X: Points 1 and 6, 12 mm / 24 / 36…" relations, and nothing in the window edits the count or the spacing.
- With an item under a dimension label, the Shift-click picks the label's point. Apply Row with a point in the selection does nothing and says nothing new (pics/cv-row2.png).

**F11 (b) — During From two edges the new hole is not drawn.** The view shows the Hole's input, so it looks as if the hole was never made (pics/cv-hole1.png against cv-hole2.png).

**F12 (b) — The sketch origin cannot be picked where a line passes over it.** I used 0 mm dimensions to the axes instead of Coincident or Midpoint. A Centre Rectangle on the origin is not tied to it either.

**F13 (b) — Clicking the sketch axis while editing a sketch shows the part's Position fields.**
- A value typed for a dimension went into "Position X" and moved the whole part 150 mm ("Position X 150 mm"). The Rib on the Front plane then failed.
- Undo restored it. A person sees the field change, but it is an easy slip.

**F14 (minor):**
- Alt-drawn slots lose all their own relations (10 degrees of freedom, no tangents).
- The M4 countersink preset has an 8.3 sink, smaller than the screw head.
- The Size list mixes in second-choice sizes (M2.2, M3.5, M4.5, M5.5, M7, M9, M11).
- Selecting the Rib row lights the base top face.
- The label "Cut 2 position in Rib 1 (Part 1, mm)".
- Pressing Mirror again while a mirror is building cancels the first with "Feature cancelled because its document or selection changed".
- A stray `.solid.83160.0.saving` was left in the data folder from 13:29.
- The first extrusion has no End list, only "Both sides".
- Known problems I hit, per the brief's list: none.

## The claims of v0.30.6

| Claim | Verdict |
|---|---|
| Measure between rims, walls and seats of patterned holes; guide joins centres | works |
| Select names the picked face or edge | works |
| Up to Next cuts vents through flat walls of a rounded shell | **does not**, when the part has a chamfer or curved face elsewhere (F4) |
| Mirror asks for a plane; copies that change no material are reported | works |
| Reversed cut that misses reports no material | works; the joined-tool half was not tried |
| Close asks Save / Do Not Save / Cancel | works (all three) |
| Quit or Close during a Save waits | not tried |
| Recent and Open Recovered wait for the lock | not tried (Open Recovered works) |
| Dimension on a support edge is a reference and follows; Shift-click starts a distance | works |
| Slots and sketch mirrors keep distances from a resized support | works |
| Centre keeps a Hole on its face and its mirrors follow | works (but see #3's side step) |
| From two edges works while rolled back | works |
| Centre Rectangle snapped keeps its relation | works |
| Sketch Row accepts `5 8 X` | not tried (used the panel) |
| Sketch Mirror about an axis or line | not tried |
| Line: type a length and angle | **does not** chain (F6); a single segment works |
| Sketch Row / Ring fields, Direction list | Row works; Ring not tried |
| Rib over a filleted corner exact, 57,817.013, exports | works |
| An approximate rib no longer locks the part | not tried |
| End, Kind, Size, Plane, Axis and Direction are lists; Revolve lists loose lines | works |
| Select Other; a rear edge in Wireframe | works |
| A feature hides the sketches it uses | works |

## What I reached for and did not find (most costly first)

1. A Hole on a curved face, or Up To Surface onto a curved face (1 time; **stopped**, worked around with Plane + sketch + Blind, and lost intent).
2. Hole From two edges on the edges I wanted (2 times: the cover's plate edges; **stopped**, and the X/Y fallback lost intent).
3. An editable sketch or feature pattern Count and Spacing, and a two-direction Linear Pattern (2 times; slowed).
4. Coincident or Midpoint to the sketch origin (3 times; slowed, used 0 mm dimensions).
5. A Line that keeps chaining with typed lengths (2 times; slowed).
6. Revolve with the profile edge on the axis giving an exact solid (1 time; **stopped**, rebuilt with extrusions).
7. Mid Plane as an End condition on the first extrusion (every extrusion; only surprised, "Both sides" does it).
8. Extrude Cut that takes the body by itself from a reference-plane sketch (1 time; slowed).
9. Distance between two part edges by clicking one edge and then the other (1 time; surprised).
10. A Sketch Fillet that asks for the radius and then the corners (1 time; surprised, it is select-then-command).

## What worked well enough that a SolidWorks user would not notice it

- Every exact volume matched a hand calculation to 0.001 mm3.
- The fillet over gussets (Rib over a fillet) was exact.
- Mirror asks for its plane, and the End, Kind, Size, Plane and Axis lists are there.
- Convert + Offset for a rim worked, and so did Sketch Fillet on four corners.
- Hole Kind and Size presets.
- Select Other and Wireframe picks.
- The in-window close question.
- Crash recovery with Open Recovered.
- STEP export and re-import were identical for the pillow block and the cover.
- Reference dimensions in parentheses.
- Circular Pattern guessed the right axis.

## My marks

- **It does what it says: 17 of 25.** Most v0.30.6 claims work and two parts finished exact. Up to Next and line chaining fall short of their claims, and the knob could not be finished, because a revolve and a 12-flute pattern never build exact.
- **It tells the truth: 19 of 25.** Every number shown was right or labelled "about", and no work was lost (recovery and the close question work). But ordinary edits (base length, boss height) quietly turn features "failed" and drop the fillets, slots and chamfers from the model, and a mirror failure message points at a repair that does not exist.
- **A SolidWorks user needs no guide: 11 of 20.** Sketching is slow without guidance: typed lengths, the origin, select-then-command fillets and rows. Holes cannot go on curved faces or take the edges a designer picks, and patterns are not editable.

## What I did not get to

- The knob's radial tapped hole and its hard changes (head 50, 16 flutes, bore 8).
- The cover's and knob's Roll Back + insert. I did it on the enclosure instead (Up to Next insert before Cut 1, then Roll Forward: works).
- Undo/redo through a failed feature, beyond the single undos used.
- Quit during Save.
- Sketch Ring and Sketch Mirror.
- The joined-tool "adds nothing" message.
- Most of the fifteen minutes of trying to confuse it: what I have is the accidental Position X slip (F13), a double Mirror press (cancelled cleanly) and the pick-under-label cases.
- The session ran well over its time budget.

## Working notes (raw, as I went)

## Working notes (raw, as I go)

- F5 Measure hole axes (old/flange.solid, Top, Fit, Measure): +X hole drill rim to 60deg hole rim 47.5 mm (true 47.5), opposite rims 95 (95), counterbore seat rim to opposite drill rim 95, bore chamfer rim to hole 47.5. Guide drawn between centres (pics/m5-a.png). REPAIRED. Label calls the patterned copy "Hole 1" too (no "copy 2 of Circular Pattern 1").
- F1 Rib over fillet (new parts/f1.solid): L 60/6/60/6 Front, Extrude 80 Both sides 54720 (hand 54720); Fillet 5 inside corner 55149.204 (hand 55149.204); Plane -10 from end; line (6,36)-(36,6) via Path; Rib 6: 57817.013 exact (hand 444.635*6+55149.204 = 57817.01). --export-step: "Exported 1 body". Side: fillet 12 -> 59706.797 (hand 59706.80), thickness 10 -> 61383.187 (hand 61383.19). Hole on base after the rib, From two edges: works, placed right (Top view check pics/f1-hole3.png). REPAIRED.
- Line tool: typed "length angle" places ONE segment and ends the chain ("Kept as an open path"); next segment needs a click on the end point first. Closing by typed length leaves the outline open at 2 points (pics/sk6.png). Clicks on grid + Dimension worked instead.
- Line click on the origin gives "Fix" on the point, not Coincident to origin (later it said "1 fixed at the origin").
- Rib row selected lights the base top face (pics/f1-rib.png).
- F2 slot dims on resized part (old bracket, now 120 deep): depth 120->160->70->100, no failure, slots stay 20 from the end edge (pics/b2-depth160.png, b2-depth70.png). REPAIRED.
- F4 From two edges rolled back (old bracket, Rib 1 Roll Back, Left, wall, Hole 7, From two edges): both picks accepted, Edge 1/2 = 50/51 then edited to 20 and 20 in rolled-back state; Roll Forward keeps it (pics/b4-e2.png). REPAIRED. Note Edge 2 = 15/16 refused "must lie on its picked face" because the centre falls inside an existing hole: fair.
- F8 Dimension click on part edge: "Added Length 2 = 100 mm (reference)", drawn (100); extrude depth 100->110 the references read 110. REPAIRED. But: click edge A then edge B gives two lengths, not a distance (SW gives the distance between them).
- F3 Hole Centre (old enclosure): Centre -> "Centred on face"; outline 140->100 -> hole X 37 = boss axis (Measure axis-to-axis 0 mm before). REPAIRED. Side: moving one boss 5 mm (sketch dims 10->15): seed hole follows; both Mirror rows fail with "Hole copy 2: The face is no longer at the stored point. Pick it again." (not pickable; misleading) and all three copies disappear.
- F6 Up to Next (old enclosure): rectangle 20x10 on the flat back wall, Extrude Cut, End list -> Up to Next: REFUSED "Up to Next could not clear the curved face (the blend of Chamfer 1) along the profile." Chamfer 1 is the 1 mm bottom outer edge chamfer, nowhere near the profile; the cut removes nothing (61333.774 unchanged). Same cut inserted with Roll Back before Cut 1 (no chamfer yet): works, 600 mm3 removed (20x10x3 wall), and survives Roll Forward with chamfer after it (77973.774). REPAIRED BUT.
- F12a close with unsaved changes: in-window bar "Save changes before closing? Save | Do Not Save | Cancel" (pics/e12-close.png); Cancel keeps the window; Save writes and closes. REPAIRED (Do Not Save tried later).
- End list: Blind, Through All, Up to Face, Up to Next only (no Mid Plane, Up to Vertex, Up to Body, Offset from Surface). First extrude has no End list at all, only Depth + "Both sides".
- F7 Mirror asks: Rib row + Mirror -> bar "Mirror plane: Plane ▾ | Front plane | Top plane | Right plane | Cancel Mirror" (pics/pb-mirror-ask.png). REPAIRED. (On the old bracket, Mirror on a rib already mirrored says "Mirror 1 repeats this feature. Insert before its seed or after Mirror 1".)
- F9 Sketch Row: panel with Count, Spacing, Direction list, Apply Row. REPAIRED. But Return in Count applies the row at once with the default spacing 10 (got 5 at 10 instead of 8); and once applied the row is 4 separate "Pattern X: Points 8 and 9, 10 mm / 20 / 30 / 40" relations: selecting a copy shows no Count or Spacing to edit later.
- F10 Centre Rectangle snapped: snapped centre got an "On" (point on edge) relation kept. REPAIRED (I aimed at the corner and got the edge). Centre Rectangle clicked on the sketch origin of a Top sketch: 2 DOF left, centre not tied to the origin.
- F11 Select Other: right-click a face -> Select Other -> "1. Flat face ... (the top of Extrude 1)", "2. ... (the bottom of Extrude 1)". Wireframe: rear junction edge picked directly. REPAIRED.
- F12: close asks (repaired); reversed cut into air: "Cut 1: The cut removes no material" (repaired); status names the face ("Selected the top of Extrude 1") (repaired); used sketches hidden (repaired); STEP solid still named after the last feature: MANIFOLD_SOLID_BREP('Rib 1'), PRODUCT('Solid') (NOT repaired); recovery time: see crash test.
- Slot drawn with Alt (free points) has no internal relations at all (10 DOF, no tangents/parallel) - Alt drops the slot's own relations, not just snapping.
- Hole refuses the curved top of a boss: "Pick a flat face for the hole on a part of its own" (SW Hole Wizard drills a cylinder). Workaround: Plane 75 from Top + sketch circle + Extrude Cut.
- Selecting the sketch origin when a line passes over it picks the line; I used 0 mm dimensions to the axes instead of Coincident/Midpoint to origin.
- PILLOW BLOCK (parts/pillow-v1.solid): hand 191,555.398; shown 191,555.398 exact at each step (extrude 193580.197, fillets 193773.339, rib 195357.888, mirror 196942.436, slot 194482.038, mirrored 192021.640, oil 191667.448, chamfer 191555.398). STEP round trip 191555.398 (solid named "Chamfer 1").
  Hard changes: bore 35->40 and depth 50->70 hold intent, 248,503.239 = hand 248,503.239. Base 120->160 (symmetric, 160 and half 80): Extrude 1 itself goes "approximate: the exact kernel could not verify this shape" and Fillet 1, Cut 1 (slot), Sketch 3, Mirror 2 and Chamfer 1 FAIL ("could not verify Extrude 1 edge (Line 1 / Line 2) on its input"). Same at symmetric 150; asymmetric 160 (-100..60, -85..75) builds exact; back to symmetric 120 exact. Boss centre 45->60: same failure. Saved: parts/pillow-160-approx.solid, parts/pillow-h60-approx.solid. Export STEP of the 160 file: "No exact bodies to export". Fresh sketch of the same 160 profile (no dims) builds exact: the failure needs an edit of the dimensioned sketch.
  Oil hole: Hole refuses curved boss top; Plane 75 from Top + circle; Extrude Cut refused "select an unused sketch with a closed outline and a part of its own" until Part 1 row shift-selected too; Up to Next refused "could not clear the curved face (the side of Extrude 1 along Arc 1)"; Blind 13 used. Plane not tied to boss, so boss height change leaves the oil hole in the bore void.
- COVER (parts/cover-v1.solid, parts/cover-6x4.solid): hand 50,774.979, shown 50,774.978 exact. Hole From two edges on the plate top (face bounded by the joined rim): every edge refused "Pick a named straight edge of the input face. Pick the first edge again." -> used X -67 Y 37 and two Mirrors, so length 150->180 leaves holes at 23 from the ends (intent lost by workaround). 180 + 6 thick: 91,407.92 = hand 91,407.93; rim followed (converted + offset). Grid 5x4 -> 6x4: no way to edit Count of the Sketch Row; added a column by a second Row on the last column and moved the first-circle dim 59->65. Then "approximate: the exact build timed out" (about 90939) and stayed approximate 40+ s; save, quit, reopen -> exact 90,936.681 = hand 90,936.68 after ~20 s. STEP round trip 90,936.681.
  During From two edges the view shows the Hole's input, so the new hole is invisible until Cancel edge picks (looked like the hole was not made).
  M4 countersink preset: drill 4.5, sink 8.3, 90 deg (head of an M4 flat screw is ~8.4-8.96; sink smaller than the head).
  Hole Kind / Size lists: Size list offers M2.2, M3.5, M4.5, M5.5, M7, M9, M11 (second-choice sizes) mixed in.
