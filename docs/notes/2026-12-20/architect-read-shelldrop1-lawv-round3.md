# The architect's read of `shelldrop1`'s law V round 3 (three commits under `vendor/`), 2026-12-20

Decision N-085: a change under `vendor/` is read by the architect in person.
Read: `c57bba3b`, `8f323b90`, `e7cdb4c5` on `shelldrop1` (`8ae1e6ec..e7cdb4c5`),
one file, `vendor/csg_brep_model/src/ops/shell_check.rs`, +647 −14. Read while
the engineer was still in its runs; its report is not in yet, so nothing here
is about what it ran.

## 1. `c57bba3b`: a plane against a plane over the whole face — sound

- `plane_face_within`: for `p` on the result's plane, `(p − p_mid)·n_mid = 0`,
  so `d(p) = d_mid + (p − p_mid)·normal` and
  `|(p − p_mid)·normal| ≤ |p − p_mid|·|normal × n_mid| ≤ reach·tilt`. I checked
  the identity (the part of `normal` across `n_mid` has length
  `|normal × n_mid|` for unit vectors). The side test and the tilt test are the
  old ones (`dot < 0 == inner`; `cross ≤ ANGLE`), unchanged in meaning.
- `face_reach`: the farthest corner of the kernel's loose face box from the
  midpoint. I read `query/face/p1.rs::calculate_bounding_box_in`: for a surface
  linear in a direction (a plane is) the box is the union of the vertices'
  points and the edges' curve boxes, each widened by its tolerance. A planar
  face lies in the convex hull of its outer loop, a box is convex, the distance
  from a point is largest at a corner: the hypothesis holds.
- `Carrier.flat`: only a plane by kind takes the fast path; a spline read as
  planar goes to the bounded route. This is a hole the engineer found itself
  (a floor 1.0045e-6 off at its edges passed on `main`). **To look for in the
  report:** a Loft's flat sides are splines read as planar, so this is the
  change most likely to cost a real Shell its route. The four tables decide.
- The rounding term `128·u·(|p_mid| + |origin| + |wall| + reach)` is 1.4e-14 per
  millimetre of that sum: 1.4e-7 of the 1e-6 budget at a sum of 1e7 mm, all of
  it at 7e7 mm. **Question for the report:** at what size does this term alone
  refuse a plane, and does `main` build an exact Shell there? (The app's test
  of thin walls uses 5,000,000 mm blocks.)

## 2. `8f323b90`: the two axes in the cone's angle bound — the bound holds, the comment's proof has a gap

The code adds `axis_turn = 2·ang_axis·(1 + ang_axis)` and
`bearing_turn = delta / (x_min − delta)`, with
`delta = 2·shift_axis + 2·ang_axis·(z_max + r_max + shift_axis)`, refused unless
`delta < x_min / 2`.

Checked and true:

- `|R(b,θ)v − R(a,θ)v| ≤ 2 sin α` for unit `v` (by quaternions: the relative
  turn `φ` has `cos(φ/2) = 1 − sin²(θ/2)(1 − cos α) ≥ cos α`), so the turn is at
  most `2α`, and `asin x ≤ x(1 + x)` on `[0, 1/2]`.
- `|g − r_origin| ≤ z_max + r_max + shift_axis` over the span's hull.
- The face's point is within `delta` of the point turned about the cone's
  axis; a point at least `x_min` from the axis moved by `delta` changes its
  bearing by at most `asin(delta/x_min) ≤ delta/(x_min − delta)`; the cone's
  normal turns by that over `hyp`.

