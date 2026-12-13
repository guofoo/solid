# `seed1`, round 3, the rest: the engineer's hand-back (Opus), 2026-12-12, head `3dd33e4c`

Word for word, as it reached the architect by message at about 19:40 (the harness allows
one hand-back call for an agent and this one's was used at 15:04, so it came by message).
The message it answers: the `seed1` section of `after-check-messages.md`, sent at about
19:09. What followed: decision N-253, review AR's second read.

---

seed1 round 3 (the rest) is done: no fault found, main is merged, the final narrow run passed (124), head 3dd33e4c, tree clean.

1. The table: app/src/refresh/tests/seed_off/table.rs. The lists are read from the sources:
- Command: 40 variants. `entry()` has no wildcard, so a new variant does not compile there (tried: Command::Probe gave E0004 at table.rs:176).
- property_actions: 23 names. A new box fails the_table_holds_every_entry (tried with ids!(probe_box)).
- Field: 13 variants; the three ways out of a field are driven (Return, Blur, Escape).
Can leave a repeat idle, run with Hole, Pattern and Mirror each off in turn: Undo, Redo, Suppress on and off, Linear, Circular, Mirror, RollForward, Duplicate, whole_body.
Not driven:
- Save, SaveAs and the two exports: forbidden here.
- Import, Reload, Close, Quit, Backup.
- Finish(all five), UsePick, the four edge commands: they wait for picks.
- Sketch: works only inside an open sketch.
- Boxes: reverse_direction (sketch-point Holes only), sketch_marks, separate_body, both_sides, rib_flip, cylinder_other_end, from_edges, hole_points, centre_hole. viewport is not a box.
- Fields: Driving, Outline, Point, Dimension, AxisMeasure, RoundMeasure, ExtrusionEnd.
Entries I am unsure of: choice fields were skipped (Hole type, the Pattern's axis, the Mirror's plane); Delete Alone and RemoveFeature are checked by the oracle only with Hole 1 off; Combine passed but I did not confirm it was accepted.

2. Creation on a Hole that is off: Mirror, Linear and Circular each read "Created X. X repeats nothing while Hole 1 is suppressed", volume 64000. Mirror of an idle Pattern passes. The link's suppressed Cut gives "Created Mirror 1. Mirror 1 repeats nothing while Cut 1 is suppressed". With the guard out these fail, and the Cut case brings back "Change the mirror plane".

3. A_live_row_marked_idle_by_a_fault_is_not_excused. With caption-based idle put back, the oracle lets the case with no notice through, and the cell fails.

4. Open, Recent, Recover and New say nothing. A refused edit says nothing, and the suppression after it is named in full. Undo then the same suppression names it again. With the reset out, open, Recent and Recover say the sentence.

Runs (real/user/sys seconds):
- Final, seed_off+notices+patterns::+combine::+recent: 124 passed, 1 ignored; 340.16/1356.05/141.07.
- Table: 83.40/229.04/44.69. Notices: 89.91/172.15/24.54.
- Rule-outs: 11.46/26.58/3.42, 14.68/38.43/2.05, 15.46/48.60/4.24.
Not run: whole crates, status tables, demos, volumes, the window.
