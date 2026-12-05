# The ninth by-hand session, on the tree of v0.34.1 before its tag (2026-12-04, 22:22 to 23:20)

By a Claude designer (Opus), on the build of `c4d5af49` (the product of `78c3a2f7`, the
commit the release check passed on) in `.worktrees/tester`. The brief is
`by-hand-9-brief.md`. The tester's final write of `report.md` was refused by its tool, so
the whole report came in its final message and is kept here as it was given; its running
notes, with the steps for every item, are `by-hand-9/notes-running.md`, its parts in
`by-hand-9/parts/`, its pictures in `by-hand-9/pics/`.

**No. A SolidWorks user still needs a guide.** The first thing that trips them is the lever's web. Trim refuses to cut where a line meets a circle at a tangent point. When I trimmed a loop that crossed the circles instead, every Tangent relation was dropped (each Trim only said "Removed ... 1 relation"). And an Extrude from a plane over the part makes a second part instead of merging into it.

**Marks**
- **It does what it says: 21/25.** All three parts were finished and changed hard. Points lost:
  - The Release/Replace Reference repair the window names has no button in a sketch on a base plane.
  - "Delete ... only" is not offered for a Fillet that has a Hole after it.
  - Trim does not cut at a tangent point.
  - The lever's fillet could not be rebuilt after the change.
- **It tells the truth: 21/25.** I worked out about 45 volumes by hand and every one agrees to every digit shown. No work was lost. Points lost: one wrong part from a default axis, tangency dropped by Trim, a failed row shown unmarked, a wrong edge length, and one "about" figure.
- **A SolidWorks user needs no guide: 14/20.**

**Last evening's items:** of the eight findings, 5 are repaired (1, 3, 5, 6, 7) and 2 are repaired but (2, 4). Item 8 is partly repaired: 2 of its sub-items repaired, 1 not, 5 not tried. Of the five claims marked "does not", four now work and one was not tried.

**New findings, worst first**
1. **Wrong part.** A Circular Pattern of a Hole on a flat face builds at once about the world Y axis, which lies in the flange face. It cut 3 of 6 tilted copies (42752.6). The Axis list offers only X, Y and Z. `parts/bushing-cp-axisY.solid`
2. **Loses design intent.** Trim removed all four Tangent relations from the lever web. `parts/lever-built.solid`
3. Trim refuses at a tangent point ("needs two crossings"). The workaround took about 12 minutes. `parts/lever-trim-refused.solid`
4. After "Delete Union 1 only" on the plate, the window says to press Release Reference or Replace Reference, but a Top-plane sketch has neither button. Deleting the lost circles repairs it.
5. **Wrong state shown.** "Rib 1 (failed)" loses its mark after an unchanged Edit Sketch / Finish, while Rib 1 still fails. `parts/plate-delonly-rib-unmarked.solid`
6. Deleting the bushing's foot Fillet, or its groove, also forces deleting the grease hole, with no "only" option.
7. After the lever change (web 8 mm, boss Ø36), its R3 fillet fails with "0.002 mm" and cannot be repaired.
8. An Extrude from a base-plane sketch over the part makes a new part; each boss needed a Union.
9. A cut that splits the part into two pieces is not announced in the status at the edit, and its tree row is not marked.
10. **Wrong number.** Edges says "2 edges, 73.396 mm in all" on the clamp when there are two rims of 73.396 mm each.
11. "about 55000" was shown for 54480.03 while the exact build ran.
12. Mirror of two features at once is refused with "select a part of its own".
13. Edges prints raw 15-digit coordinates, and Take Away Lost must come after adding a new edge.
14. Typing "abc" gets no answer at all.
15. Escape on Revolve Cut's list of axes leaves a stale status and closes the open sketch.

**Top five reached for and not found**
1. A Trim that cuts at a tangent point and keeps the relations.
2. Merge result on Extrude.
3. A Circular Pattern axis taken from a round face.
4. Release Reference in a base-plane sketch.
5. A pick on a cylinder's outline (known).

**Clock:** start Fri Dec 4 22:22:07 PST 2026, end Fri Dec 4 23:20:50 PST 2026. That is 59 minutes, not 100. I wrapped up early when about 40 minutes remained; the probes left are listed at the end of the report.

**Report:** the full report is below, not in report.md. The tool refused the final write (it says subagents must not write report files), and I did not try to get round it. `report.md` in the work folder holds only my running notes, with the steps for every item; `notes-running.md` next to it is a copy. Every app I started was stopped and checked gone.

---

# Full report

## 1. Last evening's findings, again

