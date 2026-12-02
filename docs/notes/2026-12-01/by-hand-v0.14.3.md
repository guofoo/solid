# By-hand session on v0.14.3 (2026-12-01)

A third engineer who wrote none of the code used the release build of `v0.14.3` on a hidden
window: the README's tour, each finding of the second session again, then names as a person
meets them (a part of sixteen items built, saved, then changed hard), exact and "about",
files, and ten minutes of trying to confuse it. Findings only; nothing was changed. This is
their report as handed back. The frames it names were in the session's temporary folder and
may no longer exist.

**Verdict:** v0.14.3 is not yet safe to hand to SolidWorks users without a guide. The first
thing likely to trip them is Delete: select the last feature in the tree (for example
"Chamfer 1") and press Delete, and the whole part disappears. The status bar only says
"Deleted 1 object"; Undo brings it back. The README tour works word for word, and every
finding from the last session is gone or improved. The modelling problems now show up when a
part is changed hard. Fillets and chamfers stay on their edges. Holes, Shell and everything
after a failed feature do not hold up as well.

## The second session's findings

| # | Finding | Now |
| --- | --- | --- |
| 1 | The panel shifts when the exact body arrives | Gone. Rows stayed at the same height through the swap; -30 typed into X went into X. |
| 2 | Joined block, fillet, chamfer: body "about", chamfer stops short | Gone. The body is exact; the edge picks as 80 mm and the chamfer runs its length. |
| 3 | "about" for good, with no reason | Changed. A fillet on a Union and a pattern of 32 are exact; bodies still "about" say why. |
| 4 | A measurement taken during the preview is thrown away | Gone. It is worked out again. |
| 5 | A click in the first 0.1 to 0.3 s is refused | Gone. The pick is kept. |
| 6 | Messages that name the wrong thing | Mostly gone. Still: "Circle radius must be positive". Changed: Delete on a deep sketch advises deleting the top feature "to remove it and its inputs", which is the whole part. |
| 7 | Escape does not cancel a Move drag | Gone. |
| 9 | Cosmetic items | Gone, except a Mirror of a cut that removes nothing, not retested. |

## Names

Fillets and chamfers on picked edges are as good as promised. They stayed on their edges
through a length change from 100 to 200, a width change from 60 to 80, a moved boss and
thickness changes. The README's step 4 fillet stayed on its edge, with exact numbers.

Holes, Shell and anything after a failure are fragile:

- Holes ride the face's centre, so they slide when the plate grows.
- A redrawn outline or a groove reports a face as "gone" while it is plainly on screen.
- One failure fails everything below it, usually with a message about the wrong feature.
- Use Pick only works on the feature at the top of the tree.

Save, quit and reopen gave an identical part. So did 53 undos and 53 redos (163441.273 mm3
and 40436.236 mm2 before and after). Nothing ended up silently in a wrong place, except the
holes sliding with the face centre and a groove hidden by a thicker plate.

## New findings, worst first

1. **Delete on the last feature deletes the whole part. Loses work; Undo recovers it.**
   Click "Chamfer 1", the top row, press Delete: all seven items go, and the status says
   "Deleted 1 object". On a middle row Delete is refused and points to Remove Feature.
2. **Shell cannot be built or repaired after the plate is lengthened. Blocks the person.** A
   100 by 60 by 10 plate with a boss and holes, three vertical corners rounded at 5 mm, Shell
   with the bottom open. At length 160 it works; at 200: "There is no flat outer face at the
   picked point [-149.99160119219755, 0.0, 25.224057803410602] mm". Use Pick gives the same
   error, and so does a fresh Shell.
3. **Holes are placed relative to the face's centre, and one failure takes down everything
   after it. Wrong shape, confusing.** A hole at X -40, Y -20 moved to x = -90 when the plate
   grew to the left; its Mirror copies fell off the body; Fillet 1, Chamfer 1, Fillet 2 and
   Shell 1 then all failed with a message about an edge that was fine. A brand-new pattern
   reported "The hole axis no longer meets the body" until a negative spacing was typed.
4. **A redrawn outline loses the top face, and a failed feature in the middle of the tree
   cannot be repaired. Blocks the person.** Deleting one side of a rectangle removes the
   whole rectangle. After redrawing it, Hole 2 reported "the top of Extrude 1 is gone" and
   everything after it failed. Clicking the face selects the top item, so Hole 2's Use Pick
   never shows; its X, Y and Centre are hidden while it has failed. Only Undo got out.
5. **A cut that splits a hole's face says "gone" instead of asking for a pick, and Use Pick
   moves the hole. Confusing.**
6. **A positive depth on an Extrude Cut silently removes nothing. Wrong shape.** The tool's
   Height reads -10; typing 3 sends the cut upward into the air, with no message.
