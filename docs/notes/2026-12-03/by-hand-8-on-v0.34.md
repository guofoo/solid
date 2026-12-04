# The eighth by-hand session, on the tag v0.34 (2026-12-03, 17:54 to 18:39)

Tester: Claude subagent (Opus 5.5, high effort), as a designer with ten years of
SolidWorks. Build: `.worktrees/tester` at the tag `v0.34` (`ae3904c6`). Brief:
`rulings/by-hand-8-brief.md`. The tester's parts, pictures, scripts and running notes
are in `by-hand-8/`. The tester's write of the finished report was refused by its tool,
so the report below is its final message, whole. The session took 45 of its 100 minutes.

## Digest

**No: a SolidWorks user still needs a guide. The first thing that trips them is Revolve Cut on a sheave's groove.** With the groove sketched on Front over the part, it refuses until you also Shift-select the part. Then it cuts round a projected reference line without asking for the axis, which silently gives a wrong part: 61410.1 instead of 57009.435.

**Marks:**
- **It does what it says: 21 of 25.** All three parts were finished and changed hard. But Revolve Cut, a Circular Pattern of an Up to Next Hole, Delete ... only, and the clamp's STEP round trip each fail.
- **It tells the truth: 18 of 25.** I worked out about 30 volumes by hand and about 25 agree to every digit shown. The misses: the wrong groove, deleted bosses still drawn over a part with no body, a chamfer volume off by 0.013 that Solid also cannot read back from STEP, a bore off by 0.001, and edges called "lost" that are built.
- **A SolidWorks user needs no guide: 15 of 20.** I was stopped by Revolve Cut, by a cylinder's outline that cannot be picked in a sketch, by Plane's second face (Shift only), and by repairing a sketch whose reference is gone.

**This morning's items:**
- Findings 1 to 4 are repaired (axis drift, the "(fixed)" sketch boss, the status blaming the wrong feature, the fins).
- Findings 5 and 6 are repaired but (see new findings 1 and 4).
- Finding 7, a list of five: four repaired, the drill point not.
- Of the nine things reached for, eight are there; the drill point is not.
- Ten trials of a size changed and changed back while the part rebuilt, then Save: the file held the last value every time.

**New findings, worst first:**
1. Revolve Cut is refused for a sketch on a base plane unless the part is Shift-selected; it then took a projected line as the axis without asking (wrong part). Files: `parts/sheave-built.solid`, `parts/sheave-rc2.solid`.
2. Delete Union 1 only: every later feature waits forever, the part has no body, the view still shows the deleted bosses, and STEP export finds no body. Repairing the sketch failed in six tries; only Undo got it back. File: `parts/plate-delete-only.solid`.
3. A bore chamfer interrupted by a slit: the volume is 0.013 off by hand (42349.614 shown, 42349.601 by hand), and Solid's own STEP export of it will not import ("a boundary edge lies off its surface"). Without the chamfer the round trip works. File: `parts/clamp-built.solid`.
4. A groove cannot be tied to a cylinder's outline, so rim 80 to 100 silently cut the rim off the web.
5. Edges says "2 edges, 2 lost" on a chamfer that is built, after the bore went 20 to 24.
6. A Circular Pattern of an Up to Next Hole (count 4) fails when one copy lands on an existing hole; the message says "finds no void", which is false.
7. A plain bore reads 44575.223 where the true volume is 44575.22204.
8. About fifteen smaller (b) items, in the report.

**Top five reached for and not found:**
1. A pick on a cylinder's outline, or another sketch's line, to dimension or tie to.
2. A Revolve Cut that takes its part and asks for the axis.
3. A working Replace/Release Reference to repair a sketch.
4. Collinear.
5. A Plane that takes a second reference after a plain click.

**Clock:** start Thu Dec 3 17:54:37 PST 2026, end Thu Dec 3 18:39:31 PST 2026. That is 45 minutes, not the 100 planned.

All my apps were stopped and checked with pgrep.

---

# Full report

## 1. This morning's findings, again

1. **Axis drift: repaired.**
   - Old file (copy at `parts/ad-before.solid`): I stepped the diameter through 23, 26.5, 33, 10, 40, 18, 21.7, 5, 60, 30, 12, 20. Each time the status warned "Line 5 lies on the axis Line 1 and is not tied to it". After Finish at 33, 23, 26.5 and 47.3 the volumes are 34211.944, 16619.025, 22061.834 and 70286.538, each a solid cylinder by hand.
   - Drawn new with the centreline at y=15: the corners were tied to it, and the status said so before each click. I stepped twelve diameters: every surface area is a solid cylinder's and the centre of mass stays at (0, 15, 0).
   - Two diameters drawn off the origin: 51773.447, the hand figure. One of them as a radius of 22: 66853.092, also right.
   - Slanted centreline: 17562.037. At 30, 15 and 40 the result is still a true cylinder and the centre stays on the axis.
2. **The fixed-sketch boss: repaired.** File `parts/fixed.solid`.
   - The boss joins Part 1; a cut and a Hole from fixed sketches also stay in Part 1.
   - Replace Reference attaches the sketch to the top face, and the boss then followed the plate from 10 to 12.
   - While it asks, another part cannot be picked.
