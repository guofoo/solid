# Sketch habits: hand-back of branch `bh3sketch` (2026-12-02, about 13:10)

Built by a Codex engineer (four commits), who was stopped by the usage limit at 11:34 before
handing back, and checked and finished by a Claude engineer (Opus). This is the architect's
record of the second engineer's report, which was delivered as a message.

**Can this be merged: Yes.** Branch `bh3sketch` at `5839007`. All four items were already done
in the first engineer's commits; the second merged `main`, moved the changelog bullets under
v0.30.6 and added one repair.

1. **Several values in one field.** Sketch Row reads "5 8 X" and "5, 8, X"; the Rectangle's
   size and the coordinate pairs of the path field take spaces or commas as well. What cannot
   be read is refused in words ("Enter X, Y or Line for the row direction") and the sketch is
   left as it was. Tests: `row_entries_accept_spaces_commas_expressions_and_units`,
   `coordinate_pairs_accept_spaces_including_on_both_sides_of_an_arc`.
2. **Mirror about a sketch axis or a line picked last.** Either axis, a centreline, or a drawn
   line picked last; the copies follow the originals. Tests: `mirror_uses_either_sketch_axis…`,
   `mirror_uses_the_last_drawing_line…`,
   `mirror_about_a_drawing_line_follows_the_seed_and_preserves_the_axis`. The repair of the
   second engineer: with a round picked last, the refusal read "Pick a straight line for the
   direction"; it now asks for a straight mirror line.
3. **A typed length while drawing a Line.** After the first click, a typed length, or a length
   and an angle, places the end and leaves the dimensions, in one undo step. Tests: the four in
   `app/src/sketch_tools/typed_line_tests.rs`.
4. **Named fields for Row and Ring.** Row shows Count, Spacing and Direction; Ring shows Count
   and asks for a centre point; each has Apply and Cancel. Direction is still a plain text
   field, because the lists of N-077 were not on `main` yet. Tests: three in
   `app/src/sketch_copies/panel_tests.rs`.

Checks on a release build: `demos/v0.25.sh`, `v0.30.sh`, `v0.22.sh` and `v0.17.sh` pass; the
whole suite passes; the model suite passes with `SOLID_SKETCH_COMPARE=1`. No demo script
changed and there is no change of file format.

Not done: except for the mirror check, the tests were not shown to fail on the old code (most
use functions that exist only on the branch); the other demo scripts were not run; the label
of a 90 degree angle is drawn some way from its line.
