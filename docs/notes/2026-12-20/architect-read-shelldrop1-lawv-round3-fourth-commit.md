# The architect's read of `shelldrop1`'s fourth law V commit (`63d0ac61`), 2026-12-20

Decision N-085: a change under `vendor/` is read by the architect. This is the read of
`63d0ac61` ("shell_check: law V, the cone's angle bound as one triangle with a true proof",
15:29) against `e7cdb4c5`: `vendor/csg_brep_model/src/ops/shell_check.rs` alone, 52 lines
added and 24 removed, all inside `rev_bound_against_cone`. Read after 15:56 and before
15:59 (`date` at its end), the diff whole and the function's lines 983 to 1300 at the
commit beside it. Nothing was run by me.

It follows `architect-read-shelldrop1-lawv-round3.md`, which found the bound of `8f323b90`
true at every slope and its written step (a) false. The engineer took that note up before
any message of mine.

## What changed

1. A new term in the angle bound: `base_turn = delta / (x_min * (1.0 - budget_a) - delta)`,
   added to `a_bound` beside `axis_turn` and `bearing_turn`.
2. A new refusal: `budget_a >= 0.5` returns `None` at the top of the function.
3. The comment is rewritten as one triangle with three legs.

Both changes of code can only refuse more: the first adds a positive number to a bound
that is compared against the budget, the second is a refusal.

## The proof, step by step, against the code

The claim: with `F` the face's point, `C` the same point of the generator turned about the
cone's own axis, `n` the surface normal lines and `N(P)` the cone's normal line at `P`,

    angle(n_F, N(F)) <= angle(n_C, N(C)) + angle(n_F, n_C) + angle(N(C), N(F)).

That is the triangle inequality for angles between lines. Each leg:

- **(ii) `axis_turn`.** `R_f = R(r_axis, theta)` and `R_c = R(a, theta)` with the axes
  `alpha <= pi/2` apart. `R_f R_c^-1` is a turn by `phi` with
  `cos(phi/2) = cos^2(theta/2) + sin^2(theta/2) cos(alpha) >= cos(alpha)` (the scalar part of
  the quaternions' product), so `phi <= 2 alpha` at every `theta`, with equality at a half
  turn. One vector turned by the two is at most `2 alpha` apart. True.
  `2 asin(x) <= 2 x (1 + x)` on `[0, 1/2]`: true (`asin(1/2) = 0.5236 <= 0.75`, and
  `x + x^3/6 + ... <= x + x^2` below it). `ang_axis <= budget_a` is line 1007's refusal.
- **(ii) `base_turn`.** `d_f - d_c = (r_axis - a) x (g - r_origin) - a x (r_origin - origin)`:
  checked by expanding. `|r_axis - a| = 2 sin(alpha/2) <= 2 sin(alpha)` for
  `alpha <= pi/2`; `|a x (r_origin - origin)| = shift_axis` (line 1006);
  `|g - r_origin| <= z_max + r_max + shift_axis` by lines 1160 and 1161 (`r_max` across
  `axis` from `origin`, `z_max` along `axis` from `r_origin`, both over the control points,
  so over the hull). So `|d_f - d_c| <= delta`, with room.
  `|T x d_c|`: `d_c` is across the meridian plane through `g`, of length `g`'s radius, at
  least `x_min` (`x >= x_min` on the hull, line 1158, and `x_min > DIST`, line 1168). `T`'s
  part along `d_c` is `(x T_y - y T_x) / r`, at most `t_y_max + |T| y_max / x_min`, so the
  share is at most `t_y_max / t_min + y_max / x_min`, which is part of `a_bound` and so at
  most `budget_a` on any acceptance. `|T x d_c| >= |T| x_min sqrt(1 - budget_a^2) >=
  |T| x_min (1 - budget_a)`. Two vectors within `e` of the first's length are within
  `asin(e) <= e / (1 - e)`. With `delta < x_min / 2` and `budget_a < 1/2` the denominator
  is above `x_min (1/2 - budget_a) > 0`. True.
- **(iii) `bearing_turn`.** `F - C = (I - R_c)(r_origin - origin) + (R_f - R_c)(g -
  r_origin)`: checked by expanding; at most `2 shift_axis + 2 sin(alpha) |g - r_origin| <=
  delta`. `C` keeps `g`'s radius, at least `x_min`. A cone's normal depends on the bearing
  about its axis alone, so it turns by no more than the bearing does. True.
- **(i)** is the old term, unchanged by this commit.

The step my earlier note found false is gone, and the missing term is in the bound.

## One remark, on what was there before

Leg (i) bounds the sine of the angle, not the angle: with `t_y_max = y_max = 0` it gives
`t_mer_max / t_min` where the angle is `asin` of it. The difference is `s^3 / 6`, under
`a_round` (at least `2.8e-14`) for `s` up to about `5e-5`. Every caller's budget is at
most `ANGLE = 1e-10` (lines 1395, 1464 and 1703 to 1713 at the commit), where the
difference is `1.7e-31`. So it holds for every caller and not for every budget the new
guard lets in (`budget_a < 1/2`). A guard at `1e-6`, or a sentence in the comment, makes
it hold by construction. It does not hold this commit.

## What the read cannot say

- Whether a real Shell far from the origin loses its exact route. `base_turn` and
  `bearing_turn` are each about `delta / x_min`, and `delta` has the two axes' rounding in
  it: the refusal now comes at about half the shift it came at in `8f323b90`. That is a
  question for the engineer's tables at places away from the origin (N-602) and for the
  reviewer.
- Anything about the tests: none was run by me, and the commit adds none.
