# `shelldrop1`, law V: the architect's read of `f81a1a47` and what it asks (a go-on to the same engineer), 2026-12-20 (decisions N-085, N-587, N-608)

Your law V round is in and taken: the report, the tables, the take-out
and all seven runs on `e55c29da` (I counted the logs: kernel 2,590,
facade 56 and 10 ignored, engine 493, guards 44, 39 volumes, 8 demos,
the model 919 and 4 ignored). I have now read `f81a1a47` myself, line
by line, as every change under `vendor/` is.

## What holds on the read

The plane and cylinder bound (`check_cylinder_bezier_patch`,
`nurb_bound_against_cylinder_with_depth`) is right as written. I
worked it through: `g = Q / W^2` with
`Q = W (R_perp . n0) + (kappa_w / 2) |R_perp|^2`, the distance
`2 g / (1 + sqrt(1 + 2 kappa_w g))` for both signs of the curvature,
`|V| = W sqrt(1 + 2 kappa_w g)`, the tangents `W R_s - W_s R`, the
identity `(T_s x T_t) x V = T_t (T_s . V) - T_s (T_t . V)` behind the
angle's numerator, the lower bounds on `|T_s x T_t|` and on the
orientation, the weights carried at the patch's own degree so that the
degrees of every sum agree, the refusal outside the spline's knot
range (line 762), the refusal at the depth cap after the hull and not
before, the budget shared with the parent's own bound, and a parent
that is a spline held to the same proof. The arithmetic file is exact
where it says so (`binom` in integers, the product, the derivative,
the split).

Four things remain. None is a wrong body that I can name; each is a
place where the law's sentence, *an acceptance holds over the whole
face or it is not made*, is not yet true of the code or not yet held
by a test.

## A. The cone route accepts a range it has not bounded (`rev_bound_against_cone`, line 909)

Where the face's range along the generator, `[g0, g1]`, is not inside
the generator's knot range, `clip_to_dom` is false and the function
checks the whole curve, `(0, 1)` of every segment, and goes on. If the
face reaches past the curve's own range, that part of it has no bound.
The plane and cylinder route refuses this case at line 762. Make this
route refuse it too (v2): `g1 <= g0`, or a range outside the knots
beyond the same tolerance, returns `None`. A `Line` generator with no
spline keeps its two evaluated ends, which is exact.

If that turns any real Shell from exact to refused (the 60, the 312,
the 109 tracked, the 704), do not stop and do not widen it back: list
each with the face's range and the curve's knot range. That is then a
finding about how the kernel parametrises a revolved face, and I
decide.

## B. The cone route's term for two axes that are not one is short (line 1037)

`axis_err = shift_axis + z_max * ang_axis`. When the revolution's axis
and the cone's differ, a generator point turned about the first moves,
against the second, by up to twice the distance between the axes at
its height in radius, and by up to `2 rho sin(alpha)` along the axis,
which the slope turns into distance. The bound that encloses it is

`axis_err = 2 * (shift_axis + (z_max + |slope| * r_max) * ang_axis)`

with `r_max` the largest distance of a control point from the axis.
On every real face the two axes are one object and the term is zero
either way; the sentence beside the code should still be true. Say in
that sentence what the term is.

## C. The proof is of the spline; show that the face is the spline (a measurement first, then a test)

Every bound is made on `face_nurb(...)`, cut to the face's
`uv_domain`. For a face whose surface is itself a B-spline that is the
face. For the other kinds the proof reads a spline the kernel keeps
*for* the surface (`s.base().gw_nurb()` for an extrusion, a
revolution and a plane, `s.rev().base().gw_nurb()` for a cone), and
the claim reaches the face only if two things hold, which nothing in
the code or the tests shows:

1. **The same map.** `surface.evaluate_point(uv)` and the spline at
   the same `uv` are the same point. A circle kept as rational
   quadratic spans is not parametrised by its angle; if the kernel
   evaluates a cone or a revolution by angle and the spline by knot
   value, the box `[u0, u1]` cut out of the spline is not the part of
   the surface the face covers.
2. **The box covers the face.** Every trim of the face lies inside
   `uv_domain`.

