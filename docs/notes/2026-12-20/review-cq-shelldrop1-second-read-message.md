# Review CQ, the second read, now of shelldrop1 with shallowarc1 under it: the message, 2026-12-20 (decision N-622)

You are review CQ. Your first read, of `shallowarc1` on the trial
`4e4d8471`, was not clean on one finding (decision N-587): the facade's
check accepted a face on sample points, and a surface made by hand
could leave the offset between them. The repair was made on the branch
`shelldrop1`, which sits on `shallowarc1` and has a subject of its own
that no reviewer has read. This is your second read of the first and
the first read of the second, on one trial.

## Where

- **The trial:** `/Users/edwardtan/git/solid-new/.worktrees/new/reviewQ`,
  detached at `8f79b3fd` = `main` (`54dcd8fe`) merged with `shelldrop1`
  (`8ae1e6ec`). Against `main` it changes seven files outside `docs/`:
  `vendor/csg_brep/src/offset/offset_executive/p2.rs` (the kernel),
  `vendor/csg_brep_model/src/ops/shell_check.rs` and the new
  `ops/bernstein.rs` (the facade), `crates/engine/tests/shelldrop.rs`,
  `crates/engine/tests/shallow_arc_shell.rs`, `demos/v0.16.sh` and
  `CHANGELOG.md`.
- **`main`:** `/Users/edwardtan/git/solid-new/.worktrees/new/reviewQm`,
  detached at `54dcd8fe`.
- Both worktrees are yours for this read: build in them, add probe
  files named `review_cq2_*`, take a repair out in the trial's tree.
  Each take-out is restored before the next step and both end with an
  empty `git status --short`. You commit nothing.
