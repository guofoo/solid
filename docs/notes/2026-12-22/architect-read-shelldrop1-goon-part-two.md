# The architect's read of `shelldrop1`'s go-on, part two: the facade's five commits (2026-12-22, decision N-085)

Read by the architect in person, 04:42 to 04:52, after the hand-back of 04:40
(`shelldrop1-goon-part-two-report-opus.md`). Commits `cac5c44a`, `7cd8c452`, `2b5a1f4e`,
`ac3cee23`, `e4cb8c64`; head `1d022eca`.

## What was read

- `git diff e50ebddd 1d022eca -- vendor/`: one file, `vendor/csg_brep_model/src/ops/shell_check.rs`,
  232 lines added and 33 removed; 30 hunks in the product code, the rest in its tests (from line
  2261). The kernel's crate (`vendor/csg_brep`) is not touched.
- Against the kernel: `Plane::evaluate` and `evaluate_point` (`vendor/csg_brep/src/surface/plane/p1.rs`,
  lines 571 to 640), `Carrier::read` and `face_point_normal` in the same facade file.
- The table of volumes: the branch changes no line of `tools/gate/volumes.txt` since its base
  (`8ae1e6ec`). `main`'s one line moved since is a Sweep's, from another branch. The engineer's run
  on the head: 39 bodies as recorded. Nothing was run by me; the eight stages run on the node
  (`ready17`, L2136).
- What lands on `main` with this head is round 3 (four commits, read on 2026-12-20 and
  2026-12-22: `architect-read-shelldrop1-lawv-round3.md` and `…-fourth-commit.md`) and these five:
  `main`'s `shell_check.rs` is still the base's.

## Which way each change moves an answer

| Commit | What | It can only |
|---|---|---|
| `cac5c44a` | the plane against a plane's rounding, counted | accept more than round 3 did |
| `7cd8c452` | a revolved cone's reference stands on the revolution's stored axis | accept more far out |
| `2b5a1f4e` | the words of a face on its offset at its middle and not proven | change a refusal's words |
| `ac3cee23` | the cone bound refuses an angle budget above `ANGLE`, and a NaN | refuse more |
| `e4cb8c64` | tests | nothing |

So the two that need a proof are the first two.

## `cac5c44a`: the count

The term was `128u (|p_mid| + |origin| + |wall| + reach)`. It is now
`2 (eval_o + eval_p + 16u |diff| + u |wall| + 25u reach)`.

- **The evaluation.** The kernel computes `origin + s·x_axis·c_u + t·y_axis·c_v` (one order of
  the factors in `evaluate`, another in `evaluate_point`: two roundings on each product either
  way, one on each of the two sums). Per component I get `2u |o_i| + 4u |a x_i| + 3u |b y_i|`,
  under the engineer's `2u |o_i| + 4u (|a x_i| + |b y_i|)`. Over the three components that is
  `2u |o| + 4u (|a| + |b|)`, at most `2u |o| + 4√2 u |at − o|`; the code charges 6. Before
  rounding the point lies on the stored plane whatever the axes are, so this bounds the distance
  off the plane. The large coordinate is in `|o|` only: the engineer is right that my 32 units
  on the place charged the products as if they were of the place's size.
- **Where the point and the normal come from.** `Carrier::read` and `face_point_normal` both take
  them from `evaluate_1st_derivatives` at a point of the face, the normal as `du × dv` scaled to
  one. Eleven units on the unit normal: the direction under five, the length three, the scaling
  three. It holds.
- **The six steps to `d_mid`.** Summed again by me: `eval_o + eval_p` for the two points off their
  planes, `(11 + 1 + 3 + 1) u |diff|` for the normal, the difference, the dot and the sum with the
  wall, `u |wall|`, and for the tilt `25u` on an angle that multiplies `reach + eval_p`. The
  doubling covers the second order and `eval_p × tilt`.
- **The reference planes the numbers themselves define** (a spline or a revolution proven flat
  within its own `dist_bound`) carry `eval` 0. Right: there is no stored plane for them to be off.

As far as a count to first order goes, it is sound. I did not bound the second order term by
term, and I did not read `face_reach` again (round 3's read).

**Not charged, and reported by the engineer:** in `matches_parent_bounded`'s plane arm a candidate
that is not a plane by kind goes to `nurb_bound_against_cylinder` against the parent's `origin`
and `normal`, and the parent's `eval` is not taken off its budget. About `2u X`: 2e-8 mm at
1e8 mm, 2% of `DIST` at 100 km. It is the fault of `lawvarms1` (a reference's own rounding not
charged) and joins it, unless the reviewer measures more.

## `7cd8c452`: the cone's reference

Not named in the go-on. It belongs to it: item 3 asked for every term that charges the place, and
round 3's angle bound refused a chamfered post sketched 100 m out that `main` builds exact.

- The reference cone takes the revolution's stored axis (flipped to agree with the recognised
  one, so `c.sign` stays right), the recognised origin projected onto that axis, the recognised
  radius and slope.
- The proof stays one proof: `rev_bound_against_cone` measures every control point of the
  parent's generator against the cone it is given, and the hunk at line 1489 stores the same cone
  as the `RefSurface::Cone` the shell face is measured against. Whatever cone is chosen, a parent
  that is not on it is charged its distance or refused. The choice decides only what passes.
- The engineer's tables: 183 and 705 rows identical, 313 with eight changes of words only.

What I want measured by another hand: a recognised cone far from its revolution's axis (the
radius and slope are kept while the origin moves): refused, never passed.

## `2b5a1f4e`: the words

`unproved` is set only where `unverified` is set (line 1983), and `unverified` ends in a refusal
at line 2046 as before. The new return stands before the opening's sentence and before that line:
it replaces one refusal's words by another's. No pass becomes a refusal and no refusal a pass.

## `ac3cee23`, `e4cb8c64`

`!(budget_d > 0.0 && budget_a > 0.0 && budget_a <= ANGLE)`: refuses only more, a NaN included.
The three tests read; each has its take-out in the engineer's table (T7, T8, T9).

## Not done by me

- No run. The engineer's: the facade 67 passed, none failed, 10 ignored; the engine 494 and none;
  39 volumes. The node's eight stages are queued.
- The second order of the count, term by term.
- Whether a wrong floor far out passes with the smaller term: asked of the reviewer by
  measurement (floors 1.001e-6 to 1.3e-6 over the wall at 1e5 to 1e9 mm), with the evaluation's
  true error against its bound in higher precision.