3. **The status blaming the wrong feature: repaired.** On the old bracket with Chamfer 1 at 15, read every 50 ms: only Chamfer 1 is ever called failed.
4. **Fins: repaired.** Base 8 to 6 gives 21924.931; at 5 it gives 19801.248, with the boss still on the top and nothing failed.
5. **A sketch refers to the part: repaired but.** These work:
   - snapping and dimensioning to projected edges on a reference plane
   - a rim seen edge on used as a straight reference
   - Measure as Diameter to the sketch's own axis
   - a dimension to the nearest side of the bore

   Not possible: picking a cylinder's outline seen from the side, or another sketch's lines. Convert was not tried.
6. **Revolved Cut: repaired but.** See new finding 1.
7. **The minor items:**
   - Fix pressed first: works.
   - Undo in an open sketch stops at "as it was opened": works.
   - Hole pressed in the open sketch: works.
   - Last-digit errors: the bracket now reads 96115.92, but opened from its STEP file it reads 96115.921 (hand .9203).
   - Drill point: not there.

The nine reached for: eight are there; the drill point is not. Points tied to a line, circle, arc or an off-grid crossing, a dragged point and a dragged fixed point all behave as promised.

## 2. The parts

### Sheave: finished

| Step | Shown | Hand figure |
| --- | --- | --- |
| Revolve | 61826.543 | 61826.543 |
| Revolve Cut groove | 57009.435 | .4347 |
| Keyway 1.8 from the bore's nearest side | 56779.87 | .8698 |
| Point, Sketch Ring and Hole, 4 × Ø12 on Ø47 | 54065.534 | .5338 |
| M4 tapped, Up to Next, from end 7, angle 90 | 54004.15 | .1466 |
| Second one at angle 180 | 53926.87 | .8742 |

**Hard change** (rim 80 to 100, bore 12 to 14, hub 30 to 36):
- The part reads 78294.87, which equals the hand figure for what was modelled (.865).
- But the groove stayed at radius 35 to 40 and cut through the web: the rim became a separate piece and nothing was said.
- After I typed 50 and 45 into the groove sketch: 76727.34 (hand .341).
- The keyway, the lightening holes and the set screws all held their intent.
- STEP round trip: same volume, named "sheave". Saved again unchanged: byte-identical.

### Plate: finished

| Step | Shown |
| --- | --- |
| Plate | 36000 |
| Bosses | 40021.239 |
| Rib (grows to meet the bosses) | 41434.623 |
| Holes at points snapped to the rim centres | 40529.844 |
| Slot | 39856.198 |
| Fillet on two corners | 39833.021 |
| Same fillet, other two corners added in Edges | 39809.844 |
| Chamfers | 39761.673 |

Every value is the hand figure.

**Hard change** (120 long, 8 thick, bosses 14):
- 62517.531, the hand figure. Intent held, except the rib is 6 high: my rib line was not tied to the plate's top.
- STEP round trip: same. Saved again unchanged: byte-identical.

### Clamp: finished

| Step | Shown | Hand figure | Note |
| --- | --- | --- | --- |
| Block | 54000 | 54000 | |
| Bore | 44575.223 | .22204 | +0.001 |
| Slit | 43854.222 | .2205 | |
| Counterbore 5.5 / Ø10 × 5.5 | 42412.525 | .5240 | |
| Chamfers on the bore rims | 42349.614 | .601 | |

- The slit is sketched on a plane midway between the front and back faces, tied to the top edge and the bottom edge.
- Hard change (bore 24, height 40, width 56): 51127.782 against .749 by hand. Only the chamfer differs (it removes 75.458 against 75.490). Intent held.
- STEP: exported, but cannot be imported (new finding 3). Saved again unchanged: byte-identical.

## 3. Changing my mind

- **Delete bar on the plate's boss:** "Delete Union 1 and what is built on it: Hole 1, Sketch 4 and Chamfer 1? ..." with Delete 6 / Delete Union 1 only / Cancel.
  - Delete 6 gives 56640, right. But "Sketch 5 (waiting for Rib 1)" stays in the tree after everything has settled.
  - Delete Union 1 only: new finding 2.
  - The rib alone: 60977.492, right.
- **Sheave, Delete Revolve 1:** the bar says Delete 12, which is right. Cancel deletes nothing, and changing the view does not end the question.
- **Fillet with an edge picked, then another command:** nothing is built.
- **A pick that Hole or Plane refuses, then Delete** (with or without Escape between): nothing is deleted. Plane gives no reason for refusing a round face.
- **Edges clicked while the part rebuilds:** "repair input is still building"; nothing is lost.
- **Roll Back:** no volume is shown while rolled back. Hole pressed first is refused while rolled back; with the face selected first it works, and Roll Forward gives 62360.451, right.
- **Failures on purpose:** a chamfer of 9 and a first feature that fails are each reported clearly, and Undo and Redo work.
- **Crash, recovery and the three answers on close:** all right. The close question does not name the document.

## Findings, worst first

