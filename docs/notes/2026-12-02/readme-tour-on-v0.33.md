# The README followed to the letter, on the build of 2026-12-02 23:44 (v0.33, in its release check)

By a Claude agent (Opus) acting as a reader of the README. It could not write its report
file (the harness refused the write), so this is the architect's record of the report that
came as a message: the counts, every finding and the lists are as the agent gave them; its
table of sentences that were "as written" is summarised, not copied line by line. Pictures
(48) are in the session's scratch folder under `tour/pics/`. The brief is
`rulings/readme-tour-brief.md`.

Clock, read with `date`: started Wed Dec 2 23:45:45 PST, finished Thu Dec 3 00:09:57 PST.
Eight hidden apps were started and each was stopped with `quit`; no cargo, no kill.

## Counts

- README: 104 sentences. 72 as written, 3 differ, 1 cannot be done, 15 not followed (cargo,
  or a button that raises a file panel), 13 not tried for lack of time.
- The how-to sentences of the changelog's entries v0.33, v0.32.2, v0.32.1, v0.32 and
  v0.31.3: 39. 25 as written, 3 differ, 2 cannot be done, 9 not tried or not observable.

## What differs and what cannot be done, worst first

1. **README lines 19 to 21, "patterns and mirror ... of a hole".** A Linear Pattern, a
   Circular Pattern and a Mirror of Hole 1 or Hole 2 with Fillet 1 after them say "For
   Linear Pattern, select a part of its own" (the others likewise). With the Fillet deleted
   it works. A Cut followed by later features did pattern. A fault of the product: a Hole
   can be repeated only while it is the part's last feature, and the words do not say so.
2. **CHANGELOG v0.31.3, "refused as redundant".** A distance from a corner to a side, equal
   to the width that Length 1 = 70 already fixes, was "Dimension added", and the degrees
   of freedom stayed at 3. A fault of the product (the fifth by-hand session met the same;
   it is with the sketch's engineer).
3. **README line 6, the status.** At the build's commit it said v0.32.1 was newest and left
   v0.32.2 out of the list of tags. (The architect had tagged v0.32.2 one minute before and
   corrected the README in the next commit.)
4. **README lines 87 to 88, "reads about, and says why".** The row of Linear Pattern 1
   showed "volume 57031.035 mm3" with no "about", while the mass and the area did say
   "about", and no reason was given. A fault of the product.
5. **CHANGELOG v0.33, a Sketch Ring.** It needs a centre point as well as its seeds; Apply
   Ring with seeds only asks for one. The sentence was corrected.
6. **CHANGELOG v0.33, Second direction.** It is not in the Linear Pattern's panel when the
   command is pressed first, only on the finished feature's panel. The sentence was
   corrected.
7. Cannot be done under the brief's rules: Open Recovered (it needs an unexpected stop);
   Rebuild beside the build state and in the row's menu (no build ran out of time; the
   row's menu offered Suppress, Roll Back, Delete, Rename, Hide).

## What was as written (summarised)

The five primitives; Move, Rotate and typed sizes; units and expressions in fields
(`1in + 2mm` gives 27.4, `0.5rad` gives 28.648); Union; planes from a base plane and midway
between two faces; every sketch tool and relation by name, relations while drawing, the
count of degrees of freedom, Sketch Fillet, an outline opened and joined again, Sketch
Mirror, Row, Ring, Offset, Trim, Escape keeping a Line's segments, a Dimension from a
support edge, the origin and the axes; Extrude, Extrude Cut, Revolve; End and Depth with
Blind, Mid Plane, Through All, Up to Face and Up to Next; Reverse Direction; Fillet,
Chamfer, Shell and Hole from a pointed face or edge; a hole at the click, moved by numbers,
centred; points in a sketch and Hole; a hole into a round face from a plane; a Counterbore
M8 filling in 9, 15 and 8.6; Use Pick for a missing pick; Delete and Shift+Delete; the
tree, a part's heading, a face clicked to find its feature, dimensions on a double-click;
the menus on the right button; Roll Back and Roll Forward; a failed feature passing its
stock on; the views; Section capped and dragged; Measure between axes and "94.53 mm to the
face; 10 mm to its plane"; volume, area, centre and mass at a density; undo, redo, save;
Recent; an unfamiliar field reported on Open; a second copy told that the file is open
elsewhere; a cylinder at pi r^2 h (28274.334); the preview, then the exact body, with the
row saying so; the command lines for running and exporting; the four samples; and all four
steps of "Try it", with the volumes it gives (25200, 37800, 49614.602, 50348.496, 7152,
58739.911). In the changelog: Trim, Sketch Fillet, Offset and Horizontal applied at each
click with the tool staying; Parallel at the second pick; Sketch Mirror; Sketch Row;
the feature commands picked after the press; Revolve and its axis list; Hole staying
ready; Escape and the command pressed again; Undo of one application; select first still
working; Mid Plane; a Dimension between two support edges; file versions 33 and 34; the
Depth list; the words for a round face, identical letter for letter; "Hole 2 was not
deleted: Linear Pattern 1 repeats it. Delete Linear Pattern 1 first"; "Sketch 1 position
in Part 1 (mm)".

## Five things the window offers that the README never mentions

Duplicate (toolbar); Shaded Edges (a display mode: the README names only shaded and
wireframe); Select Other (the menu on the right button, to reach hidden faces); Suppress
and Suppressed (a feature row's menu and panel); Replace Reference and Release Reference
(a sketch on a face). Also unmentioned: Marks, Both sides, Remove Feature, New.

## Other things seen, off the README

- **The status bar.** Once a density is set on a part, its notes about density come before
  or in place of every later status message, up to 1,309 px long, with no full stops
  between them: "Created Linear Pattern 1" and "Depth 25 mm" were never shown.
- The Hole's Depth list's button is named "Choose axis". The screw-size list puts M3.5 and
  M7 after M12 (by design: first-choice sizes first).
- **A STEP round trip.** The Plate reads 71563.183 mm3 in the window and 71563.157 when its
  exported STEP is opened again. Part 3 came back named "tour" (the product takes the
  file's name).
- A remote `quit` on a modified document that was never saved asked nothing and left no
  recovery copy. (The remote `quit` is the scripts' own way out and does not go through
  the close request; a person's Quit asks.)
- After Separate body is ticked, the status still says "Extrude adds to the support body".

## Not followed, and not done

Not followed: Open, Import STEP, Save As and the Export buttons (each raises a file panel;
the command lines worked in their place); every cargo line; the loop over the demo
scripts. Not tried: Cut and Intersect; a plane offset from a face; Mirror with a plane;
dragging a point; perspective while sketching; Convert; Sketch points; zoom at the
pointer; "about" on facets; a Shell of a sphere or a torus and several open faces; the
lists of what an export left out; a hole following a resized part; From two edges to its
end. Not observable: the button that asks to wait for a build; what is held during a
solve; Fit before the part is shown.
