# kernel1, second round (fault 5): the engineer's hand-back, and the architect's review (N-085)

Branch `kernel1`, worktree `.worktrees/v016`, head `072e72d9`. The engineer is a Claude
subagent (Opus 5.5), the same as in round 1. Its logs are in the scratch folder under
`kernel1/` (`kernel-lib-before-5.txt`, `kernel-lib-after-5.txt`,
`facade-tests-after-5.txt`, `volumes-after-5.txt`, `suite-after-5.txt`, `demos-5.txt`,
`close-out-all.txt`, `close-out-p3.txt`, `close-out-gain.txt`). Handed back at 05:26 on
2026-12-05.

## The engineer's message, as it came

> Can this be merged: Yes. Kernel commit ea8f9d83 (fault 5) is under N-085 for your
> review. A narrower band of fault 5 is still not repaired; it is listed at the end.
>
> **Commits after 1a534f7c**
> - 44b83d7d: comment only. `ops::scale` no longer says "uniform or not".
> - ea8f9d83: the fault-5 repair, with its test.
> - 3062b470: merge of main.
> - 072e72d9: changelog.
>
> **Cause.** It is not `topology_intersector/p3.rs:872`. Tracing showed that line never
> runs for this case. The cylinder–cylinder intersector makes both crossing lines
> correctly. There are two causes:
> 1. `query/face/p3.rs`, `sector_classify_curve_on`. The second bore's circle crosses the
>    end face's hole edge at an angle of d/r (2e-5 rad). The step-offs never get
>    20 × 2e-5 = 4e-4 mm clear of the edge before the circle ends. The fallback is loop
>    containment, and it reads a point *outside the hole's loop* as outside the face. So
>    the arc is dropped. Repair: when a point is outside a loop, classify it against the
>    whole face.
> 2. `boolean/merge/p1.rs`, the `is_topological(.., 10.0)` call. It merged two analytic
>    faces whose surfaces were within 10 × half the face tolerance (5e-5 mm). Repair:
>    gain 2, which is the face tolerance itself.
>
> So there were two thresholds, about 4e-4 and 5e-5. Only parallel cylinders hit them;
> planes, near-tangent and concentric cylinders were already right.
>
> **Table** (block 30×200×30, r 5; volume matches its closed form to 1e-7 or better)
>
> | Kind | Before | After |
> |---|---|---|
> | Parallel cylinders | 1e-3 right; 3e-4 refused; 1e-4 and 3e-5 dropped the sliver silently | right at 1e-3, 3e-4, 1e-4, 3e-5 |
> | Planes, near-tangent, concentric | right from 1e-3 to 3e-5 | unchanged |
> | All kinds at 1e-5 and 1e-6 | made one face | unchanged |
>
> A step to the side (8e-5, 5e-5, 4e-5, 2.5e-5) is right for all four kinds after the
> repair.
>
> **(a) or (b): (a).**
> - Kernel lib: 2589 passed before and after.
> - Facade tests: all pass. The 900 s worker test was skipped, as in round 1.
> - Volumes table: 39 bodies, all as recorded, faces and edges included.
>
> **With the repair taken out**, both tables fail:
> - Whole repair out: the table fails at 1e-4 and 3e-5; the side table fails in 4 cells.
> - Either change alone out: at least one table fails.
>
> **Other tests and demos**
> - `--no-run` builds everything.
> - Engine, model and app: 2037 passed, 1 failed. The failure is
>   `every_tracked_part_round_trips`. It reads the deliberately damaged .solid files in
>   main's notes commit 537aea59, so it would fail on main too.
> - Demos: 34 of 34.
>
> **Changed expectations:** none.
>
> **Fault 3.** The kernel has `Hyperbola` and `Parabola` curve kinds: exact rational
> quadratics with transform, evaluation and a mirror that keeps the B-spline. But
> nothing constructs them. `Cone::intersect_with_plane` returns "general intersector
> needed" for a plane at or below the cone angle, so the edge is marched and fitted.
> Adding them means:
> - building them there, about 150 lines;
> - the cone's pcurve stays fitted (no exact rational form in u, v);
> - a STEP writer case (the exact base B-spline);
> - `WriteToDB`, which is unported.
>
> About 1–2 days.
>
> **What is left**
> - Every kind between 1e-5 and 2e-5 is made one face. 2e-5 is the kernel's
>   intersection tolerance, twice the zone tolerance.
> - A bore offset on a slant at 3e-5 loses a tenth of its sliver, where the seam vertex
>   lies 1.8e-5 from the new circle. This case is kept as an ignored test.
> - Radii 50 and 500 are refused between 2e-4 and 2e-3 with "bounds inconsistent", which
>   does not name the distance.
>
> All three are in the changelog.