1. **Revolve Cut (wrong part).**
   - Steps: Sketch on Front over the part. Press Revolve Cut while the sketch is open, or with the sketch selected: refused with "select an unused sketch with a closed outline and a part of its own".
   - With a centreline drawn, it first asks for the axis, says "3 centrelines" when there is one, then refuses after the choice.
   - Only Shift-selecting the part works. It then took "Line 4", a projected side face, as the axis: 61410.1 instead of 57009.435.
   - Pictures: `pics/sheave-rc-refused.png`, `pics/sheave-cut1-front.png`.
2. **Delete ... only (work loses its body, wrong display).**
   - After Delete Union 1 only, all later features read "(waiting for Sketch 4)" for good.
   - Part 1 shows no volume, the view still shows the deleted bosses, and on reopening there is no body at all. `--export-step` says "No exact bodies to export".
   - Repair through Edit Sketch, Release Reference and deleting the relations did not succeed in six tries.
   - Files: `parts/plate-delete-only.solid`. Pictures: `pics/plate-del-only.png`, `pics/repair-open.png`.
3. **A chamfer on a bore rim cut by a slit (wrong number, and the STEP cannot be read back).**
   - The volume is 0.013 off by hand.
   - The exported STEP will not import: "face #352: a boundary edge lies off its surface".
   - With the chamfer suppressed (`parts/clamp-nochamfer.solid`) the round trip works.
4. **The groove cannot be tied to the rim's outline,** so a hard change gives a two-piece part in silence.
5. **Edges reports false "lost" edges** after the bore went 20 to 24 (`parts/clamp-built.solid`). Clicking the rim adds an edge with the same name it calls lost.
6. **Circular Pattern count 4 of an Up to Next Hole fails** when a copy lands on Hole 2, with a false "finds no void" message.
7. **The third decimal on a plain bore** is one too high.
8. **Smaller items:**
   - The status says "Line 4, a centreline, moved 10 mm" about a projected line that is not a centreline and did not visibly move.
   - Plane: a plain first click makes the plane at once; only Shift waits for a second face. The new plane then jumps to the top of the tree.
   - Replace Reference in an open sketch says to finish the sketch first.
   - Edges does not name the edge under the pointer before the click.
   - Measure from a hole's rim to the hub's end gives "about 15" to an axis, not 7.
   - "abc" typed in a hole field is answered with the hole's previous error.
   - A radius dimension is listed as a "Distance".
   - Deleting the lightening holes' sketch also takes both set screws (known).

## Claims

**Works:**
- v0.34: Hole on a round face; Blind, Up to Next and Through All; Revolve Cut Angle; Delete with what is built on it (the bar and its count); Edges on the plate; Finish with nothing changed.
- v0.33.19: all three bullets.
- v0.33.18: one failure; unique row names.
- v0.33.17: "about" digits; two decimals for cross-drilled parts.
- v0.33.16: a refused drag changes nothing; a point stays on an arc or circle; a crossing is tied to both curves.
- v0.33.15: a second Up to Next Hole; From end from the named shoulder.
- v0.33.14: what you type is what is saved.
- v0.33.13: the centreline stays still.
- v0.33.12: Replace Reference stays in its part.
- v0.33.10: snap and dimension on a reference plane; a rim seen edge on as a straight reference; Radius/Diameter to the sketch's axis; the warning about an untied edge on the axis.

**Does not:**
- v0.34: Revolve Cut taking its part and asking for the axis; Delete ... only; patterning a round-face Hole (count 4); Edges' lost edges.
- v0.33.13: the message naming a moved reference.

**Not tried:** every-edge fillet, Take Away Lost, Convert, Linear Pattern and Mirror of a round-face Hole, the undo limit, the counterbore seat rule.

## Ranked list of what I reached for and did not find

1. A pick on a cylinder's outline or another sketch's line: twice, stopped my design intent.
2. A Revolve Cut that takes its part and asks for the axis: three tries, stopped.
3. A working sketch-reference repair: six tries, stopped.
4. Collinear: once, slowed.
5. Plane taking a second reference after a plain click: once, slowed.
6. A drill point and thread depth on a Hole.
7. Hole pressed first while rolled back.
8. Measure from a hole's axis to a face.
9. Mass properties while rolled back.
10. Centerpoint and Tangent Arc.
11. The close question naming the document.

## What a SolidWorks user would not notice

- Typed sizes and expressions.
- A stable centreline, and points tied where they land.
- Commands pressed first, then picks.
- Select Other.
- Holes on round faces with From end, Other end and Angle.
- Up to Next.
- Sketch Ring with Hole at the points.
- The Delete bar.
- Undo and Redo.
- Crash recovery and the three answers on close.
- Byte-identical saves.
- Exact volumes on the sheave and the plate.

## Not done, and why

The 45 minutes ran out before these:
- Convert
- every-edge fillet
- Take Away Lost
- Edges on a suppressed or rolled-back feature
- Linear Pattern and Mirror of a round-face Hole
- the undo limit
- this morning's old-file chamfer
- a clean take-out and put-back of a rim on the clamp: I cancelled it because Edges called both rims lost.
