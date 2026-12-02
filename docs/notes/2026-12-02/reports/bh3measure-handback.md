# Measure between hole axes: hand-back of branch `bh3measure` (2026-12-02, about 11:50)

Begun by a Codex engineer (two commits, `11bcf7d` and `17950b0`), who was stopped by the usage
limit at 11:34, and finished by a Claude engineer (Opus). This is the architect's record of the
second engineer's report, which was delivered as a message.

**Can this be merged: Yes.**

## Cause

In v0.30.1, commit `552922c` moved Measure's geometry from `app` into the engine. The old
line-to-line test for parallel lines (|sin| > 1e-8, as in v0.20) became `n2 > 0`. The axes of
two rims in an exact pattern differ by about 1e-15 rad of roundoff, so they were solved as skew
lines: the closest points landed near 1e30 mm, which is where the guide went, and rounding at
that scale gave 18.868, 78.816 or 40.986 mm. The copy-naming change of v0.30.2 is not involved.
The old tags were not built to bisect; `552922c` is in v0.30.1 and not in v0.30, and the failing
test has no names in it.

## What is true now

- The first engineer's two commits were correct but not robust: their cutoff was 1.4e-14 rad,
  and a tilt of 1e-12 rad in the plane of both axes still read 0, with the guide 4.75e13 mm
  away.
- Commit `89123f2`: two lines within 1e-8 rad of each other are parallel again, as in v0.20.
- Failing, then passing: `crates/engine/src/measurement.rs`, `parallel_rim_axes_…`, at tilts
  from 1e-14 to 1e-9; `app/src/measurement/tests/machined_part.rs` reads 39.803 on the old
  comparison and, with the fix, every pair against its formula, in both pick orders, with the
  guide ending on both centres. The pairs: a simple hole, a counterbore's rim, wall and seat, a
  pattern copy, a mirror copy, a boss and a bore.
- On a release build, the tester's clicks replayed on `flange.solid` read 47.5, 95 and 47.5 mm,
  and the guide joins the centres.
- The selection status names what was clicked, for example "Selected Hole 1 edge (counterbore
  floor / wall)".
- `cargo test --release --offline --no-fail-fast`: 1,472 passed, 0 failed, 4 ignored.
  `demos/v0.20.sh`, `demos/v0.26.sh` and `demos/v0.1.1-checks.sh` pass.

## Other readings

On a shelled housing with patterned and mirrored holes and counterbores, in both pick orders:
all match their formulas. Readings on curved faces are shown as "about"; an elliptical rim to
the drill axis reads 3.999 against 4.

## Files changed on the branch

`CHANGELOG.md`, `app/src/main.rs`, `app/src/parts.rs`, `app/src/measurement.rs`,
`app/src/measurement/geometry.rs`, `app/src/measurement/tests.rs`,
`app/src/measurement/tests/machined_part.rs` (new), `crates/engine/src/lib.rs`,
`crates/engine/src/measurement.rs`, `crates/engine/src/measurement/trim.rs`,
`demos/v0.1.1-checks.sh`.

## Not done

Three demo scripts were run, not all of them. The old tags were not built. The test uses a
housing modelled on the flange, not `flange.solid` itself, which was checked on the window only.
