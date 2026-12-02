v0.26 is merged into `main` and next at the gate. Two merge rounds without a complaint, and
typed causes carried through both: thank you.

Now the two faults I told you about. An engineer who wrote none of today's code reviewed the
geometry and confirmed sixteen faults; the whole review is in `DIR/review-b.md`. Findings 2
and 12 are in your v0.21 Shell. (The others are with four other engineers; leave them.)

## In your worktree

You are on a new branch `fixshell`, cut from `main` (with v0.26).

## The findings

**2. A wrong wall that passes as exact.** A circular extrusion 30 mm tall with a draft that
takes its radius from 24 mm to 2 mm, shelled inward by 5 mm. The result is accepted as
exact. Its inner and outer cones have semi-angles of 0.674741 and 0.632749 radians; a
constant offset keeps the angle. The closed shell reports 16,434.647 mm³ where the offset
cone and cap planes give 15,698.061 mm³. With the small top picked as the opening it gives
the same sealed cavity, exported to STEP as a solid with a void. The acceptance check
catches a wall that is too thin and lets this through. The reviewer points at
`vendor/csg_brep_model/src/ops.rs:587` and `:778`.

What must be true:
- A Shell's inner faces are the outer faces moved inward by the thickness along their
  normals: a cone stays a cone of the same angle, a cylinder a cylinder, a plane a plane,
  each the thickness away. Where the kernel cannot build that, the Shell is not exact, says
  why, and stays what the triangle engine built.
- **The acceptance check proves it, and does not only bound it.** For every face of an
  accepted Shell, the distance between it and its parent is the thickness, to the exact
  path's tolerance. Volume between bounds stays as a second check. Think about what else a
  check tuned on boxes lets through, and say what you tried: a draft on a box; a cone from
  the primitive; a body with a blind pocket whose floor is closer to the outside than the
  wall thickness; a re-entrant corner of an L; a wall exactly as thick as a fillet's radius.
- An open face that is picked is open in the result: never a sealed cavity where a person
  asked for an opening.
- Every Shell that today's tests and demos call exact is still exact with the same volume;
  one that was wrongly exact is now either right or honestly "about". Say which changed.

**12. Two shapes refused before they are tried.** A closed Shell of 3 mm on a sphere of
radius 12, and of 2 mm on a torus of radii 15 and 5, are both marked approximate and left
out of STEP: the engine refuses a ball or a torus as a feature's input before the Shell
reaches the facade (`crates/engine/src/exact/recipe.rs:517`, `:621`), while the facade,
called directly, returns 4,184.601 and 4,737.410 mm³, the analytic values. What must be
true: what the kernel can shell exactly is shelled exactly, primitives included, under the
same acceptance check as everything else; find out why primitives are refused as inputs at
all, and whether Fillet, Chamfer and Hole on a ball, cone or torus are refused for a reason
that still holds.

## How to work

- Reproduce each with a failing test before you change anything; then the neighbours named
  above; one commit per finding. The reviewer's suggested test is number 2 of its list.
- The change in `vendor/csg_brep_model/src/ops.rs` is yours from v0.21: keep it reached by
  nothing but a Shell.
- A changelog entry at the top titled `## Fix release (number given at the merge)`. The
  README's line about what comes from the triangle engine made true. `docs/ROADMAP.md`,
  `docs/DECISIONS.md` and `AGENTS.md` stay mine.
- Before you hand back, on a release build: `demos/v0.21.sh` three times, every other
  `demos/*.sh` once, the whole suite; the enclosure still at 43,626.569 mm³ and its exact
  build time beside the 2.46 s you measured. `CARGO_BUILD_JOBS=4`. About ninety minutes.
- Hand back **leading with "Can this be merged: Yes" or "No"**, in your last message and in
  `DIR/report-fixshell.md`. Another engineer is integrating the fix branches on one branch
  (`fixes1`); yours will be merged into it, so say exactly which files you changed.

The environment rules are the ones you were given. Commit on `fixshell` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/audit
