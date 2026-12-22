# `exactdoubt1`, stage 3: the message to stage 2's engineer (2026-12-20, decision N-655)

Stage 3 of exactdoubt1, a measurement and no build: your stage 2 showed that the sum of absolute shares does not cover the misses, and this asks whether the rounding of the faces' places does.

Your report is accepted as it stands: none of the factors holds, the trial does not merge, and your three commits stay on the branch unmerged until the law is settled. Thank you for not stretching the test to the failing scales.

## What your stage 2 found, as I read it

- The miss on `slab-99999-0-53` is 0.0028 mm3 on 9999797.5, 2.8e-10 of it, and the span, boundary and face sums are each the volume: nothing cancels there. A wall of 0.05 mm standing at 1e5 mm is held to the nearest double of its two sides, 1.5e-11 mm apart there, which is 2.9e-10 of the wall. The width is wrong before anything is added, as you wrote.
- So there are two things and not one. Cancellation between spans is real where it happens and your sum prices it (163 of 244 written misses covered at every factor). What is left is the rounding of the places the faces stand at, which no sum of the integrals can see.

## The law to measure

**The doubt of an exact volume includes what the rounding of its faces' places can move it by: a face of area A that stands where the doubles are u apart can be off its plane by a few u, and that moves the volume by up to A times that.**

The tree you stand on already holds bodies built from triangles to this (round 3 of `shellwalls1`): `crates/engine/src/shell/direct/mod.rs`, `rounding` (`4 * EPSILON * (reach + size)`, reach the largest coordinate of the body's box) and `placement` (that distance times the area for the volume, times the triangles' perimeters for the area). An exact body is held to nothing of the kind: `volume_error` gives a flat face with straight edges rounding alone.

## What is asked: measure, and do not build

On the rows you already have (the 3,727 of December 19 with its 54 controls and 18 frames, round 3's 421, `shell_flat`'s 419), with the probe you already have:

1. **For every exact row**: the raw miss against the hand figure; the place term in two forms: (a) for the body, its whole area times the spacing of doubles at the largest coordinate of its box (in doubles, not the single-precision bounds); (b) face by face, each face's area times the spacing of doubles at that face's own largest coordinate, summed. Say which data of the exact body each form needs and whether the body already carries it.
2. **The least factor k** for each form such that every row's raw miss is within `f * 2^-52 * sum + k * (place term)`, for f = 0, 1, 2 and 4. f = 0 is the question whether your sum is needed at all once the place is counted; answer it plainly. If a handful of rows set k far above the rest, name them and what they have in common.
3. **The score table again** for the best two or three pairs (f, k, form): covered / still out / newly out, raw and written, and the digits lost and gained, by group. The 54 controls and every row within a part's own size of the origin: what does a person near the origin lose, if anything?
4. **Area and centre**: the same question with the same distance (area: times the perimeters; centre: as the engine derives it from the volume's doubt). December 19 found them right at the step written; say whether they are right against their stated error too.
5. **What it would cost**: which of the 39 volumes of `tools/gate/volumes.txt` would change a written digit (the raw figures cannot move), and every pinned figure in the app's tests, the model's tests, the demos and the README that would (search the whole repository for each, decision N-595). The five records of your table of readings, as they would be written.
6. **If nothing covers**: the rows left, largest first, with what they share, and what you would measure next. There is no stop on what you find and nothing to hold back.

## Not in this stage

- No change to `crates/engine/src`, to `vendor/` or to any test in the tree: the probe and its tables only, in your folder. Round 4 of `shellwalls1` is in `crates/engine/src/digits.rs` and `shell/direct` now (the size from the double-precision bounds, the centre's doubt, a body moved after it is built), and the build of this law goes on top of its head, in a stage of its own, so that one law has one place in the code.
- Your three commits are neither amended nor reverted.
- The app, windows, demos, whole crates.

## Runs

The probe, as in stage 2 (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, `build_within` with 120 s of CPU for every exact body). Nothing else is owed.

## The hand-back

`report3.md` in your folder, and your last message the same text: the answer to each of the six, the tables named, every run with its start, exit and seconds, what you did not run, `git status --short`, and that nothing of yours is still running.