## The architect's review of `ea8f9d83` and `44b83d7d` (N-085, read in person, 05:20 to 05:30)

**Accepted.** Two kernel source changes, both marked "Not upstream" where they stand.

1. **`vendor/csg_brep/src/query/face/p3.rs`, `sector_classify_curve_on` (+26).** When
   the angles at a vertex cannot say whether a curve leaves into the face, the function
   steps along the curve and asks whether the stepped point lies inside the loop that
   holds the first edge use. Inside a loop wound as the face's outer loop is in the
   face; inside one wound backwards (a hole) is out. But **outside** a loop was read as
   out of the face whatever the loop: right for the outer loop, wrong for a hole, where
   outside the hole is in the face if the other loops agree. The repair asks the whole
   face (`point_classify`, every loop, in u, v) in that one branch: in the face, in;
   classified nowhere, out; on an edge or a vertex, step further. For an outer loop the
   answer is the one it was. The path is the rare fallback after the angular test, so
   the cost is nothing. Read as right in general, not only for the bores.
2. **`vendor/csg_brep/src/boolean/merge/p1.rs`, `boolean_post_process` (gain 10 to
   2).** `edge::is_topological` makes two analytic faces one across an edge when one
   surface covers the other's face within gain × half the smaller face tolerance: with
   10, within 5e-5 mm, five times the tolerance the kernel claims; with 2, within the
   tolerance itself, which is the ruling ("at or below its tolerance two faces are one;
   above it the kernel builds what was asked"). The other two callers already use 1.
   **What I looked for:** planes use that figure divided by 10,000, so two coplanar
   faces are now made one within 1e-9 mm, not 5e-9. Coordinates of an ordinary part
   carry 1e-14; a part a million millimetres from the origin 2e-10. The margin is
   smaller there and still there. The evidence that nothing un-merged: the volumes
   table compares faces and edges as well as volumes, and all 39 bodies are as
   recorded; the engine's, model's and app's tests pass but the one that was the
   archive's (repaired on `main` since).
3. `44b83d7d`: the comment owed from round 1. Right.

**Compared by me from the engineer's logs** (and to be run again on the merged tree):
the kernel's own tests 2589 passed before and 2589 after, the same names; the facade's
tests pass, with `kernel_close_faces` 2 passed and 1 ignored; 39 of 39 volumes as
recorded; 2037 of the suite passed and the 1 failure is the archive's; 34 of 34 demos.
With the whole repair out the table fails at 1e-4 and 3e-5 and the side table in four
cells (8e-5, 5e-5, 4e-5, 2.5e-5), each the part with one bore, 7 faces.

**One correction owed in the next kernel commit:** the table passes a cell that is
refused ("built or refused"), so a cell that builds today and is refused tomorrow
would pass. It lists the cells it expects refused (none today) and fails on any other.

## What is left of fault 5, and the decision (N-111)

- Faces closer than 2e-5 mm are one face (the kernel's intersection tolerance, twice
  its 1e-5): the sliver goes without a word, 0.04 mm3 at most on a bore of radius 5
  through 200 mm.
- On a slant, at 3e-5, a tenth of the sliver goes (0.006 mm3).
- For radii of 50 and 500 some cuts 2e-4 to 2e-3 mm from a face are refused in words
  that do not say the distance. A refusal is not a wrong part.

Before this round the silent loss reached 5e-4 mm and 1 mm3. **No third round now:**
what is left is a designer placing two faces a fortieth of a micrometre apart, it is in
the changelog's known problems, and its tests are kept (one ignored). The next kernel
piece is the lever's fillet (from `fillet2`'s diagnosis), which a designer met on an
ordinary part. Fault 3 (a plane through a cone written as a hyperbola: one to two days)
is not started: its cost is in the seventh digit of a volume.

## After the merge

- `holes6`'s one constant (the distance below which two bores of a row cannot be told
  apart) and the allowance for close drills in `digits.rs` come down to the kernel's
  new figure, in a branch of their own after both have merged.
- `measure`'s rows for review W's findings 5, 6 and 7 assert `main`'s figure of today,
  so that this repair shows as a change: whoever merges second takes the new figures.
- The engine's steers round fault 1 (`crates/engine/src/exact/recipe.rs`) come out in a
  branch of their own.
