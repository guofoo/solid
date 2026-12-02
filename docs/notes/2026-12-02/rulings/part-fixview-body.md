## Your findings: the view, the fields, Measure, patterns and mass

Rulings say what must be true, not how.

1. **Review finding 8 (a wrong size, silently).** `(1in)in` in a length field gives
   645.16 mm and `2in*3in` gives 3,870.96 mm. What must be true: a quantity has a kind. A
   length field takes a length, an angle field an angle, a count a pure number. A product
   of two lengths is an area and is refused in words that say so ("2in*3in is an area, not
   a length"); so is a length where an angle is wanted. `2*3in`, `3in/2`, `1in+2mm`,
   `(1in+2mm)*2` are lengths. A bare number is millimetres or degrees, as today.
2. **Review finding 7 (wrong distances shown).** Measure from an axis to a face reads 0 mm
   when the face is 25 mm away, because it measures to the face's unbounded plane; from an
   edge to a face that the edge lies on it reads 10 mm or 14.965 mm depending on where the
   click was. What must be true: a distance is the shortest distance between the two things
   named, as they are bounded, and it does not depend on where on them the click fell. When
   the distance to a face's plane differs from the distance to the face, both are given and
   named ("25 mm to the face; 0 mm to its plane"). The guide is drawn between the two
   nearest points. An edge to a face it lies on is 0. Go through every pair Measure knows
   (point, edge, axis, flat face, round face) with this one rule. The reviewer notes that
   this geometry is written in `app/src/measurement/geometry.rs` and belongs in the
   engine: move it there if it fits in your time, otherwise say what it would take.
3. **Review finding 4 (a row of copies jumps to the other side).** A pattern along a named
   edge takes the sign of its direction from the first coordinate that is not negligible,
   so moving the edge's end by 0.02 mm through vertical flips the row. What must be true:
   the direction is the edge's own, from one named end to the other, and it turns
   continuously with the edge; a row never changes side because a number crossed zero. The
   same for the axis of a circular pattern about a pick (which way is positive) and for the
   side a mirror's offset is measured to.
4. **Review finding 6 (a wrong mass).** A Union of two bodies of density 1 and 8 shows 2 g
   or 16 g depending on which was selected first; nothing says a density was dropped. What
   must be true: a part has one density. A combination takes the density of its first
   body, which is shown and can be edited on the result; when another input had a different
   density, the status says so when the combination is made ("Union 1 takes Box 1's
   density, 1 g/cm³; Box 2's 8 g/cm³ is not used"), and the panel shows whose it is. The
   mass is never a number that depends on something the window does not show.
5. **Review finding 9 (something hidden is drawn).** In the view without perspective, the
   edges of a body that is wholly behind another show through after zooming out and back
   in: the zoom keeps the greatest eye distance it has had, and the edge shader pulls lines
   forward by a fraction of that distance. What must be true: what is hidden stays hidden
   at every zoom, in both projections, and edges still win over their own faces.
6. **Review finding 16.** Fit on two parts a kilometre apart sets a scale beyond the
   wheel's limit, and the first wheel step out jumps sharply in. What must be true: Fit and
   the wheel share one range, and a step never jumps.
7. **Review finding 10** (a part at X = 1,000,000,000 mm is invisible though it can be
   clicked: positions are narrowed to 32-bit floats before the camera is subtracted). Fix
   it if it is a contained change in the view's matrices; otherwise say what it would take
   and I will list it as a known problem.
8. **From the by-hand session.** On a flange whose bore was made by Hole 1 and whose bolt
   hole by Hole 2 with a circular pattern, Measure reported the bore's wall as "Curved face
   of Hole 2". Find why and what else is named by the same rule. And an angle typed as
   `1rad` is shown as "57.29577951308232 degrees": a value shown in a field or the status
   is written as every other number in the window is.

Review findings 1, 5, 13, 14 and 15 (files and export) belong to another engineer who
starts at the same time as you, and 2, 3, 11 and 12 (Shell, names) to two others: leave
them.