Measure both on every face the bounded routes accept in your real
suites (`matrix60`, `extra312`, the tracked Shells, the 50-Shell
bench), by kind:

- at a 7 x 7 grid of the box at thirds and sevenths (not halves or
  quarters), the largest `|surface(uv) - spline(uv)|`;
- at 9 stations along every edge of the face, the edge point's `uv` on
  the surface (the kernel's own projection) against the box, the
  largest excess.

Table: suite, kind of candidate, kind of parent, faces, largest
difference, largest excess. Then:

- where both are zero to rounding (say `1e-9` mm and `1e-9` of the
  box), hold it with a test over the same real bodies, built from the
  list of kinds, that fails if either is not;
- where a kind's map differs, that kind is bounded over the spline's
  **whole** knot box (a superset of any face on it) or refused, and
  the table says which you chose and what it costs in cells kept;
- where a trim leaves the box, the box used for the proof is the box
  of the trims.

No stop on what this finds (N-543). Report it, repair as above, count
what is lost.

## D. The class table has one kind of reference in it; the class has three

`law_v_generated_class_table_refuses_every_hidden_bump`, the
reviewer's four and the two caps all put a B-spline floor against a
**plane**. Of the 331 faces the fallback accepts in your suites, 330
go through the **cylinder** reference (a shallow arc's extrusion as
parent) and one through the **cone** (`history-plate.solid`). With the
cylinder branch of `check_cylinder_bezier_patch` or all of
`rev_bound_against_cone` replaced by "accept", no test of yours goes
red. A repair is done when its test fails with the repair taken out.

Add to the generated table, from lists, real bodies through `verify`:

- **cylinder:** a shallow-arc Shell of your `matrix60` (one chord and
  bow of the middle of the range, and the shallowest), the inner wall
  replaced by a spline that is the offset arc with a bump between the
  old stations; and the same bump on the parent's arc with the
  candidate true. Heights `2e-6, 1e-5, 1e-3, 0.08` mm, degrees as
  they come and one elevated. Every one refused; the unbumped
  replacement accepted (the control).
- **cone:** the surviving inside bevel of the `shelldrop1` class (the
  cone that K keeps), its generator replaced by a spline with a bump
  between its ends, the same four heights, candidate side and parent
  side. Every one refused; the unbumped accepted.
- For each bumped cell the bump's peak is on the face
  (`PointClassType::Face`) and its measured height is in the message,
  as in your plane cells.

Then the take-outs, three, each restored at once and each with the
panic line in the report: the cylinder branch made to accept; the cone
function made to accept; A's refusal taken out (a cell for A: a
revolved face whose range is past its generator's knots, if the kernel
will build one; if it will not, say so and say what you tried).

## What stays

Nothing outside `vendor/csg_brep_model/src/ops/shell_check.rs` and
`bernstein.rs` changes, unless C's test needs a file of its own under
the facade's `tests/`. One commit for the facade change with its
tests, as before. The changelog only if a sentence of your entry is no
longer true.

## Runs, once, on the final head (four threads, one at a time, in the foreground)

1. The facade's whole crate.
2. The kernel's crate (through your `brep_run` manifest, as before).
3. The engine's whole crate.
4. `tools/gate/volumes.sh`.
5. Your four tables again: `matrix60` (63 exact), `extra312` (288),
   the tracked Shells (109 rows identical), the 704 cells (byte for
   byte), and the 50-Shell CPU with the most patches a face was cut
   into.

**Not yours this time:** the model's whole crate and the demos. They
ran green on `e55c29da`; this go-on can only turn an acceptance into a
refusal, your tables show whether it turned any, and the whole run of
the trial on the other machine is made on your final head before
anything merges. If a table shows a real Shell changing route, say so
at the top of the report: then the model's crate is owed and I ask for
it.

## Hand back

`report4.md` in your folder and your last message the same text: start
and end from `date`; A and B as diffs with their sentences; C's table
and what you chose; D's cells with counts; the three take-outs; the
runs with exit, passed, failed, ignored, seconds; the tables; every
check not run; `git log --oneline cbfc0379..HEAD`;
`git status --short`.
