v0.20 "Measure and mirror" is merged into `main` and at the gate, together with v0.18 (STEP
export). Two versions in two hours, both clean: thank you. Your next one is the second thing
the designer reached for after sketches that refer to the part: **v0.24 "Planes"**. One
small correction to v0.20 comes first.

## In your worktree

You are on a new branch `v024`, cut from `main` (v0.15, v0.17, v0.18, v0.19, v0.20).

## First: a file with a new kind of data takes a new version

In v0.20 a mirror across a picked face and a circular pattern about a pick are written as
file version 15, the number v0.19 took for a pattern along an edge. v0.19 is a tagged
release that reads version 15 and does not know these two. A file is given a new version
whenever it holds something an older build does not know, so that the older build refuses
it with words and never reads it wrongly (decision N-056). Version 18 is yours already for
density: a document with a mirror across a picked face, or a circular pattern about a pick,
writes 18 as well. A file that v0.20 wrote as 15 with such a mirror still opens. One commit,
with tests for each case and for a document that has only an edge pattern (still 15).

## The bigger picture of v0.24

The designer's angle bracket needs two gussets, 10 mm in from each end. In SolidWorks: a
plane 10 mm from the end face, a triangle on it, extrude from the middle, mirror. In Solid
they sketched on Front, extruded both ways, typed a Z position, mirrored across Front and
joined the bodies: four extra steps, and the gussets are placed bodies that stay where they
are when the bracket is made longer. A sketch can live on a base plane or on a face of the
part, and nowhere else. A reference plane is the missing place. After your version a person
can put a sketch anywhere, measured from the part, and it stays measured from the part.

## Rulings

1. **A Plane is an item in the tree.** It is made from a base plane and a distance; from a
   flat face of a part and a distance (zero allowed); or midway between two parallel flat
   faces. One button, **Plane**, which reads what is picked (a face, two faces, nothing) and
   says what it made. Its distance is a field in its panel.
2. **It is seen and picked.** A plane is drawn as a pale rectangle with a border and its
   name, large enough to frame the part it belongs to, in front of nothing: a body hides it
   where it is behind. It can be hidden like any item. It is picked by its border in the
   view or by its row.
3. **It follows what it was made from.** A plane from a face follows that face by name
   (N-042), with its distance; a plane midway between two faces stays midway when either
   moves. When a face is gone it says which, as a sketch on a face does (v0.15), and Use
   Pick gives it another.
4. **A sketch on it.** With a plane selected, Sketch on Face starts a sketch on the plane.
   The sketch belongs to the plane as a face sketch belongs to its face (v0.15's
   attachment), and follows it. Extrude on a sketch on a plane that was made from a part
   adds to that part, as v0.15 does for a face (with Separate body); on a plane made from a
   base plane it makes a part of its own, as today.
   Proof, the designer's gusset: an L-shaped bracket 80 long; a plane 10 mm in from one end
   face; a 30 by 30 triangle on it; Extrude 6, both sides; one body. The bracket made 120
   long: the gusset is still 10 mm from that end.
5. **A mirror across it.** Mirror with a plane picked uses it, by the mechanism you built in
   v0.20 for a face. Proof: a plane midway between the bracket's two end faces; the gusset
   mirrored across it; the bracket made longer; both gussets are 10 mm from their ends and
   the volume is the formula's.
6. **Section on it.** The section plane can be put on a Plane item, as on a face.
7. **No cycles.** A plane follows a face of the body as it is below any feature built on a
   sketch on that plane. The guard of v0.15 covers it; a plane that would come to depend on
   itself is refused with words.
8. **A build never changes the document.** Where a plane is after the part changed is
   worked out by the build and shown; it is not written back.
9. **Files.** A new file version, written only when a document has a plane. Take the number
   that is free on `main` when you merge; keep it in one place.
10. **The demo**, `demos/v0.24.sh`: the proofs of rulings 4 and 5; a plane 20 above Top with
    a sketch and a part on it; the section on a plane; a plane's face taken away, the
    message, Use Pick; undo and redo; save, reopen, same bodies.
11. **Not in this version:** a plane at an angle, through three points or through an edge;
    axes and points as items of their own.

## How to work

- In work beside you: v0.16 (history and roll back, merging now: it owns how a new feature
  wraps the body shown), v0.21 (an exact Shell), v0.22 (sketches that refer to the part's
  edges: the sketch code and the attachment of v0.15, which you now use too: keep your
  plane's reference in files of its own where you can), v0.25 (more sketch tools), v0.27
  (STEP import). Name every shared file you change.
- Everything else as in your last brief: tests with their neighbours; the demo scripts'
  texts and click places (a new toolbar button moves others: `demos/v0.12.sh` counts them);
  the changelog entry, README lines, a few lines of `docs/ARCHITECTURE.md`; the release
  checks before you hand back (your demo five times, every other demo once, the whole
  suite; `CARGO_BUILD_JOBS=4`); the timing table; about three hours; and a hand-back that
  **leads with "Can this be merged: Yes" or "No"**, in your last message and in
  `DIR/report-v024.md`.

The environment rules are the ones you were given. Commit on `v024` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019
