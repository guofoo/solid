Your merge of Up to Next was right, and "No" was the honest answer with a test of `main`
failing beside it: that test (a hundred holes running out of the old 15 s) is repaired on
`main` now, by one exact build of up to 120 s of CPU, and your branch is merged (`f094521`).
You are in the same worktree on a new branch, `upto2`, cut from today's `main`.

A reviewer who wrote none of today's code then ran probes against it and confirmed one fault
in Up to Next. It is the worst kind this product has: a wrong body that is called exact.
The review: docs/notes/2026-12-02/review-f-afternoon-of-v0.31.md (finding 2, and the
paragraph "Up to Next" under "Probe outcomes"); its probe: docs/notes/2026-12-02/review-f-probes/review_last.rs.

## The fault

`crates/engine/src/extrusion_end/first_wall.rs:128`, `:153`, `:275`. For a curved face that
is not a cylinder, the region the tool can reach is taken from the face's projected display
triangles. A 2 mm plate with one raised step and, behind it, a spherical wall of R10 (made
by revolving a half circle, so the stock is exact) takes a cut of two outlines. One needs 36
mm to clear the step. The other is a circle of 10 mm that overlaps the sphere's true
silhouette by 0.01 mm at 13 degrees round it. That one enters the sphere before the first
has cleared the step, so there is no depth at which both are in the gap, and the cut must
be refused. Solid accepts it as exact, adds a face to the sphere, and takes 0.0018133 mm3
out of it. At 0.03 mm of overlap it refuses correctly; at 0.05 mm of clearance the sphere is
left alone.

## What must be true

1. **A cut with Up to Next never removes material from a wall beyond the first, by any
   amount, and never calls such a body exact.** Where triangles decide whether the tool
   reaches a face, they decide it with their own error on the safe side: a tool that comes
   within the triangles' chord tolerance of a face (in the plane of the profile and along
   the cut) is taken to reach it. Then either the cut is refused in your words ("Up to Next
   meets [face] again before the whole profile clears [face]. Choose Blind or Up to Face"),
   or the face is worked out by formula as cylinders are (a sphere and a cone have closed
   forms for where a round or a straight-sided tool meets them: do the sphere if it is
   thin, and say what you did).
2. **A check after the cut that does not depend on the estimate**: your "no new floor at the
   stop" check found nothing here, because the nick is on the sphere, not at the stop. Add
   one that would have: after the cut, no face of the stock other than the faces of the
   first wall has changed (by name, by area, or by the count of its edges: whichever the
   engine can give exactly), and if one has, the feature fails and says which. This check is
   the one that stays when the next estimate is wrong.
3. The neighbours, each tested against a formula or a refusal: the reviewer's case at
   overlaps of 0.001, 0.01 and 0.03 mm and clearances of 0.001, 0.01 and 0.05 mm, at 0, 13,
   45 and 90 degrees round the sphere; a cone, a torus (a fillet's face) and a spline face
   as the second wall; a second wall that is a cylinder entered off its centre line (yours
   by formula: it must still pass); one outline and two; the same after the part is
   resized. Every test you wrote for Up to Next still passes, and the designer's two cases
   (the enclosure's cut with a chamfer elsewhere, the pillow block's oil hole) still work.
4. Every acceptance check of the exact path stays. Change nothing under `vendor/`: a change
   to the kernel or its facade is reviewed by the architect itself (decision N-085); if this
   cannot be done without one, stop and say what is missing.

## Where others are

Five engineers are at work in other worktrees. One builds holes on round faces and gives a
Hole an Up to Next depth by calling your code (`crates/engine/src/extrusion_end*`): keep the
functions it calls as they are, or say in your hand-back exactly what changed in their
signatures. One repairs a half Revolve, the repeat's fall-back under another feature and
the loose-piece notice (`exact.rs`, `exact/recipe.rs`, `repeat.rs`, `combination.rs`). One
repairs an "about" volume that is wrong and how a dimension is stored. One finishes small
true-ups. One repairs the held Quit and the table of volumes' test.

## The rules, as before (read them again)

- Edit files only in this worktree and in your report folder
  (/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019 ).
  Tools may write where they normally write. `../mp/makepad`, `../mp/relax` and `../solid`
  are read-only; the main checkout and the other worktrees belong to others.
- No network requests of any kind. No installs. No external crates. Builds are offline, with
  `CARGO_BUILD_JOBS=6`.
- Start the app only with its window hidden and folders of your own
  (`SOLID_DATA_DIR`, `SOLID_LOCK_DIR`). Stop every app you start with
  `./target/release/solid-remote N quit` and confirm that it has gone. Never use kill or
  pkill. Never press Open, Import STEP, Save As or an Export button on a window, and never
  Save a document that has no path. Leave no process behind.
- Commit on `upto2` only, with plain `git commit`. Never check out, merge into or commit on
  `main`. Never push. Never rewrite history.
- A test waits for a fact, up to the seconds in `tools/gate/hang-seconds` (`GATE_WAIT`).
- The changelog: a bullet under the heading
  `## v0.31.2: sketch habits and small true-ups from the fourth by-hand session (2026-12-02)`
  at the top of `CHANGELOG.md`. Leave `docs/` and `AGENTS.md` to the architect.
- Before you hand back, on a release build of the branch: `demos/v0.23.sh` three times; every
  other `demos/*.sh` once; `cargo test --release --offline --no-fail-fast`; and
  `tools/gate/volumes.sh` (every line that differs is explained; do not write the table
  anew). A failure is reported as a failure, a skipped check as skipped.
- Timebox: about ninety minutes.

## What to hand back

Your last message, and a copy in `report-upto2.md` in your report folder, at most 250 words.
**Lead it with: "Can this be merged: Yes" or "No", and if No, exactly what stands in the
way.** Then: how a curved wall's reach is decided now; the check after the cut and what it
compares; per neighbour what happens, with the volumes; what is still decided by
triangles; the files you changed; any signature the Hole's engineer must know of.