- Your folder, as before:
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-cq/`;
  what this read adds goes in `read2/` there. Notes newer than your
  session are in `notes/` there.

## What came in

Seven commits on your first trial, oldest first:

- **K** `ad86991e`, the kernel, one file: where a stitched inward offset
  has two or more finite regions, a region is left out only when a point
  of its outer faces has its foot strictly inside the trim of a stock
  face that is not an opening, nearer than the wall less the tolerance.
  The subject: an exact Shell of ordinary size dropped a bevel that
  should survive inside and published a wall thinner than asked. The
  kernel test's case is 700.75 for 701.181458 by hand; the plate of
  `demos/v0.16.sh` moves from 20030.879 to 20034.231, and without its
  Mirror from 19685.304 to 19688.656.
- **F** `75e44560`, the facade: a Shell is refused when a sample of an
  inside face lies nearer than the wall less 0.000001 to a stock face
  inside its trim, in the words "the shell wall measures … mm at (…),
  thinner than … mm". It refuses on a measure and accepts nothing.
- **E** `cbfc0379`: `crates/engine/tests/shelldrop.rs`, the demo's
  figure, the changelog.
- `f81a1a47`, **law V**, the repair of your finding: the sampled
  fallback is gone; a face is accepted only on a bound over the whole
  face, made from the control points of the spline the kernel keeps
  (`bernstein.rs`), against a plane, a cylinder or a cone; where no
  bound is made the Shell is refused in `main`'s words.
- `e55c29da`: the changelog in plain words.
- `8ae1e6ec`, after my own read of `f81a1a47` (decision N-608, items A
  to D): the cone route refuses a face whose range leaves the
  generator's knots; the term for two axes that are not one is
  `2 (shift + (z_max + |slope| r_max) angle)`; a Cone is bounded over
  its spline's whole knot box, with a rounding allowance of
  `16 * UNIT_ROUND * (|origin| + |base_radius|)` taken off the budget;
  the class table gains a cylinder and a cone, each with a take-out.
  It also adds one acceptance I had not asked for: a revolved parent
  whose generator the carrier cannot read is given a cone fitted from
  the generator's end points, and is accepted only if the whole
  generator is proven against that cone.

The reports and messages, in `notes/`: the law V round
(`shelldrop1-lawv-report-agy.md`), my read's four items
(`shelldrop1-lawv-goon2-message.md`), the last report
(`shelldrop1-lawv-goon2-report-agy.md`), my read of K and F
(`architect-read-shelldrop1-kernel.md`), the measurement that found the
dropped bevel (`shelldrop1-stage1-report-codex.md`). The engineer's
tables and logs:
`/private/tmp/claude-501/s/283008210176/scratchpad/agy/shallowarc1/`
(`part4_*` are the last round's).

I have read every line of the vendored change myself and found it
sound. You are not asked to take that from me: yesterday I passed the
sampled check by the same reading, and you found it.

## The read

The first line of your report is `Clean` or `Not clean`, by the owner's
definition: clean confirms no loss of work and no wrong part or number
**that `main` does not have**. A fault `main` has too is listed apart.
A synthetic input that passes is a finding, as at your first read; say
whether a command of the app can make it.

1. **Replay your first read on the trial,** with your own files:
   the four synthetic cases (`synthetic5.rs`), each now refused; your
   margins table; your 72 and 312 builds (how many exact, each within
   half a displayed step, every one that was exact on your first trial
   and is not now, by name); your 109 tracked Shells against `main`,
   byte for byte in route, volume, area and words (the engineer says
   one changes, the plate, by K: say what it was, what it is and the
   hand figure).
2. **Take each repair out** and see its test fail on content: law V's
   plane class; the cylinder (`check_cylinder_bezier_patch` made to
   accept); the cone (`rev_bound_against_cone` made to accept); the
   refusal past the generator's knots; K out and F out, each alone,
   against `crates/engine/tests/shelldrop.rs`.
3. **One step to the side.** By name:

   **A. Bumps of your own on the kinds your first read did not have.**
   A cylinder, a cone, a revolved surface with a curved generator, an
   extrusion; on the candidate and on the parent; in a span no station
   sees; heights from 0.000002 to 0.08 mm; at and past the limits the
   code names (`MAX_SUBDIV_DEPTH`, the degree it stops at). A bump the
   subdivision cannot resolve is refused, never accepted. One table,
   every cell with the measured height.

   **B. The fitted cone** (`build_parent_ref`, the revolved parent with
   no carrier). A generator that is a straight line written as several
   spans or at a higher degree: accepted, and then the Shell's volume
   is the hand figure. The same with one hidden span bumped; with the
   end points on the cone and the middle off it; with the two ends at
   one height within 0.000001; with the face's middle on the other
   side of the axis. Each refused, or right.

   **C. The Cone's rounding allowance.** My remark from the read: it
   takes the base radius and the origin, not the far end of the face.
   Measure `Cone::evaluate_point` against the spline on cones whose far
   end is much larger than their base (base radius 1, far radius 1e6
   and 1e7; a cone far along its own axis from its origin) and compare
   with the allowance. If the difference is ever larger, say whether an
   offset out of tolerance can pass there, with a built case.

   **D. The Cone's whole knot box.** A real face trimmed from a cone
   whose spline reaches well beyond the face: is a right Shell refused
   that your first trial built exact? List each.

   **E. The axis term.** A revolved face against a cone whose axis is
   shifted, and turned, by 0.5, 0.9, 1.0 and 1.1 of what the budget
   allows: accepted below, refused above, and right where accepted.

   **F. The dropped bevel, K and F: nobody but me has read them.**
   From lists: a box and a cylinder, chamfered, at chamfers and walls
   on both sides of each other (wall = chamfer/2, chamfer, 2 chamfer),
   one to three openings and none, a fillet in place of the chamfer, a
   concave edge. For each, `main` against the trial: the volume against
   a hand figure (the pocket beside a surviving bevel is
   (2t - c)/sqrt 2 from it on its centre line), the route, the words.
   Three counts: right on `main` and wrong or refused on the trial (a
   finding, each by name); wrong on `main` and right on the trial;
   wrong on `main` and refused on the trial in words that are true.
   A Shell with no opening on a chamfered stock is the case I asked of
   the engineer (N-583): K does not run there; does F refuse what
   `main` publishes thin. And F alone: can it refuse a right Shell
   (a wall that is legitimately thin beside an opening, a stock face
   that touches the cavity at an edge only)?

   **G. The figures that moved.** `demos/v0.16.sh` asserts the plate's
   two new volumes. Are they right by hand? Search the whole repository
   (the app, the model's tests, the demos, `tools/gate`, the README and
   the changelog) for the two old figures and the two new, in every
   rounding they are written in, and say where each stands (decision
   N-595).

   **H. The cost.** 50 Shells, and one refusal, in CPU seconds on
   `main` and on the trial.

   **I. The changelog's two entries,** sentence by sentence against the
   two builds, as far as no window is needed.

4. **List every probe you did not run,** and apart, **what needs a
   window.**

## Runs

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` on every cargo command, release,
offline, one at a time. On the trial: the facade's
`ops::shell_check::tests` and `ops::bernstein` tests; the engine's whole
crate with `--no-fail-fast`; `tools/gate/volumes.sh`. The facade's whole
crate takes forty minutes of four cores and has a test that idles by
design: run it once, last, if your two hours allow, and say if you did
not. The kernel's own tests and the model's whole crate are run on
another machine on this same trial before any merge; they are not
yours.

**Not yours: the app's test binary, in any form, the guards included,
and any window.** Two runs of the app's tests are on the machine, a
third is not allowed and you cannot see what runs.

**Every probe run is inside a CPU limit** (`( ulimit -t 1800; … )`, or
less), and **each case's name is written to your table before it is
built** (decision N-620: a reviewer's probe stood for 105 minutes
behind one case that does not end on `main`; if one of yours does not
end, on either build, that is a line of your report).

## Rules, as at your first read

The common rules: `notes/common-rules.md`. No wait on a file or a
process without a bound and an end you can reach. Never `kill` or
`pkill` in any form, signal 0 included. `patch` in this shell is an
alias that fetches from the network: use `git apply` or
`/usr/bin/patch`. A part you keep is named `.solid.unchecked` unless
you have opened it on `main`. A program you write to measure keeps to
four threads.

If a build of `main` or of the trial does not start, stop and say what
you had. About two hours: if items remain then, report what is done
and list the rest. F and the replay come first.

## The report

`read2/report.md` in your folder, and the same as your last message:
the first line; the replay; the take-outs with their panic lines; A to
I each with its table's name and its counts; "main has it too", apart;
the runs with exit, passed, failed, ignored and seconds, times from
`date`; every probe you did not run; what needs a window;
`git status --short` of both worktrees.