7. **The known face-sketch problem is silent. Wrong shape.** Thinning the plate leaves the
   boss floating above it; the Union reads "Union of 2 bodies" with the volumes summed.
8. **Escape in the Line tool throws away the drawn segments. Confusing.**
9. **Cosmetic.** A shift-clicked face stays lit after its feature has used it; long chains of
   failure messages run past the status bar; some steps read only "Undo" or "Redo"; a Shell
   can read "(failed)" while suppressed; "a body that is not part of another" is jargon;
   "5mm" and "2+3" are refused.

## What worked well

- The tour, word for word. The panel holds still while the exact body arrives.
- Refusals with nothing or the wrong thing selected are clear. Field input is handled well.
- New with unsaved changes asks for a second press. A second copy's Save is refused.
- Every STL was closed: the tester's part, the four samples, two more files.
- Numbers against formulas, all to the digits shown: a cylinder, a disc, bolt circles of 12
  and 32, a 3 mm fillet at a boss's foot, a 1.5 mm chamfer on a boss's rim, an open box shell.
- Time to the exact body: 0.6 s for the plate sample and about 1.6 s for the bracket and
  flange after opening; about 2 s after an edit on a part of sixteen items; a bolt circle of
  12 in 0.95 s, of 32 in 1.7 s; at 33 it settles as approximate, with its reason, in 0.54 s.

## Looked for and not found

- A way to repair a failed feature that is not at the top of the tree.
- Features after a failed one still building, as in SolidWorks.
- A warning when a Union's inputs do not touch, or when an edit makes a cut remove nothing.
- Deleting a single line of a rectangle.
- Hole positions measured from an edge, or kept fixed in place.
- A way to put a cut before an existing hole in the tree.

## Where each finding went

| Finding | Ruling sent to |
| --- | --- |
| 1, 6, 7 (the notice), 8, the new pattern's first values, the small wording items | Patterns engineer: Delete removes the selected feature and Shift+Delete the part (replaces half of N-020); a cut's depth is a positive depth; a combination that changes nothing or falls apart says so; Escape in the Line tool keeps an open path |
| 2, 3, 4, 5 | Kernel engineer: the Shell pick; a hole stays where it was put; a failed feature is repaired wherever it is in the tree; Use Pick on a Hole chooses the face, not a new place; a feature whose input failed says so |
| Deleting one line of a rectangle; features after a failed one still building; a cut before an existing hole | Not in this round: they need the sketch's loops and the tree's order reworked |

## Recheck on v0.14.4, by the same tester

**Verdict:** close, but still not for SolidWorks users without a guide. The first thing that
will trip them: clicking any face of the part and pressing Delete removes the last feature in
the tree, with no question asked, even when the face clicked belongs to something else. It
can be undone, and the status bar says what was removed.

| # | Finding | v0.14.4 |
| --- | --- | --- |
| 1 | Delete on the last feature deletes the whole part | Gone. Every case undid cleanly with a named step. |
| 2 | Shell refused after the plate is lengthened to 200 mm | Gone. |
| 3 | Holes slide with the face centre; everything above a failed Mirror fails with a misleading message | Gone. Holes stay at x = -40; the features above read "(waiting)" and name the Mirror. |
| 4 | A redrawn outline: Hole 2 "gone", and a hole in the middle of the tree cannot be repaired | Changed. The redraw still breaks features named after the old outline (now a listed known problem), but each was repaired in place with one Use Pick, under a Shell too. |
| 5 | A cut splits the hole's face: "gone", and Use Pick moves the hole | Gone. |
| 6 | A positive depth makes a cut remove nothing | Gone. |
| 7 | A boss floats over a thinned plate, silently | Gone: "Union 1: The bodies do not touch". The root cause is the known face-sketch problem. |
| 8 | Escape in the Line tool throws the lines away | Gone. |

The sixteen-item part saved by v0.14.3 opened to the same volume and area with every hole in
its place, and growing its plate left the holes fixed.

New on this pass:

1. Clicking any face, then Delete, removes the last feature (the boss went when the plate's
   top was clicked).
2. After a successful Use Pick on a Hole the status reads "Select a failed or suppressed
   finishing feature", which reads like a refusal.
3. A careless repair moves a hole onto another face with no word about it.
4. Deleting a Fillet from the middle of the tree made a Hole above it report its whole face
   as "split". Delete on a pattern that a Mirror repeats says "Remove the pattern first"
   where it means the Mirror. Shift+Delete's undo step is named after the top feature.
5. Cosmetic: a failed Hole's empty fields show "Your text here"; the view blanks for a
   moment when a failed feature is selected.

These went to the patterns engineer (Delete acts on the feature that made the clicked face;
the messages and the undo label) and the kernel engineer (the false "split", what a repair
says, the cosmetic items), as v0.14.5.
