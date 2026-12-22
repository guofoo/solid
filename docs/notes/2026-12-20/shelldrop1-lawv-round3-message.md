# shelldrop1, law V round 3: three holes in the whole-face check, 2026-12-20 (decision N-629)

Review CQ's second read of `8ae1e6ec` is in and is **not clean**, on
law V alone: *an acceptance holds over the whole face or it is not
made* (N-587). Its report:
`docs/notes/2026-12-20/review-cq-shelldrop1-report2.md`; its probes,
tables and logs: `docs/notes/2026-12-20/review-cq-shelldrop1-evidence2/`
(147 files). Read the report whole first.

**What held, and it is nearly all of it.** Its four old cases are
refused. The 66 certificates reproduce. No build that was exact lost
its route. Of the 109 tracked Shells 108 are the same to the byte, and
the one that changed (`history-plate`, item 13) is now the hand
figure. The bevel's repair, the branch's own subject, turns 19 wrong
exact results right and 7 into a measured refusal, and none right
into wrong. Six take-outs red.

**What did not:** three kinds of surface made by hand pass `verify` on
the trial and are refused on `main`. No command of the app is known
to make one, as none was known to make the first (N-587); the law is
the same. I read each place in
`vendor/csg_brep_model/src/ops/shell_check.rs` myself (N-085) and each
finding is true. Two of them are in what my own read of your last
commit called sound (N-622): the fault in that read is mine and is
recorded.

## The three

1. **A plane against a plane is tested at one point.** In
   `matches_parent_bounded`, the `RefSurface::Plane` arm with a planar
   candidate (about lines 1459 to 1468) takes the distance and the
   angle from `mid_sample` alone:
   `d <= budget_d && a <= budget_a`. A tilt inside the angle allowance,
   times the distance from the midpoint to the far edge of the face,
   is not inside the distance allowance on a large face. The
   reviewer's case: a 40000 × 40000 × 10 mm box, wall 2, a floor
   tilted by 0.70e-6 over 19998 mm, the gap 2.000001258 mm at
   (0, 18000) where 2.000001 is the most (`review_cq2_wedge.rs`,
   `wedge.tsv`, `plane.tsv`). `main` has the same test where the
   parent is a plane it can read; your branch adds parents it could
   not read before, and so new faces that pass.
2. **A shifted axis is in the distance and not in the angle.** In
   `rev_bound_against_cone`, `axis_err` carries `shift_axis` into
   `d_bound`, and `a_bound` is
   `t_mer_max / t_min + t_y_max / t_min + y_max / x_min + ang_axis + a_round`:
   the shift is not in it. A shift `s` between the two axes turns the
   radial normal by up to `s / r` at a quarter turn. The reviewer's
   case: a chamfered cylinder of radius 12, the cutter shifted
   2.5e-7 mm in X, 1.797e-8 rad measured where the bound certifies
   3.9e-13 and 1e-10 is allowed; it passes at a shift of 1e-8 mm as
   well (`review_cq2_closed.rs`, `E.tsv`, `E_normals.tsv`).
3. **The normal's side is checked once.** The comment above
   `face_point_normal` in the same function says that once the angle
   is inside the allowance everywhere the midpoint's sign holds
   across the face. The per-span bound is on the tangent's line, not
   on its sense. A generator of degree 4 with breaks at 0.317 and
   0.347 whose spans travel through fractions 0, 0.42, 0.30, 1 of
   the bevel doubles back, and on the reversed span the normal is
   turned by π; candidate and parent both pass
   (`review_cq2_repeat.rs`, `B.tsv`, `E_normals.tsv`).

## What is asked

Each hole closed **by a bound that holds over the whole face, or by a
refusal**. Which is yours to choose and to say, hole by hole. What I
would expect, and you may do better:

1. the plane: the distance at the midpoint plus the tilt times the
   face's reach from the midpoint (the farthest point of its trim),
   against the distance budget; the same reach in the rounding term;
2. the cone: the shift over the least radius of the span
   (`shift_axis / x_min`, or a tighter term with the generator's
   slope if you prove it) added to `a_bound`;
3. the side: the tangent's sense along the cone's generator the same
   on every span as at the midpoint, or the normal's side proved on
   each span.

Each can only turn an acceptance into a refusal. So the measure is
the same as last time:

- **No real Shell loses its route or a digit:** the tables of 63 of
  72 and 288 of 312 exact builds, the 109 tracked Shells, the 704
  cells, before and after. If one does, it is a finding: say which,
  with the term that refused it, before you loosen anything.
- **The reviewer's three reproducers become tests of the facade**,
  beside the ones you have, each refused, each with its control that
  still passes (the untilted plane, the unshifted cutter, the
  generator that does not double back), and each red with its repair
  taken out. Add the step to the side for each: the plane's tilt in
  the other direction and on a face away from the origin (N-602);
  the shift along Y and at the least radius of a cone; a generator
  that doubles back inside one span and one that stops and goes on.
- While you are in the plane arm: `main` passes the reviewer's
  strictly planar control at 2.00000125 mm as well. The repair
  covers it; say so, with the row.

Not yours this round: the changelog's "whenever" and "every" (I word
the entry at the merge); the triangle Shell written "about 31000"
for 31518.447 (queued).

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in front of
every cargo command, one at a time, **in the foreground**: no
background task, and the turn does not end on "waiting for".

1. The facade's whole crate
   (`cargo test --release --offline -p makepad-csg-brep-model --no-fail-fast`).
   The reviewer's run of it was stopped by its own limit of 1,800 CPU
   seconds inside `kernel_tangent_end`; give that program room
   (`ulimit -t 7200`) and say what it took.
2. The kernel's tests
   (`cargo test --release --offline --manifest-path vendor/csg_brep/Cargo.toml --no-fail-fast`).
3. The engine's whole crate.
4. The model's `shell_documents` and `shell_walls`. (The model's
   whole crate is run on another machine with the batch, before the
   merge.)
5. `tools/gate/volumes.sh`.
6. The four tables, before and after.
7. A take-out for each of the three repairs, each alone: red on
   content, restored, green.

No run of the app's test binary and no window in this round. A probe
of your own keeps to four threads and runs inside a CPU limit; write
each case down before it is built.

The change is under `vendor/` and comes as commits of its own. I read
it line by line before anything else happens to it (N-085), so make
the proof readable: at each bound, a comment that names every
quantity of the hypothesis it covers.

## Hand back

A report file as before, and your last message a short summary of
it: times from `date`; a finding of your own first, if you have one;
each hole with what you chose (bound or refusal), where it is, and
why it holds over the whole face; the four tables' counts before and
after; the new tests by name with their take-outs' panic lines; every
run with exit, passed, failed, ignored, seconds; what you did not
run; `git log --oneline 8ae1e6ec..HEAD`; `git status --short`
(empty).
