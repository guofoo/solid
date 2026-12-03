# v0.34, Revolve Cut: hand-back of branch `revcut` (2026-12-03, about 12:50; merged at 13:05)

By a Claude engineer (Opus). The architect's record of the engineer's message. The brief
is `../rulings/revcut-brief.md`.

**Can this be merged: Yes.** Head `2f465ccb`, with `main` merged up to `cddd637b`. On
it: every target built with tests; 34 of 34 demo scripts; 2,030 tests, 0 failed; the
table of volumes 38 bodies, all as recorded. The architect's merge was clean and every
target compiled on the merged tree.

**What Revolve, Extrude and Extrude Cut do today** (ruling 1). An Extrude of a sketch on
a base plane makes a part of its own; from Sketch on Face, from a plane made from a part,
or from a "(fixed)" sketch, it joins that part where it stands in the tree. Extrude Cut
cuts the sketch's part, or a selected part, or else the only part the cut meets; meeting
several or none is refused. Separate body is read by Extrude and Revolve; Extrude Cut
ignores it. Revolve used to make a new part always; `names3`'s `revolve_from_sketch`
(v0.33.8) already makes it join, so the engineer kept that and dropped its own.

- **Revolve Cut** (ruling 2): a button beside Revolve; with the sketch selected, pressed
  first, and pressed in the sketch; it asks for its axis in Revolve's words
  (`app/src/features/revolve_cut_tests.rs`, demo step 8).
- **Volumes** (ruling 5), all on exact bodies, in `crates/model/src/revolve_cut_tests.rs`:
  the designer's groove 60,879.877 to 60,790.341, with its bottom at 17: 60,749.108; a V
  groove, 2 pi (28/3) 2; a round bottom, pi^2 (10 - 4/(3 pi)); 90 degrees, a quarter of
  the full groove; a stepped bore, 125 pi; an axis off the origin, two parts, saved and
  opened. A section, a quarter groove and the sketch's bar were looked at on the hidden
  window.
- **The tree** (ruling 3) reads "Cut 1 / Revolve 2 / Sketch 2"; Angle and Axis are edited
  on the Cut's row; one Undo takes the cut back.
- **Refused, with nothing changed** (ruling 6): a profile across its axis, one off the
  part, an open profile, a cut over the whole part ("The cut removes the entire base
  body.").
- **Repeats** (ruling 7): three grooves at a pitch of 4, then mirrored to six, match the
  formula.
- **The demo** (ruling 9): step 8 is `demos/lib/v034-revolve-cut.py` on
  `demos/fixtures/v034-shaft.solid`. The changelog and the README have it.

No file version taken. Shared files, the smallest change each: `app/src/refresh.rs`,
`app/src/commands/picking.rs`, `app/src/dimensions/tests.rs`,
`crates/model/src/document/attachment.rs` (`revolve_on_body` beside
`revolve_from_sketch`), `app/src/layout.rs`. In the sketch, Revolve Cut ends the second
row of the toolbar: in the first row it pushed Loft and Hole off a window of 1,320 points
and broke `v0.8.sh` and `v0.10.sh`.

Not done: a Reverse field (Revolve has none either); a notice when a cut leaves the part
in two pieces (a first try counted a box with a hole as two pieces and was taken out).