**The gap.** Step (a) of the comment says the face's normal is "the
generator's normal turned about `r_axis`, not `axis`", as if both surfaces had
the same normal at turn 0. They do not: the face's normal there is
`g' × (r_axis × (g − r_origin))` and the other's is `g' × (axis × (g − origin))`.
The two turn directions differ by up to
`δ₁ = shift_axis + |r_axis − axis|·|g − r_origin| ≈ delta/2`, so the base normals
differ by up to about `δ₁ / x_min`. Example: a cylinder of radius `r` about z,
generator `(r, 0, v)`, the face's axis shifted by `s` in y: at turn 0 the face's
point is the generator's own, the cone's normal there is `(1,0,0)`, and the
face's normal is `(r, −s)/|·|`: off by `s/r`, with (a) and (b) both zero at that
turn. This is the reviewer's own case seen at turn 0.

**Why the bound still holds** (my derivation, with `β = δ₁/(x_min − delta)`, so
that `bearing_turn = 2β`, `s = |slope|/hyp`):

- by the triangle through the surface turned about the cone's axis:
  angle ≤ old + `2α` + β (the base normals) + `2β/hyp` (the cone's normal at
  the moved point) = old + axis_turn + `β(1 + 2/hyp)`, which is ≤ `2β` when
  `hyp ≥ 2`, that is `|slope| ≥ √3`;
- by components: the cone's normal, its line `ℓ` and its turn direction `d_c`
  are orthonormal at the face's point, so the sine of the angle is
  `√((n·ℓ)² + (n·d_c)²)`, with `|n·d_c| ≤ |d̂_c − d̂_f| ≤ β` and
  `|n·ℓ| ≤ old + 2 sin α + 2βs`; hence angle ≤ old + axis_turn + `β√(4s² + 1)`,
  which is ≤ `2β` when `s ≤ √3/2`, that is `|slope| ≤ √3`.

One of the two always applies, so `old + axis_turn + bearing_turn` is a bound
at every slope, exactly at the crossover and with room elsewhere (in both pure
cases, a shift alone and a tilt alone, the true angle is about β, half of what
is allowed for). It holds, but not for the reason written, and only by a case
split nobody would guess from the code.

**Asked of the engineer (go-on):** either add the missing term
(`base_turn = (delta/2)/(x_min − delta)`, so the three terms are the three steps
of one triangle, each with its line of proof), or keep the code and replace
step (a) by a proof that is true. Adding the term can only refuse more, and on
a real Shell `delta` is rounding (1e-15), so no route should move; the tables
say.

## 3. `e7cdb4c5`: the generator runs one way on every span — sound

- `t_gen = (slope·tx + tz)/hyp` is the hodograph's part along the cone's line in
  the span's meridian; its Bernstein coefficients bound it on the span; for a
  rational span `W H' − W' H` is `W²` times the derivative and the weights are
  held above 1e-12.
- Within one span the old `t_min > 0` already kept every coefficient within a
  right angle of the middle tangent; what was missing is the comparison across
  spans, and `sense` makes it. Each span takes its own meridian, but adjoining
  spans share a point and each holds `y_max/x_min` inside the angle budget, so
  the lines they measure along agree to that budget and the sign means the
  same.
- With the tangent one way along the line on every span and the turn's
  derivative never zero (the radius about the face's own axis stays above
  `x_min − delta > x_min/2`), the normal cannot change side between the
  midpoint and any other point: the side test at the midpoint holds over the
  face.

## The tests (read, not run by me)

- `law_v_plane_against_plane_holds_over_the_whole_face`: seven cases, each
  asserting first that the case is what its name says (the measured gap
  against 2 + DIST), then `verify`'s answer; the far case is at (1e5, 1e5, 1e5)
  (N-602).
- `law_v_spline_read_as_planar_is_held_over_its_patches`: asserts the floor
  reads as a plane that is not one by kind, then refused at 1.0045e-6 and
  passed at 0.990e-6.
- `law_v_cone_axis_shift_is_in_the_angle_bound`: six cases, each asserting the
  measured angle against ANGLE first; shifts in X and in Y, at radius 12 and at
  a least radius of 1.67.
- `law_v_cone_generator_runs_one_way_on_every_span`: four generators on the
  candidate and on the parent, each asserting first whether the surface is a
  right one by its normals.

## Owed before this merges

The engineer's report (the four tables before and after, the take-outs, the
facade's and the kernel's whole runs); its answer to the two questions above;
the go-on on step (a); then a reviewer who wrote none of it; the kernel and
facade stages on the Mac mini with the batch, and the table of volumes on
`main` and on the branch.
