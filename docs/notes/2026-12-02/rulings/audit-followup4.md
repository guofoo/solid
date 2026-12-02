v0.21 "Enclosure" is merged into `main` and at the gate. I looked at your frame: the
designer's enclosure, whole, at 43626.569 mm³ with no "about" anywhere. Your next version
is the two features that same designer missed on their parts and that are geometry more
than interface: **v0.26 "Holes and ribs"**.

## In your worktree

You are on a new branch `v026`, cut from `main` (everything tagged so far, v0.24 and your
v0.21).

## The bigger picture

A Hole in Solid is a plain round hole with a diameter. A designer does not think in
diameters: they think "M8 socket head, counterbored", and expect the clearance, the
counterbore and its depth to follow from that. The tester's flange had bolt holes "of 9"
because the drawing said so; their own would have said M8. Their enclosure wanted tapped M3
holes in its bosses and got plain 3 mm ones. And their angle bracket wanted gussets: in
SolidWorks a Rib is one slanted line and a thickness. With v0.24's planes a gusset is now
possible in five steps (a plane, a triangle, an extrusion both ways, a join), which is
right as a workaround and wrong as the way. After your version a hole is specified the way
a designer says it, and a rib is one line.

## Rulings

1. **Kinds of hole.** Simple (today's), **Counterbore** (diameter, counterbore diameter and
   depth), **Countersink** (diameter, countersink diameter, angle, 90° until changed),
   **Tapped** (drilled at the tap drill's diameter; the thread is not modelled, it is
   recorded on the feature and shown in its row and panel, "M3 tapped"). Depth and through
   as today. One Hole command; the kind is a field.
2. **By size.** A **Size** field takes a metric screw size, M2 to M12 coarse, and fills the
   diameters for the kind: the normal clearance hole, the counterbore for a socket head cap
   screw, the countersink for a flat head screw, the tap drill. The numbers stay editable;
   a hole with edited numbers says "custom". The table is data in one place, with the
   standard each column is taken from named beside it, and a test that pins a few rows a
   person can check (M3, M6, M10). You have no network: take the table from what you know,
   and say plainly in the hand-back that the owner should have it checked against the
   standards.
3. **Exact.** Every kind is an exact body: coaxial cylinders, a cone. Each volume in your
   tests against its formula, to three decimals. Their faces have names (N-042): the wall,
   the counterbore's wall and floor, the cone. So a chamfer on a counterbore's rim holds,
   and a pattern or mirror of any kind of hole works as it does for a simple one.
4. **Old holes are simple holes.** Every older file opens to the bodies it had. A new file
   version, written only when a document has a hole that is not simple or has a rib; take
   the number that is free on `main` when you merge (20 is yours from v0.21).
5. **A Rib from one line.** In a sketch on a plane that passes through the part (a base
   plane, a face, a reference plane), one open line, or a chain of lines, drawn from one
   face of the part to another. **Rib** makes a wall of a typed thickness, centred on the
   sketch's plane, filling the space between the line and the part, and joins it to the
   part. A switch flips the side it fills. It is rebuilt when the part changes, and it
   follows its plane (v0.15, v0.24).
   Proof, the designer's gusset: an L-shaped bracket, base 80 by 60 by 6 and wall 60 high;
   a plane 10 mm in from one end; one line on it from a point 30 up the wall to a point 30
   out on the base; Rib 6: the volume grows by ½·30·30·6, exactly. The wall made 80 high
   and the base 8 thick: the rib still closes onto both faces.
6. **A line that does not reach** the part is carried on in its own direction until it
   does. A line that cannot close a space against the part is refused with words that say
   what is open.
7. **The demo**, `demos/v0.26.sh`: a flange with six M8 counterbored holes on a bolt circle
   (one hole, a circular pattern), each volume against its formula; a countersunk hole and
   a chamfer that stays on a counterbore's rim after the size changes to M10; M3 tapped
   holes in an enclosure's bosses, and what the row and panel say; the gusset of ruling 5
   and the bracket changed; a rib refused; a STEP export of the flange read back to the same
   volume; save, reopen, same bodies.
8. **Not in this version:** modelled threads, inch and pipe sizes, slots as a kind of hole,
   a rib with draft, a rib from several separate lines.

If time runs short, cut from the bottom: ruling 6, then the countersink, then the rib of a
chain. Counterbore and tapped by size, and the rib of one line, are the version.

## How to work

- In work beside you: v0.16 (history, merging), v0.22 (sketches that refer to the part's
  edges; it also changes how a Hole is repaired and moved, and adds a Hole placed from two
  edges: you both touch the Hole's model and panel, so keep the kind and size of a hole in
  files of their own where you can), v0.23 (end conditions for cuts; it moves the Extrude
  Cut recipe into the model), v0.25 (more sketch tools), v0.27 (STEP import). Name every
  shared file you change.
- Everything else as before: tests with their neighbours; the demo scripts' texts and click
  places (a new field in the Hole's panel moves others: search `demos/`); the changelog
  entry, README lines, a few lines of `docs/ARCHITECTURE.md`; the release checks before you
  hand back (your demo five times, every other demo once, the whole suite;
  `CARGO_BUILD_JOBS=4`); the timing table; about three hours; and a hand-back that **leads
  with "Can this be merged: Yes" or "No"**, in your last message and in `DIR/report-v026.md`.

The environment rules are the ones you were given. Commit on `v026` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/audit
