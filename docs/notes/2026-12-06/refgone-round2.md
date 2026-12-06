# `refgone`, round 2, sent at 12:49: decision N-142

To the engineer of `refgone` (the same one), after `refgone-handback.md`. Its build of
N-135 is accepted as it stands.

1. **A rim that became whole (case 3).** A candidate at whose ends no face stands but
   its own two is the whole of the curve where its two faces meet when one of them is a
   plane and the other a cylinder, a cone or a sphere; stored ends say nothing against
   it. For any other pair the refusal stays. How the caller learns the faces' kinds of
   surface is the engineer's to find; no change under `vendor/` without saying so
   first. Cells: case 3 (Sketch 4 builds, the volume by hand); a Fillet on the arc;
   there and back; a closed candidate between a plane and a torus, or the two rims of a
   cross hole with a keyway cutting one: refused, as real documents, asserted on the
   body.
2. **A row's references are resolved together (case 1).** The references of one row
   between the same two faces are a group: an edge one finds by any step is not a
   candidate for the others; as many candidates left as references still looking, each
   takes one (a set for Fillet and Chamfer; the nearest piece where each reference has
   its own part). More candidates than references: "has split". First, in a line, what
   Fillet 1's two picks hold on the saved link and after the redraw. Cells: case 1 by
   the designer's steps (the link's 58163.491); `link-redraw-broken.solid`; two picks
   on two of three pieces; two picks, one of whose pieces was cut away with its end
   face.
3. **Delete's bar follows the rule**: it names a row for an edge only when what makes
   one of the edge's two faces goes. The delete table asserts the bar against the build
   in every cell; the cells where they differ counted in both directions, before and
   after.

Owed: the model's whole crate on the final head, the engine's, the volumes, the 19
demos, the app's if the bar's words change; the three cases on the hidden window; the
count of failing cells with each addition out; the three counts again. `main` merged
into the branch before the final runs. About two and a half hours; at most 350 words
back.

## Addition at 12:53: the second point is withdrawn (decision N-143)

