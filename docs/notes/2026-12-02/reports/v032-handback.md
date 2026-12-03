# v0.32 "Holes where a designer puts them" (N-083): hand-backs of branch `v032` (2026-12-02, about 18:10 and 18:40)

By a Claude engineer (Opus). This is the architect's record of the engineer's two reports,
which were delivered as messages. The brief is `rulings/v032-brief.md`; the review whose
four findings it also repairs is `review-f-afternoon-of-v0.31.md`.

**Can this be merged: Yes** (`7b8b7f7` after its merge round). Nothing under `vendor/`.

## The rulings (tests in `crates/model/tests/holes_from_planes.rs` and `holes_from_edges.rs`)

1. **A hole from a plane drills to the part**: with the plane over the part, touching it,
   inside the wall, and after the boss has grown through the plane; it follows when the bore
   grows. Reverse Direction, a slanted entry, half the drill in the air and Mirror work. A
   point whose axis misses the part is named.
2. **Depth is a list: Blind, Through All, Up to Next.** Up to Next calls the cut's
   `next_layer` through a new `drill_next_depth` (`extrusion_end.rs`); each point gets its
   own depth; a solid block is refused in words. After the merge round a Hole's Up to Next
   gets the cut's checks as well (no floor left inside material, no stock face outside the
   first wall changed): a ball 0.01 mm into a 10 mm drill's circle, behind a post the drill
   must clear, is refused.
3. **On a round entry** Simple and Tapped holes are exact; Counterbore and Countersink are
   refused in words that name the face.
4. **From two edges takes any straight edge parallel to the face**, follows a resize, and
   refuses edges that are not parallel to the face or are parallel to each other.
5. **The hole is drawn while its edges are picked.**
6. **A round face picked and Hole pressed** tells the way in the status.
7. **Volumes**, all exact, within 1e-7: a centred hole into a cylinder by the closed form,
   half a Steinmetz solid S(R, r) = (4R/3)[(R^2 + r^2) E - (R^2 - r^2) K], with K and E by
   the arithmetic-geometric mean; off-centre holes by Simpson's rule, checked against the
   closed form. Up to Next removes S(R, r) - S(RB, r).
8. **File version 32** (first 33, then the next free one after the sketch patterns' 31): a
   hole drilled from the other side, and a hole Up to Next.
   `files_of_version_30_and_31_open_to_the_same_parts`.

## Review F's findings in holes at sketch points

- **4**: whether a point is on the part, and where its axis meets it, is decided by the exact
  flat faces, the same at every angle; near an edge that only triangles know, within their
  chord tolerance, the point is refused in words. The reviewer's bore and cap probes pass
  (they were not run against the old code, so they were not seen to fail first).
- **5**: coincident points are compared in the sketch's plane, within 1e-6 mm; tested with
  the part 1e6 to 1e8 mm out along each axis.
- **8**: a point and a line selected together are deleted in one step; one Undo brings both
  back.
- **Suspected**: the scan of points stops for a newer build, shown by a count.
- **UI thread**: Sketch points takes the face from the hole's placement, not from a search
  of the display triangles.

## Cut, and known problems (in the changelog)

Hole does not make the plane itself. There is no spot face. An outer corner edge that is not
unique gets vague words of refusal.

## Changed

`Solid::Holes` takes `seed: Option` and `ends`; a new `HoleToNext` variant. Demo scripts:
`v0.4.sh` reads "Through All" where it read "through"; the new `v0.32.sh`. Checks after the
last commit, on a release build: the whole suite, 1,684 passed, 0 failed, 6 ignored;
`v0.32.sh` five times in a row; every other demo script once; "32 bodies compared, all as
recorded".
