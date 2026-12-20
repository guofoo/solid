# shallowarc1 round 3, on the shelldrop1 branch: law V, and the end of shelldrop1's commit round (message to the same engineer), 2026-12-19 (decision N-587)

This replaces the resume note you have not yet been sent
(`shelldrop1-resume-message.md`). Two things, in this order, and one
set of final runs for both.

You were stopped at 20:33 for the machine's load, nine minutes into
the model's whole crate; it was not anything you did. `shelldrop1` is
at `cbfc0379`, your worktree is clean, and your progress file has the
guards, the volume gate, the kernel's and the engine's whole crates
green on that head, both take-outs red and the eight Shell demos
passed. I have read your two `vendor/` commits (K `ad86991e`, F
`75e44560`) and find them sound; one question on them is part 1.

## Part 1: a Shell with no opening (a measurement, nothing changed)

K runs only when the Shell has an opening
(`self.inset() && !self.shell_faces().is_empty()`,
`vendor/csg_brep/src/offset/offset_executive/p2.rs:564`). For a Shell
with **no opening** (a closed hollow) of a stock with a bevel that
survives the wall (the 10 × 10 × 10 prism of your kernel test and one
block of your class; wall 2; c/t = 0.6, 0.75 and 0.9), through the
facade's `ops::shell` with no face picked and through the engine's
door, on `4e4d8471` and on `cbfc0379`: what each builds, as the volume
against your hand figure and the least wall, or the refusal word for
word. Say why the selection is limited to Shells with an opening.
Report what the cells show; change nothing for it.

## Part 2: review CQ of shallowarc1, and law V

Review CQ (a reviewer of another kind, 18:29 to 21:46) read
`shallowarc1` on its trial. Its report and its probes are in your
folder (the header says where). What held: your 60 cells exact and
within half a displayed step, 192 more of its own 312 builds exact
with none off a written step, your face table reproduced row for row,
the 109 tracked Shells byte for byte, the take-outs red, the runs
green.

**The finding.** `verify`'s fallback (`face_samples`, then
`matches_parent_sampled`, in
`vendor/csg_brep_model/src/ops/shell_check.rs`) accepts a face when
its sample points match one parent. A surface can leave the offset
between the points. The reviewer built one: a 40 × 40 × 10 box open at
+Z, wall 2, the cavity floor replaced by a degree-4 spline with one
span between the samples raised 0.08 mm. All 26 samples miss the plane
by 2e-15; the floor is 2.08 mm at one place; the volume is 5632.073728
for 5632; the trial accepts it and `main` refuses it. Three more: the
same with a through bore; a ridge across the floor with both edges
bowed to match; and the bump put on the *parent's* underside with the
candidate left flat (a wall of 1.92 accepted). They are inputs made by
hand for `verify`; no command of the app is known to make them. The
probe is `synthetic5.rs`.

I read your fallback in person before it went to review and passed it
without asking what the samples say about the surface between them.
That was mine to ask.

**Law V.** `verify` exists to say that a face is the offset of a
parent. *An acceptance holds over the whole face, or it is not made.*

- (v1) A face is accepted on measured points only where the points
  bound the surface between them, and the bound is within the
  tolerance. What the bound is, for each kind of surface the fallback
  accepts, is written beside the code in one sentence a reviewer can
  check.
- (v2) Where no such bound is made, the face is not verified, and the
  Shell is refused in the words `main` has. Refusing is the safe side:
  the engine then shows the body from triangles as "about".
- (v3) The same holds for the parent: a parent that is a spline is
  held between the points as the candidate is.
- (v4) Nothing in this changes F's wall measure, which refuses on a
  measure and accepts nothing.

How you get the bound is yours. Two forms that are proofs, to start
from: for a flat parent, every control point of the candidate's
surface within the tolerance of the offset plane (a spline lies in the
hull of its control points); for a span of known degree, enough
stations on that span by itself that a surface of that degree which
matches at them cannot leave between them by more than a factor you
state. A denser fixed grid over the whole face is not a proof: the
reviewer's span lies between any fixed stations.

**Measure first, then build, in this order:**

1. *What the fallback accepts today.* For every face it accepts in
   your 60 cells, in the reviewer's 312 builds (its tables are in your
   folder) and in the 109 tracked Shells: the kind of the candidate's
   surface and of the parent's (the reviewer counts cone, nurbs and
   extrusion), its degrees, how many spans in each direction, whether
   rational. A table by kind with counts. This says what the bound
   must keep.
2. *The repair,* in `shell_check.rs` and nowhere else, as one commit
   of its own on `shelldrop1`.
3. *The table of the class,* generated from lists so that a new case
   gets its cells: where the bump is (a span that holds no sample, in
   each direction and in the corner), on the candidate or on the
   parent, degree 3, 4 and 5, height from 0.000002 to 0.08, the face
   whole or with a bore, a ridge with its edges bowed to match. Every
   cell over the tolerance is refused; the reviewer's four are in it
   by name. Built of real bodies through `verify`, as its probe does.
4. *What is kept.* Your 60 cells and the reviewer's 192 on the new
   head: how many are still exact. Each one lost is listed with its
   kind and why the bound could not be made. The 109 tracked Shells
   and your 704 cells against their tables. The CPU of the 50 Shells
   you timed and of a refusal (the reviewer measured the fallback's
   refusal at ten times `main`'s).
5. *The test fails with the repair out:* panic lines.

Do not stop on what the measurement shows. If the bound cannot be made
for a kind in this round, that kind is refused (v2), the cells it
loses are counted, and the changelog's entry says which Shells still
show "about".

**The changelog,** while you are in it: the entry for `shallowarc1`
in plain words (no "carrier refit", "cause A", "cause C"); what a
person sees: Shell keeps the slight curve of a shallow arc with one or
two openings in the example; with three openings some parts still
lose it; an extremely shallow arc can still become straight.

## The runs, once, on the final head

One at a time, release, offline, `CARGO_BUILD_JOBS=4
RUST_TEST_THREADS=4`, in the foreground: the kernel's whole crate; the
facade's whole crate; the engine's whole crate; the seven guards
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
`tools/gate/volumes.sh`; the eight Shell demos; and last the model's
whole crate (`cargo test --release --offline -p solid-model --no-fail-fast`,
up to two hours, waited for in the same turn). One test of that crate,
`exact_profiles`' resized pillow blocks, times out on a busy machine
on `main` too: if it is red, rerun that binary alone and report both.

## Rules

As before. Commits on `shelldrop1`; the `vendor/` change a commit of
its own; nothing under `app/`, `docs/` or `tools/`. The app is
started only hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file
path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`) and ended with
the remote client's `quit`; never `kill` or `pkill`; never a window
script under `timeout`; `solid --help`, `solid` alone or an unknown
flag opens a real window on the owner's screen. `patch` in this shell
fetches from the network: `git apply` or `/usr/bin/patch`. Nothing is
pushed.

## Hand back

`report3.md` in your folder and as your last message: part 1's cells;
part 2's five items with their tables and counts; the sentence of the
bound for each kind; the commits with their files; `git diff --stat
cbfc0379 HEAD`; the runs with exit, passed, failed, ignored, seconds;
what shelldrop1's commit round still owed (its report); times from
`date`; every probe not run.
