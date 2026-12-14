# loftnames1: the closing round (to the engineer of the branch), 2026-12-14

Stage 2 is taken as handed back (`loftnames1-stage2-handback-opus.md`), six commits and
all. The two engine tests that pinned "Loft sides have no names" were right to rewrite: they
held the fault.

**The facade commit `8c2dc57f` is read and accepted** (the architect's own read, N-085): a
side has a curve's role only where an edge of the face lies on that one curve of the first
section, every sample within the Revolve's 1e-3 mm; none or more than one, no role. It
indexes the first section's curves as the Extrude's and the Revolve's arms index theirs
(`sketch_curves(...).flatten()`), and it fails closed: where the proof is missing the face
has no name, as before, and never another face's.

What is left before the review, on the same branch and worktree, same rules:

1. **Merge `main`** (`git merge main`; it now holds `chamferend1`, with its three lines in
   `vendor/csg_brep_model/src/tess.rs`, two facade tests and the model's `chamferend`
   table, and `areawait1`, five lines in `app/src/combine.rs` and a test). The changelog
   will conflict: both sides are kept, each piece with its own "Still open" list directly
   under its own heading (on `main` the Chamfer's piece is first under v0.34.5 with its
   list under it; yours follows the same form).
2. **The Chamfer's cell leaves `DIFFERS`** (N-319: whichever of the two branches merges
   second takes it out). With `main`'s repair the conical-Loft Chamfer of 1 mm is exact:
   review BB read 22.625482 mm3 removed on a window against 22.625459 by hand. The cell's
   record changes by that rule and by nothing else: say its old and new line. If any other
   cell of `refsay`, `refgone` or your `loftnames` tables moves with the merge, stop and
   say which, with both lines.
3. **The changelog's two volumes.** `main`'s piece says the block cut by a conical Loft
   reads 0.0006 mm3 above the hand figure before the Chamfer (79131.481101 against
   79131.480531); yours gives the cone as 78262.9622 against 78262.9611. If they are two
   parts, each line names its part so that neither reads as correcting the other; if they
   are one, one line. Take out any sentence that says `main` lacks the Chamfer's repair.
4. **Runs on the merged head**, serial, release, offline, four threads: the engine's whole
   crate (not run since `bcef5fb7`); the facade's crate by package
   (`-p makepad-csg-brep-model`; 38 expected with `main`'s two); the model's `refsay`,
   `refgone`, `chamferend` and your `loftnames` suites; the app's `combine` and
   `refresh::tests::sketch_area`; `tools/gate/volumes.sh`. Not the model's whole crate
   again and not the app's filtered tables again: they ran before the merge and the merge
   brings nothing they read but the facade's three lines, which the volumes and the
   `chamferend` table hold.

Hand back in at most 250 words: the head; the conflict and how each side stands; the
cell's old and new line; any other moved cell; the runs with counts and seconds; what was
not run; the tree clean and nothing of yours running.
