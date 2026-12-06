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