The engineer probed the body before building point 2 and reported: on the saved link,
Fillet 1 holds 4 picks, each in a face pair of its own (the top half-rim "Extrude 1 edge
(Arc 1 / top)" with ends [junction, Line 2 (2:side#4)]; the top boss circle; the bottom
half-rim; the bottom boss circle). Each half-rim pick has 2 candidates between its faces:
ends [junction, Line 2] and [junction, Line 3 (2:side#5)]; Fillet 1 holds only the Line 2
half. After Line 2 is redrawn: [junction, 2:side#7] and [junction, Line 3]. One reference,
two candidates: "has split" by the letter. The Fillet's stored click point is (14.72, 4,
-13.54) in the feature frame; the candidates' middles are at z = -16.71 and +16.71.

Ruled (N-143): point 2 (a row's references resolved as a group) is not built. Among the
candidates the ends leave standing, the one on which the pick's stored click lies is the
edge, when it lies on exactly one (within the tolerance by which a click is on an edge,
measured to the candidate's curve); on none or on two, "has split". Points 1 and 3 stand.

## Addition at 13:25: N-143 is withdrawn (decision N-146)

The engineer measured before fixing a tolerance: the stored click is snapped onto the
drawn edge at the pick (`edge_pick_point`), stored in the feature's frame and never
written again. On the link, Fillet 1's "Arc 1 / top" click is (14.72, 4.0, -13.54), radius
20.0 at y = 4; the rim today is r 25 at y = 3 (the link was resized after the pick): 5.10
mm from the piece the saved ends find and 17.02 mm from the other, before and after the
redraw. Over every Fillet and Chamfer that builds today: 717 named picks found in 364
rows; 324 within 0.05 mm of their edge; 393 over (2 at 0.50, 1 at 1.00, 36 at 1 to 5 mm,
354 over 5 mm), each on a part changed after the pick. Its choices: (a) N-143 as ruled,
case 1 stays "has split"; (b) rewrite the click at each build that finds the edge (a model
change: a saved file changes on Open); (c) the nearest piece.

Ruled (N-146): none of the three is built. The click rule is withdrawn; case 1's Fillet 1
stays "has split", N-135's own known case, and its cells assert that and the replacement
of the pick. Points 1 and 3 of N-142 stand.

Also reported, on point 1: with the whole rim found, Sketch 4's projected arc hit "no
longer projects to the same kind of sketch curve"; the engineer keeps the arc on the
circle (the rim's centre, its ends put radially onto the rim). No change under `vendor/`
was needed (the face's kind comes from `properties.faces[i].kind` and the cylinders map).
Accepted, with what it must assert (in the reply).

## Progress word from the engineer (its clock 14:07; read at 14:06): the code is done, the runs go on to about 16:20

Commit `737e129f`, then `main` merged in with no conflicts.
- The click rule is out entirely.
- N-142 (1) is built: the whole rim is found; Sketch 4's arc keeps its extent (centre and
  radius the rim's; its ends keep their angle about the arc's own stored centre); a
  second build and a save and reopen give the same place. Nothing in Sketch 4 uses the
  arc's ends (its only use of the arc is the centre).
- Case 3: Sketch 4, Extrude 4 and Cut 1 build; Fillet 1 fails for its own reason ("1 mm
  wide beside this edge"). There and back puts the ends at the corners again.
- A plane and a torus: refused, as a real document, asserted on the body. A cross hole's
  rims carry no name a pick can store and a keyway's walls are not kept as their ends,
  so that document cannot be built; asserted instead that cylinder against cylinder is
  never a whole rim and that the shaft's own end rims are.
- Case 1: exactly one row fails, Fillet 1 "has split", at 57777.949, equal to the part
  with Fillet 1 suppressed; `link-redraw-broken` likewise, 58001.535.
- Counts: 803 found, 3 lost while there (all Fillet 1, "has split"), 21 rightly gone, 76
  waiting (round 1: 801, 5, 21, 76).
- The bar against the build over 106 cells, after: 8 cells where the bar names a row
  that builds (all CylinderEnd, Hole 1 re-measured); 2 where a row fails that the bar
  did not name (Cut 2 "its tool Fillet 1 failed"; a Chamfer whose edge is gone). The
  counts before are still to run.
- Owed: the delete table with the old bar (13 min), the refgone file with point 1 out
  (8), the window cases (20), the whole model crate (75), engine and volumes (5), the 19
  demos (25).

Answered: go on to the end and hand back when everything has run; the whole model crate
before the window cases, so that a red test shows early; the bar's 8 and 2 beside the
counts before, into the changelog's known list, not repaired in this round.

## Second progress word (read at 15:47): the model's crate red on one test, the old rule written down

Head `959e680c`: 825 passed, 1 failed, 4 ignored. The failing test is `delete_references`'
`the_end_faces_of_a_named_edge_count_and_a_face_pieces_borders_do_not` (finding 14 of
review J's second pass): it asserted that the bar names a Chamfer because the cutter's
face is one end of its edge, which N-142 (3) withdraws. The engineer rewrote it to the
rule as `neither_the_end_faces_of_a_named_edge_nor_a_face_pieces_borders_hold_a_row`
(`built_on` empty; the Chamfer and the sketch stay); that file gives 10 of 10; the
mutation record's T14 was the same rule and is marked withdrawn by N-142. Every other
test file of the crate passed, the delete table (13 min, 106 bar cells) and `refgone` (14
of 14) among them. Next: engine and volumes, the window cases, the demos.

Answered: accepted if the rewritten test also asserts what is built after the delete (the
Chamfer builds on the same edge, now whole, and the volume is a hand figure); if the
Chamfer does not build there, that is a finding and not a test to rewrite. Listed in the
hand-back among the changed expectations, with review J's finding 14 named.
