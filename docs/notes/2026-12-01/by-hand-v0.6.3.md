# By-hand session on v0.6.3 (2026-12-01)

A second engineer who wrote none of the code used the release build of `v0.6.3` on a hidden
window for about an hour: the README's tour, each finding of the first session again, then
twenty minutes living with the two-phase build (a triangle preview first, the exact body a
moment later), numbers against formulas, files, and ten minutes of trying to confuse it.
Findings only; nothing was changed. This is their report as handed back. The frames it names
were in the session's temporary folder and may no longer exist.

**Verdict:** v0.6.3 is close, but not to be handed to SolidWorks users without a guide yet.
Every fault the last session found is gone, and the README tour works word for word. The
first thing likely to trip people is the two-phase build, not the modelling: about 0.3 to 3 s
after an edit the properties panel shifts by 20 to 40 px when the exact body arrives, so a
click aimed at one field can land in the next. The worst wrong shape needs an ordinary
SolidWorks habit to show up: put a fillet on a body that a Shift-click Extrude joined. The
body then stays "about" for good, and its edges get split along triangle lines, so a chamfer
covers only part of the edge that was picked.

## The first session's findings

| # | Finding | Now |
| --- | --- | --- |
| 1 | The tester's part would not export to STL | Gone. Rebuilt and exported: one body, 10,050 triangles, closed. |
| 2a | Dimension first, then Sketch Fillet is refused | Gone. A 90 by 60 rectangle took R12, then 8, 20, 5, 29 and 10 with its sides held. |
| 2b | Fillet first, then dimension: the radius is locked | Gone. R30 and R35 are refused with clear text. |
| 2c | Clicking a side dimensions only its straight part | Gone. |
| 3 | Mirror fills holes that are not symmetric | Gone. Mirror starts with `Whole body` off and repeats only the cuts. |
| 4 | Remove Feature on the seed hole copies the plate | Gone. Refused by name; Suppress hides all five. |
| 5 | Typing right after Hole edits the previous feature | Changed. It no longer edits the wrong feature; keys typed in the first 0.2 s are dropped. |
| 7 | Sketch Fillet with nothing picked leaves the old tool on | Gone. |
| 8 | Measure's label shows the wrong quantity | Gone. |
| 9 | The green Y axis looks dashed | Gone at 1x. |
| 10 | Smaller items | All gone. |

## The two-phase build

The picture side is good, and on simple exact parts it is barely noticed. Exact arrived 0.3
to 0.9 s after an edit on the tester's parts, about 1.3 to 1.5 s on the bracket and 2 to 3 s
on the first tester's plate. Nothing stayed "checking" for ever. The shape never jumped:
faceted shading turns smooth and dotted seam lines become solid. Drags of the section arrow
and the Move handle are smooth, and the result waits until release. Commands pressed during
the preview did what was picked. What gets in the way is findings 1, 3, 4 and 5 below.

## New findings, worst first

1. **The panel shifts by 20 to 40 px when the exact body arrives, so typing goes into the
   wrong field. Wrong number.** Box selected, Width 40, Return. About 0.6 s later the measure
   lines get shorter and every field below moves up. A click where X had been, then -30:
   "Position Y -30 mm", and the box dropped. Also on Extrude, Hole and Mirror panels.
2. **A body made by the triangle engine has edges and faces split along triangle lines, so a
   chamfer covers only part of a picked edge. Wrong shape.** An 80 by 50 by 12 plate, a block
   joined on top with Shift-click Extrude, a 5 mm fillet on the block's front vertical edge
   (the body is now "about"). The plate's 80 mm top front edge picks as "1 edge, 70 mm" and
   the chamfer stops 10 mm short. With the fillet suppressed the body is exact and the same
   chamfer runs the full edge.
3. **"about" for good, with no reason given. Confusing.** A box and sphere Union, a fillet on
   a Union, a pattern of nine: the panel says "about" and nothing else.
4. **A measurement taken during the preview is thrown away when the exact body arrives.
   Confusing.** "Measurement cleared because the measured body changed", though the user
   changed nothing.
5. **Picks in the first 0.1 to 0.3 s after an edit are refused. Blocks briefly, rare.** "Wait
   for the body to rebuild before picking a part", though the edge was lit. Once, Hole then
   gave an unrelated reason.
6. **Messages that name the wrong thing. Confusing.** Delete on a sketch under an Extrude or
   a box under a Fillet says "the base of a combination cannot be deleted on its own", with
   no way out. "Mirror 1: Circular Pattern 1 repeated once on Hole 2" names the body by an
   inner feature. Escape right after Hole: "Feature cancelled because its document or
   selection changed". A too-small circle: "circle radius must be positive".
7. **Escape during a Move drag does not cancel it.**
8. **A second copy of Solid opens the same file without a word.** Save in the second copy is
   correctly refused, but nothing warns at open.
9. **Cosmetic.** The object list cuts names in deep trees; `Centre` in the Hole panel looks
   like a label; a double space in "Move  20, 0, 0 mm"; a Mirror of a cut that removes
   nothing reports "repeated once" with no hint.

## What worked well

- The README tour, exactly as written.
- Sketch Fillet together with dimensions. Patterns and Mirror of features. Hole Centre.
- Section and Measure labels. Undo and redo of 45 steps each way.
- Save and reopen gave identical numbers. The discard guard survives clicks and Escape.
- Every STL closed: the tester's part, the four samples, a file of six test bodies.
- Exactness against formulas, each to the digits shown: cylinder 565.487 mm3 and 433.54 mm2;
  a box with every edge rounded at 1 mm, 3800.136 and 1420.46; shell 1068 and 2208; the
  notched plate 281.15 and 314.283; the revolved ring 395.841 and 395.841.

## Looked for and not found

- Any reason shown for "about".
- A warning when opening a file another copy of Solid already has open.
- Escape cancelling a Move drag.
- Delete of a sketch offering to take its feature along.

## Where each finding went

| Finding | Ruling sent to |
| --- | --- |
| 1, 4, 5, 7 | View engineer: the panel never moves a field; a measurement is worked out again; a click between two pictures is kept; Escape cancels a Move or Rotate drag |
| 2, 3 | Kernel engineer: a fillet on a combination goes exact behind a check; the limits of eight are raised; a flat face of a triangle-built body is one face; "about" says why |
| 6, 9 | Patterns engineer: Delete's and Mirror's messages, the object list, the `Centre` button |
| 8 | Known problem for now |