1. **Revolve Cut: repaired.**
   - Pressed in the open sketch on Front over the sheave, with no centreline drawn, it takes the sheave without Shift and asks for the axis. The list is Vertical axis and Horizontal axis; no projected line is offered.
   - Horizontal axis gives 51024.04. By hand: 53926.87 less π(40²−37²)·4 = 51024.04.
   - With two centrelines the list is Line 7, Line 8, Vertical axis, Horizontal axis. The lines are named only by number.
   - Command first (nothing selected, Revolve Cut, then press the sketch): works.
   - A rectangle over Box 2, dimensioned from Box 1's edge, cuts Box 2: 23000, right.
   - Not right: Escape on the list of axes keeps the stale "needs an axis" status. Pressed inside an open sketch, Escape also closes the sketch.
   - Not tried: a line brought in with Convert. My click went to the sketch axis instead.
2. **Delete Union 1 only: repaired but.**
   - The plate keeps its body: 35280, right. The view draws only what is built.
   - The window says to press Release Reference or Replace Reference, but a sketch on the Top plane has neither button.
   - The back way works: delete the lost circles. Result 34940.708, right.
   - "Rib 1 (failed)" loses its mark for a while.
   - Delete 6 works, and Sketch 5 no longer waits.
   - Deleting a Loft or a Sweep names its sketches. It does not say that Part 2 went too.
3. **Clamp chamfer and STEP: repaired.**
   - Every step matches my hand figures: 54000, 44575.222, 43854.221, 42412.524, 42349.6.
   - The STEP file now imports, at 42349.6.
   - Bracket: 96115.921 in the window and from its STEP file.
4. **A cut that splits the part: repaired but.**
   - With the rim at 100, Cut 1's panel says "2 pieces". Redo also announces it.
   - The status at the edit itself says nothing, and the Cut 1 row is not marked.
5. **Edges after bore 24: repaired.**
   - No edges are called lost. Taking one rim out gives 38348; putting it back gives 38310.3.
   - Clicking at once after a resize says "still building" and loses nothing.
   - Bracket at 120 long: 114944.549, right.
6. **Circular Pattern of 4: repaired.**
   - The row reads "(3 of 4 cut)" and says the copy "lands in Hole 2", at 53772.33.
   - Linear Pattern with a copy half off the edge: 60308.64, right. With 6: "5 of 6 cut", and the copy is said to be off the part.
7. **Plain bore: repaired** (44575.222).
8. **Smaller items: partly repaired.**
   - Edges naming the edge under the pointer: repaired.
   - A new Plane jumping to the top of the tree: repaired.
   - "abc": not repaired. It now gets no answer at all.
   - Five sub-items were not tried.
- **The eleven reached for last evening:**
  - There: Revolve Cut asking for its axis; Hole pressed first while rolled back.
  - Only by a back way: a sketch-reference repair (delete the lost curve).
  - Not there: a pick on a cylinder's outline, Collinear, Plane's second face after a plain click, a drill point, Centerpoint and Tangent Arc, and the close question naming the document.
  - Not tried: Measure from a hole's axis to a face; mass properties while rolled back.

## 2. Parts

### Bushing (sketched on Right): finished

| Step | Shown | By hand |
| --- | --- | --- |
| Revolve | 44133.094 | 44133.0936 |
| R2 fillet at the sleeve's foot | 44232.587 | 44232.5867 |
| Groove by Revolve Cut | 43872.089 | 43872.0889 |
| Hole Ø6.6 | 43598.393 | 43598.393 |
| Circular Pattern of 6 (axis Z) | 42229.916 | 42229.916 |
| Notch | 41797.595 | 41797.5947 |
| Grease hole | 41755.13 | 41755.1276 |
| C1 on both bore rims | 41677.64 | 41677.635 |

