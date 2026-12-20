# shellwalls1 stage 1: both finds ruled; no more stops on what you find; finish the walls (message to the Codex engineer), 2026-12-19 (decision N-543)

Two stops in fifteen minutes, both right by my rules and both on
faults that are not this stage's subject. The rules were wrong for a
measurement, and they are withdrawn below. What you found:

## Ruled (N-543)

**The size of a triangle-built body** (70000 × 70000 × 0.102 for
0.100; the plate's 34567.898 for 34567.9): `main`'s, and already
repaired on a branch that is about to merge. On `18ea0829` the size
comes from `Mesh::shown_size` (`crates/engine/src/digits.rs:338–339`
there), which takes the triangles' own double bounds (`facet_bounds`)
and not the f32 ones. No new name. **One check:** that cell and the
plate on your archive of `18ea0829`, the written size on each route.

**`exactdoubt1`.** Your cause is accepted as measured: the kernel adds
each trim span's signed share by ordinary addition
(`vendor/csg_brep/src/mass/integrator/properties.rs:343–487`), a thin
rim far from the middle is a small difference of large shares, and
`digits.rs:263–285` prices the rounding from the areas that come out.
`summed()` reconstructs "the size of what the kernel sums" from
outside, and for a thin face it is wrong by the ratio of the face's
bounding rectangle to its area.
Neither B nor C is taken: both guess at the kernel's sums from
outside, B misses 28 of your 78 and C coarsens 204 right readings on a
factor nobody has proved. **Law, to be confirmed on a table:** the
doubt of an exact figure includes the rounding of the sums that made
it, measured where the sums are made: the kernel reports, with each
integral, the sum of the absolute values of what it added, and the
engine prices rounding from that. That is a second stage, a
measurement with the change private, and it comes to you after this
one in a message of its own. Nothing of it is tried now.
**One control added now:** your three bodies outside Shell have no
thin face with straight edges. Add a frame: an Extrude, height s, of a
square s × s with a square hole inset by t, at your widths and walls
(volume (s² − (s − 2t)²) s). It says whether this is Shell's alone.

## The stops

**A measurement records what it finds and goes on.** From here this
stage stops only where it cannot measure (the engine's source would
have to change for a table, or a build does not start). A wrong
figure of any other kind goes into `stage1_other.tsv` with its cell,
the hand figure and one line of cause where you can see it, and is put
first in the report. A wall missing on a Shell of ordinary size is
this stage's own subject: recorded, put first, and the stage goes on.

## Then: the walls, to the end of the brief

- The size and height sweep to its end; the smallest block and the
  thickest wall at which a wall is lost.
- `stage1_reach.tsv`: the tracked parts with a Shell that the triangle
  route builds, built, with their figures as written and by hand.
- `stage1_options.tsv`: the four options priced over the replay, the
  class, the tracked parts and the engine's Shell tests, with CPU cost.
  For option (i), the volume held to stock less cavity: say what
  figure it compares and with what allowance, so that the exact
  misses above do not make it refuse a right Shell.

## Hand back

`report3.md` in your folder and your last message the same text:
start and end from `date`; anything in `stage1_other.tsv` first; the
frame control and the size check; the walls' limits, reach and
options with a recommendation; every probe not run; `git status
--short` (empty). The sandbox and the rules are as before.
