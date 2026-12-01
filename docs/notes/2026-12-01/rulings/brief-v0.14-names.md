v0.6 is merged and tagged: thirteen demo scripts and the whole suite pass on `main`, and the
cylinder reads 28274.334 on my frame. Thank you. The two-phase design is now decision N-040.

You wrote the hand-over for the next step, so it is yours: **v0.14 "Names"** (planned as
v0.6.1; it gets a number of its own, decision N-041). Read `docs/ROADMAP.md` (v0.14) and
N-019, N-020, N-021 in `docs/DECISIONS.md` again first.

## The bigger picture

A fillet, chamfer, shell or hole remembers where it was put as a point in its body's frame
(N-019). After a large edit below it, another edge can be nearest that point, and the feature
moves there without a word. Every person who edits a part they finished will meet this, and
it is the difference between a sketching toy and a parametric modeller: a feature belongs to
"the edge between the top and the right side", not to a place in space. The exact kernel was
brought in for this. After your version, a part built once can be resized and stay the part
its maker meant.

## In your worktree

`main` is at tag `v0.6`. Start a new branch there: `git checkout -b v014 main` in this
worktree (branch `v06` is merged and finished). Everything about the environment is as before.

## Rulings

1. **A pick has a name.** When a face or an edge is picked for Fillet, Chamfer, Shell or
   Hole, the feature stores what that face or edge is, in terms that survive an edit: which
   item of the document made it and which part of that item it is (the top of Extrude 1; the
   side of Extrude 1 that comes from Line 3 of its sketch; the wall of Hole 2; the blend of
   Fillet 1), and for an edge the faces it lies between, with whatever more is needed where
   two faces share several edges. The point stays stored beside it (N-019), for files, for
   the mesh path and as the place on a face (ruling 4).
2. **A feature stays on what it was put on.** After any edit below it (a size, a sketch
   dimension, a position, an input of a combination), the feature is rebuilt on the face or
   edge with that name, wherever it now is. The proof case: a 60 by 40 by 10 plate with a
   fillet on the top edge of one short side; the length changed to 200; the fillet is on the
   same short side's top edge (today it jumps to a long edge).
3. **When the named thing is gone, the feature says so.** If the face or edge no longer
   exists (its sketch line was deleted, another feature consumed it, a combination removed
   it), the feature fails as features fail today, the last good body stays, and the message
   names what is missing in the document's own words ("Fillet 1: the edge between the top of
   Extrude 1 and its side along Line 3 is gone"). It never lands somewhere else instead. If
   one name now matches several pieces (a face split in two by a cut), say which rule you
   chose and why it is what a person would expect.
4. **A hole stays where it was put on its face.** The name says which face; the stored point
   says where on it, and moves with the face (a plate made thicker lifts its top face and the
   hole's entry with it). `X`, `Y` and `Centre` keep their meaning.
5. **The seam.** A `Solid` can say which document item each of its nodes came from (an opaque
   tag; the engine does not learn what an item is), and a `Mesh` built on the exact path says
   for each face and edge what it is, as an engine type the document can store and write to a
   file. No kernel type crosses the seam, and the app does not look inside a name except to
   show the message of ruling 3 (ask the engine or the document for the words).
6. **The preview agrees with the truth.** The mesh path cannot resolve a name. Where you can,
   let the preview use what the last exact build found for a name, so that the picture does
   not show a feature on one edge and then jump to another. A build never changes the
   document, does not mark it modified and adds no undo step. Say what you did and what can
   still flicker.
7. **Picking on a preview.** A person can press Fillet while only the preview is shown. The
   feature still ends up with a name: say how (my expectation: the command's own build on the
   worker resolves the point against the exact body and the name is stored with the same undo
   step). If the exact path cannot build that body at all (the kinds in your fallback table),
   the pick stays a point and behaves as today.
8. **Files.** The file version goes up by one. Every older file opens; its picks are points
   and behave as today until the feature is picked again. A file with names opens to the same
   bodies it was saved with.
9. **A sketch on a face follows its face**, if it is thin enough: the sketch stores the
   face's name and sits on that face after the body changes (a plate made thicker carries the
   sketch on its top face up with it), in the same frame rule as today's placement. This
   replaces N-021. If it turns out deep, leave it, say what stands in the way, and it stays a
   known problem.
10. **The demo**, `demos/v0.14.sh`: the plate of ruling 2; the README tour's part with its
    width changed far enough that the old build moves the fillet; a hole following its face
    when the plate is made thicker and wider; a chamfer on the rim of a hole after the hole's
    diameter changes; an edge removed by deleting its sketch line, and the message; an older
    file with point picks building as before; save, reopen, same bodies.

## How to work

- Three other engineers are fixing review findings right now in `crates/model` (patterns,
  Remove Feature), `crates/engine/src/finish.rs` and `mesh_engine.rs` (where a hole enters,
  one function to decide a hole's face), `app/src/finish/`, `app/src/patterns.rs`, the sketch
  tools, the view and the save path. Their work lands on `main` before yours as v0.6.1.
  **Add, do not rearrange**, and at the end `git merge main` into your branch and resolve
  what conflicts: the branch you hand back contains `main` as it then stands.
- Design first, briefly, in your own head or scratch: the name's shape, where it is made,
  where it is resolved, what happens for each kind in your coverage table. Then one ruling at
  a time, the test first, seen to fail for the right reason.
- Thin first: names for what the exact path builds; everything else stays a point and is
  listed. When a kind fights you for more than about half an hour, leave it a point.
- Never weaken or delete an existing test. Look at the result on the real window.
- Before you hand back: the release build, the whole suite, every script in `demos/`.
- Write the v0.14 entry at the top of `CHANGELOG.md` with its known problems, and the
  paragraph `docs/ARCHITECTURE.md` needs. Leave `README.md`, `docs/ROADMAP.md` and
  `docs/DECISIONS.md` to me. Commit as you go on `v014`.

## Report back (your final message, also written to DIR/report-v014.md)

Lead with: can `v014` be merged and tagged as v0.14, yes or no. Then: each ruling, done, not
done or changed, with its test; the shape of a name and where it is made and resolved, in a
few sentences; the table of kinds (named, or still a point and why); what you did for the
preview; anything added to the seam; the file version; the test command with pass and fail
counts; the demo scripts' results; the frames I should look at; known problems. Do not paste
source.