- **Hard change.** Every stage matches the hand figure, ending at 49074.2 (49074.2005).
  - The groove stays 10 from the free end. I could only dimension its depth from the axis (the bore can't be picked), so it ends up inside the bore. The window says "removes no material", but the row is not marked.
  - The grease hole stays 15 from the end and goes into the bore.
  - The bolt holes reached the new pitch circle only because I typed the new Y position.
- STEP round trip: same volume. Saved again without an edit: byte-identical.

### Block: finished

- **Volume at each step:** 72000, 65214.16, 61842.27, 61122.27, 60925.92, 60406.82, 57563.42, 54720.03, 54480.03. All match the hand figures.
- **Hard change:**
  - 70 long: 65349.06.
  - Pocket moved 10 and spacing 12: 65404.9. Copies at 2 and −10 sit over the pocket; the row says all 4 cut.
  - Main bore 14: 62813.89.
  - All match the hand figures; the design intent held.
- **Change of mind:**
  - The pocket is deleted at once.
  - Deleting the seed Hole asks Delete 2 with the pattern.
  - Mirror 1 is deleted.
  - Result 64840.84, right.
- STEP round trip: same volume. Saved again without an edit: byte-identical.

### Lever: finished, but its fillet fails after the change

- **Volume at each step:** 25144.163 (outline area 2514.4163), 29385.313, 30013.632, 25854.163, 24131.42, all matching the hand figures.
- **R3 fillet:** 24207, not worked out by hand. The fillet on the small boss's edge fails, which is a true failure: that boss stands only 1 mm above the web. I could not reach the bottom edge.
- **Hard change:** 31661.841, right without the fillet.
  - The web stays tangent and the small boss follows.
  - The slot does not stay in the middle; I could not tie it there.
  - The fillet fails, and re-picking its edge fails with "0.002 mm".
- Deleting the slot gives 33040.036, right.
- STEP round trip: same volume ("without Fillet 1 (failed)"). Saved again without an edit: byte-identical.

### Other checks: all work

- Roll Back, then Hole pressed first, then Roll Forward.
- Undo and Redo.
- Crash recovery, including the last edit (Ø7).
- A recent file opened while a tool waits, then Delete: nothing is deleted.
- Use Pick, click empty space, Delete: nothing is deleted.
- The same file opened in a second copy: Open Anyway or Cancel.
- Name check: renaming a heading to "Part 2" makes the next part Part 3.
- Plane refuses a round face and says why.
- Typed depth then End or Both sides: the typed value is dropped as claimed.
- The groove's sketch can be edited at once.

## 3. Findings

Listed in the digest above, 1 to 15, worst first. Two more:

16. The Hole tool stays open after a hole, so the next click on a face drills another hole.
17. Small wording problems:
    - Receipts name unrelated rows ("Hole 2 stays").
    - Deleting a Loft does not say that its part went too.
    - Trimmed circles' diameters turn into radius dimensions.

## 4. Claims of v0.34.1

**Works:**
- Digits and STEP: true volumes for cuts from a face, vouched digits for a slit-cut chamfer and crossed bores, parts drawn on Right, STEP files that import.
- Delete: the part keeps its body, the view, Delete 6, receipts for Loft and Sweep.
- Tools: leaving a tool restores the selection, Use Pick then Plane, opening another document while a tool is open.
- Edges: exact-body checking, the name under the pointer, the refusal on a preview.
- Sketch: a point at a crossing, the one rule for which part a cut takes, a projected line not counted as a centreline, editing the turned sketch at once, the name check.
- Plane's refusal of a round face.
- Selection: a row pressed in Edges, what Delete acts on, Fillet started with a face selected.
- Typed values dropped when a control changes the field's meaning.
- Patterns: the Circular Pattern of 4, copies off the part, a copy over a pocket.
- Hole pressed first while rolled back.

**Does not:**
- The Release/Replace Reference repair.
- "Delete ... only" for a Fillet with a Hole after it.
- The status announcing a split part at the edit.
- "About" holding its bound (once).
- "abc" answered in words.

**Not tried:** the large flat plate, balls built from triangles, Shell, Intersect and Boolean-tool deletes, the moved-reference notice, the waiting-row count, copies over a step, counterbore seat rules.

**Known problems checked:**
- True as written: the close question does not name the document; the picked body is lit in the tree while a tool waits; the Delete bar does not mention the Rib that will fail.
- Not as written: crossed bores are written to one decimal at some stages and two at others. Both are true.

## 5. The rest of the ranked list (6 onwards)

6. Delete a Fillet without deleting the Hole after it.
7. Mirror several features at once.
8. A hole tied to a pitch circle.
9. A list of planes in Mirror's Plane field.
10. Reaching a hidden edge.
11. A Hole tool that ends after one hole.
12. Arcs, Collinear, a drill point, the close question naming the document (known).

## 6. What a SolidWorks user would not notice

Typed sizes and expressions, Centre Rectangle and Circle with typed sizes, a diameter across a centreline, Revolve, Hole on a round face with From end and Up to Next, Counterbore filling M6 sizes, Centre on a face, Linear Pattern's default, Select Other, Edges, the Delete bars, Roll Back, crash recovery, byte-identical saves, STEP round trips, and volumes true to every digit shown.

## 7. Not done

- Linear Pattern copy over a step.
- A line brought in with Convert in a Revolve Cut sketch.
- Measure.
- Mass properties while rolled back.
- Shell.
- The large plate.
- Intersect deletes.
- A Hole that splits a part.
- A control that does not change a field's meaning.
- The clamp's whole change against its STEP file.
- A hand figure for the lever's fillet.
- The lever's bottom fillet edges.
